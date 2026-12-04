//! Fase 0 — o spike do host VST3 contra um plugin real (Dexed 1.1.1, JUCE,
//! componente duplo), fora do app.
//!
//! O plugin de teste não vai para o git: põe-se o bundle em
//! `ORB_VST3_TEST_PLUGIN_DIR` (o defeito é `/tmp/vst3-spike`, onde o spike
//! desempacotou o Dexed 1.1.1-lnx.zip do GitHub) ou passa-se
//! `ORB_VST3_TEST_PLUGIN` com o caminho do `.vst3`. Sem ele, os testes
//! saltam com mensagem, como os testes que precisam de `ORB_CD_ISO`.

use std::alloc::{GlobalAlloc, Layout, System};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use orb_vst3_host::{BLOCK_FRAMES, HostedVsti, discover, discover_in, discover_safe};
use vst3_host::midi::{MidiChannel, MidiEvent};

/// Os testes do spike carregam o mesmo `.so` e correm em threads paralelas
/// por defeito; o `SERIAL` põe-nos em fila, como o `MAIN_THREAD` dos testes
/// do `orb-plugin` (a criação de instâncias VST3 não gosta de concorrência).
static SERIAL: Mutex<()> = Mutex::new(());

fn lock_serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

/// O contador de alocações do teste realtime (checklist 3): armado só à volta
/// dos blocos em regime estacionário, com o plugin já aquecido.
static ALLOC_ARMED: AtomicBool = AtomicBool::new(false);
static ALLOC_COUNT: AtomicUsize = AtomicUsize::new(0);

struct CountingAlloc;

unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if ALLOC_ARMED.load(Ordering::Relaxed) {
            ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
        }
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if ALLOC_ARMED.load(Ordering::Relaxed) {
            ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
        }
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOC: CountingAlloc = CountingAlloc;

/// O bundle `.vst3` do teste, ou `None` para saltar com mensagem.
fn plugin_path() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("ORB_VST3_TEST_PLUGIN") {
        let p = PathBuf::from(p);
        return p.exists().then_some(p);
    }
    let dir = std::env::var_os("ORB_VST3_TEST_PLUGIN_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp/vst3-spike"));
    let p = dir.join("Dexed.vst3");
    p.exists().then_some(p)
}

fn plugin_dir() -> Option<PathBuf> {
    plugin_path().and_then(|p| p.parent().map(PathBuf::from))
}

/// O `vst3-host-probe`, construído uma vez por processo de teste (o padrão
/// do `exports.rs` do `orb-plugin`, que constrói a biblioteca em teste).
/// É o binário deste crate (`src/bin/probe.rs`), com o protocolo do probe do
/// `vst3-host`: sem ele o `discover_safe` não corre — o teste diz isso em
/// vez de fingir que não há plugins.
fn probe_binary() -> Option<PathBuf> {
    static PROBE: OnceLock<Option<PathBuf>> = OnceLock::new();
    PROBE
        .get_or_init(|| {
            let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .unwrap()
                .parent()
                .unwrap()
                .to_path_buf();
            let mut cmd = std::process::Command::new(env!("CARGO"));
            cmd.args(["build", "-p", "orb-vst3-host", "--bin", "vst3-host-probe"])
                .current_dir(&root)
                .env("CARGO_INCREMENTAL", "0");
            if !cmd.status().map(|s| s.success()).unwrap_or(false) {
                return None;
            }
            let target = std::env::var_os("CARGO_TARGET_DIR")
                .map(PathBuf::from)
                .unwrap_or_else(|| root.join("target"));
            let probe = target.join("debug").join("vst3-host-probe");
            probe.exists().then_some(probe)
        })
        .clone()
}

#[test]
fn scan_reads_moduleinfo_without_loading() {
    let Some(dir) = plugin_dir() else {
        println!("SKIP: sem plugin de teste (ORB_VST3_TEST_PLUGIN_DIR)");
        return;
    };
    let _serial = lock_serial();
    let metas = discover_in(&dir).expect("o scan da pasta");
    println!("scan de {}: {} bundle(s)", dir.display(), metas.len());
    for m in &metas {
        println!(
            "  {} {} ({}) classes: instrumento {} controlador {:?}",
            m.name, m.version, m.vendor, m.class_id, m.controller_class_id
        );
    }
    let dexed = metas
        .iter()
        .find(|m| m.name == "Dexed")
        .expect("o Dexed no scan");
    assert_eq!(dexed.vendor, "Digital Suburban");
    assert_eq!(dexed.version, "1.1.1");
    assert!(dexed.is_instrument, "o Dexed é instrumento");
    assert_eq!(
        dexed.class_id, "ABCDEF019182FAEB4447534244657864",
        "o class ID do módulo, igual ao moduleinfo.json"
    );
    // Componente duplo (JUCE): o controlador é outra classe — o que o host
    // tem de resolver por getControllerClassId (checklist 5).
    assert_eq!(
        dexed.controller_class_id.as_deref(),
        Some("ABCDEF011234ABCD4447534244657864")
    );

    // O mesmo, lido directamente do ficheiro: o scan não inventa metadados.
    // O `moduleinfo.json` do Dexed traz vírgulas a mais (JSON5), por isso
    // compara-se o texto em vez de o analisar como JSON estrito.
    let text = std::fs::read_to_string(
        dir.join("Dexed.vst3")
            .join("Contents/Resources/moduleinfo.json"),
    )
    .unwrap();
    assert!(
        text.contains(&dexed.class_id),
        "o class ID do scan está no moduleinfo.json"
    );
    let _ = discover(&[dir]).expect("o scan de várias pastas");
}

#[test]
fn safe_scan_runs_out_of_process() {
    let Some(dir) = plugin_dir() else {
        println!("SKIP: sem plugin de teste (ORB_VST3_TEST_PLUGIN_DIR)");
        return;
    };
    let Some(probe) = probe_binary() else {
        println!("SKIP: o vst3-host-probe não construiu");
        return;
    };
    println!("probe: {}", probe.display());
    let _serial = lock_serial();
    let report = discover_safe(&[dir], Duration::from_secs(30));
    assert!(
        report.scan_ran(),
        "o scan seguro correu (probe ao lado do target)"
    );
    assert!(
        report.error.is_none(),
        "sem erro de scan: {:?}",
        report.error
    );
    println!(
        "safe scan: {} plugin(s), {} saltado(s)",
        report.plugins.len(),
        report.skipped.len()
    );
    for p in &report.plugins {
        println!("  {} {} ({})", p.info.name, p.info.version, p.info.vendor);
    }
    assert!(report.skipped.is_empty(), "saltados: {:?}", report.skipped);
    assert!(
        report.plugins.iter().any(|p| p.info.name == "Dexed"),
        "o Dexed no scan seguro"
    );
}

#[test]
fn load_and_render_one_second() {
    let Some(path) = plugin_path() else {
        println!("SKIP: sem plugin de teste (ORB_VST3_TEST_PLUGIN)");
        return;
    };
    let _serial = lock_serial();
    let mut vsti = HostedVsti::load(&path).expect("o Dexed carrega");
    println!(
        "carregado: {} {} ({}) uid {} latência {} amostras",
        vsti.info().name,
        vsti.info().version,
        vsti.info().vendor,
        vsti.info().uid,
        vsti.latency_samples()
    );
    let params = vsti.parameters().expect("os parâmetros do controlador");
    println!("parâmetros do controlador: {}", params.len());
    for p in params.iter().take(5) {
        println!("  #{} {} = {:.3}", p.id, p.name, p.value);
    }
    assert!(
        !params.is_empty(),
        "o controlador responde (componente duplo resolvido)"
    );

    // 1 s offline, nota 60 a velocity 100, a soar no offset 32 do primeiro
    // bloco de 64 (checklists 2 e 7).
    let stats = vsti.render_note(60, 100, 1.0, 32).expect("o render de 1 s");
    println!(
        "render 1 s: {} amostras em {} blocos, pico {:.3}, rms {:.4}, \
         primeira amostra não silenciosa: {:?}",
        stats.samples, stats.blocks, stats.peak, stats.rms, stats.first_nonzero
    );
    assert_eq!(stats.samples, 44100);
    assert_eq!(stats.blocks, 44100_usize.div_ceil(BLOCK_FRAMES));
    assert!(stats.peak > 0.01, "a nota soa (pico {})", stats.peak);
    let first = stats.first_nonzero.expect("há som no render");
    assert!(
        first >= 32,
        "nada soa antes do sampleOffset 32 (primeiro som em {first})"
    );
    assert!(
        first < 32 + 4410,
        "o som começa até 100 ms depois do offset (em {first})"
    );

    // O estado faz a volta (o que a Fase 3 guarda no `.rbse`).
    let state = vsti.save_state().expect("o save_state");
    println!("estado guardado: {} bytes", state.len());
    assert!(!state.is_empty());
    vsti.load_state(&state).expect("o load_state");
    let again = vsti.render_note(60, 100, 1.0, 0).expect("o re-render");
    assert!(again.peak > 0.01, "o plugin volta a soar após o load_state");
}

#[test]
fn realtime_path_renders_without_allocating() {
    let Some(path) = plugin_path() else {
        println!("SKIP: sem plugin de teste (ORB_VST3_TEST_PLUGIN)");
        return;
    };
    let _serial = lock_serial();
    let vsti = HostedVsti::load(&path).expect("o Dexed carrega");
    let (mut rt, mut control) = vsti.into_realtime();
    rt.start().expect("o runner começa");
    let mut left = [0.0f32; BLOCK_FRAMES];
    let mut right = [0.0f32; BLOCK_FRAMES];
    assert!(
        control.send_midi_at(
            MidiEvent::NoteOn {
                channel: MidiChannel::Ch1,
                note: 60,
                velocity: 100,
            },
            0,
        ),
        "a nota entra na fila realtime"
    );
    // Aquecimento: a primeira nota e os primeiros blocos podem alocar no
    // plugin; o que se mede é o regime estacionário.
    for _ in 0..20 {
        rt.process_block(&mut left, &mut right)
            .expect("o bloco realtime");
    }
    let warm_peak = left
        .iter()
        .chain(right.iter())
        .fold(0.0f32, |m, &s| m.max(s.abs()));
    ALLOC_COUNT.store(0, Ordering::Relaxed);
    ALLOC_ARMED.store(true, Ordering::Relaxed);
    let mut worst = Duration::ZERO;
    let mut total = Duration::ZERO;
    let mut peak: f32 = 0.0;
    for _ in 0..200 {
        let t0 = Instant::now();
        rt.process_block(&mut left, &mut right)
            .expect("o bloco realtime");
        let dt = t0.elapsed();
        worst = worst.max(dt);
        total += dt;
        peak = peak.max(
            left.iter()
                .chain(right.iter())
                .fold(0.0f32, |m, &s| m.max(s.abs())),
        );
    }
    ALLOC_ARMED.store(false, Ordering::Relaxed);
    let allocs = ALLOC_COUNT.load(Ordering::Relaxed);
    println!(
        "realtime: 200 blocos de 64 a 44,1 kHz, pico aquecimento {:.3}, \
         pico regime {:.3}, {} alocações, bloco médio {:?}, pior {:?}",
        warm_peak,
        peak,
        allocs,
        total / 200,
        worst
    );
    assert!(peak > 0.01, "o runner realtime soa");
    assert_eq!(
        allocs, 0,
        "o caminho realtime não aloca em regime estacionário"
    );
    // 64 frames a 44,1 kHz são 1,45 ms por bloco: o bloco MÉDIO tem de caber
    // neles com folga, senão o callback não acompanha. O PIOR bloco não é
    // critério — nesta VM partilhada (1,5 CPU, sem tempo real) um só bloco
    // mede o ruído do escalonador, não o custo do host (o pior já variou
    // entre 30 µs e 2,3 ms entre corridas, com a média sempre abaixo de
    // 25 µs); o pior é só registado acima para a Fase 1 o medir no alvo.
    assert!(
        total / 200 < Duration::from_micros(500),
        "o bloco médio ({:?}) cabe nos 1,45 ms do bloco",
        total / 200
    );
    let _ = control.send_midi_at(
        MidiEvent::NoteOff {
            channel: MidiChannel::Ch1,
            note: 60,
            velocity: 0,
        },
        0,
    );
    let _ = rt.into_plugin();
}

#[test]
fn editor_probe_without_attaching() {
    let Some(path) = plugin_path() else {
        println!("SKIP: sem plugin de teste (ORB_VST3_TEST_PLUGIN)");
        return;
    };
    let _serial = lock_serial();
    let vsti = HostedVsti::load(&path).expect("o Dexed carrega");
    assert!(vsti.has_editor(), "o Dexed expõe um editor");
    let (w, h) = vsti.editor_size().expect("o tamanho do editor");
    println!("editor do Dexed: {w}x{h} (vista temporária, sem anexar)");
    assert!(w > 0 && h > 0, "o editor tem tamanho ({w}x{h})");
    // Abrir o editor precisa de uma janela nativa com display; esta VM não
    // tem display, por isso a abertura fica para a Fase 2 (Windows/macOS).
    if std::env::var_os("DISPLAY").is_none() && std::env::var_os("WAYLAND_DISPLAY").is_none() {
        println!("SKIP: abrir o editor precisa de display (Fase 2, Windows/macOS)");
    }
}

/// Fase 1 — o pior caso de contenção do caminho `HostedVsti`: a thread de áudio
/// processa 200 blocos enquanto a thread da UI martela o medidor
/// (`output_levels`, o mesmo mutex que `process_audio` trava em cada bloco). É
/// um limite superior — no desenho do slot a UI nunca lê o medidor do plugin
/// (o frame lê o pico do bus), por isso a contenção real é menor — e a média
/// tem de caber nos 500 us do critério do spike.
#[test]
fn block_time_under_meter_contention() {
    let Some(path) = plugin_path() else {
        println!("SKIP: sem plugin de teste (ORB_VST3_TEST_PLUGIN)");
        return;
    };
    let _serial = lock_serial();
    let mut vsti = HostedVsti::load(&path).expect("o Dexed carrega");
    vsti.note_on(MidiChannel::Ch1, 60, 100, 0)
        .expect("a nota liga");
    // Warm-up: 10 blocos, para a inicialização preguiçosa do plugin ficar fora
    // da medida.
    let mut left = [0.0f32; BLOCK_FRAMES];
    let mut right = [0.0f32; BLOCK_FRAMES];
    for _ in 0..10 {
        vsti.process_block(&mut left, &mut right)
            .expect("o warm-up");
    }
    let shared = std::sync::Arc::new(Mutex::new(vsti));
    let stop = std::sync::Arc::new(AtomicBool::new(false));
    let meter = {
        let shared = shared.clone();
        let stop = stop.clone();
        std::thread::spawn(move || {
            let mut reads = 0u64;
            while !stop.load(Ordering::Relaxed) {
                let _ = shared
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .output_levels();
                reads += 1;
            }
            reads
        })
    };
    let mut total = Duration::ZERO;
    let mut worst = Duration::ZERO;
    for _ in 0..200 {
        let start = Instant::now();
        shared
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .process_block(&mut left, &mut right)
            .expect("o bloco");
        let took = start.elapsed();
        total += took;
        worst = worst.max(took);
    }
    stop.store(true, Ordering::Relaxed);
    let reads = meter.join().expect("a thread do medidor");
    let mean = total / 200;
    println!(
        "bloco sob contenção do medidor: média {mean:?}, pior {worst:?}, {reads} leituras (200 blocos, Dexed)"
    );
    assert!(
        mean < Duration::from_micros(500),
        "a média {mean:?} passa os 500 us"
    );
}
