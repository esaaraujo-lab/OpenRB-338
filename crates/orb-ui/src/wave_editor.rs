//! The 3-M4T1C wave editor: a floating window over the panel, "3-M4T1C Wave Editor",
//! that shows one lane's sample and trims it (start/end in frames, non-destructive).
//! It opens from a double-click on the wave screen or Edit > 3-M4T1C Wave Editor...
//! The trim is the lane's played region: the voice starts at the start and stops at
//! the end (the end clamped to the wave's frame count); the whole sample stays in
//! the song (the SMPL chunk v2 carries the trim). A lane's LOAD and Clear live here
//! too, next to the trim.

use egui::{Color32, Context, Rect, Sense, Stroke, Ui, pos2, vec2};

use crate::app::App;
use crate::editor_frame::{self as frame, Placing};

/// The lane names, BD..RC (the 909's columns).
pub const LANE_NAMES: [&str; 11] = [
    "BD", "SD", "LT", "MT", "HT", "RS", "CP", "CH", "OH", "CC", "RC",
];

/// What the window asks for, run by [`App::wave_editor_act`].
pub enum WaveAct {
    /// Show lane `lane` (0..=10).
    Select(usize),
    /// The trim of the shown lane (start/end in frames).
    Trim(u32, u32),
    /// LOAD a sample into the shown lane.
    Load,
    /// Clear the shown lane's sample (and its trim).
    Clear,
}

/// The editor's state, kept by the app (`App::wave_editor`).
#[derive(Clone, Debug, Default)]
pub struct Editor {
    /// Whether the window is open.
    pub open: bool,
    /// The lane it shows (0..=10, BD..RC).
    pub lane: usize,
    /// The window's placing and place.
    win: Placing,
    /// Where the window drew its parts last (for tests and the pointer).
    hits: Hits,
}

/// Where the window drew its wave and buttons last.
#[derive(Clone, Debug, Default)]
struct Hits {
    wave: Option<Rect>,
    buttons: Vec<(&'static str, Rect)>,
}

/// The window's title.
pub fn title() -> &'static str {
    "3-M4T1C Wave Editor"
}

/// The Edit menu's item that opens it (the ellipsis: it opens a window).
pub fn menu_item() -> &'static str {
    "3-M4T1C Wave Editor..."
}

/// The salt of the window's ids (the window's id is `egui::Id::unique(salt())`).
pub fn salt() -> &'static str {
    "orb_wave_editor_3m4t1c"
}

/// What the window shows of the song in a frame.
struct Shown {
    lane: usize,
    name: Option<String>,
    envelope: Option<std::sync::Arc<Vec<f32>>>,
    len: Option<usize>,
    trim: (u32, u32),
}

impl App {
    /// The wave editor.
    pub fn wave_editor(&self) -> &Editor {
        &self.wave_editor
    }

    /// Edit > 3-M4T1C Wave Editor... and a double-click on the wave screen: opens the
    /// window on the selected lane (the AC pad shows BD), or brings it to the front and
    /// switches it to that lane. Nothing without a song.
    pub fn open_wave_editor(&mut self) {
        if self.link.is_none() {
            return;
        }
        let lane = self.panel.sampler_inst.checked_sub(1).unwrap_or(0).min(10);
        let e = &mut self.wave_editor;
        e.lane = lane;
        e.win.open(e.open);
        e.open = true;
    }

    /// Where the window was drawn last (`None` when closed).
    pub fn wave_editor_window(&self) -> Option<Rect> {
        let e = &self.wave_editor;
        e.win.window.filter(|_| e.open)
    }

    /// Where the window drew its button `name` last ("LOAD", "Clear", a lane name).
    pub fn wave_editor_hit(&self, name: &str) -> Option<Rect> {
        self.wave_editor
            .hits
            .buttons
            .iter()
            .find(|(n, _)| *n == name)
            .map(|&(_, r)| r)
    }

    /// Where the window drew its wave last.
    pub fn wave_editor_wave(&self) -> Option<Rect> {
        self.wave_editor.hits.wave
    }

    /// Draws the window when it is open, and runs what it asks for.
    pub(crate) fn wave_editor_ui(&mut self, ctx: &Context) {
        if !self.wave_editor.open {
            return;
        }
        if self.link.is_none() {
            self.wave_editor.open = false;
            return;
        }
        let lane = self.wave_editor.lane.min(10);
        let shown = Shown {
            lane,
            name: self.panel.sampler_samples[lane]
                .as_ref()
                .map(|s| s.name.clone()),
            envelope: self.sampler_waves[lane].clone(),
            len: self.sampler_wave_len[lane],
            trim: self.panel.sampler_trim[lane],
        };
        let mut acts = Vec::new();
        let mut win = std::mem::take(&mut self.wave_editor.win);
        let editor = &mut self.wave_editor;
        let spec = frame::Spec {
            id: egui::Id::unique(salt()),
            title: title(),
            saved: None,
            guess: vec2(520.0, 320.0),
            keep: false,
        };
        let out = frame::show_window(ctx, spec, &mut win, |ui| {
            window_ui(ui, editor, &shown, &mut acts);
        });
        self.wave_editor.win = win;
        if out.pressed {
            self.editor_focus = Some(4);
        }
        for a in acts {
            self.wave_editor_act(a);
        }
        if !self.wave_editor.open {
            // the close button closed the window: the focus leaves the sampler's row
            if self.editor_focus == Some(4) {
                self.editor_focus = None;
            }
        }
    }

    /// Runs what the window asked for.
    fn wave_editor_act(&mut self, a: WaveAct) {
        match a {
            WaveAct::Select(lane) => {
                self.wave_editor.lane = lane.min(10);
            }
            WaveAct::Trim(start, end) => {
                let lane = self.wave_editor.lane.min(10);
                let (start, end) = if start <= end {
                    (start, end)
                } else {
                    (end, start)
                };
                if self.panel.sampler_trim[lane] != (start, end) {
                    self.panel.sampler_trim[lane] = (start, end);
                    self.doc.modified = true;
                    self.panel.emit(crate::model::Event::Studio(
                        crate::model::StudioUiEvent::Edit,
                    ));
                }
            }
            WaveAct::Load => {
                let lane = self.wave_editor.lane.min(10);
                self.studio_load(lane);
            }
            WaveAct::Clear => {
                let lane = self.wave_editor.lane.min(10);
                if self.panel.sampler_samples[lane].is_some() {
                    self.panel.sampler_samples[lane] = None;
                    self.sampler_waves[lane] = None;
                    self.sampler_wave_len[lane] = None;
                    self.panel.sampler_trim[lane] =
                        orb_engine::studio::sampler::default_trim()[lane];
                    self.doc.modified = true;
                    if let Some(link) = &mut self.link {
                        link.send_extension(orb_player::Command::StudioSample {
                            lane: lane as u8,
                            wave: None,
                        });
                    }
                }
            }
        }
    }
}

/// Draws the window's content; the acts it asks for.
fn window_ui(ui: &mut Ui, e: &mut Editor, s: &Shown, acts: &mut Vec<WaveAct>) {
    e.hits.buttons.clear();
    frame::compact(ui);
    // ---- the top row: the lane, then LOAD and Clear ----
    ui.horizontal(|ui| {
        for (i, name) in LANE_NAMES.iter().enumerate() {
            let selected = i == s.lane;
            let r = ui.selectable_label(selected, *name);
            e.hits.buttons.push((name, r.rect));
            if r.clicked() && !selected {
                acts.push(WaveAct::Select(i));
            }
        }
        ui.separator();
        let load = ui.add_enabled(true, egui::Button::new("LOAD"));
        e.hits.buttons.push(("LOAD", load.rect));
        if load.clicked() {
            acts.push(WaveAct::Load);
        }
        let clear = ui.add_enabled(s.name.is_some(), egui::Button::new("Clear"));
        e.hits.buttons.push(("Clear", clear.rect));
        if clear.clicked() {
            acts.push(WaveAct::Clear);
        }
    });
    ui.add_space(4.0);
    // ---- the sample's name (or that the lane is empty) ----
    let label = match &s.name {
        Some(name) => format!("{} — {} frames", name, s.len.unwrap_or(0)),
        None => "Empty lane — LOAD a sample".to_string(),
    };
    ui.label(label);
    ui.add_space(4.0);
    // ---- the wave: the lane's peak envelope, the trim darkened outside ----
    let (wave_rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 180.0), Sense::hover());
    e.hits.wave = Some(wave_rect);
    paint_envelope(ui, wave_rect, s);
    ui.add_space(6.0);
    // ---- START and END, in frames ----
    let Some(len) = s.len else {
        ui.label("No sample: the trim needs a loaded sample.");
        return;
    };
    let len = len as u32;
    let mut start = s.trim.0.min(len);
    let mut end = s.trim.1.min(len);
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label("START");
        let r = ui.add(
            egui::Slider::new(&mut start, 0..=end)
                .show_value(true)
                .text("frames"),
        );
        changed |= r.changed();
        ui.label("END");
        let r = ui.add(
            egui::Slider::new(&mut end, start..=len)
                .show_value(true)
                .text("frames"),
        );
        changed |= r.changed();
    });
    if changed {
        acts.push(WaveAct::Trim(start, end));
    }
}

/// The lane's peak envelope as a stroked outline about the screen's center line, in
/// green, with the parts outside the trim under a dark veil (the panel's wave screen,
/// `skin::svg::paint_wave`, larger).
fn paint_envelope(ui: &mut Ui, r: Rect, s: &Shown) {
    let Some(envelope) = &s.envelope else {
        return;
    };
    let n = envelope.len();
    if n < 2 {
        return;
    }
    let p = ui.painter();
    let mid = r.center().y;
    let half = r.height() / 2.0 - 1.0;
    let len = s.len.unwrap_or(0) as f32;
    let (start, end) = if len > 0.0 {
        (
            (s.trim.0 as f32 / len).clamp(0.0, 1.0),
            (s.trim.1 as f32 / len).clamp(0.0, 1.0),
        )
    } else {
        (0.0, 1.0)
    };
    let outside = |a: f32, b: f32| {
        let x0 = r.left() + a * r.width();
        let x1 = r.left() + b * r.width();
        if x1 > x0 {
            p.add(egui::Shape::rect_filled(
                Rect::from_min_size(pos2(x0, r.top() + 1.0), vec2(x1 - x0, r.height() - 2.0)),
                0.0,
                Color32::from_black_alpha(150),
            ));
        }
    };
    outside(0.0, start);
    outside(end, 1.0);
    // the peak envelope mirrored about the center line, bucketed to the width
    let stroke = Stroke::new(1.0, Color32::from_rgb(0x4a, 0xe0, 0x3c));
    let buckets = ((r.width().ceil() as usize).max(2)).min(n);
    let mut top = Vec::with_capacity(buckets);
    let mut bottom = Vec::with_capacity(buckets);
    for i in 0..buckets {
        let from = i * n / buckets;
        let to = ((i + 1) * n / buckets).max(from + 1).min(n);
        let peak = envelope[from..to]
            .iter()
            .fold(0.0f32, |a, &b| a.max(b.abs()));
        let x = r.left() + (i as f32 + 0.5) / buckets as f32 * r.width();
        let y = peak.clamp(0.0, 1.0) * half;
        top.push(pos2(x, mid - y));
        bottom.push(pos2(x, mid + y));
    }
    p.add(egui::Shape::line(top, stroke));
    p.add(egui::Shape::line(bottom, stroke));
}
