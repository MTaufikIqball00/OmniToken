import assert from "node:assert/strict";
import http from "node:http";
import test from "node:test";
import { OmniTokenClient, OmniTokenError } from "../dist/index.js";

function startMockServer() {
  return new Promise((resolve) => {
    const server = http.createServer((req, res) => {
      if (req.method === "GET" && req.url === "/health") {
        res.writeHead(200, { "content-type": "application/json" });
        res.end(JSON.stringify({ status: "ok", version: "test" }));
        return;
      }
      if (req.headers.authorization !== "Bearer secret") {
        res.writeHead(401, { "content-type": "application/json" });
        res.end(JSON.stringify({ error: "invalid API key" }));
        return;
      }
      let raw = "";
      req.on("data", (chunk) => (raw += chunk));
      req.on("end", () => {
        const body = raw ? JSON.parse(raw) : {};
        res.writeHead(200, { "content-type": "application/json" });
        if (req.url === "/v1/optimize") {
          res.end(JSON.stringify({
            original: body.text,
            optimized: "Hello.",
            estimated_original_tokens: 4,
            estimated_optimized_tokens: 2,
            estimated_savings_percent: 50,
            mode: body.policy.max_reduction_percent === 60 && body.policy.enabled ? "merged" : "bad",
          }));
        } else if (req.url === "/api/stats") {
          res.end(JSON.stringify({ providers: [{ provider: "core", requests: 1, actual_input_tokens: 0, actual_output_tokens: 0, estimated_input_tokens: 4, estimated_output_tokens: 2 }] }));
        } else if (req.url === "/api/pricing") {
          res.end(JSON.stringify({ status: "not_configured", pricing: [] }));
        } else if (req.url === "/api/benchmark") {
          res.end(JSON.stringify({ name: body.name, baseline_estimated_tokens: 4, optimized_estimated_tokens: 2, estimated_reduction_percent: 50, quality_status: "NOT JUDGED" }));
        } else if (req.url === "/api/usage/purge") {
          res.end(JSON.stringify({ deleted_rows: 0, retention_days: 30 }));
        } else {
          res.writeHead(404);
          res.end();
        }
      });
    });
    server.listen(0, "127.0.0.1", () => {
      const addr = server.address();
      resolve({ server, url: `http://127.0.0.1:${addr.port}` });
    });
  });
}

test("OmniTokenClient trims baseUrl, merges partial policy, and calls all endpoints", async () => {
  const { server, url } = await startMockServer();
  try {
    const client = new OmniTokenClient(`${url}///`, "secret");
    const health = await client.health();
    assert.equal(health.status, "ok");

    const opt = await client.optimize("Hello. Hello.", { max_reduction_percent: 60 });
    assert.equal(opt.optimized, "Hello.");
    assert.equal(opt.mode, "merged");

    const stats = await client.stats();
    assert.equal(stats.providers[0].requests, 1);

    const pricing = await client.pricing();
    assert.equal(pricing.status, "not_configured");

    const bench = await client.benchmark("b", "Hello. Hello.", "Hello.");
    assert.equal(bench.quality_status, "NOT JUDGED");

    const purge = await client.purgeUsage();
    assert.equal(purge.retention_days, 30);

    const unauth = new OmniTokenClient(url, "wrong");
    await assert.rejects(() => unauth.stats(), (err) => err instanceof OmniTokenError && err.status === 401);
  } finally {
    server.close();
  }
});
