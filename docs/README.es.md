<div align="center">

<img src="../assets/cleanest.png" width="96" alt="">

# Cleanest

**Un desinstalador masivo para Windows 11 que también limpia el Registro.**

Elige las aplicaciones y pulsa Desinstalar una sola vez. Cleanest las elimina en silencio siempre
que puede, encuentra los archivos y las entradas del Registro que dejaron y también los limpia, con
copia de seguridad.

[**Descargar Cleanest**](https://github.com/MEGACOSMOS/Cleanest/releases/latest/download/Cleanest-Setup.exe) · [Todas las versiones](https://github.com/MEGACOSMOS/Cleanest/releases)

[English](../README.md) ·
[Deutsch](README.de.md) ·
**Español** ·
[Français](README.fr.md) ·
[Italiano](README.it.md) ·
[Nederlands](README.nl.md) ·
[Polski](README.pl.md) ·
[Português (Brasil)](README.pt-BR.md) ·
[Português (Portugal)](README.pt-PT.md) ·
[Русский](README.ru.md) ·
[日本語](README.ja.md) ·
[简体中文](README.zh-CN.md)

![La lista de aplicaciones con tres seleccionadas](apps.png)

</div>

## Limpieza del Registro después de cada desinstalación

Muchos desinstaladores borran el programa y dejan sus claves en el Registro. Antes de eliminar una
aplicación, Cleanest anota su carpeta, sus programas y sus accesos directos. Cuando el desinstalador
termina, busca en el Registro lo que quedó:

| Dónde | Qué encuentra |
| --- | --- |
| `Software\<App>`, `Software\<Publisher>\<App>` | La configuración de la propia aplicación, con su nombre o el de su editor |
| `…\CurrentVersion\Uninstall` | La entrada que mantiene una aplicación eliminada en la lista de aplicaciones instaladas |
| `…\CurrentVersion\App Paths` | Comandos que abren programas de la carpeta eliminada |
| `…\CurrentVersion\Run`, `RunOnce` | Entradas de inicio que apuntan a la carpeta eliminada |
| `…\FirewallPolicy\FirewallRules` | Reglas del Firewall de Windows para programas de la carpeta eliminada |
| `…\AppCompatFlags`, `…\MuiCache` | Ajustes de compatibilidad y nombres que Windows guardó para esos programas |
| `…\Microsoft\Tracing` | Claves de seguimiento creadas para los programas de la aplicación |

Busca en las claves del usuario actual y en las de todo el PC (`HKCU` y `HKLM`), incluidas las de
los programas de 32 bits (`WOW6432Node`).

![Restos de una aplicación eliminada, con cuatro entradas del Registro marcadas como seguras](registry.png)

- **Ves por qué.** Cada clave se marca como Seguro, Probable o Dudoso, según lo que la une a la
  aplicación: su nombre, su editor o una ruta dentro de la carpeta eliminada. La marca baja cuando
  otra aplicación instalada comparte ese nombre o editor. Solo los seguros vienen seleccionados, y
  al señalar una línea se ven los motivos.
- **Copia antes de eliminar.** Cada clave se exporta primero a un archivo `.reg`, en una carpeta con
  la fecha dentro de `%LOCALAPPDATA%\Cleanest\Backups`. Abre ese archivo para restaurarla. Si la
  exportación falla, la clave se queda donde está.
- **Las claves de Windows no se tocan.** Las claves que comparten Windows o varias aplicaciones
  nunca se borran. Dentro de ellas, Cleanest solo quita las entradas de esa aplicación, y vuelve a
  comprobar cada una justo antes.
- **También las entradas antiguas.** En cualquier momento, la página Limpieza encuentra las entradas
  de aplicaciones que ya no existen, además de carpetas abandonadas y accesos directos rotos.
- **Las carpetas también.** Se van las carpetas propias de la aplicación en Program Files, AppData,
  ProgramData, Common Files y Temp, y también las que quedan vacías a su alrededor, como la del
  editor.

## Silencioso de principio a fin

Cleanest reconoce cómo se hizo cada desinstalador y lo ejecuta con sus parámetros silenciosos, así
que no se abre ningún asistente. Empieza en cuanto pulsas Desinstalar y muestra cómo se está
eliminando cada aplicación.

![Cuatro aplicaciones desinstalándose: dos ya están, y el asistente de la tercera se responde automáticamente](uninstalling.png)

Reconoce Windows Installer, WiX, Inno Setup, NSIS, Squirrel, InstallBuilder, Chromium, NVIDIA,
WinGet, Microsoft Store, Scoop y Chocolatey, y cualquier aplicación que declare su propio comando
silencioso. También elimina juegos de Steam, borrando sus archivos.

- **Varias a la vez.** Los desinstaladores silenciosos se ejecutan en paralelo cuando es seguro, y
  tú eliges cuántos.
- **La limpieza también es silenciosa.** Los archivos van a la Papelera de reciclaje, y las entradas
  del Registro se copian y se eliminan, sin ningún cuadro de diálogo. Windows solo pregunta cuando
  algo no cabe en la Papelera.
- **Un solo permiso.** Cleanest se abre como administrador, así que Windows pregunta una vez y no
  por cada aplicación. Puedes desactivarlo en Configuración.
- **Los asistentes se responden solos.** Un desinstalador sin modo silencioso se abre en un segundo
  escritorio de Windows que nunca se muestra, y Cleanest pulsa allí Siguiente, Sí o Desinstalar.
  Nunca acepta reiniciar Windows.
- **También funciona sin el desinstalador.** Si el asistente se atasca, Cleanest cierra la
  aplicación, envía su carpeta a la Papelera de reciclaje y elimina sus accesos directos, servicios,
  tareas programadas y su entrada en la lista de aplicaciones, tras copiar las claves del Registro.
  Se niega a hacerlo con antivirus, VPN, controladores y carpetas que puedan no ser solo de esa
  aplicación.
- **No se rinde.** Cuando una forma falla, Cleanest pasa enseguida a la siguiente. Solo si fallan
  todas se abre el asistente para ti, cuando las demás aplicaciones han terminado.
- **Comprobado al final.** Diga lo que diga el desinstalador, Cleanest confirma que la aplicación ha
  desaparecido de verdad.
- **Desde la línea de comandos.** Esto desinstala una aplicación y limpia sus restos seguros,
  archivos y Registro, sin pedir confirmación. Usa un terminal abierto como administrador:

  ```powershell
  cleanest-cli uninstall "Nombre de la aplicación" --clean --yes
  ```

## Y además

- **Encuentra más que la Configuración de Windows.** Programas del Registro, Microsoft Store, Steam,
  Scoop, Chocolatey y programas que Windows no conoce.
- **Una sola ventana.** Seguir el proceso, comprobar los restos y ver el resultado son pasos de la
  misma página, no un montón de ventanas emergentes.
- **Búsqueda en línea.** Haz clic con el botón derecho en una aplicación para buscar su nombre en
  línea.
- **Inicio de Windows.** Mira qué se inicia con Windows y desactiva lo que no necesites.
- **Hecho para Windows 11.** WinUI 3 nativo, claro y oscuro, con animaciones suaves.

| ![Detalles de una aplicación, en el tema claro](details.png) | ![Programas que se inician con Windows](startup.png) |
| --- | --- |

## Instalar

1. Descarga
   [`Cleanest-Setup.exe`](https://github.com/MEGACOSMOS/Cleanest/releases/latest/download/Cleanest-Setup.exe)
   y ábrelo. Necesitas Windows 11 (x64).
2. Elige **Instalar**. Windows pide permiso una sola vez.

Cleanest se instala para todos los usuarios del PC, en `C:\Program Files\Cleanest`. Añade un acceso
directo en el menú Inicio, una entrada en Configuración › Aplicaciones para desinstalarlo y el
comando `cleanest-cli` en cada terminal nueva. Si tienes la versión 0.2 o anterior, la sustituye y
conserva tu configuración.

Cleanest necesita [Windows App
Runtime](https://learn.microsoft.com/windows/apps/windows-app-sdk/downloads) 2.6 o posterior. Si
falta, el instalador ofrece obtenerlo de Microsoft.

Para instalar sin ninguna ventana, por ejemplo en varios PC, ejecuta `Cleanest-Setup.exe --quiet`
como administrador.

Las versiones están firmadas con el certificado del propio proyecto. Windows no lo conoce, así que
puede avisarte la primera vez. Para comprobar que la descarga es la original, compara su
certificado:

```powershell
(Get-AuthenticodeSignature Cleanest-Setup.exe).SignerCertificate.Thumbprint
# 91B4C3329FFE50BDED7DC2971FECC048641336D4
```

## Línea de comandos

```powershell
cleanest-cli list --json
cleanest-cli uninstall "Nombre de la aplicación"                 # solo muestra lo que haría
cleanest-cli uninstall "Nombre de la aplicación" --clean --yes   # desinstala y limpia los restos seguros
cleanest-cli leftovers
cleanest-cli startup
```

## Idiomas

La aplicación habla doce idiomas. Sigue el de Windows, y puedes elegir otro en Configuración. ¿Has
encontrado una frase que suena mal, en la aplicación o aquí? Las correcciones son bienvenidas en un
pull request: cada idioma de la aplicación es un archivo en
[`crates/cleanest-app/src/lang`](../crates/cleanest-app/src/lang).

## Licencia

[Apache License 2.0](../LICENSE). Las licencias de los componentes de la aplicación están en
[THIRD-PARTY.txt](../THIRD-PARTY.txt), y en la aplicación en Configuración › Licencias.

Cleanest es un fork de [Bulk Crap
Uninstaller](https://github.com/BCUninstaller/Bulk-Crap-Uninstaller), de Marcin Szeniak, reescrito
desde cero en Rust.

Para compilar desde el código, consulta el [README en inglés](../README.md#build).
