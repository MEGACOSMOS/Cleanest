# Builds with the portable toolchain (Rust + LLVM-MinGW in %USERPROFILE%).
#   scripts\build.ps1            release build in dist\
#   scripts\build.ps1 -Demo      opens with made-up data, without touching the PC
#   scripts\build.ps1 -Test      runs the tests and clippy
#   scripts\build.ps1 -Package   signed release files in dist\release\
param([switch]$Demo, [switch]$Test, [switch]$Package)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$llvm = Get-ChildItem "$HOME\.toolchains" -Directory -Filter 'llvm-mingw-*' -ErrorAction SilentlyContinue |
    Sort-Object Name | Select-Object -Last 1
$env:PATH = "$HOME\.cargo\bin;$(if ($llvm) { "$($llvm.FullName)\bin;" })$env:PATH"

# Rust's panic messages keep paths, and with them the name of whoever built the program.
$env:CARGO_ENCODED_RUSTFLAGS = "--remap-path-prefix=$HOME=~"

function Invoke-Cargo {
    & cargo @args
    if ($LASTEXITCODE) { throw "cargo $args failed ($LASTEXITCODE)" }
}

Push-Location $root
try {
    if ($Test) {
        Invoke-Cargo test --workspace
        Invoke-Cargo clippy --workspace --all-targets '--' -D warnings
    } elseif ($Demo) {
        Invoke-Cargo run -p cleanest '--' --demo
    } else {
        # The app embeds the notices, so they have to be up to date before it is built.
        if ($Package) { & "$PSScriptRoot\licenses.ps1" }
        Invoke-Cargo build --release --workspace
        New-Item -ItemType Directory -Force dist | Out-Null
        Copy-Item target\release\cleanest.exe, target\release\cleanest-cli.exe, LICENSE, NOTICE, THIRD-PARTY.txt dist
        if ($Package) {
            & "$PSScriptRoot\sign.ps1" "$root\dist\cleanest.exe", "$root\dist\cleanest-cli.exe"
            $version = (Get-Item dist\cleanest.exe).VersionInfo.ProductVersion
            New-Item -ItemType Directory -Force dist\release | Out-Null
            Copy-Item dist\cleanest.exe dist\release\Cleanest.exe
            Compress-Archive dist\cleanest.exe, dist\cleanest-cli.exe, dist\LICENSE, dist\NOTICE, dist\THIRD-PARTY.txt "dist\release\Cleanest-$version-x64.zip" -Force
            Get-ChildItem dist\release | ForEach-Object { "$((Get-FileHash $_.FullName).Hash.ToLower())  $($_.Name)" }
        } else {
            Get-ChildItem dist -File | Select-Object Name, @{ n = 'KB'; e = { [math]::Round($_.Length / 1KB) } }
        }
    }
} finally {
    Pop-Location
}
