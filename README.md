# OmniToken

OmniToken is an evidence-based token optimization gateway. It provides a Rust core, Axum gateway, SQLite usage ledger, Next.js and static dashboards, Rust/TypeScript/Python SDKs, generic MCP server, Codex skill, Claude Code hook example, and an explicitly limited Antigravity status.

## Requirements

- Rust/Cargo (1.82+)
- Node.js/npm (TypeScript SDK and Next.js dashboard)
- Python 3.10+ (Python SDK, MCP server, and Claude hook example)

## Start

```powershell
$env:OMNITOKEN_API_KEY="<long random local secret>"
cargo run -p omnitoken-gateway
```

Open `http://127.0.0.1:8080`.

For the Windows launcher (gateway + Next.js dashboard):

```powershell
.\scripts\start.ps1
```

Stop both services:

```powershell
.\scripts\stop.ps1
```

## Configuration

See `.env.example` for all supported variables:

```powershell
$env:OMNITOKEN_PORT="8080"
$env:OMNITOKEN_DASHBOARD_PORT="3000"
$env:OMNITOKEN_DB_PATH="omnitoken.db"
$env:OMNITOKEN_API_KEY="<long random local secret>"
$env:OMNITOKEN_OPENAI_BASE_URL="https://api.openai.com"
$env:OMNITOKEN_ANTHROPIC_BASE_URL="https://api.anthropic.com"
$env:OMNITOKEN_GOOGLE_BASE_URL="https://generativelanguage.googleapis.com"
$env:OPENAI_API_KEY="<configured outside source control>"
```

Do not commit provider credentials or local `.db` / `.env` files.

## API

- `GET /health` (public)
- `POST /v1/optimize`
- `POST /v1/chat/completions` (OpenAI-compatible, supports streaming passthrough)
- `POST /v1/messages` (Anthropic-compatible, supports streaming passthrough)
- `POST /v1beta/generate` (Google Gemini `generateContent` proxy)
- `GET /api/stats`
- `GET /api/pricing`
- `POST /api/benchmark`
- `POST /api/usage/purge`

All endpoints except `GET /health` require `Authorization: Bearer <OMNITOKEN_API_KEY>`.

## MCP

Run the gateway, then start `adapters/generic-mcp/omnitoken_mcp.py` or install it with the Codex or Claude Code scripts under `adapters/`.

## SDKs

- Rust SDK: `sdks/rust`
- TypeScript SDK: `sdks/typescript`
- Python SDK: `sdks/python`

## Important boundaries

- Token counts from `/v1/optimize` are estimates: approximately characters divided by four.
- Actual usage is recorded only from provider responses that include usage fields.
- Provider pricing is only reported when explicitly supplied via `OMNITOKEN_PRICING_JSON`.
- Claude hook payload fields must be validated against the installed host before production use.
- Codex support is a repository skill, not automatic provider interception.
- Antigravity support is NOT VERIFIED.
