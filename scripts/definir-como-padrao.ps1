# Define o Aether Finder como gerenciador padrão ao abrir pastas (somente para o usuário atual - 100% reversível)
# Não modifica nem substitui o explorer.exe do sistema.

$exePath = Join-Path $PSScriptRoot "..\target\release\aether-finder.exe"
$exeFull = (Resolve-Path $exePath -ErrorAction Stop).Path

$regPath = "HKCU:\Software\Classes\Folder\shell\open\command"
New-Item -Path $regPath -Force | Out-Null
Set-ItemProperty -Path $regPath -Name "(Default)" -Value "`"$exeFull`" `"%1`""
# Remove DelegateExecute se existir para o comando customizado ter prioridade
Remove-ItemProperty -Path $regPath -Name "DelegateExecute" -ErrorAction SilentlyContinue

Write-Host "Aether Finder configurado como gerenciador padrão de pastas para este usuário!" -ForegroundColor Green
Write-Host "Para desfazer a qualquer momento, execute: scripts\restaurar-explorer-padrao.ps1" -ForegroundColor Cyan
