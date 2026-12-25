# Compila, testa ou abre o Cleanest com as ferramentas certas no PATH.
#   scripts\build.ps1            versao final em dist\
#   scripts\build.ps1 -Demo      abre com dados ficticios, sem mexer no PC
#   scripts\build.ps1 -Test      corre os testes e o clippy
#   scripts\build.ps1 -Package   versao final num zip, com as licencas de terceiros
param([switch]$Demo, [switch]$Test, [switch]$Package)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$llvm = Get-ChildItem "$HOME\.toolchains" -Directory -Filter 'llvm-mingw-*' -ErrorAction SilentlyContinue |
    Sort-Object Name | Select-Object -Last 1
$env:PATH = "$HOME\.cargo\bin;$(if ($llvm) { "$($llvm.FullName)\bin;" })$env:PATH"

# As mensagens de erro do Rust guardam caminhos, e com eles o nome do utilizador que compilou.
$env:CARGO_ENCODED_RUSTFLAGS = "--remap-path-prefix=$HOME=~"

# Os textos das licencas de tudo o que vai dentro dos executaveis.
function Get-Licenses {
    $target = 'x86_64-pc-windows-gnullvm'
    $used = & cargo tree --workspace -e 'normal,no-proc-macro' --target $target --prefix none --format '{p}' |
        ForEach-Object { ($_ -split ' ')[0..1] -join ' ' } | Sort-Object -Unique
    if ($LASTEXITCODE) { throw 'cargo tree falhou' }
    $metadata = & cargo metadata --format-version 1 --filter-platform $target | ConvertFrom-Json
    $packages = $metadata.packages | Where-Object { $_.source -and $used -contains "$($_.name) v$($_.version)" }
    foreach ($package in $packages | Sort-Object name, version) {
        $folder = Split-Path $package.manifest_path
        $files = Get-ChildItem $folder -File | Where-Object Name -Match '^(LICEN[CS]E|COPYING|UNLICENSE|NOTICE)'
        if (-not $files) { throw "$($package.name) nao traz o texto da licenca" }
        "=== $($package.name) $($package.version) ($($package.license)) $($package.repository)"
        foreach ($file in $files) { ''; Get-Content $file.FullName -Raw -Encoding UTF8 }
    }
    $rust = "$(& rustc --print sysroot)\share\doc\rust\licenses"
    '=== Rust standard library (MIT OR Apache-2.0) https://github.com/rust-lang/rust'
    foreach ($name in 'MIT', 'Apache-2.0') { ''; Get-Content "$rust\$name.txt" -Raw -Encoding UTF8 }
    if ($llvm) { '=== LLVM-MinGW (runtime)'; ''; Get-Content "$($llvm.FullName)\LICENSE.TXT" -Raw -Encoding UTF8 }
}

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
        if ($Package) {
            $version = (Get-Item dist\cleanest.exe).VersionInfo.ProductVersion
            $zip = "dist\Cleanest-$version-x64.zip"
            [IO.File]::WriteAllText("$root\dist\THIRD-PARTY.txt", ((Get-Licenses) -join "`r`n"))
            Compress-Archive dist\cleanest.exe, dist\cleanest-cli.exe, dist\LICENSE, dist\NOTICE, dist\THIRD-PARTY.txt $zip -Force
            "SHA-256 $((Get-FileHash $zip).Hash.ToLower())  $(Split-Path $zip -Leaf)"
        }
        Get-ChildItem dist | Select-Object Name, @{ n = 'KB'; e = { [math]::Round($_.Length / 1KB) } }
    }
} finally {
    Pop-Location
}
