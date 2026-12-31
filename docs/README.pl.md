<div align="center">

<img src="../assets/cleanest.png" width="96" alt="">

# Cleanest

**Program do masowego odinstalowywania w systemie Windows 11, który czyści też rejestr.**

Wybierz aplikacje i raz kliknij Odinstaluj. Cleanest usuwa je po cichu, gdy tylko się da, znajduje
pozostawione przez nie pliki i wpisy rejestru, a potem czyści także je, z kopią zapasową.

[**Pobierz Cleanest**](https://github.com/MEGACOSMOS/Cleanest/releases/latest/download/Cleanest-Setup.exe) · [Wszystkie wersje](https://github.com/MEGACOSMOS/Cleanest/releases)

[English](../README.md) ·
[Deutsch](README.de.md) ·
[Español](README.es.md) ·
[Français](README.fr.md) ·
[Italiano](README.it.md) ·
[Nederlands](README.nl.md) ·
**Polski** ·
[Português (Brasil)](README.pt-BR.md) ·
[Português (Portugal)](README.pt-PT.md) ·
[Русский](README.ru.md) ·
[日本語](README.ja.md) ·
[简体中文](README.zh-CN.md)

![Lista aplikacji z trzema zaznaczonymi](apps.png)

</div>

## Czyszczenie rejestru po każdym odinstalowaniu

Wiele dezinstalatorów usuwa program, ale zostawia jego klucze w rejestrze. Przed usunięciem
aplikacji Cleanest zapamiętuje jej folder, programy i skróty. Gdy dezinstalator skończy, przeszukuje
rejestr i znajduje to, co zostało:

| Gdzie | Co znajduje |
| --- | --- |
| `Software\<App>`, `Software\<Publisher>\<App>` | Ustawienia samej aplikacji, pod jej nazwą lub nazwą wydawcy |
| `…\CurrentVersion\Uninstall` | Wpis, który utrzymuje usuniętą aplikację na liście zainstalowanych |
| `…\CurrentVersion\App Paths` | Polecenia otwierające programy z usuniętego folderu |
| `…\CurrentVersion\Run`, `RunOnce` | Wpisy autostartu wskazujące usunięty folder |
| `…\FirewallPolicy\FirewallRules` | Reguły Zapory systemu Windows dla programów z usuniętego folderu |
| `…\AppCompatFlags`, `…\MuiCache` | Ustawienia zgodności i nazwy, które system Windows zachował dla tych programów |
| `…\Microsoft\Tracing` | Klucze śledzenia utworzone dla programów aplikacji |

Przeszukuje klucze bieżącego użytkownika i całego komputera (`HKCU` i `HKLM`), także te należące do
programów 32-bitowych (`WOW6432Node`).

![Pozostałości po usuniętej aplikacji, z czterema wpisami rejestru oznaczonymi jako bezpieczne](registry.png)

- **Widać dlaczego.** Każdy klucz jest oznaczony jako Bezpieczne, Prawdopodobne lub Niepewne,
  zależnie od tego, co łączy go z aplikacją: nazwa, wydawca albo ścieżka w usuniętym folderze. Ocena
  spada, gdy inna zainstalowana aplikacja ma tę samą nazwę lub wydawcę. Zaznaczone są tylko
  bezpieczne pozycje, a po wskazaniu wiersza widać powody.
- **Najpierw kopia.** Każdy klucz jest najpierw eksportowany do pliku `.reg`, w folderze z datą w
  `%LOCALAPPDATA%\Cleanest\Backups`. Otwórz ten plik, aby go przywrócić. Jeśli eksport się nie uda,
  klucz zostaje na miejscu.
- **Klucze systemu Windows są nietykalne.** Klucze wspólne dla systemu Windows lub wielu aplikacji
  nigdy nie są usuwane. Cleanest usuwa z nich tylko wpisy danej aplikacji i tuż przed usunięciem
  sprawdza każdy jeszcze raz.
- **Stare wpisy też.** Strona Czyszczenie w każdej chwili znajdzie wpisy aplikacji, których już nie
  ma, a także porzucone foldery i uszkodzone skróty.
- **Foldery też.** Znikają również własne foldery aplikacji w Program Files, AppData, ProgramData,
  Common Files i Temp, a także te, które zostają wokół nich puste, na przykład folder wydawcy.

## Po cichu od początku do końca

Cleanest rozpoznaje, w czym powstał dany dezinstalator, i uruchamia go z odpowiednimi cichymi
parametrami, więc nie otwiera się żaden kreator. Zaczyna od razu po kliknięciu Odinstaluj i
pokazuje, w jaki sposób usuwana jest każda aplikacja.

![Odinstalowywanie czterech aplikacji: dwie są gotowe, a kreator trzeciej dostaje odpowiedzi automatycznie](uninstalling.png)

Rozpoznaje Windows Installer, WiX, Inno Setup, NSIS, Squirrel, InstallBuilder, Chromium, NVIDIA,
WinGet, Microsoft Store, Scoop i Chocolatey oraz każdą aplikację, która podaje własne ciche
polecenie. Usuwa też gry ze Steam, kasując ich pliki.

- **Wiele naraz.** Ciche dezinstalatory działają równolegle, gdy jest to bezpieczne, a ich liczbę
  wybierasz samodzielnie.
- **Czyszczenie też jest ciche.** Pliki trafiają do Kosza, a wpisy rejestru są zapisywane w kopii i
  usuwane, bez żadnego okna dialogowego. System Windows pyta tylko wtedy, gdy coś nie mieści się w
  Koszu.
- **Jedno pytanie o uprawnienia.** Cleanest otwiera się jako administrator, więc system Windows pyta
  raz, a nie przy każdej aplikacji. Można to wyłączyć w Ustawieniach.
- **Kreatory dostają odpowiedzi same.** Dezinstalator bez trybu cichego otwiera się na drugim
  pulpicie systemu Windows, który nigdy nie jest pokazywany, a Cleanest klika tam Dalej, Tak lub
  Odinstaluj. Nigdy nie zgadza się na ponowne uruchomienie systemu.
- **Radzi sobie też bez dezinstalatora.** Gdy kreator się zatrzyma, Cleanest zamyka aplikację,
  przenosi jej folder do Kosza i usuwa jej skróty, usługi, zaplanowane zadania oraz wpis na liście
  aplikacji, a wcześniej zapisuje kopię kluczy rejestru. Odmawia tego w przypadku antywirusów, sieci
  VPN, sterowników i folderów, które mogą należeć nie tylko do tej aplikacji.
- **Nie poddaje się.** Gdy jeden sposób zawiedzie, Cleanest od razu przechodzi do następnego.
  Dopiero gdy zawiodą wszystkie, kreator otwiera się dla Ciebie, po zakończeniu pozostałych
  aplikacji.
- **Sprawdzone na końcu.** Cokolwiek powie dezinstalator, Cleanest upewnia się, że aplikacji
  naprawdę już nie ma.
- **Z wiersza polecenia.** To polecenie odinstalowuje aplikację i czyści jej bezpieczne
  pozostałości, pliki i rejestr, bez pytania o potwierdzenie. Użyj terminala otwartego jako
  administrator:

  ```powershell
  cleanest-cli uninstall "Nazwa aplikacji" --clean --yes
  ```

## A także

- **Znajduje więcej niż Ustawienia systemu Windows.** Programy z rejestru, Microsoft Store, Steam,
  Scoop, Chocolatey i programy, o których system Windows nie wie.
- **Jedno okno.** Śledzenie postępu, sprawdzanie pozostałości i wynik to kroki na tej samej stronie,
  a nie stos wyskakujących okien.
- **Szukanie w internecie.** Kliknij aplikację prawym przyciskiem myszy, aby wyszukać jej nazwę w
  internecie.
- **Autostart.** Zobacz, co uruchamia się z systemem Windows, i wyłącz to, czego nie potrzebujesz.
- **Stworzony dla Windows 11.** Natywny interfejs WinUI 3, jasny i ciemny, z płynnymi animacjami.

| ![Szczegóły aplikacji w jasnym motywie](details.png) | ![Programy uruchamiane z systemem Windows](startup.png) |
| --- | --- |

## Instalacja

1. Pobierz
   [`Cleanest-Setup.exe`](https://github.com/MEGACOSMOS/Cleanest/releases/latest/download/Cleanest-Setup.exe)
   i otwórz. Potrzebny jest Windows 11 (x64).
2. Wybierz **Zainstaluj**. System Windows raz poprosi o zgodę.

Cleanest instaluje się dla wszystkich użytkowników komputera, w `C:\Program Files\Cleanest`. Dodaje
skrót w menu Start, wpis w Ustawienia › Aplikacje, który pozwala go odinstalować, oraz polecenie
`cleanest-cli` w każdym nowym terminalu. Wersja 0.2 lub starsza zostanie zastąpiona, a ustawienia
pozostaną.

Cleanest wymaga [Windows App
Runtime](https://learn.microsoft.com/windows/apps/windows-app-sdk/downloads) w wersji 2.6 lub
nowszej. Jeśli go brakuje, instalator proponuje pobranie go od firmy Microsoft.

Aby zainstalować bez żadnych okien, na przykład na wielu komputerach, uruchom `Cleanest-Setup.exe
--quiet` jako administrator.

Wersje są podpisane własnym certyfikatem projektu. System Windows go nie zna, więc za pierwszym
razem może wyświetlić ostrzeżenie. Aby sprawdzić, czy pobrany plik jest oryginalny, porównaj jego
certyfikat:

```powershell
(Get-AuthenticodeSignature Cleanest-Setup.exe).SignerCertificate.Thumbprint
# 91B4C3329FFE50BDED7DC2971FECC048641336D4
```

## Wiersz polecenia

```powershell
cleanest-cli list --json
cleanest-cli uninstall "Nazwa aplikacji"                 # tylko pokazuje, co by zrobił
cleanest-cli uninstall "Nazwa aplikacji" --clean --yes   # odinstalowuje i czyści bezpieczne pozostałości
cleanest-cli leftovers
cleanest-cli startup
```

## Języki

Aplikacja mówi w dwunastu językach. Używa języka systemu Windows, a w Ustawieniach można wybrać
inny. Któreś zdanie brzmi źle, w aplikacji albo tutaj? Poprawki są mile widziane jako pull request:
każdy język aplikacji to jeden plik w
[`crates/cleanest-app/src/lang`](../crates/cleanest-app/src/lang).

## Licencja

[Apache License 2.0](../LICENSE). Licencje składników aplikacji są w pliku
[THIRD-PARTY.txt](../THIRD-PARTY.txt), a w aplikacji w Ustawienia › Licencje.

Cleanest to fork programu [Bulk Crap
Uninstaller](https://github.com/BCUninstaller/Bulk-Crap-Uninstaller), którego autorem jest Marcin
Szeniak, napisany od nowa w języku Rust.

Jak zbudować program z kodu źródłowego, opisuje [README po angielsku](../README.md#build).
