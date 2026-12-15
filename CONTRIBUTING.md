# Contributing to OmniToken

Thank you for contributing to OmniToken!

## Local Verification

Before opening a pull request, run the full verification suite:

### Rust Workspace
```powershell
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

### Python SDK, MCP Server & Claude Hook
```powershell
python -m unittest discover -s sdks/python/tests -v
python -m unittest discover -s adapters/generic-mcp -p "test_*.py" -v
python -m unittest discover -s adapters/claude/hooks -p "test_*.py" -v
```

### TypeScript SDK
```powershell
cd sdks/typescript
npm ci
npm test
```

### Next.js Dashboard
```powershell
cd apps/dashboard
npm ci
npx tsc --noEmit
npm run build
```

## Security & Hygiene Rules
- Never commit `.env` files, API keys, provider credentials, or local SQLite databases (`*.db`).
- Keep commits atomic and descriptive using conventional prefixes (`fix:`, `feat:`, `test:`, `docs:`, `ci:`, `chore:`).
