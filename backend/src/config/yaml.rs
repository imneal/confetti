use super::types::*;
use serde_yaml::{Mapping, Value};

pub fn parse_yaml(content: &str) -> Result<Vec<ConfigField>, String> {
    let value: Value =
        serde_yaml::from_str(content).map_err(|e| format!("Invalid YAML: {}", e))?;

    match value {
        Value::Mapping(map) => Ok(parse_yaml_mapping(&map, &mut 0)),
        _ => Err("YAML root must be a mapping".to_string()),
    }
}

fn parse_yaml_mapping(map: &Mapping, id_counter: &mut i32) -> Vec<ConfigField> {
    let mut fields = Vec::new();

    for (key, value) in map {
        if let Value::String(key_str) = key {
            *id_counter += 1;
            let field = parse_yaml_value(key_str, value, id_counter);
            fields.push(field);
        }
    }

    fields
}

fn detect_array_item_type(arr: &[Value]) -> Option<ValueType> {
    arr.first().map(|v| match v {
        Value::String(_) => ValueType::String,
        Value::Number(_) => ValueType::Number,
        Value::Bool(_) => ValueType::Boolean,
        Value::Sequence(_) => ValueType::Array,
        Value::Mapping(_) => ValueType::Object,
        Value::Null => ValueType::String,
        Value::Tagged(tagged) => match &tagged.value {
            Value::String(_) => ValueType::String,
            Value::Number(_) => ValueType::Number,
            Value::Bool(_) => ValueType::Boolean,
            Value::Sequence(_) => ValueType::Array,
            Value::Mapping(_) => ValueType::Object,
            _ => ValueType::String,
        },
    })
}

fn parse_yaml_value(key: &str, value: &Value, id_counter: &mut i32) -> ConfigField {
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
        Value::Sequence(arr) => {
            let array_item_type = detect_array_item_type(arr);
            let children: Vec<ConfigField> = arr
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    *id_counter += 1;
                    parse_yaml_value(&i.to_string(), v, id_counter)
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
        Value::Mapping(map) => {
            let children = parse_yaml_mapping(map, id_counter);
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
        Value::Tagged(tagged) => parse_yaml_value(key, &tagged.value, id_counter),
    }
}

pub fn serialize_yaml(fields: &[ConfigField]) -> Result<String, String> {
    let value = fields_to_yaml_value(fields);
    serde_yaml::to_string(&value).map_err(|e| format!("Failed to serialize YAML: {}", e))
}

fn fields_to_yaml_value(fields: &[ConfigField]) -> Value {
    let mut map = Mapping::new();

    for field in fields {
        let key = Value::String(field.key.clone());
        let value = field_to_yaml_value(field);
        map.insert(key, value);
    }

    Value::Mapping(map)
}

fn field_to_yaml_value(field: &ConfigField) -> Value {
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
                    Value::Number(serde_yaml::Number::from(*n as i64))
                } else {
                    Value::Number(serde_yaml::Number::from(*n))
                }
            } else {
                Value::Number(serde_yaml::Number::from(0))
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
                let arr: Vec<Value> = children.iter().map(field_to_yaml_value).collect();
                Value::Sequence(arr)
            } else {
                Value::Sequence(vec![])
            }
        }
        ValueType::Object => {
            if let Some(children) = &field.children {
                fields_to_yaml_value(children)
            } else {
                Value::Mapping(Mapping::new())
            }
        }
    }
}
