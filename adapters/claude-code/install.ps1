$ErrorActionPreference = "Stop"
$root = (Resolve-Path (Join-Path $PSScriptRoot "..\.."))
$server = Join-Path $root "adapters\generic-mcp\omnitoken_mcp.py"
claude mcp add omnitoken -- python $server
