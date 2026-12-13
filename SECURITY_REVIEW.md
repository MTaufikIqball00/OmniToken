# OmniToken Security Review

## Resolved findings

### 1. Gateway authentication and cross-origin access

Status: MITIGATED

- Protected provider, optimization, usage, benchmark, and purge routes require `Authorization: Bearer <OMNITOKEN_API_KEY>`.
- The gateway refuses to start protected operations if `OMNITOKEN_API_KEY` is not configured.
- CORS is restricted to dashboard origins on ports 3000.
- Provider credentials remain environment-only.

### 2. Google API key URL exposure

Status: MITIGATED

- Google API key use was moved from the query string to the `x-goog-api-key` header.

## Verification

- Missing API key: HTTP 401
- Wrong API key: HTTP 401
- Public health endpoint: HTTP 200
- Google request without credential: HTTP 503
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
