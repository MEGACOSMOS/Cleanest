<div align="center">

<img src="../assets/cleanest.png" width="96" alt="">

# Cleanest

**Un programma di disinstallazione in blocco per Windows 11 che pulisce anche il Registro.**

Scegli le app e premi Disinstalla una sola volta. Cleanest le rimuove in silenzio ogni volta che
può, trova i file e le voci del Registro che hanno lasciato e pulisce anche quelli, con una copia di
sicurezza.

[**Scarica Cleanest**](https://github.com/MEGACOSMOS/Cleanest/releases/latest/download/Cleanest-Setup.exe) · [Tutte le versioni](https://github.com/MEGACOSMOS/Cleanest/releases)

[English](../README.md) ·
[Deutsch](README.de.md) ·
[Español](README.es.md) ·
[Français](README.fr.md) ·
**Italiano** ·
[Nederlands](README.nl.md) ·
[Polski](README.pl.md) ·
[Português (Brasil)](README.pt-BR.md) ·
[Português (Portugal)](README.pt-PT.md) ·
[Русский](README.ru.md) ·
[日本語](README.ja.md) ·
[简体中文](README.zh-CN.md)

![L'elenco delle app con tre selezionate](apps.png)

</div>

## Pulizia del Registro dopo ogni disinstallazione

Molti programmi di disinstallazione eliminano il programma e lasciano le sue chiavi nel Registro.
Prima di rimuovere un'app, Cleanest ne annota la cartella, i programmi e i collegamenti. Alla fine
della disinstallazione cerca nel Registro ciò che è rimasto:

| Dove | Che cosa trova |
| --- | --- |
| `Software\<App>`, `Software\<Publisher>\<App>` | Le impostazioni dell'app, con il suo nome o quello del suo autore |
| `…\CurrentVersion\Uninstall` | La voce che mantiene un'app rimossa nell'elenco delle app installate |
| `…\CurrentVersion\App Paths` | Comandi che aprono programmi della cartella rimossa |
| `…\CurrentVersion\Run`, `RunOnce` | Voci di avvio che puntano alla cartella rimossa |
| `…\FirewallPolicy\FirewallRules` | Regole di Windows Firewall per i programmi della cartella rimossa |
| `…\AppCompatFlags`, `…\MuiCache` | Impostazioni di compatibilità e nomi che Windows ha conservato per quei programmi |
| `…\Microsoft\Tracing` | Chiavi di traccia create per i programmi dell'app |

Cerca nelle chiavi dell'utente attuale e in quelle di tutto il PC (`HKCU` e `HKLM`), comprese quelle
dei programmi a 32 bit (`WOW6432Node`).

![Residui di un'app rimossa, con quattro voci del Registro contrassegnate come sicure](registry.png)

- **Vedi il perché.** Ogni chiave è contrassegnata come Sicuro, Probabile o Incerto, in base a ciò
  che la lega all'app: il nome, l'autore o un percorso nella cartella rimossa. Il livello scende
  quando un'altra app installata ha lo stesso nome o autore. Solo i residui sicuri sono già
  selezionati, e puntando una riga si vedono i motivi.
- **Copia prima di rimuovere.** Ogni chiave viene prima esportata in un file `.reg`, in una cartella
  con la data in `%LOCALAPPDATA%\Cleanest\Backups`. Apri quel file per ripristinarla. Se
  l'esportazione non riesce, la chiave resta dov'è.
- **Le chiavi di Windows non si toccano.** Le chiavi condivise da Windows o da più app non vengono
  mai eliminate. Al loro interno Cleanest rimuove solo le voci di quell'app, e ricontrolla ognuna
  subito prima.
- **Anche le voci vecchie.** In qualsiasi momento, la pagina Pulizia trova le voci di app che non
  esistono più, oltre a cartelle abbandonate e collegamenti interrotti.
- **Anche le cartelle.** Spariscono le cartelle dell'app in Program Files, AppData, ProgramData,
  Common Files e Temp, e anche quelle che restano vuote attorno a loro, come quella dell'autore.

## Silenzioso dall'inizio alla fine

Cleanest riconosce come è stato creato ogni programma di disinstallazione e lo esegue con i suoi
parametri silenziosi, quindi non si apre nessuna procedura guidata. Inizia appena premi Disinstalla
e mostra come viene rimossa ogni app.

![Quattro app in fase di disinstallazione: due sono finite, e alla procedura guidata della terza si risponde automaticamente](uninstalling.png)

Riconosce Windows Installer, WiX, Inno Setup, NSIS, Squirrel, InstallBuilder, Chromium, NVIDIA,
WinGet, Microsoft Store, Scoop e Chocolatey, e qualsiasi app che dichiari un proprio comando
silenzioso. Rimuove anche i giochi di Steam, eliminandone i file.

- **Molte alla volta.** Le disinstallazioni silenziose vengono eseguite in parallelo quando è
  sicuro, e scegli tu quante.
- **Anche la pulizia è silenziosa.** I file vanno nel Cestino, e le voci del Registro vengono
  salvate e rimosse, senza nessuna finestra di dialogo. Windows chiede solo quando qualcosa non
  entra nel Cestino.
- **Una sola richiesta di permesso.** Cleanest si apre come amministratore, quindi Windows chiede
  una volta e non per ogni app. Puoi disattivarlo nelle Impostazioni.
- **Alle procedure guidate risponde Cleanest.** Un programma di disinstallazione senza modalità
  silenziosa si apre su un secondo desktop di Windows che non viene mai mostrato, e lì Cleanest
  preme Avanti, Sì o Disinstalla. Non accetta mai di riavviare Windows.
- **Funziona anche senza.** Se la procedura guidata si blocca, Cleanest chiude l'app, manda la sua
  cartella nel Cestino e rimuove i collegamenti, i servizi, le attività pianificate e la voce
  nell'elenco delle app, dopo aver salvato le chiavi del Registro. Si rifiuta di farlo con
  antivirus, VPN, driver e cartelle che potrebbero non essere solo di quell'app.
- **Non si arrende.** Quando un modo non riesce, Cleanest passa subito al successivo. Solo se
  falliscono tutti la procedura guidata si apre per te, dopo che le altre app hanno finito.
- **Controllato alla fine.** Qualunque cosa dica il programma di disinstallazione, Cleanest conferma
  che l'app non c'è davvero più.
- **Dalla riga di comando.** Questo comando disinstalla un'app e pulisce i suoi residui sicuri, file
  e Registro, senza chiedere conferma. Usa un terminale aperto come amministratore:

  ```powershell
  cleanest-cli uninstall "Nome dell'app" --clean --yes
  ```

## E inoltre

- **Trova più delle Impostazioni di Windows.** Programmi del Registro, Microsoft Store, Steam,
  Scoop, Chocolatey e programmi che Windows non conosce.
- **Una sola finestra.** Seguire, controllare i residui e vedere il risultato sono passaggi della
  stessa pagina, non una pila di popup.
- **Ricerca online.** Fai clic destro su un'app per cercarne il nome online.
- **Avvio.** Guarda che cosa si avvia con Windows e disattiva ciò che non ti serve.
- **Fatto per Windows 11.** WinUI 3 nativo, chiaro e scuro, con animazioni fluide.

| ![Dettagli di un'app, nel tema chiaro](details.png) | ![Programmi che si avviano con Windows](startup.png) |
| --- | --- |

## Installare

1. Scarica
   [`Cleanest-Setup.exe`](https://github.com/MEGACOSMOS/Cleanest/releases/latest/download/Cleanest-Setup.exe)
   e aprilo. Ti serve Windows 11 (x64).
2. Scegli **Installa**. Windows chiede il permesso una volta sola.

Cleanest si installa per tutti gli utenti del PC, in `C:\Program Files\Cleanest`. Aggiunge un
collegamento nel menu Start, una voce in Impostazioni › App per disinstallarlo e il comando
`cleanest-cli` in ogni nuovo terminale. Se hai la versione 0.2 o precedente, viene sostituita e le
tue impostazioni restano.

Cleanest richiede [Windows App
Runtime](https://learn.microsoft.com/windows/apps/windows-app-sdk/downloads) 2.6 o successivo. Se
manca, il programma di installazione propone di scaricarlo da Microsoft.

Per installare senza alcuna finestra, per esempio su più PC, esegui `Cleanest-Setup.exe --quiet`
come amministratore.

Le versioni sono firmate con il certificato del progetto stesso. Windows non lo conosce, quindi può
avvisarti la prima volta. Per verificare che il file sia l'originale, confronta il certificato:

```powershell
(Get-AuthenticodeSignature Cleanest-Setup.exe).SignerCertificate.Thumbprint
# 91B4C3329FFE50BDED7DC2971FECC048641336D4
```

## Riga di comando

```powershell
cleanest-cli list --json
cleanest-cli uninstall "Nome dell'app"                 # mostra solo che cosa farebbe
cleanest-cli uninstall "Nome dell'app" --clean --yes   # disinstalla e pulisce i residui sicuri
cleanest-cli leftovers
cleanest-cli startup
```

## Lingue

L'app parla dodici lingue. Segue quella di Windows, e puoi sceglierne un'altra nelle Impostazioni.
Hai trovato una frase che suona male, nell'app o qui? Le correzioni sono benvenute in una pull
request: ogni lingua dell'app è un file in
[`crates/cleanest-app/src/lang`](../crates/cleanest-app/src/lang).

## Licenza

[Apache License 2.0](../LICENSE). Le licenze dei componenti dell'app sono in
[THIRD-PARTY.txt](../THIRD-PARTY.txt), e nell'app in Impostazioni › Licenze.

Cleanest è un fork di [Bulk Crap
Uninstaller](https://github.com/BCUninstaller/Bulk-Crap-Uninstaller) di Marcin Szeniak, riscritto da
zero in Rust.

Per compilare dal codice sorgente, vedi il [README in inglese](../README.md#build).
