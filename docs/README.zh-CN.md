<div align="center">

<img src="../assets/cleanest.png" width="96" alt="">

# Cleanest

**适用于 Windows 11 的批量卸载工具，连注册表也一并清理。**

选好应用，点一次“卸载”即可。Cleanest 会尽可能静默卸载，找出它们留下的文件和注册表项，并在备份后一并清理。

[**下载 Cleanest**](https://github.com/MEGACOSMOS/Cleanest/releases/latest/download/Cleanest-Setup.exe) · [所有版本](https://github.com/MEGACOSMOS/Cleanest/releases)

[English](../README.md) ·
[Deutsch](README.de.md) ·
[Español](README.es.md) ·
[Français](README.fr.md) ·
[Italiano](README.it.md) ·
[Nederlands](README.nl.md) ·
[Polski](README.pl.md) ·
[Português (Brasil)](README.pt-BR.md) ·
[Português (Portugal)](README.pt-PT.md) ·
[Русский](README.ru.md) ·
[日本語](README.ja.md) ·
**简体中文**

![应用列表，已选择三个应用](apps.png)

</div>

## 每次卸载后清理注册表

许多卸载程序删除了程序，却把它的键留在注册表里。卸载应用之前，Cleanest 会记下它的文件夹、程序和快捷方式。卸载程序结束后，它会在注册表中查找留下的内容：

| 位置 | 能找到什么 |
| --- | --- |
| `Software\<App>`, `Software\<Publisher>\<App>` | 应用自身的设置，位于应用名称或发布者名称下 |
| `…\CurrentVersion\Uninstall` | 让已卸载的应用仍留在已安装应用列表中的条目 |
| `…\CurrentVersion\App Paths` | 用于打开已删除文件夹中程序的命令 |
| `…\CurrentVersion\Run`, `RunOnce` | 指向已删除文件夹的启动项 |
| `…\FirewallPolicy\FirewallRules` | 针对已删除文件夹中程序的 Windows 防火墙规则 |
| `…\AppCompatFlags`, `…\MuiCache` | Windows 为这些程序保存的兼容性设置和名称 |
| `…\Microsoft\Tracing` | 为应用的程序创建的跟踪键 |

它会搜索当前用户和整台电脑的键（`HKCU` 和 `HKLM`），包括 32 位程序的键（`WOW6432Node`）。

![已卸载应用的残留，其中四个注册表项标记为安全](registry.png)

- **理由一目了然**。每个键都会标记为“安全”、“可能”或“不确定”，依据是它与应用的联系：名称、发布者，或已删除文件夹中的路径。如果另一个已安装的应用有相同的名称或发布者，等级就会降低。默认只选中安全的项目，将鼠标指向某一行即可查看理由。
- **先备份，再删除**。每个键都会先导出为 `.reg` 文件，保存在 `%LOCALAPPDATA%\Cleanest\Backups` 中带日期的文件夹里。打开该文件即可恢复。如果导出失败，该键会保持原样。
- **绝不触碰 Windows 自己的键**。由 Windows 或多个应用共用的键绝不会被删除。在这些键里，Cleanest 只删除该应用的条目，并在删除前再次检查每一项。
- **旧条目也能清理**。“清理”页面可以随时找出已不存在的应用的条目，以及废弃的文件夹和失效的快捷方式。
- **文件夹也一并清理**。应用在 Program Files、AppData、ProgramData、Common Files 和 Temp 中的文件夹都会删除，周围因此变空的文件夹（例如发布者的文件夹）也不会留下。

## 从头到尾静默运行

Cleanest 能识别每个卸载程序的类型，并用相应的静默参数运行它，因此不会打开任何向导。点击“卸载”后立即开始，并显示每个应用正在以哪种方式移除。

![正在卸载四个应用：两个已完成，第三个的向导正在自动回答](uninstalling.png)

支持 Windows Installer、WiX、Inno Setup、NSIS、Squirrel、InstallBuilder、Chromium、NVIDIA、WinGet、Microsoft Store、Scoop 和 Chocolatey，以及任何自带静默命令的应用。它还能删除 Steam 游戏的文件，从而卸载游戏。

- **批量进行**。在安全的情况下，静默卸载会并行运行，数量由您决定。
- **清理也是静默的**。文件会移到回收站，注册表项会先备份再删除，全程没有任何对话框。只有当某个项目放不进回收站时，Windows 才会询问。
- **只需授权一次**。Cleanest 以管理员身份打开，因此 Windows 只询问一次，而不是每个应用都问。您可以在“设置”中关闭此功能。
- **自动回答向导**。没有静默模式的卸载程序会在第二个 Windows 桌面上打开，该桌面从不显示，Cleanest 会在那里点击“下一步”、“是”或“卸载”。它绝不会同意重新启动 Windows。
- **没有卸载程序也行**。如果向导卡住，Cleanest 会关闭应用，把它的文件夹移到回收站，并在备份注册表项之后删除它的快捷方式、服务、计划任务以及应用列表中的条目。对于杀毒软件、VPN、驱动程序以及可能不只属于该应用的文件夹，它会拒绝这样做。
- **不会放弃**。一种方式失败时，Cleanest 会立即改用下一种。只有全部失败时，才会在其他应用完成后为您打开向导。
- **最后确认**。无论卸载程序怎么说，Cleanest 都会确认应用确实已经消失。
- **通过命令行**。以下命令会卸载应用并清理其安全的残留（文件和注册表），不要求确认。请在以管理员身份打开的终端中运行：

  ```powershell
  cleanest-cli uninstall "应用名称" --clean --yes
  ```

## 此外

- **比 Windows 设置找到的更多**。注册表中的程序、Microsoft Store、Steam、Scoop、Chocolatey，以及 Windows 不知道的程序。
- **只有一个窗口**。查看进度、核对残留和查看结果都是同一页面上的步骤，而不是一堆弹窗。
- **在线搜索**。右键单击应用，即可在线搜索它的名称。
- **启动项**。查看哪些程序随 Windows 启动，并关闭不需要的。
- **为 Windows 11 打造**。原生 WinUI 3，支持浅色和深色，动画流畅。

| ![应用详细信息（浅色主题）](details.png) | ![随 Windows 启动的程序](startup.png) |
| --- | --- |

## 安装

1. 下载 [`Cleanest-Setup.exe`](https://github.com/MEGACOSMOS/Cleanest/releases/latest/download/Cleanest-Setup.exe) 并打开。需要 Windows 11 (x64)。
2. 选择**安装**。Windows 只会请求一次权限。

Cleanest 会为电脑的所有用户安装到 `C:\Program Files\Cleanest`，并添加“开始”菜单快捷方式、“设置 › 应用”中用于卸载的条目，以及可在每个新终端中使用的 `cleanest-cli` 命令。如果已有 0.2 或更早的版本，它会被替换，您的设置会保留。

Cleanest 需要 [Windows App Runtime](https://learn.microsoft.com/windows/apps/windows-app-sdk/downloads) 2.6 或更高版本。如果缺少，安装程序会提议从 Microsoft 获取。

如需不显示任何窗口进行安装，例如在多台电脑上，请以管理员身份运行 `Cleanest-Setup.exe --quiet`。

各版本均使用本项目自己的证书签名。Windows 不认识该证书，因此首次运行时可能会发出警告。要确认下载的文件是原版，请比对其证书：

```powershell
(Get-AuthenticodeSignature Cleanest-Setup.exe).SignerCertificate.Thumbprint
# 91B4C3329FFE50BDED7DC2971FECC048641336D4
```

## 命令行

```powershell
cleanest-cli list --json
cleanest-cli uninstall "应用名称"                 # 只显示将要执行的操作
cleanest-cli uninstall "应用名称" --clean --yes   # 卸载并清理安全的残留
cleanest-cli leftovers
cleanest-cli startup
```

## 语言

应用支持十二种语言。它默认使用 Windows 的语言，您也可以在“设置”中选择其他语言。如果应用或本页中有读起来不自然的句子，欢迎通过 pull request 改正：应用的每种语言都是 [`crates/cleanest-app/src/lang`](../crates/cleanest-app/src/lang) 中的一个文件。

## 许可证

[Apache License 2.0](../LICENSE)。应用所含组件的许可证见 [THIRD-PARTY.txt](../THIRD-PARTY.txt)，也可在应用的“设置”›“许可证”中查看。

Cleanest 是 Marcin Szeniak 的 [Bulk Crap Uninstaller](https://github.com/BCUninstaller/Bulk-Crap-Uninstaller) 的分支，用 Rust 从头重写。

如需从源代码构建，请参阅[英文 README](../README.md#build)。
