//! O probe do scan seguro: o processo filho descartável que introspecta um
//! `.vst3` fora do processo do app.
//!
//! É o mesmo nome e protocolo do `vst3-host-probe` do `vst3-host` 0.11.2, e a
//! mesma introspecção (`vst3_host::get_detailed_plugin_info`): argv[1] é o
//! caminho do plugin, o resultado sai como uma linha de JSON no stdout e
//! qualquer falha sai com código não-zero. O `discover_plugins_safe` do
//! `vst3-host` procura este binário ao lado do executável (ou em
//! `target/{debug,release}` sob o cargo) ou em `VST3_HOST_PROBE_PATH`.
//!
//! Um plugin que aborte na inicialização mata este processo, não o app: o
//! pai vê a morte por sinal e salta o plugin em vez de morrer com ele.
//!
//! Desvio do stdout (a diferença para o probe do `vst3-host`): o pai lê só a
//! PRIMEIRA linha do stdout à espera do JSON, e há plugins faladores — o
//! Dexed imprime um banner ASCII no stdout ao carregar — o que quebra o
//! protocolo de duas maneiras: a primeira linha lida é o banner, não o JSON,
//! e quando o pai larga o pipe o `println!` do JSON rebenta com EPIPE (o
//! `println!` entra em pânico quando a escrita falha; exit 101). Por isso,
//! no Unix, o probe guarda o stdout, desvia o fd 1 para `/dev/null` durante
//! a introspecção (o banner do plugin vai para o lixo) e escreve o JSON no
//! fd guardado. Sem o desvio o `discover_plugins_safe` do `vst3-host`
//! 0.11.2 falha em qualquer plugin que escreva no stdout ao carregar —
//! provado no spike com o Dexed (ver `tests/spike.rs`).

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

/// O sítio onde o JSON sai: o stdout guardado (Unix, com o desvio) ou o
/// stdout normal.
enum JsonOut {
    #[cfg(unix)]
    Saved(std::fs::File),
    Stdout(std::io::Stdout),
}

impl Write for JsonOut {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        match self {
            #[cfg(unix)]
            JsonOut::Saved(f) => f.write(buf),
            JsonOut::Stdout(f) => f.write(buf),
        }
    }

    fn flush(&mut self) -> std::io::Result<()> {
        match self {
            #[cfg(unix)]
            JsonOut::Saved(f) => f.flush(),
            JsonOut::Stdout(f) => f.flush(),
        }
    }
}

/// No Unix, guarda o stdout e desvia o fd 1 para `/dev/null` até ao fim do
/// processo. Devolve o ficheiro do stdout guardado, para onde o JSON sai.
/// Fora do Unix não há desvio (o Windows precisa do `SetStdHandle`; Fase 1).
#[cfg(unix)]
fn silence_plugin_stdout() -> Option<std::fs::File> {
    use std::os::unix::io::FromRawFd;
    unsafe {
        let saved = libc::dup(1);
        if saved < 0 {
            return None;
        }
        let null = libc::open(c"/dev/null".as_ptr(), libc::O_WRONLY);
        if null < 0 {
            libc::close(saved);
            return None;
        }
        if libc::dup2(null, 1) < 0 {
            libc::close(null);
            libc::close(saved);
            return None;
        }
        libc::close(null);
        Some(std::fs::File::from_raw_fd(saved))
    }
}

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    let Some(path) = args.next() else {
        eprintln!("usage: vst3-host-probe <path-to-plugin.vst3>");
        return ExitCode::from(2);
    };
    let path = PathBuf::from(path);

    // O desvio é instalado ANTES de carregar o plugin: o banner (e qualquer
    // outra escrita do plugin no stdout) vai para /dev/null.
    #[cfg(unix)]
    let mut out = match silence_plugin_stdout() {
        Some(f) => JsonOut::Saved(f),
        None => JsonOut::Stdout(std::io::stdout()),
    };
    #[cfg(not(unix))]
    let mut out = JsonOut::Stdout(std::io::stdout());

    match vst3_host::get_detailed_plugin_info(&path) {
        Ok(info) => match serde_json::to_string(&info) {
            // `writeln!`, não `println!`: uma escrita falhada é um código de
            // saída, nunca um pânico (o `println!` entra em pânico com EPIPE
            // e o pai regista-o como crash do plugin).
            Ok(json) => match writeln!(out, "{json}").and_then(|_| out.flush()) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("failed to write plugin info: {e}");
                    ExitCode::from(3)
                }
            },
            Err(e) => {
                eprintln!("failed to serialize plugin info: {e}");
                ExitCode::from(3)
            }
        },
        Err(e) => {
            eprintln!("failed to introspect {}: {e}", path.display());
            ExitCode::FAILURE
        }
    }
}
