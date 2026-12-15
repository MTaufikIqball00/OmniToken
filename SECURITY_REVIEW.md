# OmniToken Security Review

## Resolved findings

### 1. Gateway authentication and cross-origin access

Status: MITIGATED

- Protected provider, optimization, usage, benchmark, and purge routes require `Authorization: Bearer <OMNITOKEN_API_KEY>`.
- Bearer token validation uses constant-time byte comparison and rejects empty or whitespace-only `OMNITOKEN_API_KEY` values with HTTP 503.
- CORS is restricted to the configured dashboard loopback origins (`OMNITOKEN_DASHBOARD_PORT`, default `3000`) plus optional `OMNITOKEN_CORS_ORIGINS`.
- Provider credentials remain environment-only and empty provider keys are rejected with HTTP 503.

### 2. Google API key URL exposure and model path validation

Status: MITIGATED

- Google API key use is sent via the `x-goog-api-key` header instead of URL query strings.
- Gemini `model` identifiers are validated against `[a-zA-Z0-9._-]` (no `..`, `/`, or `?`) before constructing the upstream URL path to prevent path traversal or query injection.

### 3. Repository hygiene and structured error handling

Status: MITIGATED

- Local SQLite databases (`*.db`), Python bytecode (`__pycache__/`), `.env` files, and build outputs (`dist/`) are ignored and untracked from git.
- Gateway handlers return structured JSON error responses (`{"error": "..."}`) consistently and avoid panicking on upstream header values.

## Verification

- Missing, empty, or wrong API key: HTTP 503 / HTTP 401 with JSON error payload
- Public health endpoint: HTTP 200
- Invalid Gemini model path (`../../evil?key=x`): HTTP 400
- Benchmark quality status: `NOT JUDGED`
- Usage purge: 30-day retention parameter

## Remaining production work

The implementation does not claim:

- Credential vault integration
- RBAC/tenant isolation
- Live provider verification
- Host-level Codex/Claude verification
- Deployment security testing
- A production anti-abuse or distributed rate-limit implementation
