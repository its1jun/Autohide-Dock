# Stops Autohide-Dock (restoring the taskbar), removes autostart and deletes its files.
#   powershell -ExecutionPolicy Bypass -File scripts\uninstall.ps1
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'common.ps1')

Stop-AutohideDock $name $exe
# A killed instance leaves its saved setting behind; apply it before the files are deleted.
if (Test-Path $exe) { Start-Process $exe '--restore' -Wait }
Remove-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -Name $name -ErrorAction SilentlyContinue
Remove-Item $dir -Recurse -Force -ErrorAction SilentlyContinue
Write-Host "Uninstalled."
