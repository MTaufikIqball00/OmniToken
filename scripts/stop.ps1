$ErrorActionPreference = "Stop"
$ports = @(8080, 3000)
foreach ($port in $ports) {
    $connections = Get-NetTCPConnection -State Listen -ErrorAction SilentlyContinue |
        Where-Object LocalPort -eq $port
    foreach ($connection in $connections) {
        Stop-Process -Id $connection.OwnPid -Force -ErrorAction SilentlyContinue
    }
}
