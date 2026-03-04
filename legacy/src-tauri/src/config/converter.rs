use super::env;
use super::json;
use super::toml_format;
use super::types::*;
use super::yaml;

pub fn parse_config(content: &str, format: &ConfigFormat) -> ParseResult {
  let result = match format {
    ConfigFormat::Env => env::parse_env(content),
    ConfigFormat::Json => json::parse_json(content),
    ConfigFormat::Yaml => yaml::parse_yaml(content),
    ConfigFormat::Toml => toml_format::parse_toml(content),
  };

  match result {
    Ok(fields) => ParseResult {
      success: true,
      fields: Some(fields),
      error: None,
      detected_format: Some(format.clone()),
    },
    Err(e) => ParseResult {
      success: false,
      fields: None,
      error: Some(e),
      detected_format: None,
    },
  }
}

pub fn serialize_config(
  fields: &[ConfigField],
  format: &ConfigFormat,
) -> SerializeResult {
  let result = match format {
    ConfigFormat::Env => Ok(env::serialize_env(fields, None)),
    ConfigFormat::Json => json::serialize_json(fields),
    ConfigFormat::Yaml => yaml::serialize_yaml(fields),
    ConfigFormat::Toml => toml_format::serialize_toml(fields),
  };

  match result {
    Ok(content) => SerializeResult {
      success: true,
      content: Some(content),
      error: None,
    },
    Err(e) => SerializeResult {
      success: false,
      content: None,
      error: Some(e),
    },
  }
}

pub fn detect_format(content: &str) -> Option<ConfigFormat> {
  let trimmed = content.trim();

  // JSON: starts with {
  if trimmed.starts_with('{') {
    return Some(ConfigFormat::Json);
  }

  // YAML: contains ": " and no "=" on the same line, or starts with "---"
  if trimmed.starts_with("---") || (trimmed.contains(": ") && !trimmed.lines().any(|l| l.contains('='))) {
    if yaml::parse_yaml(content).is_ok() {
      return Some(ConfigFormat::Yaml);
    }
  }

  // TOML: Try to parse as TOML first if it contains typical TOML patterns
  // TOML patterns: [section], key = value, or arrays like key = [...]
  let has_toml_patterns = trimmed.starts_with('[') 
    || trimmed.contains(" = ") 
    || trimmed.contains("=[")
    || trimmed.contains("= [")
    || trimmed.contains("={")
    || trimmed.contains("= {");
  
  if has_toml_patterns {
    if toml_format::parse_toml(content).is_ok() {
      return Some(ConfigFormat::Toml);
    }
  }

  // ENV: simple KEY=value format, no complex structures
  // ENV values should not contain unquoted brackets or braces
  let is_env_format = trimmed.lines().all(|line| {
    let l = line.trim();
    if l.is_empty() || l.starts_with('#') {
      return true;
    }
    if let Some(pos) = l.find('=') {
      let value = &l[pos + 1..];
      // ENV values are simple: no unquoted [ or { unless in quotes
      let unquoted_value = value.trim().trim_matches('"').trim_matches('\'');
      !unquoted_value.starts_with('[') && !unquoted_value.starts_with('{')
    } else {
      false
    }
  });

  if is_env_format {
    return Some(ConfigFormat::Env);
  }

  // Fallback: try TOML parser
  if toml_format::parse_toml(content).is_ok() {
    return Some(ConfigFormat::Toml);
  }

  None
}

pub fn convert_config(
  fields: &[ConfigField],
  from_format: &ConfigFormat,
  to_format: &ConfigFormat,
) -> SerializeResult {
  if from_format == to_format {
    return serialize_config(fields, to_format);
  }

  serialize_config(fields, to_format)
}
