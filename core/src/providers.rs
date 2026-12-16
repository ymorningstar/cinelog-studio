use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::time::Duration;

use crate::drafts;
use crate::models::{Draft, Film};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Provider { pub id: String, pub name: String, pub category: String, pub kind: String, pub base_url: String, pub env: String, pub free: bool }

pub fn catalog() -> Vec<Provider> { serde_json::from_str(include_str!("providers.json")).unwrap_or_default() }
pub fn find(id: &str) -> Option<Provider> { catalog().into_iter().find(|p| p.id == id) }

pub fn discover_models(id: &str, api_key: &str, base_url: Option<&str>) -> Result<Vec<String>, String> {
    let provider = find(id).ok_or("unknown provider")?;
    let base = base_url.unwrap_or(&provider.base_url).trim_end_matches('/').to_string();
    let (url, headers) = if provider.kind == "anthropic" {
        (format!("{base}/v1/models"), vec![("x-api-key", api_key.to_string()), ("anthropic-version", "2023-06-01".into())])
    } else if id == "ollama" || base.contains("11434") {
        (format!("{base}/api/tags"), vec![("authorization", format!("Bearer {}", if api_key.is_empty() { "local" } else { api_key }))])
    } else {
        (format!("{base}/models"), vec![("authorization", format!("Bearer {api_key}"))])
    };
    let mut request = ureq::get(&url).timeout(Duration::from_secs(20));
    for (key, value) in headers { request = request.set(key, &value); }
    let response = request.call().map_err(|e| e.to_string())?;
    let payload: Value = response.into_json().map_err(|e| e.to_string())?;
    let rows = payload.get("data").or_else(|| payload.get("models")).or_else(|| payload.get("tags")).and_then(Value::as_array);
    let mut models = Vec::new();
    if let Some(rows) = rows {
        for row in rows {
            if let Some(text) = row.as_str() { models.push(text.to_string()); }
            else if let Some(name) = row.get("id").or_else(|| row.get("name")).or_else(|| row.get("model")).and_then(Value::as_str) { models.push(name.to_string()); }
        }
    }
    models.sort(); models.dedup();
    if models.is_empty() { Err("provider returned no models".into()) } else { Ok(models) }
}

pub fn curated(id: &str) -> Vec<String> {
    match id {
        "anthropic" => vec!["claude-sonnet-5-5".into(), "claude-opus-5-5".into(), "claude-haiku-5-5".into()],
        "openai" | "chatgpt" => vec!["gpt-4o-mini".into(), "gpt-4o".into(), "o1-mini".into()],
        "gemini" => vec!["gemini-2.0-flash".into(), "gemini-1.5-pro".into()],
        "ollama" => vec!["llama3.2".into(), "qwen2.5".into(), "mistral".into()],
        _ => vec![],
    }
}

fn chat(provider: &Provider, api_key: &str, model: &str, base_url: Option<&str>, prompt: &str) -> Result<String, String> {
    let base = base_url.unwrap_or(&provider.base_url).trim_end_matches('/');
    if provider.kind == "anthropic" {
        let body = json!({"model": model, "max_tokens": 1200, "messages": [{"role": "user", "content": prompt}]});
        let response = ureq::post(&format!("{base}/v1/messages"))
            .set("x-api-key", api_key).set("anthropic-version", "2023-06-01").set("content-type", "application/json")
            .send_json(body).map_err(|e| e.to_string())?;
        let value: Value = response.into_json().map_err(|e| e.to_string())?;
        return Ok(value.get("content").and_then(Value::as_array).map(|blocks| blocks.iter().filter_map(|b| b.get("text").and_then(Value::as_str)).collect::<Vec<_>>().join("")).unwrap_or_default());
    }
    let body = json!({"model": model, "temperature": 0.8, "messages": [{"role": "user", "content": prompt}]});
    let response = ureq::post(&format!("{base}/chat/completions"))
        .set("authorization", &format!("Bearer {api_key}")).set("content-type", "application/json")
        .send_json(body).map_err(|e| e.to_string())?;
    let value: Value = response.into_json().map_err(|e| e.to_string())?;
    Ok(value.get("choices").and_then(Value::as_array).and_then(|rows| rows.first()).and_then(|row| row.get("message")).and_then(|m| m.get("content")).and_then(Value::as_str).unwrap_or_default().to_string())
}

pub fn ai_drafts(film: &Film, stars: f64, language: &str, spoiler: bool, provider_id: &str, model: &str, api_key: &str, base_url: Option<&str>) -> Result<Vec<Draft>, String> {
    let provider = find(provider_id).ok_or("unknown provider")?;
    let prompt = format!(
        "Write four short Letterboxd reviews of the film {title} ({year}), directed by {director}, genre {genre}, rated {stars}/5. Language: {language}. Spoilers allowed: {spoiler}. Return ONLY a JSON array of 4 objects with keys style and body; styles in order: witty, critic, poetic, oneliner. Each body under 600 characters. Do not invent facts not implied by title/year/director/genre.",
        title = film.title, year = film.year, director = film.director.as_deref().unwrap_or("unknown"), genre = film.genre.as_deref().unwrap_or("cinema"), stars = stars, language = language, spoiler = spoiler
    );
    let raw = chat(&provider, api_key, model, base_url, &prompt)?;
    let trimmed = raw.trim().trim_start_matches("```json").trim_start_matches("```").trim_end_matches("```").trim();
    let parsed: Value = serde_json::from_str(trimmed).map_err(|e| format!("provider did not return JSON: {e}"))?;
    let mut drafts = Vec::new();
    if let Some(rows) = parsed.as_array() {
        for row in rows {
            if let (Some(style), Some(body)) = (row.get("style").and_then(Value::as_str), row.get("body").and_then(Value::as_str)) {
                drafts.push(Draft { style: style.to_string(), body: body.to_string() });
            }
        }
    }
    if drafts.len() < 4 { return Err("provider returned fewer than four drafts".into()); }
    Ok(drafts)
}

pub fn offline_or_ai(film: &Film, stars: f64, language: &str, spoiler: bool, provider_id: Option<&str>, model: Option<&str>, api_key: Option<&str>) -> Vec<Draft> {
    if let (Some(provider), Some(model), Some(key)) = (provider_id, model, api_key) {
        if !key.is_empty() {
            if let Ok(items) = ai_drafts(film, stars, language, spoiler, provider, model, key, None) { return items; }
        }
    }
    drafts::generate(film, stars, language, spoiler)
}
