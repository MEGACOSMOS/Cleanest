# Builds with the portable toolchain (Rust + LLVM-MinGW in %USERPROFILE%).
#   scripts\build.ps1            the installer, in dist\release\
#   scripts\build.ps1 -Demo      opens with made-up data, without touching the PC
#   scripts\build.ps1 -Test      runs the tests and clippy
#   scripts\build.ps1 -Package   the same, signed and with up to date license notices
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
        # Without files to install, the setup program is the uninstaller.
        $env:CLEANEST_PAYLOAD = $null
        Invoke-Cargo build --release --workspace
        New-Item -ItemType Directory -Force dist, dist\release | Out-Null
        Copy-Item target\release\cleanest.exe, target\release\cleanest-cli.exe, LICENSE, NOTICE, THIRD-PARTY.txt dist
        Copy-Item target\release\cleanest-setup.exe dist\uninstall.exe
        if ($Package) {
            & "$PSScriptRoot\sign.ps1" "$root\dist\cleanest.exe", "$root\dist\cleanest-cli.exe", "$root\dist\uninstall.exe"
        }
        # Build it again with everything it installs inside.
        $env:CLEANEST_PAYLOAD = "$root\dist"
        Invoke-Cargo build --release -p cleanest-setup
        $setup = "$root\dist\release\Cleanest-Setup.exe"
        Copy-Item target\release\cleanest-setup.exe $setup
        if ($Package) { & "$PSScriptRoot\sign.ps1" $setup }
        "$((Get-FileHash $setup).Hash.ToLower())  Cleanest-Setup.exe, $([math]::Round((Get-Item $setup).Length / 1MB, 1)) MB"
    }
} finally {
    $env:CLEANEST_PAYLOAD = $null
    Pop-Location
}
