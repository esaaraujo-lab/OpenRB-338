//! Options > MIDI... (task-195): the standalone app's MIDI settings window — ports, sync,
//! the mapping channel, Learn and the adaptive anchors (D2, D5–D8).

use egui::{ComboBox, Context, DragValue, Id, Key, Modifiers};
use orb_engine::song::Device;
use orb_player::midi::{LearnTarget, LearnedBinding, LearnedTarget, LiveDevice};

use crate::app::App;
use crate::layout::DIALOG_MARGIN;
use crate::link::controls;
use crate::midi::MidiRuntime;
use crate::settings::{MidiSettings, device_name};

/// The id of the window of an open (`App::midi_serial`).
pub fn midi_window_id(serial: u32) -> Id {
    Id::unique(("orb_midi_window", serial))
}

/// The five devices a note can anchor to, in channel order (D2).
const LIVE_DEVICES: [LiveDevice; 5] = [
    LiveDevice::Tb303_1,
    LiveDevice::Tb303_2,
    LiveDevice::Tr808,
    LiveDevice::Tr909,
    LiveDevice::Sampler,
];

/// A live device's name for the window.
fn live_device_name(device: LiveDevice) -> &'static str {
    match device {
        LiveDevice::Tb303_1 => "303-1",
        LiveDevice::Tb303_2 => "303-2",
        LiveDevice::Tr808 => "808",
        LiveDevice::Tr909 => "909",
        LiveDevice::Sampler => "Sampler",
    }
}

/// Whether Learn binds a knob, a button or a note anchor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LearnKind {
    Knob,
    Button,
    Anchor,
}

/// What the window remembers between frames: the Learn target the user picked.
#[derive(Clone, Debug)]
pub struct MidiUi {
    /// Whether Learn binds a knob, a button or a note anchor.
    learn_kind: LearnKind,
    /// The device the Param target binds to.
    param_device: Device,
    /// The control the Param target binds to (a name of [`controls`]).
    param_control: String,
    /// The device the Anchor target binds to.
    anchor_device: LiveDevice,
    /// The learnable controls, by device: (device, [(name, ctrl)]), names sorted.
    controls: Vec<(Device, Vec<(String, u8)>)>,
}

impl Default for MidiUi {
    fn default() -> Self {
        let controls = learnable_controls();
        let (param_device, param_control) = controls
            .first()
            .and_then(|(d, cs)| cs.first().map(|(n, _)| (*d, n.clone())))
            .unwrap_or((Device::Tb303_1, String::new()));
        Self {
            learn_kind: LearnKind::Knob,
            param_device,
            param_control,
            anchor_device: LiveDevice::Tb303_1,
            controls,
        }
    }
}

/// The learnable controls, by device: the panel's controls ([`controls`]) inverted, devices
/// sorted by name and each device's controls sorted by name.
fn learnable_controls() -> Vec<(Device, Vec<(String, u8)>)> {
    let mut by_device: Vec<(Device, Vec<(String, u8)>)> = Vec::new();
    for (name, (device, ctrl)) in controls() {
        match by_device.iter_mut().find(|(d, _)| *d == device) {
            Some((_, cs)) => cs.push((name, ctrl)),
            None => by_device.push((device, vec![(name, ctrl)])),
        }
    }
    by_device.sort_by_key(|(d, _)| device_name(*d));
    for (_, cs) in &mut by_device {
        cs.sort();
    }
    by_device
}

/// A learned target's text for the window: the control's name and its kind.
fn target_text(target: LearnedTarget, controls: &[(Device, Vec<(String, u8)>)]) -> String {
    let (device, ctrl, kind) = match target {
        LearnedTarget::Knob { device, ctrl } => (device, ctrl, "knob"),
        LearnedTarget::Button { device, ctrl } => (device, ctrl, "button"),
    };
    let name = controls
        .iter()
        .find(|(d, _)| *d == device)
        .and_then(|(_, cs)| cs.iter().find(|(_, c)| *c == ctrl))
        .map(|(n, _)| n.as_str());
    match name {
        Some(n) => format!("{n} ({kind})"),
        None => format!("{}:{ctrl} ({kind})", device_name(device)),
    }
}

/// A binding Learn just made, for the window's "last learned" field.
fn binding_text(b: LearnedBinding, controls: &[(Device, Vec<(String, u8)>)]) -> String {
    match b {
        LearnedBinding::Cc { cc, target } => format!("CC {cc} → {}", target_text(target, controls)),
        LearnedBinding::Anchor { device, note } => {
            format!("{} anchor = note {note}", live_device_name(device))
        }
    }
}

impl App {
    /// Options > MIDI...
    pub fn show_midi(&mut self) {
        if !self.midi_open {
            self.midi_serial += 1;
        } else {
            self.raise_window(self.midi_id());
        }
        self.midi_open = true;
    }

    /// The id of the window now (for tests).
    pub fn midi_id(&self) -> Id {
        midi_window_id(self.midi_serial)
    }

    /// Whether the window is open.
    pub fn midi_is_open(&self) -> bool {
        self.midi_open
    }

    /// Draws the window when it is open. Escape and the close button close it. Settings
    /// changes apply at once (through [`App::set_midi_settings`]); Learn binds go through the
    /// runtime and are persisted by the App after the next tick.
    pub fn midi_ui(&mut self, ctx: &Context) {
        if !self.midi_open {
            return;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            self.midi_open = false;
            return;
        }
        let mut open = true;
        let id = self.midi_id();
        let screen = ctx.content_rect();
        // take the pieces the window needs, so the borrow checker sees them apart; they go
        // back before any settings apply (which reconfigures the runtime)
        let mut ui_state = std::mem::take(&mut self.midi_ui);
        let mut settings = self.settings.midi.clone();
        let mut midi = std::mem::take(&mut self.midi);
        let mut changed = false;
        egui::Window::new("MIDI")
            .id(id)
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(screen.center())
            .max_width(screen.width() - 2.0 * DIALOG_MARGIN)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([true, true])
                    .max_height((screen.height() - 2.0 * DIALOG_MARGIN - 50.0).max(60.0))
                    .show(ui, |ui| {
                        ports_ui(ui, &mut settings, midi.as_ref(), &mut changed);
                        ui.separator();
                        sync_ui(ui, &mut settings, &mut changed);
                        ui.separator();
                        remote_ui(ui, &mut settings, &mut changed);
                        ui.separator();
                        learn_ui(ui, &mut ui_state, midi.as_mut());
                    });
            });
        self.midi_ui = ui_state;
        self.midi = midi;
        if changed {
            self.set_midi_settings(settings);
        }
        if !open {
            self.midi_open = false;
        }
    }
}

/// The window's Ports section: the input port (Auto, else a chosen real port; the active one
/// is shown) and the output port (Virtual Out, else a chosen real port).
fn ports_ui(
    ui: &mut egui::Ui,
    settings: &mut MidiSettings,
    midi: Option<&MidiRuntime>,
    changed: &mut bool,
) {
    ui.heading("Ports");
    let active = match midi {
        Some(m) if m.input_open() => match m.active_input_port() {
            Some(name) => name.to_string(),
            None => "Virtual In".to_string(),
        },
        Some(_) => "(closed)".to_string(),
        None => "(no MIDI)".to_string(),
    };
    ui.label(format!("Input (active: {active})"));
    if ui.radio(settings.input_port.is_none(), "Auto").clicked() {
        settings.input_port = None;
        *changed = true;
    }
    for port in MidiRuntime::input_ports() {
        if ui
            .radio(settings.input_port.as_deref() == Some(port.as_str()), &port)
            .clicked()
        {
            settings.input_port = Some(port);
            *changed = true;
        }
    }
    ui.label("Output");
    if ui
        .radio(settings.output_port.is_none(), "Virtual Out")
        .clicked()
    {
        settings.output_port = None;
        *changed = true;
    }
    for port in MidiRuntime::output_ports() {
        if ui
            .radio(
                settings.output_port.as_deref() == Some(port.as_str()),
                &port,
            )
            .clicked()
        {
            settings.output_port = Some(port);
            *changed = true;
        }
    }
}

/// The window's Sync section: the slave and master toggles and the clock offset/delay (D8).
fn sync_ui(ui: &mut egui::Ui, settings: &mut MidiSettings, changed: &mut bool) {
    ui.heading("Sync");
    if ui
        .checkbox(&mut settings.sync_to_clock, "Sync to MIDI Clock")
        .changed()
    {
        *changed = true;
    }
    if ui
        .checkbox(&mut settings.send_clock, "Send MIDI Clock")
        .changed()
    {
        *changed = true;
    }
    ui.horizontal(|ui| {
        ui.label("Offset in");
        if ui
            .add(
                DragValue::new(&mut settings.input_offset_us)
                    .range(-1_000_000..=1_000_000)
                    .suffix(" µs"),
            )
            .changed()
        {
            *changed = true;
        }
    });
    ui.horizontal(|ui| {
        ui.label("Delay out");
        if ui
            .add(
                DragValue::new(&mut settings.output_delay_us)
                    .range(0..=1_000_000)
                    .suffix(" µs"),
            )
            .changed()
        {
            *changed = true;
        }
    });
}

/// The window's Remote section: the Standard Mapping toggle and its channel (D2: channels
/// 1–5 play the devices live, so the mapping listens on 6–16).
fn remote_ui(ui: &mut egui::Ui, settings: &mut MidiSettings, changed: &mut bool) {
    ui.heading("Remote");
    if ui
        .checkbox(&mut settings.remote_control, "Remote MIDI Control")
        .changed()
    {
        *changed = true;
    }
    ui.label("Channels 1–5 play the devices live; the mapping listens on 6–16.");
    let mut channel = settings.channel;
    ComboBox::from_label("Mapping channel")
        .selected_text(format!("{channel}"))
        .show_ui(ui, |ui| {
            for ch in 6..=16 {
                ui.selectable_value(&mut channel, ch, format!("{ch}"));
            }
        });
    if channel != settings.channel {
        settings.channel = channel;
        *changed = true;
    }
}

/// The window's Learn section: arm Learn for the picked target, the last binding, the
/// bindings so far and Clear. Without a runtime (no MIDI) the section says so.
fn learn_ui(ui: &mut egui::Ui, ui_state: &mut MidiUi, midi: Option<&mut MidiRuntime>) {
    ui.heading("Learn");
    let Some(midi) = midi else {
        ui.label("MIDI is not running.");
        return;
    };
    ui.horizontal(|ui| {
        ui.radio_value(&mut ui_state.learn_kind, LearnKind::Knob, "Knob");
        ui.radio_value(&mut ui_state.learn_kind, LearnKind::Button, "Button");
        ui.radio_value(&mut ui_state.learn_kind, LearnKind::Anchor, "Note anchor");
    });
    match ui_state.learn_kind {
        LearnKind::Knob | LearnKind::Button => {
            let devices: Vec<Device> = ui_state.controls.iter().map(|(d, _)| *d).collect();
            let mut device = ui_state.param_device;
            ComboBox::from_id_salt("learn_device")
                .selected_text(device_name(device))
                .show_ui(ui, |ui| {
                    for d in &devices {
                        ui.selectable_value(&mut device, *d, device_name(*d));
                    }
                });
            if device != ui_state.param_device {
                ui_state.param_device = device;
                // the old control belongs to the old device: take the new one's first
                ui_state.param_control = ui_state
                    .controls
                    .iter()
                    .find(|(d, _)| *d == device)
                    .and_then(|(_, cs)| cs.first())
                    .map(|(n, _)| n.clone())
                    .unwrap_or_default();
            }
            let names: Vec<String> = ui_state
                .controls
                .iter()
                .find(|(d, _)| *d == ui_state.param_device)
                .map(|(_, cs)| cs.iter().map(|(n, _)| n.clone()).collect())
                .unwrap_or_default();
            let mut control = ui_state.param_control.clone();
            ComboBox::from_id_salt("learn_control")
                .selected_text(control.clone())
                .show_ui(ui, |ui| {
                    for n in &names {
                        ui.selectable_value(&mut control, n.clone(), n);
                    }
                });
            ui_state.param_control = control;
        }
        LearnKind::Anchor => {
            let mut device = ui_state.anchor_device;
            ComboBox::from_id_salt("learn_anchor_device")
                .selected_text(live_device_name(device))
                .show_ui(ui, |ui| {
                    for d in LIVE_DEVICES {
                        ui.selectable_value(&mut device, d, live_device_name(d));
                    }
                });
            ui_state.anchor_device = device;
        }
    }
    let armed = midi.learn_armed().is_some();
    if ui
        .button(if armed {
            "Learning… (click to cancel)"
        } else {
            "Learn"
        })
        .clicked()
    {
        if armed {
            midi.arm_learn(None);
        } else {
            midi.arm_learn(Some(learn_target(ui_state)));
        }
    }
    if let Some(last) = midi.last_learned() {
        ui.label(format!(
            "Last learned: {}",
            binding_text(last, &ui_state.controls)
        ));
    }
    let map = midi.learned_map();
    for device in LIVE_DEVICES {
        if let Some(note) = map.anchor(device) {
            ui.label(format!("{} anchor: note {note}", live_device_name(device)));
        }
    }
    for (cc, target) in &map.cc {
        ui.label(format!(
            "CC {cc} → {}",
            target_text(*target, &ui_state.controls)
        ));
    }
    if ui.button("Clear").clicked() {
        midi.clear_learned();
    }
}

/// The Learn target the window's selectors pick.
fn learn_target(ui_state: &MidiUi) -> LearnTarget {
    match ui_state.learn_kind {
        LearnKind::Anchor => LearnTarget::Anchor(ui_state.anchor_device),
        LearnKind::Knob | LearnKind::Button => {
            let ctrl = ui_state
                .controls
                .iter()
                .find(|(d, _)| *d == ui_state.param_device)
                .and_then(|(_, cs)| cs.iter().find(|(n, _)| n == &ui_state.param_control))
                .map(|(_, c)| *c)
                .unwrap_or(0);
            match ui_state.learn_kind {
                LearnKind::Knob => LearnTarget::Param(LearnedTarget::Knob {
                    device: ui_state.param_device,
                    ctrl,
                }),
                _ => LearnTarget::Param(LearnedTarget::Button {
                    device: ui_state.param_device,
                    ctrl,
                }),
            }
        }
    }
}
