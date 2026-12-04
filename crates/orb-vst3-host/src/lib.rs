//! Fase 0 (spike) — o Reborn 338 como host VST3, fora do app.
//!
//! Base: o crate `vst3-host` 0.11.2 (MIT), sobre o `vst3` 0.3.0, como decide o
//! plano (`memory/vst3-plano.md` §5, Fase 0). O spike prova, sem tocar no rack:
//!
//! 1. scan sem carregar o DSP (`discover`, só o `moduleinfo.json`);
//! 2. scan seguro fora do processo (`discover_safe`, o `vst3-host-probe`);
//! 3. carregar um instrumento e renderizar offline a 44,1 kHz em blocos de 64 (`HostedVsti`), com
//!    MIDI e `sampleOffset`;
//! 4. o caminho realtime (`RealtimeVsti`, o `play_realtime` do `vst3-host`);
//! 5. estado (`save_state` / `load_state`) e latência.
//!
//! O que este crate NÃO faz (Fases 1–4): UI, slot do rack, persistência no
//! `.rbse`, automação. O editor embutido só é provado aqui até
//! `has_editor` / `editor_size` (o `createView` sem anexar); abrir o editor
//! numa janela precisa de display e é trabalho da Fase 2, no Windows e no
//! macOS — nesta VM Linux sem display não há como provar a abertura.

use std::fmt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use vst3_host::audio::AudioBuffers;
use vst3_host::discovery::{ModuleInfo, SafeDiscoveryReport};
use vst3_host::midi::MidiChannel;
use vst3_host::plugin::{Plugin, PluginInfo};
use vst3_host::realtime::{RealtimePluginRunner, RtControl};

pub use vst3_host::midi::MidiChannel as Channel;
pub use vst3_host::midi::NoteId;

/// A taxa do motor (`docs/plugin.md` §4): o host roda o VSTi a 44,1 kHz, sem
/// resample.
pub const SAMPLE_RATE: f64 = 44100.0;

/// O bloco do motor (`frame/mod.rs`): `[f32; 64]`.
pub const BLOCK_FRAMES: usize = 64;

/// O erro do host. O `vst3-host` já tipa os seus; aqui só se acrescenta o
/// scan sem metadados e o instrumento que não é instrumento.
#[derive(Debug)]
pub enum Error {
    /// O `vst3-host` recusou a operação (load, process, estado, editor).
    Host(vst3_host::Error),
    /// E/S ao ler pastas ou o `moduleinfo.json`.
    Io(std::io::Error),
    /// O bundle não traz `moduleinfo.json`, então não há metadados sem carregar.
    NoModuleInfo(PathBuf),
    /// O bundle não declara nenhuma classe `Audio Module Class` instrumento.
    NotAnInstrument(PathBuf),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Host(e) => write!(f, "vst3-host: {e}"),
            Error::Io(e) => write!(f, "io: {e}"),
            Error::NoModuleInfo(p) => {
                write!(f, "{}: sem moduleinfo.json", p.display())
            }
            Error::NotAnInstrument(p) => {
                write!(f, "{}: sem classe instrumento", p.display())
            }
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Host(e) => Some(e),
            Error::Io(e) => Some(e),
            Error::NoModuleInfo(_) | Error::NotAnInstrument(_) => None,
        }
    }
}

impl From<vst3_host::Error> for Error {
    fn from(e: vst3_host::Error) -> Error {
        Error::Host(e)
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Error {
        Error::Io(e)
    }
}

/// O resultado das funções deste crate.
pub type Result<T> = std::result::Result<T, Error>;

/// Os metadados de um instrumento, lidos do `moduleinfo.json` sem carregar a
/// biblioteca (checklist 1 da Fase 0). `controller_class_id` é `Some` nos
/// plugins de componente duplo (JUCE e a maioria dos comerciais): o
/// controlador vive noutra classe e o host tem de o resolver por
/// `getControllerClassId` + factory + `IConnectionPoint` — nunca assumir que
/// ele está no componente.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PluginMeta {
    /// O caminho do bundle `.vst3`.
    pub path: PathBuf,
    /// O nome da classe instrumento.
    pub name: String,
    /// O vendedor da factory.
    pub vendor: String,
    /// A versão da classe instrumento.
    pub version: String,
    /// O class ID da classe instrumento (32 hex, maiúsculas).
    pub class_id: String,
    /// As subcategorias declaradas (`Instrument`, `Synth`, ...).
    pub sub_categories: Vec<String>,
    /// `true` quando `Instrument` está nas subcategorias.
    pub is_instrument: bool,
    /// O class ID da classe `Component Controller Class`, quando há uma.
    pub controller_class_id: Option<String>,
}

impl PluginMeta {
    fn from_module_info(path: &Path, info: &ModuleInfo) -> Option<PluginMeta> {
        let class = info
            .classes
            .iter()
            .find(|c| c.category == "Audio Module Class")?;
        let controller = info
            .classes
            .iter()
            .find(|c| c.category == "Component Controller Class")
            .map(|c| c.class_id.clone());
        Some(PluginMeta {
            path: path.to_path_buf(),
            name: class.name.clone(),
            vendor: info.factory.vendor.clone(),
            version: class.version.clone(),
            class_id: class.class_id.clone(),
            is_instrument: class.sub_categories.iter().any(|s| s == "Instrument"),
            sub_categories: class.sub_categories.clone(),
            controller_class_id: controller,
        })
    }
}

/// As pastas padrão de VST3 por plataforma (plano §5, Fase 0).
pub fn default_scan_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
        #[cfg(target_os = "linux")]
        dirs.push(home.join(".vst3"));
        #[cfg(target_os = "macos")]
        dirs.push(home.join("Library/Audio/Plug-Ins/VST3"));
        #[cfg(target_os = "windows")]
        dirs.push(home.join("AppData/Roaming/VST3"));
    }
    #[cfg(target_os = "linux")]
    dirs.extend([
        PathBuf::from("/usr/lib/vst3"),
        PathBuf::from("/usr/local/lib/vst3"),
    ]);
    #[cfg(target_os = "macos")]
    dirs.push(PathBuf::from("/Library/Audio/Plug-Ins/VST3"));
    #[cfg(target_os = "windows")]
    dirs.push(PathBuf::from(r"C:\Program Files\Common Files\VST3"));
    dirs
}

/// Lê os metadados de um bundle `.vst3` sem carregar a biblioteca: só o
/// `moduleinfo.json` (SDK 3.7.9+). Sem ele, `Err(NoModuleInfo)` — o scan
/// nunca carrega código desconhecido para descobrir o que ele é.
pub fn read_meta(path: &Path) -> Result<PluginMeta> {
    let info = vst3_host::discovery::read_module_info(path)?
        .ok_or_else(|| Error::NoModuleInfo(path.to_path_buf()))?;
    PluginMeta::from_module_info(path, &info)
        .ok_or_else(|| Error::NotAnInstrument(path.to_path_buf()))
}

/// Descobre os instrumentos de uma pasta, só pelo `moduleinfo.json`.
/// Bundles sem `moduleinfo.json` ou sem classe instrumento são ignorados —
/// o scan lista o que conhece sem executar nada.
pub fn discover_in(dir: &Path) -> Result<Vec<PluginMeta>> {
    let mut metas = Vec::new();
    for bundle in vst3_host::discovery::scan_directories(&[dir.to_path_buf()])? {
        if let Ok(meta) = read_meta(&bundle) {
            metas.push(meta);
        }
    }
    Ok(metas)
}

/// Descobre os instrumentos de várias pastas, só pelo `moduleinfo.json`.
pub fn discover(dirs: &[PathBuf]) -> Result<Vec<PluginMeta>> {
    let mut metas = Vec::new();
    for dir in dirs {
        metas.extend(discover_in(dir)?);
    }
    Ok(metas)
}

/// O scan seguro: cada `.vst3` é introspectado num processo filho descartável
/// (`vst3-host-probe`), então um plugin que aborte na inicialização mata o
/// filho, não o app — e o relatório regista-o em `skipped` em vez de falhar
/// o scan inteiro.
///
/// O binário do probe é procurado ao lado do executável corrente (ou em
/// `target/{debug,release}` quando corre sob o cargo) ou em
/// `VST3_HOST_PROBE_PATH`; é o binário deste crate
/// (`cargo build -p orb-vst3-host --bin vst3-host-probe`), com o protocolo do
/// probe do `vst3-host`. Sem ele o scan não corre e o relatório traz
/// `error: Some(..)` com `scan_ran() == false` — "não correu" não é "não há
/// plugins".
pub fn discover_safe(dirs: &[PathBuf], timeout: Duration) -> SafeDiscoveryReport {
    vst3_host::discover_plugins_safe(dirs, timeout)
}

/// Um parâmetro do plugin, na escala 0..1 do controlador.
#[derive(Debug, Clone, PartialEq)]
pub struct ParamInfo {
    /// O id do parâmetro no controlador.
    pub id: u32,
    /// O nome de exibição.
    pub name: String,
    /// O valor normalizado actual (0..1).
    pub value: f64,
}

/// O resultado do render offline de uma nota.
#[derive(Debug, Clone, PartialEq)]
pub struct RenderStats {
    /// As amostras renderizadas (os blocos de 64, aparados ao segundo pedido).
    pub samples: usize,
    /// Os blocos de 64 processados.
    pub blocks: usize,
    /// O pico absoluto (0..1+) nos dois canais.
    pub peak: f32,
    /// O RMS dos dois canais.
    pub rms: f32,
    /// O índice da primeira amostra não silenciosa, se alguma soou.
    pub first_nonzero: Option<usize>,
}

/// Um instrumento VST3 carregado, a 44,1 kHz em blocos de 64.
///
/// O `load` já deixa o processamento a correr (`start_processing`); o
/// `Drop` do `vst3-host` desliga o plugin. Os buffers de áudio são
/// reutilizados entre blocos: o `process_block` não aloca.
pub struct HostedVsti {
    plugin: Plugin,
    buffers: AudioBuffers,
}

impl HostedVsti {
    /// Carrega o instrumento de `path` e deixa-o a processar a 44,1 kHz em
    /// blocos de 64, com 0 entradas e 2 saídas de áudio. O controlador é o
    /// que o `vst3-host` resolve (componente único ou duplo, por
    /// `getControllerClassId` + factory + `IConnectionPoint`).
    pub fn load(path: &Path) -> Result<HostedVsti> {
        let mut host = vst3_host::Vst3Host::builder()
            .sample_rate(SAMPLE_RATE)
            .block_size(BLOCK_FRAMES)
            .input_channels(0)
            .output_channels(2)
            .build()?;
        let mut plugin = host.load_plugin(path)?;
        plugin.start_processing()?;
        Ok(HostedVsti {
            plugin,
            buffers: AudioBuffers::new(0, 2, BLOCK_FRAMES, SAMPLE_RATE),
        })
    }

    /// A identidade do plugin carregado (nome, vendedor, versão, class ID).
    pub fn info(&self) -> &PluginInfo {
        self.plugin.info()
    }

    /// Os parâmetros do controlador (nome + valor 0..1). Vazio aqui seria o
    /// sintoma do bug do controlador de componente duplo — o teste do spike
    /// exige lista não vazia num plugin real.
    pub fn parameters(&self) -> Result<Vec<ParamInfo>> {
        Ok(self
            .plugin
            .get_parameters()?
            .iter()
            .map(|p| ParamInfo {
                id: p.id,
                name: p.name.clone(),
                value: p.value,
            })
            .collect())
    }

    /// Um parâmetro pelo id, na escala 0..1.
    pub fn set_parameter(&mut self, id: u32, value: f64) -> Result<()> {
        Ok(self.plugin.set_parameter(id, value)?)
    }

    /// Uma nota, no canal dado, a soar no `sample_offset` do próximo bloco
    /// de 64 (0..64). Devolve o id da nota, para o `note_off`.
    pub fn note_on(
        &mut self,
        channel: MidiChannel,
        note: u8,
        velocity: u8,
        sample_offset: i32,
    ) -> Result<NoteId> {
        Ok(self
            .plugin
            .note_on_at(channel, note, velocity, sample_offset)?)
    }

    /// Solta a nota do `note_on`, no `sample_offset` do próximo bloco.
    pub fn note_off(&mut self, id: NoteId, sample_offset: i32) -> Result<()> {
        Ok(self.plugin.note_off_at(id, sample_offset)?)
    }

    /// Um bloco de 64 frames a 44,1 kHz: estéreo para fora, em `left`/`right`.
    pub fn process_block(
        &mut self,
        left: &mut [f32; BLOCK_FRAMES],
        right: &mut [f32; BLOCK_FRAMES],
    ) -> Result<()> {
        self.buffers.clear();
        self.plugin.process_audio(&mut self.buffers)?;
        left.copy_from_slice(&self.buffers.outputs[0]);
        right.copy_from_slice(&self.buffers.outputs[1]);
        Ok(())
    }

    /// Renderiza `seconds` segundos offline com uma nota ligada no início e
    /// desligada a meio. A nota soa a partir do `sample_offset` do primeiro
    /// bloco, o que prova o `sampleOffset` dentro do bloco de 64.
    pub fn render_note(
        &mut self,
        note: u8,
        velocity: u8,
        seconds: f32,
        sample_offset: i32,
    ) -> Result<RenderStats> {
        let total = (seconds as f64 * SAMPLE_RATE).round() as usize;
        let blocks = total.div_ceil(BLOCK_FRAMES);
        let off_block = blocks / 2;
        let id = self.note_on(Channel::Ch1, note, velocity, sample_offset)?;
        let mut peak: f32 = 0.0;
        let mut sum_sq: f64 = 0.0;
        let mut counted: usize = 0;
        let mut first_nonzero = None;
        let mut left = [0.0f32; BLOCK_FRAMES];
        let mut right = [0.0f32; BLOCK_FRAMES];
        for block in 0..blocks {
            if block == off_block {
                self.note_off(id, 0)?;
            }
            self.process_block(&mut left, &mut right)?;
            for i in 0..BLOCK_FRAMES {
                let at = block * BLOCK_FRAMES + i;
                if at >= total {
                    break;
                }
                let a = left[i].abs().max(right[i].abs());
                if a > peak {
                    peak = a;
                }
                sum_sq += f64::from(left[i]) * f64::from(left[i]);
                sum_sq += f64::from(right[i]) * f64::from(right[i]);
                counted += 2;
                if first_nonzero.is_none() && a > 1e-6 {
                    first_nonzero = Some(at);
                }
            }
        }
        let rms = if counted > 0 {
            (sum_sq / counted as f64).sqrt() as f32
        } else {
            0.0
        };
        Ok(RenderStats {
            samples: total,
            blocks,
            peak,
            rms,
            first_nonzero,
        })
    }

    /// O blob de estado opaco (`IComponent::getState`) — o que a Fase 3
    /// guarda no `.rbse`.
    pub fn save_state(&self) -> Result<Vec<u8>> {
        Ok(self.plugin.save_state()?)
    }

    /// Repõe o blob guardado (`IComponent::setState`).
    pub fn load_state(&mut self, data: &[u8]) -> Result<()> {
        Ok(self.plugin.load_state(data)?)
    }

    /// A latência declarada pelo plugin, em amostras (Fase 4 compensa-a).
    pub fn latency_samples(&self) -> u32 {
        self.plugin.latency_samples()
    }

    /// Os picos de saída que a UI lê (o medidor que `process_audio` trava em
    /// cada bloco — a contenção que o teste da Fase 1 mede). Não existe no
    /// caminho realtime, cujo medidor lê atômicos sem travar a thread de áudio.
    pub fn output_levels(&self) -> (f32, f32) {
        let levels = self.plugin.get_output_levels();
        let peak = |index: usize| {
            levels
                .channels
                .get(index)
                .map(|level| level.peak)
                .unwrap_or(0.0)
        };
        (peak(0), peak(1))
    }

    /// Se o controlador expõe um editor (`createView` devolve uma vista).
    pub fn has_editor(&self) -> bool {
        self.plugin.has_editor()
    }

    /// O tamanho preferido do editor, sem o anexar a nenhuma janela (cria e
    /// liberta uma vista temporária). É o tamanho que a Fase 2 dá ao slot.
    pub fn editor_size(&self) -> Result<(i32, i32)> {
        Ok(self.plugin.get_editor_size()?)
    }

    /// Passa o plugin para o caminho realtime (`play_realtime`): o runner
    /// vive na thread de áudio e o `RtControl` recebe o MIDI da thread de
    /// controlo sem travar. O processamento é parado aqui e recomeçado pelo
    /// `RealtimeVsti::start`.
    pub fn into_realtime(mut self) -> (RealtimeVsti, RtControl) {
        let _ = self.plugin.stop_processing();
        let HostedVsti { plugin, .. } = self;
        let (runner, control) = RealtimePluginRunner::new(plugin, 1024);
        (
            RealtimeVsti {
                runner,
                buffers: AudioBuffers::new(0, 2, BLOCK_FRAMES, SAMPLE_RATE),
            },
            control,
        )
    }
}

/// O instrumento no caminho realtime do `vst3-host` (`play_realtime`).
///
/// Ressalva registada pelo próprio crate (a sua doc do `RealtimePluginRunner`):
/// o caminho ainda não é totalmente lock-free — o `process` toma alguns
/// mutexes curtos e sem contenção por bloco (as filas de parâmetros/eventos e
/// o medidor de nível; o `Plugin::process_audio` trava o `audio_levels` em
/// cada bloco). Nenhum deles é tomado por outra thread enquanto o runner é
/// dono do plugin, fora o `get_output_levels` da UI, que só lê o medidor.
/// A Fase 1 tem de medir a contenção no pior caso antes de pôr isto no
/// callback de áudio do app; o teste do spike mede as alocações e o tempo
/// por bloco, e regista os mutexes como ressalva, não como prova de ausência.
pub struct RealtimeVsti {
    runner: RealtimePluginRunner,
    buffers: AudioBuffers,
}

impl RealtimeVsti {
    /// Começa o processamento na thread que chama o `process_block`.
    pub fn start(&mut self) -> Result<()> {
        Ok(self.runner.start()?)
    }

    /// Um bloco de 64 frames no caminho realtime.
    pub fn process_block(
        &mut self,
        left: &mut [f32; BLOCK_FRAMES],
        right: &mut [f32; BLOCK_FRAMES],
    ) -> Result<()> {
        self.buffers.clear();
        self.runner.process(&mut self.buffers)?;
        left.copy_from_slice(&self.buffers.outputs[0]);
        right.copy_from_slice(&self.buffers.outputs[1]);
        Ok(())
    }

    /// Devolve o plugin subjacente (pára o runner).
    pub fn into_plugin(self) -> Plugin {
        self.runner.into_plugin()
    }
}
