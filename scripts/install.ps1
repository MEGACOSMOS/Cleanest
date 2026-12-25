# Installs Cleanest for the current user, without administrator rights. Run scripts\build.ps1 first.
$ErrorActionPreference = 'Stop'
$source = Join-Path (Split-Path $PSScriptRoot) 'dist'
$target = Join-Path $env:LOCALAPPDATA 'Programs\Cleanest'
$files = 'cleanest.exe', 'cleanest-cli.exe', 'LICENSE', 'NOTICE', 'THIRD-PARTY.txt'
foreach ($file in $files) {
    if (-not (Test-Path "$source\$file")) { throw "dist\$file is missing. Run scripts\build.ps1 first." }
}

New-Item -ItemType Directory -Force $target | Out-Null
Remove-Item "$target\*.old" -Force -ErrorAction SilentlyContinue
foreach ($file in $files) {
    $current = "$target\$file"
    try { Copy-Item "$source\$file" $current -Force } catch {
        # A running program cannot be replaced, but it can be renamed. The open window keeps the
        # old version, and the new one is used next time.
        Move-Item $current "$current.$(Get-Date -Format HHmmss).old"
        Copy-Item "$source\$file" $current
        "$file was running: close it and open it again to use the new version."
    }
}
Copy-Item "$PSScriptRoot\uninstall.ps1" $target -Force

$shell = New-Object -ComObject WScript.Shell
$link = $shell.CreateShortcut((Join-Path ([Environment]::GetFolderPath('Programs')) 'Cleanest.lnk'))
$link.TargetPath = "$target\cleanest.exe"
$link.WorkingDirectory = $target
$link.Description = 'Bulk uninstaller'
$link.Save()
# Windows caches icons and would keep showing that of an earlier version.
& "$env:SystemRoot\System32\ie4uinit.exe" -show

# The entry in Settings > Installed apps.
$key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Cleanest'
$remove = "powershell.exe -NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File `"$target\uninstall.ps1`""
$bytes = (Get-ChildItem $target -File -Exclude *.old | Measure-Object Length -Sum).Sum
New-Item $key -Force | Out-Null
$texts = @{
    DisplayName = 'Cleanest'; Publisher = 'MEGACOSMOS'
    DisplayVersion = (Get-Item "$target\cleanest.exe").VersionInfo.ProductVersion
    DisplayIcon = "$target\cleanest.exe"; InstallLocation = $target
    InstallDate = (Get-Date -Format yyyyMMdd)
    UninstallString = $remove; QuietUninstallString = $remove
}
foreach ($name in $texts.Keys) { New-ItemProperty $key $name -Value $texts[$name] -Force | Out-Null }
$numbers = @{ EstimatedSize = [int]($bytes / 1KB); NoModify = 1; NoRepair = 1 }
foreach ($name in $numbers.Keys) {
    New-ItemProperty $key $name -Value $numbers[$name] -PropertyType DWord -Force | Out-Null
}
"Cleanest $($texts.DisplayVersion) installed in $target"
