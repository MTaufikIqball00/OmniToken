# Changelog

All notable changes to OmniToken are documented in this file.

## [0.1.0] - 2026-12-15

### Fixed
- **Core (`omnitoken-core`)**:
  - Preserved line structure, URLs, decimals, and file paths in `optimize_text` instead of splitting on every `.`.
  - Handled empty and whitespace-only inputs without triggering `ReductionLimit`.
  - Switched `OptimizeResult::mode` and `UsageReport` string fields to owned `String` for JSON deserialization round-trips.
  - Added `#[serde(default)]` and `Policy::validate()` bounds checking (`0..=100`).
  - Used word-boundary matching in `quality_guard` and punctuation/Unicode normalization in `select_context`.
  - Clamped `cached_tokens <= input_tokens` and sanitized negative/non-finite rates in `calculate_cost`.
- **Gateway (`omnitoken-gateway`)**:
  - Rejected empty `OMNITOKEN_API_KEY` values and switched bearer token checks to constant-time comparison.
  - Validated Gemini `model` identifiers against `[a-zA-Z0-9._-]` to prevent URL path traversal and preserved sibling fields on Gemini part objects.
  - Added non-destructive optimization fallback, multimodal text handling, streaming passthrough for Anthropic, full usage/cache/reasoning tracking, configurable SQLite path with WAL mode, request timeouts, dynamic CORS origins, `RUST_LOG` filtering, structured JSON errors, and graceful shutdown.
- **MCP Server, Claude Hook & PowerShell Scripts**:
  - Fixed `get_optimization_statistics` in `omnitoken_mcp.py` to use `GET /api/stats` instead of `POST`.
  - Added `OMNITOKEN_BASE_URL`/`OMNITOKEN_PORT` env support and safe JSON-RPC 2.0 notification handling.
  - Fixed `scripts/stop.ps1` to use `OwningProcess` instead of nonexistent `OwnPid` and respect configured env ports.
- **SDKs & Dashboards**:
  - Trimmed trailing slashes on `baseUrl`, merged partial `Policy` objects with defaults, added timeouts, structured error classes, and full endpoint coverage across Rust, Python, and TypeScript SDKs.
  - Decoupled `/health` from `/api/stats` error handling in the Next.js dashboard and added API key authentication support to `dashboard/index.html`.

### Added
- Automated GitHub Actions CI workflow (`.github/workflows/ci.yml`).
- Comprehensive unit and integration test suites across Rust, Python, MCP, Claude hook, and TypeScript SDK.
