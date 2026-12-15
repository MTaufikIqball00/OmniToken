$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$gatewayPort = if ($env:OMNITOKEN_PORT) { [int]$env:OMNITOKEN_PORT } else { 8080 }
$dashboardPort = if ($env:OMNITOKEN_DASHBOARD_PORT) { [int]$env:OMNITOKEN_DASHBOARD_PORT } else { 3000 }

if (-not $env:OMNITOKEN_API_KEY) {
    Write-Warning "OMNITOKEN_API_KEY is not set; protected gateway endpoints will return HTTP 503."
}

$gatewayBusy = Get-NetTCPConnection -State Listen -ErrorAction SilentlyContinue |
    Where-Object LocalPort -eq $gatewayPort
$dashboardBusy = Get-NetTCPConnection -State Listen -ErrorAction SilentlyContinue |
    Where-Object LocalPort -eq $dashboardPort

if ($gatewayBusy) { throw "OmniToken gateway port $gatewayPort is already in use" }

Write-Host "Starting OmniToken gateway on http://127.0.0.1:$gatewayPort"
$gateway = Start-Process -FilePath "cargo" -ArgumentList "run","-p","omnitoken-gateway" -WorkingDirectory $root -PassThru -WindowStyle Hidden

$dashboard = $null
if (-not $dashboardBusy) {
    $npxCmd = (Get-Command npx.cmd -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source -First 1)
    if (-not $npxCmd) { $npxCmd = "npx" }
    Write-Host "Starting dashboard on http://127.0.0.1:$dashboardPort"
    $dashboard = Start-Process -FilePath $npxCmd -ArgumentList "next","dev","-p","$dashboardPort" -WorkingDirectory (Join-Path $root "apps\dashboard") -PassThru -WindowStyle Hidden
} else {
    Write-Warning "Dashboard port $dashboardPort is already in use; skipping dashboard startup."
}

Write-Host "Gateway PID: $($gateway.Id)"
if ($dashboard) { Write-Host "Dashboard PID: $($dashboard.Id)" }
Write-Host "Logs: use task list or Get-Process"
