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

export class OmniTokenClient {
  private readonly baseUrl: string;

  constructor(
    baseUrl: string = "http://127.0.0.1:8080",
    private readonly apiKey?: string,
  ) {
    this.baseUrl = baseUrl.replace(/\/+$/, "");
  }

  private headers(): Record<string, string> {
    const headers: Record<string, string> = { "content-type": "application/json" };
    if (this.apiKey) headers.authorization = `Bearer ${this.apiKey}`;
    return headers;
  }

  async optimize(text: string, policy?: Partial<Policy>): Promise<OptimizeResult> {
    const mergedPolicy: Policy = { ...DEFAULT_POLICY, ...policy };
    const response = await fetch(`${this.baseUrl}/v1/optimize`, {
      method: "POST",
      headers: this.headers(),
      body: JSON.stringify({ text, policy: mergedPolicy }),
    });
    if (!response.ok) throw new Error(`OmniToken optimize failed: ${response.status}`);
    return (await response.json()) as OptimizeResult;
  }

  async health(): Promise<{ status: string; version: string }> {
    const response = await fetch(`${this.baseUrl}/health`);
    if (!response.ok) throw new Error(`OmniToken health failed: ${response.status}`);
    return (await response.json()) as { status: string; version: string };
  }
}
