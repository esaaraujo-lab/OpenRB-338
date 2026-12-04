//! The focus mode in fullscreen (the owner's order, 04/12): the focused module
//! fills the whole window below the back strip, the menu bar and the status bar
//! stay out of it, and it stays on that one instrument — no scrolling to other
//! modules, in any orientation. The scroll navigation between modules belongs to
//! the landscape mode (the classic and modern agents), not to the focus.

use eframe::egui::{self, Event, Modifiers, PointerButton, Pos2, RawInput, Rect, Vec2};
use orb_ui::app::{App, FOCUS_BACK_H, View, tall_height};
use orb_ui::layout::{self};
use orb_ui::model::Panel;
use orb_ui::skin::{Skin, table};

/// A phone in landscape: the window of the 09:02 screenshot, menu on.
const LANDSCAPE: Vec2 = Vec2::new(864.0, 360.0);
/// The same phone turned: portrait.
const PORTRAIT: Vec2 = Vec2::new(360.0, 864.0);
/// The menu bar's height (menu.rs's MENU_H, 22 points).
const MENU_H: f32 = 22.0;

struct Harness {
    ctx: egui::Context,
    app: App,
    size: Vec2,
    time: f64,
    pos: Pos2,
}

impl Harness {
    fn new(size: Vec2) -> Self {
        let ctx = egui::Context::default();
        egui_extras::install_image_loaders(&ctx);
        let mut h = Self {
            ctx,
            app: App::new(Panel::new(), None),
            size,
            time: 0.0,
            pos: Pos2::ZERO,
        };
        h.app.menu = true;
        h.frame(vec![]);
        h
    }

    fn frame(&mut self, mut events: Vec<Event>) {
        self.time += 0.016;
        events.insert(0, Event::ModifiersChanged(Modifiers::NONE));
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let app = &mut self.app;
        let mut out = self.ctx.run_ui(input, |ui| app.show(ui));
        out.textures_delta.clear();
    }

    fn resize(&mut self, size: Vec2) {
        self.size = size;
        self.frame(vec![]);
    }

    fn wait(&mut self, n: usize) {
        for _ in 0..n {
            self.frame(vec![]);
        }
    }

    fn move_to(&mut self, p: Pos2) {
        self.pos = p;
        self.frame(vec![Event::PointerMoved(p)]);
    }

    fn down(&mut self) {
        let pos = self.pos;
        self.frame(vec![Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        }]);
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

    fn click_at(&mut self, p: Pos2) {
        self.move_to(p);
        self.down();
        self.up();
    }

    fn double_click(&mut self, p: Pos2) {
        // two clicks at the same place, frames apart: well inside egui's double-click
        // delay (0.3 s), so the second release counts as a double-click
        self.move_to(p);
        self.down();
        self.up();
        self.down();
        self.up();
    }

    /// The rack's area: the window below the menu bar (the menu is on; in focus the
    /// menu is out, so the area is the whole window).
    fn rack_area(&self) -> Rect {
        let mut r = Rect::from_min_size(Pos2::ZERO, self.size);
        if self.app.focus.is_none() {
            r.min.y += MENU_H;
        }
        r
    }

    /// The screen point of `p`, a point of the panel's pixels, in the rack's view
    /// (the tall fit in portrait, the whole panel's fit otherwise).
    fn rack_at(&self, p: Pos2) -> Pos2 {
        let area = self.rack_area();
        let skin = self.app.skin();
        let size = skin.layout().size;
        let tall = tall_height(area.size(), size);
        let size = skin
            .stretched(tall)
            .map(|s| s.layout().size)
            .unwrap_or(size);
        let view = View::fit_size(area, 1.0, size);
        view.origin + p.to_vec2() * view.scale
    }

    /// The screen point of `p`, a point of the focused row's layout pixels, in the
    /// fullscreen focus view (the module below the back strip, its row stretched to
    /// the area's height at the width's scale).
    fn focus_at(&self, row: usize, p: Pos2) -> Pos2 {
        let focused = orb_ui::skin::svg::modern()
            .focused_skin(row)
            .expect("the modern skin focuses the row");
        let module_area = Rect::from_min_max(
            Pos2::new(0.0, FOCUS_BACK_H),
            Pos2::new(self.size.x, self.size.y),
        );
        let size = focused.layout().size;
        let scale = (module_area.width() / size.x).max(1.0 / size.x);
        let height = module_area.height() / scale;
        let k = if height > size.y {
            height / size.y
        } else {
            1.0
        };
        let stretched = Pos2::new(p.x, p.y * k);
        let view = View::fit_size(module_area, 1.0, Vec2::new(size.x, size.y * k));
        view.origin + stretched.to_vec2() * view.scale
    }
}

/// The row's sections, in the table.
fn row_sections(row: usize) -> &'static [&'static str] {
    match row {
        0 => &["pattern1", "focus1", "tb303_1"],
        1 => &["pattern2", "focus2", "tb303_2"],
        2 => &["pattern3", "focus3", "tr808"],
        3 => &["pattern4", "focus4", "tr909"],
        _ => &["ondamoler", "mixer5", "s3m_pcf", "s3m_delay"],
    }
}

/// A point of the row's plate with no control, strip or select under it, visible in
/// the rack's view (None: the row is not visible): where a double-click opens the
/// focus.
fn visible_background_point(h: &Harness, row: usize) -> Option<Pos2> {
    let sections = row_sections(row);
    let rows = table::parse(layout::LAYOUT_TSV).unwrap();
    let hit: Vec<&table::Ctl> = rows
        .iter()
        .filter(|c| {
            sections.contains(&c.section.as_str())
                && (table::is_control(&c.kind) || c.kind == "strip" || c.kind == "select")
        })
        .collect();
    let mut bbox: Option<Rect> = None;
    for c in rows
        .iter()
        .filter(|c| sections.contains(&c.section.as_str()))
    {
        let rc = Rect::from_min_size(Pos2::new(c.x, c.y), Vec2::new(c.w, c.h));
        bbox = Some(match bbox {
            Some(a) => a.union(rc),
            None => rc,
        });
    }
    let bbox = bbox.expect("the row has controls");
    let mut y = bbox.min.y + 4.0;
    while y < bbox.max.y {
        let mut x = bbox.min.x + 4.0;
        while x < bbox.max.x {
            let p = Pos2::new(x, y);
            if !hit.iter().any(|c| c.contains(p)) {
                let screen = h.rack_at(p);
                if screen.x >= 0.0 && screen.y >= 0.0 && screen.x < h.size.x && screen.y < h.size.y
                {
                    return Some(p);
                }
            }
            x += 8.0;
        }
        y += 8.0;
    }
    None
}

/// A point of the row's plate with no control, strip or select under it, visible in
/// the rack's view: where a double-click opens the focus.
fn background_point(h: &Harness, row: usize) -> Pos2 {
    visible_background_point(h, row)
        .unwrap_or_else(|| panic!("row {row} has no visible background point"))
}

/// The center of a control of the focused row's layout, panel pixels.
fn focus_control_center(row: usize, id: &str) -> Pos2 {
    let focused = orb_ui::skin::svg::modern()
        .focused_skin(row)
        .expect("the modern skin focuses the row");
    let c = focused
        .layout()
        .control(id)
        .unwrap_or_else(|| panic!("{id} is in the focused row {row}"));
    Pos2::new(c.x + c.w / 2.0, c.y + c.h / 2.0)
}

/// A double-click on the rack opens the focus, and the focused module fills the
/// window below the back strip: its step is where the stretched focus view says,
/// and the back button sits in the strip, above the module.
#[test]
fn focus_fills_the_window_and_the_back_button_stays_out() {
    let mut h = Harness::new(LANDSCAPE);
    h.double_click(h.rack_at(background_point(&h, 2)));
    assert_eq!(h.app.focus, Some(2));
    // the back button is in the strip above the module, never over a control
    let back = h.app.focus_back.expect("the back button is drawn in focus");
    assert!(back.min.y >= 0.0 && back.max.y <= FOCUS_BACK_H, "{back:?}");
    // the focused 808's step is where the stretched focus view says: a click
    // there toggles it (under the old letterbox it would land on empty plate)
    let inst = h.app.panel.inst808;
    assert!(!h.app.panel.steps808[inst][0]);
    h.click_at(h.focus_at(2, focus_control_center(2, "tr808.step1")));
    assert!(h.app.panel.steps808[inst][0]);
    // the back button closes the focus and the rack works again
    h.move_to(back.center());
    h.down();
    h.up();
    assert_eq!(h.app.focus, None);
    h.wait(1);
    assert_eq!(h.app.focus_back, None);
}

/// A rotation while focused keeps the focus on the same module: the focus stays on
/// its one instrument in any orientation, re-stretched to the new window (the
/// scroll between modules belongs to the landscape mode, not to the focus).
#[test]
fn a_rotation_while_focused_keeps_the_focus() {
    let mut h = Harness::new(LANDSCAPE);
    h.double_click(h.rack_at(background_point(&h, 0)));
    assert_eq!(h.app.focus, Some(0));
    h.resize(PORTRAIT);
    assert_eq!(h.app.focus, Some(0));
    // and the module still fills the window: a drag up on its cutoff knob, at the
    // re-stretched focus view's place, raises the knob (under the old letterbox the
    // drag would start on empty plate)
    h.app.panel.set_knob("tb303_1.cutoff", 0);
    let at = h.focus_at(0, focus_control_center(0, "tb303_1.cutoff"));
    h.move_to(at);
    h.down();
    h.move_to(Pos2::new(at.x, at.y - 50.0));
    assert!(
        h.app.panel.knob("tb303_1.cutoff") > 0,
        "the knob moved: {}",
        h.app.panel.knob("tb303_1.cutoff")
    );
    h.up();
}

/// A resize that keeps the aspect leaves the focus alone: only a double-click or
/// the back button exits it.
#[test]
fn a_resize_without_an_orientation_flip_keeps_the_focus() {
    let mut h = Harness::new(LANDSCAPE);
    h.double_click(h.rack_at(background_point(&h, 0)));
    assert_eq!(h.app.focus, Some(0));
    h.resize(Vec2::new(800.0, 360.0));
    assert_eq!(h.app.focus, Some(0));
    // and the module still fills the window: a drag up on its cutoff knob, at the
    // stretched focus view's place, raises the knob (under the old letterbox the
    // drag would start on empty plate)
    h.app.panel.set_knob("tb303_1.cutoff", 0);
    let at = h.focus_at(0, focus_control_center(0, "tb303_1.cutoff"));
    h.move_to(at);
    h.down();
    h.move_to(Pos2::new(at.x, at.y - 50.0));
    assert!(
        h.app.panel.knob("tb303_1.cutoff") > 0,
        "the knob moved: {}",
        h.app.panel.knob("tb303_1.cutoff")
    );
    h.up();
}

/// The classic skin never focuses: a double-click opens nothing, in any
/// orientation.
#[test]
fn the_classic_skin_never_focuses() {
    let mut h = Harness::new(LANDSCAPE);
    h.app.set_theme(orb_ui::settings::Theme::Classic);
    h.wait(2);
    h.double_click(h.rack_at(background_point(&h, 0)));
    assert_eq!(h.app.focus, None);
    h.resize(PORTRAIT);
    assert_eq!(h.app.focus, None);
}
