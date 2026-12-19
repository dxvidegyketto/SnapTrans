use reqwest::Client;
use serde_json::Value;

pub async fn translate_text(
    text: &str,
    source_lang: &str,
    target_lang: &str,
) -> Result<String, String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Ok(String::new());
    }

    let sl = if source_lang.trim().is_empty() {
        "auto"
    } else {
        source_lang
    };
    let tl = if target_lang.trim().is_empty() {
        "hu"
    } else {
        target_lang
    };

    let client = Client::new();
    let resp = client
        .get("https://translate.googleapis.com/translate_a/single")
        .query(&[
            ("client", "gtx"),
            ("sl", sl),
            ("tl", tl),
            ("dt", "t"),
            ("q", trimmed),
        ])
        .send()
        .await
        .map_err(|e| format!("Hálózati hiba a fordítás során: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("A fordító szerver hibával tért vissza: {}", resp.status()));
    }

    let json: Value = resp
        .json()
        .await
        .map_err(|e| format!("JSON feldolgozási hiba: {e}"))?;

    let mut translated = String::new();
    if let Some(sentences) = json.get(0).and_then(|v| v.as_array()) {
        for sentence in sentences {
            if let Some(part) = sentence.get(0).and_then(|v| v.as_str()) {
                translated.push_str(part);
            }
        }
    }

    if translated.is_empty() {
        return Err("Nem sikerült kinyerni a fordítást a válaszból.".into());
    }

    Ok(translated.trim().to_string())
}