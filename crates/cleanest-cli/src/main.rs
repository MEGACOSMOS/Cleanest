//! Scriptable access to the Cleanest engine.

use cleanest_core::command::Command;
use cleanest_core::leftovers::{self, Confidence, Footprint, Leftover};
use cleanest_core::uninstall::{self, Control, Event, Method, Outcome};
use cleanest_core::{App, Cancel, Source, discover, export, format_size, startup};
use std::process::ExitCode;
use std::sync::Mutex;

const HELP: &str = "\
Cleanest command line

Usage: cleanest-cli <command> [options]

Commands:
  list                 List installed applications
  uninstall <name>...  Uninstall applications by exact name or id
  leftovers            List abandoned folders, broken shortcuts and dead entries
  startup              List programs that start with Windows

Options:
  --json, --csv        Output format of `list`
  --all                Include system components and updates in `list`
  --interactive        Follow the windows of the uninstallers yourself
  --clean              Also remove high-confidence leftovers after `uninstall`
  --yes                Really uninstall; without it, only show what would happen
";

fn main() -> ExitCode {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let (flags, words): (Vec<_>, Vec<_>) = args.into_iter().partition(|arg| arg.starts_with("--"));
    let flag = |name: &str| flags.iter().any(|flag| flag == name);
    let known = [
        "--json", "--csv", "--all", "--interactive", "--clean", "--yes", "--help",
    ];
    if let Some(unknown) = flags.iter().find(|flag| !known.contains(&flag.as_str())) {
        eprintln!("Unknown option: {unknown}");
        return ExitCode::from(2);
    }
    match words.first().map(String::as_str) {
        Some("list") => {
            let mut apps = scan();
            if !flag("--all") {
                apps.retain(|app| !app.system && !app.update);
            }
            if flag("--json") {
                println!("{}", export::json(&apps));
            } else if flag("--csv") {
                print!("{}", export::csv(&apps));
            } else {
                for app in &apps {
                    println!(
                        "{:<48.48} {:<18.18} {:>10}  {:<10} {}",
                        app.name,
                        app.version,
                        app.size
                            .map(|size| format_size(size, '.'))
                            .unwrap_or_default(),
                        format!("{:?}", app.source),
                        app.installer.label(),
                    );
                }
                println!("{} applications", apps.len());
            }
            ExitCode::SUCCESS
        }
        Some("uninstall") if words.len() > 1 => uninstall_apps(
            &words[1..],
            flag("--interactive"),
            flag("--clean"),
            flag("--yes"),
        ),
        Some("leftovers") => {
            print_leftovers(&leftovers::orphans(&scan(), &Cancel::new()));
            ExitCode::SUCCESS
        }
        Some("startup") => {
            for entry in startup::scan() {
                println!(
                    "{} {:<44.44} {:<9} {}",
                    if entry.enabled { "[on] " } else { "[off]" },
                    entry.name,
                    format!("{:?}", entry.kind),
                    entry.command,
                );
            }
            ExitCode::SUCCESS
        }
        _ if flag("--help") => {
            print!("{HELP}");
            ExitCode::SUCCESS
        }
        _ => {
            eprint!("{HELP}");
            ExitCode::from(2)
        }
    }
}

fn scan() -> Vec<App> {
    discover::scan(discover::Options::default(), &Cancel::new())
}

fn print_leftovers(items: &[Leftover]) {
    for item in items {
        println!(
            "{:<7} {:>9}  {}",
            format!("{:?}", item.confidence()),
            if item.target.is_registry() {
                String::new()
            } else {
                format_size(item.size, '.')
            },
            item.target.display(),
        );
    }
    println!("{} items", items.len());
}

/// What would be done first to remove an application.
fn plan(app: &App, quiet: bool) -> String {
    let show = |command: Option<&Command>| match command {
        Some(command) => command.display(),
        None => app.installer.label().into(),
    };
    match Method::of(app, quiet) {
        Method::Silent if app.source == Source::Steam => "delete the files of the game".into(),
        Method::Silent => show(app.quiet.as_ref()),
        Method::Hidden => format!("{} (answered out of sight)", show(app.uninstall.as_ref())),
        Method::Window => format!("{} (opens a window)", show(app.uninstall.as_ref())),
        Method::Direct => "move its folder to the Recycle Bin".into(),
        Method::LeftoversOnly => "nothing to run, only leftovers to clean".into(),
    }
}

fn uninstall_apps(names: &[String], interactive: bool, clean: bool, confirmed: bool) -> ExitCode {
    let installed = scan();
    let mut targets = Vec::new();
    for name in names {
        let matches = installed
            .iter()
            .filter(|app| app.id == *name || app.name.eq_ignore_ascii_case(name))
            .collect::<Vec<_>>();
        match matches.as_slice() {
            [app] if app.protected => {
                eprintln!("{name}: protected by its publisher");
                return ExitCode::FAILURE;
            }
            [app] => targets.push((*app).clone()),
            [] => {
                eprintln!("{name}: not found");
                return ExitCode::FAILURE;
            }
            several => {
                eprintln!("{name}: matches several applications, use an id:");
                for app in several {
                    eprintln!("  {}", app.id);
                }
                return ExitCode::FAILURE;
            }
        }
    }
    if !confirmed {
        for app in &targets {
            println!("Would uninstall {}: {}", app.name, plan(app, !interactive));
        }
        println!("Nothing was changed. Add --yes to continue.");
        return ExitCode::SUCCESS;
    }

    let footprints = Footprint::capture(&targets);
    let outcomes = Mutex::new(vec![Outcome::Skipped; targets.len()]);
    let options = uninstall::Options {
        quiet: !interactive,
        parallel: 2,
        restore_point: false,
        // Nobody may be there to follow it.
        last_resort: false,
    };
    uninstall::run(&targets, options, &Control::default(), |event| match event {
        Event::Started(index) => println!("Uninstalling {}...", targets[index].name),
        Event::Finished(index, outcome) => {
            println!("{}: {outcome:?}", targets[index].name);
            outcomes.lock().unwrap()[index] = outcome;
        }
        Event::Trying(index, method) => {
            let doing = match method {
                Method::Hidden => "answering its wizard",
                Method::Direct => "removing it without its uninstaller",
                _ => return,
            };
            println!("{}: {doing}...", targets[index].name);
        }
        Event::RestorePointStarted | Event::RestorePointFinished(_) | Event::Postponed(_) => {}
    });

    let outcomes = outcomes.into_inner().unwrap();
    let removed = footprints
        .into_iter()
        .zip(&outcomes)
        .filter(|(_, outcome)| outcome.is_gone())
        .map(|(footprint, _)| footprint)
        .collect::<Vec<_>>();
    let mut failed = outcomes.iter().any(|outcome| !outcome.is_gone());
    if !removed.is_empty() {
        println!("\nLeftovers:");
        let items = leftovers::scan(&removed, &scan(), &Cancel::new(), |_| {});
        print_leftovers(&items);
        if clean {
            let safe = items
                .into_iter()
                .filter(|item| item.confidence() == Confidence::High)
                .collect::<Vec<_>>();
            let report = leftovers::remove(&safe, true, |_| {});
            println!("Removed {} of {} items", report.removed, safe.len());
            for (target, error) in &report.failed {
                eprintln!("{}: {error}", target.display());
            }
            if let Some(backup) = report.backup {
                println!("Registry backup: {}", backup.display());
            }
            failed |= !report.failed.is_empty();
        }
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
