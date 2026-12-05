//! The widgets' interaction and the art through egui, headless: synthetic pointer events are
//! run through `App::show` frame by frame on the panel at 1:1 (window 624 x 740 points,
//! so panel pixels are screen points), and the SVG parts are loaded and rasterized by
//! egui_extras' loader at 1x, 2x and 3x.

use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
use orb_ui::app::App;
use orb_ui::art;
use orb_ui::layout::{self, PANEL_H, PANEL_W};
use orb_ui::menu::Cmd;
use orb_ui::model::{BAR, Event as Out, Panel};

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
        self.frame_mods(events, Modifiers::NONE);
    }

    fn frame_mods(&mut self, mut events: Vec<Event>, modifiers: Modifiers) {
        self.time += 0.016;
        events.insert(0, Event::ModifiersChanged(modifiers));
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(PANEL_W, PANEL_H))),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let app = &mut self.app;
        let mut out = self.ctx.run_ui(input, |ui| app.show(ui));
        out.textures_delta.clear();
    }

    /// The center of a control, panel pixels = points.
    fn center(id: &str) -> Pos2 {
        // `tb303_N.accent` names a knob only in the modern skin (the flag is
        // `tb303_N.accent_flag`): the button is meant here only via `center_of`.
        let c = layout::controls().into_iter().find(|c| c.id == id).unwrap();
        Pos2::new(c.x + c.w / 2.0, c.y + c.h / 2.0)
    }

    fn center_of(kind: &str, id: &str) -> Pos2 {
        let c = layout::controls()
            .into_iter()
            .find(|c| c.id == id && c.kind == kind)
            .unwrap();
        Pos2::new(c.x + c.w / 2.0, c.y + c.h / 2.0)
    }

    fn move_to(&mut self, p: Pos2) {
        self.pos = p;
        self.frame(vec![Event::PointerMoved(p)]);
    }

    fn down(&mut self, mods: Modifiers) {
        let pos = self.pos;
        self.frame_mods(
            vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: mods,
            }],
            mods,
        );
    }

    fn up(&mut self) {
        let pos = self.pos;
        self.frame(vec![Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }]);
    }

    fn click(&mut self, id: &str) {
        self.move_to(Self::center(id));
        self.down(Modifiers::NONE);
        self.up();
    }

    fn double_click(&mut self, p: Pos2) {
        // two clicks at the same place, frames apart: well inside egui's double-click
        // delay (0.3 s), so the second release counts as a double-click
        self.move_to(p);
        self.down(Modifiers::NONE);
        self.up();
        self.down(Modifiers::NONE);
        self.up();
    }

    /// Frames with no input (0.016 s each): a pause past egui's double-click delay, so
    /// the next clicks count as a fresh double-click and not a triple-click.
    fn wait(&mut self, n: usize) {
        for _ in 0..n {
            self.frame(vec![]);
        }
    }

    /// The row's sections, in the table.
    fn row_sections(row: usize) -> &'static [&'static str] {
        match row {
            0 => &["pattern1", "focus1", "tb303_1", "mix303_1"],
            1 => &["pattern2", "focus2", "tb303_2", "mix303_2"],
            2 => &["pattern3", "focus3", "tr808"],
            3 => &["pattern4", "focus4", "tr909"],
            _ => &["pattern_s3m", "focus_s3m", "ondamoler", "mixs3m"],
        }
    }

    /// The focused row's bounding box in the table (the focus mode's layout size and
    /// origin): every row of the row's sections, backgrounds and layers included.
    fn focus_bbox(row: usize) -> Rect {
        let sections = Self::row_sections(row);
        let rows = orb_ui::skin::table::parse(orb_ui::layout::LAYOUT_TSV).unwrap();
        let mut r: Option<Rect> = None;
        for c in rows
            .iter()
            .filter(|c| sections.contains(&c.section.as_str()))
        {
            let rc = Rect::from_min_size(Pos2::new(c.x, c.y), Vec2::new(c.w, c.h));
            r = Some(match r {
                Some(a) => a.union(rc),
                None => rc,
            });
        }
        r.unwrap()
    }

    /// A point of the row's plate with no control, strip or select under it: where a
    /// double-click opens the focus (a double-click on a control operates the control).
    fn focus_background_point(row: usize) -> Pos2 {
        let bbox = Self::focus_bbox(row);
        let sections = Self::row_sections(row);
        let rows = orb_ui::skin::table::parse(orb_ui::layout::LAYOUT_TSV).unwrap();
        let hit: Vec<&orb_ui::skin::Ctl> = rows
            .iter()
            .filter(|c| {
                sections.contains(&c.section.as_str())
                    && (orb_ui::skin::table::is_control(&c.kind)
                        || c.kind == "strip"
                        || c.kind == "select")
            })
            .collect();
        let mut y = bbox.min.y + 4.0;
        while y < bbox.max.y {
            let mut x = bbox.min.x + 4.0;
            while x < bbox.max.x {
                let p = Pos2::new(x, y);
                if !hit.iter().any(|c| c.contains(p)) {
                    return p;
                }
                x += 8.0;
            }
            y += 8.0;
        }
        panic!("row {row} has no background point");
    }

    /// The screen place of a control's center in the focused row's layout, through the
    /// focus view (the window is the panel's size at 1:1, the menu off).
    fn focus_center(row: usize, id: &str) -> Pos2 {
        let bbox = Self::focus_bbox(row);
        let c = Self::center(id);
        let p = Pos2::new(c.x - bbox.min.x, c.y - bbox.min.y);
        let view = orb_ui::app::View::fit_size(
            Rect::from_min_size(Pos2::ZERO, Vec2::new(PANEL_W, PANEL_H)),
            1.0,
            bbox.size(),
        );
        view.origin + p.to_vec2() * view.scale
    }
}

#[test]
fn knob_drag_up_increases_and_down_decreases() {
    let mut h = Harness::new();
    h.app.panel.set_knob("tb303_1.cutoff", 0);
    h.move_to(Harness::center("tb303_1.cutoff"));
    h.down(Modifiers::NONE);
    // Mouse down grabs without a jump.
    assert_eq!(h.app.panel.knob("tb303_1.cutoff"), 0);
    let start = h.pos;
    h.move_to(start - Vec2::new(0.0, 31.0));
    assert_eq!(h.app.panel.knob("tb303_1.cutoff"), 500);
    // Horizontal motion is ignored.
    h.move_to(start - Vec2::new(-20.0, 31.0));
    assert_eq!(h.app.panel.knob("tb303_1.cutoff"), 500);
    h.move_to(start - Vec2::new(0.0, 15.5));
    assert_eq!(h.app.panel.knob("tb303_1.cutoff"), 250);
    h.up();
    h.move_to(start - Vec2::new(0.0, 100.0));
    assert_eq!(
        h.app.panel.knob("tb303_1.cutoff"),
        250,
        "released knobs stay"
    );
}

#[test]
fn knob_with_shift_at_mouse_down_is_five_times_finer() {
    let mut h = Harness::new();
    h.app.panel.set_knob("tb303_1.reso", 0);
    h.move_to(Harness::center("tb303_1.reso"));
    let start = h.pos;
    h.down(Modifiers::SHIFT);
    h.move_to(start - Vec2::new(0.0, 31.0));
    assert_eq!(h.app.panel.knob("tb303_1.reso"), 100);
    let sent = h.app.panel.events.iter().rev().find_map(|e| match e {
        Out::Set { id, value } if id == "tb303_1.reso" => Some(*value),
        _ => None,
    });
    assert_eq!(sent, Some(13));
}

/// Shift held from before the press, as a hand does it, through the controller. The
/// window gets one `ModifiersChanged` when Shift goes down (egui-winit sends it only on a
/// change) and the press and the drag come later in frames of their own, whose events carry
/// Shift. The drag is 5 times finer: 31 px up from 0 is 100, the value 13 (docs/ui_spec.md
/// section 2).
#[test]
fn knob_with_shift_held_before_the_press_is_five_times_finer() {
    let mut h = Harness::new();
    h.app.panel.set_knob("tb303_1.reso", 0);
    let start = Harness::center("tb303_1.reso");
    let raw = |h: &mut Harness, events: Vec<Event>| {
        h.time += 0.016;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(PANEL_W, PANEL_H))),
            time: Some(h.time),
            events,
            ..Default::default()
        };
        let app = &mut h.app;
        let mut out = h.ctx.run_ui(input, |ui| app.show(ui));
        out.textures_delta.clear();
    };
    // egui-winit 0.37 sends Shift itself as a key (`Key::ShiftLeft`) besides the change
    raw(
        &mut h,
        vec![
            Event::ModifiersChanged(Modifiers::SHIFT),
            Event::Key {
                key: egui::Key::ShiftLeft,
                physical_key: Some(egui::Key::ShiftLeft),
                pressed: true,
                repeat: false,
                modifiers: Modifiers::SHIFT,
            },
        ],
    );
    raw(&mut h, vec![Event::PointerMoved(start)]);
    raw(&mut h, vec![]);
    raw(
        &mut h,
        vec![Event::PointerButton {
            pos: start,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::SHIFT,
        }],
    );
    for k in 1..=4 {
        let p = start - Vec2::new(0.0, 31.0 * k as f32 / 4.0);
        raw(&mut h, vec![Event::PointerMoved(p)]);
    }
    assert_eq!(h.app.panel.knob("tb303_1.reso"), 100);
    raw(
        &mut h,
        vec![Event::PointerButton {
            pos: start - Vec2::new(0.0, 31.0),
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::SHIFT,
        }],
    );
    assert_eq!(h.app.panel.knob("tb303_1.reso"), 100);
}

#[test]
fn fader_jumps_to_the_pointer_and_drags() {
    let mut h = Harness::new();
    h.app.panel.set_fader("master.fader", 0);
    // Track top is y = 75: pressing near the top jumps the handle's center there.
    // The master fader sits in the top strip now: 15 x 54 at (42, 75).
    h.move_to(Pos2::new(49.5, 75.0 + 6.0));
    h.down(Modifiers::NONE);
    assert!(h.app.panel.fader("master.fader") >= 990);
    h.up();
    // Grab the handle (now at the top) and drag down 21.5 px: about half.
    h.move_to(Pos2::new(49.5, 75.0 + 5.0));
    h.down(Modifiers::NONE);
    let p0 = h.app.panel.fader("master.fader");
    h.move_to(Pos2::new(49.5, 75.0 + 5.0 + 21.5));
    let p = h.app.panel.fader("master.fader");
    assert!(p < p0 && (450..=550).contains(&p), "p0 {p0} p {p}");
    h.up();
}

#[test]
fn two_position_switch_flips_on_a_click_anywhere() {
    let mut h = Harness::new();
    // The 303 waveform switch is horizontal, 24 x 11 at (200, 205.5). A click
    // on the half that is already selected flips it too.
    let left = Pos2::new(200.0 + 3.0, 211.0);
    h.move_to(left);
    h.down(Modifiers::NONE);
    assert_eq!(h.app.panel.switch("tb303_1.wave"), 1);
    // Dragging does not flip it back.
    h.move_to(Pos2::new(200.0 + 21.0, 211.0));
    assert_eq!(h.app.panel.switch("tb303_1.wave"), 1);
    h.up();
    h.move_to(left);
    h.down(Modifiers::NONE);
    h.up();
    assert_eq!(h.app.panel.switch("tb303_1.wave"), 0);
    // The delay's triplet switch is vertical: a click on its top half flips it.
    // It sits in the top strip now: 9 x 18 at (401, 72).
    h.move_to(Pos2::new(405.0, 72.0 + 3.0));
    h.down(Modifiers::NONE);
    h.up();
    assert_eq!(h.app.panel.switch("delay.triplet"), 1);
}

#[test]
fn toggles_flip_at_mouse_down_and_triggers_fire_once() {
    let mut h = Harness::new();
    let c = Harness::center("transport.loop");
    h.move_to(c);
    h.down(Modifiers::NONE);
    assert!(h.app.panel.transport.looping, "toggle acts at mouse down");
    h.up();
    h.click("transport.loop");
    assert!(!h.app.panel.transport.looping);
    h.click("transport.play");
    assert!(h.app.panel.transport.playing);
    // The mode switch is a toggle too.
    h.click("transport.mode");
    assert!(h.app.panel.transport.song_mode);
    h.app.panel.events.clear();
    h.move_to(Harness::center_of("trigger", "tb303_1.accent_flag"));
    h.down(Modifiers::NONE);
    h.up();
    assert_eq!(h.app.panel.events.len(), 1);
    assert!(h.app.panel.synth[0].step(0).accent);
}

#[test]
fn repeat_button_steps_once_then_repeats_while_held() {
    let mut h = Harness::new();
    h.move_to(Harness::center("transport.tempo_up"));
    h.down(Modifiers::NONE);
    assert_eq!(h.app.panel.transport.tempo_display(), 141);
    // Held for 0.3 s: still one step (repeat starts at 400 ms).
    for _ in 0..18 {
        h.frame(vec![]);
    }
    assert_eq!(h.app.panel.transport.tempo_display(), 141);
    // Held past 1.4 s: 1 + 10 steps.
    h.time += 1.1;
    h.frame(vec![]);
    let t = h.app.panel.transport.tempo_display();
    assert!((150..=153).contains(&t), "tempo {t}");
    h.up();
    let after = h.app.panel.transport.tempo_display();
    h.time += 2.0;
    h.frame(vec![]);
    assert_eq!(h.app.panel.transport.tempo_display(), after);
    h.click("transport.tempo_down");
    assert_eq!(h.app.panel.transport.tempo_display(), after - 1);
}

#[test]
fn bar_arrows_and_wind_move_the_song_position() {
    let mut h = Harness::new();
    // pattern mode: no effect (the song-mode block of `sub_42A058`, 0x42A074)
    h.click("transport.ff");
    assert_eq!(h.app.panel.transport.position, 0);
    h.click("transport.mode");
    h.click("transport.ff");
    assert_eq!(h.app.panel.transport.position, 10 * BAR);
    h.click("transport.bar_up");
    assert_eq!(h.app.panel.transport.position, 11 * BAR);
    h.click("transport.rewind");
    assert_eq!(h.app.panel.transport.position, BAR);
}

#[test]
fn pattern_buttons_select_and_give_the_row_the_focus() {
    let mut h = Harness::new();
    assert_eq!(h.app.panel.focus, 0);
    h.click("pattern3.pattern6");
    assert_eq!(h.app.panel.rows[2].pattern, 5);
    assert_eq!(h.app.panel.focus, 2);
    h.click("pattern3.bankB");
    assert_eq!(h.app.panel.rows[2].bank, 1);
    assert_eq!(
        h.app.panel.rows[2].pattern, 5,
        "a bank click changes no pattern"
    );
    h.click("pattern3.pattern1");
    assert_eq!(h.app.panel.rows[2].pattern, 8);
    // A click anywhere in a row (here a drum machine knob area) moves the focus.
    h.click("tr909.bd_tune");
    assert_eq!(h.app.panel.focus, 3);
}

#[test]
fn tr808_steps_paint_across_a_drag_and_erase_from_a_lit_step() {
    let mut h = Harness::new();
    assert_eq!(h.app.panel.inst808, 1);
    // Steps 1-4 at x = 106 + 16 i, y = 485 + 8.
    h.move_to(Pos2::new(106.0 + 8.0, 493.0));
    h.down(Modifiers::NONE);
    h.move_to(Pos2::new(106.0 + 16.0 * 3.0 + 8.0, 493.0));
    h.up();
    assert_eq!(
        &h.app.panel.steps808[1][..5],
        &[true, true, true, true, false]
    );
    // Starting on a lit step erases every step crossed.
    h.move_to(Pos2::new(106.0 + 16.0 * 3.0 + 8.0, 493.0));
    h.down(Modifiers::NONE);
    h.move_to(Pos2::new(106.0 + 16.0 + 8.0, 493.0));
    h.up();
    assert_eq!(
        &h.app.panel.steps808[1][..5],
        &[true, false, false, false, false]
    );
}

#[test]
fn tr909_step_click_cycles_and_modifiers_pick_the_value() {
    let mut h = Harness::new();
    let step = |i: usize| Pos2::new(125.5 + 25.7 * i as f32 + 10.0, 595.4 + 8.0);
    h.move_to(step(0));
    h.down(Modifiers::NONE);
    h.up();
    assert_eq!(h.app.panel.steps909[1][0], 1);
    h.down(Modifiers::NONE);
    h.up();
    assert_eq!(h.app.panel.steps909[1][0], 2);
    h.down(Modifiers::NONE);
    h.up();
    assert_eq!(h.app.panel.steps909[1][0], 0);
    // The original's Ctrl is the command key (Cmd on macOS, Ctrl elsewhere), its Alt is Alt
    // (Option on macOS), task-281
    h.move_to(step(2));
    h.down(Modifiers::COMMAND | Modifiers::ALT);
    h.up();
    assert_eq!(h.app.panel.steps909[1][2], 3);
    h.move_to(step(3));
    h.down(Modifiers::COMMAND);
    h.up();
    assert_eq!(h.app.panel.steps909[1][3], 1);
    h.down(Modifiers::ALT);
    h.up();
    assert_eq!(h.app.panel.steps909[1][3], 2);
    // macOS's Ctrl (no command key) is no modifier: the plain cycle, 2 -> 0
    h.down(Modifiers::CTRL);
    h.up();
    assert_eq!(h.app.panel.steps909[1][3], 0);
    // A drag sets every crossed step to the new value.
    h.move_to(step(5));
    h.down(Modifiers::NONE);
    h.move_to(step(8));
    h.up();
    assert_eq!(&h.app.panel.steps909[1][5..10], &[1, 1, 1, 1, 0]);
}

#[test]
fn instrument_legends_select_and_drag_keeps_selecting() {
    let mut h = Harness::new();
    // The 808 legend: 12 cells of 22 px from x 100, y 466..480.
    h.move_to(Pos2::new(100.0 + 22.0 * 9.0 + 5.0, 473.0));
    h.down(Modifiers::NONE);
    assert_eq!(h.app.panel.inst808, 9);
    h.move_to(Pos2::new(100.0 + 22.0 * 11.0 + 5.0, 473.0));
    assert_eq!(h.app.panel.inst808, 11);
    h.up();
    // The 909 legend, AC included; the area under AC's level knob no longer selects.
    h.move_to(Pos2::new(90.0 + 15.0, 510.0 + 50.0));
    h.down(Modifiers::NONE);
    h.up();
    assert_eq!(h.app.panel.inst909, 1);
    h.move_to(Pos2::new(90.0 + 10.0, 510.0 + 10.0));
    h.down(Modifiers::NONE);
    h.up();
    assert_eq!(h.app.panel.inst909, 0);
    h.move_to(Pos2::new(90.0 + 31.8 + 51.4 * 2.0 + 5.0, 510.0 + 10.0));
    h.down(Modifiers::NONE);
    h.up();
    assert_eq!(h.app.panel.inst909, 3);
}

#[test]
fn a_single_click_does_not_open_the_focus() {
    let mut h = Harness::new();
    h.click("tr808.bd_level");
    assert_eq!(h.app.focus, None);
}

#[test]
fn a_double_click_on_the_header_opens_no_focus() {
    let mut h = Harness::new();
    h.double_click(Harness::center("transport.play"));
    assert_eq!(h.app.focus, None);
}

#[test]
fn a_double_click_on_a_control_operates_it_and_opens_no_focus() {
    let mut h = Harness::new();
    // the 909's steps cycle on rapid clicks: three quick clicks cycle 0 -> 1 -> 2 -> 0
    // without yanking the row into focus
    let step = Harness::center("tr909.step1");
    h.move_to(step);
    h.down(Modifiers::NONE);
    h.up();
    assert_eq!(h.app.panel.steps909[1][0], 1);
    h.down(Modifiers::NONE);
    h.up();
    assert_eq!(h.app.panel.steps909[1][0], 2);
    assert_eq!(h.app.focus, None);
    h.down(Modifiers::NONE);
    h.up();
    assert_eq!(h.app.panel.steps909[1][0], 0);
    assert_eq!(h.app.focus, None);
}

#[test]
fn double_click_opens_the_focus_of_the_tapped_row() {
    let mut h = Harness::new();
    h.app.panel.set_knob("tb303_1.cutoff", 0);
    h.double_click(Harness::focus_background_point(2));
    assert_eq!(h.app.focus, Some(2));
    // the rack is untouched: the row focus moved to the tapped row, nothing else
    assert_eq!(h.app.panel.focus, 2);
    // a control outside the row takes nothing in focus (the 303's cutoff, at its rack place)
    h.click("tb303_1.cutoff");
    assert_eq!(h.app.panel.knob("tb303_1.cutoff"), 0);
    // a control inside the row still works: step 1 of the 808
    h.move_to(Harness::focus_center(2, "tr808.step1"));
    h.down(Modifiers::NONE);
    h.up();
    assert!(h.app.panel.steps808[1][0]);
}

#[test]
fn double_click_or_the_back_button_returns_to_the_rack() {
    let mut h = Harness::new();
    // a double-click again closes it (after a pause: clicks inside egui's double-click
    // delay count as one triple-click, not a fresh double-click)
    h.double_click(Harness::focus_background_point(3));
    assert_eq!(h.app.focus, Some(3));
    h.wait(20);
    h.double_click(Harness::focus_background_point(3));
    assert_eq!(h.app.focus, None);
    // the back button closes it too, and the rack works again
    h.wait(20);
    h.double_click(Harness::focus_background_point(3));
    assert_eq!(h.app.focus, Some(3));
    let back = h.app.focus_back.expect("the back button is drawn in focus");
    h.move_to(back.center());
    h.down(Modifiers::NONE);
    h.up();
    assert_eq!(h.app.focus, None);
    // the button is gone from the next frame on (the frame that took the click still drew it)
    h.wait(1);
    assert_eq!(h.app.focus_back, None);
    h.click("tb303_1.tune");
    assert_eq!(h.app.panel.focus, 0);
}

#[test]
fn space_toggles_play_and_arrows_move_the_focus() {
    let mut h = Harness::new();
    // (a key goes down and up: egui marks a second press of a key still down as a repeat,
    // which the original ignores)
    let key = |k, pressed| Event::Key {
        key: k,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    let tap = |h: &mut Harness, k| {
        h.frame(vec![key(k, true)]);
        h.frame(vec![key(k, false)]);
    };
    tap(&mut h, egui::Key::Space);
    assert!(h.app.panel.transport.playing);
    tap(&mut h, egui::Key::Space);
    assert!(!h.app.panel.transport.playing);
    tap(&mut h, egui::Key::ArrowUp);
    // the fork's 3-M4T1C row is the fifth: up from the first wraps to it
    assert_eq!(h.app.panel.focus, 4);
    tap(&mut h, egui::Key::ArrowDown);
    assert_eq!(h.app.panel.focus, 0);
}

/// Every part loads through egui_extras' SVG loader and is rasterized at the displayed
/// physical pixel size, at 1x, 2x and 3x (the check task-042 could not make). A part taller
/// than the raster limit at this density (the wood cheeks, 740 tall, at 3x) is loaded
/// capped, as the app's `part_texture` caps it: the texture stays within the limit and
/// the GPU upscales it.
#[test]
fn every_part_loads_and_rasterizes_at_1x_2x_3x() {
    for ppp in [1.0_f32, 2.0, 3.0] {
        let ctx = egui::Context::default();
        egui_extras::install_image_loaders(&ctx);
        ctx.set_pixels_per_point(ppp);
        let max = ctx.input(|i| i.max_texture_side);
        let max = if max > 0 { max as f32 } else { 2048.0 };
        let mut count = 0;
        for _ in 0..2 {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(100.0, 100.0))),
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                count = 0;
                for part in art::all() {
                    let (w, h) = svg_size(part.svg);
                    let k = (max / ppp / w.max(h)).min(1.0);
                    let size = Vec2::new(w * k, h * k);
                    let image = egui::Image::from_bytes(part.uri, part.svg).fit_to_exact_size(size);
                    let poll = image
                        .load_for_size(ui.ctx(), size)
                        .unwrap_or_else(|e| panic!("{} at {ppp}x: {e}", part.name));
                    let id = poll
                        .texture_id()
                        .unwrap_or_else(|| panic!("{}: pending", part.name));
                    let meta = ui.ctx().tex_manager().read().meta(id).map(|m| m.size);
                    // egui_extras' loader (`load_svg_bytes_with_size`) fits the source
                    // into the requested size keeping its aspect ratio, the width
                    // binding first, on the hint's whole pixels: the raster is that fit,
                    // not the requested size itself (the capped wood cheek's height
                    // comes out 2035, not 2048, at 3x)
                    let (hw, hh) = ((size.x * ppp).round() as u32, (size.y * ppp).round() as u32);
                    let mut fitted = Vec2::new(w, h);
                    fitted *= hw as f32 / w;
                    if fitted.y > hh as f32 {
                        fitted *= hh as f32 / fitted.y;
                    }
                    let want = [fitted.x.round() as usize, fitted.y.round() as usize];
                    // a canvas of a fractional size (a 13.6 x 14.6 control and its bleed,
                    // task-179) is fitted by the loader keeping its aspect ratio: a side may
                    // be a pixel short
                    let [mw, mh] = meta.unwrap_or_else(|| panic!("{}: no texture", part.name));
                    let near = |a: usize, b: usize| a.abs_diff(b) <= 1;
                    let exact = size.x.fract() == 0.0 && size.y.fract() == 0.0;
                    if exact {
                        assert_eq!([mw, mh], want, "{} at {ppp}x", part.name);
                    } else {
                        assert!(
                            near(mw, want[0]) && near(mh, want[1]),
                            "{} at {ppp}x: got [{mw}, {mh}], want {want:?}",
                            part.name
                        );
                    }
                    count += 1;
                }
            });
            out.textures_delta.clear();
        }
        assert!(count >= 160, "{count} parts");
    }
}

fn svg_size(svg: &[u8]) -> (f32, f32) {
    let s = std::str::from_utf8(svg).unwrap();
    let attr = |name: &str| -> f32 {
        let key = format!(" {name}=\"");
        let i = s.find(&key).unwrap() + key.len();
        s[i..i + s[i..].find('"').unwrap()].parse().unwrap()
    };
    (attr("width"), attr("height"))
}

#[test]
fn the_window_draws_at_any_size_and_density() {
    for (w, h, ppp) in [
        (312.0, 255.0, 2.0),
        (1000.0, 600.0, 1.0),
        (700.0, 900.0, 3.0),
    ] {
        let ctx = egui::Context::default();
        egui_extras::install_image_loaders(&ctx);
        ctx.set_pixels_per_point(ppp);
        let mut app = App::new(Panel::demo(), None);
        // The first pass of a headless context has no screen size yet.
        let warmup = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(w, h))),
            ..Default::default()
        };
        let mut out = ctx.run_ui(warmup, |_| {});
        out.textures_delta.clear();
        for _ in 0..2 {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(w, h))),
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| app.show(ui));
            assert!(!out.shapes.is_empty());
            out.textures_delta.clear();
        }
    }
}

#[test]
fn view_keeps_the_aspect_ratio_and_letterboxes() {
    use orb_ui::app::View;
    // the panel is 624 x 740 (the wood rails reach the rack's row)
    let wide = View::fit(
        Rect::from_min_size(Pos2::ZERO, Vec2::new(1248.0, 740.0)),
        1.0,
    );
    assert_eq!(wide.scale, 1.0);
    assert_eq!(wide.origin, Pos2::new(312.0, 0.0));
    let tall = View::fit(
        Rect::from_min_size(Pos2::ZERO, Vec2::new(312.0, 600.0)),
        1.0,
    );
    assert_eq!(tall.scale, 0.5);
    assert_eq!(tall.origin.x, 0.0);
    assert_eq!(tall.origin.y, ((600.0_f32 - 370.0) / 2.0).round());
    let p = wide.to_panel(wide.origin + Vec2::new(100.0, 50.0));
    assert_eq!(p, Pos2::new(100.0, 50.0));
}

#[test]
fn a_double_click_on_a_knob_of_the_panel_without_a_song_does_nothing() {
    // the reset is to the knob's value in a new empty song (tests/wired.rs); a panel without a
    // link (the demo) has no song
    let mut h = Harness::new();
    h.app.panel.set_knob("tb303_1.cutoff", 300);
    h.click("tb303_1.cutoff");
    h.click("tb303_1.cutoff");
    assert_eq!(h.app.panel.knob("tb303_1.cutoff"), 300);
}

#[test]
fn the_pattern_commands_do_nothing_on_the_panel_without_a_song() {
    let mut h = Harness::new();
    h.app.panel = Panel::demo();
    let steps = h.app.panel.synth[0].patterns.clone();
    for cmd in [
        Cmd::CopyPattern,
        Cmd::CutPattern,
        Cmd::PastePattern,
        Cmd::DuplicatePattern,
    ] {
        h.app.command(cmd);
        h.frame(vec![]);
    }
    assert_eq!(h.app.panel.synth[0].patterns, steps);
    assert_eq!(h.app.panel.rows[0].pattern, 0);
    assert_eq!(h.app.clipboard.read(), None);
    assert_eq!(h.app.status, None);
    assert!(!h.app.doc.modified);
}
