//! MIDI remote control on the panel (task-182): a byte stream through the Standard Mapping
//! (`orb_player::midi`), its commands through the link to a real player, and the panel shows
//! the values as it shows a mouse change. Headless; the test drives the audio callback itself.

use std::sync::Arc;

use orb_engine::tables::Tables;
use orb_player::midi::{StandardMapping, Timed};
use orb_player::{Audio, CALL_FRAMES};
use orb_ui::link::Link;
use orb_ui::model::Panel;

struct Harness {
    link: Link,
    audio: Audio,
    panel: Panel,
    midi: StandardMapping,
}

impl Harness {
    fn new() -> Self {
        let (link, audio) = Link::new(
            Arc::new(Tables::new()),
            Some(rbm::standard::builtin_samples()),
        );
        let mut h = Harness {
            link,
            audio,
            panel: Panel::new(),
            midi: StandardMapping::new(),
        };
        h.calls(2);
        h
    }

    /// Runs `n` engine calls, then a UI turn that takes the snapshot into the panel and the
    /// mapping.
    fn calls(&mut self, n: usize) {
        let mut out = vec![0i16; 2 * CALL_FRAMES];
        for _ in 0..n {
            self.audio.render_i16(&mut out);
        }
        self.link.sync(&mut self.panel);
        self.midi.follow(self.link.player().snapshot());
    }

    /// Feeds `bytes` to the mapping and sends its commands.
    fn midi(&mut self, bytes: &[u8]) {
        let mut out = vec![];
        self.midi.feed(0, bytes, &mut out);
        let commands = out.iter().filter_map(|t: &Timed<_>| t.event.command());
        self.link.send(commands.collect::<Vec<_>>());
        self.calls(2);
    }
}

#[test]
fn midi_controls_show_on_the_panel() {
    let mut h = Harness::new();
    // a 303 knob, the 808 shared-slot switch, a 909 knob, a mixer fader, the delay steps
    h.midi(&[0xB0, 25, 100, 46, 127, 83, 33, 14, 90, 100, 127]);
    let p = &h.panel;
    assert_eq!(p.value("tb303_1.cutoff"), Some(100));
    assert_eq!(p.value("tr808.slot3_switch"), Some(1));
    assert_eq!(p.value("tr909.hh_level"), Some(33));
    assert_eq!(p.value("mixer2.level"), Some(90));
    assert_eq!(p.value("delay.steps"), Some(32));

    // the knob moves, as for a mouse change: the position follows the value
    h.midi(&[0xB0, 25, 10]);
    assert_eq!(h.panel.value("tb303_1.cutoff"), Some(10));

    // a toggle note: the delay's on switch, twice
    let on = h.panel.value("delay.on").unwrap();
    h.midi(&[0x90, 75, 100]);
    assert_eq!(h.panel.value("delay.on"), Some(1 - on));
    h.midi(&[0x90, 75, 100]);
    assert_eq!(h.panel.value("delay.on"), Some(on));
}

#[test]
fn midi_pattern_selection_shows_on_the_panel() {
    let mut h = Harness::new();
    // 808: bank C (note 41), pattern 4 (note 46) = 19
    h.midi(&[0x90, 41, 100, 0x90, 46, 100]);
    assert_eq!(h.panel.rows[2].pattern, 19);
    assert_eq!(h.panel.rows[2].bank, 2);
    // the 909's on/off switch
    let on = h.panel.rows[3].enabled;
    h.midi(&[0x90, 51, 100]);
    assert_eq!(h.panel.rows[3].enabled, !on);
}

/// MIDI standalone R1, step 2: the runtime turns device-channel notes into the player's
/// live-note commands — `Command::Note` for the fixed devices, `Command::ModuleMidi` for
/// the sampler when its module id is known — and drops the sampler's notes without one.
#[test]
fn midi_runtime_translates_live_notes_to_commands() {
    use orb_engine::song::Device;
    use orb_player::Command;
    use orb_ui::midi::MidiRuntime;
    use orb_ui::settings::MidiSettings;

    let mut h = Harness::new();
    let mut runtime = MidiRuntime::new();
    runtime.configure(&MidiSettings::default());
    runtime.set_sampler_module(Some(7));
    runtime.feed(0, &[0x90, 60, 100, 0x94, 36, 90, 0x80, 60, 0]);
    let snap = *h.link.player().snapshot();
    let cmds = runtime.tick(&snap);
    assert!(
        cmds.iter().any(|c| matches!(
            c,
            Command::Note {
                device: Device::Tb303_1,
                note: 60,
                velocity: 100,
            }
        )),
        "channel 1 note-on plays 303-1"
    );
    assert!(
        cmds.iter().any(|c| matches!(
            c,
            Command::Note {
                device: Device::Tb303_1,
                note: 60,
                velocity: 0,
            }
        )),
        "the note-off is a velocity-0 note"
    );
    assert!(
        cmds.iter()
            .any(|c| matches!(c, Command::ModuleMidi { module: 7, .. })),
        "channel 5 goes to the sampler module"
    );

    // without a sampler module the sampler's notes are dropped, the fixed ones still play
    let mut runtime = MidiRuntime::new();
    runtime.configure(&MidiSettings::default());
    runtime.feed(0, &[0x94, 36, 90, 0x90, 60, 100]);
    let snap = *h.link.player().snapshot();
    let cmds = runtime.tick(&snap);
    assert!(
        cmds.iter()
            .all(|c| !matches!(c, Command::ModuleMidi { .. })),
        "no sampler module, no ModuleMidi"
    );
    assert!(
        cmds.iter().any(|c| matches!(
            c,
            Command::Note {
                device: Device::Tb303_1,
                ..
            }
        )),
        "303-1 still plays"
    );
}

#[test]
fn midi_window_opens_from_the_menu_command() {
    use eframe::egui::{self, Modifiers, Pos2, RawInput, Rect, Vec2};
    use orb_ui::app::App;
    use orb_ui::layout::{PANEL_H, PANEL_W};
    use orb_ui::menu::Cmd;
    use orb_ui::midi::MidiRuntime;

    let (link, _audio) = Link::new(
        Arc::new(Tables::new()),
        Some(rbm::standard::builtin_samples()),
    );
    let mut app = App::with_link(Panel::new(), link, None);
    app.midi = Some(MidiRuntime::new());
    app.command(Cmd::MidiSettings);
    assert!(app.midi_is_open(), "the menu command opens the MIDI window");
    // headless frames draw the window: its title and sections show as text shapes
    let ctx = egui::Context::default();
    egui_extras::install_image_loaders(&ctx);
    let mut shown = Vec::new();
    for _ in 0..2 {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(PANEL_W, PANEL_H))),
            time: Some(0.016),
            events: vec![egui::Event::ModifiersChanged(Modifiers::NONE)],
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| app.show(ui));
        out.textures_delta.clear();
        shown = out
            .shapes
            .iter()
            .filter_map(|c| match &c.shape {
                egui::Shape::Text(t) => Some(t.galley.text().to_string()),
                _ => None,
            })
            .collect();
    }
    for needle in ["MIDI", "Ports", "Sync", "Remote", "Learn"] {
        assert!(
            shown.iter().any(|t| t.contains(needle)),
            "the window shows {needle}: {shown:?}"
        );
    }
}
