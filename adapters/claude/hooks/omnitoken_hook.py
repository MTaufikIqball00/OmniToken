#!/usr/bin/env python3
import json
import os
import sys
import urllib.error
import urllib.request


def gateway_url():
    base = os.environ.get("OMNITOKEN_BASE_URL", "").strip()
    if base:
        return base.rstrip("/")
    port = os.environ.get("OMNITOKEN_PORT", "8080").strip() or "8080"
    return f"http://127.0.0.1:{port}"


def main():
    raw = sys.stdin.read()
    if not raw.strip():
        print(json.dumps({"continue": True}))
        return
    try:
        payload = json.loads(raw)
    except json.JSONDecodeError as exc:
        print(json.dumps({"continue": True, "systemMessage": f"OmniToken invalid hook input: {exc}"}))
        return

    if not isinstance(payload, dict):
        print(json.dumps({"continue": True}))
        return

    prompt = payload.get("prompt", "")
    if not isinstance(prompt, str) or not prompt.strip():
        print(json.dumps({"continue": True}))
        return

    body = json.dumps({
        "text": prompt,
        "policy": {
            "enabled": True,
            "max_reduction_percent": 40,
            "preserve_critical_instructions": True,
        },
    }).encode("utf-8")

    headers = {"Content-Type": "application/json"}
    api_key = os.environ.get("OMNITOKEN_API_KEY", "").strip()
    if api_key:
        headers["Authorization"] = f"Bearer {api_key}"

    request = urllib.request.Request(
        f"{gateway_url()}/v1/optimize",
        data=body,
        headers=headers,
        method="POST",
    )
    try:
        with urllib.request.urlopen(request, timeout=8) as response:
            result = json.load(response)
        optimized = result.get("optimized", prompt) if isinstance(result, dict) else prompt
        print(json.dumps({"continue": True, "userPrompt": optimized}))
    except (urllib.error.URLError, TimeoutError, ValueError) as exc:
        print(json.dumps({"continue": True, "systemMessage": f"OmniToken unavailable: {exc}"}))


if __name__ == "__main__":
    main()
