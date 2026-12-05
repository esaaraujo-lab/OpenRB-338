//! The 3-M4T1C wave editor, headless: the Edit menu item and `open_wave_editor` open
//! it on the selected lane; the lane buttons switch it; it closes from its close
//! button. The trim itself is pinned by the engine (`the_trim_plays_only_the_trimmed_region`)
//! and the SMPL chunk by `rbs`
//! (`smpl_v2_round_trips_trim_and_enabled_and_v1_parses_with_defaults`).

use std::sync::{Arc, OnceLock};

use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
use orb_engine::tables::Tables;
use orb_player::{Audio, CALL_FRAMES};
use orb_ui::app::App;
use orb_ui::layout::{PANEL_H, PANEL_W};
use orb_ui::link::Link;
use orb_ui::menu::{Cmd, MENU_H};
use orb_ui::model::Panel;
use orb_ui::settings::Settings;

fn tables() -> Arc<Tables> {
    static T: OnceLock<Arc<Tables>> = OnceLock::new();
    T.get_or_init(|| Arc::new(Tables::new())).clone()
}

struct Harness {
    ctx: egui::Context,
    app: App,
    audio: Audio,
    time: f64,
}

impl Harness {
    /// The app with the menu bar and a new song, in a window as high as the panel and the bar.
    fn new() -> Self {
        let ctx = egui::Context::default();
        egui_extras::install_image_loaders(&ctx);
        let samples = rbm::standard::builtin_samples();
        let (link, audio) = Link::new(tables(), Some(samples.clone()));
        let mut app = App::with_link(Panel::new(), link, None);
        app.samples = Some(samples);
        app.menu = true;
        let mut h = Self {
            ctx,
            app,
            audio,
            time: 0.0,
        };
        h.calls(1);
        h
    }

    fn frame(&mut self, mut events: Vec<Event>) {
        self.time += 0.016;
        events.insert(0, Event::ModifiersChanged(Modifiers::NONE));
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                Vec2::new(PANEL_W, PANEL_H + MENU_H),
            )),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let app = &mut self.app;
        let mut out = self.ctx.run_ui(input, |ui| app.show(ui));
        out.textures_delta.clear();
    }

    /// `n` engine calls, then a UI frame that takes the snapshot.
    fn calls(&mut self, n: usize) {
        let mut out = vec![0i16; 2 * CALL_FRAMES];
        for _ in 0..n {
            self.audio.render_i16(&mut out);
        }
        self.frame(vec![]);
    }

    fn button(p: Pos2, pressed: bool) -> Event {
        Event::PointerButton {
            pos: p,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        }
    }

    fn click(&mut self, p: Pos2) {
        self.frame(vec![Event::PointerMoved(p)]);
        self.frame(vec![Self::button(p, true)]);
        self.frame(vec![Self::button(p, false)]);
    }
}

#[test]
fn the_wave_editor_opens_on_the_selected_lane_and_its_buttons_switch_it() {
    let mut h = Harness::new();
    // the selected instrument is SD (lane 1): the editor opens on it
    h.app.panel.sampler_inst = 2;
    h.app.open_wave_editor();
    h.frame(vec![]);
    let e = h.app.wave_editor();
    assert!(e.open);
    assert_eq!(e.lane, 1);
    assert!(h.app.wave_editor_window().is_some());
    // the lane buttons are drawn; SD's is the selected one
    let sd = h.app.wave_editor_hit("SD").expect("the SD lane button");
    let bd = h.app.wave_editor_hit("BD").expect("the BD lane button");
    assert_ne!(sd, bd);
    // a click on BD switches the lane
    h.click(bd.center());
    h.frame(vec![]);
    assert_eq!(h.app.wave_editor().lane, 0);
    assert!(h.app.wave_editor().open, "a lane switch keeps it open");
}

#[test]
fn the_edit_menu_item_opens_the_wave_editor_after_the_drum_editors() {
    let mut h = Harness::new();
    // the Edit menu: found along the bar, the wave editor's item clicked
    let mut found = None;
    for x in (6..300).step_by(4) {
        egui::Popup::close_all(&h.ctx);
        h.click(Pos2::new(x as f32, MENU_H / 2.0));
        h.frame(vec![]);
        if let Some((r, on)) = h.app.edit_item("3-M4T1C Wave Editor...") {
            found = Some((r, on));
            break;
        }
    }
    let (r, enabled) = found.expect("the Edit menu has the item");
    assert!(enabled);
    // after the drum editors' items (the 909's is the last of them)
    let (r909, _) = h
        .app
        .edit_item("909 Pattern Editor...")
        .expect("the 909's item");
    assert!(
        r.top() > r909.top(),
        "the wave editor's item is after the 909's"
    );
    h.click(r.center());
    h.frame(vec![]);
    assert!(h.app.wave_editor().open);
    assert_eq!(h.app.wave_editor().lane, 0, "the AC pad shows BD");
}

#[test]
fn cmd_wave_editor_opens_it_and_it_closes() {
    let mut h = Harness::new();
    h.app.command(Cmd::WaveEditor);
    h.frame(vec![]);
    assert!(h.app.wave_editor().open);
    assert!(h.app.wave_editor_window().is_some());
    // the close button closes it
    let w = h.app.wave_editor_window().unwrap();
    let close = Pos2::new(w.right() - 14.0, w.top() + 12.0);
    h.click(close);
    h.frame(vec![]);
    assert!(!h.app.wave_editor().open);
    assert!(h.app.wave_editor_window().is_none());
}
