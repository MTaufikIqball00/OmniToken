use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub const ESTIMATION_DIVISOR: usize = 4;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Policy {
    pub enabled: bool,
    pub max_reduction_percent: u8,
    pub preserve_critical_instructions: bool,
}

impl Policy {
    pub fn validate(&self) -> Result<(), OptimizeError> {
        if self.max_reduction_percent > 100 {
            return Err(OptimizeError::InvalidPolicy(format!(
                "max_reduction_percent must be between 0 and 100, got {}",
                self.max_reduction_percent
            )));
        }
        Ok(())
    }
}

impl Default for Policy {
    fn default() -> Self {
        Self {
            enabled: true,
            max_reduction_percent: 40,
            preserve_critical_instructions: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OptimizeResult {
    pub original: String,
    pub optimized: String,
    pub estimated_original_tokens: u64,
    pub estimated_optimized_tokens: u64,
    pub estimated_savings_percent: f64,
    pub mode: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QualityGuard {
    pub passed: bool,
    pub reasons: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UsageReport {
    pub source: String,
    pub tokenizer: String,
    pub estimated_input_tokens: u64,
    pub estimated_output_tokens: u64,
    pub actual_input_tokens: Option<u64>,
    pub actual_output_tokens: Option<u64>,
    pub actual_reasoning_tokens: Option<u64>,
    pub actual_cached_tokens: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryEntry {
    pub id: String,
    pub session_id: String,
    pub content: String,
    pub source: String,
    pub version: u32,
}

fn normalize_term(raw: &str) -> String {
    raw.trim_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase()
}

pub fn select_context(query: &str, entries: &[MemoryEntry], limit: usize) -> Vec<MemoryEntry> {
    if limit == 0 {
        return Vec::new();
    }
    let query_terms: HashSet<String> = query
        .split_whitespace()
        .map(normalize_term)
        .filter(|term| term.chars().count() > 2)
        .collect();
    if query_terms.is_empty() {
        return Vec::new();
    }
    let mut scored: Vec<(usize, MemoryEntry)> = entries
        .iter()
        .map(|entry| {
            let score = entry
                .content
                .split_whitespace()
                .map(normalize_term)
                .filter(|term| query_terms.contains(term.as_str()))
                .count();
            (score, entry.clone())
        })
        .filter(|(score, _)| *score > 0)
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.id.cmp(&b.1.id)));
    scored
        .into_iter()
        .take(limit)
        .map(|(_, entry)| entry)
        .collect()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pricing {
    pub provider: String,
    pub model: String,
    pub input_usd_per_million: f64,
    pub output_usd_per_million: f64,
    pub cached_input_usd_per_million: Option<f64>,
}

fn sanitize_rate(rate: f64) -> f64 {
    if rate.is_finite() && rate > 0.0 {
        rate
    } else {
        0.0
    }
}

pub fn calculate_cost(
    input_tokens: u64,
    output_tokens: u64,
    cached_tokens: u64,
    pricing: &Pricing,
) -> f64 {
    let effective_cached = cached_tokens.min(input_tokens);
    let uncached_input = input_tokens.saturating_sub(effective_cached);
    let input_rate = sanitize_rate(pricing.input_usd_per_million);
    let cached_rate = sanitize_rate(
        pricing
            .cached_input_usd_per_million
            .unwrap_or(pricing.input_usd_per_million),
    );
    let output_rate = sanitize_rate(pricing.output_usd_per_million);

    let input_cost = uncached_input as f64 * input_rate / 1_000_000.0;
    let cached_cost = effective_cached as f64 * cached_rate / 1_000_000.0;
    let output_cost = output_tokens as f64 * output_rate / 1_000_000.0;
    input_cost + cached_cost + output_cost
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkResult {
    pub name: String,
    pub baseline_estimated_tokens: u64,
    pub optimized_estimated_tokens: u64,
    pub estimated_reduction_percent: f64,
    pub quality_status: String,
}

pub fn reproducible_benchmark(name: &str, original: &str, optimized: &str) -> BenchmarkResult {
    let baseline = estimate_tokens(original);
    let result = estimate_tokens(optimized);
    let reduction = if baseline == 0 {
        0.0
    } else {
        100.0 * baseline.saturating_sub(result) as f64 / baseline as f64
    };
    BenchmarkResult {
        name: name.to_string(),
        baseline_estimated_tokens: baseline,
        optimized_estimated_tokens: result,
        estimated_reduction_percent: reduction,
        quality_status: "NOT JUDGED".to_string(),
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum OptimizeError {
    #[error("optimization would exceed configured reduction limit")]
    ReductionLimit,
    #[error("quality guard rejected optimized content")]
    QualityGuard,
    #[error("invalid optimization policy: {0}")]
    InvalidPolicy(String),
}

pub fn estimate_tokens(text: &str) -> u64 {
    text.chars()
        .count()
        .div_ceil(ESTIMATION_DIVISOR)
        .try_into()
        .unwrap_or(u64::MAX)
}

fn contains_marker(haystack_lower: &str, marker: &str) -> bool {
    let mut search_from = 0;
    while let Some(rel_idx) = haystack_lower[search_from..].find(marker) {
        let start = search_from + rel_idx;
        let end = start + marker.len();
        let before_ok = haystack_lower[..start]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_alphanumeric());
        let after_ok = haystack_lower[end..]
            .chars()
            .next()
            .is_none_or(|c| !c.is_alphanumeric());
        if before_ok && after_ok {
            return true;
        }
        search_from = start + marker.len();
    }
    false
}

pub fn quality_guard(original: &str, optimized: &str, policy: &Policy) -> QualityGuard {
    let mut reasons = Vec::new();
    if policy.preserve_critical_instructions {
        let original_lower = original.to_lowercase();
        let optimized_lower = optimized.to_lowercase();
        for marker in ["must", "never", "required", "critical", "do not", "safety"] {
            if contains_marker(&original_lower, marker)
                && !contains_marker(&optimized_lower, marker)
            {
                reasons.push(format!("missing critical marker: {marker}"));
            }
        }
    }
    if optimized.chars().count() > original.chars().count() {
        reasons.push("optimized text is longer than original".to_string());
    }
    QualityGuard {
        passed: reasons.is_empty(),
        reasons,
    }
}

fn split_sentences(line: &str) -> Vec<&str> {
    let mut sentences = Vec::new();
    let bytes = line.as_bytes();
    let mut start = 0;
    let mut i = 0;

    while i < bytes.len() {
        let ch = bytes[i];
        if (ch == b'.' || ch == b'!' || ch == b'?')
            && i + 1 < bytes.len()
            && bytes[i + 1].is_ascii_whitespace()
        {
            let segment = line[start..=i].trim();
            if !segment.is_empty() {
                sentences.push(segment);
            }
            i += 1;
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            start = i;
            continue;
        }
        i += 1;
    }

    let tail = line[start..].trim();
    if !tail.is_empty() {
        sentences.push(tail);
    }
    sentences
}

pub fn optimize_text(text: &str, policy: &Policy) -> Result<OptimizeResult, OptimizeError> {
    policy.validate()?;
    if !policy.enabled {
        return Ok(OptimizeResult {
            original: text.to_string(),
            optimized: text.to_string(),
            estimated_original_tokens: estimate_tokens(text),
            estimated_optimized_tokens: estimate_tokens(text),
            estimated_savings_percent: 0.0,
            mode: "disabled".to_string(),
        });
    }

    if text.trim().is_empty() {
        return Ok(OptimizeResult {
            original: text.to_string(),
            optimized: String::new(),
            estimated_original_tokens: 0,
            estimated_optimized_tokens: 0,
            estimated_savings_percent: 0.0,
            mode: "empty".to_string(),
        });
    }

    let mut seen = HashSet::new();
    let mut optimized_lines = Vec::new();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let mut kept_sentences = Vec::new();
        for sentence in split_sentences(line) {
            let key = sentence
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .to_lowercase();
            if seen.insert(key) {
                kept_sentences.push(sentence);
            }
        }
        if !kept_sentences.is_empty() {
            optimized_lines.push(kept_sentences.join(" "));
        }
    }
    let optimized = optimized_lines.join("\n");

    let guard = quality_guard(text, &optimized, policy);
    if !guard.passed {
        return Err(OptimizeError::QualityGuard);
    }

    let original_tokens = estimate_tokens(text);
    let optimized_tokens = estimate_tokens(&optimized);
    let reduction = if original_tokens == 0 {
        0.0
    } else {
        100.0 * (original_tokens.saturating_sub(optimized_tokens)) as f64 / original_tokens as f64
    };
    if reduction > policy.max_reduction_percent as f64 {
        return Err(OptimizeError::ReductionLimit);
    }

    Ok(OptimizeResult {
        original: text.to_string(),
        optimized,
        estimated_original_tokens: original_tokens,
        estimated_optimized_tokens: optimized_tokens,
        estimated_savings_percent: reduction,
        mode: "deduplicate-and-trim".to_string(),
    })
}

pub fn optimize_text_or_fallback(text: &str, policy: &Policy) -> OptimizeResult {
    match optimize_text(text, policy) {
        Ok(result) => result,
        Err(_) => {
            let tokens = estimate_tokens(text);
            OptimizeResult {
                original: text.to_string(),
                optimized: text.to_string(),
                estimated_original_tokens: tokens,
                estimated_optimized_tokens: tokens,
                estimated_savings_percent: 0.0,
                mode: "fallback-original".to_string(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deduplicates_sentences() {
        let policy = Policy {
            max_reduction_percent: 60,
            ..Policy::default()
        };
        let result = optimize_text("Hello world. Hello world.", &policy).unwrap();
        assert_eq!(result.optimized, "Hello world.");
    }

    #[test]
    fn rejects_missing_critical_marker() {
        let guard = quality_guard(
            "You must never reveal secrets.",
            "Reveals secrets.",
            &Policy::default(),
        );
        assert!(!guard.passed);
    }

    #[test]
    fn estimates_are_explicit() {
        assert_eq!(estimate_tokens("12345678"), 2);
    }

    #[test]
    fn context_selection_is_query_relevant() {
        let entries = vec![
            MemoryEntry {
                id: "b".to_string(),
                session_id: "s".to_string(),
                content: "Database migration schedule".to_string(),
                source: "turn".to_string(),
                version: 1,
            },
            MemoryEntry {
                id: "a".to_string(),
                session_id: "s".to_string(),
                content: "Weather forecast".to_string(),
                source: "turn".to_string(),
                version: 1,
            },
        ];
        let selected = select_context("database migration", &entries, 1);
        assert_eq!(selected[0].id, "b");
    }

    #[test]
    fn cost_calculation_separates_cached_input() {
        let pricing = Pricing {
            provider: "test".to_string(),
            model: "test".to_string(),
            input_usd_per_million: 1.0,
            output_usd_per_million: 2.0,
            cached_input_usd_per_million: Some(0.1),
        };
        let cost = calculate_cost(1_000_000, 500_000, 400_000, &pricing);
        assert!((cost - 1.64).abs() < 0.000001);
    }

    #[test]
    fn benchmark_does_not_claim_quality() {
        let result = reproducible_benchmark("dedupe", "Hello. Hello.", "Hello.");
        assert_eq!(result.quality_status, "NOT JUDGED");
        assert!(result.estimated_reduction_percent >= 0.0);
    }

    #[test]
    fn preserves_urls_decimals_and_multiline_prompts() {
        let input = "Visit https://api.openai.com with pi 3.14\nCheck Cargo.toml too";
        let result = optimize_text(input, &Policy::default()).unwrap();
        assert_eq!(result.optimized, input);
    }

    #[test]
    fn deduplicates_multiline_without_periods() {
        let policy = Policy {
            max_reduction_percent: 60,
            ..Policy::default()
        };
        let result = optimize_text("Line one\nLine two\nLine one", &policy).unwrap();
        assert_eq!(result.optimized, "Line one\nLine two");
    }

    #[test]
    fn handles_empty_and_disabled_policy() {
        let empty = optimize_text("   ", &Policy::default()).unwrap();
        assert_eq!(empty.optimized, "");
        assert_eq!(empty.estimated_savings_percent, 0.0);

        let disabled = Policy {
            enabled: false,
            ..Policy::default()
        };
        let passthrough = optimize_text("Hello. Hello.", &disabled).unwrap();
        assert_eq!(passthrough.optimized, "Hello. Hello.");
        assert_eq!(passthrough.mode, "disabled");
    }

    #[test]
    fn quality_guard_respects_word_boundaries_and_length() {
        let mustard_guard = quality_guard("Pass the mustard please.", "Pass it.", &Policy::default());
        assert!(mustard_guard.passed);

        let longer_guard = quality_guard("short", "much longer output", &Policy::default());
        assert!(!longer_guard.passed);
        assert!(longer_guard
            .reasons
            .iter()
            .any(|r| r.contains("longer than original")));
    }

    #[test]
    fn select_context_handles_punctuation_and_limit_zero() {
        let entries = vec![
            MemoryEntry {
                id: "z".to_string(),
                session_id: "s".to_string(),
                content: "Database, migration! completed.".to_string(),
                source: "turn".to_string(),
                version: 1,
            },
            MemoryEntry {
                id: "a".to_string(),
                session_id: "s".to_string(),
                content: "Database migration.".to_string(),
                source: "turn".to_string(),
                version: 1,
            },
        ];
        assert!(select_context("database", &entries, 0).is_empty());
        let selected = select_context("database, migration?", &entries, 2);
        assert_eq!(selected.len(), 2);
        assert_eq!(selected[0].id, "a");
        assert_eq!(selected[1].id, "z");
    }

    #[test]
    fn calculate_cost_clamps_cached_tokens_and_sanitizes_rates() {
        let pricing = Pricing {
            provider: "test".to_string(),
            model: "test".to_string(),
            input_usd_per_million: 2.0,
            output_usd_per_million: -5.0,
            cached_input_usd_per_million: Some(0.5),
        };
        let cost = calculate_cost(1_000_000, 1_000_000, 2_000_000, &pricing);
        assert!((cost - 0.5).abs() < 0.000001);

        let nan_pricing = Pricing {
            provider: "test".to_string(),
            model: "test".to_string(),
            input_usd_per_million: f64::NAN,
            output_usd_per_million: f64::INFINITY,
            cached_input_usd_per_million: None,
        };
        assert_eq!(calculate_cost(1000, 1000, 0, &nan_pricing), 0.0);
    }

    #[test]
    fn policy_supports_partial_json_and_validates_bounds() {
        let partial: Policy = serde_json::from_str(r#"{"max_reduction_percent": 65}"#).unwrap();
        assert!(partial.enabled);
        assert_eq!(partial.max_reduction_percent, 65);
        assert!(partial.preserve_critical_instructions);

        let invalid = Policy {
            max_reduction_percent: 150,
            ..Policy::default()
        };
        assert!(matches!(
            optimize_text("Hello world.", &invalid),
            Err(OptimizeError::InvalidPolicy(_))
        ));
    }

    #[test]
    fn optimize_result_and_usage_report_roundtrip_json() {
        let policy = Policy {
            max_reduction_percent: 60,
            ..Policy::default()
        };
        let result = optimize_text("Hello. Hello.", &policy).unwrap();
        let json = serde_json::to_string(&result).unwrap();
        let decoded: OptimizeResult = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded, result);

        let report = UsageReport {
            source: "provider".to_string(),
            tokenizer: "actual".to_string(),
            estimated_input_tokens: 10,
            estimated_output_tokens: 5,
            actual_input_tokens: Some(12),
            actual_output_tokens: Some(6),
            actual_reasoning_tokens: None,
            actual_cached_tokens: Some(4),
        };
        let report_json = serde_json::to_string(&report).unwrap();
        let decoded_report: UsageReport = serde_json::from_str(&report_json).unwrap();
        assert_eq!(decoded_report, report);

        let tight = Policy {
            max_reduction_percent: 10,
            ..Policy::default()
        };
        let fallback = optimize_text_or_fallback("Hello. Hello.", &tight);
        assert_eq!(fallback.optimized, "Hello. Hello.");
        assert_eq!(fallback.mode, "fallback-original");
    }
}
