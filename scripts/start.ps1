$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$gatewayPort = if ($env:OMNITOKEN_PORT) { [int]$env:OMNITOKEN_PORT } else { 8080 }
$dashboardPort = if ($env:OMNITOKEN_DASHBOARD_PORT) { [int]$env:OMNITOKEN_DASHBOARD_PORT } else { 3000 }

$gatewayBusy = Get-NetTCPConnection -State Listen -ErrorAction SilentlyContinue |
    Where-Object LocalPort -eq $gatewayPort
$dashboardBusy = Get-NetTCPConnection -State Listen -ErrorAction SilentlyContinue |
    Where-Object LocalPort -eq $dashboardPort

if ($gatewayBusy) { throw "OmniToken gateway port $gatewayPort is already in use" }

Write-Host "Starting OmniToken gateway on http://127.0.0.1:$gatewayPort"
$gateway = Start-Process -FilePath "cargo" -ArgumentList "run","-p","omnitoken-gateway" -WorkingDirectory $root -PassThru -WindowStyle Hidden

if (-not $dashboardBusy) {
    Write-Host "Starting dashboard on http://127.0.0.1:$dashboardPort"
    $dashboard = Start-Process -FilePath "npm" -ArgumentList "run","dev","--","-p",$dashboardPort -WorkingDirectory (Join-Path $root "apps\dashboard") -PassThru -WindowStyle Hidden
}

Write-Host "Gateway PID: $($gateway.Id)"
if ($dashboard) { Write-Host "Dashboard PID: $($dashboard.Id)" }
Write-Host "Logs: use task list or Get-Process"
