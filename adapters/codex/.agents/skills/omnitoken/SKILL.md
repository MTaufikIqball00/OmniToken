---
name: omnitoken
description: Use OmniToken optimization for reusable context and prompt analysis. Invoke when the user asks to reduce tokens or inspect a prompt.
---

# OmniToken

Use the local gateway at `http://127.0.0.1:8080/v1/optimize`.

Send a POST request containing a JSON object with `text` and optional `policy`.
Do not claim actual provider savings. Provider usage is returned only after a real provider response.
Do not expose credentials.
