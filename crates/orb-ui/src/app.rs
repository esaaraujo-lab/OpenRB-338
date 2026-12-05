//! The window: draws the panel with the current skin at the displayed size and runs the
//! original's interaction (docs/ui_spec.md section 2) on the [`Panel`] model through the one
//! controller (`controller`, task-266).
//!
//! Rendering follows decision task-040: every part is an `egui::Image` of its SVG, rasterized as
//! egui_extras' SVG loader does it (usvg + resvg) at the displayed size in physical pixels; a
//! scale change gives a new, crisp raster. The panel keeps its aspect ratio (624 x 740: the
//! original's 624 x 510 plus the fork's 3-M4T1C row and the top effects strip); the
//! space around it is the desk of `backdrop` (task-179). On a taller window a skin that
//! stretches grows its rows to fill the height instead of letterboxing (the mobile fit).

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use orb_engine::samples::SampleSet;

use egui::{
    self, Color32, Image, Pos2, Rect, Ui, Vec2, emath::GuiRounding,
    text_selection::LabelSelectionState,
};

use crate::art;
use crate::browser::{Browser, Mode, Poll};
use crate::document::Document;
use crate::keys::KeyMode;
use crate::layout::{PANEL_H, PANEL_W};
use crate::link::Link;
use crate::logo_anim;
use crate::menu::{Cmd, Job, MENU_H, ModEntry, Then};
use crate::model::Panel;
use crate::settings::Settings;
use crate::shortcuts;
use crate::skin::{Frame, Layout, Skin};

/// Where the panel is on screen: the point of the panel's origin and points per panel pixel
/// (per skin unit, for a skin whose units are not the panel's pixels).
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub origin: Pos2,
    pub scale: f32,
}

impl View {
    /// The largest panel-shaped area centered in `avail`, snapped to whole pixels. An empty or
    /// inverted `avail` (a plugin window the host made shorter than the menu bar, task-234)
    /// gets a panel one point wide, so the scale stays positive and finite (`to_panel`
    /// divides by it).
    pub fn fit(avail: Rect, ppp: f32) -> Self {
        Self::fit_size(avail, ppp, Vec2::new(PANEL_W, PANEL_H))
    }

    /// [`View::fit`] for a skin of `size` units: the scale is points per skin unit.
    /// The size is the panel's, or the stretched skin's when the area is taller than
    /// the panel's aspect.
    pub fn fit_size(avail: Rect, ppp: f32, size: Vec2) -> Self {
        let scale = (avail.width() / size.x)
            .min(avail.height() / size.y)
            .max(1.0 / size.x);
        let on_screen = size * scale;
        Self {
            origin: (avail.center() - on_screen / 2.0).round_to_pixels(ppp),
            scale,
        }
    }

    pub fn rect(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_size(
            self.origin + Vec2::new(x, y) * self.scale,
            Vec2::new(w, h) * self.scale,
        )
    }

    /// Screen point to panel pixels.
    pub fn to_panel(&self, p: Pos2) -> Pos2 {
        ((p - self.origin) / self.scale).to_pos2()
    }
}

/// The panel height that fills `area` at the width's scale: the panel keeps its width
/// (Front A scales the page to it) and grows tall instead of letterboxing, so the
/// rows grow to fill the whole height. `size.y` when the area is no taller than the
/// panel's aspect (the width is not the binding side then), and never below it.
pub fn tall_height(area: Vec2, size: Vec2) -> f32 {
    if area.x <= 0.0 || area.y <= 0.0 || size.x <= 0.0 {
        return size.y;
    }
    (area.y * size.x / area.x).max(size.y)
}

/// The top-left corner that centers a block of `size` (a text galley, wrapped lines included)
/// in `r`, horizontally and vertically (the mod name in the 808's mod window).
pub fn centered_in(r: Rect, size: Vec2) -> Pos2 {
    Pos2::new(r.center().x - size.x / 2.0, r.center().y - size.y / 2.0)
}

/// The time between two frames while the engine's side of the panel moves (task-153): 30 per
/// second, enough for the meters and the running lights (a sixteenth at 200 BPM is 75 ms).
pub const METER_FRAME: Duration = Duration::from_millis(33);

/// Where to save a screenshot and quit (`--screenshot`).
pub struct Shot {
    pub path: PathBuf,
    pub frames: u32,
    requested: bool,
}

impl Shot {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            frames: 0,
            requested: false,
        }
    }
}

/// The stretched skin of a frame: the base skin it was stretched from, the height,
/// and the stretched skin. Stretching clones the whole layout, so it runs only when
/// the skin or the height changes.
type TallCached = (Arc<dyn Skin>, f32, Arc<dyn Skin>);

/// The focused skin's cache: its base skin, the row, the focused skin.
type FocusCached = (Arc<dyn Skin>, usize, Arc<dyn Skin>);

pub struct App {
    pub panel: Panel,
    /// The player the panel drives (task-045); without one the model's events pile up in
    /// `Panel::events`.
    pub link: Option<Link>,
    /// The drum samples of the kit "Standard ReBirth" (`rbm::standard::builtin_samples`, the
    /// embedded standard mod's; None: silent drum machines). A mod's samples are laid over the
    /// built-in kit.
    pub samples: Option<Arc<SampleSet>>,
    /// The folders of the file browser (task-046).
    pub settings: Settings,
    /// The open file browser, if any (`open_browser`).
    browser: Option<Browser>,
    /// The open song: its file, its mod, whether it has unsaved changes (task-047).
    pub doc: Document,
    /// The open song's modular rack (Fase 0 / T9.1): the module list from its `RACK`
    /// chunk, empty for the fixed rack. The settings box carries it to the engine; the
    /// save writes it back through [`crate::document::compose`].
    pub modules: Vec<orb_engine::rack::ModuleSpec>,
    /// The 303 whose GENERATE menu is open (the ORB-338X clone's RNDM button).
    /// None: no menu open.
    pub generate_open: Option<usize>,
    /// The rack the runtime skin was last built for (Module 5, Passo 1): when it
    /// differs from `modules`, the next frame rebuilds the skin.
    #[cfg(feature = "rack-modular")]
    rack_layout: Vec<orb_engine::rack::ModuleSpec>,
    /// The module bands of the last built runtime skin (Module 5, Passo 2): the
    /// rack menu's hit areas, in rack order. Empty in the classic skin (no bands)
    /// and with no modules.
    #[cfg(feature = "rack-modular")]
    pub(crate) rack_bands: Vec<crate::rack_layout::Band>,
    /// The next module id to hand out (Module 5, Passo 2): one past the highest
    /// id in the rack, so a removed module's id is never reused in the session.
    #[cfg(feature = "rack-modular")]
    next_module_id: u32,
    /// The target of the rack menu open now (Module 5, Passo 2): which fixed row
    /// the background was right-clicked on, or the rack itself.
    #[cfg(feature = "rack-modular")]
    pub(crate) rack_menu_target: crate::rack_menu::MenuTarget,
    /// The module a browser opened for Load mod/kit is choosing for (Module 5,
    /// Passo 2): None is the song's own kit (`use_kit`). Cleared when the browser
    /// answers or is cancelled.
    #[cfg(feature = "rack-modular")]
    pub(crate) kit_target: Option<u32>,
    /// Where the rack menu drew each item last (Module 5, Passo 2): the tests'
    /// click targets, like `browser_hit`. Cleared at the start of every frame.
    #[cfg(feature = "rack-modular")]
    pub(crate) rack_menu_hits: std::collections::HashMap<String, egui::Rect>,
    /// The collapsed rows and modules of the session (Module 5, Passo 3): a
    /// collapsed row shows only its 24 px bar. Session-only: it never reaches
    /// the `.rbse`, and a song load clears it.
    #[cfg(feature = "rack-modular")]
    pub(crate) collapsed: std::collections::HashSet<crate::rack_layout::Owner>,
    /// The collapse set the runtime skin was last built for (Module 5, Passo 3):
    /// when it differs from `collapsed`, the next frame rebuilds the skin.
    #[cfg(feature = "rack-modular")]
    collapsed_layout: std::collections::HashSet<crate::rack_layout::Owner>,
    /// The owners with a dedicated FX rack in the session (Module 5, Passo 5):
    /// their instrument sounds through its own PCF/Delay/Dist/Comp before the
    /// Master. Persists in the `.rbse` (`RACK` for modules, `RFXD` for the fixed
    /// rack); the panel's `fx_*`/`s3m_*` controls carry the settings.
    #[cfg(feature = "rack-modular")]
    pub(crate) dedicated_fx: std::collections::HashSet<crate::rack_layout::Owner>,
    /// The dedicated set the runtime skin was last built for (Module 5, Passo 5):
    /// when it differs from `dedicated_fx`, the next frame rebuilds the skin.
    #[cfg(feature = "rack-modular")]
    dedicated_layout: std::collections::HashSet<crate::rack_layout::Owner>,
    /// The dedicated FX bands of the last built runtime skin (Module 5, Passo 5):
    /// the rack menu's hit areas, in rack order. Empty in the classic skin (no bands)
    /// and with no dedicated racks.
    #[cfg(feature = "rack-modular")]
    pub(crate) rack_fx_bands: Vec<crate::rack_layout::FxBand>,
    /// Whether a song has settled yet; until then the "previous kit" of the startup sound's
    /// rule is none and the first song's mod plays (task-099).
    pub(crate) settled: bool,
    /// The errors not closed yet: the first is in the message box (`App::error_box_ui`, task-130),
    /// the rest wait for it.
    pub errors: std::collections::VecDeque<String>,
    /// How many times each kind of repeating error was notified (`App::notify`).
    pub(crate) notified: std::collections::HashMap<String, u32>,
    /// The audio stream's health (None: no stream), checked every frame: a lost device or a
    /// stall is reported once (`App::check_audio`), as in `orb-play` (task-139).
    #[cfg(not(target_arch = "wasm32"))]
    pub audio_health: Option<orb_player::output::Health>,
    /// The owner of the output stream (the standalone app; `None` in a plugin, in the tests
    /// and in the demo): the Audio Output window drives it and `App::check_audio` polls it.
    #[cfg(not(target_arch = "wasm32"))]
    pub audio: Option<orb_player::control::Controller>,
    /// The MIDI runtime: input/output ports and the router (Standard Mapping + MIDI Clock). The
    /// standalone app configures it from `settings.midi`; `None` in the demo and the tests.
    #[cfg(not(target_arch = "wasm32"))]
    pub midi: Option<crate::midi::MidiRuntime>,
    audio_reported: bool,
    /// Where the box's OK button was drawn last (`App::error_ok_rect`).
    pub(crate) error_ok: Option<Rect>,
    /// The errors of the action running, shown as one box when it ends (`App::action`).
    pub(crate) batch: Option<Vec<String>>,
    /// Where its close button was drawn last (`App::error_close_rect`).
    pub(crate) error_close: Option<Rect>,
    /// Where the whole box was drawn last (`App::error_box_rect`).
    pub(crate) error_box: Option<Rect>,
    /// Where its Copy button was drawn last (`App::error_copy_rect`).
    pub(crate) error_copy: Option<Rect>,
    /// Where its message text was drawn last (`App::error_text_rect`).
    pub(crate) error_text: Option<Rect>,
    /// What was done, shown at the bottom of the window ("Saved ...").
    pub status: Option<String>,
    /// Where a direct paste reads the clipboard text from (task-287): a memory clipboard until
    /// the standalone binary and the plugin's editor switch it to the system's.
    pub clipboard: crate::clipboard::Clipboard,
    /// The JSON Edit > Copy Pattern or Cut Pattern took, for the system clipboard at the end of
    /// the frame.
    pub(crate) clip_text: Option<String>,
    /// What Edit > Undo puts back (`App::undo`).
    pub(crate) undo: Option<crate::menu::Undo>,
    /// The 303 pattern editors' windows, by 303 (Edit > 303-1 and 303-2 Pattern Editor...,
    /// tasks 274 and 290).
    pub(crate) editors: [crate::pattern_editor::Editor; 2],
    /// The GENERATE menu (RNDM, ORB-338X port): its open scale/key list.
    /// Session-only; the settings persist in the `RGEN` chunk.
    pub(crate) generate_list: Option<crate::generate::List>,
    /// The GENERATE menu's scale and key note of both 303s (303 2 only what fits 303 1).
    pub(crate) scale_keys: crate::scale::ScaleKeys,
    /// The GENERATE menu's chosen buttons, indexed by row (`Op`), synth, button; and
    /// whether each row's action ran with the buttons chosen now (its name green).
    pub(crate) op_sel: [[[bool; 5]; 2]; 3],
    pub(crate) op_done: [[bool; 2]; 3],
    /// Whether GENERATE has run on each synth (ALTER and SHIFT wait for it).
    pub(crate) generated: [bool; 2],
    /// The new-song drum gain: the 808 and 909 play at +5 dB and +3.2 dB. On for
    /// a song created after the gain was added (File > New), off for a song
    /// loaded without the `drum_gain=1` line. Persists in the `RGEN` chunk.
    pub(crate) drum_gain: bool,
    /// The GENERATE menu's UNDO and REDO steps, per synth: the pattern number and its
    /// steps before the change. Session-only.
    pub(crate) gen_undo: [Vec<(u8, [crate::model::Step303; 16])>; 2],
    pub(crate) gen_redo: [Vec<(u8, [crate::model::Step303; 16])>; 2],
    /// The GENERATE menu's random numbers (the crate's `Rng`, shared, not a second one).
    pub(crate) rng: crate::rng::Rng,
    /// The LFOs of both 303s' five knobs (the ORB-338X fork's `lfo.rs`): one runner per
    /// knob, each with its own random heights. Session-only; the knobs and modes persist
    /// in the `RGEN` chunk.
    pub(crate) lfo_run: [[crate::lfo::Runner; 5]; 2],
    /// The egui time of the last LFO step, and the clock time of it (the hidden window's
    /// step, where egui's time stands still).
    pub(crate) lfo_time: Option<f64>,
    pub(crate) lfo_stamp: Option<crate::lfo::Clock>,
    /// The tables a heard 303 note renders with (the ORB-338X fork's `audition.rs`):
    /// made once, lazily, and kept.
    pub(crate) audition_tables: Option<std::sync::Arc<orb_engine::tables::Tables>>,
    /// The dedicated racks of the last settings box sent (the MIX column's band):
    /// the next frame sends a new box when they differ, so a knob turn or a label
    /// click reaches the engine without waiting for a sampler edit.
    pub(crate) last_dedicated: Vec<orb_engine::studio::DedicatedFxSpec>,
    /// The `.rbsx` settings the Reborn does not own yet (LFO, sub, limit, the effects
    /// slots, SOLO/MUTE, FLIP, lanes): the `OGEN` chunk's version and its lines, kept
    /// verbatim for the round-trip back to ORB-338X. `None` for a song that had no
    /// chunk.
    pub(crate) ogen: Option<crate::rbsx::Ogen>,
    /// The pattern editor that has the focus, by its row (0 and 1 the 303s' editors, 2 the
    /// 808's, 3 the 909's): the one last opened or pressed on, until a press on the panel or its
    /// window closes (task-290). The Edit menu's pattern commands act on its pattern
    /// (`App::pattern_target`).
    pub(crate) editor_focus: Option<usize>,
    /// The drum pattern editors' windows, by `drum_editor::Machine::index` (Edit > 808 and 909
    /// Pattern Editor..., tasks 280 and 281).
    pub(crate) drum_editors:
        [crate::drum_editor::DrumEditor; crate::drum_editor::Machine::ALL.len()],
    /// Where the Edit menu drew its items last, and whether each was enabled
    /// (`App::edit_item`).
    pub(crate) edit_items: Vec<(&'static str, Rect, bool)>,
    /// The Options menu's keyboard mode (Ctrl/Cmd+F / +G).
    pub key_mode: KeyMode,
    /// Whether the window draws the menu bar (the window of OpenRB-338 does; the headless tests
    /// of the panel at 1:1 do not).
    pub menu: bool,
    pub(crate) prompt: Option<Then>,
    /// The question of Edit > Initialize Song from Pattern Mode is open
    /// ([`App::init_song_ui`]).
    pub(crate) confirm_init: bool,
    /// The unsaved-changes prompt's rectangle as last drawn (for tests).
    pub(crate) prompt_rect: Option<Rect>,
    pub(crate) after_save: Option<Then>,
    pub(crate) export: Option<Job>,
    pub(crate) mod_list: Option<Result<Vec<ModEntry>, String>>,
    /// Whether a mod file has a `Demo.rbs`, for the file last asked (the Mods menu's item).
    pub(crate) demo_cache: Option<(PathBuf, bool)>,
    /// The splash picture of the kit last shown in the 808's mod window (`App::mod_view`).
    pub(crate) splash: Option<(orb_cli::mods::Kit, Option<egui::TextureHandle>)>,
    /// The embedded standard mod's splash picture, which the 808's mod window shows for a kit
    /// that has none (task-309); loaded once.
    standard_splash: Option<Option<egui::TextureHandle>>,
    /// Whether the File > Info window is open (`App::info_ui`).
    pub(crate) info_open: bool,
    /// The number of the info window's opens; it is in the window's id, so that each open
    /// starts with no stored place and egui centers it (`App::info_ui`).
    pub(crate) info_serial: u32,
    /// Whether the Help > About window is open, and the number of its opens (its id, as
    /// `info_serial`; `App::about_ui`).
    pub(crate) about_open: bool,
    pub(crate) about_serial: u32,
    /// Whether the logo plays its startup animation (task-114): the panel once, from the first
    /// frame it is drawn, and the About window at each open. Off by default, so the headless
    /// tests and `--screenshot` see the final state; `enable_logo_anim` turns it on.
    pub logo_anim: bool,
    /// The egui time the panel's animation started at, and the About window's (None until its
    /// first frame after the open).
    pub(crate) logo_start: Option<f64>,
    pub(crate) about_start: Option<f64>,
    pub(crate) about_start_due: bool,
    /// The Mods > Info window (task-106): open, the number of its opens (its id), the file
    /// details of the kit shown and what it drew of the splash last.
    pub(crate) mod_info_open: bool,
    pub(crate) mod_info_serial: u32,
    pub(crate) mod_details: Option<crate::mod_info::Cached>,
    pub(crate) mod_info_shown: Option<crate::mod_info::SplashShown>,
    /// The Options > Audio Output window (task-191): open, the number of its opens (its id)
    /// and what it knows of the drivers and devices (`App::audio_ui`).
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) audio_open: bool,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) audio_serial: u32,
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) audio_ui: crate::audio_window::AudioUi,
    /// The same for the Help > Keyboard Shortcuts window (`App::key_help_ui`).
    pub(crate) key_help_open: bool,
    pub(crate) key_help_serial: u32,
    /// The same for the plugin's Help > Plugin Usage window (`App::plugin_usage_ui`, task-221).
    pub(crate) plugin_usage_open: bool,
    pub(crate) plugin_usage_serial: u32,
    /// The same for the plugin's Options > Output Routing window (`App::routing_ui`, task-300).
    pub(crate) routing_open: bool,
    pub(crate) routing_serial: u32,
    /// The ids of the open windows whose command was chosen again: they come to the front at the
    /// end of the frame (`App::raise_window`, task-283).
    pub(crate) to_front: Vec<egui::Id>,
    /// The classic skin last shown with View > Classic: made once, it no longer follows
    /// the kit (the classic skin is one frozen set now, not the kit's bitmaps).
    classic: Option<Arc<crate::skin::svg::SvgSkin>>,
    /// What the info window drew last (`App::info_shown`).
    pub(crate) info_shown: Option<crate::info::SongInfo>,
    pub(crate) events_seen: usize,
    pub(crate) allow_close: bool,
    /// The window title last sent (`App::update_title`).
    pub title: String,
    /// The computer keys that are down (`controller`).
    pub(crate) holds: Vec<crate::controller::Hold>,
    /// The look of the main window's panel (task-266): the modern skin unless set.
    skin: Arc<dyn Skin>,
    /// The stretched skin of the last frame.
    tall_cached: Option<TallCached>,
    /// The row open alone in the focus mode (None: the whole rack): set by a double-click
    /// on a row, cleared by a double-click again or the back button. Session-only: the
    /// rack, the song and the row focus are untouched.
    pub focus: Option<usize>,
    /// The focused skin of the last frame, by its base skin and row.
    focus_cached: Option<FocusCached>,
    /// Where the focus mode's back button was drawn last (None: not in focus mode).
    pub focus_back: Option<Rect>,
    /// The crossfade between the skins in progress (task-268) and the classic overlay's alpha
    /// of the last frame (1 with the classic skin alone, 0 with the modern one alone).
    fade: Option<crate::skin::fade::Fade>,
    overlay_alpha: f32,
    /// The size of the splash picture the last frame gave the skins (for tests).
    splash_in_frame: Option<[usize; 2]>,
    shot: Option<Shot>,
    /// `ORB_UI_FRAME_STATS=1`: the frame rate and cost, printed (`FrameStats`).
    pub frame_stats: Option<FrameStats>,
    /// The panel's pixels per panel pixel in the last frame, and the egui time until which a
    /// change of it counts as a resize in progress (`RESIZE_SETTLE_S`, task-179).
    last_px_scale: Option<f32>,
    resize_until: f64,
    /// The frames `show` has drawn.
    pub(crate) shown: u64,
    /// The plugin, when this is a plugin's editor (`App::embedded`, task-201).
    pub(crate) plugin: Option<crate::embed::Plugin>,
    /// The web page's `?debug-panic`: the next frame panics (`App::web_frame`, task-172).
    #[cfg(target_arch = "wasm32")]
    pub web_debug_panic: bool,
    /// The web page's `?debug-audio`: the status line shows the audio context's state and the
    /// recovery's events (`App::web_audio_frame`, task-329).
    #[cfg(target_arch = "wasm32")]
    pub web_debug_audio: bool,
    /// The open document's number: a new one each time a song replaces it (open, New, a drop,
    /// the start), not on a save. What is kept for one document is kept with its number.
    pub(crate) doc_serial: u64,
    /// The web page's song file: the document's number, its memory path and where the browser
    /// saves it (the file handle of `showSaveFilePicker`, or a download); Save writes there
    /// again only for that document at that path (task-172).
    #[cfg(target_arch = "wasm32")]
    pub(crate) web_nav: crate::web::WebNav,
    /// The 3-M4T1C lanes' peak envelopes (256 buckets, 0..=1), for the wave screen.
    pub(crate) sampler_waves: [Option<std::sync::Arc<Vec<f32>>>; 8],
    /// The lane a LOAD dialog is open for, and its decode worker's answer.
    pub(crate) sampler_decode: Option<(
        usize,
        std::sync::mpsc::Receiver<Result<orb_engine::studio::audio_file::Wave, String>>,
    )>,
    /// The lane the web's LOAD pick is open for ([`crate::web::Pick::Sample`]).
    #[cfg(target_arch = "wasm32")]
    pub(crate) sampler_pick_lane: Option<usize>,
    /// The web's Studio settings box went again once the audio runs (the boot's send rides
    /// a transport whose port only connects at the first gesture, which drops it).
    #[cfg(target_arch = "wasm32")]
    pub(crate) studio_booted: bool,
    /// Options > Radio Mode (task-338).
    #[cfg(target_arch = "wasm32")]
    pub(crate) web_radio: crate::web::Radio,
    /// Radio mode of the standalone app (task-339).
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) radio: crate::radio::Radio,
    #[cfg(target_arch = "wasm32")]
    pub(crate) web_target: Option<crate::document::SaveSlot<crate::web::SaveTarget>>,
}

impl App {
    pub fn new(panel: Panel, shot: Option<Shot>) -> Self {
        Self {
            panel,
            link: None,
            samples: None,
            settings: Settings::default(),
            browser: None,
            doc: Document::new(),
            modules: Vec::new(),
            generate_open: None,
            #[cfg(feature = "rack-modular")]
            rack_layout: Vec::new(),
            #[cfg(feature = "rack-modular")]
            rack_bands: Vec::new(),
            #[cfg(feature = "rack-modular")]
            next_module_id: 1,
            #[cfg(feature = "rack-modular")]
            rack_menu_target: crate::rack_menu::MenuTarget::Rack,
            #[cfg(feature = "rack-modular")]
            kit_target: None,
            #[cfg(feature = "rack-modular")]
            rack_menu_hits: Default::default(),
            #[cfg(feature = "rack-modular")]
            collapsed: Default::default(),
            #[cfg(feature = "rack-modular")]
            collapsed_layout: Default::default(),
            #[cfg(feature = "rack-modular")]
            dedicated_fx: Default::default(),
            #[cfg(feature = "rack-modular")]
            dedicated_layout: Default::default(),
            #[cfg(feature = "rack-modular")]
            rack_fx_bands: Vec::new(),
            settled: false,
            errors: Default::default(),
            notified: Default::default(),
            #[cfg(not(target_arch = "wasm32"))]
            audio_health: None,
            #[cfg(not(target_arch = "wasm32"))]
            audio: None,
            #[cfg(not(target_arch = "wasm32"))]
            midi: None,
            audio_reported: false,
            error_ok: None,
            batch: None,
            error_close: None,
            error_box: None,
            error_copy: None,
            error_text: None,
            status: None,
            clipboard: crate::clipboard::Clipboard::memory(),
            clip_text: None,
            undo: None,
            editors: [
                crate::pattern_editor::Editor::new(0),
                crate::pattern_editor::Editor::new(1),
            ],
            generate_list: None,
            scale_keys: Default::default(),
            op_sel: Default::default(),
            op_done: Default::default(),
            generated: [false; 2],
            drum_gain: false,
            gen_undo: Default::default(),
            gen_redo: Default::default(),
            rng: crate::rng::Rng::new(),
            lfo_run: std::array::from_fn(|k| {
                std::array::from_fn(|p| crate::lfo::Runner::new(11 + 10 * k as u64 + p as u64))
            }),
            lfo_time: None,
            lfo_stamp: None,
            audition_tables: None,
            last_dedicated: Vec::new(),
            ogen: None,
            editor_focus: None,
            sampler_waves: std::array::from_fn(|_| None),
            sampler_decode: None,
            #[cfg(target_arch = "wasm32")]
            sampler_pick_lane: None,
            #[cfg(target_arch = "wasm32")]
            studio_booted: false,
            drum_editors: Default::default(),
            edit_items: Vec::new(),
            key_mode: KeyMode::default(),
            menu: false,
            prompt: None,
            confirm_init: false,
            prompt_rect: None,
            after_save: None,
            export: None,
            mod_list: None,
            demo_cache: None,
            splash: None,
            standard_splash: None,
            info_open: false,
            info_serial: 0,
            about_open: false,
            about_serial: 0,
            logo_anim: false,
            logo_start: None,
            about_start: None,
            about_start_due: false,
            mod_info_open: false,
            mod_info_serial: 0,
            mod_details: None,
            mod_info_shown: None,
            #[cfg(not(target_arch = "wasm32"))]
            audio_open: false,
            #[cfg(not(target_arch = "wasm32"))]
            audio_serial: 0,
            #[cfg(not(target_arch = "wasm32"))]
            audio_ui: Default::default(),
            key_help_open: false,
            key_help_serial: 0,
            plugin_usage_open: false,
            plugin_usage_serial: 0,
            routing_open: false,
            routing_serial: 0,
            to_front: Vec::new(),
            classic: None,
            info_shown: None,
            events_seen: 0,
            allow_close: false,
            title: String::new(),
            holds: Vec::new(),
            skin: crate::skin::svg::modern(),
            tall_cached: None,
            focus: None,
            focus_cached: None,
            focus_back: None,
            fade: None,
            overlay_alpha: 0.0,
            splash_in_frame: None,
            shot,
            frame_stats: FrameStats::from_env(),
            last_px_scale: None,
            resize_until: f64::NEG_INFINITY,
            shown: 0,
            plugin: None,
            #[cfg(target_arch = "wasm32")]
            web_debug_panic: false,
            #[cfg(target_arch = "wasm32")]
            web_debug_audio: false,
            doc_serial: 0,
            #[cfg(target_arch = "wasm32")]
            web_target: None,
            #[cfg(target_arch = "wasm32")]
            web_nav: Default::default(),
            #[cfg(target_arch = "wasm32")]
            web_radio: Default::default(),
            #[cfg(not(target_arch = "wasm32"))]
            radio: Default::default(),
        }
    }

    /// The open document's number: it changes whenever another
    /// song replaces the document, and only then.
    pub fn doc_serial(&self) -> u64 {
        self.doc_serial
    }

    /// Whether radio mode is on: the web page's `web_radio` (task-338), the
    /// standalone's `radio` (task-339).
    pub(crate) fn radio_on(&self) -> bool {
        #[cfg(target_arch = "wasm32")]
        return self.web_radio.on;
        #[cfg(not(target_arch = "wasm32"))]
        return self.radio.on;
    }

    /// The skin the main window's panel is drawn with.
    pub fn skin(&self) -> &Arc<dyn Skin> {
        &self.skin
    }

    /// Draws the panel with `skin` from the next frame on; the same controller takes its
    /// input (task-266).
    pub fn set_skin(&mut self, skin: Arc<dyn Skin>) {
        self.skin = skin;
    }

    /// Opens or closes a 303's GENERATE menu (the ORB-338X clone's RNDM button).
    /// `synth`: the 303's index (0 or 1); anything else is ignored. The open
    /// scale/key list goes with the menu.
    pub fn toggle_generate(&mut self, synth: Option<usize>) {
        let Some(k) = synth.filter(|&k| k < 2) else {
            return;
        };
        self.generate_open = if self.generate_open == Some(k) {
            None
        } else {
            Some(k)
        };
        self.generate_list = None;
    }

    /// Adds a module of `kind` to the rack (Module 5): the next free id, the standard
    /// kit for a drum machine; the skin is rebuilt on the next frame. Returns the id.
    #[cfg(feature = "rack-modular")]
    pub fn add_module(&mut self, kind: orb_engine::rack::ModuleKind) -> u32 {
        // the next free id, never reused in the session (Module 5, Passo 2): a
        // removed module's id stays taken, so no satellite state can leak into a
        // re-added module with the same id
        #[cfg(feature = "rack-modular")]
        let id = {
            let id = self.next_module_id;
            self.next_module_id += 1;
            id
        };
        #[cfg(not(feature = "rack-modular"))]
        let id = self.modules.iter().map(|m| m.id).max().unwrap_or(0) + 1;
        self.modules.push(orb_engine::rack::ModuleSpec {
            kind,
            id,
            kit: Default::default(),
            plugin: None,
        });
        #[cfg(feature = "rack-modular")]
        {
            self.doc.modified = true;
            self.studio_start();
        }
        id
    }

    /// Duplicates the module `id` (Module 5): a copy with the next free id, right after
    /// the original in the rack. None: no such module.
    #[cfg(feature = "rack-modular")]
    pub fn duplicate_module(&mut self, id: u32) -> Option<u32> {
        let at = self.modules.iter().position(|m| m.id == id)?;
        let new_id = self.next_module_id;
        self.next_module_id += 1;
        let mut spec = self.modules[at].clone();
        spec.id = new_id;
        self.modules.insert(at + 1, spec);
        self.doc.modified = true;
        self.studio_start();
        Some(new_id)
    }

    /// Removes the module `id` from the rack (Module 5). False: no such module.
    #[cfg(feature = "rack-modular")]
    pub fn remove_module(&mut self, id: u32) -> bool {
        let before = self.modules.len();
        self.modules.retain(|m| m.id != id);
        let removed = self.modules.len() != before;
        if removed {
            // the satellite state goes with the module, so a re-added module with
            // the same id cannot inherit it: its collapse and its dedicated rack
            self.collapsed
                .remove(&crate::rack_layout::Owner::Module(id));
            self.dedicated_fx
                .remove(&crate::rack_layout::Owner::Module(id));
            self.doc.modified = true;
            self.studio_start();
        }
        removed
    }

    /// Whether the fixed row `row` is collapsed in the modern skin (Module 5,
    /// Passo 3): the classic skin keeps the fixed rack, so it never is.
    #[cfg(feature = "rack-modular")]
    pub(crate) fn is_collapsed_row(&self, row: usize) -> bool {
        self.theme() != crate::settings::Theme::Classic
            && self
                .collapsed
                .contains(&crate::rack_layout::Owner::Fixed(row))
    }

    /// The owner of the module or fixed row a control's `section` belongs to
    /// (Module 5, Passo 3): the fixed machine sections first, else the module
    /// band with that section. A dedicated rack's sections (`fx_<owner>_<plate>`,
    /// the sampler's `s3m_dist`/`s3m_comp`) belong to their rack's owner. None:
    /// the control is not in a collapsible row.
    #[cfg(feature = "rack-modular")]
    pub(crate) fn owner_for_section(&self, section: &str) -> Option<crate::rack_layout::Owner> {
        use crate::rack_layout::Owner;
        match section {
            "tb303_1" => Some(Owner::Fixed(0)),
            "tb303_2" => Some(Owner::Fixed(1)),
            "tr808" => Some(Owner::Fixed(2)),
            "tr909" => Some(Owner::Fixed(3)),
            "ondamoler" | "mixer5" | "s3m_pcf" | "s3m_delay" | "s3m_dist" | "s3m_comp" => {
                Some(Owner::Fixed(4))
            }
            _ if let Some(rest) = section.strip_prefix("fx_") => {
                // `fx_tb303_3_pcf` belongs to the `tb303_3` band's owner: the
                // plate is the last `_`-word of the section
                let owner_section = rest.rsplit_once('_').map(|(s, _)| s).unwrap_or(rest);
                self.owner_for_section(owner_section)
            }
            _ => self
                .rack_bands
                .iter()
                .find(|b| b.section == section)
                .map(|b| Owner::Module(b.id)),
        }
    }

    /// The nearest visible row to `row` (Module 5, Passo 3): above first, else
    /// below; None when every row is collapsed.
    #[cfg(feature = "rack-modular")]
    fn nearest_visible_row(&self, row: usize) -> Option<usize> {
        (0..row)
            .rev()
            .find(|r| !self.is_collapsed_row(*r))
            .or_else(|| (row + 1..crate::skin::ROW_COUNT).find(|r| !self.is_collapsed_row(*r)))
    }

    /// Collapses or expands a row or module (Module 5, Passo 3): the skin is
    /// rebuilt on the next frame. Session-only: the document is not modified,
    /// and the collapse never reaches the `.rbse`.
    #[cfg(feature = "rack-modular")]
    pub fn toggle_collapse(&mut self, owner: crate::rack_layout::Owner) {
        if !self.collapsed.remove(&owner) {
            self.collapsed.insert(owner);
        }
    }

    /// Adds or removes an owner's dedicated FX rack (Module 5, Passo 5): the skin
    /// is rebuilt on the next frame. Persists in the `.rbse` and marks the
    /// document modified; removing it returns the instrument to the Master.
    #[cfg(feature = "rack-modular")]
    pub fn toggle_dedicated_fx(&mut self, owner: crate::rack_layout::Owner) {
        if !self.dedicated_fx.remove(&owner) {
            self.dedicated_fx.insert(owner);
        }
        self.doc.modified = true;
        self.studio_start();
    }

    /// Whether the owner has a dedicated FX rack (Module 5, Passo 5): the rack
    /// menu's label toggles on it.
    #[cfg(feature = "rack-modular")]
    pub(crate) fn has_dedicated_fx(&self, owner: crate::rack_layout::Owner) -> bool {
        self.dedicated_fx.contains(&owner)
    }

    /// The machine section of the module `id` (Module 5, Passo 5): the same
    /// numbering `rack_layout::build` uses for its bands, so the dedicated rack's
    /// panel prefix (`fx_<section>`) matches the band even in the classic skin,
    /// where the bands are never built.
    #[cfg(feature = "rack-modular")]
    pub(crate) fn module_section(&self, id: u32) -> Option<String> {
        use orb_engine::rack::ModuleKind;
        let (mut seen_303, mut seen_808, mut seen_909) = (0, 0, 0);
        for m in &self.modules {
            let section = match m.kind {
                ModuleKind::Tb303 => {
                    seen_303 += 1;
                    format!("tb303_{}", 2 + seen_303)
                }
                ModuleKind::Tr808 => {
                    seen_808 += 1;
                    format!("tr808_{}", 1 + seen_808)
                }
                ModuleKind::Tr909 => {
                    seen_909 += 1;
                    format!("tr909_{}", 1 + seen_909)
                }
                _ => continue,
            };
            if m.id == id {
                return Some(section);
            }
        }
        None
    }

    /// The panel prefix of an owner's dedicated rack (Module 5, Passo 5):
    /// `fx_tb303_1`, `fx_tr808`, `fx_tb303_3` for a module, `s3m` for the sampler.
    /// None when the module is gone.
    #[cfg(feature = "rack-modular")]
    pub(crate) fn dedicated_prefix(&self, owner: crate::rack_layout::Owner) -> Option<String> {
        use crate::rack_layout::Owner;
        Some(match owner {
            Owner::Fixed(0) => "fx_tb303_1".to_string(),
            Owner::Fixed(1) => "fx_tb303_2".to_string(),
            Owner::Fixed(2) => "fx_tr808".to_string(),
            Owner::Fixed(3) => "fx_tr909".to_string(),
            Owner::Fixed(4) => "s3m".to_string(),
            Owner::Module(id) => format!("fx_{}", self.module_section(id)?),
            // no row 5: a fixed owner is always one of the five rows
            Owner::Fixed(_) => return None,
        })
    }

    /// The engine's dedicated racks of the session (Module 5, Passo 5): one spec
    /// per owner in `dedicated_fx`, read from the panel (the panel is the single
    /// source of truth for the settings, like the sampler's own plates). The
    /// sampler's dedicated rack is not here: its `own_dist`/`own_comp` ride in
    /// `sampler_settings` with its `own_pcf`/`own_delay`. Fixed owners first,
    /// then modules by id, so the settings box is stable across frames.
    #[cfg(feature = "rack-modular")]
    pub(crate) fn dedicated_specs(&self) -> Vec<orb_engine::studio::DedicatedFxSpec> {
        use crate::rack_layout::Owner;
        use orb_engine::studio::{DedicatedFxSpec, DedicatedOwner};
        let mut specs: Vec<DedicatedFxSpec> = Vec::new();
        for owner in &self.dedicated_fx {
            if *owner == Owner::Fixed(4) {
                continue; // the sampler's own_dist/own_comp
            }
            let Some(prefix) = self.dedicated_prefix(*owner) else {
                continue; // the module is gone; its rack goes with it
            };
            let ded_owner = match owner {
                Owner::Fixed(row) => DedicatedOwner::Fixed(*row as u8),
                Owner::Module(id) => DedicatedOwner::Module(*id),
            };
            specs.push(DedicatedFxSpec {
                owner: ded_owner,
                settings: orb_engine::studio::DedicatedFxSettings::from(
                    &self.panel.dedicated_fx(&prefix),
                ),
            });
        }
        specs.sort_by_key(|s| match s.owner {
            DedicatedOwner::Fixed(row) => u32::from(row),
            DedicatedOwner::Module(id) => 1000 + id,
        });
        specs
    }

    /// The dedicated racks of the session as chunk blocks, for the save (Module 5,
    /// Passo 5): one pair per owner in `dedicated_fx`, read from the panel. Fixed
    /// owners first, then modules by id, so the save is stable across frames.
    #[cfg(feature = "rack-modular")]
    pub(crate) fn dedicated_pairs(&self) -> Vec<(crate::rack_layout::Owner, rbs::DedicatedFx)> {
        use crate::rack_layout::Owner;
        let mut pairs: Vec<(Owner, rbs::DedicatedFx)> = Vec::new();
        for owner in &self.dedicated_fx {
            if let Some(prefix) = self.dedicated_prefix(*owner) {
                pairs.push((*owner, self.panel.dedicated_fx(&prefix)));
            }
        }
        pairs.sort_by_key(|(owner, _)| match owner {
            Owner::Fixed(row) => *row as u32,
            Owner::Module(id) => 1000 + id,
        });
        pairs
    }

    /// The fixed machines' panel prefixes of their dedicated racks (the MIX column's
    /// band): 303-1, 303-2, the 808, the 909. The sampler's own rack is not here: its
    /// `own_*` ride in `sampler_settings` with its plates.
    pub(crate) const DEDICATED_PREFIXES: [&'static str; 4] =
        ["fx_tb303_1", "fx_tb303_2", "fx_tr808", "fx_tr909"];

    /// The fixed machines' dedicated racks of the session (no modular rack: the
    /// plugin's editor, and the standalone without `rack-modular`): one spec per
    /// fixed channel with a plate on, read from the panel — the MIX column's knobs
    /// are the rack's amount knobs, its labels its on/off. A channel with every
    /// plate off has no rack, so its render is byte-identical to a song without one.
    pub(crate) fn dedicated_specs_fixed(&self) -> Vec<orb_engine::studio::DedicatedFxSpec> {
        use orb_engine::studio::{DedicatedFxSpec, DedicatedOwner};
        Self::DEDICATED_PREFIXES
            .iter()
            .enumerate()
            .filter_map(|(c, prefix)| {
                let settings =
                    orb_engine::studio::DedicatedFxSettings::from(&self.panel.dedicated_fx(prefix));
                (settings.pcf.enabled
                    || settings.delay.enabled
                    || settings.dist.enabled
                    || settings.comp.enabled)
                    .then_some(DedicatedFxSpec {
                        owner: DedicatedOwner::Fixed(c as u8),
                        settings,
                    })
            })
            .collect()
    }

    /// The dedicated racks the settings box carries in this build: the modular
    /// rack's when it is on, else the fixed machines' (the MIX column's band).
    pub(crate) fn dedicated_specs_now(&self) -> Vec<orb_engine::studio::DedicatedFxSpec> {
        #[cfg(feature = "rack-modular")]
        {
            self.dedicated_specs()
        }
        #[cfg(not(feature = "rack-modular"))]
        {
            self.dedicated_specs_fixed()
        }
    }

    /// The next module id after the rack changed (Module 5, Passo 2): one past the
    /// highest id in the rack.
    #[cfg(feature = "rack-modular")]
    pub(crate) fn reset_next_module_id(&mut self) {
        self.next_module_id = self.modules.iter().map(|m| m.id).max().unwrap_or(0) + 1;
        // a reloaded rack starts expanded: the collapse is session-only
        self.collapsed.clear();
    }

    /// The modular rack's runtime skin (Module 5, Passo 1): when the rack changed, the
    /// modern skin is rebuilt from the base table plus one band per module, and the
    /// panel seeds the new controls' demo values. The classic skin has no module bands
    /// (its bitmaps cannot split), so it keeps the fixed rack.
    #[cfg(feature = "rack-modular")]
    fn rebuild_rack_skin(&mut self) {
        if self.theme() == crate::settings::Theme::Classic
            || (self.rack_layout == self.modules
                && self.collapsed_layout == self.collapsed
                && self.dedicated_layout == self.dedicated_fx)
        {
            return;
        }
        let layout = crate::rack_layout::build(
            &crate::layout::rows(),
            &self.modules,
            &self.collapsed,
            &self.dedicated_fx,
        );
        if let Ok(skin) = crate::skin::svg::SvgSkin::from_rows(
            layout.rows,
            crate::art::PartSet::embedded().clone(),
        ) {
            self.panel.ensure_controls(&skin.layout().controls);
            self.skin = Arc::new(skin);
            self.rack_layout = self.modules.clone();
            self.collapsed_layout = self.collapsed.clone();
            self.dedicated_layout = self.dedicated_fx.clone();
            self.rack_bands = layout.bands;
            self.rack_fx_bands = layout.fx_bands;
            // a collapsed row keeps no focus: the keyboard focus and the focus
            // mode move to the nearest visible row above, else below
            // (Module 5, Passo 3)
            if self
                .collapsed
                .contains(&crate::rack_layout::Owner::Fixed(self.panel.focus))
                && let Some(to) = self.nearest_visible_row(self.panel.focus)
            {
                self.panel.focus = to;
            }
            if let Some(f) = self.focus
                && self
                    .collapsed
                    .contains(&crate::rack_layout::Owner::Fixed(f))
                && let Some(to) = self.nearest_visible_row(f)
            {
                self.focus = Some(to);
            }
        }
    }

    /// The skin stretched to a panel `height` units high, from the cache when the skin
    /// and the height are the last ones asked for (None: the skin does not stretch).
    fn tall_skin(&mut self, skin: &Arc<dyn Skin>, height: f32) -> Option<Arc<dyn Skin>> {
        if let Some((base, h, s)) = &self.tall_cached
            && Arc::ptr_eq(base, skin)
            && *h == height
        {
            return Some(s.clone());
        }
        let s = skin.stretched(height);
        self.tall_cached = s.clone().map(|s| (skin.clone(), height, s));
        s
    }

    /// The skin of only the row `row`, from the cache when the skin and the row are the
    /// last ones asked for (None: the skin does not focus).
    fn focus_skin(&mut self, skin: &Arc<dyn Skin>, row: usize) -> Option<Arc<dyn Skin>> {
        if let Some((base, r, s)) = &self.focus_cached
            && Arc::ptr_eq(base, skin)
            && *r == row
        {
            return Some(s.clone());
        }
        let s = skin.focused(row);
        self.focus_cached = s.clone().map(|s| (skin.clone(), row, s));
        s
    }

    /// The focus mode's double-click: in the rack, a double-click on a row's plate opens
    /// that row alone; in focus, any double-click closes it again (the back button does
    /// too). Only a skin that focuses opens it (the classic's bitmaps cannot split);
    /// a plugin never focuses, and neither does a frame with a browser, a prompt or
    /// an error box open. A double-click on a control, a step strip or an instrument
    /// hit area operates it instead: the 909's steps cycle on rapid clicks, and that
    /// must not yank the row into focus. A double-click is also two clicks: the row
    /// takes the focus and the controls under it act as usual.
    fn focus_toggle(&mut self, ui: &Ui, view: &View, layout: &Layout, skin: &Arc<dyn Skin>) {
        if self.is_plugin() || self.browser.is_some() || self.asking() || self.error_open() {
            return;
        }
        let double = ui.input(|i| {
            i.pointer
                .button_double_clicked(egui::PointerButton::Primary)
                .then(|| i.pointer.latest_pos())
                .flatten()
        });
        let Some(p) = double else {
            return;
        };
        // A double-click on a window, a menu or any other layer over the panel is not the
        // panel's (task-235): the same guard as the row focus click.
        if ui.ctx().layer_id_at(p).is_some_and(|l| l != ui.layer_id()) {
            return;
        }
        if self.focus.is_some() {
            self.focus = None;
            return;
        }
        let p = view.to_panel(p);
        // a collapsed row does not open in focus: its bar has no plate to edit
        // (Module 5, Passo 3; without the flag no row collapses)
        #[cfg(feature = "rack-modular")]
        let collapsed = layout.row_at(p).is_some_and(|r| self.is_collapsed_row(r));
        #[cfg(not(feature = "rack-modular"))]
        let collapsed = false;
        if let Some(r) = layout.row_at(p)
            && !collapsed
            && !layout.controls.iter().any(|c| c.contains(p))
            && !layout.strips.iter().any(|c| c.contains(p))
            && !layout.selects.iter().any(|c| c.contains(p))
            && self.focus_skin(skin, r).is_some()
        {
            self.focus = Some(r);
        }
    }

    /// View > Classic / Modern (task-267): draws the main window's panel with the modern or the
    /// classic skin from the next frame on and saves the choice in the UI settings. Nothing in
    /// a plugin's editor, which has the modern skin only.
    pub fn set_theme(&mut self, theme: crate::settings::Theme) {
        if self.is_plugin() {
            return;
        }
        let changed = self.settings.theme != theme;
        self.settings.set_theme(theme);
        if let Err(e) = self.settings.save() {
            self.fail(e);
        }
        // the input goes to the target skin from now on; the classic skin stays until the fade
        // to the modern one is over (`show`)
        if theme == crate::settings::Theme::Modern {
            self.skin = crate::skin::svg::modern();
        }
        self.apply_theme();
        // the theme switch drops the runtime skin: the next frame rebuilds it from
        // the rack and the collapse set, so a collapsed row stays collapsed across
        // the switch (Module 5, Passo 3)
        #[cfg(feature = "rack-modular")]
        if changed {
            self.rack_layout = Vec::new();
            self.collapsed_layout = Default::default();
        }
        if changed && self.classic.is_some() {
            let to = f32::from(theme == crate::settings::Theme::Classic);
            self.fade = Some(crate::skin::fade::Fade::new(self.overlay_alpha, to));
        } else if theme == crate::settings::Theme::Modern {
            self.classic = None;
        }
    }

    /// Whether the last frame's skins got the mod's splash picture.
    pub fn splash_in_frame(&self) -> bool {
        self.splash_in_frame.is_some()
    }

    /// The size in pixels of the picture the last frame's skins got (task-309).
    pub fn splash_in_frame_size(&self) -> Option<[usize; 2]> {
        self.splash_in_frame
    }

    /// The classic overlay's alpha of the last frame while a crossfade runs (task-268).
    pub fn fading(&self) -> Option<f32> {
        self.fade.map(|_| self.overlay_alpha)
    }

    /// The theme the main window shows: the settings' in the standalone app, Modern in a
    /// plugin's editor.
    pub fn theme(&self) -> crate::settings::Theme {
        if self.is_plugin() {
            crate::settings::Theme::Modern
        } else {
            self.settings.theme
        }
    }

    /// With the classic theme, the classic skin: made once and kept (it no longer follows
    /// the kit). The modern theme leaves the skin alone (a test may have set its own).
    fn apply_theme(&mut self) {
        if self.theme() != crate::settings::Theme::Classic {
            return;
        }
        if let Some(skin) = self.classic.as_ref() {
            self.skin = skin.clone();
            return;
        }
        let skin = crate::skin::svg::classic();
        self.skin = skin.clone();
        self.classic = Some(skin);
    }

    /// Opens the file browser for `mode` over the panel (the menu calls this). Ctrl/Cmd+O opens it
    /// for a song.
    pub fn open_browser(&mut self, mode: Mode) {
        self.browser = Some(Browser::new(mode, &self.settings));
    }

    /// Opens the file browser for `mode` in the folder `dir` (the web's collections, task-174).
    pub fn open_browser_in(&mut self, mode: Mode, dir: &std::path::Path) {
        self.browser = Some(Browser::new(mode, &self.settings).with_dir(dir));
    }

    /// Where the open browser drew its part `name` last (for tests; `Browser::hit`).
    pub fn browser_hit(&self, name: &str) -> Option<Rect> {
        self.browser.as_ref().and_then(|b| b.hit(name))
    }

    /// Whether a browser is open (the panel takes no input meanwhile).
    pub fn browsing(&self) -> bool {
        self.browser.is_some()
    }

    /// Runs the browser for a frame and acts on its answer.
    fn browse(&mut self, ctx: &egui::Context) {
        let Some(b) = &mut self.browser else {
            return;
        };
        let mode = b.mode();
        let mods_dir = self.settings.mods_dir.clone();
        let poll = b.show(ctx, &mut self.settings);
        // a failed settings write (the recent-folder note, "Use as ... folder"): the box
        let failures = b.take_failures();
        self.fail_many(failures);
        // the browser's "Use as mods folder" (task-101)
        if self.settings.mods_dir != mods_dir {
            self.refresh_mods();
        }
        match poll {
            Poll::Open => {}
            Poll::Cancelled => {
                self.browser = None;
                // a Load mod/kit whose browser was cancelled chooses for nothing:
                // a later ChooseMod must not inherit its target
                #[cfg(feature = "rack-modular")]
                {
                    self.kit_target = None;
                }
                // a Save As that the prompt's Save started, and was cancelled, ends that action
                self.after_save = None;
            }
            Poll::Chosen(path) => {
                self.browser = None;
                self.chosen(mode, path);
            }
        }
    }

    /// The line at the bottom of the window: what was done. Errors are not here, they are in
    /// the message box (`App::error_box_ui`).
    fn status_bar(&mut self, ui: &Ui) {
        let Some(text) = &self.status else {
            return;
        };
        let avail = ui.ctx().content_rect();
        let bar = Rect::from_min_max(Pos2::new(avail.min.x, avail.max.y - 22.0), avail.max);
        ui.painter()
            .rect_filled(bar, 0.0, Color32::from_rgb(0x1f, 0x2d, 0x24));
        ui.painter().text(
            bar.left_center() + Vec2::new(8.0, 0.0),
            egui::Align2::LEFT_CENTER,
            text,
            egui::FontId::proportional(12.0),
            Color32::from_rgb(0xb8, 0xd8, 0xc0),
        );
        // Clicks in the browser, the prompt or the box over it do not dismiss it.
        let blocked = self.browser.is_some() || self.asking() || self.error_open();
        // nor does a click on a window or menu over the bar (task-235): the click's layer
        // must be the panel's
        let clicked = ui.input(|i| i.pointer.any_click().then(|| i.pointer.interact_pos()));
        if !blocked
            && self.export.is_none()
            && let Some(p) = clicked
            && p.is_none_or(|p| ui.ctx().layer_id_at(p).is_none_or(|l| l == ui.layer_id()))
        {
            self.status = None;
        }
    }

    /// Turns the logo's startup animation on (task-114), except with `--screenshot`, which
    /// captures the final state.
    pub fn enable_logo_anim(&mut self) {
        self.logo_anim = self.shot.is_none();
    }

    /// Sends the settings box once, so the audio side's Studio exists from the start.
    pub fn studio_start(&mut self) {
        let settings = self.sampler_settings();
        self.last_dedicated = settings.dedicated.clone();
        if let Some(link) = &mut self.link {
            link.send_extension(orb_player::Command::StudioSettings(Box::new(settings)));
        }
    }

    /// The 3-M4T1C frame: drains the row's events back from the link, polls the decode
    /// worker, and sends the settings box when the row's state changed.
    pub fn studio_frame(&mut self) {
        let mut edits = false;
        let mut loads: Vec<usize> = Vec::new();
        let mut auditions: Vec<(usize, usize)> = Vec::new();
        let mut rest = Vec::new();
        for e in self.panel.events.drain(..) {
            match e {
                crate::model::Event::Studio(crate::model::StudioUiEvent::Edit) => edits = true,
                crate::model::Event::Studio(crate::model::StudioUiEvent::Load { lane }) => {
                    loads.push(lane)
                }
                crate::model::Event::Studio(crate::model::StudioUiEvent::Audition {
                    lane,
                    step,
                }) => auditions.push((lane, step)),
                e => rest.push(e),
            }
        }
        self.panel.events = rest;
        // the dedicated racks changed (a MIX column knob or label, the C key): the
        // box goes out even without a sampler edit
        let dedicated = self.dedicated_specs_now();
        let settings = (edits || dedicated != self.last_dedicated).then(|| self.sampler_settings());
        if let Some(link) = &mut self.link {
            for (lane, step) in auditions {
                link.send_extension(orb_player::Command::StudioAudition {
                    lane: lane as u8,
                    step: step as u8,
                });
            }
            if let Some(settings) = settings {
                self.last_dedicated = settings.dedicated.clone();
                link.send_extension(orb_player::Command::StudioSettings(Box::new(settings)));
            }
        }
        for lane in loads {
            self.studio_load(lane);
        }
        self.studio_poll();
    }

    /// A lane's LOAD button: the file dialog, then the decode worker (the import's limits
    /// and decode run off the UI thread).
    fn studio_load(&mut self, lane: usize) {
        if self.sampler_decode.is_some() {
            self.status = Some("A sample is still importing".into());
            return;
        }
        #[cfg(target_arch = "wasm32")]
        {
            self.sampler_pick_lane = Some(lane);
            crate::web::pick(crate::web::Pick::Sample);
            self.status = Some(format!("Pick an audio file for lane {}...", lane + 1));
        }
        #[cfg(not(target_arch = "wasm32"))]
        self.studio_load_native(lane);
    }

    /// The native LOAD: the file dialog, then the decode worker.
    #[cfg(not(target_arch = "wasm32"))]
    fn studio_load_native(&mut self, lane: usize) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Audio", &["wav", "aiff", "aif", "mp3"])
            .pick_file()
        else {
            return;
        };
        match std::fs::read(&path) {
            Ok(bytes) => {
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let (tx, rx) = std::sync::mpsc::channel();
                self.sampler_decode = Some((lane, rx));
                std::thread::spawn(move || {
                    let _ = tx.send(orb_engine::studio::audio_file::Wave::decode(&bytes));
                });
                self.status = Some(format!("Importing {name} to lane {}...", lane + 1));
            }
            Err(e) => self.status = Some(format!("Could not read {}: {e}", path.display())),
        }
    }

    /// The decode worker's answer: the wave goes to the player, its envelope to the screen.
    fn studio_poll(&mut self) {
        let Some((lane, rx)) = self.sampler_decode.take() else {
            return;
        };
        match rx.try_recv() {
            Ok(Ok(wave)) => self.studio_wave_done(lane, wave),
            Ok(Err(e)) => self.status = Some(e),
            // Still decoding: take the slot again for the next frame.
            Err(std::sync::mpsc::TryRecvError::Empty) => self.sampler_decode = Some((lane, rx)),
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.status = Some("The import worker died".into());
            }
        }
    }

    /// A decoded wave for the row, from the native decode worker or the web's picked or
    /// dropped file: its envelope goes to the wave screen, the wave itself to the player.
    pub(crate) fn studio_wave_done(
        &mut self,
        lane: usize,
        wave: orb_engine::studio::audio_file::Wave,
    ) {
        let envelope = envelope_of(&wave.frames);
        self.sampler_waves[lane] = Some(std::sync::Arc::new(envelope));
        if let Some(link) = &mut self.link {
            link.send_extension(orb_player::Command::StudioSample {
                lane: lane as u8,
                wave: Some(Box::new(wave)),
            });
        }
    }

    /// The whole settings box the row's state builds.
    pub fn sampler_settings(&self) -> orb_engine::studio::Settings {
        use orb_engine::studio::sampler::{Lane, Mode, STEPS};
        let p = &self.panel;
        let mode_of = |m: u8| match m {
            1 => Mode::AutoCut,
            2 => Mode::Gate,
            3 => Mode::Loop,
            _ => Mode::OneShot,
        };
        let lanes = std::array::from_fn(|i| {
            let mut steps = vec![0u8; STEPS];
            steps[..512].copy_from_slice(&p.sampler_steps[i]);
            Lane {
                steps,
                bars: 32,
                mode: mode_of(p.sampler_modes[i]),
                slices: p.sampler_slices[i],
                pitch: ((p.sampler_lane_value(i, "pitch") as f64 / 1000.0 * 48.0 - 24.0).round()
                    as i8)
                    .clamp(-24, 24),
                gain: p.sampler_lane_value(i, "level") as f64 / 1000.0 * 1.25,
                pan: p.sampler_lane_value(i, "pan") as f64 / 500.0 - 1.0,
                attack_ms: 0.1 + p.sampler_lane_value(i, "attack") as f64 * 0.999_9,
                release_ms: 1.0 + p.sampler_lane_value(i, "release") as f64 * 0.499,
                gate: p.sampler_lane_value(i, "gate") as f64 / 1000.0,
                start: (p.sampler_lane_value(i, "start") as f64 / 1000.0).min(0.999),
                end: (p.sampler_lane_value(i, "end") as f64 / 1000.0).max(0.001),
                reverse: p.sampler_lane_flag(i, "reverse"),
                warp: p.sampler_lane_flag(i, "warp"),
                warp_bpm: 60.0 + p.sampler_lane_value(i, "warp_bpm") as f64 * 0.14,
                warp_beats: 1 + (p.sampler_lane_value(i, "warp_beats") * 15 / 1000) as u16,
                ..Lane::default()
            }
        });
        orb_engine::studio::Settings {
            sampler_bus: orb_engine::studio::SamplerBusSettings {
                enabled: !p.toggle_on("mixer5.mute"),
                // unset fader and pan keep the bus's unity defaults (800: 1.0, 500: center)
                gain: p.stored_fader("mixer5.level", 800) as f64 / 1000.0 * 1.25,
                pan: p.stored_knob("mixer5.pan", 500) as f64 / 500.0 - 1.0,
                dist: p.toggle_on("mixer5.dist"),
                pcf: p.toggle_on("mixer5.pcf"),
                comp: p.toggle_on("mixer5.comp"),
                delay: p.knob("mixer5.delay") as f64 / 1000.0,
                // the row's own FX plates drive the row: the S·PCF's faders and mode
                // switch, the S·DLY's steps, triplet, pan and feedback — faithful
                // copies of the original plates' functions
                own_pcf: orb_engine::studio::OwnPcfSettings {
                    enabled: p.toggle_on("s3m_pcf.on"),
                    // the plate's mode switch is the master's semantics (1 = low-pass);
                    // the engine's mode is inverted (0 = low-pass, 1 = band-pass)
                    mode: u8::from(p.switch_position("s3m_pcf.mode") == 0),
                    freq: p.fader("s3m_pcf.freq") as f64 / 999.0,
                    q: p.fader("s3m_pcf.q") as f64 / 999.0,
                    amt: p.fader("s3m_pcf.amt") as f64 / 999.0,
                    dec: p.fader("s3m_pcf.dec") as f64 / 999.0,
                    pattern: p.s3m_pcf_pattern,
                },
                own_delay: orb_engine::studio::OwnDelaySettings {
                    enabled: p.toggle_on("s3m_delay.on"),
                    steps: p.s3m_delay_steps,
                    triplet: p.switch_position("s3m_delay.triplet") != 0,
                    pan: p.knob("s3m_delay.pan") as f64 / 500.0 - 1.0,
                    feedback: p.knob("s3m_delay.feedback") as f64 / 1000.0,
                    // the level and damp knobs are gone from the plate: the engine
                    // keeps the fields at the values the knobs used to default to
                    // (0.7 wet, 0.3 damp), so the sound does not change
                    level: 0.7,
                    damp: 0.3,
                },
                // the row's own DIST/COMP (its dedicated rack, Module 5, Passo 5):
                // after its own delay, before the shared routing — the same order
                // as the dedicated racks' PCF → Delay → Dist → Comp. Always in the
                // path, gated by `enabled`, like its own PCF and delay; without a
                // dedicated rack the plates do not exist and the knobs read 0
                own_dist: orb_engine::studio::OwnDistSettings {
                    enabled: p.toggle_on("s3m_dist.on"),
                    amount: p.knob("s3m_dist.amount") as f64 / 1000.0,
                    shape: p.knob("s3m_dist.shape") as f64 / 1000.0,
                },
                own_comp: orb_engine::studio::OwnCompSettings {
                    enabled: p.toggle_on("s3m_comp.on"),
                    ratio: p.knob("s3m_comp.ratio") as f64 / 1000.0,
                    threshold: p.knob("s3m_comp.threshold") as f64 / 1000.0,
                },
                ..orb_engine::studio::SamplerBusSettings::default()
            },
            lanes,
            modules: self.modules.clone(),
            dedicated: self.dedicated_specs_now(),
            // the new-song drum gain: a song created after the gain was added
            // plays its 808 and 909 louder; every old song keeps 0 dB
            drum_gain_db: if self.gen_state().drum_gain {
                orb_engine::studio::DRUM_GAIN_DB
            } else {
                [0.0; 2]
            },
            ..orb_engine::studio::Settings::default()
        }
    }

    /// The selected lane's envelope, for the skin's wave screen.
    fn wave_for_paint(&self) -> Option<&[f32]> {
        let wave = self
            .sampler_waves
            .get(self.panel.sampler_lane)
            .and_then(|w| w.as_deref())?;
        Some(wave.as_slice())
    }

    /// An app whose panel drives `link`.
    pub fn with_link(panel: Panel, link: Link, shot: Option<Shot>) -> Self {
        let mut app = Self::new(panel, shot);
        app.link = Some(link);
        app.studio_start();
        app
    }
}

#[cfg(feature = "app")]
impl App {
    /// What goes on while the window is hidden (minimized, covered, or full screen on a Space
    /// the user left): eframe draws no frames then, so `show` does not run, but the engine's
    /// side of the panel (the song position) and the LFOs keep moving from here (the ORB-338X
    /// fork's `lfo.rs`).
    pub fn hidden_tick(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.viewport().visible()) != Some(false) {
            return;
        }
        if let Some(link) = &mut self.link {
            let before = link.recorded_revision();
            link.sync(&mut self.panel);
            self.doc.modified |= link.recorded_revision() != before;
        }
        self.lfo_step_hidden(ctx);
    }
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.hidden_tick(ctx);
    }

    fn ui(&mut self, ui: &mut Ui, frame: &mut eframe::Frame) {
        egui_extras::install_image_loaders(ui.ctx());
        #[cfg(target_arch = "wasm32")]
        self.web_frame(&ui.ctx().clone());
        self.close_check(&ui.ctx().clone());
        self.show(ui);
        self.screenshot(ui.ctx());
        if let Some(s) = &mut self.frame_stats
            && let Some(line) = s.frame(ui.input(|i| i.time), frame.info().cpu_usage)
        {
            eprintln!("{line}");
        }
    }
}

/// `ORB_UI_FRAME_STATS=1` (task-153): every 2 s, the frames drawn per second and the mean CPU
/// time of a frame (eframe's `cpu_usage`: `App::ui`, tessellation and rendering, without the
/// vsync wait), on the standard error.
#[derive(Default)]
pub struct FrameStats {
    since: Option<f64>,
    frames: u32,
    cpu: f64,
}

impl FrameStats {
    /// On when `ORB_UI_FRAME_STATS` is `1`.
    pub fn from_env() -> Option<Self> {
        std::env::var_os("ORB_UI_FRAME_STATS")
            .is_some_and(|v| v == "1")
            .then(Self::default)
    }

    /// One frame at egui time `now`; `cpu` is eframe's measure of the previous frame.
    /// Returns the line to print when 2 s of frames are counted.
    pub fn frame(&mut self, now: f64, cpu: Option<f32>) -> Option<String> {
        let since = *self.since.get_or_insert(now);
        self.frames += 1;
        self.cpu += cpu.unwrap_or(0.0) as f64;
        let dt = now - since;
        if dt < 2.0 {
            return None;
        }
        let line = format!(
            "frame stats: {:.1} frames/s, {:.2} ms CPU per frame",
            self.frames as f64 / dt,
            self.cpu * 1000.0 / self.frames as f64
        );
        *self = Self {
            since: Some(now),
            ..Self::default()
        };
        Some(line)
    }
}

#[cfg(test)]
mod frame_stats_tests {
    use super::FrameStats;

    #[test]
    fn a_line_every_two_seconds_of_frames() {
        let mut s = FrameStats::default();
        // 30 frames a second, 2 ms each
        let mut lines = vec![];
        for i in 0..=120 {
            lines.extend(s.frame(i as f64 / 30.0, Some(0.002)));
        }
        assert_eq!(lines.len(), 2, "{lines:?}");
        assert_eq!(
            lines[0],
            "frame stats: 30.5 frames/s, 2.00 ms CPU per frame"
        );
    }
}

#[cfg(test)]
mod tall_tests {
    use super::tall_height;
    use egui::vec2;

    /// The tall panel's height: the area's aspect at the panel's width, never below
    /// the panel's own height.
    #[test]
    fn the_tall_height_fills_the_area() {
        let panel = vec2(624.0, 740.0);
        // a portrait phone (390 x 844): 844 * 624 / 390 = 1350.4
        assert!((tall_height(vec2(390.0, 844.0), panel) - 1350.4).abs() < 0.1);
        // a landscape phone (844 x 390): the width binds, so the panel stays 740
        assert_eq!(tall_height(vec2(844.0, 390.0), panel), 740.0);
        // exactly the panel's aspect: no stretch
        assert_eq!(tall_height(vec2(624.0, 740.0), panel), 740.0);
        // a desktop window wider than the panel: no stretch
        assert_eq!(tall_height(vec2(2000.0, 1000.0), panel), 740.0);
        // a degenerate area never stretches below the panel
        assert_eq!(tall_height(vec2(0.0, 844.0), panel), 740.0);
        assert_eq!(tall_height(vec2(390.0, 0.0), panel), 740.0);
    }
}

/// An image of the embedded part `name` painted into `rect` (the windows and the plugin's
/// own parts; a skin paints from its part set, [`paint_part_in`]).
pub(crate) fn paint_part(ui: &Ui, name: &str, rect: Rect) {
    paint_part_rotated(ui, name, rect, None);
}

/// `paint_part` multiplied by `tint` (the logo's fades, task-114).
pub(crate) fn paint_part_tinted(ui: &Ui, name: &str, rect: Rect, tint: Color32) {
    paint_part_in(ui, art::PartSet::embedded(), name, rect, None, tint);
}

/// The size to rasterize an image of `pixels` at when a side may be at most `max`: None when it
/// fits, else the size scaled down (both sides by the same factor) to fit.
fn capped_hint(pixels: Vec2, max: usize) -> Option<egui::load::SizeHint> {
    let max = max as f32;
    let big = pixels.x.max(pixels.y);
    if big <= max {
        return None;
    }
    let k = max / big;
    Some(egui::load::SizeHint::Size {
        width: (pixels.x * k).floor().max(1.0) as u32,
        height: (pixels.y * k).floor().max(1.0) as u32,
        maintain_aspect_ratio: false,
    })
}

fn missing_part(name: &str) {
    if art::report_missing(name) {
        eprintln!("Reborn 338: no art part {name}; drawn as nothing");
    }
}

/// The textures of the art's parts by (part URI, pixel width, pixel height), kept in the
/// context's memory (`paint_part_with`, task-153). The map owns each texture (its handle:
/// egui frees a texture when its last handle drops) and drops the ones not drawn for
/// [`PART_TEXTURE_FRAMES`] frames, the sizes of a window size left behind.
///
/// A texture missing in a frame is not rasterized where it is drawn: the frame draws a
/// placeholder handle, and `flush_part_textures` rasterizes every missing part of the frame
/// at once, on all the CPU's cores, and sets the handles before the frame goes to the GPU
/// (task-179: the redesign's filters made the one-by-one rasterizing too slow). During a
/// resize a part is drawn from the texture of its last size, scaled, until the size settles.
#[derive(Clone, Default)]
pub struct PartTextures {
    map: std::collections::HashMap<(usize, u32, u32), PartTexture>,
    /// The size each part (by URI) was last rasterized at: the texture a resize draws.
    latest: std::collections::HashMap<usize, (u32, u32)>,
    /// The pass of the last sweep.
    swept: u64,
    /// The textures drawn as placeholders in this frame, to rasterize (`flush_part_textures`).
    pending: Vec<PendingTexture>,
    /// The web page: the size each part was last rasterized at (not only asked for, as
    /// `latest`). A part whose new size waits for its slice is drawn from that texture meanwhile,
    /// so a resize never shows a half-drawn panel (task-172).
    #[cfg(target_arch = "wasm32")]
    ready: std::collections::HashMap<usize, (u32, u32)>,
}

#[derive(Clone)]
struct PendingTexture {
    /// The web page: its key in `PartTextures::map`, and whether the part has no rasterized
    /// texture of any size kept (a skin drawn for the first time: the page covers the panel
    /// with its drawing progress until no such part waits, `orb_ui::web::redraw_progress`).
    #[cfg(target_arch = "wasm32")]
    key: (usize, u32, u32),
    #[cfg(target_arch = "wasm32")]
    fresh: bool,
    svg: &'static [u8],
    size: [u32; 2],
    /// A smaller size to rasterize first, when the full size is dense (`PREVIEW_DENSITY`): the
    /// full size follows on a background thread.
    /// (The web page has no background thread: it rasterizes the full size.)
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    preview: Option<[u32; 2]>,
    handle: egui::TextureHandle,
    options: egui::TextureOptions,
}

/// When a frame misses more than `PREVIEW_MIN_PARTS` parts and a part is denser than 1.25
/// times this many pixels per panel pixel, the part is first rasterized at this density and
/// then, on a background thread, at its full size (task-179): the window shows the whole panel
/// at once, a little soft, and sharp a moment later, instead of waiting for the filters at the
/// full size.
pub const PREVIEW_DENSITY: f32 = 1.0;
pub const PREVIEW_MIN_PARTS: usize = 8;

/// The process's start, for `ORB_UI_START_STATS` (set by `main`).
pub static PROCESS_START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();

/// `ORB_UI_START_STATS=1` (task-179): prints when the first complete frame was drawn and when
/// the last part reached its full resolution, in ms since the process started.
fn start_stats(what: &str) {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *ON.get_or_init(|| std::env::var_os("ORB_UI_START_STATS").is_some_and(|v| v == "1"))
        && let Some(t0) = PROCESS_START.get()
    {
        eprintln!(
            "start stats: {what} at {:.0} ms",
            t0.elapsed().as_secs_f64() * 1000.0
        );
    }
}

/// The id under which a frame notes that its parts must be rasterized at their full size at
/// once (`--screenshot` takes no preview).
fn no_preview_id() -> egui::Id {
    egui::Id::unique("orb-ui no preview")
}

/// Rasterizes `svg` at `size` pixels as egui_extras' SVG loader does.
fn raster(svg: &[u8], size: [u32; 2]) -> Option<egui::ColorImage> {
    let hint = egui::load::SizeHint::Size {
        width: size[0],
        height: size[1],
        maintain_aspect_ratio: false,
    };
    let options = resvg::usvg::Options::default();
    egui_extras::image::load_svg_bytes_with_size(svg, hint, &options).ok()
}

/// Rasterizes the jobs (svg, size) on `threads` threads, the biggest first.
#[cfg(not(target_arch = "wasm32"))]
fn raster_all(jobs: &[(&'static [u8], [u32; 2])], threads: usize) -> Vec<Option<egui::ColorImage>> {
    let mut order: Vec<usize> = (0..jobs.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse(jobs[i].1[0] * jobs[i].1[1]));
    let images: Vec<std::sync::Mutex<Option<egui::ColorImage>>> =
        jobs.iter().map(|_| Default::default()).collect();
    if threads <= 1 {
        for &i in &order {
            *images[i].lock().unwrap() = raster(jobs[i].0, jobs[i].1);
        }
    } else {
        let next = std::sync::atomic::AtomicUsize::new(0);
        std::thread::scope(|s| {
            for _ in 0..threads.min(jobs.len()) {
                s.spawn(|| {
                    loop {
                        let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(&i) = order.get(k) else {
                            break;
                        };
                        let image = raster(jobs[i].0, jobs[i].1);
                        *images[i].lock().unwrap() = image;
                    }
                });
            }
        });
    }
    images
        .into_iter()
        .map(|m| m.into_inner().unwrap())
        .collect()
}

/// How long after the last change of the panel's pixel size a resize counts as going on: the
/// parts are drawn from the textures of their old size until then (task-179).
pub const RESIZE_SETTLE_S: f64 = 0.3;

#[derive(Clone)]
struct PartTexture {
    handle: egui::TextureHandle,
    source_size: Vec2,
    /// The egui pass it was last drawn in.
    used: u64,
}

/// A part texture not drawn for this many frames is dropped.
pub const PART_TEXTURE_FRAMES: u64 = 120;

impl PartTextures {
    fn id() -> egui::Id {
        egui::Id::unique("orb-ui part textures")
    }

    /// How many part textures the context's map holds (tests).
    pub fn count(ctx: &egui::Context) -> usize {
        ctx.data_mut(|d| {
            d.get_temp_mut_or_default::<PartTextures>(Self::id())
                .map
                .len()
        })
    }

    /// The texture of `key` drawn in pass `pass`, if the map has it. Once per
    /// [`PART_TEXTURE_FRAMES`] passes the textures unused that long are dropped.
    fn get(&mut self, key: &(usize, u32, u32), pass: u64) -> Option<egui::load::SizedTexture> {
        if pass >= self.swept + PART_TEXTURE_FRAMES {
            self.swept = pass;
            self.map.retain(|_, t| t.used + PART_TEXTURE_FRAMES > pass);
        }
        let t = self.map.get_mut(key)?;
        t.used = pass;
        Some(egui::load::SizedTexture::new(t.handle.id(), t.source_size))
    }

    /// The web page: the texture of the part `uri` at the last size rasterized, if it is kept.
    #[cfg(target_arch = "wasm32")]
    fn ready_size(&mut self, uri: usize, pass: u64) -> Option<egui::load::SizedTexture> {
        let &(w, h) = self.ready.get(&uri)?;
        self.get(&(uri, w, h), pass)
    }

    /// The texture of the part `uri` at the size it was last rasterized at, if it is kept.
    fn last_size(&mut self, uri: usize, pass: u64) -> Option<egui::load::SizedTexture> {
        let &(w, h) = self.latest.get(&uri)?;
        self.get(&(uri, w, h), pass)
    }
}

#[cfg(target_arch = "wasm32")]
thread_local! {
    /// The parts the web page has rasterized so far (its loading progress, `orb_ui::web`).
    pub(crate) static RASTERIZED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The part textures waiting to be rasterized (drawn as placeholders until then).
pub fn pending_parts(ctx: &egui::Context) -> usize {
    ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<PartTextures>(PartTextures::id())
            .pending
            .len()
    })
}

/// Rasterizes the part textures the frame drew as placeholders, on all the CPU's cores (one
/// thread where there are no threads, as in a browser), and sets their images. `App::show`
/// calls it at the end of every frame; a frame drawn outside it calls it before its next part.
pub fn flush_part_textures(ctx: &egui::Context) {
    let pending = ctx.data_mut(|d| {
        std::mem::take(
            &mut d
                .get_temp_mut_or_default::<PartTextures>(PartTextures::id())
                .pending,
        )
    });
    if pending.is_empty() {
        return;
    }
    #[cfg(target_arch = "wasm32")]
    flush_slice(ctx, pending);
    #[cfg(not(target_arch = "wasm32"))]
    flush_threads(ctx, pending);
}

/// The web page has one thread: the parts are rasterized a slice per frame (30 ms), so the
/// page stays responsive and its loading screen shows the progress (task-172); the rest wait
/// for the next frame, which is asked for at once.
#[cfg(target_arch = "wasm32")]
fn flush_slice(ctx: &egui::Context, mut pending: Vec<PendingTexture>) {
    let t0 = web_time::Instant::now();
    let mut done = 0;
    while done < pending.len() && t0.elapsed() < std::time::Duration::from_millis(30) {
        let p = &mut pending[done];
        if let Some(image) = raster(p.svg, p.size) {
            p.handle.set(image, p.options);
        }
        done += 1;
    }
    let rest = pending.split_off(done);
    RASTERIZED.with(|n| n.set(n.get() + done));
    let fresh_done = pending.iter().filter(|p| p.fresh).count();
    let fresh_left = rest.iter().filter(|p| p.fresh).count();
    ctx.data_mut(|d| {
        let t = d.get_temp_mut_or_default::<PartTextures>(PartTextures::id());
        for p in &pending {
            t.ready.insert(p.key.0, (p.key.1, p.key.2));
        }
        if !rest.is_empty() {
            t.pending.extend(rest);
        }
    });
    crate::web::redraw_progress(fresh_done, fresh_left);
    if pending_parts(ctx) > 0 {
        ctx.request_repaint();
    }
}

/// [`flush_part_textures`] on all the CPU's cores, with previews (`PREVIEW_DENSITY`).
#[cfg(not(target_arch = "wasm32"))]
fn flush_threads(ctx: &egui::Context, pending: Vec<PendingTexture>) {
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    // Previews when many parts are missing at once (the start, the end of a resize), not for
    // a part or two (a piece of the logo fading in). Where there are no threads (a browser)
    // there is no background refinement either.
    let preview = threads > 1
        && pending.len() > PREVIEW_MIN_PARTS
        && !ctx.data(|d| d.get_temp(no_preview_id()).unwrap_or(false));
    let now: Vec<_> = pending
        .iter()
        .map(|p| (p.svg, p.preview.filter(|_| preview).unwrap_or(p.size)))
        .collect();
    let images = raster_all(&now, threads);
    let mut later = Vec::new();
    for (mut p, image) in pending.into_iter().zip(images) {
        if let Some(image) = image {
            p.handle.set(image, p.options);
        }
        if preview && p.preview.is_some() {
            later.push(p);
        }
    }
    if later.is_empty() {
        return;
    }
    // the full sizes, on a background thread; a texture dropped meanwhile is set for nothing
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let jobs: Vec<_> = later.iter().map(|p| (p.svg, p.size)).collect();
        let images = raster_all(&jobs, threads);
        for (mut p, image) in later.into_iter().zip(images) {
            if let Some(image) = image {
                p.handle.set(image, p.options);
            }
        }
        start_stats("all parts at full resolution");
        ctx.request_repaint();
    });
}

pub(crate) fn paint_part_rotated(ui: &Ui, name: &str, rect: Rect, rot: Option<(f32, Vec2)>) {
    paint_part_in(
        ui,
        art::PartSet::embedded(),
        name,
        rect,
        rot,
        Color32::WHITE,
    );
}

/// The texture of `svg` (whose URI is `uri`) at `pixels`, from the context's map, or a new
/// placeholder whose image `flush_part_textures` rasterizes at the end of the frame. While the
/// window is being resized a missing size is drawn from the part's last texture instead.
pub(crate) fn part_texture(
    ctx: &egui::Context,
    uri: &'static str,
    svg: &'static [u8],
    pixels: Vec2,
    units: Vec2,
    options: egui::TextureOptions,
) -> Option<egui::load::SizedTexture> {
    let pass = ctx.cumulative_pass_nr();
    let (now, max) = ctx.input(|i| (i.time, i.max_texture_side));
    let (until, first) = ctx.data(|d| {
        (
            d.get_temp(resize_id()).unwrap_or(f64::NEG_INFINITY),
            d.get_temp(first_frame_id()).unwrap_or(false),
        )
    });
    let resizing = now < until;
    let key = (uri.as_ptr() as usize, pixels.x as u32, pixels.y as u32);
    let found = ctx.data_mut(|d| {
        let t = d.get_temp_mut_or_default::<PartTextures>(PartTextures::id());
        t.get(&key, pass)
            .or_else(|| resizing.then(|| t.last_size(key.0, pass)).flatten())
    });
    // the web page: a size still waiting for its slice is drawn from the last rasterized one
    #[cfg(target_arch = "wasm32")]
    let found = found.map(|f| {
        ctx.data_mut(|d| {
            let t = d.get_temp_mut_or_default::<PartTextures>(PartTextures::id());
            if t.pending.iter().any(|p| p.handle.id() == f.id) {
                t.ready_size(key.0, pass).unwrap_or(f)
            } else {
                f
            }
        })
    });
    if found.is_some() || first {
        return found;
    }
    // A rect too big (a frame drawn before the window settles, a huge window, a high density)
    // would make a texture wider than the GPU allows, which wgpu refuses with a panic.
    // Rasterize it smaller then and let egui scale the texture up: a part this big is mostly
    // plain fill.
    let size = match capped_hint(pixels, max) {
        Some(egui::load::SizeHint::Size { width, height, .. }) => [width, height],
        _ => [pixels.x.max(1.0) as u32, pixels.y.max(1.0) as u32],
    };
    // dense: a preview at PREVIEW_DENSITY first (`flush_part_textures`)
    let preview = (size[0] as f32 > 1.25 * PREVIEW_DENSITY * units.x).then(|| {
        let p = (units * PREVIEW_DENSITY).round();
        [p.x.max(1.0) as u32, p.y.max(1.0) as u32]
    });
    let blank = egui::ColorImage::filled([1, 1], Color32::TRANSPARENT);
    let handle = ctx.load_texture(uri, blank, options);
    let texture = egui::load::SizedTexture::new(handle.id(), pixels);
    let shown = ctx.data_mut(|d| {
        let t = d.get_temp_mut_or_default::<PartTextures>(PartTextures::id());
        #[cfg(target_arch = "wasm32")]
        let ready = t.ready_size(key.0, pass);
        t.pending.push(PendingTexture {
            #[cfg(target_arch = "wasm32")]
            key,
            #[cfg(target_arch = "wasm32")]
            fresh: ready.is_none(),
            svg,
            size,
            preview,
            handle: handle.clone(),
            options,
        });
        t.map.insert(
            key,
            PartTexture {
                handle,
                source_size: pixels,
                used: pass,
            },
        );
        t.latest.insert(key.0, (key.1, key.2));
        #[cfg(target_arch = "wasm32")]
        let texture = ready.unwrap_or(texture);
        texture
    });
    Some(shown)
}

/// The id under which `App::show` keeps the egui time a resize counts as going on until.
fn resize_id() -> egui::Id {
    egui::Id::unique("orb-ui resize until")
}

/// The id under which `App::show` notes that this is the window's first frame.
fn first_frame_id() -> egui::Id {
    egui::Id::unique("orb-ui first frame")
}

/// The part `name` of `set` painted into `rect` (the control's rectangle; the art reaches its
/// bleed beyond it), turned by `rot` (radians, pivot in the rectangle's fractions) and
/// multiplied by `tint`.
pub fn paint_part_in(
    ui: &Ui,
    set: &art::PartSet,
    name: &str,
    rect: Rect,
    rot: Option<(f32, Vec2)>,
    tint: Color32,
) {
    // A part name no art has (a state the panel does not foresee) draws nothing: it must not
    // close the app (task-156). It is reported once per name.
    let Some(part) = set.part(name) else {
        missing_part(name);
        return;
    };
    // `rect` is the control's rectangle; the art reaches `bleed` panel pixels beyond it.
    let k = rect.width() / part.w.max(f32::EPSILON);
    let art = rect.expand(part.bleed * k);
    // The SVG is rasterized at the art's size in pixels, once per size, as egui_extras' SVG
    // loader does it (`load_svg_bytes_with_size` with the default options); the texture is
    // then found here, not through the loaders (task-153: their lookup and `include_bytes`
    // were most of a part's cost per frame).
    let ctx = ui.ctx();
    let ppp = ui.pixels_per_point();
    let pixels = (art.round_to_pixels(ppp).size() * ppp).round();
    let units = Vec2::new(part.w, part.h) + Vec2::splat(2.0 * part.bleed);
    let linear = egui::TextureOptions::LINEAR;
    let Some(texture) = part_texture(ctx, part.uri, part.svg, pixels, units, linear) else {
        return;
    };
    let mut image = Image::from_texture(texture)
        .fit_to_exact_size(art.size())
        .tint(tint);
    if let Some((angle, origin)) = rot {
        // the pivot is given in the control's rectangle; the image is the art's
        let b = part.bleed;
        let pivot = Vec2::new(
            (origin.x * part.w + b) / (part.w + 2.0 * b),
            (origin.y * part.h + b) / (part.h + 2.0 * b),
        );
        image = image.rotate(angle, pivot);
    }
    image.paint_at(ui, art);
}

impl App {
    /// Asks for the open window `id` (an `egui::Window` of the one viewport, Middle order) to
    /// come to the front at the end of this frame: its command was chosen while it is open.
    /// Its place, size and contents stay (task-283).
    pub(crate) fn raise_window(&mut self, id: egui::Id) {
        if !self.to_front.contains(&id) {
            self.to_front.push(id);
        }
    }

    fn raise_windows(&mut self, ctx: &egui::Context) {
        for id in self.to_front.drain(..) {
            ctx.move_to_top(egui::LayerId::new(egui::Order::Middle, id));
        }
    }

    /// Reports once, in the message box, that the sound has stopped for good (the rule of
    /// `orb_player::output::Health`); a transient stream error that the sound survives is only
    /// logged by the stream. It runs on every frame, so a device lost while the UI is idle is
    /// reported on the next frame it repaints.
    #[cfg(not(target_arch = "wasm32"))]
    fn check_audio(&mut self, ctx: &egui::Context) {
        // the owner of the stream (task-191): it reopens on the new default device or after a
        // lost one, and says what it did
        if let Some(c) = &mut self.audio {
            let events = c.poll();
            // a lost device and a changed system default are looked for once a second while a
            // stream is open, also while nothing else makes the window repaint; without one
            // (a refused open) the controller's retry is looked at every two seconds
            ctx.request_repaint_after(Duration::from_secs(if c.is_open() { 1 } else { 2 }));
            self.audio_events(events);
            return;
        }
        if self.audio_reported {
            return;
        }
        if let Some(why) = self.audio_health.as_ref().and_then(|h| h.failure()) {
            self.audio_reported = true;
            self.fail(format!("Audio output: {why}"));
        }
    }

    /// The web page's audio (task-172, `docs/web.md`): the worklet's errors (a malformed
    /// message, a panic of its module) are shown once, in the message box; its output is silent
    /// from then on.
    #[cfg(target_arch = "wasm32")]
    fn check_audio(&mut self, _ctx: &egui::Context) {
        let Some(link) = &mut self.link else {
            return;
        };
        let errors = link.player().take_errors();
        if !errors.is_empty() && !self.audio_reported {
            self.audio_reported = true;
            self.fail(format!("Audio output: {}", errors.join("; ")));
        }
    }

    /// Draws the whole panel in the free area of `ui` and handles the input.
    pub fn show(&mut self, ui: &mut Ui) {
        // what the settings found when they were read or written (task-289)
        if let Some(e) = self.settings.load_error.take() {
            self.fail(e);
        }
        if let Some(n) = self.settings.notice.take() {
            self.status = Some(n);
        }
        self.check_audio(ui.ctx());
        // The theme is always dark (task-127): the colors of the windows assume it. Set on
        // every frame, so a system theme that changes at run time cannot switch it back.
        if ui.ctx().options(|o| o.theme_preference) != egui::ThemePreference::Dark {
            ui.ctx().set_theme(egui::ThemePreference::Dark);
        }
        // a frame drawn outside `show` may have left part textures to rasterize
        flush_part_textures(ui.ctx());
        // a plugin's editor: the plugin's song when it changed (task-201)
        self.embed_refresh();
        let mut avail = ui.ctx().content_rect();
        if self.menu {
            // the panel takes the window below the menu bar
            avail.min.y += MENU_H;
        }
        let ppp = ui.ctx().pixels_per_point();
        // the classic theme shows the classic skin
        self.apply_theme();
        // the modular rack's runtime skin (Module 5, Passo 1): the modern skin is rebuilt
        // from the base table plus one band per module when the rack changed
        #[cfg(feature = "rack-modular")]
        self.rebuild_rack_skin();
        let skin = self.skin.clone();
        // a plugin's panel keeps a margin of desk on each side (task-234)
        let area = if self.is_plugin() {
            crate::embed::panel_area(ui.ctx().content_rect())
        } else {
            avail
        };
        // The tall panel: when the area is taller than the panel's aspect the rows
        // grow to fill it (a portrait phone, a tall standalone window): each row
        // stretches vertically to fill the height, no gap between the machines, the
        // width's scale still rules, so no control is cut. A skin that does not
        // stretch (the classic's bitmaps) keeps its letterbox, and the crossfade
        // stretches both skins alike so they stay aligned.
        let tall = tall_height(area.size(), skin.layout().size);
        // The tall fit stretches the base five rows only: with modules the bands would
        // not follow, so the rack keeps its letterbox (Module 5, Passo 1; without the
        // flag there are no bands to follow). A collapsed row's bar would not follow
        // either, so the fit is off while anything is collapsed (Module 5, Passo 3).
        // A dedicated band would not follow either, so the fit is off while any
        // instrument has one (Module 5, Passo 5).
        #[cfg(feature = "rack-modular")]
        let stretchable =
            self.modules.is_empty() && self.collapsed.is_empty() && self.dedicated_fx.is_empty();
        #[cfg(not(feature = "rack-modular"))]
        let stretchable = true;
        let skin = if tall > skin.layout().size.y && stretchable {
            self.tall_skin(&skin, tall).unwrap_or(skin)
        } else {
            skin
        };
        // The crossfade's modern skin (task-268), stretched like the main view when a
        // switch is in progress, so the two skins stay aligned; the main skin already
        // is it when the target is modern. None when no switch is in progress.
        let fade_modern = self.fade.is_some().then(|| {
            if self.theme() == crate::settings::Theme::Modern {
                skin.clone()
            } else {
                let modern: Arc<dyn Skin> = crate::skin::svg::modern();
                if tall > modern.layout().size.y {
                    self.tall_skin(&modern, tall).unwrap_or(modern)
                } else {
                    modern
                }
            }
        });
        let layout = skin.layout();
        let view = View::fit_size(area, ppp, layout.size);
        // The focus mode's double-click: a row opens alone (its skin is built from the
        // rack's), a double-click again closes it.
        self.focus_toggle(ui, &view, layout, &skin);
        // The focus mode: only the focused row is shown, big, on the desk; the rack
        // returns as it was. A skin that cannot focus (the classic's bitmaps, after a
        // theme switch while focused) leaves the focus and the rack shows instead.
        let mut focus_skin: Option<Arc<dyn Skin>> = None;
        if let Some(row) = self.focus {
            match self.focus_skin(&skin, row) {
                Some(f) => focus_skin = Some(f),
                None => self.focus = None,
            }
        }
        let (skin, layout, view) = match &focus_skin {
            Some(focused) => {
                let layout = focused.layout();
                (
                    focused.clone(),
                    layout,
                    View::fit_size(area, ppp, layout.size),
                )
            }
            None => (skin.clone(), layout, view),
        };
        let now = ui.input(|i| i.time);
        self.track_resize(ui.ctx(), view.scale * ppp, now);
        // the desk and the panel's shadows, around any skin
        crate::backdrop::paint(ui, avail, &view, layout.size);
        self.panel.held = None;

        // While the file browser, the prompt or the error box is open the panel takes no keys
        // and no clicks of its own.
        if self.is_plugin() {
            // a plugin's editor has no keyboard at all (task-201): the host keeps its keys
            self.holds.clear();
            if self.browser.is_none() && !self.asking() && !self.error_open() {
                self.focus_click(ui, &view, layout);
            }
        } else if self.browser.is_none() && !self.asking() && !self.error_open() {
            // a shortcut does what its menu item does (the web's File > Open is the browser's
            // picker, task-172)
            if shortcuts::consume(ui, &shortcuts::NEW) {
                self.command(Cmd::New);
            } else if shortcuts::consume(ui, &shortcuts::OPEN_COLLECTION) {
                // the web's File > Open from Collection... (task-324); natively nothing, but the
                // key is taken and is not Open
                self.command(Cmd::OpenCollection);
            } else if shortcuts::consume(ui, &shortcuts::OPEN_RANDOM) {
                // the web's File > Open Random from Collection (task-326); natively nothing
                self.command(Cmd::OpenRandom);
            } else if shortcuts::consume(ui, &shortcuts::OPEN) {
                self.command(Cmd::Open);
            } else if !self.is_plugin() && shortcuts::consume(ui, &shortcuts::SAVE) {
                self.command(Cmd::Save);
            } else if shortcuts::consume(ui, &shortcuts::MODS_INFO) {
                // Mods > Info (task-336); it needs no song
                self.show_mod_info();
            } else if shortcuts::consume(ui, &shortcuts::INFO) {
                // File > Info (task-310); nothing without a song, as the item is disabled
                if self.link.is_some() {
                    self.show_info();
                }
            } else {
                // Ctrl/Cmd+F and +G: the Options menu's two keyboard modes.
                if shortcuts::consume(ui, &shortcuts::KEYS_SYNTH) {
                    self.key_mode = KeyMode::Synth;
                }
                if shortcuts::consume(ui, &shortcuts::KEYS_PATTERNS) {
                    self.key_mode = KeyMode::Patterns;
                }
                // Ctrl/Cmd+E: the focused row's pattern editor, Edit > 303, 808 or 909 Pattern
                // Editor... (tasks 274, 280 and 281)
                if shortcuts::consume(ui, &shortcuts::PATTERN_EDITOR) {
                    self.open_focused_editor();
                }
                if ui.ctx().text_edit_focused() {
                    // typing in a text field (File > Info, task-117): the other keys are the
                    // field's, not the panel's
                    self.holds.clear();
                } else {
                    self.pattern_keys(ui);
                    self.keyboard(ui);
                }
                self.focus_click(ui, &view, layout);
            }
        } else {
            self.holds.clear();
        }

        // All the panel's input first, through the one controller on the skin's layout, then
        // The 3-M4T1C row: its events (the link hands them back), the decode worker's
        // answer, then the settings box the row's state builds.
        self.studio_frame();
        // the skin draws the state (task-266).
        // the rack menu's hit areas (Module 5, Passo 2): the background and the module
        // bands go UNDER the controls, so a right-click on a control opens no menu
        // (Decide 2) and a right-click on empty panel space opens the rack's; the
        // areas are installed before `panel_input` because egui gives the click to
        // the widget added last — the plan's "after panel_input" would put the
        // background on top and steal every control's click
        #[cfg(feature = "rack-modular")]
        self.rack_menu_hits.clear();
        #[cfg(feature = "rack-modular")]
        if self.focus.is_none() && self.browser.is_none() && !self.asking() && !self.error_open() {
            self.rack_background_input(ui, &view, layout);
        }
        let pressed = self.panel_input(ui, &view, layout);
        let lit = self.note_lights(ui, now);
        if layout.logo.is_some() && self.logo_anim && self.logo_start.is_none() {
            // once per app start, from the first frame the logo is drawn
            self.logo_start = Some(now);
        }
        let logo_t = logo_anim::time_now(now, self.logo_start.filter(|_| self.logo_anim));
        // (during a fade the modern skin is drawn under the classic one, so the picture
        // stays in the frame, task-268)
        let splash = if self.fade.is_some() || layout.controls.iter().any(|c| c.kind == "modview") {
            self.panel_splash_texture(ui.ctx())
        } else {
            None
        };
        self.splash_in_frame = splash.as_ref().map(|t| t.size());
        // the crossfade's alpha of this frame and the classic skin it fades (task-268)
        let fading = match (self.fade.as_mut(), self.classic.as_ref()) {
            (Some(fade), Some(classic)) => Some((fade.alpha(now), classic.clone())),
            _ => None,
        };
        {
            let hidden = |id: &str| self.hidden(id);
            let frame = Frame {
                panel: &self.panel,
                lfo_arc: &|id| self.lfo_arc(id),
                pressed: &pressed,
                now,
                lit: &lit,
                plugin: self.is_plugin(),
                hidden: &hidden,
                logo_t,
                mod_name: &self.doc.mod_name,
                splash: splash.as_ref(),
                wave: self.wave_for_paint(),
                wave_slices: self.panel.sampler_wave_slices(),
                wave_region: self.panel.sampler_wave_region(),
            };
            if self.focus.is_none()
                && let Some((alpha, classic)) = &fading
            {
                // The crossfade (task-268): the modern skin, then the classic image over it.
                // Both are live; the desk and the shadows above are the target skin's. The
                // modern skin is the stretched one when the window is tall, so it stays
                // aligned with the main view.
                let modern = fade_modern.as_ref().expect("a switch is in progress");
                let mview = View::fit_size(area, ppp, modern.layout().size);
                modern.paint(ui, &mview, &frame);
                let cview = View::fit_size(area, ppp, classic.layout().size);
                classic.paint_over(ui, &cview, &frame, *alpha);
                ui.ctx().request_repaint();
            } else {
                // in focus the crossfade stays out: only the focused row is drawn
                skin.paint(ui, &view, &frame);
            }
        }
        // The GENERATE menu, above the panel and after its controls (a press of the RNDM
        // button has already opened or closed it this frame).
        self.generate_ui(ui, &view, layout);
        // The focus mode's way back: a button at the desk's top-left, below the menu
        // bar, never over the module (the module is centered; the button sits in the
        // desk above it).
        if self.focus.is_some() {
            let rect =
                Rect::from_min_size(avail.min + Vec2::new(12.0, 12.0), Vec2::new(96.0, 28.0));
            self.focus_back = Some(rect);
            if ui.put(rect, egui::Button::new("‹ Back")).clicked() {
                self.focus = None;
            }
        } else {
            self.focus_back = None;
        }
        self.overlay_alpha = match &fading {
            Some((alpha, _)) => *alpha,
            None => f32::from(self.theme() == crate::settings::Theme::Classic),
        };
        if self.fade.is_some_and(|f| f.done(now)) {
            let to = self.fade.take().map_or(0.0, |f| f.to);
            if to == 0.0 {
                self.classic = None;
            }
            self.overlay_alpha = to;
        }
        // a plugin's LEDs, menus and resize corner (task-201)
        self.plugin_ui(ui, &view, layout.size, now);

        // Send what was done, take what the engine did (the panel follows playback).
        self.note_edits();
        // a key pressed in pitch mode is heard while the song is stopped (audition.rs)
        self.audition_step();
        #[cfg(not(target_arch = "wasm32"))]
        let mut midi_err: Option<String> = None;
        if let Some(link) = &mut self.link {
            let before = link.recorded_revision();
            // MIDI input (task-188, task-184): drain the port, run the router (Standard Mapping
            // and/or MIDI Clock) against the snapshot, and send the resulting Commands to the
            // engine as the panel's own. The master clock bytes go out over the output port
            // inside `tick`. Applied before `sync` so the panel follows this frame's moves.
            #[cfg(not(target_arch = "wasm32"))]
            if let Some(midi) = self.midi.as_mut() {
                let snap = *link.player().snapshot();
                let cmds = midi.tick(&snap);
                if !cmds.is_empty() {
                    link.send(cmds);
                }
                if let Some(e) = midi.error.take() {
                    midi_err = Some(e);
                }
            }
            link.sync(&mut self.panel);
            // a plugin's Play light is its preview, not the engine's play state: the host's
            // transport does not light it (task-217)
            if let Some(on) = self.plugin.as_ref().and_then(|p| p.embed.previewing()) {
                self.panel.transport.playing = on;
            }
            // a merge of the recording changed the song's tracks: an edit
            self.doc.modified |= link.recorded_revision() != before;
            // The repaint rule (task-153, docs/ui_spec.md section 16): at the meter rate while
            // the engine's side of the panel moves, else not at all (input repaints). Without
            // a working audio stream the snapshot never moves.
            // (a plugin's engine runs in the host)
            #[cfg(not(target_arch = "wasm32"))]
            let sound = (self.audio_health.is_some() && !self.audio_reported)
                || self.audio.as_ref().is_some_and(|c| c.is_open())
                || self.plugin.is_some();
            // the web page's worklet plays while the page is open (its errors: `check_audio`)
            #[cfg(target_arch = "wasm32")]
            let sound = !self.audio_reported;
            if sound && link.moving(&self.panel) {
                ui.ctx().request_repaint_after(METER_FRAME);
            }
        }
        // the LFOs move their knobs' values in the engine, after the panel took the
        // engine's (the ORB-338X fork's `lfo.rs`)
        self.lfo_step(ui.ctx(), now);
        // a MIDI port error from this frame's tick, shown once (deferred so it does not borrow
        // self while the link is held above)
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(e) = midi_err {
            self.fail(e);
        }
        // the 303's lit note in pitch mode goes out by itself
        if let Some(t) = self.panel.next_change(now) {
            ui.ctx()
                .request_repaint_after(Duration::from_secs_f64(t - now));
        }
        self.status_bar(ui);
        let ctx = ui.ctx().clone();
        // before everything that takes keys, which it takes away (the box is drawn above all)
        self.error_box_ui(&ctx);
        if self.menu {
            self.menu_bar(ui);
        }
        self.browse(&ctx);
        self.prompt_ui(&ctx);
        self.init_song_ui(&ctx);
        self.info_ui(&ctx);
        self.pattern_editors_ui(&ctx);
        self.drum_editors_ui(&ctx);
        self.about_ui(&ctx);
        self.key_help_ui(&ctx);
        #[cfg(not(target_arch = "wasm32"))]
        self.audio_ui(&ctx);
        self.plugin_usage_ui(&ctx);
        self.routing_ui(&ctx);
        self.mod_info_ui(&ctx);
        #[cfg(target_arch = "wasm32")]
        self.web_download_ui(&ctx);
        self.raise_windows(&ctx);
        self.poll_export(&ctx);
        if let Some(text) = self.clip_text.take() {
            ctx.copy_text(text);
        }
        self.update_title(&ctx);
        self.close_if_allowed(&ctx);
        // the part textures this frame drew as placeholders, rasterized together
        flush_part_textures(&ctx);
        // radio mode of the standalone app (task-339): the downloads land, the song
        // plays, the next one opens at the loop end; nothing in the plugin
        #[cfg(not(target_arch = "wasm32"))]
        self.radio_frame();
        self.shown += 1;
        if self.shown == 2 {
            // the first frame draws no part (`track_resize`): the second is the first complete
            start_stats("first complete frame");
        }
    }

    /// Notes a change of the panel's pixel scale (a resize, a move to another display): until
    /// it has not changed for `RESIZE_SETTLE_S`, a part missing at the new size is drawn from
    /// its texture at the old size, and the frame after the settling rasterizes the new size.
    ///
    /// The window's first frame rasterizes nothing: eframe draws it before the window has its
    /// size (a content area of 20000 x 20000 points was seen on macOS, task-179), and the
    /// filtered parts at that size took seconds. It draws the desk only and asks for the next
    /// frame at once.
    fn track_resize(&mut self, ctx: &egui::Context, px_scale: f32, now: f64) {
        let first = self.last_px_scale.is_none();
        if self
            .last_px_scale
            .is_some_and(|s| (s - px_scale).abs() > 1e-4)
        {
            self.resize_until = now + RESIZE_SETTLE_S;
        }
        self.last_px_scale = Some(px_scale);
        let until = self.resize_until;
        let shot = self.shot.is_some();
        ctx.data_mut(|d| {
            d.insert_temp(resize_id(), until);
            d.insert_temp(first_frame_id(), first);
            // a screenshot takes the parts at their full size, no preview
            d.insert_temp(no_preview_id(), shot);
        });
        if first {
            ctx.request_repaint();
        } else if now < until {
            ctx.request_repaint_after(Duration::from_secs_f64(until - now));
        }
    }

    /// The Edit menu's keys: Ctrl/Cmd+Z and +D, and egui's Cut, Copy and Paste events
    /// (docs/ui_spec.md section 16). A Cut or Copy while a window's text is selected is the
    /// text's.
    fn pattern_keys(&mut self, ui: &Ui) {
        if shortcuts::consume(ui, &shortcuts::UNDO) {
            self.command(Cmd::Undo);
        }
        if shortcuts::consume(ui, &shortcuts::DUPLICATE) {
            self.command(Cmd::DuplicatePattern);
        }
        let text_selected = ui
            .ctx()
            .plugin_opt::<LabelSelectionState>()
            .is_some_and(|s| s.lock().has_selection());
        for e in ui.input(|i| i.events.clone()) {
            match e {
                egui::Event::Cut if !text_selected => self.command(Cmd::CutPattern),
                egui::Event::Copy if !text_selected => self.command(Cmd::CopyPattern),
                egui::Event::Paste(text) => self.paste_text(&text),
                _ => {}
            }
        }
    }

    /// The splash picture of the kit that plays, as a texture (cached per kit, shared by the
    /// 808's mod window and Mods > Info); None when there is none.
    pub(crate) fn splash_texture(&mut self, ctx: &egui::Context) -> Option<egui::TextureHandle> {
        if self.splash.as_ref().is_none_or(|(k, _)| *k != self.doc.kit) {
            let tex = crate::session::splash_image(&self.doc.kit)
                .map(|c| ctx.load_texture("mod-splash", c, egui::TextureOptions::LINEAR));
            self.splash = Some((self.doc.kit.clone(), tex));
        }
        self.splash.as_ref().and_then(|(_, t)| t.clone())
    }

    /// The picture of the 808's mod window: the splash of the kit that plays, or the embedded
    /// standard mod's when the kit has none or it does not decode (task-309). Mods > Info uses
    /// [`App::splash_texture`] and still says the mod has none.
    pub(crate) fn panel_splash_texture(
        &mut self,
        ctx: &egui::Context,
    ) -> Option<egui::TextureHandle> {
        if let Some(t) = self.splash_texture(ctx) {
            return Some(t);
        }
        self.standard_splash
            .get_or_insert_with(|| {
                crate::session::splash_image(&orb_cli::mods::Kit::Standard)
                    .map(|c| ctx.load_texture("standard-splash", c, egui::TextureOptions::LINEAR))
            })
            .clone()
    }

    /// With `--screenshot`: after a few frames (the SVGs are loaded and rasterized) save the
    /// window to the file and quit. Each frame of the window calls it after [`App::show`].
    pub fn screenshot(&mut self, ctx: &egui::Context) {
        let Some(shot) = &mut self.shot else {
            return;
        };
        shot.frames += 1;
        ctx.request_repaint();
        if shot.frames == 8 && !shot.requested {
            shot.requested = true;
            let path = shot.path.clone();
            ctx.request_screenshot(Box::new(move |image: std::sync::Arc<egui::ColorImage>| {
                save_png(&path, &image).expect("writing the screenshot");
                crate::crash::end_process(0);
            }));
        }
    }
}

/// Saves an egui screenshot as a PNG (`--screenshot`).
pub fn save_png(path: &PathBuf, image: &egui::ColorImage) -> Result<(), image::ImageError> {
    let [w, h] = image.size;
    let mut raw = Vec::with_capacity(w * h * 4);
    for p in &image.pixels {
        raw.extend_from_slice(&p.to_array());
    }
    image::save_buffer(path, &raw, w as u32, h as u32, image::ColorType::Rgba8)
}

/// The wave screen's peak envelope: 256 buckets of the frame peak, normalized to the
/// loudest bucket.
fn envelope_of(frames: &[[f32; 2]]) -> Vec<f32> {
    const N: usize = 256;
    let mut out = vec![0.0f32; N];
    if frames.is_empty() {
        return out;
    }
    let per = frames.len().div_ceil(N);
    let mut peak = 0.0f32;
    for (i, bucket) in out.iter_mut().enumerate() {
        let s = &frames[i * per..((i + 1) * per).min(frames.len())];
        let m = s
            .iter()
            .fold(0.0f32, |a, f| a.max(f[0].abs().max(f[1].abs())));
        *bucket = m;
        peak = peak.max(m);
    }
    if peak > 0.0 {
        for b in &mut out {
            *b = (*b / peak).min(1.0);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Panel;

    /// A channel with no plate on has no dedicated rack, and turning an amount
    /// knob alone does not make one: the plate is off.
    #[test]
    fn a_channel_with_no_plate_on_has_no_rack() {
        let mut app = App::new(Panel::new(), None);
        assert!(app.dedicated_specs_fixed().is_empty());
        app.panel.set_fader("fx_tb303_1_pcf.amt", 500);
        app.panel.set_knob("fx_tb303_1_dist.amount", 800);
        assert!(app.dedicated_specs_fixed().is_empty());
    }

    /// A label click puts its channel's rack in the settings box, with the MIX
    /// knob's amount; the other channel has no rack, and a second click takes
    /// the rack away.
    #[test]
    fn a_label_click_puts_its_channel_rack_in_the_box() {
        let mut app = App::new(Panel::new(), None);
        app.panel.press("mix303_1.pcf_label", 0.0);
        let specs = app.dedicated_specs_fixed();
        assert_eq!(specs.len(), 1);
        assert_eq!(specs[0].owner, orb_engine::studio::DedicatedOwner::Fixed(0));
        assert!(specs[0].settings.pcf.enabled);
        assert!(!specs[0].settings.delay.enabled);
        assert!(!specs[0].settings.dist.enabled);
        assert!(!specs[0].settings.comp.enabled);
        // the amount comes from the MIX knob (the demo's full amount)
        assert_eq!(specs[0].settings.pcf.amt, 1.0);
        app.panel.press("mix303_1.pcf_label", 0.0);
        assert!(app.dedicated_specs_fixed().is_empty());
    }

    /// The current song's GENERATE settings come with it: the RGEN chunk's SOLO
    /// and MUTE land on the panel, and an OGEN chunk wins over the RGEN chunk.
    #[test]
    fn the_song_gen_state_comes_with_it() {
        let mut app = App::new(Panel::new(), None);
        let mut state = crate::rgen::GenState::default();
        state.solo = [false, true, false, false];
        state.mute = [true, false, false, false];
        let mut song = rbs::Song::empty();
        song.rgen = Some(rbs::Rgen {
            lines: crate::rgen::encode(&state),
        });
        app.doc.source = song;
        app.apply_song_gen_state();
        assert_eq!(app.panel.solo, [false, true, false, false]);
        assert_eq!(app.panel.mute, [true, false, false, false]);
        // the toggles follow: channel 2 soloed, channel 1 muted
        assert!(app.panel.toggle_on("mixer2.mute"));
        assert!(!app.panel.toggle_on("mixer1.mute"));
        // an OGEN chunk wins over the RGEN chunk, and its kept lines stay
        let mut ogen_state = crate::rgen::GenState::default();
        ogen_state.solo = [true, false, false, false];
        let ogen = crate::rbsx::Ogen {
            version: 2,
            extra: vec!["sub=1".to_string()],
        };
        crate::rbsx::attach(&mut app.doc.source, &ogen_state, Some(&ogen));
        app.apply_song_gen_state();
        assert_eq!(app.panel.solo, [true, false, false, false]);
        assert_eq!(app.panel.mute, [false; 4]);
        assert_eq!(
            app.ogen.as_ref().map(|o| o.extra.clone()),
            Some(vec!["sub=1".to_string()])
        );
    }
}
