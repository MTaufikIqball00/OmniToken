import json
import os
import subprocess
import sys
import threading
import unittest
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path

HOOK_PATH = Path(__file__).resolve().parent / "omnitoken_hook.py"


class MockOptimizeHandler(BaseHTTPRequestHandler):
    def do_POST(self):
        length = int(self.headers.get("Content-Length", "0"))
        body = json.loads(self.rfile.read(length))
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.end_headers()
        self.wfile.write(json.dumps({"optimized": body["text"].strip() + " [opt]"}).encode())

    def log_message(self, format, *args):
        return


class ClaudeHookTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.server = HTTPServer(("127.0.0.1", 0), MockOptimizeHandler)
        cls.thread = threading.Thread(target=cls.server.serve_forever, daemon=True)
        cls.thread.start()
        cls.url = f"http://127.0.0.1:{cls.server.server_port}"

    @classmethod
    def tearDownClass(cls):
        cls.server.shutdown()
        cls.server.server_close()

    def _run_hook(self, stdin_text):
        env = {**os.environ, "OMNITOKEN_BASE_URL": self.url}
        proc = subprocess.run(
            [sys.executable, str(HOOK_PATH)],
            input=stdin_text,
            text=True,
            capture_output=True,
            env=env,
            check=True,
        )
        return json.loads(proc.stdout)

    def test_handles_empty_and_malformed_stdin(self):
        self.assertEqual(self._run_hook(""), {"continue": True})
        malformed = self._run_hook("{not-json")
        self.assertTrue(malformed["continue"])
        self.assertIn("invalid hook input", malformed["systemMessage"])

    def test_optimizes_valid_prompt(self):
        out = self._run_hook(json.dumps({"prompt": "Hello world"}))
        self.assertTrue(out["continue"])
        self.assertEqual(out["userPrompt"], "Hello world [opt]")


if __name__ == "__main__":
    unittest.main()
