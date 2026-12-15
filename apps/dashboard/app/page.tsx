"use client";

import { useCallback, useEffect, useState } from "react";

type ProviderUsage = {
  provider: string;
  requests: number;
  actual_input_tokens: number;
  actual_output_tokens: number;
  estimated_input_tokens: number;
  estimated_output_tokens: number;
};

type Stats = {
  providers?: ProviderUsage[];
};

const GATEWAY_URL = (process.env.NEXT_PUBLIC_OMNITOKEN_URL ?? "http://127.0.0.1:8080").replace(/\/+$/, "");

async function readErrorMessage(response: Response): Promise<string> {
  const raw = await response.text();
  try {
    const parsed = JSON.parse(raw) as { error?: string };
    if (parsed.error) return parsed.error;
  } catch {
    // fall back to plain text body
  }
  return raw || `HTTP ${response.status}`;
}

export default function Home() {
  const [stats, setStats] = useState<Stats>({});
  const [health, setHealth] = useState("Loading");
  const [text, setText] = useState("");
  const [result, setResult] = useState("");
  const [error, setError] = useState("");
  const [apiKey, setApiKey] = useState("");
  const [loading, setLoading] = useState(false);

  const authHeaders = useCallback((): HeadersInit => {
    const trimmed = apiKey.trim();
    return trimmed
      ? { "content-type": "application/json", authorization: `Bearer ${trimmed}` }
      : { "content-type": "application/json" };
  }, [apiKey]);

  const refresh = useCallback(async () => {
    setError("");
    try {
      const healthResponse = await fetch(`${GATEWAY_URL}/health`);
      if (!healthResponse.ok) {
        setHealth(`error (${healthResponse.status})`);
        return;
      }
      const healthJson = (await healthResponse.json()) as { status?: string };
      setHealth(healthJson.status ?? "unknown");
    } catch {
      setHealth("gateway unavailable");
      return;
    }

    const trimmedKey = apiKey.trim();
    if (!trimmedKey) {
      setStats({});
      return;
    }

    try {
      const statsResponse = await fetch(`${GATEWAY_URL}/api/stats`, {
        headers: { authorization: `Bearer ${trimmedKey}` },
      });
      if (!statsResponse.ok) {
        setError(`Stats request failed (${statsResponse.status}): ${await readErrorMessage(statsResponse)}`);
        return;
      }
      setStats((await statsResponse.json()) as Stats);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to load stats");
    }
  }, [apiKey]);

  useEffect(() => {
    refresh();
  }, [refresh]);

  async function optimize() {
    setLoading(true);
    setError("");
    try {
      const response = await fetch(`${GATEWAY_URL}/v1/optimize`, {
        method: "POST",
        headers: authHeaders(),
        body: JSON.stringify({ text }),
      });
      if (!response.ok) {
        setError(`Optimize failed (${response.status}): ${await readErrorMessage(response)}`);
        return;
      }
      setResult(JSON.stringify(await response.json(), null, 2));
      await refresh();
    } catch (err) {
      setError(err instanceof Error ? err.message : "Optimization request failed");
    } finally {
      setLoading(false);
    }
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

      {error && (
        <div className="error-banner" role="alert">
          {error}
        </div>
      )}

      <section className="grid">
        <article><span>Providers</span><strong>{providers.length}</strong></article>
        <article><span>Requests</span><strong>{providers.reduce((sum, item) => sum + item.requests, 0)}</strong></article>
        <article><span>Estimated input</span><strong>{providers.reduce((sum, item) => sum + item.estimated_input_tokens, 0)}</strong></article>
        <article><span>Actual input</span><strong>{providers.reduce((sum, item) => sum + item.actual_input_tokens, 0)}</strong></article>
      </section>

      <section className="panel">
        <h2>Optimization console</h2>
        <label className="field-label" htmlFor="api-key-input">OmniToken API key</label>
        <input
          id="api-key-input"
          type="password"
          value={apiKey}
          onChange={(event) => setApiKey(event.target.value)}
          placeholder="Enter OMNITOKEN_API_KEY"
        />
        <label className="field-label" htmlFor="prompt-input">Prompt or context</label>
        <textarea
          id="prompt-input"
          value={text}
          onChange={(event) => setText(event.target.value)}
          placeholder="Paste prompt or context"
        />
        <div className="actions">
          <button type="button" onClick={optimize} disabled={loading || !text.trim()}>
            {loading ? "Optimizing..." : "Optimize"}
          </button>
          <button type="button" className="secondary" onClick={refresh} disabled={loading}>
            Refresh stats
          </button>
        </div>
        {result && <pre>{result}</pre>}
      </section>

      <section className="panel">
        <h2>Provider usage</h2>
        {providers.length === 0 ? (
          <p className="muted">
            {apiKey.trim() ? "No usage recorded yet." : "Enter your OmniToken API key to view usage statistics."}
          </p>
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
