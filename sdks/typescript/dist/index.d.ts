export interface Policy {
    enabled: boolean;
    max_reduction_percent: number;
    preserve_critical_instructions: boolean;
}
export interface OptimizeResult {
    original: string;
    optimized: string;
    estimated_original_tokens: number;
    estimated_optimized_tokens: number;
    estimated_savings_percent: number;
    mode: string;
}
export declare class OmniTokenClient {
    private baseUrl;
    private apiKey?;
    constructor(baseUrl?: string, apiKey?: string | undefined);
    private headers;
    optimize(text: string, policy?: Partial<Policy>): Promise<OptimizeResult>;
    health(): Promise<{
        status: string;
        version: string;
    }>;
}
