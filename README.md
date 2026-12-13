# OmniToken

OmniToken is an evidence-based token optimization MVP. It provides a Rust core, Axum gateway, SQLite usage ledger, static dashboard, TypeScript SDK, Codex skill, Claude Code hook example, and an explicitly limited Antigravity status.

## Requirements

- Rust/Cargo
- Node.js/npm (TypeScript SDK)
- Python 3 (Claude hook example)

## Start

```powershell
cargo run -p omnitoken-gateway
```

Open `http://127.0.0.1:8080`.

For a Windows launcher:

```powershell
.\scripts\start.ps1
```

Optional configuration:

```powershell
$env:OMNITOKEN_PORT="8080"
$env:OMNITOKEN_OPENAI_BASE_URL="https://api.openai.com"
$env:OPENAI_API_KEY="<configured outside source control>"
$env:OMNITOKEN_API_KEY="<long random local secret>"
```

Do not commit provider credentials.

## API

- `GET /health`
- `POST /v1/optimize`
- `POST /v1/chat/completions` (OpenAI-compatible, verified only against a live provider)
- `GET /api/stats`

## MCP

Run the gateway, then start `adapters/generic-mcp/omnitoken_mcp.py` or install it with the Codex or Claude Code scripts under `adapters/`.

## SDKs

- Rust SDK: `sdks/rust`
- TypeScript SDK: `sdks/typescript`
- Python SDK: `sdks/python`

## Important boundaries

- Token counts from `/v1/optimize` are estimates: approximately characters divided by four.
- Actual usage is recorded only from provider responses that include usage fields.
- Provider pricing and cost values are not yet implemented.
- Streaming proxying is NOT IMPLEMENTED.
- Claude hook payload fields must be validated against the installed host before production use.
- Codex support is a repository skill, not automatic provider interception.
- Antigravity support is NOT VERIFIED.
