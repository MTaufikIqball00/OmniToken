import json
import threading
import unittest
from http.server import BaseHTTPRequestHandler, HTTPServer

from omnitoken import OmniTokenClient


class Handler(BaseHTTPRequestHandler):
    def do_GET(self):
        if self.path == "/health":
            body = {"status": "ok", "version": "test"}
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.end_headers()
            self.wfile.write(json.dumps(body).encode())

    def do_POST(self):
        length = int(self.headers.get("Content-Length", "0"))
        json.loads(self.rfile.read(length))
        body = {
            "original": "Hello. Hello.",
            "optimized": "Hello.",
            "estimated_original_tokens": 4,
            "estimated_optimized_tokens": 2,
            "estimated_savings_percent": 50.0,
            "mode": "test",
        }
        self.send_response(200)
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

    def test_health_and_optimize(self):
        client = OmniTokenClient(self.url)
        self.assertEqual(client.health()["status"], "ok")
        result = client.optimize("Hello. Hello.")
        self.assertEqual(result["optimized"], "Hello.")


if __name__ == "__main__":
    unittest.main()
