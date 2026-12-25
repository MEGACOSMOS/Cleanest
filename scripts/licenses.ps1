# Writes THIRD-PARTY.txt: what the executables contain besides Cleanest, and under which license.
# The app embeds it, so that a lone .exe still carries every notice.
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$target = 'x86_64-pc-windows-gnullvm'
$llvm = Get-ChildItem "$HOME\.toolchains" -Directory -Filter 'llvm-mingw-*' | Sort-Object Name | Select-Object -Last 1
function Read-Text($file) { ([IO.File]::ReadAllText($file) -replace "`r`n", "`n").Trim("`n") }

$used = & cargo tree --workspace -e 'normal,no-proc-macro' --target $target --prefix none --format '{p}' |
    ForEach-Object { ($_ -split ' ')[0..1] -join ' ' } | Sort-Object -Unique
if ($LASTEXITCODE) { throw 'cargo tree failed' }
$metadata = & cargo metadata --format-version 1 --filter-platform $target | ConvertFrom-Json
$packages = $metadata.packages | Where-Object { $_.source -and $used -contains "$($_.name) v$($_.version)" }

$components = @(); $texts = @()
foreach ($package in $packages | Sort-Object name, version) {
    # Of the licenses on offer, the one Cleanest itself uses if possible.
    $offered = $package.license -split ' OR |/'
    $license = 'Apache-2.0', 'MIT' | Where-Object { $offered -contains $_ } | Select-Object -First 1
    if (-not $license) { throw "$($package.name): choose a license from $($package.license)" }
    $files = Get-ChildItem (Split-Path $package.manifest_path) -File
    $pattern = if ($license -eq 'MIT') { 'MIT' } else { 'APACHE' }
    $file = @($files | Where-Object Name -Match "^LICEN[CS]E.*$pattern") + @($files | Where-Object Name -Match '^LICEN[CS]E(\.\w+)?$') |
        Select-Object -First 1
    if (-not $file) { throw "$($package.name) has no license text" }
    if ($license -eq 'MIT') { $texts += , @("MIT License: $($package.name)", (Read-Text $file.FullName)) }
    foreach ($notice in $files | Where-Object Name -Match '^NOTICE') {
        $texts += , @("Notice: $($package.name)", (Read-Text $notice.FullName))
    }
    $components += [pscustomobject]@{
        Name = $package.name; Version = $package.version; License = $license
        Url = $package.repository -replace '(\.git|/tree/.*)$'
    }
}
$rust = (& rustc --version) -split ' '
$components += [pscustomobject]@{ Name = 'Rust standard library'; Version = $rust[1]; License = 'Apache-2.0'; Url = 'https://github.com/rust-lang/rust' }
$components += [pscustomobject]@{ Name = 'LLVM runtime'; Version = ''; License = 'Apache-2.0 WITH LLVM-exception'; Url = 'https://github.com/llvm/llvm-project' }
$components += [pscustomobject]@{ Name = 'MinGW-w64 runtime'; Version = ''; License = 'ZPL-2.1 and others'; Url = 'https://www.mingw-w64.org' }
$texts += , @('LLVM runtime', (Read-Text "$($llvm.FullName)\LICENSE.TXT"))
$texts += , @('MinGW-w64 runtime', (Read-Text "$($llvm.FullName)\x86_64-w64-mingw32\share\mingw32\COPYING.MinGW-w64-runtime.txt"))
$apache = "$(& rustc --print sysroot)\share\doc\rust\licenses\Apache-2.0.txt"
$texts = , @('Apache License 2.0', (Read-Text $apache)) + $texts

$lines = @('Cleanest is made with the components below, each under the license next to it.', '')
foreach ($group in $components | Group-Object Url, Version, License | Sort-Object { $_.Group[0].Name }) {
    $first = $group.Group[0]
    $names = "$(($group.Group.Name | Select-Object -Unique) -join ', ') $($first.Version)".Trim()
    $lines += "$names | $($first.License) | $($first.Url)"
}
foreach ($text in $texts) { $lines += '', "=== $($text[0])", '', $text[1] }
[IO.File]::WriteAllText("$root\THIRD-PARTY.txt", ($lines -join "`n") + "`n")
"THIRD-PARTY.txt: $($components.Count) components, $($texts.Count) texts"
