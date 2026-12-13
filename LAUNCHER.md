# OmniToken launcher

## Start

```powershell
.\scripts\start.ps1
```

The launcher validates that ports 8080 and 3000 are available. It starts the Rust gateway and Next.js dashboard and reports process IDs.

## Stop

```powershell
.\scripts\stop.ps1
```

## Troubleshooting

- If port 8080 or 3000 is occupied, stop that service explicitly or set `OMNITOKEN_PORT` / `OMNITOKEN_DASHBOARD_PORT` before starting.
- Provider credentials are never required for the local optimization endpoint.
- Configure credentials only through environment variables; never place secrets in repository files.
