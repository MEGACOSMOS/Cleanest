<div align="center">

<img src="../assets/cleanest.png" width="96" alt="">

# Cleanest

**Un désinstalleur en masse pour Windows 11 qui nettoie aussi le Registre.**

Choisissez les applications et cliquez une seule fois sur Désinstaller. Cleanest les supprime en
silence dès que possible, trouve les fichiers et les entrées du Registre qu'elles ont laissés, et
les nettoie aussi, avec une sauvegarde.

[**Télécharger Cleanest**](https://github.com/MEGACOSMOS/Cleanest/releases/latest/download/Cleanest-Setup.exe) · [Toutes les versions](https://github.com/MEGACOSMOS/Cleanest/releases)

[English](../README.md) ·
[Deutsch](README.de.md) ·
[Español](README.es.md) ·
**Français** ·
[Italiano](README.it.md) ·
[Nederlands](README.nl.md) ·
[Polski](README.pl.md) ·
[Português (Brasil)](README.pt-BR.md) ·
[Português (Portugal)](README.pt-PT.md) ·
[Русский](README.ru.md) ·
[日本語](README.ja.md) ·
[简体中文](README.zh-CN.md)

![La liste des applications, avec trois sélectionnées](apps.png)

</div>

## Nettoyage du Registre après chaque désinstallation

Beaucoup de programmes de désinstallation suppriment le programme et laissent ses clés dans le
Registre. Avant de supprimer une application, Cleanest note son dossier, ses programmes et ses
raccourcis. Une fois la désinstallation terminée, il cherche dans le Registre ce qui est resté :

| Où | Ce qu'il trouve |
| --- | --- |
| `Software\<App>`, `Software\<Publisher>\<App>` | Les paramètres de l'application, à son nom ou à celui de son éditeur |
| `…\CurrentVersion\Uninstall` | L'entrée qui garde une application supprimée dans la liste des applications installées |
| `…\CurrentVersion\App Paths` | Les commandes qui ouvrent des programmes du dossier supprimé |
| `…\CurrentVersion\Run`, `RunOnce` | Les entrées de démarrage qui pointent vers le dossier supprimé |
| `…\FirewallPolicy\FirewallRules` | Les règles du Pare-feu Windows pour les programmes du dossier supprimé |
| `…\AppCompatFlags`, `…\MuiCache` | Les réglages de compatibilité et les noms que Windows a gardés pour ces programmes |
| `…\Microsoft\Tracing` | Les clés de suivi créées pour les programmes de l'application |

Il cherche dans les clés de l'utilisateur actuel et dans celles de tout le PC (`HKCU` et `HKLM`), y
compris celles des programmes 32 bits (`WOW6432Node`).

![Résidus d'une application supprimée, avec quatre entrées du Registre marquées comme sûres](registry.png)

- **Vous voyez pourquoi.** Chaque clé est marquée Sûr, Probable ou Incertain, selon ce qui la relie
  à l'application : son nom, son éditeur ou un chemin dans le dossier supprimé. Le niveau baisse
  quand une autre application installée a le même nom ou le même éditeur. Seuls les éléments sûrs
  sont sélectionnés d'avance, et pointer une ligne affiche les raisons.
- **Sauvegarde avant suppression.** Chaque clé est d'abord exportée dans un fichier `.reg`, dans un
  dossier daté sous `%LOCALAPPDATA%\Cleanest\Backups`. Ouvrez ce fichier pour la rétablir. Si
  l'exportation échoue, la clé reste en place.
- **Pas touche aux clés de Windows.** Les clés partagées par Windows ou par plusieurs applications
  ne sont jamais supprimées. À l'intérieur, Cleanest ne retire que les entrées de cette application,
  et revérifie chacune juste avant.
- **Les anciennes entrées aussi.** À tout moment, la page Nettoyage trouve les entrées
  d'applications qui n'existent plus, ainsi que les dossiers abandonnés et les raccourcis rompus.
- **Les dossiers aussi.** Les dossiers de l'application dans Program Files, AppData, ProgramData,
  Common Files et Temp partent également, tout comme ceux qui se retrouvent vides autour d'eux, par
  exemple celui de l'éditeur.

## Silencieux du début à la fin

Cleanest reconnaît comment chaque programme de désinstallation a été conçu et le lance avec ses
options silencieuses : aucun assistant ne s'ouvre. Il commence dès que vous cliquez sur Désinstaller
et montre comment chaque application est supprimée.

![Quatre applications en cours de désinstallation : deux sont terminées, et l'assistant de la troisième reçoit ses réponses automatiquement](uninstalling.png)

Il reconnaît Windows Installer, WiX, Inno Setup, NSIS, Squirrel, InstallBuilder, Chromium, NVIDIA,
WinGet, Microsoft Store, Scoop et Chocolatey, ainsi que toute application qui déclare sa propre
commande silencieuse. Il supprime aussi les jeux Steam, en effaçant leurs fichiers.

- **Plusieurs à la fois.** Les désinstallations silencieuses s'exécutent en parallèle quand c'est
  sans risque, et vous choisissez combien.
- **Le nettoyage aussi est silencieux.** Les fichiers vont dans la Corbeille, et les entrées du
  Registre sont sauvegardées puis supprimées, sans aucune boîte de dialogue. Windows ne pose une
  question que si un élément ne tient pas dans la Corbeille.
- **Une seule demande d'autorisation.** Cleanest s'ouvre en tant qu'administrateur : Windows demande
  une fois, et non pour chaque application. Vous pouvez désactiver cela dans les Paramètres.
- **Les assistants reçoivent leurs réponses.** Un programme de désinstallation sans mode silencieux
  s'ouvre sur un second bureau Windows qui n'est jamais affiché, et Cleanest y clique sur Suivant,
  Oui ou Désinstaller. Il n'accepte jamais de redémarrer Windows.
- **Il sait aussi s'en passer.** Si l'assistant reste bloqué, Cleanest ferme l'application, envoie
  son dossier dans la Corbeille et supprime ses raccourcis, ses services, ses tâches planifiées et
  son entrée dans la liste des applications, après avoir sauvegardé les clés du Registre. Il refuse
  de le faire pour les antivirus, les VPN, les pilotes et les dossiers qui n'appartiennent peut-être
  pas qu'à cette application.
- **Il n'abandonne pas.** Quand une méthode échoue, Cleanest passe aussitôt à la suivante.
  L'assistant ne s'ouvre pour vous que si toutes échouent, une fois les autres applications
  terminées.
- **Vérifié à la fin.** Quoi que dise le programme de désinstallation, Cleanest confirme que
  l'application a vraiment disparu.
- **En ligne de commande.** Ceci désinstalle une application et nettoie ses résidus sûrs, fichiers
  et Registre, sans demander de confirmation. Utilisez un terminal ouvert en tant qu'administrateur
  :

  ```powershell
  cleanest-cli uninstall "Nom de l'application" --clean --yes
  ```

## Et aussi

- **Trouve plus que les Paramètres de Windows.** Les programmes du Registre, Microsoft Store, Steam,
  Scoop, Chocolatey et les programmes que Windows ne connaît pas.
- **Une seule fenêtre.** Suivre, contrôler les résidus et voir le résultat sont des étapes de la
  même page, pas une pile de fenêtres surgissantes.
- **Recherche en ligne.** Faites un clic droit sur une application pour rechercher son nom en ligne.
- **Démarrage.** Voyez ce qui démarre avec Windows et désactivez ce dont vous n'avez pas besoin.
- **Fait pour Windows 11.** WinUI 3 natif, clair et sombre, avec des animations fluides.

| ![Détails d'une application, en thème clair](details.png) | ![Programmes qui démarrent avec Windows](startup.png) |
| --- | --- |

## Installer

1. Téléchargez
   [`Cleanest-Setup.exe`](https://github.com/MEGACOSMOS/Cleanest/releases/latest/download/Cleanest-Setup.exe)
   et ouvrez-le. Il vous faut Windows 11 (x64).
2. Choisissez **Installer**. Windows demande l'autorisation une seule fois.

Cleanest s'installe pour tous les utilisateurs du PC, dans `C:\Program Files\Cleanest`. Il ajoute un
raccourci dans le menu Démarrer, une entrée dans Paramètres › Applications pour le désinstaller et
la commande `cleanest-cli` dans chaque nouveau terminal. Une version 0.2 ou antérieure est remplacée
et vos paramètres sont conservés.

Cleanest nécessite le [Windows App
Runtime](https://learn.microsoft.com/windows/apps/windows-app-sdk/downloads) 2.6 ou plus récent.
S'il manque, l'installeur propose de l'obtenir auprès de Microsoft.

Pour installer sans aucune fenêtre, par exemple sur plusieurs PC, exécutez `Cleanest-Setup.exe
--quiet` en tant qu'administrateur.

Les versions sont signées avec le certificat du projet. Windows ne le connaît pas et peut donc vous
avertir la première fois. Pour vérifier qu'un téléchargement est l'original, comparez son certificat
:

```powershell
(Get-AuthenticodeSignature Cleanest-Setup.exe).SignerCertificate.Thumbprint
# 91B4C3329FFE50BDED7DC2971FECC048641336D4
```

## Ligne de commande

```powershell
cleanest-cli list --json
cleanest-cli uninstall "Nom de l'application"                 # montre seulement ce qu'il ferait
cleanest-cli uninstall "Nom de l'application" --clean --yes   # désinstalle et nettoie les résidus sûrs
cleanest-cli leftovers
cleanest-cli startup
```

## Langues

L'application parle douze langues. Elle suit celle de Windows, et vous pouvez en choisir une autre
dans les Paramètres. Une phrase sonne faux, dans l'application ou ici ? Les corrections sont les
bienvenues dans une pull request : chaque langue de l'application est un fichier dans
[`crates/cleanest-app/src/lang`](../crates/cleanest-app/src/lang).

## Licence

[Apache License 2.0](../LICENSE). Les licences des composants de l'application sont dans
[THIRD-PARTY.txt](../THIRD-PARTY.txt), et dans l'application sous Paramètres › Licences.

Cleanest est un fork de [Bulk Crap
Uninstaller](https://github.com/BCUninstaller/Bulk-Crap-Uninstaller), de Marcin Szeniak, entièrement
réécrit en Rust.

Pour compiler à partir du code, voyez le [README en anglais](../README.md#build).
