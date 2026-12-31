//! Microphone input with the sound this Mac is playing removed, using Apple's voice processing.
use crate::{gaps::Gaps, resampler::Resampler16k};
use anyhow::{Context, Result};
use block2::RcBlock;
use coreaudio::audio_unit::audio_format::LinearPcmFlags;
use coreaudio::audio_unit::macos_helpers::{
    get_audio_device_ids_for_scope, get_audio_device_supports_scope, get_default_device_id, get_device_id_from_name,
};
use coreaudio::audio_unit::render_callback::{self, data};
use coreaudio::audio_unit::{AudioUnit, Element, IOType, SampleFormat, Scope, StreamFormat};
use coreaudio::sys;
use objc2::runtime::{AnyObject, Bool};
use objc2::{class, msg_send};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

const RATE: u32 = 48_000;

const STREAM_FORMAT: u32 = 8;
const CURRENT_DEVICE: u32 = 2000;
const ENABLE_IO: u32 = 2003;
const AUTOMATIC_GAIN: u32 = 2101;
const OTHER_AUDIO_DUCKING: u32 = 2108;
const TRANSPORT_TYPE: u32 = u32::from_be_bytes(*b"tran");

#[repr(C)]
struct Ducking {
    advanced: u8,
    level: u32,
}

/// A microphone that is set up but off until `listen`. Setting it up takes about 0.6 s and starting
/// it 0.1 s, so it is kept between sessions to catch the first word.
pub(crate) struct QuietMic {
    unit: AudioUnit,
    audio: mpsc::Receiver<Vec<f32>>,
    devices: (String, Option<u32>),
    /// Milliseconds of sound that never arrived, since it was set up.
    lost: Arc<AtomicU32>,
    restarted: Arc<AtomicBool>,
}

impl QuietMic {
    pub(crate) fn new(microphone: &str) -> Result<Self> {
        let (tx, audio) = mpsc::sync_channel(1024);
        let mut resampler = Resampler16k::new(RATE, 1);
        let (lost, restarted) = (Arc::new(AtomicU32::new(0)), Arc::new(AtomicBool::new(false)));
        let (missing, again) = (Arc::clone(&lost), Arc::clone(&restarted));
        let mut gaps = Gaps::default();
        let unit = open(microphone, move |samples| {
            if again.swap(false, Ordering::Relaxed) {
                gaps.restart();
            }
            let chunk = Duration::from_secs_f64(samples.len() as f64 / f64::from(RATE));
            missing.fetch_add(gaps.arrived(Instant::now(), chunk), Ordering::Relaxed);
            let samples = resampler.push_interleaved(samples);
            if !samples.is_empty() {
                let _ = tx.try_send(samples);
            }
        })?;
        Ok(Self { unit, audio, devices: (microphone.to_owned(), get_default_device_id(false)), lost, restarted })
    }

    /// False once another microphone is wanted or sound plays somewhere else, such as in headphones.
    pub(crate) fn fits(&self, microphone: &str) -> bool {
        self.devices.0 == microphone && self.output_unchanged()
    }

    /// The microphone is on until the returned value is dropped.
    pub(crate) fn listen(&mut self) -> Result<Listening<'_>> {
        while self.audio.try_recv().is_ok() {}
        self.restarted.store(true, Ordering::Relaxed);
        self.unit.start()?;
        Ok(Listening(self))
    }

    fn output_unchanged(&self) -> bool {
        self.devices.1 == get_default_device_id(false)
    }
}

pub(crate) struct Listening<'a>(&'a mut QuietMic);

impl Listening<'_> {
    pub(crate) fn audio(&self) -> &mpsc::Receiver<Vec<f32>> {
        &self.0.audio
    }

    pub(crate) fn output_unchanged(&self) -> bool {
        self.0.output_unchanged()
    }

    /// Milliseconds of sound that never arrived. Only grows.
    pub(crate) fn lost(&self) -> &AtomicU32 {
        &self.0.lost
    }
}

impl Drop for Listening<'_> {
    fn drop(&mut self) {
        let _ = self.0.unit.stop();
    }
}

fn open(microphone: &str, mut on_audio: impl FnMut(&[f32]) + Send + 'static) -> Result<AudioUnit> {
    let mut unit = AudioUnit::new(IOType::VoiceProcessingIO).context("voice processing is unavailable")?;
    unit.uninitialize()?;
    unit.set_property(ENABLE_IO, Scope::Input, Element::Input, Some(&1u32))?;
    let device = get_device_id_from_name(microphone).context("microphone not found")?;
    unit.set_property(CURRENT_DEVICE, Scope::Global, Element::Input, Some(&device))?;
    // Voice processing keeps the pace of the output device. Wireless headphones can stall for a moment,
    // and then the microphone skips too. Nothing they play reaches the microphone, so nothing has to be
    // removed, and the Mac's own speakers can set the pace. This plays only silence there.
    if get_default_device_id(false).is_some_and(is_wireless) && let Some(speakers) = own_speakers() {
        if let Err(e) = unit.set_property(CURRENT_DEVICE, Scope::Global, Element::Output, Some(&speakers)) {
            tracing::warn!("The microphone still depends on the wireless headphones: {e}");
        }
    }
    // Automatic gain turns faint leftovers of a video into words.
    unit.set_property(AUTOMATIC_GAIN, Scope::Global, Element::Output, Some(&0u32))?;
    // Keep other apps as loud as macOS allows. Before macOS 14 this can't be changed.
    let _ = unit.set_property(OTHER_AUDIO_DUCKING, Scope::Global, Element::Output, Some(&Ducking { advanced: 0, level: 10 }));

    let mono = StreamFormat {
        sample_rate: RATE as f64,
        sample_format: SampleFormat::F32,
        flags: LinearPcmFlags::IS_FLOAT | LinearPcmFlags::IS_PACKED | LinearPcmFlags::IS_NON_INTERLEAVED,
        channels: 1,
    };
    let mono = mono.to_asbd();
    unit.set_property(STREAM_FORMAT, Scope::Output, Element::Input, Some(&mono))?;
    unit.set_property(STREAM_FORMAT, Scope::Input, Element::Output, Some(&mono))?;
    unit.set_render_callback(|mut args: render_callback::Args<data::NonInterleaved<f32>>| {
        args.data.channels_mut().for_each(|channel| channel.fill(0.));
        Ok(())
    })?;
    unit.set_input_callback(move |args: render_callback::Args<data::NonInterleaved<f32>>| {
        if let Some(samples) = args.data.channels().next() {
            on_audio(samples);
        }
        Ok(())
    })?;
    unit.initialize()?;
    Ok(unit)
}

/// How a device is connected, as one of Apple's four letter codes.
fn transport(device: sys::AudioDeviceID) -> Option<u32> {
    let address = sys::AudioObjectPropertyAddress {
        mSelector: TRANSPORT_TYPE,
        mScope: sys::kAudioObjectPropertyScopeGlobal,
        mElement: sys::kAudioObjectPropertyElementMaster,
    };
    let mut kind = 0u32;
    let mut size = std::mem::size_of::<u32>() as u32;
    let status = unsafe {
        sys::AudioObjectGetPropertyData(device, &address, 0, std::ptr::null(), &mut size, (&raw mut kind).cast())
    };
    (status == 0).then_some(kind)
}

fn is_wireless(device: sys::AudioDeviceID) -> bool {
    transport(device).is_some_and(|kind| [*b"blue", *b"blea", *b"airp"].map(u32::from_be_bytes).contains(&kind))
}

fn own_speakers() -> Option<sys::AudioDeviceID> {
    get_audio_device_ids_for_scope(Scope::Output).ok()?.into_iter().find(|device| {
        transport(*device) == Some(u32::from_be_bytes(*b"bltn")) && get_audio_device_supports_scope(*device, Scope::Output).unwrap_or(false)
    })
}

#[link(name = "AVFoundation", kind = "framework")]
unsafe extern "C" {
    static AVMediaTypeAudio: *const AnyObject;
}

/// Whether macOS allows the microphone, or `None` before it has asked.
pub fn microphone_access() -> Option<bool> {
    const NOT_DETERMINED: isize = 0;
    const AUTHORIZED: isize = 3;
    let status: isize = unsafe { msg_send![class!(AVCaptureDevice), authorizationStatusForMediaType: AVMediaTypeAudio] };
    (status != NOT_DETERMINED).then_some(status == AUTHORIZED)
}

/// Setting up a microphone without this makes macOS ask for it.
pub(crate) fn microphone_allowed() -> bool {
    microphone_access() == Some(true)
}

/// Asks for the microphone if macOS has not asked yet, and waits for the answer. Opening the
/// microphone asks too, but then `microphone_access` keeps saying `None` until the app restarts.
pub(crate) fn ask_for_microphone() {
    if microphone_access().is_some() || !explains_microphone() {
        return;
    }
    let (tx, answered) = mpsc::channel();
    let done = RcBlock::new(move |_allowed: Bool| {
        let _ = tx.send(());
    });
    unsafe {
        let _: () = msg_send![class!(AVCaptureDevice), requestAccessForMediaType: AVMediaTypeAudio, completionHandler: &*done];
    }
    let _ = answered.recv();
}

/// AVFoundation may only ask for an app that says why. The bare binary doesn't, so there opening
/// the microphone asks on behalf of the terminal.
fn explains_microphone() -> bool {
    unsafe {
        let key: *const AnyObject = msg_send![class!(NSString), stringWithUTF8String: c"NSMicrophoneUsageDescription".as_ptr()];
        let bundle: *const AnyObject = msg_send![class!(NSBundle), mainBundle];
        let reason: *const AnyObject = msg_send![bundle, objectForInfoDictionaryKey: key];
        !reason.is_null()
    }
}

/// Whether an audio device records sound. Unlike opening it, this never makes macOS ask for access.
pub(crate) fn has_input(device: sys::AudioDeviceID) -> bool {
    let streams = sys::AudioObjectPropertyAddress {
        mSelector: sys::kAudioDevicePropertyStreams,
        mScope: sys::kAudioObjectPropertyScopeInput,
        mElement: sys::kAudioObjectPropertyElementMaster,
    };
    let mut size = 0u32;
    let status = unsafe { sys::AudioObjectGetPropertyDataSize(device, &streams, 0, std::ptr::null(), &mut size) };
    status == 0 && size > 0
}

/// Opens the macOS menu with Voice Isolation, which only the user can choose.
pub fn show_microphone_modes() {
    const MICROPHONE_MODES: isize = 2;
    unsafe {
        let _: () = msg_send![class!(AVCaptureDevice), showSystemUserInterface: MICROPHONE_MODES];
    }
}
