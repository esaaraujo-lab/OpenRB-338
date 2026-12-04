//! The VSTi module's device (T10 Fase 1 / Passo 4): a VST3 instrument behind the
//! generic slot. A module without a plugin — no path, no `vst-host` feature, or a
//! load that failed — is silence, never an error: the song keeps playing and the
//! module waits for its plugin (Passo 5's load).
//!
//! The device owns the plugin on the audio thread and drains its slot's MIDI queue
//! there, so no MIDI crosses a thread: `note_on`/`note_off` run in `midi_event`,
//! `process_block` in `process`. The only lock in the path is the one the host
//! takes inside `process_audio` for its output meter (see `output_levels`): the UI
//! never reads the plugin's meter — the frame reads the bus peak instead — so in
//! this design that mutex is never contended across threads; the Fase 1 test
//! measures the contended worst case anyway, as an upper bound.

#[cfg(all(feature = "vst-host", not(target_arch = "wasm32")))]
use std::path::Path;

#[cfg(all(feature = "vst-host", not(target_arch = "wasm32")))]
use crate::frame::{Block, BlockContext, ChannelDevice, SongDevice};
#[cfg(all(feature = "vst-host", not(target_arch = "wasm32")))]
use crate::rack::MidiEvent;
use crate::rack::{ModuleDevice, ModuleSpec};

/// The state blob ceiling (Fase 3's `RPLG` chunk): a blob above it is refused with
/// a warning, never truncated.
pub const PLUGIN_STATE_MAX: usize = 16 * 1024 * 1024;

/// Build a VSTi module's device: the loaded plugin, or silence when there is no
/// plugin (no path, no `vst-host` feature, or the load failed).
#[cfg(all(feature = "vst-host", not(target_arch = "wasm32")))]
pub fn load_device(spec: &ModuleSpec) -> ModuleDevice {
    match &spec.plugin {
        Some(path) => match VstiDevice::load(path) {
            Ok(device) => ModuleDevice::Channel(Box::new(device)),
            Err(_) => ModuleDevice::Channel(Box::new(crate::frame::Silent)),
        },
        None => ModuleDevice::Channel(Box::new(crate::frame::Silent)),
    }
}

/// Build a VSTi module's device without the host: always silence.
#[cfg(not(all(feature = "vst-host", not(target_arch = "wasm32"))))]
pub fn load_device(spec: &ModuleSpec) -> ModuleDevice {
    let _ = spec;
    ModuleDevice::Channel(Box::new(crate::frame::Silent))
}

/// A hosted VST3 instrument as a channel device: the slot's MIDI queue feeds it
/// notes, its stereo output is downmixed into the frame's mono bus.
#[cfg(all(feature = "vst-host", not(target_arch = "wasm32")))]
pub struct VstiDevice {
    plugin: Option<orb_vst3_host::HostedVsti>,
    left: Block,
    right: Block,
    /// The note id each sounding note got from `note_on`, per MIDI channel:
    /// `note_off` needs the id the `note_on` returned.
    notes: [[Option<orb_vst3_host::NoteId>; 128]; 16],
}

#[cfg(all(feature = "vst-host", not(target_arch = "wasm32")))]
impl VstiDevice {
    /// Load a plugin from its file path (a load, so it runs on a settings
    /// change, never per block).
    pub fn load(path: &str) -> Result<Self, orb_vst3_host::Error> {
        let plugin = orb_vst3_host::HostedVsti::load(Path::new(path))?;
        Ok(Self {
            plugin: Some(plugin),
            left: [0.0; 64],
            right: [0.0; 64],
            notes: [[None; 128]; 16],
        })
    }

    /// A device with no plugin: silence, until a plugin is loaded.
    pub fn unloaded() -> Self {
        Self {
            plugin: None,
            left: [0.0; 64],
            right: [0.0; 64],
            notes: [[None; 128]; 16],
        }
    }

    /// The loaded plugin's name, if any.
    pub fn plugin_name(&self) -> Option<&str> {
        self.plugin
            .as_ref()
            .map(|plugin| plugin.info().name.as_str())
    }

    /// The plugin's raw state blob (Fase 3's `RPLG` chunk): `None` with no
    /// plugin, on error, or over the 16 MiB cap.
    pub fn plugin_state(&self) -> Option<Vec<u8>> {
        let blob = self.plugin.as_ref()?.save_state().ok()?;
        (blob.len() <= PLUGIN_STATE_MAX).then_some(blob)
    }

    /// Restore a blob saved by [`plugin_state`](Self::plugin_state).
    pub fn load_plugin_state(&mut self, data: &[u8]) -> bool {
        match &mut self.plugin {
            Some(plugin) => plugin.load_state(data).is_ok(),
            None => false,
        }
    }

    /// The plugin's declared latency, in samples (Fase 4 compensates it).
    pub fn latency_samples(&self) -> u32 {
        self.plugin
            .as_ref()
            .map_or(0, |plugin| plugin.latency_samples())
    }

    /// The output peak levels (the meter `process_audio` locks per block).
    pub fn output_levels(&self) -> (f32, f32) {
        self.plugin
            .as_ref()
            .map_or((0.0, 0.0), |plugin| plugin.output_levels())
    }
}

#[cfg(all(feature = "vst-host", not(target_arch = "wasm32")))]
impl SongDevice for VstiDevice {}

#[cfg(all(feature = "vst-host", not(target_arch = "wasm32")))]
impl ChannelDevice for VstiDevice {
    fn process(&mut self, bus: &mut Block, _ctx: &BlockContext) {
        let Some(plugin) = &mut self.plugin else {
            bus.fill(0.0);
            return;
        };
        match plugin.process_block(&mut self.left, &mut self.right) {
            Ok(()) => {
                // Stereo down to the frame's mono bus: the frame has one bus per
                // channel, so a module is mono until the frame learns stereo (a
                // follow-up, recorded in `memory/state.md`).
                for (i, sample) in bus.iter_mut().enumerate() {
                    *sample = (self.left[i] + self.right[i]) * 0.5;
                }
            }
            Err(_) => bus.fill(0.0),
        }
    }

    fn midi_event(&mut self, event: &MidiEvent) {
        let Some(plugin) = &mut self.plugin else {
            return;
        };
        let channel = usize::from(event.channel.min(15));
        let midi_channel = orb_vst3_host::Channel::from_index(event.channel.min(15))
            .unwrap_or(orb_vst3_host::Channel::Ch1);
        let offset = event.frame.min(63) as i32;
        if event.on && event.velocity > 0 {
            if let Ok(id) = plugin.note_on(midi_channel, event.note, event.velocity, offset) {
                self.notes[channel][usize::from(event.note)] = Some(id);
            }
        } else if let Some(id) = self.notes[channel][usize::from(event.note)].take() {
            let _ = plugin.note_off(id, offset);
        }
    }
}

#[cfg(test)]
#[cfg(all(feature = "vst-host", not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    #[test]
    fn unloaded_device_is_silent_and_ignores_midi() {
        let mut device = VstiDevice::unloaded();
        assert_eq!(device.plugin_name(), None);
        assert_eq!(device.plugin_state(), None);
        assert_eq!(device.latency_samples(), 0);
        assert_eq!(device.output_levels(), (0.0, 0.0));
        assert!(!device.load_plugin_state(&[]));
        device.midi_event(&MidiEvent {
            frame: 0,
            channel: 0,
            note: 60,
            velocity: 100,
            on: true,
        });
        let tables = crate::tables::Tables::new();
        let ctx = BlockContext {
            tables: &tables,
            meter_index: 0,
            tempo: 120_000,
            tick: 0,
            stack_word: None,
        };
        let mut bus = [1.0f32; 64];
        device.process(&mut bus, &ctx);
        assert!(bus.iter().all(|sample| *sample == 0.0));
    }

    #[test]
    fn loading_a_missing_plugin_fails() {
        assert!(VstiDevice::load("/no/such/plugin.vst3").is_err());
    }
}
