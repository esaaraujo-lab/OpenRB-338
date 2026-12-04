//! The Reborn AI screen (Phase 1: the 303): a floating window that generates
//! a complete 303 track -- patterns plus their alternation -- and installs it
//! in the open song, so Play plays the whole track from the start.
//!
//! The window opens on the 303 the user chooses (303-1 or 303-2; the 808 and
//! the 909 come in Phase 2). Generate writes the three patterns into the
//! 303's pattern slots through [`crate::app::App::write_pattern`], installs
//! the arrangement as the 303's track events (the timbre at tick 0, a pattern
//! change on every bar line), rebuilds the engine from the composed song and
//! reloads it: the song stops, and Play plays the generated track. The VST
//! has no AI (the user's order, 2026-12-04): this window never opens in a
//! plugin's editor.

use egui::{Context, Ui, vec2};
use orb_engine::ai::{self, Ai303Request, Ai303Track};
use orb_engine::seq::Event as TrackEvent;
use orb_engine::song::Pattern303;

use crate::app::App;
use crate::document;

/// The keys, C to B.
pub const KEYS: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];

/// The 98 bytes of a 303 pattern: the shuffle flag, the length, 16 steps of
/// note, slide, accent, up, down and rest.
pub fn pattern_bytes(p: &Pattern303) -> [u8; 98] {
    let mut b = [0u8; 98];
    b[0] = p.shuffle;
    b[1] = p.length;
    for (s, step) in p.steps.iter().enumerate() {
        let o = 2 + 6 * s;
        b[o..o + 6].copy_from_slice(&[
            step.note,
            step.slide,
            step.accent,
            step.up,
            step.down,
            step.rest,
        ]);
    }
    b
}

/// The state of the AI window.
#[derive(Clone)]
pub struct AiScreen {
    /// Whether the window is open.
    pub open: bool,
    /// The 303 the window generates for: 0 is 303-1, 1 is 303-2.
    pub target: usize,
    /// The index into [`ai::STYLES`].
    pub style: usize,
    /// The key: 0 C .. 11 B.
    pub root: u8,
    /// 0 is the style's tempo; else the BPM.
    pub bpm: u32,
    /// The bars of the track.
    pub bars: u8,
    /// The deterministic seed.
    pub seed: u64,
    /// 0..=1: how many steps sound.
    pub density: f32,
    /// 0..=1: how much the variation changes the main line.
    pub variation: f32,
    /// The generated track, when one was generated.
    pub generated: Option<Ai303Track>,
    /// Which generated pattern the grid shows: 0 A, 1 B, 2 the fill.
    pub show_pattern: usize,
    /// The last generate's outcome, for the status line.
    pub status: Option<String>,
}

impl Default for AiScreen {
    fn default() -> Self {
        Self {
            open: false,
            target: 0,
            style: 0,
            root: 9,
            bpm: 0,
            bars: 16,
            seed: 0,
            density: 0.75,
            variation: 0.5,
            generated: None,
            show_pattern: 0,
            status: None,
        }
    }
}

/// What the window asks for.
enum AiAct {
    None,
    Generate,
}

impl App {
    /// Opens the AI window on 303 `k` (0 or 1). Nothing without a song.
    pub fn open_ai_screen(&mut self, k: usize) {
        if self.link.is_none() {
            return;
        }
        self.ai.target = k.min(1);
        self.ai.open = true;
    }

    /// The last generate's status, for the tests.
    pub fn ai_status(&self) -> Option<&str> {
        self.ai.status.as_deref()
    }

    /// Whether the AI window is open, for the tests.
    pub fn ai_open(&self) -> bool {
        self.ai.open
    }

    /// Where the window drew its button or value `name` last ("generate",
    /// "target", "style", ...), for the tests' clicks.
    pub fn ai_hit(&self, name: &str) -> Option<egui::Rect> {
        self.ai_hits.get(name).copied()
    }

    /// Generates the track of the window's settings and installs it in the
    /// open song. False without a song or when the engine refuses the song.
    pub fn ai_generate(&mut self) -> bool {
        if self.link.is_none() {
            self.ai.status = Some("No song open.".to_string());
            return false;
        }
        let style = ai::STYLES[self.ai.style.min(ai::STYLES.len() - 1)];
        let req = Ai303Request {
            style: style.name,
            root: self.ai.root,
            bpm: self.ai.bpm,
            bars: self.ai.bars,
            seed: self.ai.seed,
            density: self.ai.density,
            variation: self.ai.variation,
            fill_every: 8,
        };
        let Some(track) = ai::generate_303(&req) else {
            self.ai.status = Some("The generator refused the settings.".into());
            return false;
        };
        self.ai_apply(&track)
    }

    /// Installs `track` in the open song on the window's target 303: the
    /// patterns go into slots 0..2, the arrangement becomes the 303's track
    /// (the timbre at tick 0, a pattern change on every bar line), the engine
    /// is rebuilt from the composed song and reloaded. The song stops; Play
    /// plays the generated track from the start.
    pub fn ai_apply(&mut self, track: &Ai303Track) -> bool {
        if self.link.is_none() {
            return false;
        }
        let target = self.ai.target.min(1);
        let style = track.style;
        // The patterns, through the same whole-pattern write as the editor.
        for (i, p) in track.patterns.iter().enumerate() {
            let bytes = pattern_bytes(p);
            self.write_pattern(target, i as u8, &bytes, "AI Generate");
        }
        // The transport follows the track: song mode, its tempo, its loop.
        self.panel.transport.song_mode = true;
        self.panel.transport.tempo = (track.bpm * 1000) as i32;
        self.panel.transport.looping = true;
        self.panel.transport.loop_start = 0;
        self.panel.transport.loop_end = track.arrangement.len() as i32 * 768;
        // The arrangement as the 303's track events.
        let mut tracks: [Vec<TrackEvent>; 9] = self
            .link
            .as_ref()
            .unwrap()
            .loaded_tracks()
            .to_vec()
            .try_into()
            .unwrap();
        let mut events = vec![
            TrackEvent {
                tick: 0,
                ctrl: 1,
                value: track.arrangement[0],
            },
            TrackEvent {
                tick: 0,
                ctrl: 0,
                value: 1,
            },
            TrackEvent {
                tick: 0,
                ctrl: 2,
                value: style.tune,
            },
            TrackEvent {
                tick: 0,
                ctrl: 3,
                value: style.cutoff,
            },
            TrackEvent {
                tick: 0,
                ctrl: 4,
                value: style.resonance,
            },
            TrackEvent {
                tick: 0,
                ctrl: 5,
                value: style.env_mod,
            },
            TrackEvent {
                tick: 0,
                ctrl: 6,
                value: style.decay,
            },
            TrackEvent {
                tick: 0,
                ctrl: 7,
                value: style.accent,
            },
            TrackEvent {
                tick: 0,
                ctrl: 8,
                value: style.waveform,
            },
        ];
        for (bar, &slot) in track.arrangement.iter().enumerate().skip(1) {
            events.push(TrackEvent {
                tick: bar as i32 * 768,
                ctrl: 1,
                value: slot,
            });
        }
        tracks[1 + target] = events;
        // The target's mixer channel rides in the mixer track, so the
        // generated track carries the 303's volume too: its level and pan as
        // the song has them (the AI does not remix the song).
        let ch = target + 1;
        let level = self
            .panel
            .value(&format!("mixer{ch}.level"))
            .map(|v| v as u8)
            .unwrap_or(127);
        let pan = self
            .panel
            .value(&format!("mixer{ch}.pan"))
            .map(|v| v as u8)
            .unwrap_or(64);
        let level_ctrl = 6 + 6 * target as u8;
        let pan_ctrl = 7 + 6 * target as u8;
        let mut mixer = tracks[0].clone();
        mixer.retain(|e| !(e.tick == 0 && (e.ctrl == level_ctrl || e.ctrl == pan_ctrl)));
        mixer.push(TrackEvent {
            tick: 0,
            ctrl: level_ctrl,
            value: level,
        });
        mixer.push(TrackEvent {
            tick: 0,
            ctrl: pan_ctrl,
            value: pan,
        });
        mixer.sort_by_key(|e| e.tick);
        tracks[0] = mixer;
        let mut song = document::compose(
            &self.doc.source,
            &self.panel,
            self.link.as_ref().unwrap(),
            &self.doc.mod_name,
            &self.modules,
        );
        document::set_engine_tracks(&mut song, &tracks);
        let engine_song = match orb_engine::load::convert(&song) {
            Ok(s) => s,
            Err(e) => {
                self.ai.status = Some(format!("The song did not load: {e:?}"));
                return false;
            }
        };
        let engine = match self.link.as_mut().unwrap().rebuild_song(&engine_song) {
            Ok(e) => e,
            Err(e) => {
                self.ai.status = Some(format!("The engine refused it: {e:?}"));
                return false;
            }
        };
        self.link.as_mut().unwrap().reload(engine, &mut self.panel);
        // The panel's knobs show the generated timbre.
        for (name, value) in [
            ("tune", style.tune),
            ("cutoff", style.cutoff),
            ("reso", style.resonance),
            ("envmod", style.env_mod),
            ("decay", style.decay),
            ("accent", style.accent),
            ("wave", style.waveform),
        ] {
            self.panel
                .adopt(&format!("tb303_{}.{}", target + 1, name), value as i32);
        }
        self.doc.source = song;
        self.doc.modified = true;
        self.ai.generated = Some(track.clone());
        self.ai.show_pattern = 0;
        self.ai.status = Some(format!(
            "Track generated: {} {} ({} BPM), {} bars, seed {}. Press Play.",
            style.name,
            KEYS[self.ai.root as usize],
            track.bpm,
            track.arrangement.len(),
            self.ai.seed
        ));
        true
    }

    /// Draws the AI window when it is open.
    pub(crate) fn ai_screen_ui(&mut self, ctx: &Context) {
        if !self.ai.open {
            return;
        }
        if self.link.is_none() {
            self.ai.open = false;
            return;
        }
        self.ai_hits.clear();
        let mut open = true;
        let mut act = AiAct::None;
        egui::Window::new("Reborn AI — 303")
            .open(&mut open)
            .resizable(true)
            .default_size(vec2(560.0, 430.0))
            .show(ctx, |ui| {
                act = self.ai_window_ui(ui);
            });
        if !open {
            self.ai.open = false;
        }
        if let AiAct::Generate = act {
            self.ai_generate();
        }
    }

    /// The window's contents. Returns what it asks for.
    fn ai_window_ui(&mut self, ui: &mut Ui) -> AiAct {
        let mut act = AiAct::None;
        ui.horizontal(|ui| {
            ui.label("Instrument:");
            for (k, name) in [(0, "303-1"), (1, "303-2")] {
                if ui.radio(self.ai.target == k, name).clicked() {
                    self.ai.target = k;
                }
            }
            ui.label("808 and 909 come in Phase 2.");
        });
        ui.horizontal(|ui| {
            ui.label("Style:");
            let style = ai::STYLES[self.ai.style.min(ai::STYLES.len() - 1)].name;
            egui::ComboBox::from_id_salt("ai-style")
                .selected_text(style)
                .show_ui(ui, |ui| {
                    for (i, s) in ai::STYLES.iter().enumerate() {
                        ui.selectable_value(&mut self.ai.style, i, s.name);
                    }
                });
            ui.label("Key:");
            egui::ComboBox::from_id_salt("ai-key")
                .selected_text(KEYS[self.ai.root as usize])
                .show_ui(ui, |ui| {
                    for (i, k) in KEYS.iter().enumerate() {
                        ui.selectable_value(&mut self.ai.root, i as u8, *k);
                    }
                });
        });
        ui.horizontal(|ui| {
            ui.label("Tempo:");
            ui.add(
                egui::DragValue::new(&mut self.ai.bpm)
                    .range(0..=240)
                    .suffix(" BPM (0 = style)"),
            );
            ui.label("Bars:");
            ui.add(egui::Slider::new(&mut self.ai.bars, 4..=32));
            ui.label("Seed:");
            ui.add(egui::DragValue::new(&mut self.ai.seed).range(0..=u64::MAX));
        });
        ui.horizontal(|ui| {
            ui.label("Density:");
            ui.add(egui::Slider::new(&mut self.ai.density, 0.0..=1.0));
            ui.label("Variation:");
            ui.add(egui::Slider::new(&mut self.ai.variation, 0.0..=1.0));
        });
        // The target's mixer channel, as the song has it: the generated track
        // carries its level and pan in the mixer track (the AI does not remix
        // the song); the effects stay as the song has them (Phase 1).
        let ch = self.ai.target + 1;
        let level = self
            .panel
            .value(&format!("mixer{ch}.level"))
            .map(|v| v.to_string())
            .unwrap_or_default();
        let pan = self
            .panel
            .value(&format!("mixer{ch}.pan"))
            .map(|v| v.to_string())
            .unwrap_or_default();
        ui.label(format!(
            "Mixer channel {ch}: level {level}, pan {pan} \
            (carried in the generated track; effects unchanged)."
        ));
        let r = ui.button("Generate track");
        self.ai_hits.insert("generate".into(), r.rect);
        if r.clicked() {
            act = AiAct::Generate;
        }
        if let Some(status) = &self.ai.status {
            ui.label(status.clone());
        }
        if let Some(track) = self.ai.generated.clone() {
            ui.separator();
            ui.label("Arrangement (slot per bar: A main, B variation, F fill):");
            let slots: Vec<String> = track
                .arrangement
                .iter()
                .map(|&s| ["A", "B", "F"][s as usize].to_string())
                .collect();
            ui.label(slots.join(" "));
            ui.horizontal(|ui| {
                ui.label("Pattern:");
                for (i, name) in ["A", "B", "F"].iter().enumerate() {
                    ui.radio_value(&mut self.ai.show_pattern, i, *name);
                }
            });
            let pat = &track.patterns[self.ai.show_pattern.min(2)];
            ui.label(format!(
                "Pattern {} ({} steps):",
                ["A", "B", "F"][self.ai.show_pattern.min(2)],
                pat.length
            ));
            let notes: Vec<String> = pat
                .steps
                .iter()
                .take(pat.length as usize)
                .map(|s| {
                    if s.rest == 1 {
                        "-".to_string()
                    } else {
                        format!(
                            "{}{}{}{}",
                            s.note,
                            if s.slide == 1 { "s" } else { "" },
                            if s.accent == 1 { "a" } else { "" },
                            if s.up == 1 {
                                "^"
                            } else if s.down == 1 {
                                "v"
                            } else {
                                ""
                            }
                        )
                    }
                })
                .collect();
            ui.label(notes.join(" "));
            ui.label(format!(
                "Timbre: cutoff {} reso {} envmod {} decay {} \
                accent {} wave {} ({}).",
                track.style.cutoff,
                track.style.resonance,
                track.style.env_mod,
                track.style.decay,
                track.style.accent,
                if track.style.waveform == 0 {
                    "saw"
                } else {
                    "square"
                },
                track.style.name
            ));
        }
        act
    }
}
