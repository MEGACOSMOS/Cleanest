# Compila, testa ou abre o Cleanest com as ferramentas certas no PATH.
#   scripts\build.ps1            versao final em dist\
#   scripts\build.ps1 -Demo      abre com dados ficticios, sem mexer no PC
#   scripts\build.ps1 -Test      corre os testes e o clippy
param([switch]$Demo, [switch]$Test)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$llvm = Get-ChildItem "$HOME\.toolchains" -Directory -Filter 'llvm-mingw-*' -ErrorAction SilentlyContinue |
    Sort-Object Name | Select-Object -Last 1
$env:PATH = "$HOME\.cargo\bin;$(if ($llvm) { "$($llvm.FullName)\bin;" })$env:PATH"

function Invoke-Cargo {
    & cargo @args
    if ($LASTEXITCODE) { throw "cargo $args falhou ($LASTEXITCODE)" }
}

Push-Location $root
try {
    if ($Test) {
        Invoke-Cargo test --workspace
        Invoke-Cargo clippy --workspace --all-targets '--' -D warnings
    } elseif ($Demo) {
        Invoke-Cargo run -p cleanest '--' --demo
    } else {
        Invoke-Cargo build --release --workspace
        New-Item -ItemType Directory -Force dist | Out-Null
        Copy-Item target\release\cleanest.exe, target\release\cleanest-cli.exe, LICENSE, NOTICE dist
        Get-ChildItem dist | Select-Object Name, @{ n = 'KB'; e = { [math]::Round($_.Length / 1KB) } }
    }
} finally {
    Pop-Location
}
