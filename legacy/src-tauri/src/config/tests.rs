#[cfg(test)]
mod converter_tests {
    use crate::config::converter::{parse_config, serialize_config, detect_format, convert_config};
    use crate::config::types::*;

    #[test]
    fn test_parse_json_format() {
        let content = r#"{"name": "test"}"#;
        let result = parse_config(content, &ConfigFormat::Json);
        assert!(result.success);
        assert_eq!(result.fields.unwrap()[0].key, "name");
    }

    #[test]
    fn test_parse_yaml_format() {
        let content = "name: test";
        let result = parse_config(content, &ConfigFormat::Yaml);
        assert!(result.success);
        assert_eq!(result.fields.unwrap()[0].key, "name");
    }

    #[test]
    fn test_parse_toml_format() {
        let content = r#"name = "test""#;
        let result = parse_config(content, &ConfigFormat::Toml);
        assert!(result.success);
        assert_eq!(result.fields.unwrap()[0].key, "name");
    }

    #[test]
    fn test_parse_env_format() {
        let content = "NAME=test";
        let result = parse_config(content, &ConfigFormat::Env);
        assert!(result.success);
        assert_eq!(result.fields.unwrap()[0].key, "NAME");
    }

    #[test]
    fn test_serialize_to_json() {
        let fields = vec![ConfigField {
            id: "1".to_string(),
            key: "name".to_string(),
            value_type: ValueType::String,
            value: Some(ConfigValue::String("test".to_string())),
            children: None,
            array_item_type: None,
        }];
        let result = serialize_config(&fields, &ConfigFormat::Json);
        assert!(result.success);
        assert!(result.content.unwrap().contains("\"name\""));
    }

    #[test]
    fn test_detect_json() {
        let content = r#"{"name": "test"}"#;
        assert_eq!(detect_format(content), Some(ConfigFormat::Json));
    }

    #[test]
    fn test_detect_yaml() {
        let content = "name: test\ncount: 42";
        assert_eq!(detect_format(content), Some(ConfigFormat::Yaml));
    }

    #[test]
    fn test_detect_toml() {
        let content = r#"name = "test""#;
        assert_eq!(detect_format(content), Some(ConfigFormat::Toml));
    }

    #[test]
    fn test_detect_toml_inline_array() {
        let content = "local=[{test=2}]";
        assert_eq!(detect_format(content), Some(ConfigFormat::Toml));
    }

    #[test]
    fn test_detect_env() {
        let content = "DATABASE_URL=postgres://localhost";
        assert_eq!(detect_format(content), Some(ConfigFormat::Env));
    }

    #[test]
    fn test_convert_json_to_yaml() {
        let fields = vec![ConfigField {
            id: "1".to_string(),
            key: "name".to_string(),
            value_type: ValueType::String,
            value: Some(ConfigValue::String("test".to_string())),
            children: None,
            array_item_type: None,
        }];
        let result = convert_config(&fields, &ConfigFormat::Json, &ConfigFormat::Yaml);
        assert!(result.success);
        assert!(result.content.unwrap().contains("name"));
    }
}

#[cfg(test)]
mod json_tests {
    use crate::config::json::{parse_json, serialize_json};
    use crate::config::types::*;

    #[test]
    fn test_parse_simple_string() {
        let content = r#"{"name": "test"}"#;
        let result = parse_json(content).unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].key, "name");
        assert_eq!(result[0].value_type, ValueType::String);
    }

    #[test]
    fn test_parse_number() {
        let content = r#"{"count": 42}"#;
        let result = parse_json(content).unwrap();
        assert_eq!(result[0].value_type, ValueType::Number);
    }

    #[test]
    fn test_parse_boolean() {
        let content = r#"{"enabled": true}"#;
        let result = parse_json(content).unwrap();
        assert_eq!(result[0].value_type, ValueType::Boolean);
    }

    #[test]
    fn test_parse_array() {
        let content = r#"{"items": [1, 2, 3]}"#;
        let result = parse_json(content).unwrap();
        assert_eq!(result[0].value_type, ValueType::Array);
        assert_eq!(result[0].array_item_type, Some(ValueType::Number));
    }

    #[test]
    fn test_parse_object() {
        let content = r#"{"database": {"host": "localhost"}}"#;
        let result = parse_json(content).unwrap();
        assert_eq!(result[0].value_type, ValueType::Object);
    }

    #[test]
    fn test_parse_null() {
        let content = r#"{"empty": null}"#;
        let result = parse_json(content).unwrap();
        assert!(matches!(&result[0].value, Some(ConfigValue::Null)));
    }

    #[test]
    fn test_parse_invalid_json() {
        let content = r#"{"invalid": }"#;
        let result = parse_json(content);
        assert!(result.is_err());
    }

    #[test]
    fn test_serialize_simple() {
        let fields = vec![ConfigField {
            id: "1".to_string(),
            key: "name".to_string(),
            value_type: ValueType::String,
            value: Some(ConfigValue::String("test".to_string())),
            children: None,
            array_item_type: None,
        }];
        let result = serialize_json(&fields).unwrap();
        assert!(result.contains("\"name\""));
        assert!(result.contains("\"test\""));
    }

    #[test]
    fn test_roundtrip() {
        let original = r#"{"name":"test","count":42}"#;
        let parsed = parse_json(original).unwrap();
        let serialized = serialize_json(&parsed).unwrap();
        let reparsed = parse_json(&serialized).unwrap();
        assert_eq!(parsed.len(), reparsed.len());
    }
}

#[cfg(test)]
mod toml_tests {
    use crate::config::toml_format::{parse_toml, serialize_toml};
    use crate::config::types::*;

    #[test]
    fn test_parse_simple_string() {
        let content = r#"name = "test""#;
        let result = parse_toml(content).unwrap();
        assert_eq!(result[0].key, "name");
    }

    #[test]
    fn test_parse_integer() {
        let content = "count = 42";
        let result = parse_toml(content).unwrap();
        assert_eq!(result[0].value_type, ValueType::Number);
    }

    #[test]
    fn test_parse_boolean() {
        let content = "enabled = true";
        let result = parse_toml(content).unwrap();
        assert_eq!(result[0].value_type, ValueType::Boolean);
    }

    #[test]
    fn test_parse_array() {
        let content = "items = [1, 2, 3]";
        let result = parse_toml(content).unwrap();
        assert_eq!(result[0].value_type, ValueType::Array);
        assert_eq!(result[0].array_item_type, Some(ValueType::Number));
    }

    #[test]
    fn test_parse_inline_table_array() {
        let content = r#"users = [{name = "Alice"}, {name = "Bob"}]"#;
        let result = parse_toml(content).unwrap();
        assert_eq!(result[0].value_type, ValueType::Array);
        assert_eq!(result[0].array_item_type, Some(ValueType::Object));
    }

    #[test]
    fn test_parse_table() {
        let content = r#"
[database]
host = "localhost"
port = 5432
"#;
        let result = parse_toml(content).unwrap();
        assert_eq!(result[0].key, "database");
        assert_eq!(result[0].value_type, ValueType::Object);
    }

    #[test]
    fn test_parse_array_of_tables() {
        let content = r#"
[[products]]
name = "Apple"

[[products]]
name = "Banana"
"#;
        let result = parse_toml(content).unwrap();
        assert_eq!(result[0].key, "products");
        assert_eq!(result[0].value_type, ValueType::Array);
    }

    #[test]
    fn test_parse_invalid_toml() {
        let content = "invalid = [";
        let result = parse_toml(content);
        assert!(result.is_err());
    }

    #[test]
    fn test_serialize_simple() {
        let fields = vec![ConfigField {
            id: "1".to_string(),
            key: "name".to_string(),
            value_type: ValueType::String,
            value: Some(ConfigValue::String("test".to_string())),
            children: None,
            array_item_type: None,
        }];
        let result = serialize_toml(&fields).unwrap();
        assert!(result.contains("name"));
        assert!(result.contains("test"));
    }

    #[test]
    fn test_roundtrip() {
        let original = r#"name = "test"
count = 42"#;
        let parsed = parse_toml(original).unwrap();
        let serialized = serialize_toml(&parsed).unwrap();
        let reparsed = parse_toml(&serialized).unwrap();
        assert_eq!(parsed.len(), reparsed.len());
    }
}

#[cfg(test)]
mod yaml_tests {
    use crate::config::yaml::{parse_yaml, serialize_yaml};
    use crate::config::types::*;

    #[test]
    fn test_parse_simple_string() {
        let content = "name: test";
        let result = parse_yaml(content).unwrap();
        assert_eq!(result[0].key, "name");
    }

    #[test]
    fn test_parse_number() {
        let content = "count: 42";
        let result = parse_yaml(content).unwrap();
        assert_eq!(result[0].value_type, ValueType::Number);
    }

    #[test]
    fn test_parse_boolean() {
        let content = "enabled: true";
        let result = parse_yaml(content).unwrap();
        assert_eq!(result[0].value_type, ValueType::Boolean);
    }

    #[test]
    fn test_parse_array() {
        let content = "items: [1, 2, 3]";
        let result = parse_yaml(content).unwrap();
        assert_eq!(result[0].value_type, ValueType::Array);
        assert_eq!(result[0].array_item_type, Some(ValueType::Number));
    }

    #[test]
    fn test_parse_nested_object() {
        let content = r#"database:
  host: localhost
  port: 5432"#;
        let result = parse_yaml(content).unwrap();
        assert_eq!(result[0].value_type, ValueType::Object);
    }

    #[test]
    fn test_parse_null() {
        let content = "empty: null";
        let result = parse_yaml(content).unwrap();
        assert!(matches!(&result[0].value, Some(ConfigValue::Null)));
    }

    #[test]
    fn test_parse_invalid_yaml() {
        let content = "invalid:\n  - item\n item2";
        let result = parse_yaml(content);
        assert!(result.is_err());
    }

    #[test]
    fn test_serialize_simple() {
        let fields = vec![ConfigField {
            id: "1".to_string(),
            key: "name".to_string(),
            value_type: ValueType::String,
            value: Some(ConfigValue::String("test".to_string())),
            children: None,
            array_item_type: None,
        }];
        let result = serialize_yaml(&fields).unwrap();
        assert!(result.contains("name"));
        assert!(result.contains("test"));
    }

    #[test]
    fn test_roundtrip() {
        let original = "name: test\ncount: 42";
        let parsed = parse_yaml(original).unwrap();
        let serialized = serialize_yaml(&parsed).unwrap();
        let reparsed = parse_yaml(&serialized).unwrap();
        assert_eq!(parsed.len(), reparsed.len());
    }
}

#[cfg(test)]
mod env_tests {
    use crate::config::env::{parse_env, serialize_env};
    use crate::config::types::*;

    #[test]
    fn test_parse_simple() {
        let content = "DATABASE_URL=postgres://localhost/db";
        let result = parse_env(content).unwrap();
        assert_eq!(result[0].key, "DATABASE_URL");
    }

    #[test]
    fn test_parse_quoted_value() {
        let content = r#"MESSAGE="Hello World""#;
        let result = parse_env(content).unwrap();
        assert!(matches!(&result[0].value, Some(ConfigValue::String(s)) if s == "Hello World"));
    }

    #[test]
    fn test_parse_empty_value() {
        let content = "EMPTY=";
        let result = parse_env(content).unwrap();
        assert!(matches!(&result[0].value, Some(ConfigValue::String(s)) if s.is_empty()));
    }

    #[test]
    fn test_parse_with_equals_in_value() {
        let content = "EQUATION=a=b+c";
        let result = parse_env(content).unwrap();
        assert!(matches!(&result[0].value, Some(ConfigValue::String(s)) if s == "a=b+c"));
    }

    #[test]
    fn test_parse_comment() {
        let content = "# This is a comment\nKEY=value";
        let result = parse_env(content).unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].key, "KEY");
    }

    #[test]
    fn test_serialize_simple() {
        let fields = vec![ConfigField {
            id: "1".to_string(),
            key: "DATABASE_URL".to_string(),
            value_type: ValueType::String,
            value: Some(ConfigValue::String("postgres://localhost".to_string())),
            children: None,
            array_item_type: None,
        }];
        let result = serialize_env(&fields, None);
        assert!(result.contains("DATABASE_URL="));
    }

    #[test]
    fn test_serialize_nested_object() {
        let fields = vec![ConfigField {
            id: "1".to_string(),
            key: "database".to_string(),
            value_type: ValueType::Object,
            value: None,
            children: Some(vec![ConfigField {
                id: "2".to_string(),
                key: "host".to_string(),
                value_type: ValueType::String,
                value: Some(ConfigValue::String("localhost".to_string())),
                children: None,
                array_item_type: None,
            }]),
            array_item_type: None,
        }];
        let result = serialize_env(&fields, None);
        assert!(result.contains("DATABASE_HOST="));
    }

    #[test]
    fn test_roundtrip() {
        let original = "KEY1=value1\nKEY2=value2";
        let parsed = parse_env(original).unwrap();
        let serialized = serialize_env(&parsed, None);
        let reparsed = parse_env(&serialized).unwrap();
        assert_eq!(parsed.len(), reparsed.len());
    }
}

#[cfg(test)]
mod edge_case_tests {
    use crate::config::json::parse_json;
    use crate::config::toml_format::parse_toml;
    use crate::config::yaml::parse_yaml;
    use crate::config::types::*;

    #[test]
    fn test_json_large_number() {
        let content = r#"{"big": 9007199254740991}"#;
        let result = parse_json(content).unwrap();
        assert!(matches!(&result[0].value, Some(ConfigValue::Number(_))));
    }

    #[test]
    fn test_json_negative_number() {
        let content = r#"{"negative": -42}"#;
        let result = parse_json(content).unwrap();
        assert!(matches!(&result[0].value, Some(ConfigValue::Number(n)) if *n == -42.0));
    }

    #[test]
    fn test_json_nested_arrays() {
        let content = r#"{"matrix": [[1,2],[3,4]]}"#;
        let result = parse_json(content).unwrap();
        assert_eq!(result[0].array_item_type, Some(ValueType::Array));
    }

    #[test]
    fn test_toml_negative_number() {
        let content = "negative = -42";
        let result = parse_toml(content).unwrap();
        assert!(matches!(&result[0].value, Some(ConfigValue::Number(n)) if *n == -42.0));
    }

    #[test]
    fn test_yaml_colon_in_value() {
        let content = "time: \"12:30:00\"";
        let result = parse_yaml(content).unwrap();
        assert!(matches!(&result[0].value, Some(ConfigValue::String(s)) if s == "12:30:00"));
    }

    #[test]
    fn test_complex_nested_structure() {
        let content = r#"{
            "servers": [
                {
                    "name": "primary",
                    "config": {
                        "host": "localhost",
                        "ports": [8080, 8443]
                    }
                }
            ]
        }"#;
        let result = parse_json(content).unwrap();
        assert_eq!(result[0].key, "servers");
        assert_eq!(result[0].value_type, ValueType::Array);
    }
}
