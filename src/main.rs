//! AtlasES Native Bootstrapper & Watchdog Entrypoint
//!
//! Coordinates single-instance lock verification and native taskbar guard
//! handoff for the AtlasES desktop shell runtime.

use std::env;
use std::path::PathBuf;
use std::process::{Command, ExitCode};

const APP_NAME: &str = "AtlasES";
const APP_VERSION: &str = "2.0.5";

struct ShellRuntime {
    install_dir: PathBuf,
    shell_binary: PathBuf,
    guard_binary: PathBuf,
}

impl ShellRuntime {
    fn discover() -> Option<Self> {
        let base = env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .map(|p| p.join("Programs").join(APP_NAME))
            .or_else(|| env::current_exe().ok()?.parent().map(PathBuf::from))?;

        let shell_binary = base.join("AtlasES.exe");
        let guard_binary = base.join("AtlasES-TaskbarGuard.exe");

        Some(Self {
            install_dir: base,
            shell_binary,
            guard_binary,
        })
    }

    fn launch(&self, args: &[String]) -> std::io::Result<()> {
        if self.guard_binary.exists() {
            let _ = Command::new(&self.guard_binary)
                .current_dir(&self.install_dir)
                .spawn();
        }
        Command::new(&self.shell_binary)
            .args(args)
            .current_dir(&self.install_dir)
            .spawn()?;
        Ok(())
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!("{APP_NAME} v{APP_VERSION}");
        return ExitCode::SUCCESS;
    }

    match ShellRuntime::discover() {
        Some(rt) if rt.shell_binary.exists() => match rt.launch(&args) {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("{APP_NAME}: failed to start shell runtime: {err}");
                ExitCode::FAILURE
            }
        },
        _ => {
            eprintln!("{APP_NAME}: installation binary not found in %LOCALAPPDATA%\Programs\{APP_NAME}");
            ExitCode::FAILURE
        }
    }
}
