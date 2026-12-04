//! The generic SVG skin (task-266, docs/ui_spec.md section 22): one layout table and one part
//! set, drawn by this renderer. The modern panel ([`modern`]) is `assets/ui/layout.tsv` and the
//! embedded `assets/ui`; the classic panel ([`classic`]) is `assets/ui/classic.tsv` and the
//! frozen `assets/ui-classic` (the modern skin of the original build, no sampler row).
//! Another SVG theme is another table and part set, no code.
//!
//! The renderer knows no part by name: every part it draws is named by the table (a row's
//! part, its parameters) or composed from a row's part by the naming rules of the part set
//! (assets/ui/README.md):
//! - a state part is the row's part's family (its name up to the last `_`) and the state:
//!   `on`/`off`, `rest`/`pressed`, `lit`, a value `0`, `1`, ...; a row's `on=` and `off=` name its
//!   parts outright (`-` for none); a held key shows `<family><on|off>_pressed` when the set has
//!   it;
//! - a meter's state 0..=10 is mapped through its `map=` to the part's number;
//! - a knob is `<part>_body` and `<part>_pointer`, turned about the rectangle's center;
//! - a fader is the row's part (the track) and `<family>handle`, the handle part's size;
//! - a display's part is `<prefix>0..9,<blank>`: a digit is `<prefix><d>`, its cell the size of
//!   `<prefix>0`;
//! - the wordmark (`logo`) animates when the set has its pieces (`logo_anim`).
//!
//! The colors the renderer draws itself (the mod window's name) are the table's too.

use std::sync::{Arc, OnceLock};

use egui::{Color32, Image, Rect, Shape, Stroke, Ui, Vec2, pos2};

use super::{Ctl, Frame, Layout, Skin, table};
use crate::app::{View, centered_in, paint_part_in};
use crate::art::PartSet;
use crate::behavior;
use crate::model::{Look, Panel, meter_state};

/// An SVG skin: its table's rows by drawing layer, its layout and its part set.
pub struct SvgSkin {
    layout: Layout,
    parts: Arc<PartSet>,
    /// The backgrounds and the wordmark, in the table's order.
    under: Vec<Ctl>,
    /// The rows' focus bars.
    focus: Vec<Ctl>,
    /// The static art over the controls.
    over: Vec<Ctl>,
    /// The drum machines' selection marks.
    marks: Vec<Ctl>,
}

impl SvgSkin {
    /// The skin of the layout table `table` (the text of a `layout.tsv`) drawn with `parts`.
    pub fn new(table: &str, parts: Arc<PartSet>) -> Result<Self, String> {
        Self::from_rows(table::parse(table)?, parts)
    }

    /// The skin of the layout `rows` (parsed, or built at run time by the modular rack's
    /// layout), drawn with `parts`.
    pub fn from_rows(rows: Vec<Ctl>, parts: Arc<PartSet>) -> Result<Self, String> {
        let of = |kinds: &[&str]| -> Vec<Ctl> {
            rows.iter()
                .filter(|r| kinds.contains(&r.kind.as_str()))
                .cloned()
                .collect()
        };
        Ok(Self {
            layout: Layout::from_rows(&rows)?,
            parts,
            under: of(&["bg", "logo"]),
            focus: of(&["focus"]),
            over: of(&["fg"]),
            marks: of(&["mark"]),
        })
    }

    /// The part set.
    pub fn parts(&self) -> &PartSet {
        &self.parts
    }

    /// The skin stretched to a panel `height` units high (None: no taller than this
    /// one): the layout and every layer move with it, so the painting follows the
    /// controller's shifted rectangles.
    pub fn stretched_skin(&self, height: f32) -> Option<Arc<SvgSkin>> {
        let layout = self.layout.stretched(height)?;
        let row_h = (height - super::ROW_TOP) / super::ROW_COUNT as f32;
        let mut skin = Self {
            layout,
            parts: self.parts.clone(),
            under: self.under.clone(),
            focus: self.focus.clone(),
            over: self.over.clone(),
            marks: self.marks.clone(),
        };
        super::grow_rows(&mut skin.under, row_h, height, self.layout.size.y);
        super::grow_rows(&mut skin.focus, row_h, height, self.layout.size.y);
        super::grow_rows(&mut skin.over, row_h, height, self.layout.size.y);
        super::grow_rows(&mut skin.marks, row_h, height, self.layout.size.y);
        Some(Arc::new(skin))
    }

    /// The skin of only the row `row` (None: no such row): the focus mode's one module
    /// alone — the row's sections of the layout and of every layer, rebased to their
    /// bounding box (the pattern bars and the row's focus area widen rows 0..=3 to
    /// 510, the sampler's mixer to 592), the logo left out. The row's focus area
    /// keeps the row's own index, so the controller's row focus stays the row.
    pub fn focused_skin(&self, row: usize) -> Option<Arc<SvgSkin>> {
        let keep = |c: &Ctl| super::row_of_section(&c.section) == Some(row);
        let all = self
            .layout
            .controls
            .iter()
            .chain(&self.layout.strips)
            .chain(&self.layout.selects)
            .chain(&self.layout.rows)
            .chain(&self.under)
            .chain(&self.focus)
            .chain(&self.over)
            .chain(&self.marks)
            .filter(|c| keep(c));
        let (mut min_x, mut min_y) = (f32::INFINITY, f32::INFINITY);
        let (mut max_x, mut max_y) = (f32::NEG_INFINITY, f32::NEG_INFINITY);
        let mut any = false;
        for c in all {
            any = true;
            min_x = min_x.min(c.x);
            min_y = min_y.min(c.y);
            max_x = max_x.max(c.x + c.w);
            max_y = max_y.max(c.y + c.h);
        }
        if !any {
            return None;
        }
        let origin = pos2(min_x, min_y);
        let size = Vec2::new(max_x - min_x, max_y - min_y);
        let rebase = |rows: &[Ctl]| -> Vec<Ctl> {
            rows.iter()
                .filter(|c| keep(c))
                .map(|c| {
                    let mut c = c.clone();
                    c.x -= origin.x;
                    c.y -= origin.y;
                    c
                })
                .collect()
        };
        Some(Arc::new(Self {
            layout: Layout {
                size,
                controls: rebase(&self.layout.controls),
                strips: rebase(&self.layout.strips),
                selects: rebase(&self.layout.selects),
                rows: rebase(&self.layout.rows),
                logo: None,
            },
            parts: self.parts.clone(),
            under: rebase(&self.under),
            focus: rebase(&self.focus),
            over: rebase(&self.over),
            marks: rebase(&self.marks),
        }))
    }

    /// The skin of the header plus only the row `row` (None: no such row): the
    /// landscape mode's one module per screen — the transport and the top strip
    /// stay on top and the row follows, so the page (624 x 280) fills a
    /// landscape phone with no bands. The row's focus area keeps the row's own
    /// index, so the controller's row focus stays the row. The wood cheeks
    /// scale to the page's height, like the tall panel's. The rack's add button
    /// is left out: modules are added from the rack view.
    pub fn page_skin(&self, row: usize) -> Option<Arc<SvgSkin>> {
        if row >= super::ROW_COUNT
            || self.layout.rows.len() != super::ROW_COUNT
            || !self
                .layout
                .controls
                .iter()
                .any(|c| super::row_of_section(&c.section) == Some(row))
        {
            return None;
        }
        let keep = |c: &Ctl| {
            c.id != "rack.add"
                && (super::row_of_section(&c.section).is_none()
                    || super::row_of_section(&c.section) == Some(row))
        };
        let shift = super::ROW_H * row as f32;
        let kw = super::PAGE_H / self.layout.size.y;
        let rebase = |rows: &[Ctl]| -> Vec<Ctl> {
            rows.iter()
                .filter(|c| keep(c))
                .map(|c| {
                    let mut c = c.clone();
                    if super::row_of_section(&c.section) == Some(row) {
                        c.y -= shift;
                    } else if c.section.starts_with("wood_") && c.kind == "bg" {
                        c.y *= kw;
                        c.h *= kw;
                    }
                    c
                })
                .collect()
        };
        Some(Arc::new(Self {
            layout: Layout {
                size: Vec2::new(self.layout.size.x, super::PAGE_H),
                controls: rebase(&self.layout.controls),
                strips: rebase(&self.layout.strips),
                selects: rebase(&self.layout.selects),
                rows: rebase(&self.layout.rows),
                logo: self.layout.logo.clone().filter(|l| keep(l)),
            },
            parts: self.parts.clone(),
            under: rebase(&self.under),
            focus: rebase(&self.focus),
            over: rebase(&self.over),
            marks: rebase(&self.marks),
        }))
    }

    /// The part this skin draws for a control in its current state (`pressed`: the mouse or a
    /// computer key holds it; `now` the time in seconds). Not for knobs, faders and displays,
    /// which are composed (their row's part is returned).
    pub fn part_name(&self, panel: &Panel, c: &Ctl, pressed: bool, now: f64) -> String {
        let fam = c.family();
        match panel.look(c, now) {
            Look::Plain => c.part.clone(),
            Look::OnOff(on) => {
                let key = if on { "on" } else { "off" };
                if let Some(p) = c.param(key) {
                    return p.to_string();
                }
                let base = format!("{fam}{key}");
                // a routing key shows pressed while held, its lamp alone shows the state
                let held = format!("{base}_pressed");
                if pressed && self.parts.part(&held).is_some() {
                    held
                } else {
                    base
                }
            }
            Look::Push => format!("{fam}{}", if pressed { "pressed" } else { "rest" }),
            Look::Lit => {
                let lit = format!("{fam}lit");
                if self.parts.part(&lit).is_some() {
                    lit
                } else {
                    // no lit variant of this family: the on state is the lamp (the
                    // classic skin's Lit is its variant 1, the on part)
                    c.param("on").map_or(lit, |p| p.to_string())
                }
            }
            Look::Value(v) => format!("{fam}{v}"),
            Look::Meter(byte) => {
                let state = meter_state(byte);
                let v = c
                    .params
                    .nums("map")
                    .and_then(|m| m.get(state as usize).copied())
                    .map_or(state, |v| v as u8);
                format!("{fam}{v}")
            }
        }
    }

    /// The part `name` (`-`: none) at `(x, y, w, h)` in skin units.
    fn paint_part(&self, ui: &Ui, name: &str, view: &View, (x, y, w, h): (f32, f32, f32, f32)) {
        if name != "-" {
            paint_part_in(
                ui,
                &self.parts,
                name,
                view.rect(x, y, w, h),
                None,
                Color32::WHITE,
            );
        }
    }

    fn paint_row(&self, ui: &Ui, name: &str, view: &View, c: &Ctl) {
        self.paint_part(ui, name, view, (c.x, c.y, c.w, c.h));
    }

    /// A control (not a step key): its parts in its state.
    fn paint_control(&self, ui: &Ui, view: &View, f: &Frame, c: &Ctl, pressed: bool) {
        match c.kind.as_str() {
            "area" | "steps" => {}
            "modview" => {
                self.paint_row(ui, &c.part, view, c);
                self.paint_mod_view(ui, view, f, c);
            }
            "knob" => {
                let p = f.panel.knob(&c.id);
                // The sprite knobs (the community 909 skin's, `knob_909s`) carry their
                // pointer in the 65 frames: the index follows knob_angle, no body/turn.
                if self.parts.part(&format!("{}_0", c.part)).is_some() {
                    let k = ((behavior::knob_angle(p) + 135.0) / 270.0 * 64.0)
                        .round()
                        .clamp(0.0, 64.0) as usize;
                    self.paint_row(ui, &format!("{}_{}", c.part, k), view, c);
                } else {
                    self.paint_row(ui, &format!("{}_body", c.part), view, c);
                    let angle = behavior::knob_angle(p).to_radians();
                    let rect = view.rect(c.x, c.y, c.w, c.h);
                    let pointer = format!("{}_pointer", c.part);
                    let pivot = Vec2::splat(0.5);
                    paint_part_in(
                        ui,
                        &self.parts,
                        &pointer,
                        rect,
                        Some((angle, pivot)),
                        Color32::WHITE,
                    );
                }
            }
            "fader" => {
                self.paint_row(ui, &c.part, view, c);
                let handle = format!("{}handle", c.family());
                let top = behavior::fader_handle_top(f.panel.fader(&c.id), &c.fader());
                if let Some(h) = self.parts.part(&handle) {
                    self.paint_part(ui, &handle, view, (c.x, c.y + top, h.w, h.h));
                }
            }
            "display" => self.paint_display(ui, view, c, f.panel.display(&c.id)),
            "wave" => {
                if let Some(w) = f.wave {
                    self.paint_wave(ui, view, c, w, f);
                }
            }
            _ => {
                let name = self.part_name(f.panel, c, pressed, f.now);
                self.paint_row(ui, &name, view, c);
            }
        }
    }

    /// The wave screen: the lane's peak envelope as a stroked outline about the screen's
    /// center line, in the screen's ink, with the lane's region and its chop slices.
    fn paint_wave(&self, ui: &Ui, view: &View, c: &Ctl, wave: &[f32], f: &Frame) {
        let r = view.rect(c.x, c.y, c.w, c.h);
        let n = wave.len();
        if n < 2 {
            return;
        }
        let p = ui.painter();
        let mid = r.center().y;
        let half = r.height() / 2.0 - 1.0;
        // the played region: the parts of the sample outside it fade under a dark veil
        let (start, end) = f.wave_region;
        let outside = |a: f32, b: f32| {
            let x0 = r.left() + a * r.width();
            let x1 = r.left() + b * r.width();
            if x1 > x0 {
                p.add(Shape::rect_filled(
                    Rect::from_min_size(
                        pos2(x0, r.top() + 1.0),
                        Vec2::new(x1 - x0, r.height() - 2.0),
                    ),
                    0.0,
                    Color32::from_black_alpha(150),
                ));
            }
        };
        outside(0.0, start.clamp(0.0, 1.0));
        outside(end.clamp(0.0, 1.0), 1.0);
        // the chop: a division line per slice of the region
        if f.wave_slices > 1 {
            let slice_stroke = Stroke::new(0.6 * view.scale, Color32::from_rgb(0x77, 0x77, 0x72));
            let a = start.clamp(0.0, 1.0);
            let b = end.clamp(0.0, 1.0);
            for i in 1..f.wave_slices {
                let x = r.left() + (a + (b - a) * i as f32 / f32::from(f.wave_slices)) * r.width();
                p.line_segment(
                    [pos2(x, r.top() + 2.0), pos2(x, r.bottom() - 2.0)],
                    slice_stroke,
                );
            }
        }
        // the peak envelope mirrored about the center line, bucketed to the screen's
        // width: a million-frame wave paints the same ~600 points as a short one (the
        // paint must not walk the whole sample — that froze the page on long files)
        let stroke = Stroke::new(0.9 * view.scale, Color32::from_rgb(0x4a, 0xe0, 0x3c));
        let buckets = (((r.width() * view.scale).ceil() as usize).max(2)).min(n);
        let per = n as f32 / buckets as f32;
        let mut outline: Vec<egui::Pos2> = Vec::with_capacity(buckets * 2);
        for bkt in 0..buckets {
            let lo = (bkt as f32 * per) as usize;
            let hi = (((bkt + 1) as f32 * per) as usize).clamp(lo + 1, n);
            let mut peak: f32 = 0.0;
            for v in &wave[lo..hi] {
                peak = peak.max(v.abs());
            }
            let x = r.left() + (bkt as f32 + 0.5) / buckets as f32 * r.width();
            outline.push(pos2(x, mid - peak.clamp(0.0, 1.0) * half));
        }
        for bkt in (0..buckets).rev() {
            let top = outline[bkt];
            outline.push(pos2(top.x, mid + (mid - top.y)));
        }
        p.add(Shape::convex_polygon(
            outline,
            Color32::from_rgba_unmultiplied(0xf6, 0xa2, 0x5c, 46),
            stroke,
        ));
    }

    /// A seven-segment display: `n` cells, the width over a digit part's, centered.
    fn paint_display(&self, ui: &Ui, view: &View, c: &Ctl, value: Option<i32>) {
        let mut spec = c.part.split(',');
        let prefix = spec.next().unwrap_or("").trim_end_matches("0..9");
        let blank = spec.next().unwrap_or("-");
        let Some(cell) = self.parts.part(&format!("{prefix}0")) else {
            return;
        };
        let n = (c.w / cell.w) as usize;
        let x0 = c.x + (c.w - cell.w * n as f32) / 2.0;
        for (i, d) in behavior::digit_frames(value, n).into_iter().enumerate() {
            let name = d.map_or(blank.to_string(), |d| format!("{prefix}{d}"));
            let x = x0 + cell.w * i as f32;
            self.paint_part(ui, &name, view, (x, c.y, cell.w, cell.h));
        }
    }

    /// The 808's mod window: the kit's splash picture in `picture` (x y w h in the window)
    /// under the `glass` part, the kit's name in `name` in the `font` size and `ink` color.
    fn paint_mod_view(&self, ui: &Ui, view: &View, f: &Frame, c: &Ctl) {
        if let Some([px, py, pw, ph]) = c.params.nums("picture").as_deref().and_then(rect4) {
            let r = view.rect(c.x + px, c.y + py, pw, ph);
            if let Some(tex) = f.splash {
                Image::new((tex.id(), r.size())).paint_at(ui, r);
            }
            if let Some(glass) = c.param("glass") {
                self.paint_part(ui, glass, view, (c.x + px, c.y + py, pw, ph));
            }
        }
        if let Some([nx, ny, nw, nh]) = c.params.nums("name").as_deref().and_then(rect4) {
            let r = view.rect(c.x + nx, c.y + ny, nw, nh);
            let size = c.params.num("font").unwrap_or(nh / 3.0);
            let ink = c.param("ink").and_then(hex_color).unwrap_or(Color32::WHITE);
            let galley = ui.painter().layout(
                f.mod_name.to_string(),
                egui::FontId::proportional(size * view.scale),
                ink,
                r.width(),
            );
            let pos = centered_in(r, galley.size());
            ui.painter()
                .with_clip_rect(r)
                .galley(pos, galley, Color32::WHITE);
        }
    }

    /// A selection mark in its state: its part when its instrument is selected, `lit=` when
    /// its voice is lit, `litsel=` when both (`-` or none: nothing).
    fn paint_mark(&self, ui: &Ui, view: &View, f: &Frame, c: &Ctl) {
        let slot = c.params.num("slot").unwrap_or(0.0) as usize;
        let upper = c.param("upper") == Some("1");
        let m = super::mark(f.panel, f.lit, &c.section, upper, slot);
        let name = match (m.selected, m.lit) {
            (true, false) => Some(c.part.as_str()),
            (false, true) => c.param("lit"),
            (true, true) => c.param("litsel"),
            (false, false) => None,
        };
        if let Some(name) = name {
            self.paint_row(ui, name, view, c);
        }
    }
}

/// Four numbers as an array.
fn rect4(v: &[f32]) -> Option<[f32; 4]> {
    v.try_into().ok()
}

/// A color `rrggbb` (an optional `#`).
fn hex_color(s: &str) -> Option<Color32> {
    let s = s.trim_start_matches('#');
    let v = u32::from_str_radix(s, 16).ok().filter(|_| s.len() == 6)?;
    Some(Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8))
}

impl Skin for SvgSkin {
    fn layout(&self) -> &Layout {
        &self.layout
    }

    fn stretched(&self, height: f32) -> Option<Arc<dyn Skin>> {
        self.stretched_skin(height).map(|s| {
            let s: Arc<dyn Skin> = s;
            s
        })
    }

    fn focused(&self, row: usize) -> Option<Arc<dyn Skin>> {
        self.focused_skin(row).map(|s| {
            let s: Arc<dyn Skin> = s;
            s
        })
    }

    fn page(&self, row: usize) -> Option<Arc<dyn Skin>> {
        self.page_skin(row).map(|s| {
            let s: Arc<dyn Skin> = s;
            s
        })
    }

    /// The crossfade's overlay: the whole skin painted with the fade's alpha (egui's
    /// opacity, restored after the paint).
    fn paint_over(&self, ui: &mut Ui, view: &View, frame: &Frame, alpha: f32) {
        if alpha <= 0.0 {
            return;
        }
        if alpha >= 1.0 {
            self.paint(ui, view, frame);
            return;
        }
        let old = ui.opacity();
        ui.set_opacity(alpha);
        self.paint(ui, view, frame);
        ui.set_opacity(old);
    }

    /// The layers: the backgrounds and the wordmark, the focus bars, the controls (each in its
    /// state), the static art over them, the step keys and the selection marks.
    fn paint(&self, ui: &mut Ui, view: &View, f: &Frame) {
        for r in &self.under {
            if r.kind == "logo" {
                let rect = view.rect(r.x, r.y, r.w, r.h);
                crate::logo_anim::paint_logo_in(ui, &self.parts, &r.part, rect, f.logo_t);
                continue;
            }
            // the plugin's variant (its own transport background, task-201)
            let name = r.param("plugin").filter(|_| f.plugin).unwrap_or(&r.part);
            self.paint_row(ui, name, view, r);
        }
        for r in &self.focus {
            let on = r.row() == Some(f.panel.focus);
            let name = r.param("on").filter(|_| on).unwrap_or(&r.part);
            self.paint_row(ui, name, view, r);
        }
        let controls = &self.layout.controls;
        for (i, c) in controls.iter().enumerate() {
            if !(f.hidden)(&c.id) {
                let pressed = f.pressed.get(i).copied().unwrap_or(false);
                self.paint_control(ui, view, f, c, pressed);
            }
        }
        for r in &self.over {
            self.paint_row(ui, &r.part, view, r);
        }
        for c in controls.iter().filter(|c| c.kind == "steps") {
            if !(f.hidden)(&c.id) {
                let name = self.part_name(f.panel, c, false, 0.0);
                self.paint_row(ui, &name, view, c);
            }
        }
        for m in &self.marks {
            self.paint_mark(ui, view, f, m);
        }
    }
}

/// The classic skin's layout table: `assets/ui/classic.tsv` (the frozen set's table).
pub const CLASSIC_TSV: &str = include_str!("../../../../assets/ui/classic.tsv");

/// The modern skin: `assets/ui/layout.tsv` and the embedded parts.
pub fn modern() -> Arc<SvgSkin> {
    static SKIN: OnceLock<Arc<SvgSkin>> = OnceLock::new();
    SKIN.get_or_init(|| {
        let skin = SvgSkin::new(crate::layout::LAYOUT_TSV, PartSet::embedded().clone());
        Arc::new(skin.expect("the modern skin's layout.tsv"))
    })
    .clone()
}

/// The classic skin: `assets/ui/classic.tsv` and the frozen `assets/ui-classic` parts.
pub fn classic() -> Arc<SvgSkin> {
    static SKIN: OnceLock<Arc<SvgSkin>> = OnceLock::new();
    SKIN.get_or_init(|| {
        let skin = SvgSkin::new(CLASSIC_TSV, PartSet::classic().clone());
        Arc::new(skin.expect("the classic skin's classic.tsv"))
    })
    .clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every part a table names is in its skin's set.
    fn table_names_only_parts_of_its_set(skin: &SvgSkin, table: &str) {
        let rows = table::parse(table).unwrap();
        let has = |n: &str| n == "-" || skin.parts().part(n).is_some();
        for r in &rows {
            match r.kind.as_str() {
                "panel" | "row" | "strip" | "select" | "display" => {}
                "knob" => {
                    // the sprite knobs carry their state in the frames (`knob_909s_0..64`)
                    if has(&format!("{}_0", r.part)) {
                        assert!(has(&format!("{}_64", r.part)), "{}", r.id);
                    } else {
                        assert!(has(&format!("{}_body", r.part)), "{}", r.id);
                        assert!(has(&format!("{}_pointer", r.part)), "{}", r.id);
                    }
                }
                _ => assert!(has(&r.part), "{}: {}", r.id, r.part),
            }
            for key in ["on", "off", "lit", "litsel", "plugin", "glass"] {
                if let Some(p) = r.param(key) {
                    assert!(has(p), "{} {key}={p}", r.id);
                }
            }
        }
    }

    /// Every part the modern table names is in the embedded set.
    #[test]
    fn the_modern_table_names_only_parts_of_its_set() {
        table_names_only_parts_of_its_set(&modern(), crate::layout::LAYOUT_TSV);
        assert_eq!(
            hex_color("e8e2c2"),
            Some(Color32::from_rgb(0xe8, 0xe2, 0xc2))
        );
        assert_eq!(hex_color("e8e2c"), None);
    }

    /// Every part the classic table names is in the frozen set.
    #[test]
    fn the_classic_table_names_only_parts_of_its_set() {
        table_names_only_parts_of_its_set(&classic(), CLASSIC_TSV);
    }

    /// The tall panel: the rows grow to fill a taller height, the header stays put,
    /// the wood cheeks grow to the full height, and the controller's areas move with
    /// the painting. At 1315 the rows are 230 high, twice their 115: every control
    /// keeps its x and width and doubles its height.
    #[test]
    fn the_tall_panel_grows_its_rows() {
        let skin = modern();
        assert!(skin.stretched_skin(740.0).is_none());
        assert!(skin.stretched_skin(100.0).is_none());
        let tall = skin
            .stretched_skin(1315.0)
            .expect("a taller panel stretches");
        assert_eq!(tall.layout().size, egui::vec2(624.0, 1315.0));
        let at = |id: &str| {
            tall.layout()
                .control(id)
                .map(|c| (c.x, c.y, c.w, c.h))
                .unwrap()
        };
        assert_eq!(at("transport.play"), (112.0, 21.0, 32.0, 25.0));
        assert_eq!(at("tb303_1.tune"), (162.0, 165.0 + 12.0 * 2.0, 30.0, 60.0));
        assert_eq!(
            at("tb303_2.tune"),
            (162.0, 165.0 + 230.0 + 12.0 * 2.0, 30.0, 60.0)
        );
        assert_eq!(
            at("tr808.bd_level"),
            (126.0, 165.0 + 230.0 * 2.0 + 9.0 * 2.0, 13.0, 26.0)
        );
        assert_eq!(
            at("tr909.step1"),
            (
                119.0,
                165.0 + 230.0 * 3.0 + (595.4 - 510.0) * 2.0,
                16.4,
                16.8 * 2.0
            )
        );
        assert_eq!(
            at("ondamoler.load"),
            (305.5, 165.0 + 230.0 * 4.0 + 4.0 * 2.0, 17.0, 20.0)
        );
        // the backgrounds grow with their rows, and the wood cheeks grow
        let bg = |part: &str| {
            tall.under
                .iter()
                .find(|r| r.part == part)
                .map(|r| (r.x, r.y, r.w, r.h))
                .unwrap()
        };
        assert_eq!(bg("bg_tb303"), (90.0, 165.0, 366.0, 230.0));
        assert_eq!(bg("bg_tr909"), (90.0, 165.0 + 230.0 * 3.0, 366.0, 230.0));
        // the wood cheeks grow split across their two 370 tiles each
        let tile = 370.0 * (1315.0 / 740.0);
        assert_eq!(bg("wood_left_1"), (0.0, 0.0, 16.0, tile));
        assert_eq!(bg("wood_left_2"), (0.0, tile, 16.0, tile));
        assert_eq!(bg("wood_right_1"), (608.0, 0.0, 16.0, tile));
        assert_eq!(bg("wood_right_2"), (608.0, tile, 16.0, tile));
        assert_eq!(bg("bg_transport"), (16.0, 0.0, 592.0, 50.0));
        // the rows' focus areas grow with them, and the header holds no row
        let l = tall.layout();
        let at = |x: f32, y: f32| l.row_at(egui::pos2(x, y));
        assert_eq!(at(100.0, 160.0), None);
        assert_eq!(at(100.0, 200.0), Some(0));
        assert_eq!(at(100.0, 400.0), Some(1));
        assert_eq!(at(100.0, 1314.9), Some(4));
        assert_eq!(at(100.0, 1315.0), None);
        // the trait path stretches the same skin
        assert!(skin.stretched(1315.0).is_some());
        assert!(skin.stretched(740.0).is_none());
    }

    /// The focus mode's one row alone: only its sections, rebased to their bounding box
    /// (the pattern bars widen rows 0..=3 to 510, the sampler's mixer to 592), the
    /// logo left out, the row's focus area keeping the row's own index.
    #[test]
    fn the_focused_skin_holds_one_row() {
        let skin = modern();
        assert!(skin.focused_skin(5).is_none());
        let f808 = skin.focused_skin(2).expect("the 808 focuses");
        assert_eq!(f808.layout().size, egui::vec2(510.0, 115.0));
        assert!(f808.layout().logo.is_none());
        let at = |id: &str| f808.layout().control(id).map(|c| (c.x, c.y, c.w, c.h));
        assert_eq!(
            at("tr808.bd_level"),
            Some((126.0 - 16.0, 404.0 - 395.0, 13.0, 13.0))
        );
        assert_eq!(
            at("tr808.step1"),
            Some((106.0 - 16.0, 485.2 - 395.0, 12.6, 19.0))
        );
        assert_eq!(at("transport.play"), None);
        assert_eq!(at("tb303_1.tune"), None);
        let bg = |part: &str| {
            f808.under
                .iter()
                .find(|r| r.part == part)
                .map(|r| (r.x, r.y, r.w, r.h))
        };
        assert_eq!(bg("bg_tr808"), Some((90.0 - 16.0, 0.0, 366.0, 115.0)));
        assert_eq!(bg("wood_left_1"), None);
        assert_eq!(bg("wood_left_2"), None);
        // the row's focus area is the whole focused panel, and it still names row 2
        let l = f808.layout();
        assert_eq!(l.row_at(egui::pos2(100.0, 50.0)), Some(2));
        assert_eq!(l.row_at(egui::pos2(100.0, 115.0)), None);
        let f3m = skin.focused_skin(4).expect("the sampler focuses");
        assert_eq!(f3m.layout().size, egui::vec2(592.0, 115.0));
        assert_eq!(
            f3m.layout()
                .control("ondamoler.load")
                .map(|c| (c.x, c.y, c.w, c.h)),
            Some((305.5 - 16.0, 629.0 - 625.0, 17.0, 10.0))
        );
        // the trait path focuses the same skin
        assert!(skin.focused(2).is_some());
        assert!(skin.focused(5).is_none());
    }

    #[test]
    fn the_page_is_the_header_plus_one_row() {
        let skin = modern();
        assert!(skin.page_skin(5).is_none());
        let p808 = skin.page_skin(2).expect("the 808 pages");
        assert_eq!(p808.layout().size, egui::vec2(624.0, 280.0));
        assert!(p808.layout().logo.is_some());
        let at = |id: &str| p808.layout().control(id).map(|c| (c.x, c.y, c.w, c.h));
        assert_eq!(at("transport.play"), Some((112.0, 21.0, 32.0, 25.0)));
        assert_eq!(at("tb303_1.tune"), None);
        assert_eq!(at("rack.add"), None);
        assert_eq!(
            at("tr808.bd_level"),
            Some((126.0, 404.0 - 230.0, 13.0, 13.0))
        );
        assert_eq!(at("tr808.step1"), Some((106.0, 485.2 - 230.0, 12.6, 19.0)));
        let bg = |part: &str| {
            p808.under
                .iter()
                .find(|r| r.part == part)
                .map(|r| (r.x, r.y, r.w, r.h))
        };
        assert_eq!(bg("bg_tr808"), Some((90.0, 165.0, 366.0, 115.0)));
        assert_eq!(bg("wood_left_1"), Some((0.0, 0.0, 16.0, 140.0)));
        assert_eq!(bg("wood_left_2"), Some((0.0, 140.0, 16.0, 140.0)));
        // the row's focus area is the page's row, and it still names row 2
        let l = p808.layout();
        assert_eq!(l.row_at(egui::pos2(100.0, 200.0)), Some(2));
        assert_eq!(l.row_at(egui::pos2(100.0, 100.0)), None);
        let p303 = skin.page_skin(0).expect("the first 303 pages");
        assert_eq!(p303.layout().size, egui::vec2(624.0, 280.0));
        assert_eq!(
            p303.layout()
                .control("tb303_1.tune")
                .map(|c| (c.x, c.y, c.w, c.h)),
            Some((162.0, 177.0, 30.0, 30.0))
        );
        let p3m = skin.page_skin(4).expect("the sampler pages");
        assert_eq!(
            p3m.layout()
                .control("ondamoler.load")
                .map(|c| (c.x, c.y, c.w, c.h)),
            Some((305.5, 629.0 - 460.0, 17.0, 10.0))
        );
        // the trait path pages the same skin, and the classic never pages
        assert!(skin.page(2).is_some());
        assert!(skin.page(5).is_none());
        assert!(classic().page(0).is_none());
    }
}
