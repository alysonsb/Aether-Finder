# Restaura o Windows Explorer padrão removendo o override do usuário atual (HKCU)
$regPath = "HKCU:\Software\Classes\Folder\shell\open"
if (Test-Path $regPath) {
    Remove-Item -Path $regPath -Recurse -Force
    Write-Host "Windows Explorer padrão restaurado com sucesso!" -ForegroundColor Green
} else {
    Write-Host "Nenhuma configuração customizada encontrada. O Windows Explorer já é o padrão." -ForegroundColor Yellow
}
