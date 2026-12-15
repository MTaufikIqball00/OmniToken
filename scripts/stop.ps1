$ErrorActionPreference = "Stop"

$gatewayPort = if ($env:OMNITOKEN_PORT) { [int]$env:OMNITOKEN_PORT } else { 8080 }
$dashboardPort = if ($env:OMNITOKEN_DASHBOARD_PORT) { [int]$env:OMNITOKEN_DASHBOARD_PORT } else { 3000 }
$ports = @($gatewayPort, $dashboardPort) | Select-Object -Unique

foreach ($port in $ports) {
    $connections = Get-NetTCPConnection -State Listen -ErrorAction SilentlyContinue |
        Where-Object LocalPort -eq $port
    $pids = $connections | Select-Object -ExpandProperty OwningProcess -Unique
    foreach ($procId in $pids) {
        if ($procId -and $procId -gt 0) {
            Write-Host "Stopping process $procId listening on port $port"
            Stop-Process -Id $procId -Force -ErrorAction SilentlyContinue
        }
    }
}
