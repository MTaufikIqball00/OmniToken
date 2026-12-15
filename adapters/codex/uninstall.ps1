$ErrorActionPreference = "Stop"
& codex mcp remove omnitoken
if ($LASTEXITCODE -ne 0) {
    throw "Failed to remove OmniToken MCP server from Codex (exit code $LASTEXITCODE)"
}
