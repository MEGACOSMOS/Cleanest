# Instala o Cleanest para o utilizador atual, sem administrador. Correr scripts\build.ps1 antes.
$ErrorActionPreference = 'Stop'
$source = Join-Path (Split-Path $PSScriptRoot) 'dist'
$target = Join-Path $env:LOCALAPPDATA 'Programs\Cleanest'
$files = 'cleanest.exe', 'cleanest-cli.exe', 'LICENSE', 'NOTICE'
foreach ($file in $files) {
    if (-not (Test-Path "$source\$file")) { throw "Falta dist\$file. Corre primeiro scripts\build.ps1." }
}

New-Item -ItemType Directory -Force $target | Out-Null
Remove-Item "$target\*.old" -Force -ErrorAction SilentlyContinue
foreach ($file in $files) {
    $current = "$target\$file"
    try { Copy-Item "$source\$file" $current -Force } catch {
        # Um programa aberto nao pode ser substituido, mas pode mudar de nome. A janela atual
        # continua com a versao antiga, e a nova entra da proxima vez.
        Move-Item $current "$current.$(Get-Date -Format HHmmss).old"
        Copy-Item "$source\$file" $current
        "$file estava aberto: fecha-o e volta a abrir para usar a versao nova."
    }
}
Copy-Item "$PSScriptRoot\uninstall.ps1" $target -Force

$shell = New-Object -ComObject WScript.Shell
$link = $shell.CreateShortcut((Join-Path ([Environment]::GetFolderPath('Programs')) 'Cleanest.lnk'))
$link.TargetPath = "$target\cleanest.exe"
$link.WorkingDirectory = $target
$link.Description = 'Desinstalador em massa'
$link.Save()
# O Windows guarda os icones em cache e continuaria a mostrar o de uma versao anterior.
& "$env:SystemRoot\System32\ie4uinit.exe" -show

# Entrada em Definicoes > Aplicacoes instaladas.
$key = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Cleanest'
$remove = "powershell.exe -NoProfile -ExecutionPolicy Bypass -WindowStyle Hidden -File `"$target\uninstall.ps1`""
$bytes = (Get-ChildItem $target -File -Exclude *.old | Measure-Object Length -Sum).Sum
New-Item $key -Force | Out-Null
$texts = @{
    DisplayName = 'Cleanest'; Publisher = 'Cleanest'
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
"Cleanest $($texts.DisplayVersion) instalado em $target"
