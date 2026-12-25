<div align="center">

<img src="assets/cleanest.png" width="96" alt="">

# Cleanest

**A bulk uninstaller for Windows 11 that finishes the job.**

Pick the apps, press Uninstall once, and Cleanest removes them, finds what they left behind and cleans it.

[**Download Cleanest.exe**](https://github.com/MEGACOSMOS/Cleanest/releases/latest/download/Cleanest.exe) · [All releases](https://github.com/MEGACOSMOS/Cleanest/releases)

![The app list with three apps selected](docs/apps.png)

</div>

## Features

- **Many apps at once.** Silent uninstallers run first and in parallel when that is safe. Those that
  can only show a wizard are left for the end, one at a time.
- **One window.** Reviewing, following, checking leftovers and seeing the result are steps of the
  same page, not a pile of pop-ups.
- **One permission prompt.** Cleanest opens as administrator, so Windows asks once instead of once
  per app. If you decline it still opens, and you can turn this off in Settings.
- **Careful with leftovers.** Each folder, shortcut and registry key gets a confidence level, and
  only the safe ones come selected. Files go to the Recycle Bin and registry keys are exported to a
  `.reg` file before they are removed.
- **Finds more than Settings does.** Programs in the registry, Microsoft Store, Steam, Scoop,
  Chocolatey, and programs that Windows does not know about.
- **Startup and cleanup.** Turn off what starts with Windows, and find abandoned folders, broken
  shortcuts and entries of apps that no longer exist.
- **Made for Windows 11.** Native WinUI 3, light and dark, with smooth animations.

| | |
| --- | --- |
| ![Leftovers, each with a confidence level](docs/leftovers.png) | ![The result: apps removed, leftovers cleaned and space freed](docs/done.png) |
| ![Details of an app, in the light theme](docs/details.png) | ![Programs that start with Windows](docs/startup.png) |

## Languages

English, Deutsch, Español, Français, Italiano, Nederlands, Polski, Português (Brasil), Português
(Portugal), Русский, 日本語 and 简体中文. Cleanest follows the language of Windows, and you can choose
another in Settings.

Found a sentence that sounds wrong? Each language is one file in
[`crates/cleanest-app/src/lang`](crates/cleanest-app/src/lang), and corrections are welcome.

## Install

1. You need Windows 11 (x64) with the
   [Windows App Runtime](https://learn.microsoft.com/windows/apps/windows-app-sdk/downloads) 2.6 or
   later.
2. Download [`Cleanest.exe`](https://github.com/MEGACOSMOS/Cleanest/releases/latest/download/Cleanest.exe)
   and open it. It is a single file, with no installer.

The zip in each [release](https://github.com/MEGACOSMOS/Cleanest/releases) also has the command line
tool.

Releases are signed with the project's own certificate. Windows does not know it, so it may warn you
the first time. To check that a download is the original, compare its certificate:

```powershell
(Get-AuthenticodeSignature Cleanest.exe).SignerCertificate.Thumbprint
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

## Build

You need Rust with the `x86_64-pc-windows-gnullvm` target and
[LLVM-MinGW](https://github.com/mstorsjo/llvm-mingw) in `~\.toolchains`.

```powershell
scripts\build.ps1            # release build in dist\
scripts\build.ps1 -Demo      # opens with made-up data, without touching the PC
scripts\build.ps1 -Test      # tests and clippy
scripts\build.ps1 -Package   # signed release files, after scripts\sign.ps1 -Create
scripts\install.ps1          # installs the build for the current user
```

| Crate | What it does |
| --- | --- |
| [`cleanest-core`](crates/cleanest-core) | The engine: finds and uninstalls apps, finds and removes leftovers. No interface. |
| [`cleanest-app`](crates/cleanest-app) | The WinUI 3 interface, with [`windows-reactor`](https://crates.io/crates/windows-reactor). |
| [`cleanest-cli`](crates/cleanest-cli) | The command line, on the same engine. |

Settings and registry backups are kept in `%LOCALAPPDATA%\Cleanest`.

## License

[Apache License 2.0](LICENSE). The licenses of the components in the app are in
[THIRD-PARTY.txt](THIRD-PARTY.txt), and in the app under Settings › Licenses.

Cleanest is a fork of [Bulk Crap Uninstaller](https://github.com/BCUninstaller/Bulk-Crap-Uninstaller)
by Marcin Szeniak, rewritten from scratch in Rust.
