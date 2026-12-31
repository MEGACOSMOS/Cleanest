<div align="center">

<img src="../assets/cleanest.png" width="96" alt="">

# Cleanest

**Een bulkverwijderprogramma voor Windows 11 dat ook het register opschoont.**

Kies de apps en klik één keer op Verwijderen. Cleanest verwijdert ze stil wanneer dat kan, vindt de
bestanden en registervermeldingen die ze achterlieten en ruimt die ook op, met een back-up.

[**Cleanest downloaden**](https://github.com/MEGACOSMOS/Cleanest/releases/latest/download/Cleanest-Setup.exe) · [Alle versies](https://github.com/MEGACOSMOS/Cleanest/releases)

[English](../README.md) ·
[Deutsch](README.de.md) ·
[Español](README.es.md) ·
[Français](README.fr.md) ·
[Italiano](README.it.md) ·
**Nederlands** ·
[Polski](README.pl.md) ·
[Português (Brasil)](README.pt-BR.md) ·
[Português (Portugal)](README.pt-PT.md) ·
[Русский](README.ru.md) ·
[日本語](README.ja.md) ·
[简体中文](README.zh-CN.md)

![De app-lijst met drie geselecteerde apps](apps.png)

</div>

## Register opschonen na elke verwijdering

Veel verwijderprogramma's wissen het programma en laten de sleutels ervan in het register staan.
Voordat een app wordt verwijderd, noteert Cleanest de map, de programma's en de snelkoppelingen.
Daarna zoekt het in het register naar wat is achtergebleven:

| Waar | Wat het vindt |
| --- | --- |
| `Software\<App>`, `Software\<Publisher>\<App>` | De instellingen van de app zelf, onder de eigen naam of die van de uitgever |
| `…\CurrentVersion\Uninstall` | De vermelding die een verwijderde app in de lijst met geïnstalleerde apps houdt |
| `…\CurrentVersion\App Paths` | Opdrachten die programma's uit de verwijderde map openen |
| `…\CurrentVersion\Run`, `RunOnce` | Opstartvermeldingen die naar de verwijderde map wijzen |
| `…\FirewallPolicy\FirewallRules` | Regels van Windows Firewall voor programma's in de verwijderde map |
| `…\AppCompatFlags`, `…\MuiCache` | Compatibiliteitsinstellingen en namen die Windows voor die programma's bewaarde |
| `…\Microsoft\Tracing` | Traceringssleutels die voor de programma's van de app zijn gemaakt |

Het doorzoekt de sleutels van de huidige gebruiker en van de hele pc (`HKCU` en `HKLM`), ook die van
32-bits programma's (`WOW6432Node`).

![Restanten van een verwijderde app, met vier registervermeldingen die als veilig zijn gemarkeerd](registry.png)

- **Je ziet waarom.** Elke sleutel krijgt het label Veilig, Waarschijnlijk of Onzeker, afhankelijk
  van wat hem met de app verbindt: de naam, de uitgever of een pad in de verwijderde map. Het label
  daalt als een andere geïnstalleerde app dezelfde naam of uitgever heeft. Alleen de veilige zijn
  vooraf geselecteerd, en als je een regel aanwijst, zie je de redenen.
- **Eerst een back-up.** Elke sleutel wordt eerst geëxporteerd naar een `.reg`-bestand, in een map
  met de datum in `%LOCALAPPDATA%\Cleanest\Backups`. Open dat bestand om hem terug te zetten.
  Mislukt de export, dan blijft de sleutel staan.
- **Van de sleutels van Windows blijft het af.** Sleutels die Windows of meerdere apps delen, worden
  nooit verwijderd. Daarbinnen verwijdert Cleanest alleen de vermeldingen van die ene app, en
  controleert het elke vermelding vlak ervoor nog eens.
- **Ook oude vermeldingen.** De pagina Opschonen vindt op elk moment vermeldingen van apps die niet
  meer bestaan, en ook achtergebleven mappen en defecte snelkoppelingen.
- **Mappen ook.** De eigen mappen van de app in Program Files, AppData, ProgramData, Common Files en
  Temp gaan mee weg, net als de mappen eromheen die daardoor leeg raken, zoals die van de uitgever.

## Stil van begin tot eind

Cleanest herkent waarmee een verwijderprogramma is gemaakt en start het met de bijbehorende stille
opties, zodat er geen wizard opent. Het begint zodra je op Verwijderen klikt en laat zien hoe elke
app wordt verwijderd.

![Vier apps worden verwijderd: twee zijn klaar, en de wizard van de derde wordt automatisch beantwoord](uninstalling.png)

Het herkent Windows Installer, WiX, Inno Setup, NSIS, Squirrel, InstallBuilder, Chromium, NVIDIA,
WinGet, Microsoft Store, Scoop en Chocolatey, en elke app die een eigen stille opdracht opgeeft. Ook
Steam-games verwijdert het, door hun bestanden te wissen.

- **Veel tegelijk.** Stille verwijderingen lopen parallel als dat veilig is, en jij kiest hoeveel.
- **Opschonen gaat ook stil.** Bestanden gaan naar de Prullenbak, en van registervermeldingen wordt
  een back-up gemaakt voordat ze verdwijnen, zonder enig dialoogvenster. Windows vraagt alleen iets
  als een item niet in de Prullenbak past.
- **Eén keer toestemming.** Cleanest opent als administrator, dus Windows vraagt het één keer en
  niet voor elke app. Je kunt dit uitzetten in Instellingen.
- **Wizards worden voor je beantwoord.** Een verwijderprogramma zonder stille modus opent op een
  tweede Windows-bureaublad dat nooit wordt getoond, en Cleanest klikt daar op Volgende, Ja of
  Verwijderen. Het stemt er nooit mee in om Windows opnieuw op te starten.
- **Het kan ook zonder verwijderprogramma.** Loopt de wizard vast, dan sluit Cleanest de app,
  verplaatst het de map naar de Prullenbak en verwijdert het de snelkoppelingen, services, geplande
  taken en de vermelding in de lijst met apps, nadat er een back-up van de registersleutels is
  gemaakt. Bij antivirus, VPN's, stuurprogramma's en mappen die misschien niet alleen van die app
  zijn, weigert het dit.
- **Het geeft niet op.** Mislukt een manier, dan gaat Cleanest meteen door met de volgende. Alleen
  als ze allemaal mislukken, opent de wizard voor jou, nadat de andere apps klaar zijn.
- **Aan het eind gecontroleerd.** Wat het verwijderprogramma ook zegt, Cleanest controleert of de
  app echt weg is.
- **Vanaf de opdrachtregel.** Dit verwijdert een app en ruimt de veilige restanten op, bestanden en
  register, zonder om bevestiging te vragen. Gebruik een terminal die als administrator is geopend:

  ```powershell
  cleanest-cli uninstall "Naam van de app" --clean --yes
  ```

## En verder

- **Vindt meer dan de Windows-instellingen.** Programma's in het register, Microsoft Store, Steam,
  Scoop, Chocolatey en programma's die Windows niet kent.
- **Eén venster.** Volgen, restanten bekijken en het resultaat zien zijn stappen op dezelfde pagina,
  geen stapel pop-ups.
- **Online opzoeken.** Klik met de rechtermuisknop op een app om online naar de naam te zoeken.
- **Opstarten.** Bekijk wat met Windows start en zet uit wat je niet nodig hebt.
- **Gemaakt voor Windows 11.** Native WinUI 3, licht en donker, met vloeiende animaties.

| ![Details van een app, in het lichte thema](details.png) | ![Programma's die met Windows starten](startup.png) |
| --- | --- |

## Installeren

1. Download
   [`Cleanest-Setup.exe`](https://github.com/MEGACOSMOS/Cleanest/releases/latest/download/Cleanest-Setup.exe)
   en open het. Je hebt Windows 11 (x64) nodig.
2. Kies **Installeren**. Windows vraagt één keer om toestemming.

Cleanest wordt voor alle gebruikers van de pc geïnstalleerd in `C:\Program Files\Cleanest`. Je
krijgt een snelkoppeling in het menu Start, een vermelding in Instellingen › Apps om het te
verwijderen en de opdracht `cleanest-cli` in elke nieuwe terminal. Versie 0.2 of ouder wordt
vervangen en je instellingen blijven behouden.

Cleanest heeft de [Windows App
Runtime](https://learn.microsoft.com/windows/apps/windows-app-sdk/downloads) 2.6 of nieuwer nodig.
Ontbreekt die, dan biedt het installatieprogramma aan om hem bij Microsoft op te halen.

Voer `Cleanest-Setup.exe --quiet` als administrator uit om zonder vensters te installeren,
bijvoorbeeld op meerdere pc's.

De versies zijn ondertekend met het eigen certificaat van het project. Windows kent het niet en kan
je dus de eerste keer waarschuwen. Vergelijk het certificaat om te controleren of een download het
origineel is:

```powershell
(Get-AuthenticodeSignature Cleanest-Setup.exe).SignerCertificate.Thumbprint
# 91B4C3329FFE50BDED7DC2971FECC048641336D4
```

## Opdrachtregel

```powershell
cleanest-cli list --json
cleanest-cli uninstall "Naam van de app"                 # laat alleen zien wat het zou doen
cleanest-cli uninstall "Naam van de app" --clean --yes   # verwijdert en ruimt de veilige restanten op
cleanest-cli leftovers
cleanest-cli startup
```

## Talen

De app spreekt twaalf talen. Hij volgt die van Windows, en je kunt een andere kiezen in
Instellingen. Klinkt een zin verkeerd, in de app of hier? Verbeteringen zijn welkom als pull
request: elke taal van de app is één bestand in
[`crates/cleanest-app/src/lang`](../crates/cleanest-app/src/lang).

## Licentie

[Apache License 2.0](../LICENSE). De licenties van de onderdelen van de app staan in
[THIRD-PARTY.txt](../THIRD-PARTY.txt), en in de app onder Instellingen › Licenties.

Cleanest is een fork van [Bulk Crap
Uninstaller](https://github.com/BCUninstaller/Bulk-Crap-Uninstaller) van Marcin Szeniak, helemaal
opnieuw geschreven in Rust.

Hoe je Cleanest vanuit de broncode bouwt, staat in de [Engelse README](../README.md#build).
