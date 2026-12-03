# Shared by install.ps1 and uninstall.ps1.

$name = 'Autohide-Dock'
$dir  = Join-Path $env:LOCALAPPDATA $name
$exe  = Join-Path $dir "$name.exe"

# Asks a running copy to restore the taskbar and exit; throws if it is still running afterwards.
function Stop-AutohideDock($name, $exe) {
    if (-not (Test-Path $exe)) { return }
    Start-Process $exe '--stop' -Wait
    $running = @(Get-Process $name -ErrorAction SilentlyContinue)
    $running | Wait-Process -Timeout 10 -ErrorAction SilentlyContinue
    if ($running | Where-Object { -not $_.HasExited }) { throw "$name did not exit within 10 seconds." }
}
