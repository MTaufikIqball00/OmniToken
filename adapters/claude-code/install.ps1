$ErrorActionPreference = "Stop"
$root = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
$server = Join-Path $root "adapters\generic-mcp\omnitoken_mcp.py"
if (-not (Test-Path $server)) {
    throw "OmniToken MCP server script not found at $server"
}
& claude mcp add omnitoken -- python "$server"
if ($LASTEXITCODE -ne 0) {
    throw "Failed to register OmniToken MCP server with Claude Code (exit code $LASTEXITCODE)"
}
