<div align="center">

<img src="../assets/cleanest.png" width="96" alt="">

# Cleanest

**Um desinstalador em massa para Windows 11 que também limpa o Registro.**

Escolha os aplicativos e clique uma vez em Desinstalar. O Cleanest os remove em silêncio sempre que
pode, encontra os arquivos e as entradas do Registro que ficaram para trás e limpa tudo isso também,
com backup.

[**Baixar o Cleanest**](https://github.com/MEGACOSMOS/Cleanest/releases/latest/download/Cleanest-Setup.exe) · [Todas as versões](https://github.com/MEGACOSMOS/Cleanest/releases)

[English](../README.md) ·
[Deutsch](README.de.md) ·
[Español](README.es.md) ·
[Français](README.fr.md) ·
[Italiano](README.it.md) ·
[Nederlands](README.nl.md) ·
[Polski](README.pl.md) ·
**Português (Brasil)** ·
[Português (Portugal)](README.pt-PT.md) ·
[Русский](README.ru.md) ·
[日本語](README.ja.md) ·
[简体中文](README.zh-CN.md)

![A lista de aplicativos com três selecionados](apps.png)

</div>

## Limpeza do Registro após cada desinstalação

Muitos desinstaladores excluem o programa e deixam as chaves dele no Registro. Antes de remover um
aplicativo, o Cleanest anota a pasta, os programas e os atalhos dele. Quando o desinstalador
termina, ele procura no Registro o que ficou:

| Onde | O que encontra |
| --- | --- |
| `Software\<App>`, `Software\<Publisher>\<App>` | As configurações do próprio aplicativo, com o nome dele ou do fornecedor |
| `…\CurrentVersion\Uninstall` | A entrada que mantém um aplicativo removido na lista de aplicativos instalados |
| `…\CurrentVersion\App Paths` | Comandos que abrem programas da pasta removida |
| `…\CurrentVersion\Run`, `RunOnce` | Entradas de inicialização que apontam para a pasta removida |
| `…\FirewallPolicy\FirewallRules` | Regras do Firewall do Windows para programas da pasta removida |
| `…\AppCompatFlags`, `…\MuiCache` | Configurações de compatibilidade e nomes que o Windows guardou para esses programas |
| `…\Microsoft\Tracing` | Chaves de rastreamento criadas para os programas do aplicativo |

Ele procura nas chaves do usuário atual e nas de todo o PC (`HKCU` e `HKLM`), incluindo as dos
programas de 32 bits (`WOW6432Node`).

![Detritos de um aplicativo removido, com quatro entradas do Registro marcadas como seguras](registry.png)

- **Você vê o motivo.** Cada chave é marcada como Seguro, Provável ou Incerto, conforme o que a liga
  ao aplicativo: o nome, o fornecedor ou um caminho dentro da pasta removida. A marca cai quando
  outro aplicativo instalado tem o mesmo nome ou fornecedor. Só os seguros vêm selecionados, e
  apontar para uma linha mostra os motivos.
- **Backup antes de remover.** Cada chave é primeiro exportada para um arquivo `.reg`, em uma pasta
  com a data em `%LOCALAPPDATA%\Cleanest\Backups`. Abra esse arquivo para restaurá-la. Se a
  exportação falhar, a chave fica onde está.
- **Nas chaves do Windows ninguém mexe.** As chaves compartilhadas pelo Windows ou por vários
  aplicativos nunca são excluídas. Dentro delas, o Cleanest só remove as entradas daquele
  aplicativo, e verifica cada uma de novo logo antes.
- **As entradas antigas também.** A qualquer momento, a página Limpeza encontra as entradas de
  aplicativos que não existem mais, além de pastas abandonadas e atalhos quebrados.
- **As pastas também.** Saem as pastas do aplicativo em Program Files, AppData, ProgramData, Common
  Files e Temp, e também as que ficam vazias em volta delas, como a do fornecedor.

## Silencioso do começo ao fim

O Cleanest reconhece como cada desinstalador foi feito e o executa com os parâmetros silenciosos
dele, por isso nenhum assistente se abre. Ele começa assim que você clica em Desinstalar e mostra
como cada aplicativo está sendo removido.

![Quatro aplicativos sendo desinstalados: dois já terminaram, e o assistente do terceiro é respondido automaticamente](uninstalling.png)

Ele reconhece Windows Installer, WiX, Inno Setup, NSIS, Squirrel, InstallBuilder, Chromium, NVIDIA,
WinGet, Microsoft Store, Scoop e Chocolatey, e qualquer aplicativo que declare seu próprio comando
silencioso. Também remove jogos da Steam, apagando os arquivos deles.

- **Vários ao mesmo tempo.** Os desinstaladores silenciosos são executados em paralelo quando é
  seguro, e você escolhe quantos.
- **A limpeza também é silenciosa.** Os arquivos vão para a Lixeira, e as entradas do Registro são
  salvas e removidas, sem nenhuma caixa de diálogo. O Windows só pergunta quando algo não cabe na
  Lixeira.
- **Um só pedido de permissão.** O Cleanest abre como administrador, então o Windows pergunta uma
  vez e não a cada aplicativo. Você pode desativar isso nas Configurações.
- **Os assistentes são respondidos por você.** Um desinstalador sem modo silencioso abre em uma
  segunda área de trabalho do Windows, que nunca aparece na tela, e o Cleanest clica ali em Avançar,
  Sim ou Desinstalar. Ele nunca aceita reiniciar o Windows.
- **Também funciona sem o desinstalador.** Se o assistente travar, o Cleanest fecha o aplicativo,
  manda a pasta dele para a Lixeira e remove os atalhos, os serviços, as tarefas agendadas e a
  entrada na lista de aplicativos, depois de salvar as chaves do Registro. Ele se recusa a fazer
  isso com antivírus, VPNs, drivers e pastas que possam não ser só daquele aplicativo.
- **Ele não desiste.** Quando uma forma falha, o Cleanest passa logo para a próxima. Só se todas
  falharem o assistente se abre para você, depois que os outros aplicativos terminarem.
- **Conferido no final.** Diga o desinstalador o que disser, o Cleanest confirma que o aplicativo
  realmente sumiu.
- **Pela linha de comando.** Isto desinstala um aplicativo e limpa os detritos seguros dele, arquivos
  e Registro, sem pedir confirmação. Use um terminal aberto como administrador:

  ```powershell
  cleanest-cli uninstall "Nome do aplicativo" --clean --yes
  ```

## E mais

- **Encontra mais do que as Configurações do Windows.** Programas do Registro, Microsoft Store,
  Steam, Scoop, Chocolatey e programas que o Windows não conhece.
- **Uma só janela.** Acompanhar, conferir os detritos e ver o resultado são etapas da mesma página,
  e não uma pilha de pop-ups.
- **Pesquisa online.** Clique com o botão direito em um aplicativo para pesquisar o nome dele
  online.
- **Inicialização.** Veja o que inicia com o Windows e desative o que você não precisa.
- **Feito para o Windows 11.** WinUI 3 nativo, claro e escuro, com animações suaves.

| ![Detalhes de um aplicativo, no tema claro](details.png) | ![Programas que iniciam com o Windows](startup.png) |
| --- | --- |

## Instalar

1. Baixe o
   [`Cleanest-Setup.exe`](https://github.com/MEGACOSMOS/Cleanest/releases/latest/download/Cleanest-Setup.exe)
   e abra. Você precisa do Windows 11 (x64).
2. Escolha **Instalar**. O Windows pede permissão uma única vez.

O Cleanest é instalado para todos os usuários do PC, em `C:\Program Files\Cleanest`. Ele ganha um
atalho no menu Iniciar, uma entrada em Configurações › Aplicativos para desinstalar e o comando
`cleanest-cli` em cada novo terminal. Se você tem a versão 0.2 ou anterior, ela é substituída e as
suas configurações continuam.

O Cleanest precisa do [Windows App
Runtime](https://learn.microsoft.com/windows/apps/windows-app-sdk/downloads) 2.6 ou mais recente. Se
ele faltar, o instalador se oferece para baixá-lo da Microsoft.

Para instalar sem nenhuma janela, por exemplo em vários PCs, execute `Cleanest-Setup.exe --quiet`
como administrador.

As versões são assinadas com o certificado do próprio projeto. O Windows não o conhece, por isso
pode avisar na primeira vez. Para confirmar que o arquivo é o original, compare o certificado:

```powershell
(Get-AuthenticodeSignature Cleanest-Setup.exe).SignerCertificate.Thumbprint
# 91B4C3329FFE50BDED7DC2971FECC048641336D4
```

## Linha de comando

```powershell
cleanest-cli list --json
cleanest-cli uninstall "Nome do aplicativo"                 # só mostra o que faria
cleanest-cli uninstall "Nome do aplicativo" --clean --yes   # desinstala e limpa os detritos seguros
cleanest-cli leftovers
cleanest-cli startup
```

## Idiomas

O aplicativo fala doze idiomas. Ele segue o do Windows, e você pode escolher outro nas
Configurações. Encontrou uma frase que soa mal, no aplicativo ou aqui? Correções são bem-vindas em
um pull request: cada idioma do aplicativo é um arquivo em
[`crates/cleanest-app/src/lang`](../crates/cleanest-app/src/lang).

## Licença

[Apache License 2.0](../LICENSE). As licenças dos componentes do aplicativo estão em
[THIRD-PARTY.txt](../THIRD-PARTY.txt), e no aplicativo em Configurações › Licenças.

O Cleanest é um fork do [Bulk Crap
Uninstaller](https://github.com/BCUninstaller/Bulk-Crap-Uninstaller), de Marcin Szeniak, reescrito
do zero em Rust.

Para compilar a partir do código, veja o [README em inglês](../README.md#build).
