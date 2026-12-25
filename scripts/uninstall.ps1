# Removes Cleanest for the current user. The settings and the registry backups stay in
# %LOCALAPPDATA%\Cleanest, because they may be needed to restore something.
$target = Join-Path $env:LOCALAPPDATA 'Programs\Cleanest'
Set-Location $env:TEMP
$running = Get-Process cleanest -ErrorAction SilentlyContinue | Where-Object Path -EQ "$target\cleanest.exe"
foreach ($process in $running) {
    [void]$process.CloseMainWindow()
    if (-not $process.WaitForExit(5000)) { Stop-Process -Id $process.Id -Force; $process.WaitForExit() }
}
# When it runs as administrator it cannot be closed from here. Then nothing is removed.
Remove-Item "$target\cleanest.exe" -Force -ErrorAction SilentlyContinue
if (Test-Path "$target\cleanest.exe") { exit 1 }
Remove-Item "$target\*.old" -Force -ErrorAction SilentlyContinue
# Only the files that the installer put there; the folder goes if nothing else is in it.
foreach ($file in 'cleanest-cli.exe', 'LICENSE', 'NOTICE', 'THIRD-PARTY.txt', 'uninstall.ps1') {
    Remove-Item (Join-Path $target $file) -Force -ErrorAction SilentlyContinue
}
if ((Test-Path $target) -and -not (Get-ChildItem $target -Force)) { Remove-Item $target }
Remove-Item (Join-Path ([Environment]::GetFolderPath('Programs')) 'Cleanest.lnk') -ErrorAction SilentlyContinue
Remove-Item 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Cleanest' -Recurse -ErrorAction SilentlyContinue
