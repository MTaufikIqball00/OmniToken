import json
import sys
import threading
import unittest
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from omnitoken import OmniTokenClient, OmniTokenError


class Handler(BaseHTTPRequestHandler):
    def _check_auth(self):
        if self.headers.get("Authorization") != "Bearer test-secret":
            self.send_response(401)
            self.send_header("Content-Type", "application/json")
            self.end_headers()
            self.wfile.write(json.dumps({"error": "invalid API key"}).encode())
            return False
        return True

    def do_GET(self):
        if self.path == "/health":
            self._send_json(200, {"status": "ok", "version": "test"})
            return
        if not self._check_auth():
            return
        if self.path == "/api/stats":
            self._send_json(200, {"providers": [{"provider": "core", "requests": 1}]})
        elif self.path == "/api/pricing":
            self._send_json(200, {"status": "not_configured", "pricing": []})
        else:
            self._send_json(404, {"error": "not found"})

    def do_POST(self):
        if not self._check_auth():
            return
        length = int(self.headers.get("Content-Length", "0"))
        payload = json.loads(self.rfile.read(length)) if length else {}
        if self.path == "/v1/optimize":
            self._send_json(200, {
                "original": payload["text"],
                "optimized": "Hello.",
                "estimated_original_tokens": 4,
                "estimated_optimized_tokens": 2,
                "estimated_savings_percent": 50.0,
                "mode": "test",
                "received_policy": payload["policy"],
            })
        elif self.path == "/api/benchmark":
            self._send_json(200, {
                "name": payload["name"],
                "quality_status": "NOT JUDGED",
            })
        elif self.path == "/api/usage/purge":
            self._send_json(200, {"deleted_rows": 0, "retention_days": 30})
        else:
            self._send_json(404, {"error": "not found"})

    def _send_json(self, status, body):
        self.send_response(status)
        self.send_header("Content-Type", "application/json")
        self.end_headers()
        self.wfile.write(json.dumps(body).encode())

    def log_message(self, format, *args):
        return


class OmniTokenSdkTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.server = HTTPServer(("127.0.0.1", 0), Handler)
        cls.thread = threading.Thread(target=cls.server.serve_forever, daemon=True)
        cls.thread.start()
        cls.url = f"http://127.0.0.1:{cls.server.server_port}"

    @classmethod
    def tearDownClass(cls):
        cls.server.shutdown()
        cls.server.server_close()

    def test_health_and_optimize_with_partial_policy(self):
        client = OmniTokenClient(self.url + "/", api_key="test-secret")
        self.assertEqual(client.health()["status"], "ok")
        result = client.optimize("Hello. Hello.", policy={"max_reduction_percent": 60})
        self.assertEqual(result["optimized"], "Hello.")
        self.assertEqual(result["received_policy"]["max_reduction_percent"], 60)
        self.assertTrue(result["received_policy"]["enabled"])

    def test_stats_pricing_benchmark_and_purge(self):
        client = OmniTokenClient(self.url, api_key="test-secret")
        self.assertEqual(client.stats()["providers"][0]["requests"], 1)
        self.assertEqual(client.pricing()["status"], "not_configured")
        self.assertEqual(client.benchmark("b1", "a. a.", "a.")["quality_status"], "NOT JUDGED")
        self.assertEqual(client.purge_usage()["retention_days"], 30)

    def test_raises_omnitoken_error_on_unauthorized(self):
        client = OmniTokenClient(self.url, api_key="wrong")
        with self.assertRaises(OmniTokenError) as ctx:
            client.stats()
        self.assertEqual(ctx.exception.status_code, 401)


if __name__ == "__main__":
    unittest.main()
