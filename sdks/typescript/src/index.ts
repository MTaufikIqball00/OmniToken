export interface Policy {
  enabled: boolean;
  max_reduction_percent: number;
  preserve_critical_instructions: boolean;
}

export const DEFAULT_POLICY: Policy = {
  enabled: true,
  max_reduction_percent: 40,
  preserve_critical_instructions: true,
};

export interface OptimizeResult {
  original: string;
  optimized: string;
  estimated_original_tokens: number;
  estimated_optimized_tokens: number;
  estimated_savings_percent: number;
  mode: string;
}

export interface ProviderStat {
  provider: string;
  requests: number;
  actual_input_tokens: number;
  actual_output_tokens: number;
  estimated_input_tokens: number;
  estimated_output_tokens: number;
}

export interface StatsResponse {
  providers: ProviderStat[];
}

export interface BenchmarkResult {
  name: string;
  baseline_estimated_tokens: number;
  optimized_estimated_tokens: number;
  estimated_reduction_percent: number;
  quality_status: string;
}

export class OmniTokenError extends Error {
  constructor(
    public readonly status: number,
    message: string,
  ) {
    super(`OmniToken request failed (${status}): ${message}`);
    this.name = "OmniTokenError";
  }
}

export class OmniTokenClient {
  private readonly baseUrl: string;
  private readonly timeoutMs: number;

  constructor(
    baseUrl: string = "http://127.0.0.1:8080",
    private readonly apiKey?: string,
    timeoutMs: number = 10_000,
  ) {
    this.baseUrl = baseUrl.replace(/\/+$/, "");
    this.timeoutMs = timeoutMs;
  }

  private headers(withJson: boolean = false, withAuth: boolean = true): Record<string, string> {
    const headers: Record<string, string> = {};
    if (withJson) headers["content-type"] = "application/json";
    if (withAuth && this.apiKey) headers.authorization = `Bearer ${this.apiKey}`;
    return headers;
  }

  private async request<T>(
    method: "GET" | "POST",
    path: string,
    body?: unknown,
    withAuth: boolean = true,
  ): Promise<T> {
    const response = await fetch(`${this.baseUrl}${path}`, {
      method,
      headers: this.headers(body !== undefined, withAuth),
      body: body !== undefined ? JSON.stringify(body) : undefined,
      signal: AbortSignal.timeout(this.timeoutMs),
    });
    if (!response.ok) {
      const text = await response.text().catch(() => response.statusText);
      throw new OmniTokenError(response.status, text || response.statusText);
    }
    return (await response.json()) as T;
  }

  async optimize(text: string, policy?: Partial<Policy>): Promise<OptimizeResult> {
    const mergedPolicy: Policy = { ...DEFAULT_POLICY, ...policy };
    return this.request<OptimizeResult>("POST", "/v1/optimize", { text, policy: mergedPolicy });
  }

  async health(): Promise<{ status: string; version: string }> {
    return this.request<{ status: string; version: string }>("GET", "/health", undefined, false);
  }

  async stats(): Promise<StatsResponse> {
    return this.request<StatsResponse>("GET", "/api/stats");
  }

  async pricing(): Promise<Record<string, unknown>> {
    return this.request<Record<string, unknown>>("GET", "/api/pricing");
  }

  async benchmark(name: string, original: string, optimized: string): Promise<BenchmarkResult> {
    return this.request<BenchmarkResult>("POST", "/api/benchmark", { name, original, optimized });
  }

  async purgeUsage(): Promise<{ deleted_rows: number; retention_days: number }> {
    return this.request<{ deleted_rows: number; retention_days: number }>("POST", "/api/usage/purge");
  }
}
