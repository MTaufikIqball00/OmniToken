# OmniToken Implementation Audit

## Environment inspected

- OS: Windows
- Rust: 1.99.1
- Cargo: 1.99.1
- Node.js: 24.15.0
- npm: 12.0.1
- Python: 3.10.0; Python 3.11.0 launcher entry also available
- Codex CLI: 0.128.0
- Claude Code: 2.1.220
- Antigravity CLI (`agy` / `antigravity`): NOT FOUND
- OpenAI API credential: NOT CONFIGURED
- Anthropic API credential: NOT CONFIGURED
- Docker/podman/psql/redis-cli: NOT FOUND in the inspected PATH

## Implemented

- Rust workspace with `omnitoken-core` and `omnitoken-gateway`
- Character-based estimate mode in the Rust core
- Deduplicate-and-trim optimization
- Critical instruction guard for marker preservation
- Configurable reduction cap
- Axum gateway on `127.0.0.1:8080`
- OpenAI-compatible chat endpoint with no-key and upstream error boundaries
- SQLite usage ledger in `omnitoken.db`
- Static dashboard
- TypeScript SDK build
- Codex repository skill
- Claude Code UserPromptSubmit hook example
- Antigravity limitation documentation
- Generic MCP server with tool discovery and install/uninstall scripts
- Next.js 16 management dashboard shell
- Anthropic Messages API adapter
- Google Gemini generateContent adapter
- OpenAI-compatible streaming passthrough for upstream streaming responses
- Context selection and cost calculation modules

## Verification evidence

- `cargo test --workspace`: 5 core tests passed; gateway unit suite had 0 tests.
- `npm run build` in `sdks/typescript`: passed.
- Rust SDK workspace test: 1 test passed.
- Python SDK mock-server integration test: 1 test passed.
- Next.js 16.5.1 dashboard production build: passed; `/` statically generated.
- MCP `tools/list` protocol check: passed.
- MCP `estimate_tokens` protocol check: passed.
- MCP `analyze_prompt` quality guard check: returned a tool error for a configuration-induced 400, not a provider result.
- Health endpoint: `{"status":"ok","version":"0.1.0"}`
- Static dashboard: HTTP 200.
- Next.js dashboard: HTTP 200.
- Optimization endpoint: 18 estimated input tokens -> 13 estimated optimized tokens, 27.7778% estimated savings for one live test.
- Final live optimization: 13 estimated input tokens -> 9 estimated optimized tokens, 30.7692% estimated savings for one live test.
- SQLite stats after optimization: 1 core request, 18 estimated input tokens, 13 estimated optimized output tokens.
- Live OpenAI, Anthropic, and Google no-credential checks: HTTP 503 with explicit credential status.
- Protected `/v1/optimize` requests: missing key and wrong key return HTTP 401.
- Health endpoint remains public: HTTP 200.
- Google credential is sent via `x-goog-api-key`; it is no longer included in the upstream URL.
- Benchmark endpoint exposes only estimated token reduction and explicitly reports `quality_status: NOT JUDGED`.
- Usage purge endpoint supports the 30-day retention policy.

## Provider and integration status

| Integration | Status |
| --- | --- |
| Codex CLI skill | IMPLEMENTED; automatic request interception NOT VERIFIED |
| Claude Code hook | EXAMPLE IMPLEMENTED; installed host payload and lifecycle behavior NOT VERIFIED |
| Antigravity/agy | NOT IMPLEMENTED / NOT VERIFIED |
| OpenAI | Protocol adapter IMPLEMENTED; live provider test NOT EXECUTED because no key was configured |
| Anthropic | Protocol adapter IMPLEMENTED; live provider test NOT EXECUTED because no key was configured |
| Google Gemini | Protocol adapter IMPLEMENTED; live provider test NOT EXECUTED because no key was configured |
| MCP server | IMPLEMENTED and locally protocol-tested; host registration NOT VERIFIED |

## Not implemented

- Provider pricing and reproducible cost accounting
- Real quality benchmark suite
- Credential vault and dashboard credential management
- Advanced semantic compression, embedding retrieval, and conversation memory
- Benchmark artifacts and baseline/optimized quality comparisons

## Known limitations

No tokenizer is used; estimates are character-count approximations and must not be reported as actual provider usage.
No live provider test was possible. No cost, quality, or actual token-saving claim can be made from this environment.
