export class OmniTokenClient {
    baseUrl;
    apiKey;
    constructor(baseUrl = "http://127.0.0.1:8080", apiKey) {
        this.baseUrl = baseUrl;
        this.apiKey = apiKey;
    }
    headers() {
        const headers = { "content-type": "application/json" };
        if (this.apiKey)
            headers.authorization = `Bearer ${this.apiKey}`;
        return headers;
    }
    async optimize(text, policy) {
        const response = await fetch(`${this.baseUrl}/v1/optimize`, {
            method: "POST",
            headers: this.headers(),
            body: JSON.stringify({ text, policy: policy ?? {
                    enabled: true,
                    max_reduction_percent: 40,
                    preserve_critical_instructions: true
                } })
        });
        if (!response.ok)
            throw new Error(`OmniToken optimize failed: ${response.status}`);
        return await response.json();
    }
    async health() {
        const response = await fetch(`${this.baseUrl}/health`);
        if (!response.ok)
            throw new Error(`OmniToken health failed: ${response.status}`);
        return await response.json();
    }
}
