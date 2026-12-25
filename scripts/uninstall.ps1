# Remove o Cleanest do utilizador atual. As definicoes e as copias do registo ficam em
# %LOCALAPPDATA%\Cleanest, porque podem ser precisas para repor algo.
$target = Join-Path $env:LOCALAPPDATA 'Programs\Cleanest'
Set-Location $env:TEMP
$running = Get-Process cleanest -ErrorAction SilentlyContinue | Where-Object Path -EQ "$target\cleanest.exe"
foreach ($process in $running) {
    [void]$process.CloseMainWindow()
    if (-not $process.WaitForExit(5000)) { Stop-Process -Id $process.Id -Force; $process.WaitForExit() }
}
# Aberto como administrador nao se deixa fechar daqui. Nesse caso nao remove nada.
Remove-Item "$target\cleanest.exe" -Force -ErrorAction SilentlyContinue
if (Test-Path "$target\cleanest.exe") { exit 1 }
Remove-Item "$target\*.old" -Force -ErrorAction SilentlyContinue
# So os ficheiros que o instalador pos; a pasta sai se nao tiver mais nada.
foreach ($file in 'cleanest-cli.exe', 'LICENSE', 'NOTICE', 'uninstall.ps1') {
    Remove-Item (Join-Path $target $file) -Force -ErrorAction SilentlyContinue
}
if ((Test-Path $target) -and -not (Get-ChildItem $target -Force)) { Remove-Item $target }
Remove-Item (Join-Path ([Environment]::GetFolderPath('Programs')) 'Cleanest.lnk') -ErrorAction SilentlyContinue
Remove-Item 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Cleanest' -Recurse -ErrorAction SilentlyContinue
