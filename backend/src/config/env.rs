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
                    if !nested.is_empty() {
                        lines.push(nested);
                    }
                }
            }
            ValueType::Array => {
                if let Some(children) = &field.children {
                    let values: Vec<String> = children
                        .iter()
                        .filter_map(|c| match &c.value {
                            Some(ConfigValue::String(s)) => Some(s.clone()),
                            Some(ConfigValue::Number(n)) => Some(format_number(*n)),
                            Some(ConfigValue::Boolean(b)) => Some(b.to_string()),
                            _ => None,
                        })
                        .collect();
                    if !values.is_empty() {
                        let value_str = values.join(",");
                        lines.push(format!("{}=\"{}\"", full_key, value_str));
                    }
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
                        ConfigValue::Number(n) => format_number(*n),
                        ConfigValue::Boolean(b) => b.to_string(),
                        _ => String::new(),
                    };
                    if !value_str.is_empty() || field.value_type == ValueType::String {
                        lines.push(format!("{}={}", full_key, value_str));
                    }
                }
            }
        }
    }

    lines.join("\n")
}

fn format_number(n: f64) -> String {
    if n.fract() == 0.0 && n >= i64::MIN as f64 && n <= i64::MAX as f64 {
        format!("{}", n as i64)
    } else {
        n.to_string()
    }
}
