<div align="center">

<img src="assets/cleanest.png" width="96" alt="">

# Cleanest

**A bulk uninstaller for Windows 11 that cleans the registry too.**

Pick the apps and press Uninstall once. Cleanest removes them silently whenever it can, finds the
files and registry entries they left behind, and cleans those too, with a backup.

[**Download Cleanest**](https://github.com/MEGACOSMOS/Cleanest/releases/latest/download/Cleanest-Setup.exe) · [All releases](https://github.com/MEGACOSMOS/Cleanest/releases)

**English** ·
[Deutsch](docs/README.de.md) ·
[Español](docs/README.es.md) ·
[Français](docs/README.fr.md) ·
[Italiano](docs/README.it.md) ·
[Nederlands](docs/README.nl.md) ·
[Polski](docs/README.pl.md) ·
[Português (Brasil)](docs/README.pt-BR.md) ·
[Português (Portugal)](docs/README.pt-PT.md) ·
[Русский](docs/README.ru.md) ·
[日本語](docs/README.ja.md) ·
[简体中文](docs/README.zh-CN.md)

![The app list with three apps selected](docs/apps.png)

</div>

## Registry cleanup after every uninstall

Many uninstallers delete the program and leave its keys in the registry. Before removing an app,
Cleanest takes note of its folder, programs and shortcuts. When the uninstaller ends, it searches
the registry for what stayed:

| Where | What it finds |
| --- | --- |
| `Software\<App>`, `Software\<Publisher>\<App>` | The app's own settings, under its name or its publisher's |
| `…\CurrentVersion\Uninstall` | The entry that keeps a removed app in the list of installed apps |
| `…\CurrentVersion\App Paths` | Commands that open programs from the removed folder |
| `…\CurrentVersion\Run`, `RunOnce` | Startup entries that point to the removed folder |
| `…\FirewallPolicy\FirewallRules` | Windows Firewall rules for programs in the removed folder |
| `…\AppCompatFlags`, `…\MuiCache` | Compatibility settings and names that Windows kept for those programs |
| `…\Microsoft\Tracing` | Tracing keys created for the app's programs |

It searches the keys of the current user and of the whole PC (`HKCU` and `HKLM`), including those of
32-bit programs (`WOW6432Node`).

![Leftovers of a removed app, with four registry entries marked as safe](docs/registry.png)

- **You see why.** Each key is marked Safe, Likely or Unsure, depending on what ties it to the app:
  its name, its publisher or a path into the removed folder. The mark goes down when another
  installed app shares that name or publisher. Only the safe ones come selected, and pointing at a
  line shows the reasons.
- **Backup before removing.** Each key is first exported to a `.reg` file, in a dated folder in
  `%LOCALAPPDATA%\Cleanest\Backups`. Open that file to put it back. If the export fails, the key
  stays where it is.
- **Windows' own keys are off limits.** Keys shared by Windows or by several apps are never deleted.
  Inside them, Cleanest only removes the entries of that app, and checks each one again right
  before.
- **Old entries too.** At any time, the Cleanup page finds the entries of apps that no longer exist,
  as well as abandoned folders and broken shortcuts.
- **Folders too.** The app's own folders in Program Files, AppData, ProgramData, Common Files and
  Temp go as well, and so do those that end up empty around them, such as the one of its publisher.

## Silent from start to finish

Cleanest recognizes how each uninstaller was made and runs it with its silent switches, so no wizard
opens. It starts as soon as you press Uninstall, and shows how each app is being removed.

![Four apps being uninstalled: two are done, and the wizard of the third is answered automatically](docs/uninstalling.png)

It recognizes Windows Installer, WiX, Inno Setup, NSIS, Squirrel, InstallBuilder, Chromium, NVIDIA,
WinGet, Microsoft Store, Scoop and Chocolatey, and any app that declares its own silent command. It
also removes Steam games, by deleting their files.

- **Many at once.** Silent uninstallers run in parallel when that is safe, and you choose how many.
- **Cleaning is silent too.** Files go to the Recycle Bin, and registry entries are backed up and
  removed, without any dialog. Windows only asks when something does not fit in the Recycle Bin.
- **One permission prompt.** Cleanest opens as administrator, so Windows asks once instead of once
  per app. You can turn this off in Settings.
- **Wizards are answered for you.** An uninstaller without a silent mode opens on a second Windows
  desktop that is never shown, and Cleanest presses Next, Yes or Uninstall there. It never agrees to
  restart Windows.
- **It works without the uninstaller too.** If the wizard gets stuck, Cleanest closes the app, sends
  its folder to the Recycle Bin and removes its shortcuts, services, scheduled tasks and entry in
  the list of apps, after backing up the registry keys. It refuses to do this to antivirus, VPNs,
  drivers and folders that may not belong to that app alone.
- **It does not give up.** When one way fails, Cleanest goes on to the next at once. Only if they
  all fail does the wizard open for you, after the other apps are done.
- **Checked at the end.** Whatever the uninstaller says, Cleanest confirms that the app is really
  gone.
- **From the command line.** This uninstalls an app and cleans its safe leftovers, files and
  registry, without asking for confirmation. Use a terminal opened as administrator:

  ```powershell
  cleanest-cli uninstall "App name" --clean --yes
  ```

## Also

- **Finds more than Settings does.** Programs in the registry, Microsoft Store, Steam, Scoop,
  Chocolatey, and programs that Windows does not know about.
- **One window.** Following the process, checking leftovers and seeing the result are steps of the
  same page, not a pile of pop-ups.
- **Look it up.** Right-click an app to search for its name online.
- **Startup.** See what starts with Windows and turn off what you do not need.
- **Made for Windows 11.** Native WinUI 3, light and dark, with smooth animations.

| ![Details of an app, in the light theme](docs/details.png) | ![Programs that start with Windows](docs/startup.png) |
| --- | --- |

## Install

1. Download
   [`Cleanest-Setup.exe`](https://github.com/MEGACOSMOS/Cleanest/releases/latest/download/Cleanest-Setup.exe)
   and open it. You need Windows 11 (x64).
2. Choose **Install**. Windows asks for permission once.

Cleanest is installed for everyone who uses the PC, in `C:\Program Files\Cleanest`. It gets a
shortcut in the Start menu, an entry in Settings › Apps to uninstall it, and the `cleanest-cli`
command in every new terminal. If you have version 0.2 or earlier, it is replaced and your settings
stay.

Cleanest needs the [Windows App
Runtime](https://learn.microsoft.com/windows/apps/windows-app-sdk/downloads) 2.6 or later. If it is
missing, the installer offers to get it from Microsoft.

To install without any window, for example on several PCs, run `Cleanest-Setup.exe --quiet` as
administrator.

Releases are signed with the project's own certificate. Windows does not know it, so it may warn you
the first time. To check that a download is the original, compare its certificate:

```powershell
(Get-AuthenticodeSignature Cleanest-Setup.exe).SignerCertificate.Thumbprint
# 91B4C3329FFE50BDED7DC2971FECC048641336D4
```

## Command line

```powershell
cleanest-cli list --json
cleanest-cli uninstall "App name"                 # only shows what it would do
cleanest-cli uninstall "App name" --clean --yes   # uninstalls and cleans the safe leftovers
cleanest-cli leftovers
cleanest-cli startup
```

## Languages

The app speaks twelve languages. It follows that of Windows, and you can choose another in Settings.
Found a sentence that sounds wrong, in the app or here? Corrections are welcome as a pull request:
each language of the app is one file in
[`crates/cleanest-app/src/lang`](crates/cleanest-app/src/lang).

## Build

You need Rust with the `x86_64-pc-windows-gnullvm` target and
[LLVM-MinGW](https://github.com/mstorsjo/llvm-mingw) in `~\.toolchains`.

```powershell
scripts\build.ps1            # the installer, in dist\release\
scripts\build.ps1 -Demo      # opens with made-up data, without touching the PC
scripts\build.ps1 -Test      # tests and clippy
scripts\build.ps1 -Package   # the same, signed, after scripts\sign.ps1 -Create
```

| Crate | What it does |
| --- | --- |
| [`cleanest-core`](crates/cleanest-core) | The engine: finds and uninstalls apps, finds and removes leftovers. No interface. |
| [`cleanest-app`](crates/cleanest-app) | The WinUI 3 interface, with [`windows-reactor`](https://crates.io/crates/windows-reactor). |
| [`cleanest-cli`](crates/cleanest-cli) | The command line, on the same engine. |
| [`cleanest-setup`](crates/cleanest-setup) | The installer and the uninstaller. |

## License

[Apache License 2.0](LICENSE). The licenses of the components in the app are in
[THIRD-PARTY.txt](THIRD-PARTY.txt), and in the app under Settings › Licenses.

Cleanest is a fork of [Bulk Crap
Uninstaller](https://github.com/BCUninstaller/Bulk-Crap-Uninstaller) by Marcin Szeniak, rewritten
from scratch in Rust.
