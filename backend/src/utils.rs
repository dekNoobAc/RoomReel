/// Strip Qwen3 `<think>…</think>` reasoning blocks from a response.
pub fn strip_thinking(s: &str) -> String {
  let mut result = s.to_string();
  loop {
    match (result.find("<think>"), result.find("</think>")) {
      (Some(start), Some(end)) if end >= start => {
        result = format!("{}{}", &result[..start], &result[end + "</think>".len()..]);
      }
      (Some(start), _) => {
        // Unclosed tag — drop everything from here
        result.truncate(start);
        break;
      }
      _ => break,
    }
  }
  result
}

/// Extract a JSON object from an LLM response, handling markdown fences and
/// Qwen3 thinking blocks.
pub fn extract_json(s: &str) -> String {
  let cleaned = strip_thinking(s);
  let s = cleaned.trim();

  // ```json … ``` fence
  if let Some(start) = s.find("```json") {
    let inner = &s[start + 7..];
    if let Some(end) = inner.find("```") {
      return inner[..end].trim().to_string();
    }
  }
  // ``` … ``` fence (no language tag)
  if let Some(start) = s.find("```") {
    let inner = &s[start + 3..];
    if let Some(end) = inner.find("```") {
      return inner[..end].trim().to_string();
    }
  }
  // Bare JSON object
  if let Some(start) = s.find('{') {
    if let Some(end) = s.rfind('}') {
      return s[start..=end].to_string();
    }
  }

  s.to_string()
}
