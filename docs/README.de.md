<div align="center">

<img src="../assets/cleanest.png" width="96" alt="">

# Cleanest

**Ein Massen-Deinstallationsprogramm für Windows 11, das auch die Registrierung bereinigt.**

Wählen Sie die Apps aus und klicken Sie einmal auf Deinstallieren. Cleanest entfernt sie still, wann
immer es geht, findet zurückgelassene Dateien und Registrierungseinträge und bereinigt auch diese,
mit Sicherung.

[**Cleanest herunterladen**](https://github.com/MEGACOSMOS/Cleanest/releases/latest/download/Cleanest-Setup.exe) · [Alle Versionen](https://github.com/MEGACOSMOS/Cleanest/releases)

[English](../README.md) ·
**Deutsch** ·
[Español](README.es.md) ·
[Français](README.fr.md) ·
[Italiano](README.it.md) ·
[Nederlands](README.nl.md) ·
[Polski](README.pl.md) ·
[Português (Brasil)](README.pt-BR.md) ·
[Português (Portugal)](README.pt-PT.md) ·
[Русский](README.ru.md) ·
[日本語](README.ja.md) ·
[简体中文](README.zh-CN.md)

![Die App-Liste mit drei ausgewählten Apps](apps.png)

</div>

## Bereinigung der Registrierung nach jeder Deinstallation

Viele Deinstallationsprogramme löschen das Programm und lassen seine Schlüssel in der Registrierung
zurück. Bevor eine App entfernt wird, merkt sich Cleanest ihren Ordner, ihre Programme und ihre
Verknüpfungen. Danach durchsucht es die Registrierung nach dem, was geblieben ist:

| Wo | Was es findet |
| --- | --- |
| `Software\<App>`, `Software\<Publisher>\<App>` | Die Einstellungen der App, unter ihrem Namen oder dem ihres Herausgebers |
| `…\CurrentVersion\Uninstall` | Den Eintrag, der eine entfernte App in der Liste der installierten Apps hält |
| `…\CurrentVersion\App Paths` | Befehle, die Programme aus dem entfernten Ordner öffnen |
| `…\CurrentVersion\Run`, `RunOnce` | Autostart-Einträge, die auf den entfernten Ordner zeigen |
| `…\FirewallPolicy\FirewallRules` | Regeln der Windows-Firewall für Programme im entfernten Ordner |
| `…\AppCompatFlags`, `…\MuiCache` | Kompatibilitätseinstellungen und Namen, die Windows für diese Programme gespeichert hat |
| `…\Microsoft\Tracing` | Ablaufverfolgungsschlüssel, die für die Programme der App angelegt wurden |

Durchsucht werden die Schlüssel des aktuellen Benutzers und des ganzen PCs (`HKCU` und `HKLM`), auch
die der 32-Bit-Programme (`WOW6432Node`).

![Reste einer entfernten App, mit vier als sicher markierten Registrierungseinträgen](registry.png)

- **Sie sehen, warum.** Jeder Schlüssel wird als Sicher, Wahrscheinlich oder Unsicher eingestuft, je
  nachdem, was ihn mit der App verbindet: ihr Name, ihr Herausgeber oder ein Pfad im entfernten
  Ordner. Die Stufe sinkt, wenn eine andere installierte App denselben Namen oder Herausgeber hat.
  Nur die sicheren sind vorausgewählt, und wenn Sie auf eine Zeile zeigen, sehen Sie die Gründe.
- **Erst sichern, dann entfernen.** Jeder Schlüssel wird zuerst in eine `.reg`-Datei exportiert, in
  einen Ordner mit Datum unter `%LOCALAPPDATA%\Cleanest\Backups`. Öffnen Sie diese Datei, um ihn
  wiederherzustellen. Schlägt der Export fehl, bleibt der Schlüssel, wo er ist.
- **Die Schlüssel von Windows sind tabu.** Schlüssel, die sich Windows oder mehrere Apps teilen,
  werden nie gelöscht. Darin entfernt Cleanest nur die Einträge dieser App und prüft jeden
  unmittelbar davor noch einmal.
- **Auch alte Einträge.** Die Seite Bereinigung findet jederzeit Einträge von Apps, die es nicht
  mehr gibt, sowie verwaiste Ordner und defekte Verknüpfungen.
- **Ordner ebenso.** Auch die eigenen Ordner der App in Program Files, AppData, ProgramData, Common
  Files und Temp verschwinden, ebenso die Ordner darum herum, die dadurch leer werden, etwa der des
  Herausgebers.

## Still von Anfang bis Ende

Cleanest erkennt, womit ein Deinstallationsprogramm erstellt wurde, und startet es mit den passenden
stillen Parametern, sodass sich kein Assistent öffnet. Es beginnt, sobald Sie auf Deinstallieren
klicken, und zeigt, wie jede App entfernt wird.

![Deinstallation von vier Apps: Zwei sind fertig, und der Assistent der dritten wird automatisch beantwortet](uninstalling.png)

Erkannt werden Windows Installer, WiX, Inno Setup, NSIS, Squirrel, InstallBuilder, Chromium, NVIDIA,
WinGet, Microsoft Store, Scoop und Chocolatey sowie jede App, die einen eigenen stillen Befehl
angibt. Auch Steam-Spiele entfernt Cleanest, indem es ihre Dateien löscht.

- **Mehrere gleichzeitig.** Stille Deinstallationen laufen parallel, wenn das sicher ist, und Sie
  bestimmen, wie viele.
- **Auch die Bereinigung ist still.** Dateien kommen in den Papierkorb, Registrierungseinträge
  werden gesichert und entfernt, ganz ohne Dialogfeld. Windows fragt nur, wenn etwas nicht in den
  Papierkorb passt.
- **Eine einzige Nachfrage.** Cleanest öffnet sich als Administrator, daher fragt Windows einmal und
  nicht bei jeder App. In den Einstellungen lässt sich das abschalten.
- **Assistenten werden für Sie beantwortet.** Ein Deinstallationsprogramm ohne stillen Modus öffnet
  sich auf einem zweiten Windows-Desktop, der nie angezeigt wird, und Cleanest klickt dort auf
  Weiter, Ja oder Deinstallieren. Einem Neustart von Windows stimmt es nie zu.
- **Es geht auch ohne Deinstallationsprogramm.** Bleibt der Assistent hängen, schließt Cleanest die
  App, legt ihren Ordner in den Papierkorb und entfernt ihre Verknüpfungen, Dienste, geplanten
  Aufgaben und den Eintrag in der App-Liste, nachdem es die Registrierungsschlüssel gesichert hat.
  Bei Virenschutz, VPNs, Treibern und Ordnern, die vielleicht nicht nur dieser App gehören, lehnt es
  das ab.
- **Es gibt nicht auf.** Scheitert ein Weg, geht Cleanest sofort zum nächsten über. Nur wenn alle
  scheitern, öffnet sich der Assistent für Sie, sobald die anderen Apps fertig sind.
- **Am Ende geprüft.** Was das Deinstallationsprogramm auch meldet: Cleanest vergewissert sich, dass
  die App wirklich weg ist.
- **Über die Befehlszeile.** Dieser Befehl deinstalliert eine App und bereinigt ihre sicheren Reste,
  Dateien und Registrierung, ohne Bestätigung. Verwenden Sie ein als Administrator geöffnetes
  Terminal:

  ```powershell
  cleanest-cli uninstall "Name der App" --clean --yes
  ```

## Außerdem

- **Findet mehr als die Windows-Einstellungen.** Programme aus der Registrierung, Microsoft Store,
  Steam, Scoop, Chocolatey und Programme, die Windows nicht kennt.
- **Ein Fenster.** Verfolgen, Reste ansehen und das Ergebnis lesen sind Schritte derselben Seite,
  kein Stapel von Pop-ups.
- **Online nachschlagen.** Klicken Sie mit der rechten Maustaste auf eine App, um online nach ihrem
  Namen zu suchen.
- **Autostart.** Sehen Sie, was mit Windows startet, und schalten Sie ab, was Sie nicht brauchen.
- **Für Windows 11 gemacht.** Natives WinUI 3, hell und dunkel, mit flüssigen Animationen.

| ![Details einer App im hellen Design](details.png) | ![Programme, die mit Windows starten](startup.png) |
| --- | --- |

## Installieren

1. Laden Sie
   [`Cleanest-Setup.exe`](https://github.com/MEGACOSMOS/Cleanest/releases/latest/download/Cleanest-Setup.exe)
   herunter und öffnen Sie die Datei. Sie brauchen Windows 11 (x64).
2. Wählen Sie **Installieren**. Windows fragt einmal nach der Berechtigung.

Cleanest wird für alle Benutzer des PCs in `C:\Program Files\Cleanest` installiert. Dazu kommen eine
Verknüpfung im Startmenü, ein Eintrag unter Einstellungen › Apps zum Deinstallieren und der Befehl
`cleanest-cli` in jedem neuen Terminal. Version 0.2 oder älter wird ersetzt, Ihre Einstellungen
bleiben erhalten.

Cleanest benötigt die [Windows App
Runtime](https://learn.microsoft.com/windows/apps/windows-app-sdk/downloads) 2.6 oder neuer. Fehlt
sie, bietet das Installationsprogramm an, sie von Microsoft zu holen.

Für eine Installation ganz ohne Fenster, etwa auf mehreren PCs, führen Sie `Cleanest-Setup.exe
--quiet` als Administrator aus.

Die Versionen sind mit dem eigenen Zertifikat des Projekts signiert. Windows kennt es nicht und
warnt deshalb möglicherweise beim ersten Mal. Ob ein Download das Original ist, zeigt der Vergleich
des Zertifikats:

```powershell
(Get-AuthenticodeSignature Cleanest-Setup.exe).SignerCertificate.Thumbprint
# 91B4C3329FFE50BDED7DC2971FECC048641336D4
```

## Befehlszeile

```powershell
cleanest-cli list --json
cleanest-cli uninstall "Name der App"                 # zeigt nur, was es tun würde
cleanest-cli uninstall "Name der App" --clean --yes   # deinstalliert und bereinigt die sicheren Reste
cleanest-cli leftovers
cleanest-cli startup
```

## Sprachen

Die App spricht zwölf Sprachen. Sie folgt der von Windows, und in den Einstellungen können Sie eine
andere wählen. Klingt ein Satz falsch, in der App oder hier? Korrekturen sind als Pull Request
willkommen: Jede Sprache der App ist eine Datei in
[`crates/cleanest-app/src/lang`](../crates/cleanest-app/src/lang).

## Lizenz

[Apache License 2.0](../LICENSE). Die Lizenzen der Komponenten der App stehen in
[THIRD-PARTY.txt](../THIRD-PARTY.txt) und in der App unter Einstellungen › Lizenzen.

Cleanest ist ein Fork von [Bulk Crap
Uninstaller](https://github.com/BCUninstaller/Bulk-Crap-Uninstaller) von Marcin Szeniak, von Grund
auf neu geschrieben in Rust.

Wie Sie Cleanest aus dem Quellcode erstellen, steht in der [englischen README](../README.md#build).
