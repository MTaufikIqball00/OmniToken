# OmniToken launcher

## Start

```powershell
$env:OMNITOKEN_API_KEY="replace-with-a-long-random-local-secret"
.\scripts\start.ps1
```

The launcher checks that `OMNITOKEN_PORT` (default `8080`) and `OMNITOKEN_DASHBOARD_PORT` (default `3000`) are available, starts the Rust gateway and Next.js dashboard, and prints their process IDs.

## Stop

```powershell
.\scripts\stop.ps1
```

`stop.ps1` stops processes listening on `OMNITOKEN_PORT` (default `8080`) and `OMNITOKEN_DASHBOARD_PORT` (default `3000`).

## Troubleshooting

- If port 8080 or 3000 is occupied, stop that service explicitly or set `OMNITOKEN_PORT` / `OMNITOKEN_DASHBOARD_PORT` before starting.
- If `OMNITOKEN_API_KEY` is unset, protected gateway endpoints return HTTP 503.
- Provider credentials are never required for the local `/v1/optimize` endpoint.
- Configure credentials only through environment variables; never place secrets in repository files.
