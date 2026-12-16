//! Hands-free turn taking: decide from the microphone alone when the user
//! has started speaking and when they have finished their turn.
//!
//! Pure: fed samples, returns events, so every rule is unit-testable without
//! a device. The live listener feeds it the capture stream continuously
//! while hands-free is on.
//!
//! The rules, in 20 ms frames of mean-square energy:
//!
//! - A frame is speech when it is well above the room's noise floor, which
//!   tracks the quiet frames, so a fan or a hum does not count as talking.
//! - A turn starts after `start_ms` of speech (a brief gap of up to
//!   `ONSET_GAP_FRAMES` is forgiven), so a cough or a click does not open one.
//! - A turn ends after `end_ms` of silence, so the pause between two
//!   sentences does not cut a turn in half, or at `max_turn_ms` regardless.
//! - While the read-aloud app is speaking (`speaker_busy`), the microphone
//!   also hears the speakers. Barging in then needs `barge_in_ms` of speech
//!   that is also `BARGE_OVER_ECHO` times louder than what the speakers have
//!   been producing, so Claude's own voice does not start a turn. An
//!   echo-cancelling input (see the README) makes this far more reliable.

/// Energy is measured over frames of this length.
pub const FRAME_MS: u32 = 20;
/// A speech frame is this many times the noise floor (about 9 dB) ...
const SPEECH_OVER_FLOOR: f64 = 8.0;
/// ... and never quieter than this, so true digital silence has a floor.
const MIN_SPEECH: f64 = 1e-6;
/// While the speakers are busy, a barge-in frame is this many times louder
/// than the recent loudest echo (about 6 dB).
const BARGE_OVER_ECHO: f64 = 4.0;
/// Non-speech frames forgiven inside an onset before it is abandoned.
const ONSET_GAP_FRAMES: u32 = 2;
/// How fast the noise floor follows quiet frames (per frame).
const FLOOR_ALPHA: f64 = 0.05;
/// How fast the echo level decays when the speakers get quieter (per frame).
const ECHO_DECAY: f64 = 0.99;
/// Loud frames, once the speakers are busy, that only learn the echo level:
/// the first half second of sound is taken to be the speakers, since the
/// read-aloud app may start its audio a moment after it reports busy, and a
/// user rarely cuts in within half a second of a reply starting.
const ECHO_LEARN_FRAMES: u32 = 25;

/// The timings of a turn, in milliseconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timing {
    /// Speech needed to start a turn.
    pub start_ms: u32,
    /// Silence that ends a turn.
    pub end_ms: u32,
    /// Longest a turn may last.
    pub max_turn_ms: u32,
    /// Speech needed to start a turn while the speakers are busy.
    pub barge_in_ms: u32,
}

impl Default for Timing {
    fn default() -> Self {
        Timing {
            start_ms: 150,
            end_ms: 900,
            max_turn_ms: 120_000,
            barge_in_ms: 400,
        }
    }
}

/// What a push of samples decided.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// The user started speaking: open the recording now.
    Start,
    /// The user finished their turn: transcribe and send it.
    End,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Quiet { onset: u32, gap: u32 },
    Talking { frames: u32, silent: u32 },
}

/// The turn detector. One per listening session.
#[derive(Debug)]
pub struct TurnDetector {
    timing: Timing,
    frame_len: usize,
    partial: Vec<f32>,
    floor: Option<f64>,
    echo: f64,
    busy_frames: u32,
    state: State,
}

fn frames_for(ms: u32) -> u32 {
    ms.div_ceil(FRAME_MS).max(1)
}

impl TurnDetector {
    pub fn new(rate: u32, timing: Timing) -> Self {
        TurnDetector {
            timing,
            frame_len: (rate as usize * FRAME_MS as usize / 1000).max(1),
            partial: Vec::new(),
            floor: None,
            echo: 0.0,
            busy_frames: 0,
            state: State::Quiet { onset: 0, gap: 0 },
        }
    }

    /// True while a turn is open.
    #[cfg(test)]
    pub fn talking(&self) -> bool {
        matches!(self.state, State::Talking { .. })
    }

    /// Forget any turn in progress, keeping what was learnt about the room.
    #[cfg(test)]
    pub fn reset(&mut self) {
        self.partial.clear();
        self.state = State::Quiet { onset: 0, gap: 0 };
    }

    /// Feed captured mono samples. `speaker_busy` is true while the
    /// read-aloud app is speaking. Returns the events, in order.
    pub fn push(&mut self, samples: &[f32], speaker_busy: bool) -> Vec<Event> {
        let mut events = Vec::new();
        self.partial.extend_from_slice(samples);
        let whole = self.partial.len() / self.frame_len * self.frame_len;
        let frames: Vec<f64> = self.partial[..whole]
            .chunks(self.frame_len)
            .map(|f| f.iter().map(|&s| (s as f64) * (s as f64)).sum::<f64>() / f.len() as f64)
            .collect();
        self.partial.drain(..whole);
        for energy in frames {
            if let Some(event) = self.frame(energy, speaker_busy) {
                events.push(event);
            }
        }
        events
    }

    fn frame(&mut self, energy: f64, speaker_busy: bool) -> Option<Event> {
        let floor = *self.floor.get_or_insert(energy.max(1e-12));
        let loud = energy > (floor * SPEECH_OVER_FLOOR).max(MIN_SPEECH);
        let learning = speaker_busy && loud && self.busy_frames < ECHO_LEARN_FRAMES;
        if !speaker_busy {
            self.busy_frames = 0;
            self.echo = 0.0;
        } else if learning {
            self.busy_frames += 1;
        }
        let speech = if !speaker_busy {
            loud
        } else {
            !learning && loud && energy > self.echo * BARGE_OVER_ECHO
        };

        match self.state {
            State::Quiet { onset, gap } => {
                if speaker_busy && !speech {
                    // What the microphone hears of the speakers: the recent
                    // loudest, decaying slowly.
                    self.echo = energy.max(self.echo * ECHO_DECAY);
                }
                if !loud {
                    self.floor =
                        Some((floor * (1.0 - FLOOR_ALPHA) + energy * FLOOR_ALPHA).max(1e-12));
                }
                if speech {
                    let onset = onset + 1;
                    let need = if speaker_busy {
                        frames_for(self.timing.barge_in_ms)
                    } else {
                        frames_for(self.timing.start_ms)
                    };
                    if onset >= need {
                        self.state = State::Talking {
                            frames: onset,
                            silent: 0,
                        };
                        return Some(Event::Start);
                    }
                    self.state = State::Quiet { onset, gap: 0 };
                } else if onset > 0 && gap < ONSET_GAP_FRAMES {
                    self.state = State::Quiet {
                        onset,
                        gap: gap + 1,
                    };
                } else {
                    self.state = State::Quiet { onset: 0, gap: 0 };
                }
                None
            }
            State::Talking { frames, silent } => {
                // Once the user holds the floor, the read-aloud app has been
                // told to stop, so plain loudness decides.
                let silent = if loud { 0 } else { silent + 1 };
                let frames = frames + 1;
                if silent >= frames_for(self.timing.end_ms)
                    || frames >= frames_for(self.timing.max_turn_ms)
                {
                    self.state = State::Quiet { onset: 0, gap: 0 };
                    return Some(Event::End);
                }
                self.state = State::Talking { frames, silent };
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 16_000;

    fn noise(ms: u32, amplitude: f32) -> Vec<f32> {
        // Deterministic pseudo-noise: a fixed LCG, so tests never flake.
        let mut x: u32 = 12345;
        (0..RATE * ms / 1000)
            .map(|_| {
                x = x.wrapping_mul(1_103_515_245).wrapping_add(12345);
                ((x >> 16) as f32 / 32768.0 - 1.0) * amplitude
            })
            .collect()
    }

    fn quiet(ms: u32) -> Vec<f32> {
        noise(ms, 0.002)
    }

    fn speech(ms: u32) -> Vec<f32> {
        noise(ms, 0.2)
    }

    fn feed(d: &mut TurnDetector, parts: &[Vec<f32>], busy: bool) -> Vec<Event> {
        parts.iter().flat_map(|p| d.push(p, busy)).collect()
    }

    #[test]
    fn a_sentence_then_a_pause_is_one_turn() {
        let mut d = TurnDetector::new(RATE, Timing::default());
        let events = feed(&mut d, &[quiet(1000), speech(2000), quiet(1200)], false);
        assert_eq!(events, vec![Event::Start, Event::End]);
    }

    #[test]
    fn a_short_pause_between_sentences_does_not_end_the_turn() {
        let mut d = TurnDetector::new(RATE, Timing::default());
        let events = feed(
            &mut d,
            &[
                quiet(500),
                speech(1500),
                quiet(500),
                speech(1500),
                quiet(1000),
            ],
            false,
        );
        assert_eq!(events, vec![Event::Start, Event::End]);
    }

    #[test]
    fn a_click_or_cough_does_not_open_a_turn() {
        let mut d = TurnDetector::new(RATE, Timing::default());
        let events = feed(&mut d, &[quiet(500), speech(60), quiet(1000)], false);
        assert!(events.is_empty());
        assert!(!d.talking());
    }

    #[test]
    fn steady_room_noise_never_opens_a_turn() {
        let mut d = TurnDetector::new(RATE, Timing::default());
        let events = feed(&mut d, &[noise(10_000, 0.03)], false);
        assert!(events.is_empty());
    }

    #[test]
    fn a_turn_starts_within_the_start_time() {
        let mut d = TurnDetector::new(RATE, Timing::default());
        feed(&mut d, &[quiet(500)], false);
        let mut started_after = None;
        for ms in (0..1000).step_by(20) {
            if d.push(&speech(20), false).contains(&Event::Start) {
                started_after = Some(ms + 20);
                break;
            }
        }
        assert_eq!(
            started_after,
            Some(160),
            "150 ms of speech, in 20 ms frames"
        );
    }

    #[test]
    fn a_turn_ends_after_the_pause_length() {
        let timing = Timing {
            end_ms: 600,
            ..Timing::default()
        };
        let mut d = TurnDetector::new(RATE, timing);
        feed(&mut d, &[quiet(500), speech(1000)], false);
        assert!(feed(&mut d, &[quiet(500)], false).is_empty());
        assert_eq!(feed(&mut d, &[quiet(200)], false), vec![Event::End]);
    }

    #[test]
    fn a_monologue_is_cut_at_the_longest_turn() {
        let timing = Timing {
            max_turn_ms: 3000,
            ..Timing::default()
        };
        let mut d = TurnDetector::new(RATE, timing);
        let events = feed(&mut d, &[quiet(500), speech(4000)], false);
        // Cut at 3 s; the speech that carries on opens the next turn.
        assert_eq!(events, vec![Event::Start, Event::End, Event::Start]);
    }

    #[test]
    fn the_speakers_alone_never_start_a_turn() {
        // Claude's voice reaching the microphone at a steady level.
        let mut d = TurnDetector::new(RATE, Timing::default());
        feed(&mut d, &[quiet(500)], false);
        // The app reports busy a moment before its audio starts.
        let mut events = feed(&mut d, &[quiet(800)], true);
        events.extend(feed(&mut d, &[noise(5000, 0.1)], true));
        assert!(events.is_empty(), "echo of the speakers opened a turn");
    }

    #[test]
    fn talking_over_the_speakers_starts_a_turn() {
        let mut d = TurnDetector::new(RATE, Timing::default());
        feed(&mut d, &[quiet(500)], false);
        assert!(feed(&mut d, &[noise(2000, 0.05)], true).is_empty());
        let events = feed(&mut d, &[noise(1000, 0.4)], true);
        assert_eq!(events, vec![Event::Start]);
    }

    #[test]
    fn barging_in_needs_more_speech_than_starting_in_silence() {
        let mut d = TurnDetector::new(RATE, Timing::default());
        feed(&mut d, &[quiet(500)], false);
        feed(&mut d, &[noise(2000, 0.05)], true);
        // 300 ms would start a turn in silence, but not over the speakers.
        assert!(feed(&mut d, &[noise(300, 0.4)], true).is_empty());
    }

    #[test]
    fn samples_arriving_in_odd_sizes_give_the_same_turns() {
        let audio: Vec<f32> = [quiet(700), speech(1500), quiet(1100)].concat();
        let mut whole = TurnDetector::new(RATE, Timing::default());
        let a = whole.push(&audio, false);
        let mut pieces = TurnDetector::new(RATE, Timing::default());
        let b: Vec<Event> = audio
            .chunks(333)
            .flat_map(|c| pieces.push(c, false))
            .collect();
        assert_eq!(a, b);
    }

    #[test]
    fn reset_drops_a_turn_in_progress() {
        let mut d = TurnDetector::new(RATE, Timing::default());
        feed(&mut d, &[quiet(500), speech(500)], false);
        assert!(d.talking());
        d.reset();
        assert!(!d.talking());
        assert!(feed(&mut d, &[quiet(2000)], false).is_empty());
    }
}
