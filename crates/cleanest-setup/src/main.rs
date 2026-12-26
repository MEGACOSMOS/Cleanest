//! Installs Cleanest for every user of the computer, or removes it.
//!
//! The same program does both. The build script decides which: with the files of Cleanest inside it
//! is the installer, and without them the uninstaller.

#![windows_subsystem = "windows"]

mod window;

use cleanest_core::platform::{env, process, runtime, shell};
use setup::install::Layout;
use setup::texts::Texts;
use std::path::Path;
use std::process::ExitCode;
use window::{Job, Window};
use windows_reactor::App;

include!(concat!(env!("OUT_DIR"), "/payload.rs"));

fn main() -> ExitCode {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let quiet = args.iter().any(|arg| arg == "--quiet");
    let root = args
        .iter()
        .position(|arg| arg == "--root")
        .and_then(|index| args.get(index + 1));
    // A folder cannot be removed while a program works in it.
    _ = std::env::set_current_dir(env::windows_dir());

    let layout = match root {
        // Installs inside a folder, to try it out without touching the system.
        Some(root) if !process::is_elevated() => Ok(Layout::inside(Path::new(root))),
        _ => Layout::system(),
    };
    let layout = match layout {
        Ok(layout) => layout,
        Err(error) => {
            shell::tell("Cleanest", &error.to_string());
            return ExitCode::FAILURE;
        }
    };
    let job = Job::new(layout, PAYLOAD);
    if quiet {
        if !PAYLOAD.is_empty() && !runtime::is_installed() {
            // Cleanest asks for it later if this fails.
            runtime::install(true);
        }
        return job.run(false).map_or(ExitCode::FAILURE, |()| ExitCode::SUCCESS);
    }

    let texts = Texts::current();
    // On its own thread, because it initializes COM differently from the window.
    let ready = {
        let job = job.clone();
        std::thread::spawn(move || prepare(&job, texts)).join().unwrap_or(false)
    };
    if ready && let Err(error) = App::run_component::<Window>(job) {
        shell::tell("Cleanest", &error.to_string());
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

/// Makes sure that there is a runtime to draw the window with. These are the only message boxes,
/// since without it there is nothing else to ask with. Returns whether to open the window.
fn prepare(job: &Job, texts: &Texts) -> bool {
    if runtime::is_installed() {
        return true;
    }
    if job.is_uninstall() {
        if shell::ask("Cleanest", texts.uninstall_title)
            && let Err(error) = job.run(false)
        {
            shell::tell("Cleanest", &error);
        }
        return false;
    }
    if !shell::ask("Cleanest", texts.runtime) {
        return false;
    }
    let installed = runtime::install(false);
    if !installed && shell::ask("Cleanest", texts.runtime_failed) {
        shell::open(runtime::DOWNLOAD);
    }
    installed
}
