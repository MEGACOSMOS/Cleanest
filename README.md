<img src="assets/cleanest.png" width="88" alt="">

# Cleanest

Desinstalador em massa para Windows 11, escrito em Rust com WinUI 3. É um fork do
[Bulk Crap Uninstaller](https://github.com/BCUninstaller/Bulk-Crap-Uninstaller) (BCU), reescrito de
raiz: o histórico até à reescrita é do BCU, e o código e o desenho atuais são novos.

![Lista de aplicações](docs/aplicacoes.png)

## O que muda em relação ao BCU

- **Uma janela, sem pop-ups.** Confirmar, acompanhar, rever restos e ver o resultado são etapas da
  mesma página. Os avisos deslizam em baixo e desaparecem sozinhos.
- **Um só pedido de permissão.** A app abre como administrador, por isso o Windows pergunta uma vez
  e não por cada aplicação. Recusar não a impede de abrir, e há um interruptor nas Definições.
- **Desinstalações silenciosas primeiro**, em paralelo quando é seguro. Alguns desinstaladores não
  têm modo silencioso, nem como administrador. Esses ficam para o fim, um de cada vez.
- **Restos com grau de confiança.** Só os seguros vêm selecionados. Os ficheiros vão para a
  Reciclagem e o registo é exportado para `.reg` antes de ser alterado.

A app só abre janelas do sistema em três casos: o pedido de administrador do Windows, o aviso do
Windows quando algo não cabe na Reciclagem, e a falta do Windows App Runtime.

## O que encontra

Programas do registo (32 e 64 bits, por utilizador e por máquina), Microsoft Store, Steam, Scoop,
Chocolatey e programas não registados nas pastas habituais. Também gere o que arranca com o Windows
(registo, pastas de arranque, tarefas e serviços) e procura pastas abandonadas e atalhos partidos.

## Instalar

Precisa do Windows 11 x64 e do
[Windows App Runtime 2.6 ou mais recente](https://learn.microsoft.com/windows/apps/windows-app-sdk/downloads).
Descarrega o zip da [versão mais recente](https://github.com/MEGACOSMOS/Cleanest/releases/latest),
extrai-o e abre `cleanest.exe`. O executável não está assinado, por isso o Windows pode avisar na
primeira vez.

Quem compila pode usar `scripts\install.ps1`, que instala para o utilizador atual, sem
administrador, com atalho no menu Iniciar. Remove-se em Definições › Aplicações instaladas; as
definições e as cópias do registo ficam guardadas.

## Compilar

```powershell
scripts\build.ps1          # versão final em dist\
scripts\build.ps1 -Demo    # abre com dados fictícios, sem mexer no PC
scripts\build.ps1 -Test    # testes e clippy
scripts\build.ps1 -Package # versão final num zip, com as licenças de terceiros
```

Compila com Rust `x86_64-pc-windows-gnullvm` e [LLVM-MinGW](https://github.com/mstorsjo/llvm-mingw)
em `~\.toolchains`. O `build.rs` também prevê o alvo MSVC, que ainda não foi testado.

## Linha de comandos

```powershell
cleanest-cli list --json
cleanest-cli uninstall "Nome da app"          # só mostra o que faria
cleanest-cli uninstall "Nome da app" --clean --yes
cleanest-cli leftovers
cleanest-cli startup
```

## Estrutura

| Pacote | Função |
| --- | --- |
| `crates/cleanest-core` | Motor: descobrir, desinstalar, procurar e remover restos. Sem interface. |
| `crates/cleanest-app` | Interface WinUI 3 (`windows-reactor`). O estado está em `shell.rs`, as páginas em `pages/`. |
| `crates/cleanest-cli` | Linha de comandos sobre o mesmo motor. |

As definições e as cópias do registo ficam em `%LOCALAPPDATA%\Cleanest`.

## Licença

[Apache 2.0](LICENSE). Ver também [NOTICE](NOTICE).
