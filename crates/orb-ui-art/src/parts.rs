//! Every part of the panel's art, drawn in code: the redesign of task-179, ported from the
//! mockup the user approved on 2026-11-13 (its numbers, colors, gradients and filters; the
//! mockup's `mock.py` drew the panel as one SVG, here it is cut into the app's parts).
//!
//! A part's `w` x `h` is its control's rectangle in panel pixels (the hit area), with the art
//! drawn relative to the rectangle's top-left; `bleed` is how far the art reaches beyond it
//! (shadows, halos, glows). A background is drawn relative to its section's origin.
//!
//! Naming: `<control>_<state>`. Push buttons have `rest` and `pressed`, toggles `off` and `on`,
//! buttons that light up also `lit`.

#![allow(clippy::too_many_arguments)]

use crate::svg::{Part, Svg, n, pal, polar};
use crate::text::{self, Anchor, Label};
use base64::Engine as _;

/// The sweep of a knob: the pointer turns from -KNOB_SWEEP to +KNOB_SWEEP degrees (0 =
/// straight up, clockwise positive) as the value goes 0 to 1.
pub const KNOB_SWEEP: f32 = 135.0;

/// A knob style: its rectangle and the center the pointer turns about. The layers are
/// `<name>_body` (static) and `<name>_pointer` (drawn straight up); no value arc.
pub struct KnobDesign {
    pub name: &'static str,
    pub w: f32,
    pub h: f32,
    pub cx: f32,
    pub cy: f32,
    pub bleed: f32,
}

pub const KNOBS: [KnobDesign; 9] = [
    KnobDesign {
        // the ORB-338X 303's knob (27 px, a light cap on a dark rim, the pointer
        // black): ported from the ORB clone, not the mockup's black machined knob
        name: "knob_303",
        w: 27.0,
        h: 27.0,
        cx: 13.5,
        cy: 13.5,
        bleed: 1.0,
    },
    KnobDesign {
        name: "knob_808_red",
        w: 13.0,
        h: 13.0,
        cx: 6.5,
        cy: 6.5,
        bleed: 2.5,
    },
    KnobDesign {
        name: "knob_808_white",
        w: 13.0,
        h: 13.0,
        cx: 6.5,
        cy: 6.5,
        bleed: 2.5,
    },
    KnobDesign {
        name: "knob_909",
        w: 12.0,
        h: 12.0,
        cx: 6.0,
        cy: 6.0,
        bleed: 2.0,
    },
    // The gray sections' knobs: shuffle, the mixer's pan and delay send, the effects'.
    KnobDesign {
        name: "knob_gray",
        w: 18.0,
        h: 19.0,
        cx: 9.0,
        cy: 9.5,
        bleed: 3.0,
    },
    // The 3-M4T1C row's own FX plates' knob: a frame of the community 909 skin's small
    // knob sprite (the pointer baked at 65 angles), no body/pointer of its own.
    KnobDesign {
        name: "knob_909s",
        w: 19.0,
        h: 19.0,
        cx: 9.5,
        cy: 9.5,
        bleed: 0.0,
    },
    // The ORB-338X 303's LFO knobs (12 px): a black body with a white pointer and a
    // red arc, the 909's small knob with a red arc.
    KnobDesign {
        name: "knob_lfo",
        w: 12.0,
        h: 12.0,
        cx: 6.0,
        cy: 6.0,
        bleed: 1.0,
    },
    // The ORB-338X mixer's knobs: PAN (22 px, dark slate with a light pointer and an
    // amber arc) and the effects/EQ small knobs (14 px, dark slate with a dark rim).
    KnobDesign {
        name: "knob_22",
        w: 22.0,
        h: 22.0,
        cx: 11.0,
        cy: 11.0,
        bleed: 1.0,
    },
    KnobDesign {
        name: "knob_small",
        w: 14.0,
        h: 14.0,
        cx: 7.0,
        cy: 7.0,
        bleed: 1.0,
    },
];

// ---------------------------------------------------------------- primitives

/// The gray of the plates.
pub const GRAY: &str = "#5f7079";

/// The effects strip's dark plate (the strip's panels are dark, not the transport gray).
pub const GRAY_FX: &str = "#232326";
/// The panel's dark seams between the plates.
pub const SEAM: &str = "#14181b";

fn rect(s: &mut Svg, x: f32, y: f32, w: f32, h: f32, rx: f32, fill: &str, extra: &str) {
    s.rect_e(x, y, w, h, rx, fill, extra);
}

fn line(s: &mut Svg, x1: f32, y1: f32, x2: f32, y2: f32, stroke: &str, w: f32, extra: &str) {
    s.line_e(x1, y1, x2, y2, stroke, w, extra);
}

fn circle(s: &mut Svg, cx: f32, cy: f32, r: f32, fill: &str, extra: &str) {
    s.circle_e(cx, cy, r, fill, extra);
}

/// The attributes of a stroke of `color` and width `w`.
fn sk(color: &str, w: f32) -> String {
    format!(r#"stroke="{color}" stroke-width="{}""#, n(w))
}

/// An unfilled path `d` stroked in `color`, width `w`, with `extra` attributes.
fn stroke_path(s: &mut Svg, d: &str, color: &str, w: f32, extra: &str) {
    s.raw(&format!(
        r#"<path d="{d}" fill="none" {} {extra}/>"#,
        sk(color, w)
    ));
}

/// A text's style: the mockup's `text` and `stext` arguments.
#[derive(Clone, Copy)]
struct St {
    fill: &'static str,
    anchor: Anchor,
    weight: u16,
    ls: f32,
}

impl St {
    /// The printed label on gray (the mockup's `stext` defaults).
    const fn label() -> Self {
        Self {
            fill: "#edf1f3",
            anchor: Anchor::Middle,
            weight: 500,
            ls: 0.15,
        }
    }
    /// Plain text (the mockup's `text` defaults).
    const fn plain(fill: &'static str) -> Self {
        Self {
            fill,
            anchor: Anchor::Middle,
            weight: 700,
            ls: 0.0,
        }
    }
    const fn start(mut self) -> Self {
        self.anchor = Anchor::Start;
        self
    }
    const fn end(mut self) -> Self {
        self.anchor = Anchor::End;
        self
    }
    const fn w(mut self, weight: u16) -> Self {
        self.weight = weight;
        self
    }
    const fn ls(mut self, ls: f32) -> Self {
        self.ls = ls;
        self
    }
    const fn fill(mut self, fill: &'static str) -> Self {
        self.fill = fill;
        self
    }
}

fn label<'a>(x: f32, y: f32, t: &'a str, size: f32, st: St) -> Label<'a> {
    Label {
        x,
        y,
        text: t,
        size,
        anchor: st.anchor,
        weight: st.weight,
        spacing: st.ls,
    }
}

/// Text in Inter, as outlines; (x, y) is the baseline point of the anchor.
fn text(s: &mut Svg, x: f32, y: f32, t: &str, size: f32, st: St, extra: &str) {
    text::draw(s, &label(x, y, t, size, st), st.fill, extra);
}

/// A label printed on the panel: the text with a soft dark copy 0.45 px down and right.
fn stext(s: &mut Svg, x: f32, y: f32, t: &str, size: f32, st: St) {
    let d = text::outline(&label(x, y, t, size, st));
    if d.is_empty() {
        return;
    }
    s.raw(&format!(
        r##"<path transform="translate(0.45 0.45)" d="{d}" fill="#1b262c" opacity="0.75"/>"##
    ));
    s.raw(&format!(r#"<path d="{d}" fill="{}"/>"#, st.fill));
}

/// A section plate: the dark seam around and the face.
fn plate(s: &mut Svg, x: f32, y: f32, w: f32, h: f32, fill: &str) {
    rect(s, x, y, w, h, 0.0, SEAM, "");
    rect(s, x + 0.5, y + 0.5, w - 1.0, h - 1.0, 0.8, fill, "");
}

/// A plate's light top and left edge and dark bottom and right edge.
fn plate_edges(s: &mut Svg, x: f32, y: f32, w: f32, h: f32) {
    let d = format!(
        "M{} {} V{} H{}",
        n(x + 0.9),
        n(y + h - 1.0),
        n(y + 0.9),
        n(x + w - 1.0)
    );
    stroke_path(s, &d, "#fff", 0.6, r#"stroke-opacity="0.28""#);
    let d = format!(
        "M{} {} V{} H{}",
        n(x + w - 0.9),
        n(y + 1.2),
        n(y + h - 0.9),
        n(x + 1.2)
    );
    stroke_path(s, &d, "#000", 0.6, r#"stroke-opacity="0.45""#);
}

/// The speckle of the plates (filter, opacity), and the 808's and the 909's.
const GRAIN_GRAY: [(&str, f32); 4] = [
    ("grD", 0.46),
    ("grL", 0.32),
    ("blotD", 0.11),
    ("blotL", 0.06),
];
const GRAIN_909: [(&str, f32); 2] = [("marble", 0.07), ("grD", 0.08)];

/// The speckle over the plate (x, y, w, h) of a part placed at (ox, oy) of the panel: the
/// noise is laid in panel coordinates, so every plate has its own speckle, the speckle the
/// mockup laid over the whole panel at once.
fn grain(s: &mut Svg, r: (f32, f32, f32, f32), ox: f32, oy: f32, layers: &[(&str, f32)]) {
    let (x, y, w, h) = r;
    let id = s.uid("grain");
    s.raw(&format!(
        r#"<clipPath id="{id}"><rect x="{}" y="{}" width="{}" height="{}" rx="0.8"/></clipPath>"#,
        n(x + 0.5),
        n(y + 0.5),
        n(w - 1.0),
        n(h - 1.0)
    ));
    s.g("", &format!(r#"clip-path="url(#{id})""#));
    s.g(&format!("translate({} {})", n(-ox), n(-oy)), "");
    for (f, op) in layers {
        // the fine speckle is a repeating tile (`pgrD`, `pgrL`), the rest noise over the plate
        let (fill, extra) = match *f {
            "grD" | "grL" => (format!("url(#p{f})"), format!(r#"opacity="{}""#, n(*op))),
            _ => (
                "#000".to_string(),
                format!(r#"filter="url(#{f})" opacity="{}""#, n(*op)),
            ),
        };
        rect(s, x + ox, y + oy, w, h, 0.0, &fill, &extra);
    }
    s.end_g().end_g();
}

/// A round LED of radius `r` at (cx, cy); `color` is R, G or Y. Lit, it has a highlight and a
/// halo of 2.6 r.
fn led_round(s: &mut Svg, cx: f32, cy: f32, r: f32, color: &str, on: bool) {
    if on {
        circle(s, cx, cy, r * 2.6, &format!("url(#halo{color})"), "");
    }
    circle(s, cx, cy, r + 0.45, "#0b0b0b", r#"opacity="0.85""#);
    let off = if on { "" } else { "off" };
    circle(s, cx, cy, r, &format!("url(#led{color}{off})"), "");
    if on {
        circle(
            s,
            cx - r * 0.3,
            cy - r * 0.35,
            r * 0.3,
            "#fff",
            r#"opacity="0.8""#,
        );
    }
}

/// The dark frame and the face of a seven-segment display (the digits are parts).
fn display_frame(s: &mut Svg, x: f32, y: f32, w: f32, h: f32) {
    rect(s, x - 0.8, y - 0.8, w + 1.6, h + 1.6, 0.8, "#0a0a0a", "");
    rect(s, x, y, w, h, 0.4, "#1c0505", "");
}

/// The dark frame of a pair of arrow keys (up at (x, y), down at (x, y + 9)).
fn arrows_frame(s: &mut Svg, x: f32, y: f32) {
    rect(s, x - 0.4, y - 0.4, 11.8, 18.8, 0.9, "#0d0d0d", "");
}

/// The tick marks of a knob centered at (cx, cy) between radii r0 and r1.
fn knob_ticks(
    s: &mut Svg,
    cx: f32,
    cy: f32,
    r0: f32,
    r1: f32,
    count: usize,
    stroke: &str,
    w: f32,
    opacity: f32,
) {
    let mut d = String::new();
    for i in 0..count {
        let ang = (-135.0 + 270.0 * i as f32 / (count - 1) as f32).to_radians();
        let (sn, c) = (ang.sin(), -ang.cos());
        d += &format!(
            "M{} {} L{} {}",
            n(cx + r0 * sn),
            n(cy + r0 * c),
            n(cx + r1 * sn),
            n(cy + r1 * c)
        );
    }
    let extra = format!(r#"stroke-linecap="round" opacity="{}""#, n(opacity));
    stroke_path(s, &d, stroke, w, &extra);
}

/// A knob's cast shadow: the body swept from the center toward the lower right, twice.
fn knob_shadow(s: &mut Svg, dx: f32, dy: f32, w0: f32, a0: f32, w1: f32, a1: f32) {
    for (w, a) in [(w0, a0), (w1, a1)] {
        let d = format!("M0 0 L{} {}", n(dx), n(dy));
        let extra = format!(r#"stroke-linecap="round" opacity="{}""#, n(a));
        stroke_path(s, &d, "#000", w, &extra);
    }
}

/// The pointer line of a knob, straight up from the center (cx, cy).
fn pointer(s: &mut Svg, cx: f32, cy: f32, y0: f32, y1: f32, stroke: &str, w: f32, cap: bool) {
    let cap = if cap {
        r#" stroke-linecap="round""#
    } else {
        ""
    };
    s.raw(&format!(
        r#"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="{stroke}" stroke-width="{}"{cap}/>"#,
        n(cx),
        n(cy + y0),
        n(cx),
        n(cy + y1),
        n(w)
    ));
}

/// The knobs' two layers: the static body (ticks, cast shadow, wall, top) and the pointer.
fn knobs(out: &mut Vec<Part>) {
    for k in &KNOBS {
        // the sprite knob carries its state in its own frames (knob_909s)
        if k.name == "knob_909s" {
            continue;
        }
        let (cx, cy) = (k.cx, k.cy);
        out.push(Part::with_bleed(
            format!("{}_body", k.name),
            k.w,
            k.h,
            k.bleed,
            |s| knob_body(s, k),
        ));
        out.push(Part::with_bleed(
            format!("{}_pointer", k.name),
            k.w,
            k.h,
            k.bleed,
            |s| match k.name {
                // the ORB-338X 303's knob: the cap's darker part turns with the
                // pointer (a chord just over the center, as the ORB clone draws
                // it), and the pointer itself is black, not the mockup's orange
                "knob_303" => {
                    let (r, d) = (6.1_f32, 1.0_f32);
                    let half = (r * r - d * d).sqrt();
                    s.raw(&format!(
                        r##"<path d="M{} {} A{} {} 0 0 1 {} {} Z" fill="#acafb8"/>"##,
                        n(cx - half),
                        n(cy - d),
                        n(r),
                        n(r),
                        n(cx + half),
                        n(cy - d)
                    ));
                    pointer(s, cx, cy, -1.8, -6.0, "#1b1c1e", 1.3, false);
                }
                "knob_808_red" => pointer(s, cx, cy, -2.1, -4.8, "#210403", 1.2, false),
                "knob_808_white" => pointer(s, cx, cy, -2.1, -4.8, "#101112", 1.2, false),
                "knob_909" => pointer(s, cx, cy, -1.9, -4.4, "#ff7a1c", 1.25, false),
                // the ORB-338X LFO knobs: a white pointer; the mixer's: a light one
                "knob_lfo" => pointer(s, cx, cy, -1.3, -3.5, "#fbfbf8", 1.2, false),
                "knob_22" => pointer(s, cx, cy, -2.4, -6.7, "#e6ecef", 1.5, false),
                "knob_small" => pointer(s, cx, cy, -1.4, -4.4, "#e6ecef", 1.1, false),
                _ => pointer(s, cx, cy, -0.7, -5.2, "#fff", 1.1, true),
            },
        ));
    }
}

/// The community 909 skin's small knob sprite (65 frames of 50 x 50, the pointer baked
/// at -135..135 degrees left to right), the fork's `assets/ui/skins/909/knobS.png`: each
/// frame embeds as a data-URI image and is the S·PCF and S·DLY plates' knob at one state.
/// The frame index follows `behavior::knob_angle` (frame 0 at the full left).
const KNOB_909S_FRAMES: usize = 65;

fn knob_909s(out: &mut Vec<Part>) {
    let sprite = image::load_from_memory(include_bytes!("../../../assets/ui/skins/909/knobS.png"))
        .expect("the 909 knob sprite parses")
        .to_rgba8();
    let f = sprite.width() / KNOB_909S_FRAMES as u32;
    let h = sprite.height();
    for i in 0..KNOB_909S_FRAMES {
        let frame = image::imageops::crop_imm(&sprite, f * i as u32, 0, f, h).to_image();
        let mut png = Vec::new();
        image::DynamicImage::ImageRgba8(frame)
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .expect("the knob frame encodes");
        let b64 = base64::engine::general_purpose::STANDARD.encode(&png);
        out.push(Part::new(
            format!("knob_909s_{i}"),
            f as f32,
            h as f32,
            move |s| {
                s.raw(&format!(
                    r#"<image x="0" y="0" width="{}" height="{}" href="data:image/png;base64,{b64}"/>"#,
                    n(f as f32),
                    n(h as f32),
                ));
            },
        ));
    }
}

/// The knurling of a wall between radii `r` and `t`: a dashed ring.
fn knurl(s: &mut Svg, radius: f32, color: &str, op: f32, w: f32, dash: &str) {
    let extra = format!(r#"stroke-opacity="{}" stroke-dasharray="{dash}""#, n(op));
    s.raw(&format!(
        r#"<circle cx="0" cy="0" r="{}" fill="none" {} {extra}/>"#,
        n(radius),
        sk(color, w)
    ));
}

/// The static body of a knob: its ticks, cast shadow, wall and top.
fn knob_body(s: &mut Svg, k: &KnobDesign) {
    let (cx, cy) = (k.cx, k.cy);
    let rim = |w: f32| format!(r#"stroke="url(#gRimLight)" stroke-width="{}""#, n(w));
    match k.name {
        "knob_303" => {
            // the ORB-338X 303's knob (as the reference picture): a dark rim, a gray
            // bezel with a darker inner edge, and a light cap (the color of the 303's
            // paper); the cap's darker part turns with the pointer (drawn on the
            // pointer's layer), and the value ring is the track the app paints over
            circle(s, cx, cy, 12.24, "none", &sk("#00000026", 1.44));
            circle(s, cx, cy, 9.75, "#56575c", "");
            circle(s, cx, cy, 8.9, "#acafb8", "");
            circle(s, cx, cy, 6.6, "#888b92", "");
            circle(s, cx, cy, 6.1, "#c9cbd1", "");
        }
        "knob_lfo" => {
            // the ORB-338X LFO knob: the value ring and a black body with a light rim
            circle(s, cx, cy, 5.4, "none", &sk("#0000002a", 0.9));
            circle(s, cx, cy, 4.0, "#1b1c1e", "");
            circle(s, cx, cy, 3.4, "none", &sk("#ffffff2a", 0.5));
        }
        "knob_22" | "knob_small" => {
            // the ORB-338X mixer's knobs: dark slate with a light rim; the small one
            // has a dark rim under it
            let (ring, r, t) = if k.name == "knob_22" {
                (10.1, 7.9, 7.9)
            } else {
                (6.4, 5.5, 4.9)
            };
            circle(s, cx, cy, ring, "none", &sk("#00000040", 1.4));
            if k.name == "knob_small" {
                circle(s, cx, cy, r, "#0b0d11", "");
            }
            circle(s, cx, cy, t, "#2c3542", "");
            circle(s, cx, cy, t - 0.6, "none", &sk("#ffffff2a", 0.5));
        }
        "knob_808_red" | "knob_808_white" => {
            let (r, t) = (5.75, 4.7);
            s.g_at(cx, cy);
            knob_shadow(s, 1.3, 1.6, 2.0 * r + 1.6, 0.16, 2.0 * r, 0.42);
            circle(s, 0.0, 0.0, r, "url(#g808Collar)", "");
            let face = if k.name == "knob_808_red" {
                "url(#g808RedF)"
            } else {
                "url(#g808WhiteF)"
            };
            circle(s, 0.0, 0.0, t, face, "");
            circle(s, 0.0, 0.0, t - 0.2, "none", &rim(0.4));
            s.end_g();
        }
        "knob_909" => {
            // a dark knob on the dark panel: its ticks are light, its body darker than the
            // panel's mid-gray was
            knob_ticks(s, cx, cy, 5.7, 7.0, 11, "#d8d6d0", 0.5, 0.9);
            let (r, t) = (5.25, 4.55);
            s.g_at(cx, cy);
            knob_shadow(s, 1.1, 1.4, 2.0 * r + 1.2, 0.08, 2.0 * r, 0.25);
            circle(s, 0.0, 0.0, r, "url(#g909Wall)", &sk("#0c0c0b", 0.3));
            circle(s, 0.0, 0.0, t, "url(#g909Top)", "");
            let rim7 = format!(r#"{} opacity="0.7""#, rim(0.35));
            circle(s, 0.0, 0.0, t - 0.15, "none", &rim7);
            s.end_g();
        }
        _ => {
            // the gray sections': a flat blue-gray cap in a black knurled collar
            knob_ticks(s, cx, cy, 9.4, 11.6, 7, "#e6ecef", 0.7, 0.9);
            gray_knob_cap(s, cx, cy);
        }
    }
}

/// The gray knob's collar and cap centered at (cx, cy), without its ticks.
fn gray_knob_cap(s: &mut Svg, cx: f32, cy: f32) {
    let rim = |w: f32| format!(r#"stroke="url(#gRimLight)" stroke-width="{}""#, n(w));
    let (r, t) = (7.7, 5.75);
    s.g_at(cx, cy);
    knob_shadow(s, 1.4, 1.7, 2.0 * r + 1.4, 0.10, 2.0 * r, 0.30);
    circle(s, 0.0, 0.0, r, "url(#gGrayCollar)", &sk("#050506", 0.35));
    knurl(
        s,
        (r + t) / 2.0 + 0.1,
        "#8a9098",
        0.35,
        r - t - 0.5,
        "0.4 0.62",
    );
    circle(s, 0.0, 0.0, t, "url(#gGrayTop)", "");
    circle(s, 0.0, 0.0, t - 0.2, "none", &rim(0.4));
    s.end_g();
}

/// The level fader: the track (11 ticks and the slot, 15 x 54) and the handle (15 x 11).
fn fader(out: &mut Vec<Part>) {
    out.push(Part::with_bleed("fader_track", 15.0, 54.0, 0.5, |s| {
        for i in 0..11 {
            let y = 5.5 + 4.3 * i as f32;
            line(s, 0.8, y, 14.2, y, "#d5dde2", 0.5, r#"opacity="0.8""#);
            line(
                s,
                0.8,
                y + 0.5,
                14.2,
                y + 0.5,
                "#000",
                0.4,
                r#"opacity="0.25""#,
            );
        }
        rect(s, 6.4, 1.5, 2.2, 51.0, 1.1, "url(#gSlot)", "");
    }));
    out.push(Part::with_bleed("fader_handle", 15.0, 11.0, 4.5, |s| {
        rect(
            s,
            1.6,
            2.2,
            14.0,
            11.0,
            1.4,
            "#000",
            r#"opacity="0.45" filter="url(#b1)""#,
        );
        rect(
            s,
            0.4,
            0.0,
            14.2,
            11.0,
            1.3,
            "url(#gFader)",
            r##"stroke="#050506" stroke-width="0.4""##,
        );
        rect(s, 1.1, 0.5, 12.8, 0.6, 0.3, "#fff", r#"opacity="0.35""#);
        rect(s, 0.9, 5.05, 13.2, 0.9, 0.2, "#e9edf0", "");
        for dy in [2.3, 3.6, 7.6, 8.9] {
            rect(s, 1.3, dy, 12.4, 0.35, 0.0, "#000", r#"opacity="0.55""#);
        }
    }));
}

/// A small silver push button of w x h at (x, y) in a dark rim: at rest a light bevel and a
/// soft shadow; pressed, "variant F, dimmed" (the user's choice, 2026-11-13): the bevel and
/// the shadow go, the face is flat and a little lighter with a faint gradient.
fn pill(s: &mut Svg, x: f32, y: f32, w: f32, h: f32, pressed: bool, r: Option<f32>) {
    pill_face(
        s,
        x,
        y,
        w,
        h,
        pressed,
        r,
        "url(#gPill)",
        "url(#gPillFlatLit)",
    );
}

/// A push button's face, silver or green: the same shadow and edge, only the face's
/// gradient changes (`btn_flag_green` is the 303's green buttons).
fn pill_face(
    s: &mut Svg,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    pressed: bool,
    r: Option<f32>,
    face: &str,
    face_lit: &str,
) {
    let r = r.unwrap_or(w.min(h) * 0.22);
    let fr0 = (r - 0.6).max(0.3);
    if !pressed {
        rect(
            s,
            x + 0.6,
            y + 0.9,
            w,
            h,
            r,
            "#000",
            r#"opacity="0.35" filter="url(#b05)""#,
        );
        rect(s, x, y, w, h, r, "#1f2022", "");
        rect(s, x + 0.8, y + 0.8, w - 1.6, h - 1.6, fr0, face, "");
        let d = format!(
            "M{} {} V{} H{}",
            n(x + 1.2),
            n(y + h - 1.3),
            n(y + 1.2),
            n(x + w - 1.3)
        );
        stroke_path(s, &d, "#fff", 0.5, r#"stroke-opacity="0.9""#);
    } else {
        rect(s, x, y, w, h, r, "#1f2022", "");
        rect(s, x + 0.8, y + 0.8, w - 1.6, h - 1.6, fr0, face_lit, "");
        flat_ring(
            s,
            x + 1.15,
            y + 1.15,
            w - 2.3,
            h - 2.3,
            (fr0 - 0.3).max(0.2),
        );
    }
}

/// The faint inner line of a pressed (variant F) face.
fn flat_ring(s: &mut Svg, x: f32, y: f32, w: f32, h: f32, r: f32) {
    rect(
        s,
        x,
        y,
        w,
        h,
        r,
        "none",
        r##"stroke="#000" stroke-opacity="0.10" stroke-width="0.35""##,
    );
}

/// A white keycap of `size` centered at (cx, cy) with a label; lit, it is tinted red and glows.
fn keycap(s: &mut Svg, cx: f32, cy: f32, size: f32, label_: &str, lit: bool) {
    let (x, y) = (cx - size / 2.0, cy - size / 2.0);
    if lit {
        rect(
            s,
            x - 1.0,
            y - 1.0,
            size + 2.0,
            size + 2.0,
            3.2,
            "#ff3a2a",
            r#"opacity="0.8" filter="url(#b1)""#,
        );
    }
    let (fill, stroke) = if lit {
        ("url(#gCapLit)", r##"stroke="#e53b2d" stroke-width="0.6""##)
    } else {
        ("url(#gCap)", r##"stroke="#5d6166" stroke-width="0.3""##)
    };
    rect(s, x, y, size, size, 2.4, fill, stroke);
    let op = if lit { "0.55" } else { "0.7" };
    rect(
        s,
        x + 1.3,
        y + 1.0,
        size - 2.6,
        size * 0.36,
        1.8,
        "#fff",
        &format!(r#"opacity="{op}""#),
    );
    if !label_.is_empty() {
        let fs = 7.4;
        let ink = if lit { "#a8251b" } else { "#3c4046" };
        text(s, cx, cy + fs * 0.36, label_, fs, St::plain(ink), "");
    }
}

/// A vertical two-position slide switch of w x h at (x, y); pos 0 = top.
fn slide_v(s: &mut Svg, x: f32, y: f32, w: f32, h: f32, pos: u8) {
    rect(
        s,
        x,
        y,
        w,
        h,
        1.2,
        "#060606",
        r##"stroke="#000" stroke-width="0.3""##,
    );
    rect(s, x + 0.5, y + 0.5, w - 1.0, h - 1.0, 0.9, "#1a1a1a", "");
    let th = h * 0.5;
    let ty = if pos == 0 { y + 0.8 } else { y + h - th - 0.8 };
    rect(
        s,
        x + 0.9,
        ty,
        w - 1.8,
        th,
        0.8,
        "url(#gSlideD)",
        r##"stroke="#000" stroke-width="0.3""##,
    );
    for i in 0..3 {
        let yy = ty + th * (0.28 + 0.22 * i as f32);
        line(
            s,
            x + 1.7,
            yy,
            x + w - 1.7,
            yy,
            "#000",
            0.45,
            r#"opacity="0.6""#,
        );
        line(
            s,
            x + 1.7,
            yy + 0.45,
            x + w - 1.7,
            yy + 0.45,
            "#fff",
            0.3,
            r#"opacity="0.3""#,
        );
    }
}

/// A chrome bat toggle seen from above, at (cx, cy), thrown up or down.
fn lever(s: &mut Svg, cx: f32, cy: f32, down: bool) {
    s.raw(&format!(
        r##"<ellipse cx="{}" cy="{}" rx="3.3" ry="4.1" fill="#0b0c0d" {}/>"##,
        n(cx),
        n(cy),
        sk("#8b949a", 0.5)
    ));
    let dy: f32 = if down { 5.6 } else { -5.6 };
    let (y0, y1) = if dy > 0.0 {
        (cy, cy + dy)
    } else {
        (cy + dy, cy)
    };
    s.raw(&format!(
        r##"<ellipse cx="{}" cy="{}" rx="2.2" ry="4.4" fill="#000" {}/>"##,
        n(cx + 0.9),
        n(cy + dy * 0.55 + 1.2),
        r#"opacity="0.4" filter="url(#b05)""#
    ));
    let stroke = r##"stroke="#33383c" stroke-width="0.35""##;
    rect(
        s,
        cx - 1.75,
        y0 - 1.6,
        3.5,
        y1 - y0 + 3.2,
        1.75,
        "url(#gLever)",
        stroke,
    );
    circle(s, cx, cy + dy, 1.9, "url(#gLever)", stroke);
}

/// The green on/off lamp of a header, `sz` square in a frame of `frame`, centered in w x h at
/// (x, y).
#[allow(clippy::too_many_arguments)]
fn onoff(s: &mut Svg, x: f32, y: f32, w: f32, h: f32, sz: f32, on: bool, frame: &str) {
    let (cx, cy) = (x + w / 2.0, y + h / 2.0);
    if on {
        circle(s, cx, cy, sz * 1.25, "url(#haloG)", "");
    }
    let (x0, y0) = (cx - sz / 2.0, cy - sz / 2.0);
    rect(s, x0 - 1.3, y0 - 1.3, sz + 2.6, sz + 2.6, 1.4, frame, "");
    rect(
        s,
        x0 - 0.5,
        y0 - 0.5,
        sz + 1.0,
        sz + 1.0,
        0.9,
        "#0c1a0e",
        "",
    );
    rect(
        s,
        x0,
        y0,
        sz,
        sz,
        0.7,
        if on { "url(#ledG)" } else { "url(#ledGoff)" },
        "",
    );
    if on {
        rect(
            s,
            x0 + 0.7,
            y0 + 0.6,
            sz - 1.4,
            sz * 0.32,
            0.5,
            "#fff",
            r#"opacity="0.55""#,
        );
    }
}

/// The 4-segment meter of a header, w x h at (x, y), `level` segments lit from the bottom.
fn meter4(s: &mut Svg, x: f32, y: f32, w: f32, h: f32, level: usize) {
    rect(s, x + 1.5, y + 1.0, w - 3.0, h - 2.0, 0.8, "#101010", "");
    let cols = [
        ("#ff3a2c", "#4a120e"),
        ("#ffb02e", "#4a3410"),
        ("#d8f23a", "#3c4312"),
        ("#48e83c", "#12401a"),
    ];
    let sh = (h - 4.4) / 4.0;
    for (i, (lit, dark)) in cols.into_iter().enumerate() {
        let on = 3 - i < level;
        let yy = y + 2.2 + i as f32 * sh;
        if on {
            rect(
                s,
                x + 1.6,
                yy - 0.6,
                w - 3.2,
                sh + 0.4,
                1.0,
                lit,
                r#"opacity="0.5" filter="url(#b05)""#,
            );
        }
        rect(
            s,
            x + 3.0,
            yy,
            w - 6.0,
            sh - 0.9,
            0.3,
            if on { lit } else { dark },
            "",
        );
    }
}

/// A section header: a glossy bar with a soft shadow and its title in Inter Bold.
fn header(
    s: &mut Svg,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    grad: &str,
    title: &str,
    tx: f32,
    size: f32,
    ls: f32,
) {
    header_tinted(s, x, y, w, h, grad, title, tx, size, ls, "#f7f7f2");
}

/// A header bar with the title in `title_color` (the effects strip's titles are orange).
fn header_tinted(
    s: &mut Svg,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    grad: &str,
    title: &str,
    tx: f32,
    size: f32,
    ls: f32,
    title_color: &'static str,
) {
    rect(
        s,
        x + 0.5,
        y + 0.8,
        w,
        h,
        1.2,
        "#000",
        r#"opacity="0.45" filter="url(#b05)""#,
    );
    rect(s, x, y, w, h, 1.1, &format!("url(#{grad})"), "");
    rect(s, x, y, w, h, 1.1, "url(#gSheen)", "");
    rect(
        s,
        x + 0.6,
        y + 0.4,
        w - 1.2,
        0.6,
        0.3,
        "#fff",
        r#"opacity="0.35""#,
    );
    let by = y + h / 2.0 + size * 0.36;
    text(
        s,
        tx + 0.5,
        by + 0.5,
        title,
        size,
        St::plain("#000").ls(ls),
        r#"opacity="0.45""#,
    );
    text(s, tx, by, title, size, St::plain(title_color).ls(ls), "");
}

/// The printed scale and title of a gray knob at (kx, ky).
fn knob_scale(s: &mut Svg, kx: f32, ky: f32, lo: &str, hi: &str, title: &str) {
    stext(s, kx - 2.6, ky + 24.2, lo, 5.4, St::label());
    stext(s, kx + 20.8, ky + 24.2, hi, 5.4, St::label());
    stext(s, kx + 9.0, ky + 31.2, title, 6.2, St::label());
}

/// A gray plate of w x h at the part's origin, placed at (ox, oy) of the panel.
fn gray_plate(s: &mut Svg, w: f32, h: f32, ox: f32, oy: f32) {
    plate(s, 0.0, 0.0, w, h, GRAY);
    grain(s, (0.0, 0.0, w, h), ox, oy, &GRAIN_GRAY);
    plate_edges(s, 0.0, 0.0, w, h);
}

/// The effects strip's dark plate: the same grain and edges as `gray_plate`, on the
/// dark fill (the strip's panels and the sampler row's own FX plates).
fn fx_plate(s: &mut Svg, w: f32, h: f32, ox: f32, oy: f32) {
    plate(s, 0.0, 0.0, w, h, GRAY_FX);
    grain(s, (0.0, 0.0, w, h), ox, oy, &GRAIN_GRAY);
    plate_edges(s, 0.0, 0.0, w, h);
}

// ---------------------------------------------------------------- the wood and the transport

fn wood(out: &mut Vec<Part>) {
    // Two 370 px tiles per rail: one 16 x 740 part rasterizes to 48 x 2220 at 3x,
    // past egui's 2048 max texture side. The grain is laid in panel coordinates
    // (translate -ox -oy, the rect at ox oy) so the noise runs across the seam.
    const TILE_H: f32 = 370.0;
    for (name, ox) in [("wood_left", 0.0), ("wood_right", 608.0)] {
        for (tile, oy) in [("1", 0.0), ("2", TILE_H)] {
            out.push(Part::new(
                format!("{name}_{tile}"),
                16.0,
                TILE_H,
                |s| {
                    rect(s, 0.0, 0.0, 16.0, TILE_H, 0.0, "url(#gWood)", "");
                    let clip = s.uid("wood");
                    s.raw(&format!(
                        r#"<clipPath id="{clip}"><rect x="0" y="0" width="16" height="370"/></clipPath>"#
                    ));
                    s.g("", &format!(r#"clip-path="url(#{clip})""#));
                    s.g(&format!("translate({} {})", n(-ox), n(-oy)), "");
                    rect(
                        s,
                        ox,
                        oy,
                        16.0,
                        TILE_H,
                        0.0,
                        "#000",
                        r#"filter="url(#woodD)" opacity="0.55""#,
                    );
                    rect(
                        s,
                        ox,
                        oy,
                        16.0,
                        TILE_H,
                        0.0,
                        "#000",
                        r#"filter="url(#woodL)" opacity="0.28""#,
                    );
                    s.end_g().end_g();
                    rect(s, 0.0, 0.0, 1.0, TILE_H, 0.0, "#000", r#"opacity="0.45""#);
                    rect(s, 15.0, 0.0, 1.0, TILE_H, 0.0, "#000", r#"opacity="0.55""#);
                    rect(s, 1.0, 0.0, 0.6, TILE_H, 0.0, "#fff", r#"opacity="0.12""#);
                },
            ));
        }
    }
}

/// The transport's labels and well color.
const LIGHT: &str = "#c9d3d8";

fn transport_bg(out: &mut Vec<Part>) {
    out.push(Part::new("bg_transport", 592.0, 50.0, |s| {
        gray_plate(s, 592.0, 50.0, 16.0, 0.0);
        let l = St::label();
        stext(s, 8.0, 37.6, "0", 5.4, l);
        stext(s, 32.4, 37.6, "10", 5.4, l);
        stext(s, 20.0, 45.8, "SHUFFLE", 5.6, l.w(700).ls(0.1));
        // Sync and MIDI: drawn, dark (until task-184 and task-188 light them)
        led_round(s, 44.5, 7.5, 1.9, "G", false);
        stext(s, 50.0, 10.2, "Sync", 7.2, l.start().fill(LIGHT));
        led_round(s, 79.5, 7.5, 1.9, "G", false);
        stext(s, 85.0, 10.2, "MIDI", 7.2, l.start().fill(LIGHT));
        let title = l.start().w(700).ls(0.0);
        stext(s, 44.0, 24.2, "Tempo", 8.6, title);
        display_frame(s, 44.0, 27.0, 27.0, 16.0);
        arrows_frame(s, 73.0, 26.0);
        stext(s, 158.0, 13.4, "Pattern", 9.2, l.end().ls(0.0));
        stext(s, 192.0, 13.4, "Song mode", 9.2, l.start().ls(0.0));
        // the well of the five transport keys
        rect(
            s,
            95.4,
            20.2,
            162.2,
            27.2,
            2.2,
            "#000",
            r#"opacity="0.5" filter="url(#b1)""#,
        );
        rect(s, 94.8, 19.8, 162.4, 27.4, 2.0, "#0c0d0e", "");
        stext(s, 276.0, 24.2, "Bar", 8.6, title);
        display_frame(s, 271.0, 27.0, 27.0, 16.0);
        arrows_frame(s, 300.0, 26.0);
        stext(s, 362.5, 12.4, "Loop", 9.2, l.ls(0.0));
        for (x1, x2) in [(334.5, 348.0), (377.5, 400.0)] {
            line(
                s,
                x1 + 0.4,
                9.9,
                x2 + 0.4,
                9.9,
                "#1b262c",
                0.7,
                r#"opacity="0.7""#,
            );
            line(s, x1, 9.5, x2, 9.5, "#edf1f3", 0.7, "");
        }
        stext(s, 331.0, 24.2, "Start", 8.6, title);
        display_frame(s, 329.0, 27.0, 27.0, 16.0);
        arrows_frame(s, 358.0, 26.0);
        stext(s, 372.5, 24.2, "Length", 8.6, title);
        display_frame(s, 372.0, 27.0, 27.0, 16.0);
        arrows_frame(s, 401.0, 26.0);
    }));
}

/// The plugin transport's display of the host position (task-201), the bar: x, y, w, h in the
/// transport. orb-ui's `embed::PLUGIN_BAR` draws the digits in it. (A Beat display beside it
/// was removed by the user's decision of 2026-11-16.)
pub const PLUGIN_BAR: (f32, f32, f32, f32) = (184.0, 27.0, 27.0, 16.0);

/// The plugin format's logo part (`plugin_logo_vst3`): x, y, w, h in the transport, where
/// orb-ui paints it.
pub const PLUGIN_LOGO: (f32, f32, f32, f32) = (344.0, 0.0, 112.0, 50.0);
/// The size of the "VST3" text (`plugin_logo_vst3`) and the x of its right edge in the logo
/// part.
const PLUGIN_VST_TEXT_SIZE: f32 = 28.0;
const PLUGIN_LOGO_RIGHT: f32 = 107.5;

/// The plugin's mode selector (task-231): the center of its knob in the transport, the
/// knob's size as a multiple of the gray knob's, and each position's pointer angle (degrees,
/// 0 = up, clockwise) and label, top to bottom.
pub const PLUGIN_MODE_KNOB: (f32, f32) = (250.0, 26.0);
pub const PLUGIN_MODE_SCALE: f32 = 1.6;
/// The x of the positions' LEDs (their labels follow) and the y of each row.
pub const PLUGIN_MODE_LED_X: f32 = 285.0;
pub const PLUGIN_MODE_ROWS: [f32; 3] = [13.0, 26.0, 39.0];
pub const PLUGIN_MODE_LABELS: [(f32, &str); 3] = [
    (45.0, "Latch Pattern"),
    (90.0, "Gate Pattern"),
    (135.0, "Note"),
];

/// The plugin's transport (task-201): the standalone's without what plays only in song mode or
/// the plugin leaves to the host (the Pattern/Song switch, Rewind, Fast forward, Record, the
/// bar arrows, the loop) and without the tempo's arrows (the tempo is the host's); a well for
/// Play and Stop, and the host position as a Bar display. The lit Sync and MIDI
/// LED is `led_transport_on`.
fn transport_plugin_bg(out: &mut Vec<Part>) {
    out.push(Part::new("bg_transport_plugin", 592.0, 50.0, |s| {
        gray_plate(s, 592.0, 50.0, 16.0, 0.0);
        let l = St::label();
        stext(s, 8.0, 37.6, "0", 5.4, l);
        stext(s, 32.4, 37.6, "10", 5.4, l);
        stext(s, 20.0, 45.8, "SHUFFLE", 5.6, l.w(700).ls(0.1));
        led_round(s, 44.5, 7.5, 1.9, "G", false);
        stext(s, 50.0, 10.2, "Sync", 7.2, l.start().fill(LIGHT));
        led_round(s, 79.5, 7.5, 1.9, "G", false);
        stext(s, 85.0, 10.2, "MIDI", 7.2, l.start().fill(LIGHT));
        let title = l.start().w(700).ls(0.0);
        stext(s, 44.0, 24.2, "Tempo", 8.6, title);
        display_frame(s, 44.0, 27.0, 27.0, 16.0);
        // the well of Play and Stop, as the five keys' well
        rect(
            s,
            95.4,
            20.2,
            66.2,
            27.2,
            2.2,
            "#000",
            r#"opacity="0.5" filter="url(#b1)""#,
        );
        rect(s, 94.8, 19.8, 66.4, 27.4, 2.0, "#0c0d0e", "");
        // the host position: the bar
        let (x, y, w, h) = PLUGIN_BAR;
        stext(s, x, 24.2, "Bar", 8.6, title);
        display_frame(s, x, y, w, h);
        // the mode selector (task-231): the knob's body, a tick per position and its label
        // beside the tick, around the knob; orb-ui draws the pointer
        let (cx, cy) = PLUGIN_MODE_KNOB;
        let mut lines = String::new();
        for (i, (deg, _)) in PLUGIN_MODE_LABELS.into_iter().enumerate() {
            // a tick out of the knob that turns level at the row and runs to its LED
            let y = PLUGIN_MODE_ROWS[i];
            let (x0, y0) = polar(cx, cy, 15.8, deg);
            let r = (y - cy).abs() / deg.to_radians().sin().max(0.01);
            let (x1, _) = polar(cx, cy, r.max(15.8), deg);
            let x2 = PLUGIN_MODE_LED_X - 4.5;
            if y == cy {
                lines += &format!("M{} {} L{} {}", n(x0), n(y), n(x2), n(y));
            } else {
                let (a, b) = (n(x1), n(y));
                lines += &format!("M{} {} L{a} {b} L{} {b}", n(x0), n(y0), n(x2));
            }
            led_round(s, PLUGIN_MODE_LED_X, y, 1.9, "Y", false);
        }
        // engraved: a dark groove with a light lower edge
        let join = r#"stroke-linecap="round" stroke-linejoin="round""#;
        s.g("translate(0 0.55)", "");
        stroke_path(
            s,
            &lines,
            "#edf1f3",
            0.6,
            &format!(r#"{join} opacity="0.35""#),
        );
        s.end_g();
        stroke_path(
            s,
            &lines,
            "#1b262c",
            0.8,
            &format!(r#"{join} opacity="0.6""#),
        );
        s.g(
            &format!(
                "translate({} {}) scale({})",
                n(cx),
                n(cy),
                n(PLUGIN_MODE_SCALE)
            ),
            "",
        );
        gray_knob_cap(s, 0.0, 0.0);
        s.end_g();
    }));
    // the plugin format's mark in a part of PLUGIN_LOGO (112 x 50 at x = 344 of the transport),
    // right-aligned 6 px before the wordmark. VST3 (task-232, the user's decision of
    // 2026-11-17): the plain text "VST3" in the panel's label font (Inter, bold), engraved, not
    // Steinberg's logo (which does not fit the panel)
    out.push(Part::new("plugin_logo_vst3", 112.0, 50.0, |s| {
        let (size, right) = (PLUGIN_VST_TEXT_SIZE, PLUGIN_LOGO_RIGHT);
        // the baseline puts the capitals' middle (0.727 of the size high) at y = 25
        let y = 25.0 + size * 0.727 / 2.0;
        let st = St::plain("").end();
        for (dy, fill, op) in [(0.6, "#edf1f3", 0.22), (0.0, "#1b262c", 0.38)] {
            let d = text::outline(&label(right, y + dy, "VST3", size, st));
            s.raw(&format!(r#"<path d="{d}" fill="{fill}" opacity="{op}"/>"#));
        }
    }));
    // the mode selector's labels, 62 x 10 each: bold when selected
    for (i, (_, label)) in PLUGIN_MODE_LABELS.into_iter().enumerate() {
        // unselected as Sync and MIDI; selected bold and in the labels' bright color
        for (state, weight, fill) in [("off", 500, LIGHT), ("on", 700, "#edf1f3")] {
            out.push(Part::with_bleed(
                format!("mode_label_{i}_{state}"),
                62.0,
                10.0,
                1.0,
                |s| {
                    stext(
                        s,
                        0.0,
                        7.7,
                        label,
                        7.2,
                        St::label().start().w(weight).fill(fill),
                    )
                },
            ));
        }
    }
    out.push(Part::with_bleed("led_mode_on", 11.0, 11.0, 1.0, |s| {
        led_round(s, 5.5, 5.5, 1.9, "Y", true)
    }));
    out.push(Part::with_bleed("led_transport_on", 11.0, 11.0, 1.0, |s| {
        led_round(s, 5.5, 5.5, 1.9, "G", true)
    }));
}

/// The color of the wind keys' arrows.
const WIND: &str = "#4b545a";

/// The five transport keys, 32 x 25 each.
fn transport_buttons(out: &mut Vec<Part>) {
    for (name, states) in [
        ("play", &["rest", "pressed", "lit"][..]),
        ("stop", &["rest", "pressed"][..]),
        ("rewind", &["rest", "pressed"][..]),
        ("ff", &["rest", "pressed"][..]),
        ("record", &["rest", "pressed", "lit"][..]),
    ] {
        for &state in states {
            out.push(Part::with_bleed(
                format!("btn_{name}_{state}"),
                32.0,
                25.0,
                1.0,
                |s| {
                    if state == "pressed" {
                        // variant F: flat, lighter, no highlight and no lower shade
                        rect(s, 0.6, 0.6, 30.8, 23.8, 1.0, "url(#gPillFlatLit)", "");
                        flat_ring(s, 0.95, 0.95, 30.1, 23.1, 0.7);
                    } else {
                        rect(s, 0.6, 0.6, 30.8, 23.8, 1.0, "url(#gTrans)", "");
                        rect(s, 1.0, 1.0, 30.0, 1.0, 0.5, "#fff", r#"opacity="0.8""#);
                        rect(s, 0.6, 22.4, 30.8, 2.0, 0.8, "#000", r#"opacity="0.25""#);
                    }
                    let (cx, cy) = (16.0, 13.0);
                    let p = |v: f32| n(v);
                    match name {
                        "play" => {
                            let (fill, stroke) = if state == "lit" {
                                circle(s, cx, cy, 8.0, "url(#haloG)", "");
                                ("#35e22a", "#0e6a12")
                            } else {
                                // at rest: no halo, a darker green
                                ("#23891c", "#0b3f0d")
                            };
                            let d = format!(
                                "M{} {} L{} {} L{} {} Z",
                                p(cx - 3.6),
                                p(cy - 4.6),
                                p(cx + 4.8),
                                p(cy),
                                p(cx - 3.6),
                                p(cy + 4.6)
                            );
                            s.raw(&format!(
                                r#"<path d="{d}" fill="{fill}" {} stroke-linejoin="round"/>"#,
                                sk(stroke, 0.4)
                            ));
                        }
                        "stop" => {
                            let edge = sk("#3c1806", 0.4);
                            rect(s, cx - 3.2, cy - 3.2, 6.4, 6.4, 0.5, "#8a3b12", &edge);
                        }
                        "rewind" => {
                            s.raw(&format!(
                            r##"<path d="M{} {} V{} L{} {} Z M{} {} V{} L{} {} Z" fill="{}"/>"##,
                            p(cx - 0.4),
                            p(cy - 3.6),
                            p(cy + 3.6),
                            p(cx - 6.0),
                            p(cy),
                            p(cx + 5.4),
                            p(cy - 3.6),
                            p(cy + 3.6),
                            p(cx - 0.2),
                            p(cy),
                            WIND
                        ));
                        }
                        "ff" => {
                            s.raw(&format!(
                            r##"<path d="M{} {} V{} L{} {} Z M{} {} V{} L{} {} Z" fill="{}"/>"##,
                            p(cx + 0.4),
                            p(cy - 3.6),
                            p(cy + 3.6),
                            p(cx + 6.0),
                            p(cy),
                            p(cx - 5.4),
                            p(cy - 3.6),
                            p(cy + 3.6),
                            p(cx + 0.2),
                            p(cy),
                            WIND
                        ));
                        }
                        _ => {
                            if state == "lit" {
                                // recording: lit red with a halo, as Play's green
                                circle(s, cx, cy, 8.0, "url(#haloR)", "");
                                circle(s, cx, cy, 3.5, "#ff3b2c", &sk("#8a0e08", 0.4));
                                let hi = r#"opacity="0.8""#;
                                circle(s, cx - 1.0, cy - 1.1, 1.0, "#ffd9d2", hi);
                            } else {
                                circle(s, cx, cy, 3.5, "#9a1b14", &sk("#4a0a07", 0.4));
                                let hi = r#"opacity="0.5""#;
                                circle(s, cx - 1.0, cy - 1.1, 1.0, "#ff8a7a", hi);
                            }
                        }
                    }
                },
            ));
        }
    }
    // The arrows of every value display: 11 x 9 silver keys (their frame is in the
    // background).
    for (name, up) in [("inc", true), ("dec", false)] {
        for (state, pressed) in [("rest", false), ("pressed", true)] {
            out.push(Part::with_bleed(
                format!("arrow_{name}_{state}"),
                11.0,
                9.0,
                0.5,
                |s| {
                    if pressed {
                        rect(s, 0.7, 0.7, 9.6, 7.6, 0.7, "url(#gPillFlatLit)", "");
                        flat_ring(s, 1.05, 1.05, 8.9, 6.9, 0.4);
                    } else {
                        rect(s, 0.7, 0.7, 9.6, 7.6, 0.7, "url(#gSilver)", "");
                        rect(s, 1.1, 1.0, 8.8, 0.6, 0.3, "#fff", r#"opacity="0.85""#);
                    }
                    let d = if up {
                        "M3.1 6 L5.5 2.6 L7.9 6 Z"
                    } else {
                        "M3.1 3 L5.5 6.4 L7.9 3 Z"
                    };
                    s.raw(&format!(r##"<path d="{d}" fill="#24272b"/>"##));
                },
            ));
        }
    }
    // The pattern / song mode switch: the green "Pattern" LED, the bat toggle and the yellow
    // "Song" LED (26 x 19 at (161, 2) of the transport); 0 pattern, 1 song.
    for pos in 0..2 {
        out.push(Part::with_bleed(
            format!("switch_mode_{pos}"),
            26.0,
            19.0,
            3.0,
            |s| {
                led_round(s, 4.5, 9.5, 1.9, "G", pos == 0);
                lever(s, 13.0, 9.5, pos == 1);
                led_round(s, 21.5, 9.5, 1.9, "Y", pos == 1);
            },
        ));
    }
    // Loop on / off: the bat toggle and its LED (15 x 18 at (317, 3) of the transport).
    for (state, on) in [("off", false), ("on", true)] {
        out.push(Part::with_bleed(
            format!("toggle_loop_{state}"),
            15.0,
            18.0,
            4.0,
            |s| {
                lever(s, 4.5, 9.0, on);
                led_round(s, 12.2, 9.3, 1.7, "Y", on);
            },
        ));
    }
}

// ---------------------------------------------------------------- the wordmark

/// The size of the logo parts, and of the logo's click area (`layout::on_logo` of orb-ui).
pub const LOGO_W: f32 = 134.0;
pub const LOGO_H: f32 = 48.0;
/// Where the logo sits on the panel (the transport section is at x = 16, the logo at 458 in it).
pub const LOGO_X: f32 = 474.0;
pub const LOGO_Y: f32 = 1.0;
/// The pieces of the logo, each on the whole `LOGO_W` x `LOGO_H` canvas: every piece is placed
/// at (0, 0) of the logo, so an animation only offsets or fades a piece.
pub const LOGO_PIECES: [&str; 7] = [
    "logo_reborn",
    "logo_338",
    "logo_line_0",
    "logo_line_1",
    "logo_line_2",
    "logo_line_3",
    "logo_sub",
];
/// The wordmark's glyphs: the stroke font of `font.rs` at cap 14 (scale 2.33), the run
/// starting at x 8; 338 lands at x 90.6 — the natural run of `REBORN 338` (REBORN plus the
/// space, 82.6 wide from x 8). Each piece draws its glyphs at their place in the whole
/// run, so the pieces add up to the run, pixel for pixel.
const LOGO_X0: f32 = 8.0;

/// The glyphs `from..to` of `word`, laid out as `font.rs` lays the whole word out, each a
/// `<path>` translated to its place in glyph units.
fn glyph_run(word: &str, range: std::ops::Range<usize>) -> String {
    let cap = 14.0;
    let mut out = String::new();
    let mut dx = 0.0;
    for (i, c) in word.chars().enumerate() {
        let (gw, d) = crate::font::glyph_path(c);
        if range.contains(&i) && !d.is_empty() {
            out += &format!(r#"<path transform="translate({})" d="{d}"/>"#, n(dx));
        }
        dx += gw + crate::font::gap(cap) / (cap / 6.0);
    }
    out
}

/// One run of the wordmark: the glyphs pressed into the plate (a dark copy below-right and a
/// light copy above-left of the stroke).
fn logo_run(s: &mut Svg, tx: f32, paths: &str, stroke: &str) {
    let sw = 1.02;
    let run = |s: &mut Svg, x: f32, y: f32, col: &str, extra: &str, w: f32| {
        s.raw(&format!(
            concat!(
                r#"<g transform="translate({} {}) scale(2.33)" fill="none" {} {}"#,
                r#" stroke-linecap="round" stroke-linejoin="round">{}</g>"#
            ),
            n(x),
            n(y),
            sk(col, w),
            extra,
            paths
        ));
    };
    for (dx, dy, col, op, w) in [
        (0.55, 0.75, "#0b1216", "0.75", sw + 0.25),
        (-0.3, -0.35, "#ffffff", "0.35", sw),
    ] {
        let extra = format!(r#"stroke-opacity="{op}""#);
        run(s, tx + dx, 9.5 + dy, col, &extra, w);
    }
    run(s, tx, 9.5, stroke, "", sw);
}

/// The four underline bars: the 808's step key colors, as glossy as its keys.
pub const LOGO_LINE_COLORS: [&str; 4] = ["R", "O", "Y", "W"];

fn logo_piece(s: &mut Svg, name: &str) {
    match name {
        "logo_reborn" => logo_run(s, LOGO_X0, &glyph_run("REBORN 338", 0..6), "#f2f5f7"),
        "logo_338" => {
            logo_run(s, LOGO_X0, &glyph_run("REBORN 338", 7..10), "#ff9a2e");
        }
        "logo_sub" => {
            let st = St::label().start().ls(1.02).fill("#d7dfe4");
            stext(s, 8.0, 40.4, "BASS LINE AND DRUM MACHINE", 5.5, st);
        }
        _ => {
            let i: usize = name["logo_line_".len()..].parse().unwrap();
            let bx = 8.0 + 29.9 * i as f32;
            rect(
                s,
                bx + 0.4,
                28.2,
                28.4,
                2.6,
                1.0,
                "#000",
                r#"opacity="0.55" filter="url(#b05)""#,
            );
            rect(
                s,
                bx,
                27.6,
                28.4,
                2.6,
                0.9,
                &format!("url(#g808k{})", LOGO_LINE_COLORS[i]),
                r##"stroke="#101010" stroke-width="0.3""##,
            );
        }
    }
}

/// Our own wordmark, `REBORN 338` (the phoenix logo: REBORN in white, 338 in amber): the
/// whole (`logo`, the pieces in the order of `LOGO_PIECES`) and its pieces for the startup
/// animation (task-114).
fn logo(out: &mut Vec<Part>) {
    out.push(Part::new("logo", LOGO_W, LOGO_H, |s| {
        for p in LOGO_PIECES {
            logo_piece(s, p);
        }
    }));
    for p in LOGO_PIECES {
        out.push(Part::new(p, LOGO_W, LOGO_H, |s| logo_piece(s, p)));
    }
}

/// The plate under the wordmark in Help > About (268 x 92 at (92, 14) of the window's
/// content): the transport's gray, bevel and speckle, with a soft shadow.
pub const ABOUT_PLATE: (f32, f32, f32, f32) = (92.0, 14.0, 268.0, 92.0);

fn about_plate(out: &mut Vec<Part>) {
    let (x, y, w, h) = ABOUT_PLATE;
    out.push(Part::with_bleed("about_plate", w, h, 8.0, |s| {
        rect(
            s,
            1.5,
            2.5,
            w,
            h,
            2.0,
            "#000",
            r#"opacity="0.6" filter="url(#b2)""#,
        );
        gray_plate(s, w, h, x, y);
    }));
}

/// The window's desk around the unit (task-179): a tile of 256 x 256 points with the
/// speckle and a faint horizontal brushing, stitched so that it repeats without a seam. The
/// app paints the desk's gradient, lays this tile over it and paints the unit's shadow.
pub const DESK_TILE: f32 = 256.0;

fn desk_tile(out: &mut Vec<Part>) {
    out.push(Part::new("desk_tile", DESK_TILE, DESK_TILE, |s| {
        for (f, op) in [("brush", "0.10"), ("grDs", "0.5"), ("grLs", "0.07")] {
            rect(
                s,
                0.0,
                0.0,
                DESK_TILE,
                DESK_TILE,
                0.0,
                "#000",
                &format!(r#"filter="url(#{f})" opacity="{op}""#),
            );
        }
    }));
}

// ---------------------------------------------------------------- the pattern sections

/// The centers of the pattern keys (x of the columns, y of the two rows) and of the bank
/// keys' row, and the keycaps' size.
pub const KEY_X: [f32; 4] = [11.6, 27.2, 42.8, 58.4];
pub const KEY_Y: [f32; 2] = [30.9, 46.5];
pub const BANK_Y: f32 = 72.9;
pub const KEYCAP: f32 = 14.6;

fn pattern_bg(out: &mut Vec<Part>) {
    for r in 0..4 {
        let oy = 165.0 + 115.0 * r as f32;
        out.push(Part::new(
            format!("bg_pattern_{}", r + 1),
            70.0,
            115.0,
            |s| {
                gray_plate(s, 70.0, 115.0, 16.0, oy);
                header(
                    s, 4.0, 4.0, 62.0, 13.6, "gHdrPat", "PATTERN", 39.5, 8.4, 0.35,
                );
                let well = |s: &mut Svg, x: f32, y: f32, w: f32, h: f32| {
                    rect(s, x, y, w, h, 3.0, "#0d0e0f", "");
                    rect(
                        s,
                        x,
                        y,
                        w,
                        h,
                        3.0,
                        "none",
                        r##"stroke="#fff" stroke-opacity="0.18" stroke-width="0.35""##,
                    );
                };
                well(s, 3.5, 22.8, 63.0, 31.8);
                let bold = St::label().start().w(700);
                stext(s, 5.0, 63.0, "BANK:", 6.0, bold);
                well(s, 3.5, 64.8, 63.0, 16.2);
                stext(s, 5.0, 91.6, "SHUFFLE", 5.4, bold.ls(0.0));
                stext(s, 36.5, 91.6, "STEPS", 5.4, bold.ls(0.2));
                well(s, 3.7, 93.9, 16.6, 16.6);
                display_frame(s, 36.0, 95.0, 19.0, 16.0);
                arrows_frame(s, 56.0, 94.0);
            },
        ));
    }
    // the row's focus bar, right of the section (4 x 115 at (86, 50 + 115 r) of the panel)
    for (name, on) in [("focus_off", false), ("focus_on", true)] {
        out.push(Part::with_bleed(name, 4.0, 115.0, 2.0, |s| {
            rect(s, 0.0, 0.0, 4.0, 115.0, 0.0, "#101214", "");
            rect(
                s,
                1.2,
                1.0,
                1.8,
                113.0,
                0.6,
                if on { "#ff3b30" } else { "#4a1512" },
                "",
            );
            if on {
                rect(
                    s,
                    0.6,
                    1.0,
                    3.0,
                    113.0,
                    1.0,
                    "#ff3b30",
                    r#"opacity="0.55" filter="url(#b05)""#,
                );
            }
        }));
    }
    for k in 1..=8 {
        for (state, on) in [("off", false), ("on", true)] {
            out.push(Part::with_bleed(
                format!("pat_btn_{k}_{state}"),
                KEYCAP,
                KEYCAP,
                3.0,
                |s| keycap(s, KEYCAP / 2.0, KEYCAP / 2.0, KEYCAP, &k.to_string(), on),
            ));
        }
    }
    for bank in ["A", "B", "C", "D"] {
        for (state, on) in [("off", false), ("on", true)] {
            out.push(Part::with_bleed(
                format!("bank_btn_{bank}_{state}"),
                KEYCAP,
                KEYCAP,
                3.0,
                |s| keycap(s, KEYCAP / 2.0, KEYCAP / 2.0, KEYCAP, bank, on),
            ));
        }
    }
    for (state, on) in [("off", false), ("on", true)] {
        out.push(Part::with_bleed(
            format!("toggle_shuffle_{state}"),
            15.0,
            15.0,
            3.0,
            |s| keycap(s, 7.5, 7.5, 15.0, "", on),
        ));
    }
    // The header on/off lamps: the pattern sections' (13 x 13.6), the mixer's (17 x 14) and
    // the effects' (16 x 16), each in its header's frame color. The effects' lamp is as big as
    // the mixer's (9.6, the user's choice), centered in its larger control.
    for (name, w, h, sz, frame, bleed) in [
        ("power_pat", 13.0, 13.6, 8.6, "#3a0d14", 5.0),
        ("power_mix", 17.0, 14.0, 9.6, "#4f4a1a", 5.5),
        ("power_fx", 16.0, 16.0, 9.6, "#14244f", 7.0),
    ] {
        for (state, on) in [("off", false), ("on", true)] {
            out.push(Part::with_bleed(
                format!("{name}_{state}"),
                w,
                h,
                bleed,
                |s| onoff(s, 0.0, 0.0, w, h, sz, on, frame),
            ));
        }
    }
}

// ---------------------------------------------------------------- the 303

fn note_icon(s: &mut Svg, x: f32, y: f32, scale: f32, ink: &str) {
    s.g(
        &format!("translate({} {}) scale({})", n(x), n(y), n(scale)),
        "",
    );
    s.raw(&format!(
        concat!(
            r#"<ellipse cx="0" cy="0" rx="2.5" ry="1.8" transform="rotate(-22)" fill="{ink}"/>"#,
            r#"<path d="M2.1 -0.6 V-11.6" stroke="{ink}" stroke-width="0.9" fill="none"/>"#,
            r#"<path d="M2.1 -11.6 C3 -8.6 6.2 -8.2 5.2 -4.6 C5.4 -6.8 3.4 -7.6 2.1 -8.2 Z "#,
            r#"M2.1 -8.4 C3 -5.6 6 -5.2 5 -1.8 C5.2 -3.8 3.4 -4.6 2.1 -5.2 Z" fill="{ink}"/>"#
        ),
        ink = ink
    ));
    s.end_g();
}

/// The 303's geometry, ported from the ORB-338X clone and re-derived for the wide
/// 518 plate (decision 1): the knob row keeps our 56 px pitch (centers 122 + 56 k),
/// the key band is the ORB's spread to the MIX strip (local x 448), and the MIX
/// strip itself is the mixer's 70 px at the row's right end.
///
/// The 303's knob row: the knobs' left edges (y 9, 27 px knobs), centers 122 + 56 k.
pub const KNOB_X_303: [f32; 6] = [108.5, 164.5, 220.5, 276.5, 332.5, 388.5];
/// The center x of the TUNE knob (and of the waveform switch under it).
pub const TUNE_X_303: f32 = 122.0;
/// The LFO row under each large knob: the RATE/AMOUNT knobs' centers 19 px off the
/// large knob's center line, their center height, and the mode buttons' size/top.
pub const LFO_DX_303: f32 = 19.0;
pub const LFO_KNOB_CY_303: f32 = 46.0;
pub const LFO_MODE_W: f32 = 24.0;
pub const LFO_MODE_H: f32 = 11.0;
pub const LFO_MODE_Y_303: f32 = 40.5;
/// The waveform switch under TUNE, centered on its column.
pub const WAVE_X_303: f32 = 110.0;
pub const WAVE_Y_303: f32 = 40.5;
/// The 303's key band: one black frame (x, y, w, h) holding pitch mode and clear
/// (13..53), the keys on light paper (54..300) and the flags with the step LEDs
/// (301..435); the pitch/clear and the flags blocks are black above and light below
/// their splits.
pub const BAND_303: (f32, f32, f32, f32) = (12.0, 54.0, 424.0, 58.0);
pub const PAPER_X_303: (f32, f32) = (54.0, 300.0);
pub const PITCH_SPLIT_303: f32 = 88.0;
pub const FLAGS_SPLIT_303: f32 = 80.0;
/// The keyboard's lines: 26 px apart from the first, left of the first C, to the
/// last, right of the last C, down to just over the note names.
pub const LINE_X0_303: f32 = 72.0;
pub const LINE_END_303: f32 = 103.75;
/// The black keys' slots: 13.5 wide, centered on a line, from the band's top.
pub const SLOT_W_303: f32 = 13.5;
pub const SLOT_END_303: f32 = 81.75;
/// The rows of the key band (tops): the black keys' LEDs, the black keys, the white
/// keys' (and flags') LEDs, the white keys and the flags.
pub const KEY_ROWS_303: [f32; 4] = [55.75, 65.0, 80.75, 90.0];
/// The widths of the white keys (and flags) and of the black keys, and their height.
pub const WHITE_KEY_W_303: f32 = 10.0;
pub const BLACK_KEY_W_303: f32 = 9.5;
pub const KEY_H_303: f32 = 14.5;
/// The tops of the pitch mode LED, the pitch mode key and the clear key, the keys'
/// size, and the centers of the PITCH and CLEAR labels.
pub const PITCH_LED_Y_303: f32 = 62.75;
pub const PITCH_Y_303: f32 = 72.0;
pub const CLEAR_Y_303: f32 = 95.0;
pub const PILL_W_303: f32 = 22.0;
pub const PILL_H_303: f32 = 12.0;
/// The center x of the pitch mode and clear block.
pub const LEFT_X_303: f32 = 33.0;
/// The left edges of the 303's white keys and its flags (DOWN, UP, ACCENT, SLIDE,
/// NOTE), the flags 27 px apart.
pub const KEY_X_303: [f32; 8] = [80.0, 106.0, 132.0, 158.0, 184.0, 210.0, 236.0, 262.0];
pub const FLAGS_303: [f32; 5] = [306.0, 333.0, 360.0, 387.0, 414.0];
/// The 303's black keys: (center x, semitone).
pub const BLACK_303: [(f32, u8); 5] = [(98.0, 1), (124.0, 3), (176.0, 6), (202.0, 8), (228.0, 10)];
/// The 303's white keys' semitones.
pub const WHITE_303: [u8; 8] = [0, 2, 4, 5, 7, 9, 11, 12];
/// The step LEDs: 2 rows of 8 in the flags block's top part, steps 1-8 above 9-16;
/// their size and pitch, the RNDM pill right of them, and the EDIT STEP label's center.
pub const STEP_LED_303: f32 = 8.0;
pub const STEP_LED_PITCH_303: f32 = 11.2;
pub const STEP_LED_X_303: f32 = 302.0;
pub const STEP_LED_Y_303: f32 = 61.0;
pub const RNDM_W_303: f32 = 29.0;
pub const RNDM_H_303: f32 = 15.0;
pub const RNDM_X_303: f32 = 392.2;
pub const EDIT_LABEL_X_303: f32 = 345.2;

/// The left and top of step `i`'s LED (0..=15).
pub fn step_led_303(i: usize) -> (f32, f32) {
    (
        STEP_LED_X_303 + STEP_LED_PITCH_303 * (i % 8) as f32,
        STEP_LED_Y_303 + 9.0 * (i / 8) as f32,
    )
}

const INK_303: &str = "#1b1c1e";

fn tb303_bg(out: &mut Vec<Part>) {
    out.push(Part::new("bg_tb303", 518.0, 115.0, |s| {
        // the approved panel background (decision 13), redrawn at 518 px (never
        // stretched): the brushed-metal gradient, its diagonal sheen and the fine
        // punched-hole mesh over the whole face, with corner screws
        rect(s, 0.0, 0.0, 518.0, 115.0, 0.0, SEAM, "");
        rect(s, 1.0, 1.0, 516.0, 113.0, 3.0, "url(#metal303)", "");
        let mesh = s.uid("mesh303");
        s.raw(&format!(
            r##"<defs><pattern id="{mesh}" width="6" height="6" patternUnits="userSpaceOnUse"><circle cx="1.5" cy="1.5" r="1" fill="#202226" opacity="0.12"/></pattern></defs><rect x="1" y="1" width="516" height="113" rx="3" fill="url(#{mesh})"/>"##
        ));
        rect(s, 1.0, 1.0, 516.0, 113.0, 3.0, "url(#sheen303)", "");
        for (sx, sy) in [(8.0, 8.0), (510.0, 8.0), (8.0, 107.0), (510.0, 107.0)] {
            circle(s, sx, sy, 2.2, "#26282b", "");
            line(s, sx - 1.4, sy - 1.4, sx + 1.4, sy + 1.4, "#0c0d0f", 0.7, "");
        }
        let ink = St::plain(INK_303);
        let bold = St::plain(INK_303).w(700).ls(0.15);
        // the knob row's labels, the approved background's sizes (bold, 6.5)
        for (k, name) in ["TUNE", "CUTOFF", "RESO", "ENV MOD", "DECAY", "ACCENT"]
            .into_iter()
            .enumerate()
        {
            text(s, 122.0 + 56.0 * k as f32, 7.0, name, 6.5, bold, "");
        }
        // each knob's tick marks: eleven ticks fanning over the top, 15.5 to 18 px
        // from the knob's center, drawn over the labels like the approved background
        for k in 0..6 {
            let cx = 122.0 + 56.0 * k as f32;
            for a in (-135..=135).step_by(27) {
                let (sn, cs) = ((a - 90) as f32).to_radians().sin_cos();
                line(
                    s,
                    cx + 15.5 * cs,
                    22.5 + 15.5 * sn,
                    cx + 18.0 * cs,
                    22.5 + 18.0 * sn,
                    INK_303,
                    0.7,
                    r#"opacity="0.65""#,
                );
            }
        }
        // the waveform switch under TUNE, labeled above it like the LFO row's knobs
        text(s, TUNE_X_303, 38.8, "WAVEFORM", 5.0, ink.ls(0.15), "");
        // each large knob's LFO row: RATE and AMOUNT above their knobs, SYN over the
        // note (tempo sync) and WF over the wave, then AMT
        for k in 1..6 {
            let cx = 122.0 + 56.0 * k as f32;
            text(s, cx - LFO_DX_303, 38.8, "RATE", 4.5, ink.ls(0.15), "");
            text(s, cx - 6.0, 38.8, "SYN", 4.5, ink.ls(0.15), "");
            text(s, cx + 6.0, 38.8, "WF", 4.5, ink.ls(0.15), "");
            text(s, cx + LFO_DX_303, 38.8, "AMT", 4.5, ink.ls(0.15), "");
        }
        // the key band (the ORB's, re-derived for the wide plate): one black frame;
        // the pitch/clear and the flags blocks black above and light below; the keys
        // on light paper with lines between the white keys, the black keys in black
        // slots, every key named under it
        let (bx, by, bw, bh) = BAND_303;
        rect(s, bx, by, bw, bh, 4.0, "#1b1c1e", "");
        let bottom = by + bh - 1.0;
        let (px0, px1) = PAPER_X_303;
        rect(s, px0, by + 1.0, px1 - px0, bh - 2.0, 0.0, "#e4e5e9", "");
        // the approved background's perforated grille panel: it sits where the
        // piano's paper is, so it is drawn over the paper and shows through the gaps
        // between the keys — centered on our keys (80..272), the approved panel's size
        let grille = s.uid("meshBold303");
        s.raw(&format!(
            r##"<defs><pattern id="{grille}" width="10" height="10" patternUnits="userSpaceOnUse"><circle cx="2.5" cy="2.5" r="1.6" fill="#14161a" opacity="0.45"/><circle cx="2.5" cy="2.5" r="0.9" fill="#000" opacity="0.4"/><circle cx="3.1" cy="3.1" r="0.4" fill="#fff" opacity="0.16"/></pattern></defs><rect x="93.5" y="62" width="165" height="24" rx="1" fill="#c0c3c9"/><rect x="93.5" y="62" width="165" height="24" rx="1" fill="url(#{grille})"/><rect x="93.5" y="62" width="165" height="24" rx="1" fill="none" stroke="#6d7076" stroke-width="0.8"/>"##
        ));
        // square where they meet the lines, rounded only at the frame's corners
        for (x0, x1, split, left) in [
            (bx + 1.0, 53.0, PITCH_SPLIT_303, true),
            (301.0, bx + bw - 1.0, FLAGS_SPLIT_303, false),
        ] {
            rect(s, x0, split, x1 - x0, bottom - split, 3.0, "#e4e5e9", "");
            rect(s, x0, split, x1 - x0, 4.0, 0.0, "#e4e5e9", "");
            let sq = if left { x1 - 4.0 } else { x0 };
            rect(s, sq, split, 4.0, bottom - split, 0.0, "#e4e5e9", "");
        }
        for k in 0..9 {
            let x = LINE_X0_303 + 26.0 * k as f32;
            line(s, x, by + 1.0, x, LINE_END_303, "#727274", 0.7, "");
        }
        for (cx, _) in BLACK_303 {
            rect(
                s,
                cx - SLOT_W_303 / 2.0,
                by,
                SLOT_W_303,
                SLOT_END_303 - by,
                2.0,
                "#1b1c1e",
                "",
            );
        }
        for (x, name) in KEY_X_303
            .into_iter()
            .zip(["C", "D", "E", "F", "G", "A", "B", "C"])
        {
            text(s, x + WHITE_KEY_W_303 / 2.0, 109.2, name, 4.5, ink.ls(0.1), "");
        }
        for ((cx, _), name) in BLACK_303
            .into_iter()
            .zip(["C#", "D#", "F#", "G#", "A#"])
        {
            text(s, cx, 109.2, name, 4.5, ink.ls(0.1), "");
        }
        // "EDIT STEP" above the step LEDs (the approved background's collision with
        // the 4th RATE group is not ours: our RATE labels sit at 38.8, EDIT STEP at
        // 59.2, on the band's black top strip)
        let light_bold = St::plain("#e9edf2").w(700).ls(0.15);
        text(s, EDIT_LABEL_X_303, 59.2, "EDIT STEP", 5.5, light_bold, "");
        text(s, LEFT_X_303, 59.2, "PITCH", 5.0, light_bold, "");
        // on the light lower halves: black
        text(s, LEFT_X_303, 92.9, "CLEAR", 5.0, ink.ls(0.15), "");
        for (x, name) in FLAGS_303
            .into_iter()
            .zip(["DOWN", "UP", "ACCENT", "SLIDE", "NOTE"])
        {
            text(
                s,
                x + WHITE_KEY_W_303 / 2.0,
                109.2,
                name,
                4.5,
                ink.ls(0.15),
                "",
            );
        }
    }));
}

/// The modern panel's background (decision 14): the approved modern background —
/// navy with the teal header, the orange line and the perforated grille strips
/// where the rows sit, the four machine rows' tops (165, 280, 395, 510). It is
/// painted first, behind every section; the classic composition's opaque plates
/// cover it, and it shows where a plate does not (the modern skin's collapsed rows).
fn bg_panel(out: &mut Vec<Part>) {
    out.push(Part::new("bg_panel", 624.0, 740.0, |s| {
        rect(s, 0.0, 0.0, 624.0, 740.0, 0.0, "#101216", "");
        rect(s, 2.0, 2.0, 620.0, 736.0, 4.0, "url(#mmod)", "");
        let mesh = s.uid("meshm");
        s.raw(&format!(
            r##"<defs><pattern id="{mesh}" width="8" height="8" patternUnits="userSpaceOnUse"><circle cx="2" cy="2" r="1.3" fill="#fff" opacity="0.05"/></pattern></defs><rect x="2" y="2" width="620" height="736" rx="4" fill="url(#{mesh})"/>"##
        ));
        rect(s, 2.0, 2.0, 620.0, 46.0, 0.0, "#3b8a8f", "");
        rect(s, 2.0, 48.0, 620.0, 3.0, 0.0, "#f08a24", "");
        text(s, 24.0, 33.0, "REBORN 338", 26.0, St::plain("#fbfbf8").start(), "");
        text(
            s,
            600.0,
            33.0,
            "BASS LINE AND DRUM MACHINE",
            11.0,
            St::plain("#c9cbd1").end().w(400),
            "",
        );
        // the grille strips where the rows sit (the approved background's four
        // strips, re-derived to our rows: 165, 280, 395, 510)
        let strip = s.uid("meshM");
        s.raw(&format!(
            r##"<defs><pattern id="{strip}" width="12" height="12" patternUnits="userSpaceOnUse"><circle cx="3" cy="3" r="2" fill="#000" opacity="0.5"/><circle cx="3" cy="3" r="1.1" fill="#000" opacity="0.5"/><circle cx="3.8" cy="3.8" r="0.5" fill="#fff" opacity="0.12"/></pattern></defs>"##
        ));
        for yy in [165.0, 280.0, 395.0, 510.0] {
            rect(s, 14.0, yy, 596.0, 10.0, 0.0, "#2b2f36", "");
            s.raw(&format!(
                r##"<rect x="14" y="{yy}" width="596" height="10" fill="url(#{strip})"/>"##
            ));
        }
        for (sx, sy) in [(12.0, 12.0), (612.0, 12.0), (12.0, 728.0), (612.0, 728.0)] {
            circle(s, sx, sy, 4.0, "#26282b", "");
        }
    }));
}

/// The 303's keys (the ORB-338X clone, as the reference picture): a border (dark on
/// black, gray on the paper), a light rim, thicker at the bottom, and a white face.
/// `face` is the face's color.
fn key_303(s: &mut Svg, x: f32, y: f32, w: f32, h: f32, border: &str, face: &str) {
    s.rect(x, y, w, h, 2.0, border);
    s.rect(x + 0.75, y + 0.75, w - 1.5, h - 1.5, 1.6, "#c4c7cb");
    s.rect(x + 1.25, y + 1.25, w - 2.5, h - 3.25, 1.3, face);
}

/// A key of the chosen scale (the GENERATE menu): its face filled with a medium green.
fn key_scale_303(s: &mut Svg, x: f32, y: f32, w: f32, h: f32, border: &str) {
    key_303(s, x, y, w, h, border, "#8edc9a");
}

/// The saw and square glyphs with their left edges at `sx` and `qx`, 6 px tall around
/// `yc`, in their own colors and stroke width.
fn wave_glyphs(s: &mut Svg, sx: f32, qx: f32, yc: f32, colors: (&str, &str), width: f32) {
    let (t, b) = (yc - 3.0, yc + 3.0);
    stroke_path(
        s,
        &format!(
            "M{} {} L{} {} V{} L{} {} V{}",
            n(sx),
            n(b),
            n(sx + 3.75),
            n(t),
            n(b),
            n(sx + 7.5),
            n(t),
            n(b)
        ),
        colors.0,
        width,
        "",
    );
    stroke_path(
        s,
        &format!(
            "M{} {} V{} H{} V{} H{} V{} H{}",
            n(qx),
            n(b),
            n(t),
            n(qx + 2.5),
            n(b),
            n(qx + 5.0),
            n(t),
            n(qx + 7.5)
        ),
        colors.1,
        width,
        "",
    );
}

/// The LFO's mode buttons under a 303 knob (the ORB-338X clone): two equal cells on
/// one black frame. Parts `lfo_mode_<s><h>`: the left cell a note, tempo sync (`s` 1:
/// green with a glow, else a dull blue); the right cell the wave, one button that
/// flips it (`h` 0: the sine, red with a glow; `h` 1: the random sine, sample & hold,
/// green with a glow).
fn lfo_modes(out: &mut Vec<Part>) {
    let (w, h) = (LFO_MODE_W, LFO_MODE_H);
    let cell = w / 2.0;
    let yc = h / 2.0;
    // the waves, 8 wide, centered in the right cell
    let x0 = cell + cell / 2.0 - 4.0;
    let sine = format!(
        "M{} {} C{} {} {} {} {} {} S{} {} {} {}",
        n(x0),
        n(yc),
        n(x0 + 1.5),
        n(yc - 3.4),
        n(x0 + 2.5),
        n(yc - 3.4),
        n(x0 + 4.0),
        n(yc),
        n(x0 + 6.5),
        n(yc + 3.4),
        n(x0 + 8.0),
        n(yc),
    );
    // uneven peaks: a sine whose every half has its own height
    let random = format!(
        "M{} {} C{} {} {} {} {} {} S{} {} {} {} S{} {} {} {} S{} {} {} {}",
        n(x0),
        n(yc),
        n(x0 + 0.7),
        n(yc - 1.8),
        n(x0 + 1.3),
        n(yc - 1.8),
        n(x0 + 2.0),
        n(yc),
        n(x0 + 3.3),
        n(yc + 3.6),
        n(x0 + 4.0),
        n(yc),
        n(x0 + 5.3),
        n(yc - 3.6),
        n(x0 + 6.0),
        n(yc),
        n(x0 + 7.3),
        n(yc + 2.0),
        n(x0 + 8.0),
        n(yc),
    );
    // the note: a head, its stem and its flag, centered in the left cell
    let nx = cell / 2.0;
    let flag = format!(
        "M{} {} C{} {} {} {} {} {}",
        n(nx + 0.9),
        n(yc - 3.6),
        n(nx + 1.6),
        n(yc - 2.4),
        n(nx + 3.2),
        n(yc - 2.2),
        n(nx + 2.6),
        n(yc - 0.2),
    );
    for sync in [false, true] {
        for hold in [false, true] {
            let name = format!("lfo_mode_{}{}", sync as u8, hold as u8);
            out.push(Part::new(name, w, h, |s| {
                s.rect(0.0, 0.0, w, h, 2.5, "#1b1c1e");
                s.rect(0.6, 0.6, w - 1.2, h - 1.2, 2.0, "#26282b");
                line(s, cell, 2.5, cell, h - 2.5, "#0e0f10", 1.0, "");
                // the note: tempo sync, green with a glow when on
                if sync {
                    s.rect(1.5, 1.5, cell - 3.0, h - 3.0, 2.0, "#53d86a40");
                }
                let c = if sync { "#53d86a" } else { "#34557f" };
                s.raw(&format!(
                    r#"<ellipse cx="{}" cy="{}" rx="1.5" ry="1.1" transform="rotate(-25 {} {})" fill="{c}"/>"#,
                    n(nx - 0.5),
                    n(yc + 2.3),
                    n(nx - 0.5),
                    n(yc + 2.3),
                ));
                line(s, nx + 0.9, yc + 2.1, nx + 0.9, yc - 3.6, c, 0.7, "");
                stroke_path(s, &flag, c, 0.7, "");
                // the wave: the sine red, the random sine green, each with its glow
                let (d, color, glow) = if hold {
                    (&random, "#53d86a", "#53d86a40")
                } else {
                    (&sine, "#e2413b", "#e2413b59")
                };
                stroke_path(s, d, glow, 2.8, "");
                stroke_path(s, d, color, 1.2, "");
            }));
        }
    }
}

fn tb303_controls(out: &mut Vec<Part>) {
    lfo_modes(out);
    // the 303's waveform (the ORB-338X clone): no slider, the saw and the square side
    // by side on one black frame of the LFO mode buttons' size and look, each half a
    // click target; the chosen one (position 0 saw, 1 square) green with a soft glow,
    // the other a dull red like an unlit LED
    let (w, h) = (LFO_MODE_W, LFO_MODE_H);
    let half = w / 2.0;
    for pos in 0..2 {
        out.push(Part::new(format!("switch_wave_{pos}"), w, h, |s| {
            s.rect(0.0, 0.0, w, h, 2.5, "#1b1c1e");
            s.rect(0.6, 0.6, w - 1.2, h - 1.2, 2.0, "#26282b");
            line(s, half, 2.5, half, h - 2.5, "#0e0f10", 1.0, "");
            let (sx, qx) = (half / 2.0 - 3.75, half + half / 2.0 - 3.75);
            let on = if pos == 0 {
                ("#53d86a", "#6b302e")
            } else {
                ("#6b302e", "#53d86a")
            };
            let glow = if pos == 0 {
                ("#53d86a40", "none")
            } else {
                ("none", "#53d86a40")
            };
            wave_glyphs(s, sx, qx, h / 2.0, glow, 2.8);
            wave_glyphs(s, sx, qx, h / 2.0, on, 1.3);
        }));
    }
    // the 303's pitch mode and clear keys: white keys, the pitch key's border dark on
    // black
    for (border, kind) in [("#0d0e0f", "pitch"), ("#727274", "clear")] {
        for state in ["rest", "pressed"] {
            let (w, h) = (PILL_W_303, PILL_H_303);
            out.push(Part::new(format!("btn_{kind}_{state}"), w, h, |s| {
                key_303(s, 0.0, 0.0, w, h, border, "#fbfbf8");
                if state == "pressed" {
                    s.rect(0.0, 0.0, w, h, 2.0, "#80808066");
                }
            }));
        }
    }
    // the 303's RNDM pill: the GENERATE menu's button, its name on it
    for state in ["rest", "pressed"] {
        let (w, h) = (RNDM_W_303, RNDM_H_303);
        out.push(Part::new(format!("btn_rndm_{state}"), w, h, |s| {
            key_303(s, 0.0, 0.0, w - 0.5, h - 0.5, "#0d0e0f", "#fbfbf8");
            if state == "pressed" {
                s.rect(0.0, 0.0, w - 0.5, h - 0.5, 2.0, "#80808066");
            }
            text(
                s,
                (w - 0.5) / 2.0,
                (h - 0.5) / 2.0 + 1.5,
                "RNDM",
                5.5,
                St::plain("#1b1c1e"),
                "",
            );
        }));
    }
    // ... and while its menu is open: the button as it is, only its name green with a
    // soft glow (a blurred copy under it)
    {
        let (w, h) = (RNDM_W_303, RNDM_H_303);
        out.push(Part::new("btn_rndm_on", w, h, |s| {
            key_303(s, 0.0, 0.0, w - 0.5, h - 0.5, "#0d0e0f", "#fbfbf8");
            s.raw(
                r#"<filter id="rndm_glow" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="0.9"/></filter><g filter="url(#rndm_glow)" opacity="0.9">"#,
            );
            text(
                s,
                (w - 0.5) / 2.0,
                (h - 0.5) / 2.0 + 1.5,
                "RNDM",
                5.5,
                St::plain("#53d86a"),
                "",
            );
            s.raw("</g>");
            text(
                s,
                (w - 0.5) / 2.0,
                (h - 0.5) / 2.0 + 1.5,
                "RNDM",
                5.5,
                St::plain("#53d86a"),
                "",
            );
        }));
    }
    // the 303's keys and flags: white keys with a border, gray on the paper and dark
    // on the black keys' slots; a key of the chosen scale (the GENERATE menu) has a
    // green face (`_scale`)
    let (ww, bw, kh) = (WHITE_KEY_W_303, BLACK_KEY_W_303, KEY_H_303);
    for state in ["rest", "pressed", "scale"] {
        for (name, w, border) in [
            ("key_white", ww, "#727274"),
            ("key_black", bw, "#0d0e0f"),
            ("btn_flag", ww, "#727274"),
        ] {
            if name == "btn_flag" && state == "scale" {
                continue;
            }
            // the part in whole pixels, the key centered in it
            let (pw, ph) = (w.ceil(), kh.ceil());
            let x = (pw - w) / 2.0;
            out.push(Part::new(format!("{name}_{state}"), pw, ph, |s| {
                if state == "scale" {
                    key_scale_303(s, x, 0.0, w, kh, border);
                } else {
                    key_303(s, x, 0.0, w, kh, border, "#fbfbf8");
                }
                if state == "pressed" {
                    s.rect(x, 0.0, w, kh, 2.0, "#80808066");
                }
            }));
        }
    }
    // the LEDs: 6 x 6 around the lamp; r 1.8 (pitch mode, black keys) and 1.9 (the others)
    for (name, r) in [("led_303s", 1.8), ("led_303", 1.9)] {
        for (state, on) in [("off", false), ("on", true)] {
            out.push(Part::with_bleed(
                format!("{name}_{state}"),
                6.0,
                6.0,
                2.5,
                |s| led_round(s, 3.0, 3.0, r, "R", on),
            ));
        }
    }
    // the 303's step LEDs: lit red for a step of the pattern's length, off past it
    // (as `led_8_off`), green for the edit step, yellow with a bright glow for the
    // step that plays (the running light)
    let d = STEP_LED_303;
    for (state, color, glow) in [
        ("off", "#4a2a28", None),
        ("on", "#e2413b", Some("#e2413b40")),
        ("sel", "#53d86a", Some("#53d86a59")),
        ("play", "#f2c531", Some("#f2c53199")),
    ] {
        out.push(Part::new(format!("stepled_{state}"), d, d, |s| {
            if let Some(g) = glow {
                s.rect(0.0, 0.0, d, d, 1.5, g);
            }
            s.rect(1.0, 1.0, d - 2.0, d - 2.0, 0.8, color);
            s.rect_stroke(1.0, 1.0, d - 2.0, d - 2.0, 0.8, "#00000040", 0.5);
        }));
    }
    // the 303's key LEDs: 8 x 8, red when lit
    for (state, color) in [("off", "#6b302e"), ("on", "#e2413b")] {
        out.push(Part::new(format!("led_8_{state}"), 8.0, 8.0, |s| {
            if state == "on" {
                circle(s, 4.0, 4.0, 4.0, "#e2413b40", "");
            }
            circle(s, 4.0, 4.0, 2.75, color, "");
            circle(s, 4.0, 4.0, 2.75, "none", &sk("#00000059", 0.5));
        }));
    }
    // the push buttons (kept: the sampler's load pill, the old step/back keys)
    for (name, w, h, r) in [
        ("btn_pill_15x8", 15.0, 8.4, None),
        ("btn_pill_17x10", 17.0, 10.0, None),
        ("btn_step", 25.4, 17.0, Some(1.6)),
        ("btn_flag_green", 9.0, 16.0, Some(1.2)),
    ] {
        for (state, pressed) in [("rest", false), ("pressed", true)] {
            out.push(Part::with_bleed(
                format!("{name}_{state}"),
                w,
                h,
                3.0,
                |s| {
                    if name == "btn_flag_green" {
                        pill_face(
                            s,
                            0.0,
                            0.0,
                            w,
                            h,
                            pressed,
                            r,
                            "url(#gPillGreen)",
                            "url(#gPillGreenLit)",
                        );
                    } else {
                        pill(s, 0.0, 0.0, w, h, pressed, r);
                    }
                    if name == "btn_step" {
                        // the grip: a dark and a light line
                        stroke_path(s, "M6.8 1.4 V15.6", "#000", 0.5, r#"stroke-opacity="0.25""#);
                        stroke_path(s, "M18.8 1.4 V15.6", "#fff", 0.5, r#"stroke-opacity="0.7""#);
                    }
                },
            ));
        }
    }
}

// ---------------------------------------------------------------- the 808

const CREAM: &str = "#efe9c6";
/// The 808's instruments, left to right, and the labels of the shared slots 3..7.
pub const NAMES_808: [&str; 12] = [
    "AC", "BD", "SD", "LT", "MT", "HT", "RS", "CP", "CB", "CY", "OH", "CH",
];
pub const UPPER_808: [&str; 5] = ["LC", "MC", "HC", "CL", "MA"];
/// The 808's chips: the legend row's at (11.6 + 22 i, 72.6), 17.8 x 9.2; the upper labels' at
/// (78.6 + 22 k, 44.4), 17.8 x 8.8.
pub const LEGEND_808: (f32, f32, f32, f32) = (11.6, 72.6, 17.8, 9.2);
pub const UPPER_CHIP_808: (f32, f32, f32, f32) = (78.6, 44.4, 17.8, 8.8);
/// The mod's window: the well (x, y, w, h) in the 808 and the picture's square in it.
pub const MOD_VIEW_808: (f32, f32, f32, f32) = (277.2, 4.2, 84.4, 106.0);
pub const MOD_PICTURE: (f32, f32, f32) = (4.2, 3.7, 76.0);

/// An 808 chip of w x h at (x, y) with its label; selected, lighter with an orange ring.
fn chip808(s: &mut Svg, x: f32, y: f32, w: f32, h: f32, label_: &str, sel: bool, shadow: bool) {
    chip808_ring(s, (x, y, w, h), label_, (sel, sel, false), shadow);
}

/// An 808 chip: `(light, orange, lit)` are the selected chip's lighter fill, the selection's
/// orange ring and the green ring of a voice that sounds in the plugin's note mode (task-202).
/// The green ring has the orange ring's shape and replaces it; it differs from it by more than
/// its hue (for the color-blind): a bright white core and a wider glow, which orange has not.
fn chip808_ring(
    s: &mut Svg,
    (x, y, w, h): (f32, f32, f32, f32),
    label_: &str,
    (light, orange, lit): (bool, bool, bool),
    shadow: bool,
) {
    if shadow {
        rect(
            s,
            x + 0.5,
            y + 0.7,
            w,
            h,
            1.6,
            "#000",
            r#"opacity="0.5" filter="url(#b05)""#,
        );
    }
    let fill = if light { "#fbf6d6" } else { CREAM };
    rect(
        s,
        x,
        y,
        w,
        h,
        1.6,
        fill,
        r##"stroke="#8a8462" stroke-width="0.3""##,
    );
    rect(
        s,
        x + 0.8,
        y + 0.5,
        w - 1.6,
        h * 0.35,
        1.0,
        "#fff",
        r#"opacity="0.45""#,
    );
    let (rx, ry, rw, rh) = (x - 0.9, y - 0.9, w + 1.8, h + 1.8);
    if lit {
        // a wide glow, the ring and a bright core on it
        let none = "none";
        let glow = r##"stroke="#7dff5a" stroke-width="3.6" opacity="1" filter="url(#b05)""##;
        rect(s, rx, ry, rw, rh, 2.3, none, glow);
        let ring = r##"stroke="#5cff4a" stroke-width="1.6""##;
        rect(s, rx, ry, rw, rh, 2.3, none, ring);
        rect(
            s,
            rx,
            ry,
            rw,
            rh,
            2.3,
            none,
            r##"stroke="#fff" stroke-width="0.7""##,
        );
    } else if orange {
        rect(
            s,
            rx,
            ry,
            rw,
            rh,
            2.3,
            "none",
            r##"stroke="#ff8a1e" stroke-width="1.1""##,
        );
        rect(
            s,
            rx,
            ry,
            rw,
            rh,
            2.3,
            "none",
            r##"stroke="#ff8a1e" stroke-width="1.6" opacity="0.5" filter="url(#b05)""##,
        );
    }
    let st = St::plain("#25231a").ls(0.25);
    text(s, x + w / 2.0, y + h / 2.0 + 2.45, label_, 6.8, st, "");
}

/// The 808's knobs' column lines and labels color.
const LAB_808: &str = "#e9edf2";

fn tr808_bg(out: &mut Vec<Part>) {
    // the face and its FLIP face (the ORB-338X fork's): the same industrial
    // panel, the FLIP one with the KIT, PAN and FX labels instead of the knobs'
    for (name, flip) in [("bg_tr808", false), ("bg_tr808_flip", true)] {
        out.push(Part::new(name, 518.0, 115.0, move |s| {
            bg_808_face(s, flip);
        }));
    }
}

/// The 808's industrial face (the ORB-338X 808/909 clone), redrawn at 518 px
/// (never stretched); `flip`: the FLIP face's labels (KIT, PAN, FX) instead of
/// the knobs' (LEVEL, TONE/TUNE, DECAY/SNAPPY).
fn bg_808_face(s: &mut Svg, flip: bool) {
    {
        // the approved industrial panel background (the ORB-338X 808/909 clone),
        // redrawn at 518 px (never stretched): gunmetal, its diagonal gloss and
        // the fine dark mesh over the whole face, the perforated grille strip
        // between the knobs and the step keys, with rivets
        rect(s, 0.0, 0.0, 518.0, 115.0, 0.0, SEAM, "");
        rect(s, 1.0, 1.0, 516.0, 113.0, 2.0, "url(#m808)", "");
        let mesh = s.uid("mesh808");
        s.raw(&format!(
            r##"<defs><pattern id="{mesh}" width="7" height="7" patternUnits="userSpaceOnUse"><circle cx="1.8" cy="1.8" r="1.4" fill="#000000" fill-opacity="0.45"/></pattern></defs><rect x="1" y="1" width="516" height="113" rx="2" fill="url(#{mesh})"/>"##
        ));
        rect(s, 1.0, 1.0, 516.0, 113.0, 2.0, "url(#gloss808)", "");
        for (sx, sy) in [
            (8.0, 8.0),
            (259.0, 8.0),
            (510.0, 8.0),
            (8.0, 107.0),
            (259.0, 107.0),
            (510.0, 107.0),
        ] {
            circle(s, sx, sy, 2.2, "#3a3c40", "");
        }
        // the perforated grille strip between the knobs and the step keys, from
        // the approved background (14..352 of its 366 px; the legend chips paint
        // over its middle)
        let grille = s.uid("meshB808");
        s.raw(&format!(
            r##"<defs><pattern id="{grille}" width="10" height="10" patternUnits="userSpaceOnUse"><circle cx="2.5" cy="2.5" r="1.9" fill="#000000" fill-opacity="0.55"/><circle cx="3.2" cy="3.2" r="0.6" fill="#ffffff" fill-opacity="0.15"/></pattern></defs><rect x="14" y="74" width="338" height="9" fill="#1b1d1f"/><rect x="14" y="74" width="338" height="9" fill="url(#{grille})"/><rect x="14" y="74" width="338" height="9" fill="none" stroke="#3a3d41" stroke-width="0.7"/>"##
        ));
        // the labels stay the ORB's scheme (the approved background's names-on-top
        // would duplicate the legend pills and collide with the LEVEL row): LEVEL
        // above the first knob row, the second and third rows' names above theirs.
        // The FLIP face (the ORB-338X fork's) labels KIT over the AC column, PAN
        // over each sound's column and FX over the lamps' rows instead.
        let lab = St::plain(LAB_808).w(500).ls(0.1);
        if flip {
            text(s, 20.5, 7.9, "KIT", 5.3, lab, "");
            for i in 1..12 {
                let x = 20.5 + 22.0 * i as f32;
                text(s, x, 7.9, "PAN", 5.3, lab, "");
                text(s, x, 29.6, "FX", 5.3, lab, "");
            }
            // FLIP's label, on the second row's label line (the AC column has no
            // second-row knob), over its button
            text(s, 20.5, 29.6, "FLIP", 5.3, lab, "");
        } else {
            for i in 0..12 {
                text(s, 20.5 + 22.0 * i as f32, 7.9, "LEVEL", 5.3, lab, "");
            }
            let row2 = [
                (1, "TONE"),
                (2, "TONE"),
                (3, "TUNE"),
                (4, "TUNE"),
                (5, "TUNE"),
                (9, "TONE"),
            ];
            for (i, name) in row2 {
                text(s, 20.5 + 22.0 * i as f32, 29.6, name, 5.3, lab, "");
            }
            // FLIP's label, on the second row's label line (the AC column has no
            // second-row knob), over its button
            text(s, 20.5, 29.6, "FLIP", 5.3, lab, "");
            for (i, name) in [(1, "DECAY"), (2, "SNAPPY"), (9, "DECAY"), (10, "DECAY")] {
                let (size, st) = if name == "SNAPPY" {
                    (5.0, lab.ls(0.0))
                } else {
                    (5.3, lab)
                };
                text(s, 20.5 + 22.0 * i as f32, 52.3, name, size, st, "");
            }
        }
        // "STEP SEQUENCER" over the step keys, orange like the approved background
        text(
            s,
            144.0,
            88.0,
            "STEP SEQUENCER",
            5.0,
            St::plain("#ff6a1f").w(700),
            "",
        );
        // (the upper labels' chips lie over the tone knobs' shadows: `fg_tr808`)
        let (lx, ly, lw, lh) = LEGEND_808;
        for (i, name) in NAMES_808.into_iter().enumerate() {
            chip808(s, lx + 22.0 * i as f32, ly, lw, lh, name, false, true);
        }
    }
}

/// The foregrounds: static art drawn over the controls, where a control's shadow or handle
/// would otherwise lie over it (part, its rectangle in the section).
pub const FG_TR808: (f32, f32, f32, f32) = (78.0, 44.0, 107.0, 10.0);
pub const FG_PCF: (f32, f32, f32, f32) = (4.0, 103.0, 76.0, 7.0);

fn foregrounds(out: &mut Vec<Part>) {
    // the 808's upper labels, over the tone knobs' cast shadows
    let (fx, fy, fw, fh) = FG_TR808;
    out.push(Part::with_bleed("fg_tr808", fw, fh, 2.0, |s| {
        let (ux, uy, uw, uh) = UPPER_CHIP_808;
        for (k, name) in UPPER_808.into_iter().enumerate() {
            chip808(
                s,
                ux + 22.0 * k as f32 - fx,
                uy - fy,
                uw,
                uh,
                name,
                false,
                true,
            );
        }
    }));
    // the PCF's fader captions, over the handles at the bottom of their travel
    let (fx, fy, fw, fh) = FG_PCF;
    out.push(Part::with_bleed("fg_pcf", fw, fh, 1.0, |s| {
        for (i, name) in ["FREQ", "Q", "AMT", "DEC"].into_iter().enumerate() {
            let x = 11.5 + 19.0 * i as f32 - fx;
            stext(s, x, 108.4 - fy, name, 5.8, St::label().ls(0.1));
        }
    }));
}

fn tr808_controls(out: &mut Vec<Part>) {
    // the shared slots' switches, 11 x 17: 0 the upper label, 1 the legend's
    for pos in 0..2 {
        out.push(Part::with_bleed(
            format!("switch_808_{pos}"),
            11.0,
            17.0,
            0.5,
            |s| slide_v(s, 0.0, 0.0, 11.0, 17.0, pos),
        ));
    }
    // the step keys, 12.6 x 19, with their LED at the top
    for (color, c) in [
        ("red", "R"),
        ("orange", "O"),
        ("yellow", "Y"),
        ("white", "W"),
    ] {
        for (state, on) in [("off", false), ("on", true)] {
            out.push(Part::with_bleed(
                format!("step808_{color}_{state}"),
                12.6,
                19.0,
                3.0,
                |s| {
                    rect(
                        s,
                        0.8,
                        1.0,
                        12.6,
                        18.6,
                        1.2,
                        "#000",
                        r#"opacity="0.6" filter="url(#b05)""#,
                    );
                    rect(
                        s,
                        0.0,
                        0.0,
                        12.6,
                        19.0,
                        1.0,
                        &format!("url(#g808k{c})"),
                        r##"stroke="#0b0b0a" stroke-width="0.45""##,
                    );
                    rect(s, 0.7, 0.6, 11.2, 0.6, 0.3, "#fff", r#"opacity="0.6""#);
                    led_round(s, 6.3, 3.2, 1.15, "R", on);
                },
            ));
        }
    }
    // FLIP (the ORB-338X fork's): a cream key in a dark frame, its round light
    // gray, red when on
    for (state, on) in [("off", false), ("on", true)] {
        out.push(Part::with_bleed(
            format!("flip_{state}"),
            17.0,
            14.0,
            1.0,
            |s| {
                rect(s, 0.25, 0.25, 16.5, 13.5, 2.0, "#1d1d1f", "");
                rect(s, 1.5, 1.5, 14.0, 11.0, 1.5, "#e7e7d5", "");
                let (fill, ring) = if on {
                    ("#ff261e", "#881612")
                } else {
                    ("#adada0", "#7a7a71")
                };
                circle(s, 8.5, 6.5, 2.25, fill, "");
                circle(
                    s,
                    8.5,
                    6.5,
                    2.0,
                    "none",
                    &format!(r#"stroke="{ring}" stroke-width="0.6""#),
                );
            },
        ));
    }
    // the FLIP face's KIT selector (the ORB-338X fork's): an empty chip, its
    // caption drawn by the FLIP background; no menu is wired here yet
    out.push(Part::new("sel_22x14", 22.0, 14.0, |s| {
        rect(
            s,
            0.5,
            0.5,
            21.0,
            13.0,
            1.5,
            "none",
            r##"stroke="#77776f" stroke-width="0.6""##,
        );
    }));
    // each sound's MUTE over its SOLO (the ORB-338X fork's): round LEDs, the
    // mute green while the sound plays, the solo amber while soloed
    for (kind, hue) in [("mute", "G"), ("solo", "Y")] {
        for (state, on) in [("off", false), ("on", true)] {
            out.push(Part::with_bleed(
                format!("drum808{kind}_{state}"),
                7.0,
                7.0,
                2.0,
                |s| led_round(s, 3.5, 3.5, 2.0, hue, on),
            ));
        }
    }
    // the FLIP face's effects lamps (the ORB-338X fork's): a dark pill with a
    // red LED, lit while the sound takes that slot's effect
    for (state, on) in [("off", false), ("on", true)] {
        out.push(Part::with_bleed(
            format!("flip808lamp_{state}"),
            24.0,
            7.0,
            1.0,
            |s| {
                rect(
                    s,
                    0.5,
                    0.5,
                    23.0,
                    6.0,
                    3.0,
                    "#141517",
                    r##"stroke="#3a3d41" stroke-width="0.6""##,
                );
                led_round(s, 12.0, 3.5, 2.0, "R", on);
            },
        ));
    }
    // the selected instrument: its chip, lighter, with the orange ring (drawn over the chip)
    let (_, _, lw, lh) = LEGEND_808;
    for name in NAMES_808 {
        out.push(Part::with_bleed(
            format!("sel808_{name}"),
            lw,
            lh,
            2.5,
            |s| chip808(s, 0.0, 0.0, lw, lh, name, true, false),
        ));
    }
    let (_, _, uw, uh) = UPPER_CHIP_808;
    for name in UPPER_808 {
        out.push(Part::with_bleed(
            format!("sel808_{name}"),
            uw,
            uh,
            2.5,
            |s| chip808(s, 0.0, 0.0, uw, uh, name, true, false),
        ));
    }
    // a sounding voice in the plugin's note mode (task-202): the chip with a green ring, plain
    // or lighter when it is also the selected chip (the green replaces the orange)
    for (prefix, light) in [("lit808_", false), ("litsel808_", true)] {
        for name in NAMES_808 {
            out.push(Part::with_bleed(
                format!("{prefix}{name}"),
                lw,
                lh,
                3.5,
                |s| chip808_ring(s, (0.0, 0.0, lw, lh), name, (light, false, true), false),
            ));
        }
        for name in UPPER_808 {
            out.push(Part::with_bleed(
                format!("{prefix}{name}"),
                uw,
                uh,
                3.5,
                |s| chip808_ring(s, (0.0, 0.0, uw, uh), name, (light, false, true), false),
            ));
        }
    }
    // the mod's window: a dark well for the kit's splash and its name (the app paints both),
    // and the glass laid over the picture
    let (_, _, w, h) = MOD_VIEW_808;
    out.push(Part::with_bleed("mod_view", w, h, 1.0, |s| {
        rect(s, 0.4, 0.4, w, h, 2.2, "#000", r#"opacity="0.55""#);
        rect(
            s,
            0.0,
            0.0,
            w,
            h,
            2.2,
            "#16150f",
            r##"stroke="#000" stroke-width="0.5""##,
        );
        let hi = r#"stroke-opacity="0.14""#;
        stroke_path(s, "M0.8 105.4 H83.8 V0.8", "#fff", 0.5, hi);
        rect(s, 3.7, 3.2, 77.0, 77.0, 0.8, "#000", "");
        line(s, 4.8, 85.2, 79.8, 85.2, "#fff", 0.4, r#"opacity="0.12""#);
    }));
    let (_, _, side) = MOD_PICTURE;
    out.push(Part::new("mod_view_glass", side, side, |s| {
        rect(s, 0.0, 0.0, side, side, 0.0, "url(#gScreen)", "");
    }));
}

// ---------------------------------------------------------------- the 909

pub const NAMES_909: [&str; 12] = [
    "AC", "BD", "SD", "LT", "MT", "HT", "RS", "CP", "CH", "OH", "CC", "RC",
];
const INK_909: &str = "#e8e6e0";

// the 909's old ink, kept for text on the pale instrument-name chips
const INK_909_DARK: &str = "#3a3a37";

/// The 909's instrument chips at the top: (x, w, label x) of each instrument's label, y 4.6,
/// h 9.2; RS..RC share a chip two by two.
pub fn chip_909(i: usize) -> (f32, f32, f32) {
    match i {
        0 => (6.4, 18.4, 15.6),
        1..=5 => {
            let x = 26.8 + 42.0 * (i - 1) as f32;
            (x, 39.6, x + 19.8)
        }
        _ => {
            let x = 236.8 + 42.0 * ((i - 6) / 2) as f32;
            if i.is_multiple_of(2) {
                (x, 19.8, x + 10.6)
            } else {
                (x + 19.8, 19.8, x + 29.4)
            }
        }
    }
}

/// The selection LED of each 909 instrument: the AC box's (r 1.1) and the name labels'
/// (r 1.05), their centers.
pub fn led_909(i: usize) -> (f32, f32) {
    match i {
        0 => (10.0, 19.2),
        1..=5 => (28.4 + 42.0 * (i - 1) as f32 + 3.6, 78.3),
        _ => {
            let x = 238.4 + 42.0 * ((i - 6) / 2) as f32;
            (
                if i.is_multiple_of(2) {
                    x + 3.6
                } else {
                    x + 32.8
                },
                78.3,
            )
        }
    }
}

/// The 909's knobs: (x, y of the left top, id, label). Labels are centered over them.
pub const KNOBS_909: [(f32, f32, &str, &str); 28] = [
    (9.0, 28.0, "ac_level", ""),
    (30.0, 28.0, "bd_tune", "TUNE"),
    (50.0, 28.0, "bd_level", "LEVEL"),
    (72.0, 28.0, "sd_tune", "TUNE"),
    (92.0, 28.0, "sd_level", "LEVEL"),
    (114.0, 28.0, "lt_tune", "TUNE"),
    (134.0, 28.0, "lt_level", "LEVEL"),
    (156.0, 28.0, "mt_tune", "TUNE"),
    (176.0, 28.0, "mt_level", "LEVEL"),
    (198.0, 28.0, "ht_tune", "TUNE"),
    (218.0, 28.0, "ht_level", "LEVEL"),
    (240.0, 28.0, "rs_level", "LEVEL"),
    (260.0, 28.0, "cp_level", "LEVEL"),
    (302.0, 28.0, "hh_level", "LEVEL"),
    (324.0, 28.0, "cc_level", "LEVEL"),
    (344.0, 28.0, "rc_level", "LEVEL"),
    (30.0, 54.0, "bd_attack", "ATT"),
    (50.0, 54.0, "bd_decay", "DEC"),
    (72.0, 54.0, "sd_tone", "TONE"),
    (92.0, 54.0, "sd_snappy", "SNAP"),
    (114.0, 54.0, "lt_decay", "DEC"),
    (156.0, 54.0, "mt_decay", "DEC"),
    (198.0, 54.0, "ht_decay", "DEC"),
    (282.0, 54.0, "ch_decay", "DEC"),
    (302.0, 54.0, "oh_decay", "DEC"),
    (324.0, 54.0, "cc_tune", "TUNE"),
    (344.0, 54.0, "rc_tune", "TUNE"),
    (9.0, 76.0, "flam", ""),
];

fn tr909_bg(out: &mut Vec<Part>) {
    // the face and its FLIP face (the ORB-338X fork's): the same industrial
    // panel, the FLIP one with the KIT, PAN and FX labels instead of the knobs'
    for (name, flip) in [("bg_tr909", false), ("bg_tr909_flip", true)] {
        out.push(Part::new(name, 518.0, 115.0, move |s| {
            bg_909_face(s, flip);
        }));
    }
}

/// The 909's industrial face (the ORB-338X 808/909 clone), redrawn at 518 px
/// (never stretched); `flip`: the FLIP face's labels (KIT, PAN, FX) instead of
/// the knobs' (TUNE/LEVEL, ATT/DEC/TONE/SNAP).
fn bg_909_face(s: &mut Svg, flip: bool) {
    {
        // the approved industrial panel background (the ORB-338X 808/909 clone),
        // redrawn at 518 px (never stretched): gunmetal, its sheen and the fine
        // dark mesh over the whole face, with rivets and the perforated grille
        // at the right end
        rect(s, 0.0, 0.0, 518.0, 115.0, 0.0, SEAM, "");
        rect(s, 1.0, 1.0, 516.0, 113.0, 2.0, "url(#m909)", "");
        let mesh = s.uid("mesh909");
        s.raw(&format!(
            r##"<defs><pattern id="{mesh}" width="7" height="7" patternUnits="userSpaceOnUse"><circle cx="1.8" cy="1.8" r="1.4" fill="#000000" fill-opacity="0.45"/></pattern></defs><rect x="1" y="1" width="516" height="113" rx="2" fill="url(#{mesh})"/>"##
        ));
        rect(s, 1.0, 1.0, 516.0, 113.0, 2.0, "url(#sheen909)", "");
        for (sx, sy) in [
            (8.0, 8.0),
            (259.0, 8.0),
            (510.0, 8.0),
            (8.0, 107.0),
            (259.0, 107.0),
            (510.0, 107.0),
        ] {
            circle(s, sx, sy, 2.2, "#3a3c40", "");
        }
        // the grille, flush right like the approved background's (335 of 366)
        let grille = s.uid("meshB909");
        s.raw(&format!(
            r##"<defs><pattern id="{grille}" width="10" height="10" patternUnits="userSpaceOnUse"><circle cx="2.5" cy="2.5" r="1.9" fill="#000000" fill-opacity="0.55"/><circle cx="3.2" cy="3.2" r="0.6" fill="#ffffff" fill-opacity="0.15"/></pattern></defs><rect x="487" y="28" width="28" height="40" rx="1" fill="#1b1d1f"/><rect x="487" y="28" width="28" height="40" rx="1" fill="url(#{grille})"/><rect x="487" y="28" width="28" height="40" rx="1" fill="none" stroke="#3a3d41" stroke-width="0.8"/>"##
        ));
        // the instrument chips, unlit (the app lays the selected one's lit label over it)
        let chip = |s: &mut Svg, x: f32, w: f32, labels: &[(f32, &str)]| {
            rect(s, x, 4.6, w, 9.2, 0.6, "url(#g909hdr)", &sk("#1e1e1e", 0.3));
            rect(
                s,
                x + 0.4,
                4.9,
                w - 0.8,
                0.5,
                0.0,
                "#fff",
                r#"opacity="0.25""#,
            );
            for &(lx, lab) in labels {
                text(s, lx, 12.3, lab, 8.2, St::plain("#f0732a").ls(0.5), "");
            }
        };
        chip(s, 6.4, 18.4, &[(15.6, if flip { "KIT" } else { "AC" })]);
        for k in 0..5 {
            chip(
                s,
                26.8 + 42.0 * k as f32,
                39.6,
                &[(46.6 + 42.0 * k as f32, NAMES_909[k + 1])],
            );
        }
        for k in 0..3 {
            let x = 236.8 + 42.0 * k as f32;
            chip(
                s,
                x,
                39.6,
                &[
                    (x + 10.6, NAMES_909[6 + 2 * k]),
                    (x + 29.4, NAMES_909[7 + 2 * k]),
                ],
            );
        }
        let mut xs = vec![4.6, 25.8];
        xs.extend((0..8).map(|k| 67.8 + 42.0 * k as f32));
        for x in xs {
            let y1 = if x > 26.0 { 67.0 } else { 61.0 };
            line(s, x, 15.5, x, y1, "#777772", 0.5, "");
            line(
                s,
                x + 0.5,
                15.5,
                x + 0.5,
                y1,
                "#fff",
                0.4,
                r#"opacity="0.9""#,
            );
        }
        // the knob labels in the approved background's light ink (the face is
        // gunmetal now), at the ORB's small size: the mute/solo LEDs sit right
        // above them, and only the ORB's 2.8 cap clears the LEDs. The FLIP face
        // (the ORB-338X fork's) labels PAN over each sound's group and FX over
        // the lamps' rows instead.
        let lab = St::plain("#d7d9dc").ls(0.1);
        if flip {
            for x in FLIP_X_909 {
                text(s, x, 26.2, "PAN", 3.8, lab, "");
                text(s, x, 39.2, "FX", 3.8, lab, "");
            }
        } else {
            for (x, y, _, name) in KNOBS_909 {
                if !name.is_empty() {
                    let ly = if y < 50.0 { 26.2 } else { 53.2 };
                    text(s, x + 6.0, ly, name, 3.8, lab, "");
                }
            }
        }
        // FLIP's label, over its button (the ORB's place, under the lower knobs)
        text(s, 15.0, 53.2, "FLIP", 3.8, lab, "");
        // the AC box, its selection LED unlit: between the AC chip and the AC
        // knob now, so FLIP fits at the ORB's place below the knobs
        rect(
            s,
            6.2,
            15.0,
            17.6,
            8.4,
            1.0,
            "none",
            r##"stroke="#55554f" stroke-width="0.5""##,
        );
        led_round(s, 10.0, 19.2, 1.1, "R", false);
        text(s, 17.0, 21.2, "AC", 5.0, lab, "");
        // the flam box, below FLIP now
        rect(
            s,
            4.6,
            70.0,
            20.6,
            42.8,
            1.0,
            "none",
            r##"stroke="#77776f" stroke-width="0.5""##,
        );
        text(s, 15.0, 74.5, "FLAM", 3.8, lab, "");
        // the name labels, their selection LEDs unlit
        let names = ["BASS DRUM", "SNARE DRUM", "LOW TOM", "MID TOM", "HI TOM"];
        let cell = r##"stroke="#4c4c47" stroke-width="0.5""##;
        for (k, full) in names.into_iter().enumerate() {
            let x = 28.4 + 42.0 * k as f32;
            rect(s, x, 74.4, 36.4, 7.8, 1.2, "#f6f5f1", cell);
            led_round(s, x + 3.6, 78.3, 1.05, "R", false);
            text(s, x + 20.6, 79.8, full, 3.9, St::plain(INK_909_DARK), "");
        }
        for k in 0..3 {
            let x = 238.4 + 42.0 * k as f32;
            rect(s, x, 74.4, 36.4, 7.8, 1.2, "#f6f5f1", cell);
            led_round(s, x + 3.6, 78.3, 1.05, "R", false);
            led_round(s, x + 32.8, 78.3, 1.05, "R", false);
            let dark = St::plain(INK_909_DARK);
            text(s, x + 11.6, 80.0, NAMES_909[6 + 2 * k], 4.6, dark, "");
            text(s, x + 24.8, 80.0, NAMES_909[7 + 2 * k], 4.6, dark, "");
        }
        // the dark strip under the step keys with their numbers
        rect(s, 26.6, 103.6, 337.0, 7.6, 0.6, "url(#g909hdr)", "");
        for i in 0..16 {
            let x = 29.0 + 21.0 * i as f32;
            let st = St::plain("#f1f1ee");
            text(s, x + 8.2, 109.25, &(i + 1).to_string(), 5.2, st, "");
        }
    }
}

/// The centers of the 909's eleven sounds' knob groups (BD..RC): the FLIP face's
/// PAN knobs and FX lamps sit on them, and the MUTE/SOLO pairs too (the layout's
/// `MUTE_X_909` is this list).
pub const FLIP_X_909: [f32; 11] = [
    46.0, 88.0, 130.0, 172.0, 214.0, 246.0, 266.0, 288.0, 308.0, 330.0, 350.0,
];

fn tr909_controls(out: &mut Vec<Part>) {
    // the step keys, 16.4 x 16.8: a silver key with a light bar, unlit or orange, amber or
    // green for the values 1, 2 and 3 — the main hit (2) is amber, a brighter amber than
    // the value 1's orange, so the two still read apart
    for (v, col) in [
        (0, None),
        (1, Some(("#ff9a3a", "O"))),
        (2, Some(("#ffb02e", "Y"))),
        (3, Some(("#49e03c", "G"))),
    ] {
        out.push(Part::with_bleed(
            format!("step909_{v}"),
            16.4,
            16.8,
            3.0,
            |s| {
                rect(
                    s,
                    0.9,
                    1.2,
                    16.2,
                    16.6,
                    1.8,
                    "#000",
                    r#"opacity="0.5" filter="url(#b05)""#,
                );
                rect(s, 0.0, 0.0, 16.4, 16.8, 1.7, "#2c2c2a", "");
                rect(s, 1.0, 1.0, 14.4, 14.8, 1.2, "url(#gSilver)", "");
                rect(s, 2.2, 5.2, 12.0, 9.0, 1.4, "#fff", r#"opacity="0.55""#);
                if let Some((_, h)) = col {
                    s.raw(&format!(
                        r#"<ellipse cx="8.2" cy="3.8" rx="7" ry="4" fill="url(#halo{h})"/>"#
                    ));
                }
                let fill = col.map_or("#6a1d16", |c| c.0);
                rect(
                    s,
                    4.6,
                    2.4,
                    7.2,
                    2.8,
                    0.7,
                    fill,
                    r##"stroke="#2a0a07" stroke-width="0.3""##,
                );
            },
        ));
    }
    // the flam button, 14.8 x 14.8; lit, red with a glow
    for (state, on) in [("off", false), ("on", true)] {
        out.push(Part::with_bleed(
            format!("toggle_flam_{state}"),
            14.8,
            14.8,
            4.0,
            |s| {
                if on {
                    circle(s, 7.4, 7.4, 11.0, "url(#haloR)", "");
                }
                rect(s, 0.0, 0.0, 14.8, 14.8, 1.2, "#3b3b39", "");
                rect(
                    s,
                    1.0,
                    1.0,
                    12.8,
                    12.8,
                    0.8,
                    if on { "url(#gCapLit)" } else { "url(#gSilver)" },
                    "",
                );
                if on {
                    rect(
                        s,
                        3.8,
                        3.8,
                        7.2,
                        7.2,
                        1.0,
                        "#ff3a2a",
                        r#"opacity="0.8" filter="url(#b05)""#,
                    );
                    rect(
                        s,
                        4.6,
                        4.6,
                        5.6,
                        5.6,
                        0.6,
                        "url(#ledR)",
                        r##"stroke="#b3140c" stroke-width="0.3""##,
                    );
                    rect(s, 5.3, 5.2, 4.2, 1.6, 0.4, "#fff", r#"opacity="0.55""#);
                } else {
                    rect(
                        s,
                        4.6,
                        4.6,
                        5.6,
                        5.6,
                        0.6,
                        "#b9bab6",
                        r##"stroke="#8a8b87" stroke-width="0.3""##,
                    );
                }
            },
        ));
    }
    // FLIP (the ORB-338X fork's): the same light key as the flam button, its
    // pill dark, orange when on
    for (state, on) in [("off", false), ("on", true)] {
        out.push(Part::with_bleed(
            format!("flip909_{state}"),
            17.0,
            14.0,
            1.0,
            |s| {
                rect(s, 1.0, 0.5, 15.0, 13.0, 2.5, "#6e6c68", "");
                rect(s, 2.0, 1.5, 13.0, 11.0, 2.0, "#f6f3ea", "");
                let (fill, stroke) = if on {
                    ("#ff8a15", "#000000")
                } else {
                    ("#000000", "#000000")
                };
                let opacity = if on { "" } else { r#"opacity="0.19""# };
                rect(
                    s,
                    5.5,
                    5.0,
                    6.0,
                    3.0,
                    1.5,
                    fill,
                    &format!(
                        r#"stroke="{stroke}" stroke-width="0.6" stroke-opacity="0.25" {opacity}"#
                    ),
                );
            },
        ));
    }
    // each sound's MUTE left of its SOLO (the ORB-338X fork's): round LEDs, the
    // mute green while the sound plays, the solo amber while soloed
    for (kind, hue) in [("mute", "G"), ("solo", "Y")] {
        for (state, on) in [("off", false), ("on", true)] {
            out.push(Part::with_bleed(
                format!("drum909{kind}_{state}"),
                9.0,
                9.0,
                2.0,
                |s| led_round(s, 4.5, 4.5, 2.0, hue, on),
            ));
        }
    }
    // the FLIP face's effects lamps (the ORB-338X fork's): a dark pill with an
    // orange LED, lit while the sound takes that slot's effect
    for (state, on) in [("off", false), ("on", true)] {
        out.push(Part::with_bleed(
            format!("flip909lamp_{state}"),
            24.0,
            7.0,
            1.0,
            |s| {
                rect(
                    s,
                    0.5,
                    0.5,
                    23.0,
                    6.0,
                    3.0,
                    "#141517",
                    r##"stroke="#3a3d41" stroke-width="0.6""##,
                );
                led_round(s, 12.0, 3.5, 2.0, "O", on);
            },
        ));
    }
    // the selected instrument: its chip's label lit (a patch of the chip under it) and its LED
    for (i, name) in NAMES_909.into_iter().enumerate() {
        let (x, w, lx) = chip_909(i);
        out.push(Part::with_bleed(
            format!("sel909_{name}"),
            w,
            9.2,
            3.0,
            |s| {
                rect(s, 0.15, 0.15, w - 0.3, 8.9, 0.45, "url(#g909hdr)", "");
                rect(s, 0.4, 0.3, w - 0.8, 0.5, 0.0, "#fff", r#"opacity="0.25""#);
                let st = St::plain("#ff9a3c").ls(0.5);
                text(
                    s,
                    lx - x,
                    7.7,
                    name,
                    8.2,
                    st,
                    r#"filter="url(#b1)" opacity="0.9""#,
                );
                text(s, lx - x, 7.7, name, 8.2, st.fill("#ffb061"), "");
            },
        ));
    }
    for (name, r) in [("led909_on", 1.05), ("led909ac_on", 1.1)] {
        out.push(Part::with_bleed(name, 5.0, 5.0, 2.0, |s| {
            led_round(s, 2.5, 2.5, r, "R", true)
        }));
    }
    // a sounding instrument in the plugin's note mode (task-202): the LED green, with a wider
    // halo and a white core (brightness and glow, not hue alone, set it apart from the red)
    for (name, r) in [("led909_lit", 1.05), ("led909ac_lit", 1.1)] {
        out.push(Part::with_bleed(name, 5.0, 5.0, 4.0, |s| {
            circle(s, 2.5, 2.5, r * 3.8, "url(#haloG)", "");
            led_round(s, 2.5, 2.5, r, "G", true);
            circle(s, 2.5, 2.5, r * 0.6, "#fff", r#"opacity="0.9""#);
        }));
    }
}

// ---------------------------------------------------------------- the mixer and the master

fn ondamoler_bg(out: &mut Vec<Part>) {
    // the machines' plate (358 x 115, the tr909's grid), under the TR-909: centered
    // between the row's own delay plate at the left bay and the mixer5 strip at the
    // mixers' x; the PCF plate draws at the effects' x (the compose order puts
    // bg_ondamoler before bg_mixer_5)
    out.push(Part::new("bg_ondamoler", 358.0, 115.0, |s| {
        rect(s, 0.0, 0.0, 358.0, 115.0, 0.0, SEAM, "");
        rect(s, 0.5, 0.5, 357.0, 114.0, 1.4, "url(#g909)", "");
        grain(s, (0.0, 0.0, 358.0, 115.0), 98.0, 625.0, &GRAIN_909);
        stroke_path(s, "M1 114 V1 H357", "#fff", 0.8, r#"opacity="0.95""#);
        stroke_path(s, "M357.2 1.4 V114.2 H1.4", "#000", 0.7, r#"opacity="0.4""#);
        let frame = format!(r#"{} opacity="0.7""#, sk("#8f8f8a", 0.4));
        rect(s, 2.4, 2.4, 353.2, 110.2, 1.0, "none", &frame);
        // the name plate, the 909's chip language
        header(s, 6.4, 2.6, 64.0, 9.2, "g909hdr", "3-M4T1C", 38.4, 7.2, 0.5);
        // the lanes: the pads' numbers, in the 909's key ink, over the silver bar
        for i in 0..8 {
            let x = 64.0 + 18.0 * i as f32;
            text(
                s,
                x + 8.2,
                12.9,
                &(i + 1).to_string(),
                5.2,
                St::plain("#3a3a38"),
                "",
            );
        }
        // the load pill's label, at its right
        text(s, 228.0, 11.4, "LOAD", 4.6, St::plain(INK_909).ls(0.1), "");
        // the bars counter's LCD and its arrows, the red displays' dark frame (the
        // transport's pattern)
        display_frame(s, 296.0, 3.0, 19.0, 16.0);
        arrows_frame(s, 316.0, 2.0);
        // the wave screen: a dark inset with the 909's screen bezel and its green center,
        // at the plate's left, the mode and chop stacks beside it
        rect(
            s,
            6.0,
            20.0,
            148.0,
            54.0,
            1.0,
            "#14181b",
            &sk("#1e1e1e", 0.6),
        );
        rect(
            s,
            6.8,
            20.8,
            146.4,
            52.4,
            0.8,
            "none",
            r##"stroke="#777772" stroke-width="0.4" opacity="0.7""##,
        );
        rect(s, 9.0, 30.0, 142.0, 41.0, 0.6, "#0b0b0b", "");
        rect(
            s,
            9.0,
            50.4,
            142.0,
            0.5,
            0.0,
            "#49e03c",
            r#"opacity="0.55""#,
        );
        text(
            s,
            16.0,
            27.4,
            "3-M4T1C",
            3.6,
            St::plain("#777772").ls(0.3),
            "",
        );
        // the mode and chop stacks, beside the wave screen
        let lab = St::plain(INK_909).ls(0.1);
        text(
            s,
            162.0,
            24.5,
            "MODE",
            4.6,
            St::plain("#f0732a").ls(0.5),
            "",
        );
        for (name, y) in [
            ("ONE SHOT", 33.2),
            ("AUTO CUT", 45.7),
            ("GATE", 58.2),
            ("LOOP", 70.7),
        ] {
            text(s, 197.5, y, name, 4.6, lab, "");
        }
        text(
            s,
            252.0,
            24.5,
            "CHOP",
            4.6,
            St::plain("#f0732a").ls(0.5),
            "",
        );
        for (name, y) in [("8", 33.2), ("16", 45.7), ("32", 58.2), ("64", 70.7)] {
            text(s, 287.5, y, name, 4.6, lab, "");
        }
        // the knob labels, in the 909's label row (the knobs sit at the grid under them)
        for (name, x) in [
            ("LEVEL", 6.0),
            ("PAN", 28.0),
            ("PITCH", 50.0),
            ("ATTK", 72.0),
            ("RLSE", 94.0),
            ("GATE", 116.0),
            ("BPM", 138.0),
            ("BEAT", 160.0),
        ] {
            text(s, x + 6.0, 78.5, name, 4.2, lab, "");
        }
        // reverse and warp, at the knob row's right
        text(s, 212.5, 89.0, "REV", 3.4, lab, "");
        text(s, 246.5, 89.0, "WARP", 3.4, lab, "");
        // the step keys' numbers, in the 909's key ink, over each key's light bar
        for i in 0..16 {
            let x = 6.0 + 18.6 * i as f32;
            text(
                s,
                x + 7.5,
                107.4,
                &(i + 1).to_string(),
                5.2,
                St::plain("#3a3a38"),
                "",
            );
        }
    }));
}

fn mixer_bg(out: &mut Vec<Part>) {
    for c in 0..5 {
        if c < 4 {
            // the top strip's channel, 44 x 115: mute and meter on top, the pan and
            // delay knobs, the level fader and the three routing keys down the right
            // side; the keys' labels sit in the gaps below their keys, the knobs'
            // titles in the gap above the fader. The channel's name sits at the
            // plate's foot: the header bar holds only the mute lamp and the meter
            // (the "CHn" title does not fit between them in 44 px)
            out.push(Part::new(format!("bg_mixer_{}", c + 1), 44.0, 115.0, |s| {
                fx_plate(s, 44.0, 115.0, 86.0 + 44.0 * c as f32, 50.0);
                header(s, 2.0, 4.0, 40.0, 13.0, "gHdrMix", "", 22.0, 8.4, 0.5);
                let l = St::label();
                stext(s, 11.0, 48.5, "PAN", 5.2, l);
                stext(s, 33.0, 48.5, "DLY", 5.2, l);
                stext(s, 31.0, 66.5, "DIST", 5.2, l);
                stext(s, 31.0, 84.5, "PCF", 5.2, l);
                stext(s, 31.0, 102.5, "COMP", 5.2, l);
                stext(s, 22.0, 112.0, &format!("CH{}", c + 1), 6.2, l);
            }));
            continue;
        }
        // the sampler's channel stays in its row at the mixers' x, 70 px wide as before
        let oy = 625.0;
        out.push(Part::new(format!("bg_mixer_{}", c + 1), 70.0, 115.0, |s| {
            gray_plate(s, 70.0, 115.0, 456.0, oy);
            header(s, 3.0, 4.0, 64.0, 14.0, "gHdrMix", "MIX", 35.0, 9.2, 1.2);
            knob_scale(s, 10.0, 25.0, "L", "R", "PAN");
            for (i, name) in ["DIST", "PCF", "COMP"].into_iter().enumerate() {
                let ls = if name == "PCF" { 0.5 } else { 0.2 };
                stext(
                    s,
                    44.3,
                    36.0 + 18.0 * i as f32,
                    name,
                    6.2,
                    St::label().start().ls(ls),
                );
            }
            knob_scale(s, 42.0, 79.0, "0", "10", "DELAY");
        }));
    }
    // the routing keys (DIST, PCF, COMP, the master's COMP), 24 x 11: a key that shows pressed
    // only while the mouse is down on it (the user's choice; it never stays down) and a yellow
    // lamp at its right that shows the state
    for (state, on) in [("off", false), ("on", true)] {
        for (suffix, pressed) in [("", false), ("_pressed", true)] {
            out.push(Part::with_bleed(
                format!("mixsw_{state}{suffix}"),
                24.0,
                11.0,
                3.0,
                |s| {
                    pill(s, 0.5, 1.2, 15.5, 8.6, pressed, Some(1.6));
                    led_round(s, 20.3, 5.6, 1.9, "Y", on);
                },
            ));
        }
    }
    // the header meters (mixer and effects), 14 x 14, 0..4 segments lit
    for level in 0..=4 {
        out.push(Part::with_bleed(
            format!("meter_14x14_{level}"),
            14.0,
            14.0,
            1.5,
            |s| meter4(s, 0.0, 0.0, 14.0, 14.0, level),
        ));
    }
}

/// The ORB-338X 303 rows' MIX column (the mixer's strip at each row's right end,
/// 70 x 115): its background, the channel's activity/solo LEDs, the header meter,
/// the effects slots' labels and the COMP key.
/// A MIX column's face, shared by the 303's (`bg_mix303`) and the 808's and
/// 909's (`bg_mix808`, `bg_mix909`) columns (the ORB-338X 808/909 clone).
fn mix_column_bg(s: &mut Svg) {
    // the ORB mixer's face: dark slate with a sea-green header holding MIX
    rect(s, 0.0, 0.0, 70.0, 115.0, 0.0, SEAM, "");
    rect(s, 1.0, 1.0, 68.0, 113.0, 3.0, "#3b4656", "");
    rect(s, 2.0, 2.0, 66.0, 18.0, 2.0, "#3b8a8f", "");
    text(s, 43.0, 13.2, "MIX", 6.0, St::plain("#fbfbf8"), "");
    text(s, 19.0, 54.0, "PAN", 4.1, St::plain("#9aa7b8"), "");
    // the EQ's labels, left of its HI, MID and LO knobs
    for (i, name) in ["HI", "MID", "LO"].into_iter().enumerate() {
        text(
            s,
            50.0,
            43.9 + 22.0 * i as f32,
            name,
            4.1,
            St::plain("#9aa7b8").end(),
            "",
        );
    }
}

fn mix303_parts(out: &mut Vec<Part>) {
    for name in ["bg_mix303", "bg_mix808", "bg_mix909"] {
        out.push(Part::new(name, 70.0, 115.0, mix_column_bg));
    }
    // the channel's activity LED (green while the channel sounds; a click mutes it)
    // and its SOLO LED (amber)
    for (state, on) in [("off", false), ("on", true)] {
        out.push(Part::new(format!("power_14x14_{state}"), 14.0, 14.0, |s| {
            led_round(s, 7.0, 7.0, 2.6, "G", on);
        }));
        out.push(Part::new(format!("solo_14x14_{state}"), 14.0, 14.0, |s| {
            led_round(s, 7.0, 7.0, 2.6, "Y", on);
        }));
    }
    // the channels' header meter: 8 x 12, 10 bare segments, 11 states
    for level in 0..=10 {
        out.push(Part::new(format!("meter_8x12_{level}"), 8.0, 12.0, |s| {
            let seg_h = 1.2;
            for i in 0..10 {
                let y = 12.0 - (i as f32 + 1.0) * seg_h;
                let color = match i {
                    0..=5 => "#53d86a",
                    6..=7 => "#ffb000",
                    _ => "#e2413b",
                };
                let on = i < level;
                s.rect(
                    0.0,
                    y + 0.25,
                    8.0,
                    seg_h - 0.5,
                    0.3,
                    if on { color } else { "#00000040" },
                );
            }
        }));
    }
    // the effects slots' labels, 20 x 4
    for (kind, label_) in [
        ("delay", "DELAY"),
        ("dist", "DIST"),
        ("pcf", "PCF"),
        ("comp", "COMP"),
        ("rvrb", "RVRB"),
        ("cho", "CHO"),
        ("fla", "FLA"),
        ("pha", "PHA"),
    ] {
        out.push(Part::new(format!("mixlbl_{kind}"), 20.0, 4.0, |s| {
            text(s, 10.0, 3.5, label_, 4.1, St::plain("#9aa7b8"), "");
        }));
    }
    // the C key under LO: opens the channel's COMP face, its letter green while the
    // channel's compressor is on
    for (state, color) in [("off", "#9aa7b8"), ("on", "#53d86a")] {
        out.push(Part::new(format!("mixc_{state}"), 10.0, 12.0, |s| {
            s.rect(0.0, 0.0, 10.0, 12.0, 2.0, "#2a323d");
            s.rect(0.6, 0.6, 8.8, 10.6, 2.0, "#4b5767");
            text(s, 5.0, 8.5, "C", 5.5, St::plain(color), "");
        }));
    }
}

fn master_bg(out: &mut Vec<Part>) {
    // the top strip's master, 66 x 115: the two meters flank the fader, the comp radio
    // below them; the old plate's side scales (Clip/-6/-12/-24/-36) do not fit in 66 px
    out.push(Part::new("bg_master", 66.0, 115.0, |s| {
        fx_plate(s, 66.0, 115.0, 16.0, 50.0);
        header_tinted(
            s,
            3.0,
            4.0,
            60.0,
            14.0,
            "gHdrMaster",
            "MASTER",
            33.0,
            9.0,
            0.6,
            "#ff9a3a",
        );
        for x in [5.0, 46.0] {
            rect(s, x + 4.2, 26.4, 6.6, 51.2, 0.8, "#0d0f10", "");
        }
        stext(s, 33.0, 89.0, "COMP", 6.2, St::label());
    }));
    // the master's two meters: 10 segments in a 15 x 56 column, 11 states
    for level in 0..=10 {
        out.push(Part::with_bleed(
            format!("meter_15x56_{level}"),
            15.0,
            56.0,
            1.5,
            |s| {
                for i in 0..10 {
                    let on = 9 - i < level;
                    let (lit, dark) = match i {
                        0..=1 => ("#ff3b2c", "#4a1310"),
                        2..=3 => ("#ffc42e", "#4a3a10"),
                        _ => ("#43e03a", "#143f1a"),
                    };
                    let y = 3.6 + 5.0 * i as f32;
                    if on {
                        rect(
                            s,
                            3.6,
                            y - 0.7,
                            7.8,
                            4.4,
                            1.0,
                            lit,
                            r#"opacity="0.45" filter="url(#b05)""#,
                        );
                    }
                    rect(s, 5.2, y, 4.6, 2.8, 0.4, if on { lit } else { dark }, "");
                }
            },
        ));
    }
}

// ---------------------------------------------------------------- the effects

fn fx_header(s: &mut Svg, title: &str, y: f32, ls: f32, w: f32) {
    header_tinted(
        s,
        3.0,
        y,
        w,
        15.0,
        "gHdrFxDark",
        title,
        3.0 + w / 2.0,
        9.2,
        ls,
        "#ff9a3a",
    );
}

fn fx_bg(out: &mut Vec<Part>) {
    // the top strip's effects: same width (82) and same locals as the old column, only
    // the origins move to the strip and the backgrounds grow to the band's 115 px
    out.push(Part::new("bg_pcf", 82.0, 115.0, |s| {
        fx_plate(s, 82.0, 115.0, 266.0, 50.0);
        fx_header(s, "PCF", 2.5, 3.2, 76.0);
        display_frame(s, 10.0, 23.0, 18.0, 16.0);
        arrows_frame(s, 29.0, 22.0);
        let l = St::label();
        stext(s, 61.0, 28.2, "BP", 5.8, l.start());
        stext(s, 61.0, 37.6, "LP", 5.8, l.start());
        stext(s, 24.5, 46.8, "PATTERN", 6.0, l);
        stext(s, 63.0, 46.8, "MODE", 6.0, l);
        // (the fader captions are `fg_pcf`)
    }));
    out.push(Part::new("bg_delay", 82.0, 115.0, |s| {
        fx_plate(s, 82.0, 115.0, 352.0, 50.0);
        fx_header(s, "DELAY", 3.0, 0.4, 76.0);
        display_frame(s, 9.0, 23.0, 19.0, 16.0);
        arrows_frame(s, 29.0, 22.0);
        // the triplet sign and a note
        s.raw(concat!(
            r##"<path d="M60.6 26.6 Q61.4 23.6 64.2 23.4 M68.6 23.4 Q71.4 23.6 72.2 26.6" "##,
            r##"fill="none" stroke="#edf1f3" stroke-width="0.6" stroke-linecap="round"/>"##
        ));
        stext(s, 66.4, 26.4, "3", 5.6, St::label().ls(0.0));
        note_icon(s, 66.0, 39.2, 0.62, "#edf1f3");
        stext(s, 18.5, 46.6, "STEPS", 6.0, St::label());
        knob_scale(s, 12.0, 58.0, "L", "R", "PAN");
        knob_scale(s, 53.0, 58.0, "0", "10", "F.BACK");
    }));
    out.push(Part::new("bg_dist", 82.0, 115.0, |s| {
        fx_plate(s, 82.0, 115.0, 438.0, 50.0);
        fx_header(s, "DIST", 3.0, 0.6, 76.0);
        // the knobs rise to center them in the 115 px band (they were at y 28 in the
        // 65 px plate); their titles rise with them
        knob_scale(s, 12.0, 48.0, "0", "10", "AMOUNT");
        knob_scale(s, 53.0, 48.0, "0", "10", "SHAPE");
    }));
    out.push(Part::new("bg_comp", 82.0, 115.0, |s| {
        fx_plate(s, 82.0, 115.0, 524.0, 50.0);
        fx_header(s, "COMP", 3.0, 0.8, 76.0);
        for (i, t) in ["-40", "-20", "0", "+20", "+40"].into_iter().enumerate() {
            stext(s, 11.5 + 14.0 * i as f32, 41.4, t, 5.2, St::label().ls(0.0));
        }
        knob_scale(s, 12.0, 57.0, "0", "10", "RATIO");
        knob_scale(s, 53.0, 57.0, "0", "10", "THRES");
    }));
    // the 3-M4T1C row's own FX: faithful copies of the originals — the PCF full height
    // with its faders (its captions are the second `fg_pcf`), the delay 70 wide like the
    // pattern sections, with the triplet glyph shifted left to fit
    out.push(Part::new("bg_s3m_pcf", 82.0, 111.0, |s| {
        fx_plate(s, 82.0, 111.0, 526.0, 625.0);
        fx_header(s, "S·PCF", 2.5, 3.2, 76.0);
        display_frame(s, 10.0, 23.0, 18.0, 16.0);
        arrows_frame(s, 29.0, 22.0);
        let l = St::label();
        stext(s, 61.0, 28.2, "BP", 5.8, l.start());
        stext(s, 61.0, 37.6, "LP", 5.8, l.start());
        stext(s, 24.5, 46.8, "PATTERN", 6.0, l);
        stext(s, 63.0, 46.8, "MODE", 6.0, l);
        // (the fader captions are `fg_pcf`)
    }));
    out.push(Part::new("bg_s3m_delay", 70.0, 115.0, |s| {
        fx_plate(s, 70.0, 115.0, 16.0, 625.0);
        fx_header(s, "S·DLY", 2.5, 3.2, 64.0);
        display_frame(s, 9.0, 23.0, 19.0, 16.0);
        arrows_frame(s, 29.0, 22.0);
        // the triplet sign and a note, shifted 4.6 px left of the master's
        s.raw(concat!(
            r##"<path d="M56.0 26.6 Q56.8 23.6 59.6 23.4 M64.0 23.4 Q66.8 23.6 67.6 26.6" "##,
            r##"fill="none" stroke="#edf1f3" stroke-width="0.6" stroke-linecap="round"/>"##
        ));
        stext(s, 61.8, 26.4, "3", 5.6, St::label().ls(0.0));
        note_icon(s, 61.4, 39.2, 0.62, "#edf1f3");
        stext(s, 18.5, 46.6, "STEPS", 6.0, St::label());
        knob_scale(s, 6.0, 78.0, "L", "R", "PAN");
        knob_scale(s, 38.0, 78.0, "0", "10", "F.BCK");
    }));
    // the PCF's BP / LP and the delay's triplet / sixteenth switch, 9 x 18
    for pos in 0..2 {
        out.push(Part::with_bleed(
            format!("switch_fx_{pos}"),
            9.0,
            18.0,
            0.5,
            |s| slide_v(s, 0.0, 0.0, 9.0, 18.0, pos),
        ));
    }
    // the compressor's nine gain-reduction LEDs, 7 x 7 around the lamp: in the color of their
    // place (`GR_COLORS`), lit or unlit
    for (name, c, on) in [
        ("gr_led_green", "G", true),
        ("gr_led_amber", "Y", true),
        ("gr_led_red", "R", true),
        ("gr_led_off_g", "G", false),
        ("gr_led_off_y", "Y", false),
        ("gr_led_off_r", "R", false),
    ] {
        out.push(Part::with_bleed(name, 7.0, 7.0, 2.0, |s| {
            led_round(s, 3.5, 3.5, 1.9, c, on)
        }));
    }
}

/// The color of each gain-reduction LED by its place, left to right, lit or not: three green,
/// three amber, three red; the app lights a bar from the left (decision task-251,
/// docs/ui_spec.md section 16).
pub const GR_COLORS: [&str; 9] = ["g", "g", "g", "y", "y", "y", "r", "r", "r"];

// ---------------------------------------------------------------- seven-segment digits

const SEG: [(char, &str); 11] = [
    ('0', "abcdef"),
    ('1', "bc"),
    ('2', "abged"),
    ('3', "abgcd"),
    ('4', "fgbc"),
    ('5', "afgcd"),
    ('6', "afgedc"),
    ('7', "abc"),
    ('8', "abcdefg"),
    ('9', "abcdfg"),
    (' ', ""),
];

/// The seven segments of a 9 x 16 digit cell at (x, y): (name, path).
fn seg_paths(x: f32, y: f32) -> [(char, String); 7] {
    let (l, r, t, m, b, k) = (x + 1.7, x + 7.3, y + 2.0, y + 8.0, y + 14.0, 0.85);
    let hz = |yy: f32| {
        format!(
            "M{} {} L{} {} H{} L{} {} L{} {} H{} Z",
            n(l + 0.5),
            n(yy),
            n(l + 1.3),
            n(yy - k),
            n(r - 1.3),
            n(r - 0.5),
            n(yy),
            n(r - 1.3),
            n(yy + k),
            n(l + 1.3)
        )
    };
    let vt = |xx: f32, y0: f32, y1: f32| {
        format!(
            "M{} {} L{} {} V{} L{} {} L{} {} V{} Z",
            n(xx),
            n(y0 + 0.5),
            n(xx + k),
            n(y0 + 1.3),
            n(y1 - 1.3),
            n(xx),
            n(y1 - 0.5),
            n(xx - k),
            n(y1 - 1.3),
            n(y0 + 1.3)
        )
    };
    [
        ('a', hz(t)),
        ('g', hz(m)),
        ('d', hz(b)),
        ('f', vt(l, t, m)),
        ('b', vt(r, t, m)),
        ('e', vt(l, m, b)),
        ('c', vt(r, m, b)),
    ]
}

/// The 11 frames of a seven-segment digit, 9 x 16: 0..9 and blank. The unlit segments stay
/// faintly visible (a blank is the disabled display); the lit ones glow. The cell is skewed 5
/// degrees about its middle row and carries the glass's sheen.
fn digits(out: &mut Vec<Part>) {
    for (c, lit) in SEG {
        let name = if c == ' ' {
            "seg_blank".to_string()
        } else {
            format!("seg_{c}")
        };
        out.push(Part::with_bleed(name, 9.0, 16.0, 2.0, |s| {
            let (mut off, mut on) = (Vec::new(), Vec::new());
            for (k, d) in seg_paths(0.0, 0.0) {
                if lit.contains(k) {
                    on.push(d);
                } else {
                    off.push(d);
                }
            }
            s.g("translate(4.5 8) skewX(-5) translate(-4.5 -8)", "");
            s.raw(&format!(
                r##"<path d="{}" fill="#4a2f0c"/>"##,
                off.join(" ")
            ));
            if !on.is_empty() {
                let d = on.join(" ");
                s.raw(&format!(
                    r##"<path d="{d}" fill="#ff8a1c" filter="url(#b05)" opacity="0.7"/>"##
                ));
                s.raw(&format!(r##"<path d="{d}" fill="#ffb02e"/>"##));
            }
            s.end_g();
            rect(s, 0.0, 0.0, 9.0, 7.2, 0.0, "#fff", r#"opacity="0.05""#);
        }));
    }
}

/// The four colors of the 808's steps, which the app icon reuses (task-115).
const STEP_COLORS: [&str; 4] = [pal::RED, pal::ORANGE, pal::YELLOW, pal::WHITE];

/// The app icon (task-115, unchanged by task-179): the 303's saw running into a square wave in
/// orange over four step keys in the 808's colors, on a slate tile; 64 x 64 with the tile
/// inset like a macOS icon's.
fn app_icon(out: &mut Vec<Part>) {
    out.push(Part::new("app_icon", 64.0, 64.0, |s| {
        s.rect(6.0, 6.0, 52.0, 52.0, 12.0, pal::SLATE_DARK);
        s.rect(6.0, 6.0, 52.0, 26.0, 12.0, "#ffffff0c");
        s.rect_stroke(6.5, 6.5, 51.0, 51.0, 11.5, "#ffffff1a", 1.0);
        s.path_stroke("M13 33 L24 17 V33 H30 V17 H41 V33 H51", "#00000050", 5.0);
        s.path_stroke("M13 32 L24 16 V32 H30 V16 H41 V32 H51", pal::ORANGE, 4.0);
        for (i, color) in STEP_COLORS.into_iter().enumerate() {
            let x = 12.0 + 10.75 * i as f32;
            s.rect(x, 39.0, 8.5, 9.0, 2.0, "#00000050");
            s.rect(x, 38.0, 8.5, 9.0, 2.0, color);
        }
    }));
}

/// The rack's `+` button (Module 5, Passo 2): an amber plus on the panel's dark
/// background, at the end of the rack; a press opens the Add instrument menu.
/// The plus is the wave's amber (`#f6a25c`); the 303's orange ticks are `#ff7a1c`.
fn rack_add(out: &mut Vec<Part>) {
    out.push(Part::with_bleed("plus", 32.0, 32.0, 1.0, |s| {
        line(
            s,
            16.0,
            9.0,
            16.0,
            23.0,
            "#f6a25c",
            3.0,
            r#" stroke-linecap="round""#,
        );
        line(
            s,
            9.0,
            16.0,
            23.0,
            16.0,
            "#f6a25c",
            3.0,
            r#" stroke-linecap="round""#,
        );
    }));
}

/// A collapsed module's bar (Module 5, Passo 3): a 24 px glossy header bar, the
/// full row wide, with the machine's name — the bar a collapsed row shows instead
/// of its plate. The name starts after the bar's collapse button (x 20..36), so
/// the title sits at x 44. The gradient is the mixer headers' dark one; the
/// title is the headers' near-white. One part per kind: the instance number
/// rides a display next to the name (the art is static, it cannot carry it).
fn fx_label(out: &mut Vec<Part>) {
    // a dedicated rack's label plate (Module 5, Passo 5): 264 px with the rack's
    // name in the effects header and `→ MASTER` below it, centered. The arrow is
    // drawn, not typed (the outline font has no arrow glyph); the plate's
    // top-right stays clear for the rack's number display (`fxindex`, at x 240).
    for (name, title) in [
        ("bg_fx_label_303", "FX — TB-303"),
        ("bg_fx_label_808", "FX — TR-808"),
        ("bg_fx_label_909", "FX — TR-909"),
        ("bg_fx_label_s3m", "FX — 3-M4T1C"),
    ] {
        out.push(Part::new(name, 264.0, 115.0, |s| {
            fx_plate(s, 264.0, 115.0, 16.0, 0.0);
            fx_header(s, title, 3.0, 1.0, 258.0);
            s.raw(r##"<rect x="100" y="88.5" width="12" height="3" fill="#edf1f3"/>"##);
            s.raw(r##"<path d="M112 85 L122 90 L112 95 Z" fill="#edf1f3"/>"##);
            stext(s, 146.0, 93.0, "MASTER", 9.0, St::label());
        }));
    }
}

fn collapse_bar(out: &mut Vec<Part>) {
    for (name, title) in [
        ("bar_303", "TB-303"),
        ("bar_808", "TR-808"),
        ("bar_909", "TR-909"),
        ("bar_s3m", "3-M4T1C"),
    ] {
        out.push(Part::with_bleed(name, 592.0, 24.0, 1.0, |s| {
            header(s, 0.0, 0.0, 592.0, 24.0, "gHdrMix", title, 44.0, 12.0, 1.0);
        }));
    }
    // The bar's expand button: a right-pointing arrow in the plus's amber.
    out.push(Part::with_bleed("collapse_arrow", 16.0, 16.0, 1.0, |s| {
        s.raw(r##"<path d="M5 3 L12 8 L5 13 Z" fill="#f6a25c"/>"##);
    }));
}

pub fn all_parts() -> Vec<Part> {
    let mut v = Vec::new();
    wood(&mut v);
    bg_panel(&mut v);
    transport_bg(&mut v);
    transport_plugin_bg(&mut v);
    logo(&mut v);
    pattern_bg(&mut v);
    tb303_bg(&mut v);
    tr808_bg(&mut v);
    tr909_bg(&mut v);
    ondamoler_bg(&mut v);
    mixer_bg(&mut v);
    mix303_parts(&mut v);
    master_bg(&mut v);
    fx_bg(&mut v);
    knobs(&mut v);
    knob_909s(&mut v);
    fader(&mut v);
    transport_buttons(&mut v);
    rack_add(&mut v);
    collapse_bar(&mut v);
    fx_label(&mut v);
    tb303_controls(&mut v);
    tr808_controls(&mut v);
    tr909_controls(&mut v);
    foregrounds(&mut v);
    digits(&mut v);
    about_plate(&mut v);
    desk_tile(&mut v);
    app_icon(&mut v);
    v
}
