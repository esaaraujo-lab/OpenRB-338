//! The Reborn AI screen (Phase 1: the 303): opening it from the Edit menu,
//! generating a track from its button, and the generated track playing
//! (rendered through the engine, non-silent, the right length).

use std::sync::Arc;

use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, RawInput, Rect};
use orb_engine::frame::export::export_song;
use orb_engine::frame::{Devices, Engine};
use orb_engine::tables::Tables;
use orb_ui::ai_screen::pattern_bytes;
use orb_ui::app::App;
use orb_ui::document;
use orb_ui::menu::Cmd;
use orb_ui::model::Panel;

struct Harness {
    ctx: egui::Context,
    app: App,
    time: f64,
    pos: Pos2,
}

impl Harness {
    fn new() -> Self {
        let ctx = egui::Context::default();
        egui_extras::install_image_loaders(&ctx);
        let mut h = Self {
            ctx,
            app: App::new(Panel::new(), None),
            time: 0.0,
            pos: Pos2::ZERO,
        };
        h.frame(vec![]);
        h
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.time += 0.016;
        let mut events = events;
        events.insert(0, Event::ModifiersChanged(Modifiers::NONE));
        let size = self.app.skin_size();
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let app = &mut self.app;
        let mut out = self.ctx.run_ui(input, |ui| app.show(ui));
        out.textures_delta.clear();
    }

    fn move_to(&mut self, p: Pos2) {
        self.pos = p;
        self.frame(vec![Event::PointerMoved(p)]);
    }

    fn click_at(&mut self, p: Pos2) {
        self.move_to(p);
        let pos = self.pos;
        self.frame(vec![Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        }]);
        self.frame(vec![Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }]);
    }

    /// A new song, open and settled.
    fn new_song(&mut self) {
        self.app.command(Cmd::New);
        self.frame(vec![]);
        self.frame(vec![]);
        assert!(self.app.link.is_some(), "a new song has a link");
    }

    /// The composed song: what Save would write.
    fn composed(&self) -> rbs::Song {
        document::compose(
            &self.app.doc.source,
            &self.app.panel,
            self.app.link.as_ref().unwrap(),
            &self.app.doc.mod_name,
            &self.app.modules,
        )
    }
}

#[test]
fn opens_from_the_edit_menu() {
    let mut h = Harness::new();
    h.new_song();
    h.app.command(Cmd::AiScreen);
    h.frame(vec![]);
    assert!(h.app.ai_open(), "the AI window opens");
}

#[test]
fn generate_from_the_button_installs_the_track() {
    let mut h = Harness::new();
    h.new_song();
    h.app.ai.seed = 42;
    h.app.command(Cmd::AiScreen);
    h.frame(vec![]);
    let hit = h
        .app
        .ai_hit("generate")
        .expect("the Generate button is drawn");
    h.click_at(hit.center());
    h.frame(vec![]);
    assert!(
        h.app
            .ai_status()
            .is_some_and(|s| s.contains("Track generated")),
        "status: {:?}",
        h.app.ai_status()
    );
    let track = h.app.ai.generated.clone().expect("a track was generated");
    // The patterns are in the 303's slots 0..2.
    let link = h.app.link.as_ref().unwrap();
    for (i, p) in track.patterns.iter().enumerate() {
        assert_eq!(
            link.pattern(0, i as u8).to_vec(),
            pattern_bytes(p).to_vec(),
            "pattern slot {i} holds the generated pattern"
        );
    }
    // The arrangement is the 303's track: a pattern change on every bar line.
    let song = h.composed();
    let events = &song.tracks[1].events;
    let changes: Vec<(u32, u8)> = events
        .iter()
        .filter(|e| e.ctrl == 1)
        .map(|e| (e.pos, e.value))
        .collect();
    assert_eq!(changes.len(), 16, "one pattern change per bar: {changes:?}");
    assert_eq!(changes[7], (224, 2), "bar 8 is the fill");
    assert_eq!(changes[15], (480, 2), "bar 16 is the fill");
    assert_eq!(changes[2], (64, 1), "bar 3 is the variation");
    // The 303's volume rides in the mixer track: its level and pan at tick 0.
    let mixer = &song.tracks[0].events;
    assert!(
        mixer
            .iter()
            .any(|e| e.pos == 0 && e.ctrl == 6 && e.value == 127),
        "mixer: 303-1 level at tick 0: {mixer:?}"
    );
    assert!(
        mixer
            .iter()
            .any(|e| e.pos == 0 && e.ctrl == 7 && e.value == 64),
        "mixer: 303-1 pan at tick 0: {mixer:?}"
    );
    assert_eq!(song.glob.song_mode, 1);
    assert_eq!(song.glob.tempo, 132000);
    assert!(h.app.doc.modified, "the song is marked modified");
}

#[test]
fn generated_track_plays() {
    let mut h = Harness::new();
    h.new_song();
    h.app.ai.seed = 42;
    assert!(
        h.app.ai_generate(),
        "generate applies: {:?}",
        h.app.ai_status()
    );
    let song = h.composed();
    let engine_song = orb_engine::load::convert(&song).expect("the song loads");
    let mut engine = Engine::new(Arc::new(Tables::new()), Devices::implemented(None));
    let samples = export_song(&mut engine, &engine_song, 0).expect("renders");
    // 16 bars at 132 BPM, stereo i16.
    let frames = samples.len() / 2;
    let want = 16.0 * 4.0 * 60.0 / 132.0 * 44100.0;
    assert!(
        (frames as f64 - want).abs() < want * 0.05,
        "frames {frames}, want {want:.0}"
    );
    let max = samples.iter().map(|s| s.abs()).max().unwrap_or(0);
    assert!(max > 1000, "the track sounds: max {max}");
    // The second half sounds too: it plays through the track, not one note.
    let half = samples.len() / 2;
    let max_late = samples[half..].iter().map(|s| s.abs()).max().unwrap_or(0);
    assert!(
        max_late > 1000,
        "the track still sounds late: max {max_late}"
    );
}
