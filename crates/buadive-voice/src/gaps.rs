//! Notices when the microphone skips sound, by comparing what arrived with the time that passed.
use std::time::{Duration, Instant};

#[derive(Default)]
pub(crate) struct Gaps {
    began: Option<Instant>,
    /// Seconds of sound received since then.
    received: f64,
    /// How far the sound usually is behind the clock, in seconds.
    usual: f64,
}

impl Gaps {
    /// Sound arrives every few milliseconds with some jitter. More than this means that it is gone.
    const TOLERATED: f64 = 0.12;

    /// Call when a chunk that lasts `chunk` arrives. Returns the milliseconds lost before it.
    pub(crate) fn arrived(&mut self, now: Instant, chunk: Duration) -> u32 {
        let began = *self.began.get_or_insert(now);
        let behind = now.saturating_duration_since(began).as_secs_f64() - self.received;
        self.received += chunk.as_secs_f64();
        let missing = behind - self.usual;
        if missing > Self::TOLERATED {
            self.usual = behind;
            return (missing * 1000.) as u32;
        }
        // Sound that was only late catches up. The two clocks also drift apart slowly.
        self.usual = if missing < 0. { behind } else { self.usual + missing * 0.002 };
        0
    }

    pub(crate) fn restart(&mut self) {
        *self = Self::default();
    }
}

#[test]
fn only_sound_that_never_arrives_is_lost() {
    let start = Instant::now();
    let chunk = Duration::from_micros(10_667);
    let mut gaps = Gaps::default();
    let mut lost = 0;
    let mut time = 0.;
    // An hour with a clock that runs 80 parts per million slow, and chunks up to 30 ms late.
    for i in 0..340_000u32 {
        let late = f64::from(i * 7919 % 30) / 1000.;
        lost += gaps.arrived(start + Duration::from_secs_f64(time + late), chunk);
        time += chunk.as_secs_f64() * 1.000_08;
    }
    assert_eq!(lost, 0);
    // What happened to a real recording: 102 chunks never came.
    time += chunk.as_secs_f64() * 102.;
    for _ in 0..500 {
        lost += gaps.arrived(start + Duration::from_secs_f64(time), chunk);
        time += chunk.as_secs_f64();
    }
    assert!((1040..=1100).contains(&lost), "{lost}");
    gaps.restart();
    assert_eq!(gaps.arrived(start + Duration::from_secs_f64(time + 60.), chunk), 0, "the microphone was off");
}
