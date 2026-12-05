//! The 3-M4T1C sampler's import matrix: every format a lane's LOAD accepts, and every
//! format it refuses, with the exact refusal. Fixtures are synthesized 440 Hz sines,
//! 0.25 s, 44.1 kHz unless the name says otherwise (ffmpeg 8.1.2), so the decoded
//! tone is 11_025 frames with ~220 zero crossings on channel 0. `aifc-none.aifc`
//! is hand-built (a plain AIFF retagged AIFF-C with a `NONE` compression type);
//! `rex2-fake.rx2` is only a `CAT REX2` header, enough to exercise the refusal path
//! — there is no open REX2 decoder to test against (see `docs/ui_spec.md`).

use orb_engine::studio::audio_file::Wave;

fn decode(name: &str) -> Result<Wave, String> {
    let bytes = std::fs::read(format!("tests/fixtures/sampler/{name}"))
        .unwrap_or_else(|e| panic!("fixture {name} unreadable: {e}"));
    Wave::decode(&bytes)
}

/// The decoded tone: the right length, the right loudness, finite, and still a 440 Hz
/// sine (zero crossings on channel 0, counted only above the noise floor).
fn assert_tone(wave: &Wave, min_frames: usize, max_frames: usize, name: &str) {
    let frames = &wave.frames;
    assert!(
        (min_frames..=max_frames).contains(&frames.len()),
        "{name}: {} frames, expected {min_frames}..={max_frames}",
        frames.len()
    );
    let mut peak = 0.0f32;
    let mut sum_sq = 0.0f64;
    let mut crossings = 0;
    let mut prev = 0.0f32;
    for frame in frames {
        let x = frame[0];
        assert!(x.is_finite(), "{name}: non-finite sample");
        peak = peak.max(x.abs());
        sum_sq += (x as f64) * (x as f64);
        if x.abs() > 0.01 {
            if prev != 0.0 && x.signum() != prev.signum() {
                crossings += 1;
            }
            prev = x;
        }
    }
    assert!((0.05..=0.6).contains(&peak), "{name}: peak {peak}");
    let rms = (sum_sq / frames.len() as f64).sqrt();
    assert!(rms > 0.01, "{name}: rms {rms}, the tone is missing");
    assert!(
        (200..=240).contains(&crossings),
        "{name}: {crossings} zero crossings, expected ~220 for a 440 Hz tone"
    );
}

#[test]
fn the_sampler_decodes_every_supported_format() {
    // (fixture, min frames, max frames). Vorbis has no gapless trim, so its decoded
    // tone carries ~800 frames of encoder padding (~18 ms) past the 11_025.
    const OK: &[(&str, usize, usize)] = &[
        ("wav16-mono.wav", 11_025, 11_025),
        ("wav16-stereo.wav", 11_025, 11_025),
        ("wav24-mono.wav", 11_025, 11_025),
        ("wav32-mono.wav", 11_025, 11_025),
        ("wav8-mono.wav", 11_025, 11_025),
        ("wav-f32-mono.wav", 11_025, 11_025),
        ("wav-f64-mono.wav", 11_025, 11_025),
        ("wav-48k-mono.wav", 11_025, 11_025),
        ("wav-96k-stereo.wav", 11_025, 11_025),
        ("wav-meta-mono.wav", 11_025, 11_025),
        ("wav-ext-mono.wav", 11_025, 11_025),
        ("aiff16-mono.aiff", 11_025, 11_025),
        ("aiff16-stereo.aiff", 11_025, 11_025),
        ("aiff24-mono.aiff", 11_025, 11_025),
        ("aiff-f32-mono.aiff", 11_025, 11_025),
        ("aifc-none.aifc", 11_025, 11_025),
        ("aifc-sowt.aifc", 11_025, 11_025),
        ("mp3-cbr128-stereo.mp3", 11_025, 11_025),
        ("mp3-vbr-stereo.mp3", 11_025, 11_025),
        ("mp3-mono.mp3", 11_025, 11_025),
        ("mp3-48k-stereo.mp3", 11_025, 11_025),
        ("flac16-mono.flac", 11_025, 11_025),
        ("flac24-stereo.flac", 11_025, 11_025),
        ("flac-48k-mono.flac", 11_025, 11_025),
        ("ogg-vorbis-stereo.ogg", 11_025, 13_000),
        ("ogg-vorbis-48k.ogg", 11_025, 13_000),
    ];
    for (name, min, max) in OK {
        match decode(name) {
            Ok(wave) => assert_tone(&wave, *min, *max, name),
            Err(e) => panic!("{name}: should decode, got {e}"),
        }
    }
}

#[test]
fn unsupported_formats_fail_with_a_clear_message() {
    const FAIL: &[(&str, &str)] = &[
        ("wav-ulaw-mono.wav", "Compressed WAV is unsupported"),
        ("wav-adpcm-mono.wav", "Compressed WAV is unsupported"),
        (
            "opus-stereo.opus",
            "unsupported feature: core (codec):unsupported codec",
        ),
        (
            "m4a-aac.m4a",
            "Choose a valid WAV, AIFF, FLAC, OGG or MP3: end of stream",
        ),
        (
            "rex2-fake.rx2",
            "Choose a valid WAV, AIFF, FLAC, OGG or MP3: unsupported feature: core (probe): no suitable format reader found",
        ),
    ];
    for (name, expected) in FAIL {
        match decode(name) {
            Ok(wave) => panic!("{name}: should fail, decoded {} frames", wave.frames.len()),
            Err(e) => assert_eq!(&e, expected, "{name}: wrong refusal"),
        }
    }
}
