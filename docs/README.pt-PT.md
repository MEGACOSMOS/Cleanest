<div align="center">

<img src="../assets/cleanest.png" width="96" alt="">

# Cleanest

**Um desinstalador em massa para Windows 11 que também limpa o registo.**

Escolhe as aplicações e carrega uma vez em Desinstalar. O Cleanest remove-as em silêncio sempre que
pode, encontra os ficheiros e as entradas do registo que ficaram para trás e limpa-os também, com
cópia de segurança.

[**Descarregar o Cleanest**](https://github.com/MEGACOSMOS/Cleanest/releases/latest/download/Cleanest-Setup.exe) · [Todas as versões](https://github.com/MEGACOSMOS/Cleanest/releases)

[English](../README.md) ·
[Deutsch](README.de.md) ·
[Español](README.es.md) ·
[Français](README.fr.md) ·
[Italiano](README.it.md) ·
[Nederlands](README.nl.md) ·
[Polski](README.pl.md) ·
[Português (Brasil)](README.pt-BR.md) ·
**Português (Portugal)** ·
[Русский](README.ru.md) ·
[日本語](README.ja.md) ·
[简体中文](README.zh-CN.md)

![A lista de aplicações com três selecionadas](apps.png)

</div>

## Limpeza do registo após cada desinstalação

Muitos desinstaladores apagam o programa e deixam as chaves dele no registo. Antes de remover uma
aplicação, o Cleanest anota a pasta, os programas e os atalhos dela. Quando o desinstalador termina,
procura no registo o que ficou:

| Onde | O que encontra |
| --- | --- |
| `Software\<App>`, `Software\<Publisher>\<App>` | As definições da própria aplicação, com o nome dela ou do editor |
| `…\CurrentVersion\Uninstall` | A entrada que mantém uma aplicação removida na lista de aplicações instaladas |
| `…\CurrentVersion\App Paths` | Comandos que abrem programas da pasta removida |
| `…\CurrentVersion\Run`, `RunOnce` | Entradas de arranque que apontam para a pasta removida |
| `…\FirewallPolicy\FirewallRules` | Regras da Firewall do Windows para programas da pasta removida |
| `…\AppCompatFlags`, `…\MuiCache` | Definições de compatibilidade e nomes que o Windows guardou para esses programas |
| `…\Microsoft\Tracing` | Chaves de rastreio criadas para os programas da aplicação |

Procura nas chaves do utilizador atual e nas de todo o PC (`HKCU` e `HKLM`), incluindo as dos
programas de 32 bits (`WOW6432Node`).

![Detritos de uma aplicação removida, com quatro entradas do registo marcadas como seguras](registry.png)

- **Vês porquê.** Cada chave é marcada como Seguro, Provável ou Incerto, conforme o que a liga à
  aplicação: o nome, o editor ou um caminho dentro da pasta removida. A marca desce quando outra
  aplicação instalada tem o mesmo nome ou editor. Só os seguros vêm selecionados, e apontar para uma
  linha mostra as razões.
- **Cópia antes de remover.** Cada chave é primeiro exportada para um ficheiro `.reg`, numa pasta
  com a data em `%LOCALAPPDATA%\Cleanest\Backups`. Abre esse ficheiro para a repor. Se a exportação
  falhar, a chave fica onde está.
- **Nas chaves do Windows não se mexe.** As chaves partilhadas pelo Windows ou por várias aplicações
  nunca são apagadas. Dentro delas, o Cleanest só remove as entradas dessa aplicação, e volta a
  verificar cada uma mesmo antes.
- **As entradas antigas também.** A qualquer momento, a página Limpeza encontra as entradas de
  aplicações que já não existem, além de pastas abandonadas e atalhos partidos.
- **As pastas também.** Saem as pastas da aplicação em Program Files, AppData, ProgramData, Common
  Files e Temp, e também as que ficam vazias à volta delas, como a do editor.

## Silencioso do princípio ao fim

O Cleanest reconhece como cada desinstalador foi feito e corre-o com os parâmetros silenciosos dele,
por isso não se abre nenhum assistente. Começa assim que carregas em Desinstalar e mostra como cada
aplicação está a ser removida.

![Quatro aplicações a ser desinstaladas: duas já estão, e o assistente da terceira é respondido automaticamente](uninstalling.png)

Reconhece Windows Installer, WiX, Inno Setup, NSIS, Squirrel, InstallBuilder, Chromium, NVIDIA,
WinGet, Microsoft Store, Scoop e Chocolatey, e qualquer aplicação que declare o seu próprio comando
silencioso. Também remove jogos Steam, apagando os ficheiros deles.

- **Várias ao mesmo tempo.** Os desinstaladores silenciosos correm em paralelo quando é seguro, e tu
  escolhes quantos.
- **A limpeza também é silenciosa.** Os ficheiros vão para a Reciclagem, e as entradas do registo
  são copiadas e removidas, sem nenhuma caixa de diálogo. O Windows só pergunta quando algo não cabe
  na Reciclagem.
- **Um só pedido de permissão.** O Cleanest abre como administrador, por isso o Windows pergunta uma
  vez e não por cada aplicação. Podes desligar isto nas Definições.
- **Os assistentes respondem-se sozinhos.** Um desinstalador sem modo silencioso abre num segundo
  ambiente de trabalho do Windows, que nunca aparece no ecrã, e o Cleanest carrega lá em Seguinte,
  Sim ou Desinstalar. Nunca aceita reiniciar o Windows.
- **Também funciona sem o desinstalador.** Se o assistente ficar preso, o Cleanest fecha a
  aplicação, manda a pasta dela para a Reciclagem e remove os atalhos, os serviços, as tarefas
  agendadas e a entrada na lista de aplicações, depois de copiar as chaves do registo. Recusa-se a
  fazê-lo em antivírus, VPN, controladores e pastas que possam não ser só dessa aplicação.
- **Não desiste.** Quando uma forma falha, o Cleanest passa logo à seguinte. Só se falharem todas é
  que o assistente se abre para ti, depois de as outras aplicações terminarem.
- **Verificado no fim.** Diga o desinstalador o que disser, o Cleanest confirma que a aplicação
  desapareceu mesmo.
- **Pela linha de comandos.** Isto desinstala uma aplicação e limpa os detritos seguros dela,
  ficheiros e registo, sem pedir confirmação. Usa um terminal aberto como administrador:

  ```powershell
  cleanest-cli uninstall "Nome da aplicação" --clean --yes
  ```

## E ainda

- **Encontra mais do que as Definições do Windows.** Programas do registo, Microsoft Store, Steam,
  Scoop, Chocolatey e programas que o Windows não conhece.
- **Uma só janela.** Acompanhar, verificar os detritos e ver o resultado são etapas da mesma página,
  e não uma pilha de pop-ups.
- **Pesquisa online.** Clica com o botão direito numa aplicação para pesquisar o nome dela online.
- **Arranque.** Vê o que arranca com o Windows e desliga o que não precisas.
- **Feito para o Windows 11.** WinUI 3 nativo, claro e escuro, com animações suaves.

| ![Detalhes de uma aplicação, no tema claro](details.png) | ![Programas que arrancam com o Windows](startup.png) |
| --- | --- |

## Instalar

1. Descarrega o
   [`Cleanest-Setup.exe`](https://github.com/MEGACOSMOS/Cleanest/releases/latest/download/Cleanest-Setup.exe)
   e abre-o. Precisas do Windows 11 (x64).
2. Escolhe **Instalar**. O Windows pede autorização uma só vez.

O Cleanest fica instalado para todos os utilizadores do PC, em `C:\Program Files\Cleanest`. Passa a
ter um atalho no menu Iniciar, uma entrada em Definições › Aplicações para o desinstalar e o comando
`cleanest-cli` em cada novo terminal. Se tiveres a versão 0.2 ou anterior, é substituída e as tuas
definições mantêm-se.

O Cleanest precisa do [Windows App
Runtime](https://learn.microsoft.com/windows/apps/windows-app-sdk/downloads) 2.6 ou mais recente. Se
faltar, o instalador propõe obtê-lo da Microsoft.

Para instalar sem nenhuma janela, por exemplo em vários PC, executa `Cleanest-Setup.exe --quiet`
como administrador.

As versões são assinadas com o certificado do próprio projeto. O Windows não o conhece, por isso
pode avisar na primeira vez. Para confirmar que o ficheiro é o original, compara o certificado:

```powershell
(Get-AuthenticodeSignature Cleanest-Setup.exe).SignerCertificate.Thumbprint
# 91B4C3329FFE50BDED7DC2971FECC048641336D4
```

## Linha de comandos

```powershell
cleanest-cli list --json
cleanest-cli uninstall "Nome da aplicação"                 # só mostra o que faria
cleanest-cli uninstall "Nome da aplicação" --clean --yes   # desinstala e limpa os detritos seguros
cleanest-cli leftovers
cleanest-cli startup
```

## Línguas

A aplicação fala doze línguas. Segue a do Windows, e podes escolher outra nas Definições.
Encontraste uma frase que soa mal, na aplicação ou aqui? As correções são bem-vindas num pull
request: cada língua da aplicação é um ficheiro em
[`crates/cleanest-app/src/lang`](../crates/cleanest-app/src/lang).

## Licença

[Apache License 2.0](../LICENSE). As licenças dos componentes da aplicação estão em
[THIRD-PARTY.txt](../THIRD-PARTY.txt), e na aplicação em Definições › Licenças.

O Cleanest é um fork do [Bulk Crap
Uninstaller](https://github.com/BCUninstaller/Bulk-Crap-Uninstaller), de Marcin Szeniak, reescrito
de raiz em Rust.

Para compilar a partir do código, vê o [README em inglês](../README.md#build).
