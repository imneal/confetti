use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ConfigFormat {
  Env,
  Json,
  Yaml,
  Toml,
}

impl ConfigFormat {
  pub fn from_str(s: &str) -> Option<Self> {
    match s.to_lowercase().as_str() {
      "env" => Some(ConfigFormat::Env),
      "json" => Some(ConfigFormat::Json),
      "yaml" | "yml" => Some(ConfigFormat::Yaml),
      "toml" => Some(ConfigFormat::Toml),
      _ => None,
    }
  }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ValueType {
  String,
  Number,
  Boolean,
  Array,
  Object,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigField {
  pub id: String,
  pub key: String,
  pub value_type: ValueType,
  pub value: Option<ConfigValue>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub children: Option<Vec<ConfigField>>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub array_item_type: Option<ValueType>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ConfigValue {
  String(String),
  Number(f64),
  Boolean(bool),
  Array(Vec<ConfigValue>),
  Null,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParseResult {
  pub success: bool,
  pub fields: Option<Vec<ConfigField>>,
  pub error: Option<String>,
  pub detected_format: Option<ConfigFormat>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SerializeResult {
  pub success: bool,
  pub content: Option<String>,
  pub error: Option<String>,
}
