use super::types::*;

pub fn parse_env(content: &str) -> Result<Vec<ConfigField>, String> {
  let mut fields = Vec::new();
  let mut id_counter = 0;

  for line in content.lines() {
    let line = line.trim();

    if line.is_empty() || line.starts_with('#') {
      continue;
    }

    if let Some(pos) = line.find('=') {
      let key = line[..pos].trim().to_string();
      let value = line[pos + 1..].trim();
      let value = value.trim_matches('"').trim_matches('\'').to_string();

      id_counter += 1;
      fields.push(ConfigField {
        id: format!("field_{}", id_counter),
        key,
        value_type: ValueType::String,
        value: Some(ConfigValue::String(value)),
        children: None,
        array_item_type: None,
      });
    }
  }

  Ok(fields)
}

pub fn serialize_env(fields: &[ConfigField], prefix: Option<&str>) -> String {
  let mut lines = Vec::new();

  for field in fields {
    let full_key = match prefix {
      Some(p) => format!("{}_{}", p, field.key.to_uppercase()),
      None => field.key.to_uppercase(),
    };

    match &field.value_type {
      ValueType::Object => {
        if let Some(children) = &field.children {
          let nested = serialize_env(children, Some(&full_key));
          lines.push(nested);
        }
      }
      ValueType::Array => {
        if let Some(children) = &field.children {
          let values: Vec<String> = children
            .iter()
            .filter_map(|c| {
              if let Some(ConfigValue::String(s)) = &c.value {
                Some(s.clone())
              } else {
                None
              }
            })
            .collect();
          let value_str = values.join(",");
          lines.push(format!("{}=\"{}\"", full_key, value_str));
        }
      }
      _ => {
        if let Some(value) = &field.value {
          let value_str = match value {
            ConfigValue::String(s) => {
              if s.contains(' ') || s.contains(',') || s.contains('=') {
                format!("\"{}\"", s)
              } else {
                s.clone()
              }
            }
            ConfigValue::Number(n) => {
              if n.fract() == 0.0 {
                format!("{}", *n as i64)
              } else {
                n.to_string()
              }
            }
            ConfigValue::Boolean(b) => b.to_string(),
            _ => String::new(),
          };
          if !value_str.is_empty() {
            lines.push(format!("{}={}", full_key, value_str));
          }
        }
      }
    }
  }

  lines.join("\n")
}
