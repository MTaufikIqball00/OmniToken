#!/usr/bin/env python3
import json
import sys
import urllib.request
import os


def gateway_url():
    base = os.environ.get("OMNITOKEN_BASE_URL", "").strip()
    if base:
        return base.rstrip("/")
    port = os.environ.get("OMNITOKEN_PORT", "8080").strip() or "8080"
    return f"http://127.0.0.1:{port}"


def _headers(with_json=False):
    headers = {}
    if with_json:
        headers["Content-Type"] = "application/json"
    api_key = os.environ.get("OMNITOKEN_API_KEY", "").strip()
    if api_key:
        headers["Authorization"] = f"Bearer {api_key}"
    return headers


def get(path):
    request = urllib.request.Request(
        gateway_url() + path,
        headers=_headers(with_json=False),
        method="GET",
    )
    with urllib.request.urlopen(request, timeout=10) as response:
        return json.load(response)


def post(path, payload):
    request = urllib.request.Request(
        gateway_url() + path,
        data=json.dumps(payload).encode("utf-8"),
        headers=_headers(with_json=True),
        method="POST",
    )
    with urllib.request.urlopen(request, timeout=10) as response:
        return json.load(response)


TOOLS = [
    {
        "name": "analyze_prompt",
        "description": "Estimate tokens and apply OmniToken optimization to prompt text.",
        "inputSchema": {
            "type": "object",
            "properties": {"text": {"type": "string"}},
            "required": ["text"],
        },
    },
    {
        "name": "estimate_tokens",
        "description": "Estimate tokens using OmniToken's documented character approximation.",
        "inputSchema": {
            "type": "object",
            "properties": {"text": {"type": "string"}},
            "required": ["text"],
        },
    },
    {
        "name": "compress_context",
        "description": "Apply conservative deduplication and trimming to context.",
        "inputSchema": {
            "type": "object",
            "properties": {"text": {"type": "string"}},
            "required": ["text"],
        },
    },
    {
        "name": "get_optimization_statistics",
        "description": "Read locally recorded OmniToken usage statistics.",
        "inputSchema": {"type": "object", "properties": {}},
    },
]


def tool_result(payload):
    return {"content": [{"type": "text", "text": json.dumps(payload)}], "isError": False}


def handle(request):
    if not isinstance(request, dict):
        return {
            "jsonrpc": "2.0",
            "id": None,
            "error": {"code": -32600, "message": "Invalid Request"},
        }
    method = request.get("method")
    params = request.get("params") or {}
    has_id = "id" in request
    request_id = request.get("id")

    if not isinstance(method, str) or not method:
        if not has_id:
            return None
        return {
            "jsonrpc": "2.0",
            "id": request_id,
            "error": {"code": -32600, "message": "Invalid Request: missing method"},
        }

    if method == "initialize":
        result = {
            "protocolVersion": "2025-06-18",
            "capabilities": {"tools": {"listChanged": False}},
            "serverInfo": {"name": "omnitoken-mcp", "version": "0.1.0"},
        }
    elif method.startswith("notifications/"):
        return None
    elif method == "tools/list":
        result = {"tools": TOOLS}
    elif method == "tools/call":
        if not isinstance(params, dict):
            return {
                "jsonrpc": "2.0",
                "id": request_id,
                "error": {"code": -32602, "message": "Invalid params"},
            }
        name = params.get("name")
        arguments = params.get("arguments") or {}
        if not isinstance(arguments, dict):
            arguments = {}
        try:
            if name in {"analyze_prompt", "compress_context"}:
                text = arguments.get("text", "")
                if not isinstance(text, str):
                    raise ValueError("'text' argument must be a string")
                result = tool_result(post("/v1/optimize", {"text": text}))
            elif name == "estimate_tokens":
                text = arguments.get("text", "")
                if not isinstance(text, str):
                    raise ValueError("'text' argument must be a string")
                result = tool_result({
                    "estimated_tokens": (len(text) + 3) // 4,
                    "source": "estimate",
                    "method": "characters_div_4",
                })
            elif name == "get_optimization_statistics":
                result = tool_result(get("/api/stats"))
            else:
                result = {"content": [{"type": "text", "text": "Unknown tool"}], "isError": True}
        except Exception as exc:
            result = {"content": [{"type": "text", "text": str(exc)}], "isError": True}
    elif method == "ping":
        result = {}
    else:
        if not has_id:
            return None
        return {"jsonrpc": "2.0", "id": request_id, "error": {"code": -32601, "message": "Method not found"}}

    if not has_id:
        return None
    return {"jsonrpc": "2.0", "id": request_id, "result": result}


def main():
    for line in sys.stdin:
        line = line.strip()
        if not line:
            continue
        try:
            request = json.loads(line)
            response = handle(request)
            if response is not None:
                sys.stdout.write(json.dumps(response) + "\n")
                sys.stdout.flush()
        except Exception as exc:
            sys.stdout.write(json.dumps({
                "jsonrpc": "2.0",
                "id": None,
                "error": {"code": -32700, "message": str(exc)},
            }) + "\n")
            sys.stdout.flush()


if __name__ == "__main__":
    main()
