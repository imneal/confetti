use super::types::*;
use serde_json::{Map, Value};

pub fn parse_json(content: &str) -> Result<Vec<ConfigField>, String> {
    let value: Value =
        serde_json::from_str(content).map_err(|e| format!("Invalid JSON: {}", e))?;

    match value {
        Value::Object(map) => Ok(parse_json_object(&map, &mut 0)),
        _ => Err("JSON root must be an object".to_string()),
    }
}

fn parse_json_object(map: &Map<String, Value>, id_counter: &mut i32) -> Vec<ConfigField> {
    let mut fields = Vec::new();

    for (key, value) in map {
        *id_counter += 1;
        let field = parse_json_value(key, value, id_counter);
        fields.push(field);
    }

    fields
}

fn detect_array_item_type(arr: &[Value]) -> Option<ValueType> {
    arr.first().map(|v| match v {
        Value::String(_) => ValueType::String,
        Value::Number(_) => ValueType::Number,
        Value::Bool(_) => ValueType::Boolean,
        Value::Array(_) => ValueType::Array,
        Value::Object(_) => ValueType::Object,
        Value::Null => ValueType::String,
    })
}

fn parse_json_value(key: &str, value: &Value, id_counter: &mut i32) -> ConfigField {
    let id = format!("field_{}", id_counter);

    match value {
        Value::String(s) => ConfigField {
            id,
            key: key.to_string(),
            value_type: ValueType::String,
            value: Some(ConfigValue::String(s.clone())),
            children: None,
            array_item_type: None,
        },
        Value::Number(n) => ConfigField {
            id,
            key: key.to_string(),
            value_type: ValueType::Number,
            value: Some(ConfigValue::Number(n.as_f64().unwrap_or(0.0))),
            children: None,
            array_item_type: None,
        },
        Value::Bool(b) => ConfigField {
            id,
            key: key.to_string(),
            value_type: ValueType::Boolean,
            value: Some(ConfigValue::Boolean(*b)),
            children: None,
            array_item_type: None,
        },
        Value::Array(arr) => {
            let array_item_type = detect_array_item_type(arr);
            let children: Vec<ConfigField> = arr
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    *id_counter += 1;
                    parse_json_value(&i.to_string(), v, id_counter)
                })
                .collect();

            ConfigField {
                id,
                key: key.to_string(),
                value_type: ValueType::Array,
                value: None,
                children: Some(children),
                array_item_type,
            }
        }
        Value::Object(map) => {
            let children = parse_json_object(map, id_counter);
            ConfigField {
                id,
                key: key.to_string(),
                value_type: ValueType::Object,
                value: None,
                children: Some(children),
                array_item_type: None,
            }
        }
        Value::Null => ConfigField {
            id,
            key: key.to_string(),
            value_type: ValueType::String,
            value: Some(ConfigValue::Null),
            children: None,
            array_item_type: None,
        },
    }
}

pub fn serialize_json(fields: &[ConfigField]) -> Result<String, String> {
    let value = fields_to_json_value(fields);
    serde_json::to_string_pretty(&value).map_err(|e| format!("Failed to serialize JSON: {}", e))
}

fn fields_to_json_value(fields: &[ConfigField]) -> Value {
    let mut map = Map::new();

    for field in fields {
        let value = field_to_json_value(field);
        map.insert(field.key.clone(), value);
    }

    Value::Object(map)
}

fn field_to_json_value(field: &ConfigField) -> Value {
    match &field.value_type {
        ValueType::String => {
            if let Some(ConfigValue::String(s)) = &field.value {
                Value::String(s.clone())
            } else if let Some(ConfigValue::Null) = &field.value {
                Value::Null
            } else {
                Value::String(String::new())
            }
        }
        ValueType::Number => {
            if let Some(ConfigValue::Number(n)) = &field.value {
                if n.fract() == 0.0 && *n >= i64::MIN as f64 && *n <= i64::MAX as f64 {
                    Value::Number(serde_json::Number::from(*n as i64))
                } else {
                    serde_json::Number::from_f64(*n)
                        .map(Value::Number)
                        .unwrap_or(Value::Null)
                }
            } else {
                Value::Number(serde_json::Number::from(0))
            }
        }
        ValueType::Boolean => {
            if let Some(ConfigValue::Boolean(b)) = &field.value {
                Value::Bool(*b)
            } else {
                Value::Bool(false)
            }
        }
        ValueType::Array => {
            if let Some(children) = &field.children {
                let arr: Vec<Value> = children.iter().map(field_to_json_value).collect();
                Value::Array(arr)
            } else {
                Value::Array(vec![])
            }
        }
        ValueType::Object => {
            if let Some(children) = &field.children {
                fields_to_json_value(children)
            } else {
                Value::Object(Map::new())
            }
        }
    }
}
