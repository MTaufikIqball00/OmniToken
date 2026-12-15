import json
import urllib.error
import urllib.request


DEFAULT_POLICY = {
    "enabled": True,
    "max_reduction_percent": 40,
    "preserve_critical_instructions": True,
}


class OmniTokenError(RuntimeError):
    def __init__(self, status_code, message):
        super().__init__(f"OmniToken request failed ({status_code}): {message}")
        self.status_code = status_code
        self.message = message


class OmniTokenClient:
    def __init__(self, base_url="http://127.0.0.1:8080", api_key=None, timeout=10):
        self.base_url = base_url.rstrip("/")
        self.api_key = api_key
        self.timeout = timeout

    def _request(self, method, path, payload=None, auth=True):
        headers = {}
        data = None
        if payload is not None:
            headers["Content-Type"] = "application/json"
            data = json.dumps(payload).encode("utf-8")
        if auth and self.api_key:
            headers["Authorization"] = f"Bearer {self.api_key}"
        request = urllib.request.Request(
            self.base_url + path,
            data=data,
            headers=headers,
            method=method,
        )
        try:
            with urllib.request.urlopen(request, timeout=self.timeout) as response:
                return json.load(response)
        except urllib.error.HTTPError as exc:
            body = exc.read().decode("utf-8", errors="replace").strip()
            raise OmniTokenError(exc.code, body or exc.reason) from exc

    def health(self):
        return self._request("GET", "/health", auth=False)

    def optimize(self, text, policy=None):
        merged_policy = {**DEFAULT_POLICY, **(policy or {})}
        return self._request(
            "POST",
            "/v1/optimize",
            {"text": text, "policy": merged_policy},
        )

    def stats(self):
        return self._request("GET", "/api/stats")

    def pricing(self):
        return self._request("GET", "/api/pricing")

    def benchmark(self, name, original, optimized):
        return self._request(
            "POST",
            "/api/benchmark",
            {"name": name, "original": original, "optimized": optimized},
        )

    def purge_usage(self):
        return self._request("POST", "/api/usage/purge")
