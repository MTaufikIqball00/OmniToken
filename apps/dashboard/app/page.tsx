"use client";

import { useEffect, useState } from "react";

type Stats = {
  providers?: Array<{
    provider: string;
    requests: number;
    actual_input_tokens: number;
    actual_output_tokens: number;
    estimated_input_tokens: number;
    estimated_output_tokens: number;
  }>;
};

export default function Home() {
  const [stats, setStats] = useState<Stats>({});
  const [health, setHealth] = useState("Loading");
  const [text, setText] = useState("");
  const [result, setResult] = useState("");
  const [apiKey, setApiKey] = useState("");

  function authHeaders(): HeadersInit {
    return apiKey
      ? { "content-type": "application/json", authorization: `Bearer ${apiKey}` }
      : { "content-type": "application/json" };
  }

  async function refresh() {
    try {
      const healthResponse = await fetch("http://127.0.0.1:8080/health");
      const healthJson = await healthResponse.json();
      setHealth(healthJson.status);
      setStats(await fetch("http://127.0.0.1:8080/api/stats", {
        headers: apiKey ? { authorization: `Bearer ${apiKey}` } : {},
      }).then((response) => response.json()));
    } catch {
      setHealth("gateway unavailable");
    }
  }

  useEffect(() => {
    refresh();
  }, []);

  async function optimize() {
    const response = await fetch("http://127.0.0.1:8080/v1/optimize", {
      method: "POST",
      headers: authHeaders(),
      body: JSON.stringify({ text }),
    });
    setResult(JSON.stringify(await response.json(), null, 2));
    refresh();
  }

  const providers = stats.providers ?? [];

  return (
    <main>
      <header>
        <div>
          <p className="eyebrow">OmniToken</p>
          <h1>Optimization overview</h1>
        </div>
        <span className={health === "ok" ? "status active" : "status"}>{health}</span>
      </header>

      <section className="grid">
        <article><span>Providers</span><strong>{providers.length}</strong></article>
        <article><span>Requests</span><strong>{providers.reduce((sum, item) => sum + item.requests, 0)}</strong></article>
        <article><span>Estimated input</span><strong>{providers.reduce((sum, item) => sum + item.estimated_input_tokens, 0)}</strong></article>
        <article><span>Actual input</span><strong>{providers.reduce((sum, item) => sum + item.actual_input_tokens, 0)}</strong></article>
      </section>

      <section className="panel">
        <h2>Optimization console</h2>
        <input
          type="password"
          value={apiKey}
          onChange={(event) => setApiKey(event.target.value)}
          placeholder="OmniToken API key"
        />
        <textarea value={text} onChange={(event) => setText(event.target.value)} placeholder="Paste prompt or context" />
        <button onClick={optimize} disabled={!text.trim()}>Optimize</button>
        {result && <pre>{result}</pre>}
      </section>

      <section className="panel">
        <h2>Provider usage</h2>
        {providers.length === 0 ? (
          <p className="muted">No usage recorded yet.</p>
        ) : (
          <table>
            <thead><tr><th>Provider</th><th>Requests</th><th>Actual in</th><th>Actual out</th></tr></thead>
            <tbody>
              {providers.map((provider) => (
                <tr key={provider.provider}>
                  <td>{provider.provider}</td><td>{provider.requests}</td>
                  <td>{provider.actual_input_tokens}</td><td>{provider.actual_output_tokens}</td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </section>
    </main>
  );
}
