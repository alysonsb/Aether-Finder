# Cria um atalho do Aether Finder na Área de Trabalho
$exePath = Join-Path $PSScriptRoot "..\target\release\aether-finder.exe"
$exeFull = (Resolve-Path $exePath -ErrorAction Stop).Path
$desktop = [Environment]::GetFolderPath("Desktop")
$shortcutPath = Join-Path $desktop "Aether Finder.lnk"

$wsh = New-Object -ComObject WScript.Shell
$sc = $wsh.CreateShortcut($shortcutPath)
$sc.TargetPath = $exeFull
$sc.WorkingDirectory = Split-Path $exeFull
$sc.Description = "Aether Finder - Explorador de Arquivos estilo macOS em Rust"
$sc.Save()

Write-Host "Atalho criado em: $shortcutPath" -ForegroundColor Green
