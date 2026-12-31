<div align="center">

<img src="../assets/cleanest.png" width="96" alt="">

# Cleanest

**レジストリまできれいにする、Windows 11 用の一括アンインストーラーです。**

アプリを選んで、[アンインストール] を 1 回押すだけです。Cleanest は可能な限りサイレントでアプリを削除し、残されたファイルとレジストリ項目を見つけて、バックアップを取ってから削除します。

[**Cleanest をダウンロード**](https://github.com/MEGACOSMOS/Cleanest/releases/latest/download/Cleanest-Setup.exe) · [すべてのバージョン](https://github.com/MEGACOSMOS/Cleanest/releases)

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
**日本語** ·
[简体中文](README.zh-CN.md)

![3 つのアプリを選択したアプリの一覧](apps.png)

</div>

## アンインストールのたびにレジストリをクリーンアップ

多くのアンインストーラーは、プログラムを削除してもレジストリ キーを残します。Cleanest はアプリを削除する前に、フォルダー、プログラム、ショートカットを記録します。アンインストーラーが終了すると、レジストリに残ったものを探します。

| 場所 | 見つかるもの |
| --- | --- |
| `Software\<App>`, `Software\<Publisher>\<App>` | アプリ自身の設定 (アプリ名または発行元名のキー) |
| `…\CurrentVersion\Uninstall` | 削除したアプリを、インストール済みアプリの一覧に残してしまう項目 |
| `…\CurrentVersion\App Paths` | 削除したフォルダーのプログラムを開くコマンド |
| `…\CurrentVersion\Run`, `RunOnce` | 削除したフォルダーを指すスタートアップ項目 |
| `…\FirewallPolicy\FirewallRules` | 削除したフォルダーのプログラムに対する Windows ファイアウォールの規則 |
| `…\AppCompatFlags`, `…\MuiCache` | それらのプログラムについて Windows が保存した互換性設定と名前 |
| `…\Microsoft\Tracing` | アプリのプログラム用に作られたトレース キー |

現在のユーザーと PC 全体のキー (`HKCU` と `HKLM`) を検索します。32 ビット プログラムのキー (`WOW6432Node`) も対象です。

![削除したアプリの残存項目。4 つのレジストリ項目が安全と表示されています](registry.png)

- **理由がわかります**。各キーには「安全」「おそらく安全」「不明」のいずれかが付きます。判断の材料は、アプリの名前、発行元、削除したフォルダー内のパスです。インストール済みの別のアプリと名前や発行元が同じ場合は、評価が下がります。最初から選択されるのは安全なものだけで、行にポインターを合わせると理由が表示されます。
- **削除の前にバックアップ**。各キーは、まず `.reg` ファイルに書き出されます。保存先は `%LOCALAPPDATA%\Cleanest\Backups` にある日付付きのフォルダーです。このファイルを開くと元に戻せます。書き出しに失敗したキーは削除されません。
- **Windows のキーには触れません**。Windows や複数のアプリが共有するキーは、決して削除しません。その中では該当するアプリの項目だけを削除し、直前にもう一度確認します。
- **古い項目も**。[クリーンアップ] ページでは、すでに存在しないアプリの項目を、放置されたフォルダーやリンク切れのショートカットと一緒にいつでも探せます。
- **フォルダーも**。Program Files、AppData、ProgramData、Common Files、Temp にあるアプリ自身のフォルダーも削除します。その結果空になった、発行元などのフォルダーも残しません。

## 最初から最後までサイレント

Cleanest はアンインストーラーの種類を判別し、それに合ったサイレント オプションで実行するので、ウィザードは開きません。[アンインストール] を押すとすぐに始まり、各アプリをどの方法で削除しているかが表示されます。

![4 つのアプリをアンインストール中。2 つは完了し、3 つ目のウィザードには自動で応答しています](uninstalling.png)

Windows Installer、WiX、Inno Setup、NSIS、Squirrel、InstallBuilder、Chromium、NVIDIA、WinGet、Microsoft Store、Scoop、Chocolatey と、独自のサイレント コマンドを登録しているアプリに対応しています。Steam のゲームも、ファイルを削除してアンインストールします。

- **まとめて実行**。サイレントのアンインストーラーは、安全な場合に並行して実行されます。同時に実行する数は選べます。
- **クリーンアップもサイレント**。ファイルはごみ箱に移動し、レジストリ項目はバックアップしてから削除します。ダイアログは表示されません。ごみ箱に入りきらないものがある場合だけ、Windows が確認します。
- **許可の確認は 1 回だけ**。Cleanest は管理者として開くため、Windows の確認はアプリごとではなく 1 回で済みます。この動作は [設定] でオフにできます。
- **ウィザードには自動で応答**。サイレント モードのないアンインストーラーは、画面に表示されることのない 2 つ目の Windows デスクトップで開き、Cleanest がそこで [次へ]、[はい]、[アンインストール] を押します。Windows の再起動に同意することはありません。
- **アンインストーラーなしでも削除**。ウィザードが止まってしまった場合、Cleanest はアプリを閉じてフォルダーをごみ箱に移動し、レジストリ キーをバックアップしてから、ショートカット、サービス、スケジュールされたタスク、アプリ一覧の項目を削除します。ウイルス対策ソフト、VPN、ドライバー、そのアプリ専用とは限らないフォルダーには行いません。
- **あきらめない**。ある方法が失敗すると、Cleanest はすぐに次の方法に進みます。すべて失敗した場合だけ、ほかのアプリが終わってからウィザードが開きます。
- **最後に確認**。アンインストーラーの報告にかかわらず、アプリが本当になくなったことを Cleanest が確認します。
- **コマンド ラインから**。次のコマンドは、確認なしでアプリをアンインストールし、安全な残存項目 (ファイルとレジストリ) を削除します。管理者として開いたターミナルで実行してください。

  ```powershell
  cleanest-cli uninstall "アプリ名" --clean --yes
  ```

## そのほか

- **Windows の [設定] より多くを検出**。レジストリのプログラム、Microsoft Store、Steam、Scoop、Chocolatey に加え、Windows が認識していないプログラムも見つけます。
- **ウィンドウは 1 つ**。進行状況、残存項目のチェック、結果の表示は、同じページの手順です。ポップアップが重なることはありません。
- **オンラインで検索**。アプリを右クリックすると、その名前をオンラインで検索できます。
- **スタートアップ**。Windows と同時に起動するものを確認し、不要なものをオフにできます。
- **Windows 11 のために**。ネイティブの WinUI 3。ライトとダークに対応し、アニメーションも滑らかです。

| ![アプリの詳細 (ライト テーマ)](details.png) | ![Windows と同時に起動するプログラム](startup.png) |
| --- | --- |

## インストール

1. [`Cleanest-Setup.exe`](https://github.com/MEGACOSMOS/Cleanest/releases/latest/download/Cleanest-Setup.exe) をダウンロードして開きます。Windows 11 (x64) が必要です。
2. **[インストール]** を選びます。Windows が許可を求めるのは 1 回だけです。

Cleanest は PC のすべてのユーザー向けに `C:\Program Files\Cleanest` へインストールされます。スタート メニューのショートカット、アンインストールするための [設定] › [アプリ] の項目、新しく開いたターミナルで使える `cleanest-cli` コマンドも追加されます。バージョン 0.2 以前がある場合は置き換えられ、設定はそのまま残ります。

Cleanest には [Windows App Runtime](https://learn.microsoft.com/windows/apps/windows-app-sdk/downloads) 2.6 以降が必要です。ない場合は、インストーラーが Microsoft からの入手を提案します。

複数の PC に入れるときなど、ウィンドウを表示せずにインストールするには、`Cleanest-Setup.exe --quiet` を管理者として実行します。

各バージョンは、このプロジェクト独自の証明書で署名されています。Windows はこの証明書を認識していないため、初回に警告が表示されることがあります。ダウンロードしたファイルが本物かどうかは、証明書を比べて確認できます。

```powershell
(Get-AuthenticodeSignature Cleanest-Setup.exe).SignerCertificate.Thumbprint
# 91B4C3329FFE50BDED7DC2971FECC048641336D4
```

## コマンド ライン

```powershell
cleanest-cli list --json
cleanest-cli uninstall "アプリ名"                 # 実行内容を表示するだけ
cleanest-cli uninstall "アプリ名" --clean --yes   # アンインストールして安全な残存項目を削除
cleanest-cli leftovers
cleanest-cli startup
```

## 言語

アプリは 12 の言語に対応しています。Windows の言語に従い、[設定] で別の言語を選ぶこともできます。アプリやこのページに不自然な文があれば、プル リクエストでの修正を歓迎します。アプリの各言語は、[`crates/cleanest-app/src/lang`](../crates/cleanest-app/src/lang) にある 1 つのファイルです。

## ライセンス

[Apache License 2.0](../LICENSE)。アプリに含まれるコンポーネントのライセンスは [THIRD-PARTY.txt](../THIRD-PARTY.txt) と、アプリの [設定] › [ライセンス] にあります。

Cleanest は、Marcin Szeniak 氏の [Bulk Crap Uninstaller](https://github.com/BCUninstaller/Bulk-Crap-Uninstaller) のフォークで、Rust で一から書き直したものです。

ソース コードからのビルド方法は、[英語の README](../README.md#build) をご覧ください。
