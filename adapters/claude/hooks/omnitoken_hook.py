#!/usr/bin/env python3
import json
import sys
import urllib.request
import os

payload = json.load(sys.stdin)
prompt = payload.get("prompt", "")
if not prompt:
    print(json.dumps({"continue": True}))
    raise SystemExit

body = json.dumps({
    "text": prompt,
    "policy": {
        "enabled": True,
        "max_reduction_percent": 40,
        "preserve_critical_instructions": True
    }
}).encode()

request = urllib.request.Request(
    "http://127.0.0.1:8080/v1/optimize",
    data=body,
    headers={
        "Content-Type": "application/json",
        **({"Authorization": "Bearer " + os.environ["OMNITOKEN_API_KEY"]}
           if os.environ.get("OMNITOKEN_API_KEY") else {}),
    },
)
try:
    with urllib.request.urlopen(request, timeout=8) as response:
        result = json.load(response)
    print(json.dumps({"continue": True, "userPrompt": result["optimized"]}))
except Exception as exc:
    print(json.dumps({"continue": True, "systemMessage": f"OmniToken unavailable: {exc}"}))
