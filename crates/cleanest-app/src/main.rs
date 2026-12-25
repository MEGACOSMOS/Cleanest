#![windows_subsystem = "windows"]

mod demo;
mod flow;
mod lang;
mod pages;
mod shell;
mod theme;
mod widgets;
mod work;

use cleanest_core::platform::{process, shell as explorer};
use cleanest_core::settings::Settings;
use lang::Lang;
use shell::{Launch, Shell};
use windows_reactor::App;

fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let launch = Launch {
        demo: args.iter().any(|arg| arg == "--demo"),
        resume: args.iter().any(|arg| arg == "--resume"),
    };
    if !launch.demo && restarts_elevated(launch) {
        return;
    }
    if let Err(error) = App::run_component::<Shell>(launch) {
        runtime_missing(&error.to_string());
    }
}

/// Hands over to an elevated copy of the program, if that is what the user prefers. When they
/// decline the prompt this one carries on, so the program always opens.
fn restarts_elevated(launch: Launch) -> bool {
    if !Settings::load().elevate || !process::can_elevate() {
        return false;
    }
    let args = if launch.resume { "--resume" } else { "" };
    // On its own thread, because it initializes COM differently from the window.
    std::thread::spawn(move || process::restart_elevated(args).is_ok())
        .join()
        .unwrap_or(false)
}

/// The only message box in the program: without the runtime there is no window to use instead.
fn runtime_missing(error: &str) {
    const DOWNLOAD: &str = "https://learn.microsoft.com/windows/apps/windows-app-sdk/downloads";
    let lang = Lang::resolve(Settings::load().language);
    let text = lang.t(
        "O Cleanest precisa do Windows App Runtime 2.6 ou mais recente, da Microsoft. Abrir a página de transferência?",
        "Cleanest needs Microsoft's Windows App Runtime 2.6 or later. Open the download page?",
    );
    if explorer::ask("Cleanest", &format!("{text}\n\n{error}")) {
        explorer::open(DOWNLOAD);
    }
}
