# Copies the release build to %LOCALAPPDATA%\dock-autohide, registers it to start at
# logon (current user, no admin needed) and starts it now. Safe to re-run to update.
#   cargo build --release
#   powershell -ExecutionPolicy Bypass -File scripts\install.ps1
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'common.ps1')

$source = Join-Path (Split-Path -Parent $PSScriptRoot) "target\release\$name.exe"

if (-not (Test-Path $source)) { throw "Not built yet: run 'cargo build --release' first ($source)" }
New-Item -ItemType Directory -Force -Path $dir | Out-Null

# Stop a running copy first (this restores the taskbar), so the exe can be replaced.
Stop-DockAutohide $name $exe
Copy-Item $source $exe -Force

# Quoted because the profile path may contain spaces.
Set-ItemProperty -Path 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -Name $name -Value "`"$exe`""
Start-Process $exe
Write-Host "Installed: $exe (starts at every logon)"
