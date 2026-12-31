use super::super::*;

pub(super) fn voice_settings(s: &CompanionState, k: &Kit, stack: bool, overlays: &mut Vec<El>) -> El {
    let line = || if stack { col().w_full().gap(8.) } else { row().w_full().items_center().justify_between().gap(12.) };
    let label_column = || if stack { col().w_full() } else { col().grow(1.).shrink().min_w(0.) };
    let devices = std::iter::once(SelectOption::new("", buadive_core::es::tr("System default")))
        .chain(s.input_devices.iter().map(|name| SelectOption::new(name, name)));
    let current = s.cfg_snapshot.voice.input_device.as_deref().unwrap_or_default().trim();
    let microphone = Select::options("microphone-picker", devices)
        .current(Some(current)).placeholder(buadive_core::es::tr("Device unavailable")).label(buadive_core::es::tr("Input device"))
        .appearance(SelectAppearance::Field).fill().match_trigger_width().control_size(ControlSize::Large)
        .open_state(&s.microphone_picker, |s: &mut CompanionState| &mut s.microphone_picker)
        .on_choose(|s: &mut CompanionState, name, _| {
            s.select_microphone((!name.is_empty()).then(|| name.to_owned()));
        }).build(k, overlays);
    let meter_width = if stack { 60. } else { 136. };
    let listening = s.voice_ui.listening;
    let mic_status = if listening { "Listening" }
        else if !s.voice_ui.monitoring { "Muted" }
        else if s.cfg_snapshot.voice.wake_on_hey_dive { "Wake standby" }
        else { "Voice controls" };
    let level = if listening { (s.voice_ui.rms_level * 1800.).clamp(0., meter_width) } else { 0. };
    let name = if s.voice_ui.mic_name.is_empty() { "Waiting for microphone…" } else { &s.voice_ui.mic_name };
    let input = section_card("Microphone", col().w_full().gap(14.)
        .child(row().w_full().gap(12.).items_center()
            .child(col().grow(1.).shrink().min_w(0.).child(microphone))
            .child(Button::new("Refresh").variant(ButtonVariant::GhostMuted)
                .on_press(|s: &mut CompanionState| s.refresh_microphones())
                .build(k).key("btn-refresh-mics")))
        .child(row().w_full().gap(10.).items_center()
            .child(pill_badge(mic_status,
                if listening { success_color() } else { text_muted() }))
            .child(text(name.to_owned()).grow(1.).min_w(0.).shrink().truncate()
                .font(inter_style(13., 440.)).color(text_muted()))
            .child(row().w(meter_width).h(5.).radius(3.).fill(bg_hover())
                .child(el().w(level).h_full().radius(3.).fill(success_color()))))
            .children(cfg!(target_os = "macos").then(|| {
                row()
                    .w_full()
                    .items_center()
                    .justify_between()
                    .gap(10.0)
                    .child(
                        text("Sound from this Mac is left out. To leave out other people and noise, start listening and choose Voice Isolation.")
                            .font(inter_style(12.0, 400.0).lh(15.0))
                            .color(text_muted()),
                    )
                    .child(
                        Button::new("Voice Isolation")
                            .variant(ButtonVariant::GhostMuted)
                            .control_size(ControlSize::Small)
                            .on_press(|_: &mut CompanionState| {
                                #[cfg(target_os = "macos")]
                                buadive_voice::show_microphone_modes();
                            })
                            .build(k)
                            .key("btn-mic-modes"),
                    )
            }))
    );
    let legacy_speech = Select::options(
        "legacy-speech-picker",
        SpeechModel::LEGACY
            .iter()
            .map(|m| SelectOption::new(m.file_name(), format!("{} · Retired", m.display_name()))),
    )
    .label(buadive_core::es::tr("Legacy models"))
    .placeholder(buadive_core::es::tr("Legacy models (Moonshine Medium · Retired)"))
    .current(s.speech_model.is_legacy().then(|| s.speech_model.file_name()))
    .appearance(SelectAppearance::Field)
    .fill()
    .match_trigger_width()
    .control_size(ControlSize::Regular)
    .open_state(&s.legacy_speech_picker, |s: &mut CompanionState| {
        &mut s.legacy_speech_picker
    })
    .on_choose(|s: &mut CompanionState, file, _| {
        let picked = SpeechModel::from_path(file);
        s.choose_speech_model(picked);
    })
    .build(k, overlays);
    let voice_card = section_card("Speech recognition", col().w_full().gap(12.)
            .child(field_label("Cohere Transcribe 2 Nano is the main model. Speech is transcribed locally on this computer."))
            .child(super::super::welcome::speech_options(s, k, "seg-speech-model", stack))
            .children((!PERSONAL).then_some(legacy_speech))
            .children((s.speech_model == SpeechModel::ParakeetUltra).then(|| {
                toggle_row(
                    "Romanian speech (Română)",
                    "Write what you say with Romanian letters. Turn off for languages other than Romanian and English.",
                    s.cfg_snapshot.voice.romanian_speech,
                    "sw-romanian-speech",
                    |s: &mut CompanionState| {
                        s.cfg_snapshot.voice.romanian_speech = !s.cfg_snapshot.voice.romanian_speech;
                        s.commit_config(true);
                        if let Some(ref deps) = s.deps {
                            deps.voice.reload(s.cfg_snapshot.voice.clone());
                        }
                    },
                    k,
                )
            }))
            .children(s.speech_model.is_cohere().then(|| {
                toggle_row(
                    "Spanish speech (Español)",
                    "Use Spanish for speech recognition. Turn off to detect the language automatically.",
                    s.cfg_snapshot.voice.cohere_spanish,
                    "sw-cohere-spanish",
                    |s: &mut CompanionState| {
                        let voice = &mut s.cfg_snapshot.voice;
                        voice.cohere_spanish = !voice.cohere_spanish;
                        voice.cohere_vietnamese = false;
                        s.commit_config(true);
                        if let Some(ref deps) = s.deps {
                            deps.voice.reload(s.cfg_snapshot.voice.clone());
                        }
                    },
                    k,
                )
            }))
            .children((!PERSONAL && s.speech_model.is_cohere()).then(|| {
                toggle_row(
                    "Vietnamese speech (Tiếng Việt)",
                    "Use Vietnamese for speech recognition. Turn off to detect the language automatically.",
                    s.cfg_snapshot.voice.cohere_vietnamese,
                    "sw-cohere-vietnamese",
                    |s: &mut CompanionState| {
                        let voice = &mut s.cfg_snapshot.voice;
                        voice.cohere_vietnamese = !voice.cohere_vietnamese;
                        voice.cohere_spanish = false;
                        s.commit_config(true);
                        if let Some(ref deps) = s.deps {
                            deps.voice.reload(s.cfg_snapshot.voice.clone());
                        }
                    },
                    k,
                )
            }))
            .child(toggle_row(
                "Wait until I finish speaking",
                "Starts after your sentence ends, so early wrong guesses never reach the model. Turn on in noisy rooms.",
                s.cfg_snapshot.voice.wait_for_end,
                "sw-wait-for-end",
                |s: &mut CompanionState| {
                    s.cfg_snapshot.voice.wait_for_end = !s.cfg_snapshot.voice.wait_for_end;
                    s.commit_config(true);
                    if let Some(ref deps) = s.deps {
                        deps.voice.reload(s.cfg_snapshot.voice.clone());
                    }
                },
                k,
            ))
            .child(toggle_row(
                "Show what I say",
                "Writes your words in the notch and in this window. Hiding them does not change what is heard.",
                s.cfg_snapshot.voice.show_transcript,
                "sw-show-transcript",
                |s: &mut CompanionState| {
                    s.cfg_snapshot.voice.show_transcript = !s.cfg_snapshot.voice.show_transcript;
                    s.commit_config(true);
                    crate::notch::wake();
                },
                k,
            ))
            .child(toggle_row(
                "Listen on startup",
                "The shortcut toggles listening. Stop cancels the task.",
                s.cfg_snapshot.voice.always_listening,
                "sw-always-listen",
                |s: &mut CompanionState| {
                    s.cfg_snapshot.voice.always_listening = !s.cfg_snapshot.voice.always_listening;
                    if s.cfg_snapshot.voice.always_listening {
                        if s.cfg_snapshot.voice.wake_on_hey_dive {
                            s.cfg_snapshot.voice.wake_on_hey_dive = false;
                            if let Some(deps) = &s.deps {
                                deps.voice.reload(s.cfg_snapshot.voice.clone());
                            }
                        }
                        if let Some(ref deps) = s.deps {
                            deps.voice.start_listening();
                        }
                    } else if let Some(ref deps) = s.deps {
                        deps.voice.stop_listening();
                    }
                    if let Some(ref deps) = s.deps {
                        s.voice_ui = deps.companion_voice();
                    }
                    s.commit_config(true);
                },
                k,
            ))
            .child(
                line()
                    .child(
                        label_column()
                            .gap(2.0)
                            .child(
                                text("Unload speech model when idle")
                                    .font(inter_style(13.0, 500.0).lh(16.0))
                                    .color(text_primary()),
                            )
                            .child(
                                text("Free memory after a pause. The shortcut reloads the model.")
                                    .font(inter_style(11.5, 400.0).lh(15.0))
                                    .color(text_dim())
                                    .wrap(),
                            ),
                    )
                    .child({
                        const IDLE_SECS: [u64; 5] = [0, 60, 300, 900, 1800];
                        let idle_idx = IDLE_SECS
                            .iter()
                            .position(|&v| v == s.cfg_snapshot.voice.idle_unload_secs)
                            .unwrap_or(2);
                        SegmentedControl::new(&[&*buadive_core::es::tr("Never"), "1m", "5m", "15m", "30m"], Some(idle_idx))
                            .key("seg-voice-idle-unload")
                            .fit()
                            .on_pick(|s: &mut CompanionState, idx: usize, _| {
                                s.cfg_snapshot.voice.idle_unload_secs = IDLE_SECS[idx];
                                s.commit_config(true);
                                if let Some(ref deps) = s.deps {
                                    deps.voice.reload(s.cfg_snapshot.voice.clone());
                                }
                            })
                            .build(k)
                    }),
            ),
    );

    #[cfg(target_os = "linux")]
    let voice_card = voice_card.child(toggle_row(
        "Filter side conversations with Jev",
        &format!(
            "When the intended listener is unclear, BUA Dive sends the final transcript to TypeSafe. Usage charges may apply. {}",
            if s.deps.is_some() && buadive_providers::jev::is_configured() {
                "Manage the key under Providers."
            } else {
                "Unavailable until you add a key under Providers or set TYPESAFE_API_KEY."
            }
        ),
        s.cfg_snapshot.jev_voice_filter,
        "sw-jev-voice-filter",
        |s: &mut CompanionState| {
            s.cfg_snapshot.jev_voice_filter = !s.cfg_snapshot.jev_voice_filter;
            s.commit_config(true);
        },
        k,
    ));
    let controls = col().w_full().gap(10.)
            .child(toggle_row(
                "Use my pointer for questions",
                "Point at a control and ask “What does this mean?” Its position and accessible label help the model answer.",
                s.cfg_snapshot.pointer_context,
                "sw-pointer-context",
                |s: &mut CompanionState| {
                    s.cfg_snapshot.pointer_context = !s.cfg_snapshot.pointer_context;
                    s.commit_config(true);
                },
                k,
            ))
            .children((!PERSONAL).then(|| toggle_row(
                "Wake with “Hey Dive”",
                "Keeps the mic and local speech model on in standby. Say “Hey Dive” alone or before a task. Stop returns to standby.",
                s.cfg_snapshot.voice.wake_on_hey_dive,
                "sw-wake",
                |s: &mut CompanionState| {
                    let voice = &mut s.cfg_snapshot.voice;
                    voice.wake_on_hey_dive = !voice.wake_on_hey_dive;
                    if voice.wake_on_hey_dive { voice.always_listening = false; }
                    if let Some(deps) = &s.deps {
                        deps.voice.stop_listening();
                        deps.voice.reload(voice.clone());
                    }
                    s.commit_config(true);
                },
                k,
            )));
    #[cfg(all(windows, target_arch = "x86_64"))]
    let controls = controls.child(spoken_replies(s, k, stack));
    // The commands are in Spanish, and only the Mac can type them.
    let dictation = PERSONAL.then(|| section_card("Dictation", col().w_full().gap(10.)
        .child(field_label("Click where you want to write and say “Modo dictado”. What you say is typed right there, without the model, until you say “Fin del dictado”."))
        .child(field_label("While dictating: “nueva línea”, “nuevo párrafo”, “punto y aparte”, “abre comillas”, “cierra comillas” and “borra eso”."))));
    let controls = controls.children((PERSONAL && cfg!(any(target_os = "macos", test))).then(|| toggle_row(
        "Direct microphone",
        "Skips Apple's call filter, which can blur words. It also stops leaving out what this Mac plays, so pause videos while you talk. Calibrate your voice to see which one hears you better.",
        s.cfg_snapshot.voice.raw_microphone,
        "sw-direct-microphone",
        |s: &mut CompanionState| {
            s.cfg_snapshot.voice.raw_microphone = !s.cfg_snapshot.voice.raw_microphone;
            s.commit_config(true);
            if let Some(ref deps) = s.deps {
                deps.voice.reload(s.cfg_snapshot.voice.clone());
            }
        },
        k,
    )));
    let calibration = PERSONAL.then(|| super::calibrate::calibration_card(s, k));
    col().w_full().gap(16.).child(input).children(calibration).children(dictation)
        .child(section_card("Voice and pointer", controls)).child(voice_card)
}

#[cfg(all(windows, target_arch = "x86_64"))]
fn spoken_replies(s: &CompanionState, k: &Kit, stack: bool) -> El {
    let on = s.cfg_snapshot.voice.feedback_mode != buadive_core::VoiceFeedbackMode::Silent;
    if matches!(s.speech_pack, SpeechPack::Ready) {
        return toggle_row(
            "Read replies aloud",
            "Piper · Lessac, English. The mic listens for “shush” or “quiet” during playback when speech recognition is ready.",
            on, "sw-read-replies", move |s| s.read_replies(!on), k,
        );
    }
    let mut line = if stack { col().w_full() } else { row().w_full().items_center().justify_between() };
    line = line.gap(14.).py(6.).child(col().min_w(0.).shrink().grow(1.).gap(4.)
        .child(text("Read replies aloud").font(inter_style(14., 510.)).color(text_primary()))
        .child(text("Piper · Lessac, English · 86 MB. Runs locally. The mic listens for “shush” or “quiet” during playback.")
            .w_full().wrap().font(inter_style(12.5, 420.).lh(18.)).color(text_dim())));
    match &s.speech_pack {
        SpeechPack::Installing(percent) => line.child(field_label(&format!("Installing {percent}%"))),
        status => {
            let failed = matches!(status, SpeechPack::Failed(_));
            let action = Button::new(if failed { "Retry" } else { "Install and enable" })
                .variant(ButtonVariant::Contrast).control_size(ControlSize::Small)
                .on_press(|s: &mut CompanionState| s.install_speech_pack()).build(k).key("install-piper");
            let mut block = col().w_full().child(line.child(action));
            if let SpeechPack::Failed(message) = status {
                block = block.child(field_label(&format!("Could not install the voice. {message}")));
            }
            block
        }
    }
}
