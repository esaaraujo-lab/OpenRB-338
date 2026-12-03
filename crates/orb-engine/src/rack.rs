//! The modular rack's module list (Fase 0 / T9.1, the approved Modular Rack Evolution
//! Plan v1.0, as amended by the owner's order of 2026-12-03 17:03): the list travels in
//! the song, in the fork's `RACK` chunk, and each drum module carries the kit it plays
//! (a mod per instance); the fixed machines' kits travel in the `RKIT` chunk. The PDF
//! plan kept the modules only in the fork's own state — the owner overruled that: the
//! `.rbs` with the chunk wins. A song without the chunks loads with the defaults (no
//! modules, the song's mod on both machines) and, opened in the original ReBirth, opens
//! with the defaults too: the original ignores an unknown chunk at RB40 level (an
//! assumption, not yet seen on the original — recorded in `memory/state.md`).
//!
//! A module is a small serializable spec — a kind, a unique id per session, and, for a
//! drum machine, its kit — carried in
//! [`studio::Settings::modules`](crate::studio::Settings::modules) (the last field, so
//! it rides at the end of the wire's Settings JSON) and validated on every settings
//! swap. The registry ([`build_modules`]) instantiates each spec from the same device
//! code the fixed rack already uses (the two 303s are the mold: a second instrument of
//! a kind is just another instance). Fase 0 builds the instances and stores them on the
//! frame; nothing sounds yet — the block loop still renders only the fixed four
//! channels, and an empty list (the default, and what every old song loads with) builds
//! nothing at all. Phase 1 wires the built instances into the transport and mixer, and
//! sends each drum module its kit's samples (the resolver here is the hook for it).

use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::frame::{ChannelDevice, InsertEffect, SendEffect, Silent};
use crate::process::ProcessState;
use crate::samples::SampleSet;

/// How many modules one session may hold: the plan caps drum modules at about four,
/// and eight total bounds the registry's allocation on the audio thread.
pub const MAX_MODULES: usize = 8;

/// One rack module's kind: the instruments the fixed rack already has, the sampler,
/// and the four effect kinds. The sampler is spec-only in Fase 0 — the engine holds a
/// single [`studio::Studio`](crate::studio::Studio), so a second sampler has no home
/// yet and [`build_modules`] skips it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModuleKind {
    Tb303,
    Tr808,
    Tr909,
    Sampler,
    Pcf,
    Delay,
    Dist,
    Comp,
}

/// Which samples a drum machine plays (ROADMAP 5.1): the built-in kit, a recrypted
/// `.rbm` by its INFO menu name — never a file name, like the GLOB mod name — or a
/// folder of WAV/AIFF per channel (T2; a resolver that cannot resolve it falls back to
/// the song's kit). The same shape as [`rbs::KitRef`], in engine terms.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KitSource {
    Standard,
    Mod { name: String },
    User { dir: String },
}

impl Default for KitSource {
    fn default() -> Self {
        KitSource::Standard
    }
}

impl KitSource {
    /// The `rbs` kit reference of this source, for the `RKIT`/`RACK` chunks.
    pub fn to_rbs(&self) -> rbs::KitRef {
        match self {
            KitSource::Standard => rbs::KitRef::Standard,
            KitSource::Mod { name } => rbs::KitRef::Mod { name: name.clone() },
            KitSource::User { dir } => rbs::KitRef::User { dir: dir.clone() },
        }
    }

    /// The engine source of an `rbs` kit reference read from a chunk.
    pub fn from_rbs(kit: &rbs::KitRef) -> Self {
        match kit {
            rbs::KitRef::Standard => KitSource::Standard,
            rbs::KitRef::Mod { name } => KitSource::Mod { name: name.clone() },
            rbs::KitRef::User { dir } => KitSource::User { dir: dir.clone() },
        }
    }
}

/// One rack module: its kind, its unique id in the session, and — for a drum machine —
/// the kit it plays. Id 0 is unset (a spec that never got an id) and [`validate`] drops
/// it. A non-drum kind's kit is ignored (the `RACK` chunk carries none for it).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ModuleSpec {
    pub kind: ModuleKind,
    pub id: u32,
    pub kit: KitSource,
}

impl Default for ModuleSpec {
    fn default() -> Self {
        Self {
            kind: ModuleKind::Tb303,
            id: 0,
            kit: KitSource::Standard,
        }
    }
}

impl ModuleSpec {
    /// The `rbs` rack entry of this spec, for the `RACK` chunk.
    pub fn to_rbs(&self) -> rbs::RackEntry {
        rbs::RackEntry {
            kind: match self.kind {
                ModuleKind::Tb303 => rbs::RackKind::Tb303,
                ModuleKind::Tr808 => rbs::RackKind::Tr808,
                ModuleKind::Tr909 => rbs::RackKind::Tr909,
                ModuleKind::Sampler => rbs::RackKind::Sampler,
                ModuleKind::Pcf => rbs::RackKind::Pcf,
                ModuleKind::Delay => rbs::RackKind::Delay,
                ModuleKind::Dist => rbs::RackKind::Dist,
                ModuleKind::Comp => rbs::RackKind::Comp,
            },
            id: self.id,
            kit: match self.kind {
                ModuleKind::Tr808 | ModuleKind::Tr909 => Some(self.kit.to_rbs()),
                _ => None,
            },
        }
    }

    /// The spec of an `rbs` rack entry read from a chunk.
    pub fn from_rbs(entry: &rbs::RackEntry) -> Self {
        ModuleSpec {
            kind: match entry.kind {
                rbs::RackKind::Tb303 => ModuleKind::Tb303,
                rbs::RackKind::Tr808 => ModuleKind::Tr808,
                rbs::RackKind::Tr909 => ModuleKind::Tr909,
                rbs::RackKind::Sampler => ModuleKind::Sampler,
                rbs::RackKind::Pcf => ModuleKind::Pcf,
                rbs::RackKind::Delay => ModuleKind::Delay,
                rbs::RackKind::Dist => ModuleKind::Dist,
                rbs::RackKind::Comp => ModuleKind::Comp,
            },
            id: entry.id,
            kit: entry
                .kit
                .as_ref()
                .map(KitSource::from_rbs)
                .unwrap_or_default(),
        }
    }
}

/// The validated module list: unset ids dropped, the first of each id kept, the rest
/// cut at [`MAX_MODULES`]. Runs on every settings swap, so a list from an older or
/// hand-edited session can never duplicate an id or grow without bound.
pub fn validate(specs: &[ModuleSpec]) -> Vec<ModuleSpec> {
    let mut kept: Vec<ModuleSpec> = Vec::new();
    for spec in specs {
        if spec.id == 0 || kept.len() >= MAX_MODULES {
            continue;
        }
        if kept.iter().any(|kept| kept.id == spec.id) {
            continue;
        }
        kept.push(spec.clone());
    }
    kept
}

/// One built module: its spec and the device it instantiated. Instruments are
/// channels, the PCF/distortion/compressor are inserts, the delay is a send effect —
/// the same roles the fixed rack gives them.
pub enum ModuleDevice {
    Channel(Box<dyn ChannelDevice>),
    Insert(Box<dyn InsertEffect>),
    Send(Box<dyn SendEffect>),
}

/// A built module, ready for the frame to hold.
pub struct ModuleInstance {
    pub spec: ModuleSpec,
    pub device: ModuleDevice,
    /// The sample set a drum module was built with (`None` for the other kinds): the
    /// set its kit resolved to, the song's kit when its kit could not be resolved, or
    /// `None` when it built silent. Phase 1 hot-swaps a module's kit through this.
    pub samples: Option<Arc<SampleSet>>,
}

/// Instantiate a validated module list from the same device code the fixed rack uses.
/// `kits` resolves a drum spec's kit to its sample set (`None` when the kit cannot be
/// resolved: the module then falls back to `samples`, the song's kit, per ROADMAP 5.2's
/// loader rule, and builds silent when there is none either), exactly as
/// [`Devices::implemented`](crate::frame::Devices::implemented) does for a song whose
/// drum machines play no step. The sampler kind builds nothing in Fase 0 (see
/// [`ModuleKind`]). With an empty list this returns an empty vec and allocates nothing
/// beyond it.
pub fn build_modules(
    specs: &[ModuleSpec],
    samples: Option<&Arc<SampleSet>>,
    kits: &dyn Fn(&ModuleSpec) -> Option<Arc<SampleSet>>,
    process: &ProcessState,
) -> Vec<ModuleInstance> {
    let mut built = Vec::new();
    for spec in validate(specs) {
        let drum = |make: &dyn Fn(Arc<SampleSet>) -> Box<dyn ChannelDevice>| {
            let set = kits(&spec).or_else(|| samples.cloned());
            match set {
                Some(set) => (ModuleDevice::Channel(make(set.clone())), Some(set)),
                None => (ModuleDevice::Channel(Box::new(Silent)), None),
            }
        };
        let (device, set) = match spec.kind {
            ModuleKind::Tb303 => (
                ModuleDevice::Channel(Box::new(crate::tb303::Tb303::new())),
                None,
            ),
            ModuleKind::Tr808 => {
                drum(&|set| Box::new(crate::tr808::Tr808::new(set, process.clone())))
            }
            ModuleKind::Tr909 => {
                drum(&|set| Box::new(crate::tr909::Tr909::new(set, process.clone())))
            }
            ModuleKind::Sampler => continue,
            ModuleKind::Pcf => (ModuleDevice::Insert(Box::new(crate::pcf::Pcf::new())), None),
            ModuleKind::Dist => (
                ModuleDevice::Insert(Box::new(crate::dist::Distortion::new())),
                None,
            ),
            ModuleKind::Comp => (
                ModuleDevice::Insert(Box::new(crate::comp::Compressor::new())),
                None,
            ),
            ModuleKind::Delay => (
                ModuleDevice::Send(Box::new(crate::delay::Delay::new(process.clone()))),
                None,
            ),
        };
        built.push(ModuleInstance {
            spec,
            device,
            samples: set,
        });
    }
    built
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(kind: ModuleKind, id: u32) -> ModuleSpec {
        ModuleSpec {
            kind,
            id,
            kit: KitSource::Standard,
        }
    }

    fn kit_set(value: i16) -> Arc<SampleSet> {
        Arc::new(SampleSet::from_samples(
            (0..crate::samples::COUNT)
                .map(|_| crate::samples::Sample::from_audio(&[value; 8]))
                .collect(),
        ))
    }

    #[test]
    fn validate_drops_unset_and_duplicate_ids_and_caps_the_list() {
        let specs = vec![
            spec(ModuleKind::Tb303, 0),
            spec(ModuleKind::Tb303, 1),
            spec(ModuleKind::Tr808, 1),
            spec(ModuleKind::Tr909, 2),
            spec(ModuleKind::Pcf, 3),
            spec(ModuleKind::Delay, 4),
            spec(ModuleKind::Dist, 5),
            spec(ModuleKind::Comp, 6),
            spec(ModuleKind::Tb303, 7),
            spec(ModuleKind::Tb303, 8),
            spec(ModuleKind::Tb303, 9),
        ];
        let kept = validate(&specs);
        assert_eq!(kept.len(), MAX_MODULES);
        assert_eq!(kept[0], spec(ModuleKind::Tb303, 1));
        assert_eq!(kept[1], spec(ModuleKind::Tr909, 2));
        assert!(kept.iter().all(|spec| spec.id != 0));
        let ids: Vec<u32> = kept.iter().map(|spec| spec.id).collect();
        let mut sorted = ids.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(ids.len(), sorted.len());
    }

    #[test]
    fn build_empty_list_builds_nothing() {
        let process = ProcessState::new();
        assert!(build_modules(&[], None, &|_| None, &process).is_empty());
        assert!(
            build_modules(&[spec(ModuleKind::Sampler, 1)], None, &|_| None, &process).is_empty()
        );
    }

    #[test]
    fn build_modules_builds_each_kind_once_and_skips_the_sampler() {
        let process = ProcessState::new();
        let specs = vec![
            spec(ModuleKind::Tb303, 1),
            spec(ModuleKind::Tr808, 2),
            spec(ModuleKind::Tr909, 3),
            spec(ModuleKind::Sampler, 4),
            spec(ModuleKind::Pcf, 5),
            spec(ModuleKind::Delay, 6),
            spec(ModuleKind::Dist, 7),
            spec(ModuleKind::Comp, 8),
        ];
        let built = build_modules(&specs, None, &|_| None, &process);
        assert_eq!(built.len(), 7);
        let ids: Vec<u32> = built.iter().map(|instance| instance.spec.id).collect();
        assert_eq!(ids, vec![1, 2, 3, 5, 6, 7, 8]);
    }

    #[test]
    fn settings_json_round_trip_carries_the_module_list() {
        let mut settings = crate::studio::Settings::default();
        assert!(settings.modules.is_empty());
        settings.modules = vec![spec(ModuleKind::Tb303, 1), spec(ModuleKind::Tr808, 2)];
        let json = serde_json::to_string(&settings).unwrap();
        assert!(json.ends_with(
            "\"modules\":[{\"kind\":\"tb303\",\"id\":1,\"kit\":\"standard\"},{\"kind\":\"tr808\",\"id\":2,\"kit\":\"standard\"}]}"
        ));
        let back: crate::studio::Settings = serde_json::from_str(&json).unwrap();
        assert_eq!(back.modules, settings.modules);
    }

    #[test]
    fn settings_json_without_the_field_loads_with_an_empty_list() {
        let json = serde_json::to_string(&crate::studio::Settings::default()).unwrap();
        let old = json.replace(",\"modules\":[]", "");
        assert_ne!(old, json);
        let settings: crate::studio::Settings = serde_json::from_str(&old).unwrap();
        assert!(settings.modules.is_empty());
    }

    #[test]
    fn module_kit_round_trips_through_json_and_defaults_to_standard() {
        let mut settings = crate::studio::Settings::default();
        settings.modules = vec![
            ModuleSpec {
                kind: ModuleKind::Tr808,
                id: 2,
                kit: KitSource::Mod {
                    name: "Acid Test".into(),
                },
            },
            ModuleSpec {
                kind: ModuleKind::Tr909,
                id: 3,
                kit: KitSource::User {
                    dir: "kits/909-live".into(),
                },
            },
        ];
        let json = serde_json::to_string(&settings).unwrap();
        let back: crate::studio::Settings = serde_json::from_str(&json).unwrap();
        assert_eq!(back.modules, settings.modules);
        let old = json.replace(",\"kit\":{\"mod\":{\"name\":\"Acid Test\"}}", "");
        assert_ne!(old, json);
        let back: crate::studio::Settings = serde_json::from_str(&old).unwrap();
        assert_eq!(back.modules[0].kit, KitSource::Standard);
    }

    #[test]
    fn module_spec_round_trips_through_the_rack_chunk() {
        let drum = ModuleSpec {
            kind: ModuleKind::Tr808,
            id: 2,
            kit: KitSource::Mod {
                name: "Acid Test".into(),
            },
        };
        assert_eq!(ModuleSpec::from_rbs(&drum.to_rbs()), drum);
        let synth = spec(ModuleKind::Tb303, 1);
        assert_eq!(ModuleSpec::from_rbs(&synth.to_rbs()), synth);
        assert_eq!(synth.to_rbs().kit, None);
    }

    #[test]
    fn build_modules_resolves_each_drum_module_to_its_own_kit() {
        let process = ProcessState::new();
        let (set_a, set_b, set_c) = (kit_set(1), kit_set(2), kit_set(3));
        let specs = vec![
            ModuleSpec {
                kind: ModuleKind::Tr808,
                id: 2,
                kit: KitSource::Mod {
                    name: "Acid Test".into(),
                },
            },
            ModuleSpec {
                kind: ModuleKind::Tr909,
                id: 3,
                kit: KitSource::Mod {
                    name: "Other".into(),
                },
            },
            spec(ModuleKind::Tr909, 4),
            spec(ModuleKind::Tr808, 5),
        ];
        let resolve = |spec: &ModuleSpec| match spec.id {
            2 => Some(set_a.clone()),
            3 => Some(set_b.clone()),
            _ => None,
        };
        let built = build_modules(&specs, Some(&set_c), &resolve, &process);
        assert_eq!(built.len(), 4);
        assert!(Arc::ptr_eq(built[0].samples.as_ref().unwrap(), &set_a));
        assert!(Arc::ptr_eq(built[1].samples.as_ref().unwrap(), &set_b));
        // an unresolvable kit falls back to the song's kit, per ROADMAP 5.2
        assert!(Arc::ptr_eq(built[2].samples.as_ref().unwrap(), &set_c));
        // with no kit at all the drum builds silent
        let built = build_modules(&specs, None, &|_| None, &process);
        assert!(built.iter().all(|module| module.samples.is_none()));
    }
}
