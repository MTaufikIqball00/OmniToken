import json
import os
import sys
import threading
import unittest
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import omnitoken_mcp


class MockGatewayHandler(BaseHTTPRequestHandler):
    def do_GET(self):
        if self.path == "/api/stats":
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.end_headers()
            self.wfile.write(json.dumps({"providers": [{"provider": "core", "requests": 2}]}).encode())
            return
        self.send_response(404)
        self.end_headers()

    def do_POST(self):
        length = int(self.headers.get("Content-Length", "0"))
        body = json.loads(self.rfile.read(length))
        if self.path == "/v1/optimize":
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.end_headers()
            self.wfile.write(json.dumps({
                "original": body.get("text", ""),
                "optimized": body.get("text", ""),
                "estimated_original_tokens": 2,
                "estimated_optimized_tokens": 2,
                "estimated_savings_percent": 0.0,
                "mode": "test",
            }).encode())
            return
        self.send_response(405)
        self.end_headers()

    def log_message(self, format, *args):
        return


class OmniTokenMcpTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.server = HTTPServer(("127.0.0.1", 0), MockGatewayHandler)
        cls.thread = threading.Thread(target=cls.server.serve_forever, daemon=True)
        cls.thread.start()
        cls.prev_url = os.environ.get("OMNITOKEN_BASE_URL")
        os.environ["OMNITOKEN_BASE_URL"] = f"http://127.0.0.1:{cls.server.server_port}"

    @classmethod
    def tearDownClass(cls):
        if cls.prev_url is None:
            os.environ.pop("OMNITOKEN_BASE_URL", None)
        else:
            os.environ["OMNITOKEN_BASE_URL"] = cls.prev_url
        cls.server.shutdown()
        cls.server.server_close()

    def test_initialize_and_notifications(self):
        resp = omnitoken_mcp.handle({"jsonrpc": "2.0", "id": 1, "method": "initialize"})
        self.assertEqual(resp["id"], 1)
        self.assertEqual(resp["result"]["serverInfo"]["name"], "omnitoken-mcp")
        self.assertIsNone(omnitoken_mcp.handle({"jsonrpc": "2.0", "method": "notifications/initialized"}))
        self.assertIsNone(omnitoken_mcp.handle({"jsonrpc": "2.0", "method": "notifications/cancelled"}))

    def test_get_statistics_uses_get_endpoint(self):
        resp = omnitoken_mcp.handle({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/call",
            "params": {"name": "get_optimization_statistics", "arguments": {}},
        })
        self.assertFalse(resp["result"]["isError"])
        payload = json.loads(resp["result"]["content"][0]["text"])
        self.assertEqual(payload["providers"][0]["requests"], 2)

    def test_estimate_tokens_and_invalid_input(self):
        resp = omnitoken_mcp.handle({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {"name": "estimate_tokens", "arguments": {"text": "12345678"}},
        })
        self.assertFalse(resp["result"]["isError"])
        payload = json.loads(resp["result"]["content"][0]["text"])
        self.assertEqual(payload["estimated_tokens"], 2)

        bad = omnitoken_mcp.handle({
            "jsonrpc": "2.0",
            "id": 4,
            "method": "tools/call",
            "params": {"name": "estimate_tokens", "arguments": {"text": 123}},
        })
        self.assertTrue(bad["result"]["isError"])

    def test_invalid_request_object(self):
        resp = omnitoken_mcp.handle(["not", "a", "dict"])
        self.assertEqual(resp["error"]["code"], -32600)


if __name__ == "__main__":
    unittest.main()
