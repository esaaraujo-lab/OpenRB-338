//! The note of a 303 key in pitch mode, heard (the ORB-338X fork's `audition.rs`): the
//! original makes no sound when a key is pressed, the note is heard only when its step plays.
//! Here, while the song is stopped, a key pressed in pitch mode is played once: the song as
//! the panel shows it is loaded into a second engine of its own, the 303's selected pattern
//! there gets the note on its first step and rests after it, every other mixer channel is
//! muted, and half a second of pattern-mode playback is rendered. The player plays that as
//! its preview sample (the one the mod's startup sound uses), mixed after the song, so the
//! song and the running engine are not touched.
//!
//! (The fork's drum audition, `render_drum`/`audition_drum`, is not ported: the Reborn
//! already hears a drum machine's instrument buttons, `app.rs` and `drum_editor.rs`.)

use std::sync::Arc;

use orb_engine::frame::export::REALTIME_FRAMES;
use orb_engine::frame::{Activation, Devices, Engine};
use orb_engine::song::{Device, Song};
use orb_engine::tables::Tables;

use crate::app::App;
use crate::model::Step303;

/// How long the heard note is, in frames (44100 a second): the step and the tail of its decay.
pub const FRAMES: usize = 26_460;

/// `engine`'s pattern-mode playback from the start, `frames` long, mono (left and right
/// averaged).
fn play_mono(engine: &mut Engine, frames: usize) -> Vec<i16> {
    engine.locate(0);
    engine.play();
    let mut buf = vec![0i16; 2 * REALTIME_FRAMES];
    let mut out = Vec::with_capacity(frames);
    while out.len() < frames {
        let n = REALTIME_FRAMES.min(frames - out.len());
        engine.render(&mut buf, n);
        out.extend(
            buf[..2 * n]
                .as_chunks::<2>()
                .0
                .iter()
                .map(|[l, r]| ((*l as i32 + *r as i32) / 2) as i16),
        );
    }
    engine.stop();
    out
}

/// Renders 303 `synth`'s `step` as the first step of its pattern `pattern` of `song`, the other
/// channels muted: mono int16 (left and right averaged), [`FRAMES`] long. None when the engine
/// refuses the song.
pub fn render_note(
    tables: Arc<Tables>,
    song: &Song,
    synth: usize,
    pattern: u8,
    step: Step303,
) -> Option<Vec<i16>> {
    // a 303 plays no drum sample: the engine's silent placeholders are enough
    let mut engine = Engine::new(tables, Devices::implemented(None));
    engine.load(song).ok()?;
    engine.activate(Activation::ReplacesCurrent {
        current_playing: false,
    });
    engine.stop();
    engine.set_song_mode(0);
    // a song file may hold a selection past 31 (the panel and the player keep 31): the
    // other rows tick too, and their arrays have 32 patterns
    for d in [
        Device::Tb303_1,
        Device::Tb303_2,
        Device::Tr808,
        Device::Tr909,
    ] {
        if song.device_payload(d)[1] > 31 {
            engine.device_param(d, 1, 31);
        }
    }
    let dev = if synth == 0 {
        Device::Tb303_1
    } else {
        Device::Tb303_2
    };
    // the note on step 1, rests after it, in a pattern long enough not to repeat it
    let bytes = |s: Step303, rest: bool| {
        [
            s.note,
            s.slide as u8,
            s.accent as u8,
            s.up as u8,
            s.down as u8,
            rest as u8,
        ]
    };
    for s in 0..16u8 {
        let b = if s == 0 {
            bytes(step, false)
        } else {
            bytes(Step303::default(), true)
        };
        engine.step(dev, pattern, s, &b);
    }
    engine.pattern_field(dev, pattern, 1, 16);
    engine.device_param(dev, 1, pattern);
    for c in 0..4u8 {
        engine.mixer_channel(c, 0, (c as usize == synth) as u8);
    }
    Some(play_mono(&mut engine, FRAMES))
}

impl App {
    /// The song as the panel shows it, for the engine of a heard note.
    fn audition_song(&mut self) -> Option<Song> {
        let bytes = self.song_bytes().ok()?;
        let parsed = rbs::Song::parse(&bytes).ok()?;
        orb_engine::load::convert(&parsed).ok()
    }

    /// A 303 key pressed this frame ([`crate::model::Panel::audition`]): heard while there is a
    /// player; in pitch mode only while the song is stopped, out of it at any time.
    pub(crate) fn audition_step(&mut self) {
        let Some((synth, pattern, step, any_time)) = self.panel.audition.take() else {
            return;
        };
        if (self.panel.transport.playing && !any_time) || self.link.is_none() {
            return;
        }
        let note = self.panel.synth[synth].patterns[pattern as usize][step];
        self.audition_note(synth, pattern, note);
    }

    /// 303 `synth`'s note `note`, heard (a key of the notes' window, notes.rs).
    pub(crate) fn audition_note(&mut self, synth: usize, pattern: u8, note: Step303) {
        if self.link.is_none() {
            return;
        }
        let Some(song) = self.audition_song() else {
            return;
        };
        let tables = self
            .audition_tables
            .get_or_insert_with(|| Arc::new(Tables::new()))
            .clone();
        if let (Some(audio), Some(link)) = (
            render_note(tables, &song, synth, pattern, note),
            &mut self.link,
        ) {
            link.preview(&audio);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song() -> Song {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/songs/shipped/Silent Default Song.rbs");
        let parsed = rbs::Song::parse(&std::fs::read(p).unwrap()).unwrap();
        orb_engine::load::convert(&parsed).unwrap()
    }

    fn peak(a: &[i16]) -> i32 {
        a.iter().map(|&s| (s as i32).abs()).max().unwrap_or(0)
    }

    #[test]
    fn a_303_key_renders_its_note() {
        let tables = Arc::new(Tables::new());
        let song = song();
        let step = Step303 {
            note: 48,
            ..Step303::default()
        };
        let heard = render_note(tables.clone(), &song, 0, 0, step).unwrap();
        assert_eq!(heard.len(), FRAMES);
        assert!(peak(&heard) > 1000, "peak {}", peak(&heard));
        // another note sounds different
        let other = render_note(
            tables,
            &song,
            0,
            0,
            Step303 {
                note: 60,
                ..Step303::default()
            },
        )
        .unwrap();
        assert_ne!(heard, other);
    }
}
