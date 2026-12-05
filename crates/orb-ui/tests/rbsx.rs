//! `.rbsx` songs (ORB-338X): open one, save it as `.rbsx` again, and save it as
//! `.rbs`. The GENERATE settings come with the song either way; the lines the Reborn
//! does not own yet survive the `.rbsx` round-trip and go when the song is saved as
//! a plain `.rbs` (whose GENERATE settings ride in `RGEN` instead).

use std::sync::Arc;

use eframe::egui::{self, Pos2, RawInput, Rect, Vec2};
use orb_engine::tables::Tables;
use orb_player::{Audio, CALL_FRAMES};
use orb_ui::app::App;
use orb_ui::generate::Op;
use orb_ui::layout::{PANEL_H, PANEL_W};
use orb_ui::link::Link;
use orb_ui::menu::MENU_H;
use orb_ui::model::{LfoMode, LfoShape, Panel};
use orb_ui::rbsx::{self, Ogen};
use orb_ui::rgen::{GenState, LfoState};

struct Harness {
    ctx: egui::Context,
    app: App,
    audio: Audio,
    t: f64,
    _tmp: tempfile::TempDir,
}

impl Harness {
    /// The app with `bytes` open as a song file named `name`.
    fn open_bytes(name: &str, bytes: &[u8]) -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join(name);
        std::fs::write(&path, bytes).unwrap();
        let ctx = egui::Context::default();
        egui_extras::install_image_loaders(&ctx);
        let samples = rbm::standard::builtin_samples();
        let (link, audio) = Link::new(Arc::new(Tables::new()), Some(samples.clone()));
        let mut app = App::with_link(Panel::new(), link, None);
        app.samples = Some(samples);
        app.menu = true;
        app.open_song(&path);
        assert!(app.errors.is_empty(), "{:?}", app.errors);
        let mut h = Self {
            ctx,
            app,
            audio,
            t: 0.0,
            _tmp: tmp,
        };
        h.calls(3);
        h
    }

    fn frame(&mut self) {
        self.t += 0.016;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                Vec2::new(PANEL_W, PANEL_H + MENU_H),
            )),
            time: Some(self.t),
            ..Default::default()
        };
        let app = &mut self.app;
        let mut out = self.ctx.run_ui(input, |ui| app.show(ui));
        out.textures_delta.clear();
    }

    fn calls(&mut self, n: usize) {
        let mut buf = vec![0i16; 2 * CALL_FRAMES];
        for _ in 0..n {
            self.audio.render_i16(&mut buf);
            self.frame();
        }
    }
}

/// An `.rbsx`'s bytes: an empty song with an `OGEN` chunk holding `state` and lines
/// the Reborn does not own yet.
fn rbsx_bytes() -> (GenState, Ogen, Vec<u8>) {
    let mut state = GenState::default();
    state.scale_keys.set_scale(0, 1); // IONIAN
    state.scale_keys.set_key(0, 0); // C
    state.sel[Op::Random as usize][0] = [true, false, true, false, true];
    state.done[Op::Random as usize][0] = true;
    state.generated = [true, false];
    // 303 2's cutoff LFO is owned (rgen.rs), not a kept line: rate 90, amount 40,
    // tempo sync on, sample & hold
    state.lfo[1][0] = LfoState {
        rate: 90,
        amount: 40,
        mode: LfoMode {
            sync: true,
            shape: LfoShape::SampleHold,
        },
    };
    // the 909's FLIP face is owned too (rgen.rs): FLIP on, the kit line stays kept
    state.flip = [false, true];
    let ogen = Ogen {
        version: 2,
        extra: ["tr909.kit=PBE2"].iter().map(|s| s.to_string()).collect(),
    };
    let mut song = rbs::Song::empty();
    rbsx::attach(&mut song, &state, Some(&ogen));
    (state, ogen, song.write().unwrap())
}

#[test]
fn an_rbsx_opens_with_its_generate_settings_and_saves_back_as_an_rbsx() {
    let (state, ogen, bytes) = rbsx_bytes();
    let mut h = Harness::open_bytes("song.rbsx", &bytes);
    assert_eq!(
        h.app.gen_state(),
        state,
        "the OGEN chunk's GENERATE settings"
    );
    // Save as `.rbsx`: the chunk comes back with the settings and the kept lines.
    let path = h._tmp.path().join("saved.rbsx");
    h.app.save_to(&path);
    assert!(h.app.errors.is_empty(), "{:?}", h.app.errors);
    let saved = std::fs::read(&path).unwrap();
    let mut song = rbs::Song::parse(&saved).unwrap();
    assert!(song.rgen.is_none(), "an .rbsx keeps no RGEN chunk");
    let (back_state, back_ogen) = rbsx::split(&mut song).expect("an OGEN chunk");
    assert_eq!(back_state, state);
    assert_eq!(back_ogen, ogen);
    // And the saved file opens again with the same settings.
    let mut h2 = Harness::open_bytes("saved.rbsx", &saved);
    assert_eq!(h2.app.gen_state(), state);
    // Saving the `.rbsx` song as `.rbs`: the OGEN chunk goes, the GENERATE settings
    // ride in RGEN instead.
    let rbs = h2._tmp.path().join("saved.rbs");
    h2.app.save_to(&rbs);
    assert!(h2.app.errors.is_empty(), "{:?}", h2.app.errors);
    let mut song = rbs::Song::parse(&std::fs::read(&rbs).unwrap()).unwrap();
    assert!(song.unknown.iter().all(|u| u.tag != rbsx::TAG));
    let rgen = song.rgen.take().expect("an RGEN chunk");
    assert_eq!(orb_ui::rgen::decode(&rgen.lines), state);
}

#[test]
fn an_rbs_opens_and_saves_as_an_rbsx() {
    let (state, _, _) = rbsx_bytes();
    // a plain `.rbs` (the same song without its OGEN chunk) gains one on Save As.
    let mut song = rbs::Song::empty();
    song.rgen = Some(rbs::Rgen {
        lines: orb_ui::rgen::encode(&state),
    });
    let mut h = Harness::open_bytes("song.rbs", &song.write().unwrap());
    assert_eq!(h.app.gen_state(), state, "the RGEN chunk's settings");
    let path = h._tmp.path().join("saved.rbsx");
    h.app.save_to(&path);
    assert!(h.app.errors.is_empty(), "{:?}", h.app.errors);
    let mut saved = rbs::Song::parse(&std::fs::read(&path).unwrap()).unwrap();
    assert!(saved.rgen.is_none(), "an .rbsx keeps no RGEN chunk");
    let (back_state, back_ogen) = rbsx::split(&mut saved).expect("an OGEN chunk");
    assert_eq!(back_state, state);
    assert_eq!(back_ogen.version, rbsx::VERSION);
    assert!(back_ogen.extra.is_empty(), "no lines were kept");
}
