use super::types::*;
use toml::{Table, Value};

pub fn parse_toml(content: &str) -> Result<Vec<ConfigField>, String> {
    let value: Table = content
        .parse::<Table>()
        .map_err(|e| format!("Invalid TOML: {}", e))?;

    Ok(parse_toml_table(&value, &mut 0))
}

fn parse_toml_table(table: &Table, id_counter: &mut i32) -> Vec<ConfigField> {
    let mut fields = Vec::new();

    for (key, value) in table {
        *id_counter += 1;
        let field = parse_toml_value(key, value, id_counter);
        fields.push(field);
    }

    fields
}

fn detect_array_item_type(arr: &[Value]) -> Option<ValueType> {
    arr.first().map(|v| match v {
        Value::String(_) => ValueType::String,
        Value::Integer(_) | Value::Float(_) => ValueType::Number,
        Value::Boolean(_) => ValueType::Boolean,
        Value::Array(_) => ValueType::Array,
        Value::Table(_) => ValueType::Object,
        Value::Datetime(_) => ValueType::String,
    })
}

fn parse_toml_value(key: &str, value: &Value, id_counter: &mut i32) -> ConfigField {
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
        Value::Integer(n) => ConfigField {
            id,
            key: key.to_string(),
            value_type: ValueType::Number,
            value: Some(ConfigValue::Number(*n as f64)),
            children: None,
            array_item_type: None,
        },
        Value::Float(n) => ConfigField {
            id,
            key: key.to_string(),
            value_type: ValueType::Number,
            value: Some(ConfigValue::Number(*n)),
            children: None,
            array_item_type: None,
        },
        Value::Boolean(b) => ConfigField {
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
                    parse_toml_value(&i.to_string(), v, id_counter)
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
        Value::Table(table) => {
            let children = parse_toml_table(table, id_counter);
            ConfigField {
                id,
                key: key.to_string(),
                value_type: ValueType::Object,
                value: None,
                children: Some(children),
                array_item_type: None,
            }
        }
        Value::Datetime(dt) => ConfigField {
            id,
            key: key.to_string(),
            value_type: ValueType::String,
            value: Some(ConfigValue::String(dt.to_string())),
            children: None,
            array_item_type: None,
        },
    }
}

pub fn serialize_toml(fields: &[ConfigField]) -> Result<String, String> {
    let table = fields_to_toml_table(fields);
    toml::to_string_pretty(&table).map_err(|e| format!("Failed to serialize TOML: {}", e))
}

fn fields_to_toml_table(fields: &[ConfigField]) -> Table {
    let mut table = Table::new();

    for field in fields {
        let value = field_to_toml_value(field);
        table.insert(field.key.clone(), value);
    }

    table
}

fn field_to_toml_value(field: &ConfigField) -> Value {
    match &field.value_type {
        ValueType::String => {
            if let Some(ConfigValue::String(s)) = &field.value {
                Value::String(s.clone())
            } else {
                Value::String(String::new())
            }
        }
        ValueType::Number => {
            if let Some(ConfigValue::Number(n)) = &field.value {
                if n.fract() == 0.0 {
                    Value::Integer(*n as i64)
                } else {
                    Value::Float(*n)
                }
            } else {
                Value::Integer(0)
            }
        }
        ValueType::Boolean => {
            if let Some(ConfigValue::Boolean(b)) = &field.value {
                Value::Boolean(*b)
            } else {
                Value::Boolean(false)
            }
        }
        ValueType::Array => {
            if let Some(children) = &field.children {
                let arr: Vec<Value> = children.iter().map(field_to_toml_value).collect();
                Value::Array(arr)
            } else {
                Value::Array(vec![])
            }
        }
        ValueType::Object => {
            if let Some(children) = &field.children {
                Value::Table(fields_to_toml_table(children))
            } else {
                Value::Table(Table::new())
            }
        }
    }
}
