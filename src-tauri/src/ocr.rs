use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde::Deserialize;
use serde_json::json;

pub const DEFAULT_MODEL: &str = "gemini-2.5-flash";

const PROMPT: &str = r#"Extract from this receipt image. Return ONLY this JSON, no prose:
{ "merchant": string|null, "total": number|null, "currency": string,
  "date": "YYYY-MM-DD"|null,
  "category": one of ["Groceries","Dining","Transport","Shopping","Bills","Health","Entertainment","Other"] }
If a field is unreadable, use null."#;

/// Fields extracted from a receipt by the vision model. All optional: a bad or
/// unreadable receipt yields Nones, never an error that blocks ingestion.
#[derive(Debug, Default, Clone)]
pub struct Extracted {
    pub merchant: Option<String>,
    pub total_cents: Option<i64>,
    pub date: Option<String>,
    pub category: Option<String>,
}

/// Result of an OCR attempt. `raw` is always the full response text (or error
/// string) so it can be stored for debugging even when parsing fails.
pub struct OcrResult {
    pub extracted: Extracted,
    pub raw: String,
}

#[derive(Deserialize)]
struct ParsedJson {
    merchant: Option<String>,
    total: Option<f64>,
    date: Option<String>,
    category: Option<String>,
}

/// Call the Gemini vision API. On any network/parse failure, returns the error
/// text in `raw` and empty `extracted` so the caller can fall back to manual entry.
pub async fn extract(api_key: &str, model: &str, image: &[u8], mime: &str) -> OcrResult {
    match call_gemini(api_key, model, image, mime).await {
        Ok(raw) => {
            let extracted = parse_extracted(&raw);
            OcrResult { extracted, raw }
        }
        Err(e) => OcrResult {
            extracted: Extracted::default(),
            raw: format!("OCR request failed: {e}"),
        },
    }
}

async fn call_gemini(
    api_key: &str,
    model: &str,
    image: &[u8],
    mime: &str,
) -> Result<String, String> {
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent"
    );
    let body = json!({
        "contents": [{
            "parts": [
                { "text": PROMPT },
                { "inline_data": { "mime_type": mime, "data": STANDARD.encode(image) } }
            ]
        }],
        "generationConfig": { "responseMimeType": "application/json" }
    });

    let client = reqwest::Client::new();
    let resp = client
        .post(&url)
        .header("x-goog-api-key", api_key)
        .json(&body)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    let status = resp.status();
    let text = resp.text().await.map_err(|e| e.to_string())?;
    if !status.is_success() {
        return Err(format!("HTTP {status}: {text}"));
    }
    Ok(text)
}

/// Pull the model's JSON out of the Gemini envelope and parse it strictly.
/// Returns empty Extracted on any failure.
fn parse_extracted(raw: &str) -> Extracted {
    let Ok(envelope) = serde_json::from_str::<serde_json::Value>(raw) else {
        return Extracted::default();
    };
    let inner = envelope["candidates"][0]["content"]["parts"][0]["text"].as_str();
    let Some(inner) = inner else {
        return Extracted::default();
    };
    let Ok(parsed) = serde_json::from_str::<ParsedJson>(inner) else {
        return Extracted::default();
    };

    Extracted {
        merchant: parsed.merchant.filter(|s| !s.trim().is_empty()),
        total_cents: parsed.total.map(|t| (t * 100.0).round() as i64),
        date: parsed.date.filter(|s| !s.trim().is_empty()),
        category: parsed.category.filter(|s| !s.trim().is_empty()),
    }
}
