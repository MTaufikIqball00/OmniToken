$ErrorActionPreference = "Stop"
& claude mcp remove omnitoken
if ($LASTEXITCODE -ne 0) {
    throw "Failed to remove OmniToken MCP server from Claude Code (exit code $LASTEXITCODE)"
}
