# OmniToken generic MCP server

This stdio server exposes tool-based optimization capabilities. MCP availability does not grant automatic prompt interception.

## Tools

- `analyze_prompt`
- `estimate_tokens`
- `compress_context`
- `get_optimization_statistics`

## Start

```powershell
python adapters/generic-mcp/omnitoken_mcp.py
```

The server expects the OmniToken gateway at `http://127.0.0.1:8080`.

## Codex 0.128.0

```powershell
codex mcp add omnitoken -- python (Resolve-Path adapters/generic-mcp/omnitoken_mcp.py)
codex mcp list
codex mcp remove omnitoken
```

## Claude Code 2.1.220

```powershell
claude mcp add omnitoken -- python (Resolve-Path adapters/generic-mcp/omnitoken_mcp.py)
claude mcp list
claude mcp remove omnitoken
```
