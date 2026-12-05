//! The 3-M4T1C's default kit: the hard-techno one-shots a new song opens with,
//! so the sampler is never silent on a fresh song (Elton's order, 2026-12-05:
//! "música nova abre com o kit já carregado, sem LOAD").
//!
//! The seven WAVs are the starter kit the kit front delivered
//! (`~/workspace/samples/kit-inicial-hard-techno/`, KIT.md): BD is the Riemann
//! Kollektion Hard Techno Kicks 2 Kick_01; SD/CP/CH/OH/CC/RC are Black Octopus
//! Hard Groove (snare Vresh, clap Formed, closed hat Faktum, open hat Lampah,
//! crash Pret, ride Lettuce). All stereo 24-bit 44.1 kHz, ~1.8 MB in total —
//! well under the 16 MiB SMPL cap, so a new song saves byte-identically to a
//! song whose samples were LOADed by hand.
//!
//! LT, MT, HT and RS have no one-shot in the library (checked in ~20 packs and
//! by global search) and stay empty — silence, like any lane without a sample
//! today — until Elton sends the toms and rimshot from his PC. Nothing was
//! invented for them.
//!
//! The kit is embedded like the standard mod (`assets/Standard.rbm` via
//! `include_bytes!` in `crates/rbm/src/standard.rs`) and loaded in
//! [`App::fresh`](crate::app::App::fresh) only: a new song's panel gets the
//! kit, a song opened afterwards replaces the panel through its own SMPL chunk
//! or `clear_sampler`, so old songs stay byte-identical.

use std::sync::Arc;

use orb_engine::tr909::{BD, CC, CH, CP, OH, RC, SD};

use crate::model::SampleRef;

/// The kit's lanes, in lane order: (lane 0..=10, file name, WAV bytes).
/// Lane is the 909 column minus one (`sampler_samples` is indexed 0..=10).
pub const KIT: [(usize, &str, &[u8]); 7] = [
    (
        BD - 1,
        "BD.wav",
        include_bytes!("../../assets/samples/default-kit/BD.wav"),
    ),
    (
        SD - 1,
        "SD.wav",
        include_bytes!("../../assets/samples/default-kit/SD.wav"),
    ),
    (
        CP - 1,
        "CP.wav",
        include_bytes!("../../assets/samples/default-kit/CP.wav"),
    ),
    (
        CH - 1,
        "CH.wav",
        include_bytes!("../../assets/samples/default-kit/CH.wav"),
    ),
    (
        OH - 1,
        "OH.wav",
        include_bytes!("../../assets/samples/default-kit/OH.wav"),
    ),
    (
        CC - 1,
        "CC.wav",
        include_bytes!("../../assets/samples/default-kit/CC.wav"),
    ),
    (
        RC - 1,
        "RC.wav",
        include_bytes!("../../assets/samples/default-kit/RC.wav"),
    ),
];

/// The kit as the panel's lane map: (lane, [`SampleRef`]).
pub fn samples() -> [(usize, SampleRef); 7] {
    KIT.map(|(lane, name, bytes)| {
        (
            lane,
            SampleRef {
                name: name.into(),
                format: "wav".into(),
                bytes: Arc::new(bytes.to_vec()),
            },
        )
    })
}

#[cfg(test)]
mod tests {
    use orb_engine::studio::audio_file::Wave;

    use super::*;

    #[test]
    fn kit_has_seven_lanes_on_the_right_columns() {
        let lanes: Vec<usize> = KIT.iter().map(|(lane, _, _)| *lane).collect();
        assert_eq!(lanes, vec![0, 1, 6, 7, 8, 9, 10], "BD SD CP CH OH CC RC");
        let names: Vec<&str> = KIT.iter().map(|(_, name, _)| *name).collect();
        assert_eq!(
            names,
            [
                "BD.wav", "SD.wav", "CP.wav", "CH.wav", "OH.wav", "CC.wav", "RC.wav"
            ]
        );
        // LT (2), MT (3), HT (4) and RS (5) stay empty: no one-shot in the library.
        for empty in [2, 3, 4, 5] {
            assert!(!lanes.contains(&empty), "lane {empty} must stay empty");
        }
    }

    #[test]
    fn kit_samples_decode_and_fit_the_smpl_cap() {
        let mut total = 0usize;
        for (lane, name, bytes) in KIT {
            assert!(!bytes.is_empty(), "{name} is empty");
            let wave = Wave::decode(bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert_eq!(wave.channels, 2, "{name}: stereo");
            assert_eq!(wave.sample_rate, 44_100, "{name}: 44.1 kHz");
            assert!(!wave.samples.is_empty(), "{name}: no frames");
            assert!(lane < 11, "{name}: lane {lane} out of range");
            total += bytes.len();
        }
        assert!(
            total <= crate::document::SAMPLE_TOTAL_CAP,
            "kit {total} bytes over the {} byte SMPL cap",
            crate::document::SAMPLE_TOTAL_CAP
        );
    }
}
