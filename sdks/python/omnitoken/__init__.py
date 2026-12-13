import json
import urllib.request


class OmniTokenClient:
    def __init__(self, base_url="http://127.0.0.1:8080", api_key=None):
        self.base_url = base_url.rstrip("/")
        self.api_key = api_key

    def _post(self, path, payload):
        request = urllib.request.Request(
            self.base_url + path,
            data=json.dumps(payload).encode("utf-8"),
            headers={
                "Content-Type": "application/json",
                **({"Authorization": f"Bearer {self.api_key}"} if self.api_key else {}),
            },
        )
        with urllib.request.urlopen(request, timeout=10) as response:
            return json.load(response)

    def health(self):
        with urllib.request.urlopen(self.base_url + "/health", timeout=10) as response:
            return json.load(response)

    def optimize(self, text):
        return self._post("/v1/optimize", {
            "text": text,
            "policy": {
                "enabled": True,
                "max_reduction_percent": 40,
                "preserve_critical_instructions": True,
            },
        })
