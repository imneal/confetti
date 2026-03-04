#[cfg(test)]
mod converter_tests {
    use crate::config::converter::{convert_config, parse_config, serialize_config};
    use crate::config::types::*;

    #[test]
    fn test_parse_json_format() {
        let content = r#"{"name": "test"}"#;
        let result = parse_config(content, &ConfigFormat::Json).unwrap();
        assert_eq!(result[0].key, "name");
    }

    #[test]
    fn test_parse_yaml_format() {
        let content = "name: test";
        let result = parse_config(content, &ConfigFormat::Yaml).unwrap();
        assert_eq!(result[0].key, "name");
    }

    #[test]
    fn test_parse_toml_format() {
        let content = r#"name = "test""#;
        let result = parse_config(content, &ConfigFormat::Toml).unwrap();
        assert_eq!(result[0].key, "name");
    }

    #[test]
    fn test_parse_env_format() {
        let content = "NAME=test";
        let result = parse_config(content, &ConfigFormat::Env).unwrap();
        assert_eq!(result[0].key, "NAME");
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
        let result = serialize_config(&fields, &ConfigFormat::Json).unwrap();
        assert!(result.contains("\"name\""));
        assert!(result.contains("\"test\""));
    }

    #[test]
    fn test_serialize_to_yaml() {
        let fields = vec![ConfigField {
            id: "1".to_string(),
            key: "name".to_string(),
            value_type: ValueType::String,
            value: Some(ConfigValue::String("test".to_string())),
            children: None,
            array_item_type: None,
        }];
        let result = serialize_config(&fields, &ConfigFormat::Yaml).unwrap();
        assert!(result.contains("name"));
        assert!(result.contains("test"));
    }

    #[test]
    fn test_serialize_to_toml() {
        let fields = vec![ConfigField {
            id: "1".to_string(),
            key: "name".to_string(),
            value_type: ValueType::String,
            value: Some(ConfigValue::String("test".to_string())),
            children: None,
            array_item_type: None,
        }];
        let result = serialize_config(&fields, &ConfigFormat::Toml).unwrap();
        assert!(result.contains("name"));
        assert!(result.contains("test"));
    }

    #[test]
    fn test_serialize_to_env() {
        let fields = vec![ConfigField {
            id: "1".to_string(),
            key: "name".to_string(),
            value_type: ValueType::String,
            value: Some(ConfigValue::String("test".to_string())),
            children: None,
            array_item_type: None,
        }];
        let result = serialize_config(&fields, &ConfigFormat::Env).unwrap();
        assert!(result.contains("NAME="));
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
        let result = convert_config(&fields, &ConfigFormat::Json, &ConfigFormat::Yaml).unwrap();
        assert!(result.contains("name"));
    }

    #[test]
    fn test_convert_yaml_to_toml() {
        let fields = vec![ConfigField {
            id: "1".to_string(),
            key: "name".to_string(),
            value_type: ValueType::String,
            value: Some(ConfigValue::String("test".to_string())),
            children: None,
            array_item_type: None,
        }];
        let result = convert_config(&fields, &ConfigFormat::Yaml, &ConfigFormat::Toml).unwrap();
        assert!(result.contains("name"));
    }

    #[test]
    fn test_convert_preserves_nested_structure() {
        let fields = vec![ConfigField {
            id: "1".to_string(),
            key: "database".to_string(),
            value_type: ValueType::Object,
            value: None,
            children: Some(vec![
                ConfigField {
                    id: "2".to_string(),
                    key: "host".to_string(),
                    value_type: ValueType::String,
                    value: Some(ConfigValue::String("localhost".to_string())),
                    children: None,
                    array_item_type: None,
                },
                ConfigField {
                    id: "3".to_string(),
                    key: "port".to_string(),
                    value_type: ValueType::Number,
                    value: Some(ConfigValue::Number(5432.0)),
                    children: None,
                    array_item_type: None,
                },
            ]),
            array_item_type: None,
        }];

        let json_result = serialize_config(&fields, &ConfigFormat::Json).unwrap();
        assert!(json_result.contains("database"));
        assert!(json_result.contains("host"));
        assert!(json_result.contains("port"));

        let yaml_result = serialize_config(&fields, &ConfigFormat::Yaml).unwrap();
        assert!(yaml_result.contains("database"));
        assert!(yaml_result.contains("host"));
        assert!(yaml_result.contains("port"));

        let toml_result = serialize_config(&fields, &ConfigFormat::Toml).unwrap();
        assert!(toml_result.contains("database"));
        assert!(toml_result.contains("host"));
        assert!(toml_result.contains("port"));
    }

    #[test]
    fn test_roundtrip_json() {
        let original = r#"{"name":"test","count":42,"enabled":true}"#;
        let parsed = parse_config(original, &ConfigFormat::Json).unwrap();
        let serialized = serialize_config(&parsed, &ConfigFormat::Json).unwrap();
        let reparsed = parse_config(&serialized, &ConfigFormat::Json).unwrap();
        assert_eq!(parsed.len(), reparsed.len());
    }

    #[test]
    fn test_roundtrip_yaml() {
        let original = "name: test\ncount: 42";
        let parsed = parse_config(original, &ConfigFormat::Yaml).unwrap();
        let serialized = serialize_config(&parsed, &ConfigFormat::Yaml).unwrap();
        let reparsed = parse_config(&serialized, &ConfigFormat::Yaml).unwrap();
        assert_eq!(parsed.len(), reparsed.len());
    }

    #[test]
    fn test_roundtrip_toml() {
        let original = "name = \"test\"\ncount = 42";
        let parsed = parse_config(original, &ConfigFormat::Toml).unwrap();
        let serialized = serialize_config(&parsed, &ConfigFormat::Toml).unwrap();
        let reparsed = parse_config(&serialized, &ConfigFormat::Toml).unwrap();
        assert_eq!(parsed.len(), reparsed.len());
    }

    #[test]
    fn test_roundtrip_env() {
        let original = "NAME=test\nCOUNT=42";
        let parsed = parse_config(original, &ConfigFormat::Env).unwrap();
        let serialized = serialize_config(&parsed, &ConfigFormat::Env).unwrap();
        let reparsed = parse_config(&serialized, &ConfigFormat::Env).unwrap();
        assert_eq!(parsed.len(), reparsed.len());
    }
}

#[cfg(test)]
mod cross_format_tests {
    use crate::config::converter::{parse_config, serialize_config};
    use crate::config::types::*;

    #[test]
    fn test_json_to_yaml_conversion() {
        let json = r#"{"name": "test", "count": 42}"#;
        let parsed = parse_config(json, &ConfigFormat::Json).unwrap();
        let yaml = serialize_config(&parsed, &ConfigFormat::Yaml).unwrap();
        let reparsed = parse_config(&yaml, &ConfigFormat::Yaml).unwrap();
        assert_eq!(parsed.len(), reparsed.len());
    }

    #[test]
    fn test_yaml_to_json_conversion() {
        let yaml = "name: test\ncount: 42";
        let parsed = parse_config(yaml, &ConfigFormat::Yaml).unwrap();
        let json = serialize_config(&parsed, &ConfigFormat::Json).unwrap();
        let reparsed = parse_config(&json, &ConfigFormat::Json).unwrap();
        assert_eq!(parsed.len(), reparsed.len());
    }

    #[test]
    fn test_json_to_toml_conversion() {
        let json = r#"{"name": "test", "count": 42}"#;
        let parsed = parse_config(json, &ConfigFormat::Json).unwrap();
        let toml = serialize_config(&parsed, &ConfigFormat::Toml).unwrap();
        let reparsed = parse_config(&toml, &ConfigFormat::Toml).unwrap();
        assert_eq!(parsed.len(), reparsed.len());
    }

    #[test]
    fn test_toml_to_json_conversion() {
        let toml = "name = \"test\"\ncount = 42";
        let parsed = parse_config(toml, &ConfigFormat::Toml).unwrap();
        let json = serialize_config(&parsed, &ConfigFormat::Json).unwrap();
        let reparsed = parse_config(&json, &ConfigFormat::Json).unwrap();
        assert_eq!(parsed.len(), reparsed.len());
    }

    #[test]
    fn test_yaml_to_toml_conversion() {
        let yaml = "name: test\ncount: 42";
        let parsed = parse_config(yaml, &ConfigFormat::Yaml).unwrap();
        let toml = serialize_config(&parsed, &ConfigFormat::Toml).unwrap();
        let reparsed = parse_config(&toml, &ConfigFormat::Toml).unwrap();
        assert_eq!(parsed.len(), reparsed.len());
    }

    #[test]
    fn test_toml_to_yaml_conversion() {
        let toml = "name = \"test\"\ncount = 42";
        let parsed = parse_config(toml, &ConfigFormat::Toml).unwrap();
        let yaml = serialize_config(&parsed, &ConfigFormat::Yaml).unwrap();
        let reparsed = parse_config(&yaml, &ConfigFormat::Yaml).unwrap();
        assert_eq!(parsed.len(), reparsed.len());
    }

    #[test]
    fn test_complex_nested_conversion() {
        let json = r#"{
            "server": {
                "host": "localhost",
                "port": 8080,
                "ssl": {
                    "enabled": true,
                    "cert": "/path/to/cert"
                }
            },
            "database": {
                "url": "postgres://localhost/db"
            }
        }"#;

        let parsed = parse_config(json, &ConfigFormat::Json).unwrap();

        // Convert to YAML and back
        let yaml = serialize_config(&parsed, &ConfigFormat::Yaml).unwrap();
        let from_yaml = parse_config(&yaml, &ConfigFormat::Yaml).unwrap();
        assert_eq!(parsed.len(), from_yaml.len());

        // Convert to TOML and back
        let toml = serialize_config(&parsed, &ConfigFormat::Toml).unwrap();
        let from_toml = parse_config(&toml, &ConfigFormat::Toml).unwrap();
        assert_eq!(parsed.len(), from_toml.len());
    }

    #[test]
    fn test_array_conversion_across_formats() {
        let json = r#"{"items": [1, 2, 3]}"#;
        let parsed = parse_config(json, &ConfigFormat::Json).unwrap();

        let yaml = serialize_config(&parsed, &ConfigFormat::Yaml).unwrap();
        let from_yaml = parse_config(&yaml, &ConfigFormat::Yaml).unwrap();
        assert_eq!(from_yaml[0].children.as_ref().unwrap().len(), 3);

        let toml = serialize_config(&parsed, &ConfigFormat::Toml).unwrap();
        let from_toml = parse_config(&toml, &ConfigFormat::Toml).unwrap();
        assert_eq!(from_toml[0].children.as_ref().unwrap().len(), 3);
    }

    #[test]
    fn test_array_of_objects_conversion() {
        let json = r#"{"users": [{"name": "Alice"}, {"name": "Bob"}]}"#;
        let parsed = parse_config(json, &ConfigFormat::Json).unwrap();

        let yaml = serialize_config(&parsed, &ConfigFormat::Yaml).unwrap();
        let from_yaml = parse_config(&yaml, &ConfigFormat::Yaml).unwrap();
        assert_eq!(from_yaml[0].children.as_ref().unwrap().len(), 2);

        let toml = serialize_config(&parsed, &ConfigFormat::Toml).unwrap();
        let from_toml = parse_config(&toml, &ConfigFormat::Toml).unwrap();
        assert_eq!(from_toml[0].children.as_ref().unwrap().len(), 2);
    }

    #[test]
    fn test_boolean_conversion() {
        let json = r#"{"enabled": true, "disabled": false}"#;
        let parsed = parse_config(json, &ConfigFormat::Json).unwrap();

        let yaml = serialize_config(&parsed, &ConfigFormat::Yaml).unwrap();
        assert!(yaml.contains("true") || yaml.contains("false"));

        let toml = serialize_config(&parsed, &ConfigFormat::Toml).unwrap();
        assert!(toml.contains("true") || toml.contains("false"));
    }

    #[test]
    fn test_null_handling_in_conversion() {
        let json = r#"{"empty": null}"#;
        let parsed = parse_config(json, &ConfigFormat::Json).unwrap();

        // YAML supports null
        let yaml = serialize_config(&parsed, &ConfigFormat::Yaml).unwrap();
        let from_yaml = parse_config(&yaml, &ConfigFormat::Yaml).unwrap();
        assert_eq!(from_yaml.len(), 1);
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
        assert!(matches!(&result[0].value, Some(ConfigValue::String(s)) if s == "test"));
    }

    #[test]
    fn test_parse_simple_number() {
        let content = r#"{"count": 42}"#;
        let result = parse_json(content).unwrap();
        assert_eq!(result[0].value_type, ValueType::Number);
        assert!(matches!(&result[0].value, Some(ConfigValue::Number(n)) if *n == 42.0));
    }

    #[test]
    fn test_parse_float_number() {
        let content = r#"{"price": 19.99}"#;
        let result = parse_json(content).unwrap();
        assert!(
            matches!(&result[0].value, Some(ConfigValue::Number(n)) if (*n - 19.99).abs() < 0.001)
        );
    }

    #[test]
    fn test_parse_boolean_true() {
        let content = r#"{"enabled": true}"#;
        let result = parse_json(content).unwrap();
        assert_eq!(result[0].value_type, ValueType::Boolean);
        assert!(matches!(&result[0].value, Some(ConfigValue::Boolean(true))));
    }

    #[test]
    fn test_parse_boolean_false() {
        let content = r#"{"disabled": false}"#;
        let result = parse_json(content).unwrap();
        assert!(matches!(
            &result[0].value,
            Some(ConfigValue::Boolean(false))
        ));
    }

    #[test]
    fn test_parse_null() {
        let content = r#"{"empty": null}"#;
        let result = parse_json(content).unwrap();
        assert!(matches!(&result[0].value, Some(ConfigValue::Null)));
    }

    #[test]
    fn test_parse_simple_array() {
        let content = r#"{"items": [1, 2, 3]}"#;
        let result = parse_json(content).unwrap();
        assert_eq!(result[0].value_type, ValueType::Array);
        assert_eq!(result[0].array_item_type, Some(ValueType::Number));
        let children = result[0].children.as_ref().unwrap();
        assert_eq!(children.len(), 3);
    }

    #[test]
    fn test_parse_string_array() {
        let content = r#"{"tags": ["a", "b", "c"]}"#;
        let result = parse_json(content).unwrap();
        assert_eq!(result[0].array_item_type, Some(ValueType::String));
        let children = result[0].children.as_ref().unwrap();
        assert_eq!(children.len(), 3);
        assert!(matches!(&children[0].value, Some(ConfigValue::String(s)) if s == "a"));
    }

    #[test]
    fn test_parse_array_of_objects() {
        let content = r#"{"users": [{"name": "Alice"}, {"name": "Bob"}]}"#;
        let result = parse_json(content).unwrap();
        assert_eq!(result[0].array_item_type, Some(ValueType::Object));
        let children = result[0].children.as_ref().unwrap();
        assert_eq!(children.len(), 2);
        assert_eq!(children[0].value_type, ValueType::Object);
    }

    #[test]
    fn test_parse_nested_object() {
        let content = r#"{"database": {"host": "localhost", "port": 5432}}"#;
        let result = parse_json(content).unwrap();
        assert_eq!(result[0].value_type, ValueType::Object);
        let children = result[0].children.as_ref().unwrap();
        assert_eq!(children.len(), 2);
    }

    #[test]
    fn test_parse_deeply_nested() {
        let content = r#"{"a": {"b": {"c": {"d": "deep"}}}}"#;
        let result = parse_json(content).unwrap();
        let a = &result[0];
        let b = &a.children.as_ref().unwrap()[0];
        let c = &b.children.as_ref().unwrap()[0];
        let d = &c.children.as_ref().unwrap()[0];
        assert!(matches!(&d.value, Some(ConfigValue::String(s)) if s == "deep"));
    }

    #[test]
    fn test_parse_empty_object() {
        let content = r#"{}"#;
        let result = parse_json(content).unwrap();
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn test_parse_empty_array() {
        let content = r#"{"items": []}"#;
        let result = parse_json(content).unwrap();
        assert_eq!(result[0].children.as_ref().unwrap().len(), 0);
        assert_eq!(result[0].array_item_type, None);
    }

    #[test]
    fn test_parse_mixed_types() {
        let content = r#"{"str": "hello", "num": 42, "bool": true, "arr": [1,2], "obj": {"a": 1}}"#;
        let result = parse_json(content).unwrap();
        assert_eq!(result.len(), 5);
    }

    #[test]
    fn test_parse_special_characters_in_string() {
        let content = r#"{"message": "Hello\nWorld\t!"}"#;
        let result = parse_json(content).unwrap();
        assert!(matches!(&result[0].value, Some(ConfigValue::String(s)) if s.contains('\n')));
    }

    #[test]
    fn test_parse_unicode() {
        let content = r#"{"greeting": "こんにちは"}"#;
        let result = parse_json(content).unwrap();
        assert!(matches!(&result[0].value, Some(ConfigValue::String(s)) if s == "こんにちは"));
    }

    #[test]
    fn test_parse_invalid_json() {
        let content = r#"{"invalid": }"#;
        let result = parse_json(content);
        assert!(result.is_err());
    }

    #[test]
    fn test_parse_non_object_root() {
        let content = r#"[1, 2, 3]"#;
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
    fn test_serialize_number_integer() {
        let fields = vec![ConfigField {
            id: "1".to_string(),
            key: "count".to_string(),
            value_type: ValueType::Number,
            value: Some(ConfigValue::Number(42.0)),
            children: None,
            array_item_type: None,
        }];
        let result = serialize_json(&fields).unwrap();
        assert!(result.contains("42"));
        assert!(!result.contains("42.0"));
    }

    #[test]
    fn test_serialize_array() {
        let fields = vec![ConfigField {
            id: "1".to_string(),
            key: "items".to_string(),
            value_type: ValueType::Array,
            value: None,
            children: Some(vec![ConfigField {
                id: "2".to_string(),
                key: "0".to_string(),
                value_type: ValueType::Number,
                value: Some(ConfigValue::Number(1.0)),
                children: None,
                array_item_type: None,
            }]),
            array_item_type: Some(ValueType::Number),
        }];
        let result = serialize_json(&fields).unwrap();
        assert!(result.contains("["));
        assert!(result.contains("1"));
    }

    #[test]
    fn test_roundtrip() {
        let original = r#"{"name":"test","count":42,"enabled":true}"#;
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
        assert!(matches!(&result[0].value, Some(ConfigValue::String(s)) if s == "test"));
    }

    #[test]
    fn test_parse_integer() {
        let content = "count = 42";
        let result = parse_toml(content).unwrap();
        assert_eq!(result[0].value_type, ValueType::Number);
        assert!(matches!(&result[0].value, Some(ConfigValue::Number(n)) if *n == 42.0));
    }

    #[test]
    fn test_parse_float() {
        let content = "price = 19.99";
        let result = parse_toml(content).unwrap();
        assert!(
            matches!(&result[0].value, Some(ConfigValue::Number(n)) if (*n - 19.99).abs() < 0.001)
        );
    }

    #[test]
    fn test_parse_boolean() {
        let content = "enabled = true\ndisabled = false";
        let result = parse_toml(content).unwrap();
        assert_eq!(result.len(), 2);
    }

    #[test]
    fn test_parse_simple_array() {
        let content = "items = [1, 2, 3]";
        let result = parse_toml(content).unwrap();
        assert_eq!(result[0].value_type, ValueType::Array);
        assert_eq!(result[0].array_item_type, Some(ValueType::Number));
        assert_eq!(result[0].children.as_ref().unwrap().len(), 3);
    }

    #[test]
    fn test_parse_string_array() {
        let content = r#"tags = ["a", "b", "c"]"#;
        let result = parse_toml(content).unwrap();
        assert_eq!(result[0].array_item_type, Some(ValueType::String));
    }

    #[test]
    fn test_parse_inline_table_array() {
        let content = r#"users = [{name = "Alice"}, {name = "Bob"}]"#;
        let result = parse_toml(content).unwrap();
        assert_eq!(result[0].value_type, ValueType::Array);
        assert_eq!(result[0].array_item_type, Some(ValueType::Object));
        let children = result[0].children.as_ref().unwrap();
        assert_eq!(children.len(), 2);
        assert_eq!(children[0].value_type, ValueType::Object);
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
        let children = result[0].children.as_ref().unwrap();
        assert_eq!(children.len(), 2);
    }

    #[test]
    fn test_parse_nested_tables() {
        let content = r#"
[server.database]
host = "localhost"
"#;
        let result = parse_toml(content).unwrap();
        assert_eq!(result[0].key, "server");
        let db = &result[0].children.as_ref().unwrap()[0];
        assert_eq!(db.key, "database");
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
        assert_eq!(result[0].children.as_ref().unwrap().len(), 2);
    }

    #[test]
    fn test_parse_datetime() {
        let content = "created = 2024-01-15T10:30:00Z";
        let result = parse_toml(content).unwrap();
        assert_eq!(result[0].value_type, ValueType::String);
    }

    #[test]
    fn test_parse_multiline_string() {
        let content = r#"description = """
This is a
multiline string
""""#;
        let result = parse_toml(content).unwrap();
        assert!(matches!(&result[0].value, Some(ConfigValue::String(s)) if s.contains('\n')));
    }

    #[test]
    fn test_parse_literal_string() {
        let content = r#"path = 'C:\Users\name'"#;
        let result = parse_toml(content).unwrap();
        assert!(matches!(&result[0].value, Some(ConfigValue::String(s)) if s.contains('\\')));
    }

    #[test]
    fn test_parse_inline_table() {
        let content = r#"point = { x = 1, y = 2 }"#;
        let result = parse_toml(content).unwrap();
        assert_eq!(result[0].value_type, ValueType::Object);
        assert_eq!(result[0].children.as_ref().unwrap().len(), 2);
    }

    #[test]
    fn test_parse_mixed_array() {
        // TOML doesn't allow mixed type arrays, this should still parse
        // but all items will be treated based on first item type
        let content = "items = [1, 2, 3]";
        let result = parse_toml(content).unwrap();
        assert_eq!(result[0].array_item_type, Some(ValueType::Number));
    }

    #[test]
    fn test_parse_empty_array() {
        let content = "items = []";
        let result = parse_toml(content).unwrap();
        assert_eq!(result[0].children.as_ref().unwrap().len(), 0);
        assert_eq!(result[0].array_item_type, None);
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
    fn test_serialize_integer() {
        let fields = vec![ConfigField {
            id: "1".to_string(),
            key: "count".to_string(),
            value_type: ValueType::Number,
            value: Some(ConfigValue::Number(42.0)),
            children: None,
            array_item_type: None,
        }];
        let result = serialize_toml(&fields).unwrap();
        assert!(result.contains("42"));
    }

    #[test]
    fn test_serialize_array_of_objects() {
        let fields = vec![ConfigField {
            id: "1".to_string(),
            key: "items".to_string(),
            value_type: ValueType::Array,
            value: None,
            children: Some(vec![ConfigField {
                id: "2".to_string(),
                key: "0".to_string(),
                value_type: ValueType::Object,
                value: None,
                children: Some(vec![ConfigField {
                    id: "3".to_string(),
                    key: "name".to_string(),
                    value_type: ValueType::String,
                    value: Some(ConfigValue::String("test".to_string())),
                    children: None,
                    array_item_type: None,
                }]),
                array_item_type: None,
            }]),
            array_item_type: Some(ValueType::Object),
        }];
        let result = serialize_toml(&fields).unwrap();
        assert!(result.contains("items"));
    }

    #[test]
    fn test_roundtrip_simple() {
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
    use crate::config::types::*;
    use crate::config::yaml::{parse_yaml, serialize_yaml};

    #[test]
    fn test_parse_simple_string() {
        let content = "name: test";
        let result = parse_yaml(content).unwrap();
        assert_eq!(result[0].key, "name");
        assert!(matches!(&result[0].value, Some(ConfigValue::String(s)) if s == "test"));
    }

    #[test]
    fn test_parse_quoted_string() {
        let content = r#"name: "test value""#;
        let result = parse_yaml(content).unwrap();
        assert!(matches!(&result[0].value, Some(ConfigValue::String(s)) if s == "test value"));
    }

    #[test]
    fn test_parse_number() {
        let content = "count: 42";
        let result = parse_yaml(content).unwrap();
        assert_eq!(result[0].value_type, ValueType::Number);
    }

    #[test]
    fn test_parse_float() {
        let content = "price: 19.99";
        let result = parse_yaml(content).unwrap();
        assert!(
            matches!(&result[0].value, Some(ConfigValue::Number(n)) if (*n - 19.99).abs() < 0.001)
        );
    }

    #[test]
    fn test_parse_boolean_true() {
        let content = "enabled: true";
        let result = parse_yaml(content).unwrap();
        assert!(matches!(&result[0].value, Some(ConfigValue::Boolean(true))));
    }

    #[test]
    fn test_parse_boolean_yes() {
        // serde_yaml 0.9+ follows YAML 1.2 spec which treats "yes" as string
        // Only "true" and "false" are booleans
        let content = "enabled: yes";
        let result = parse_yaml(content).unwrap();
        // In YAML 1.2, "yes" is a string, not boolean
        assert!(matches!(&result[0].value, Some(ConfigValue::String(s)) if s == "yes"));
    }

    #[test]
    fn test_parse_null() {
        let content = "empty: null";
        let result = parse_yaml(content).unwrap();
        assert!(matches!(&result[0].value, Some(ConfigValue::Null)));
    }

    #[test]
    fn test_parse_null_tilde() {
        let content = "empty: ~";
        let result = parse_yaml(content).unwrap();
        assert!(matches!(&result[0].value, Some(ConfigValue::Null)));
    }

    #[test]
    fn test_parse_array_inline() {
        let content = "items: [1, 2, 3]";
        let result = parse_yaml(content).unwrap();
        assert_eq!(result[0].value_type, ValueType::Array);
        assert_eq!(result[0].array_item_type, Some(ValueType::Number));
    }

    #[test]
    fn test_parse_array_block() {
        let content = r#"items:
  - apple
  - banana
  - cherry"#;
        let result = parse_yaml(content).unwrap();
        assert_eq!(result[0].value_type, ValueType::Array);
        assert_eq!(result[0].array_item_type, Some(ValueType::String));
        assert_eq!(result[0].children.as_ref().unwrap().len(), 3);
    }

    #[test]
    fn test_parse_array_of_objects() {
        let content = r#"users:
  - name: Alice
    age: 30
  - name: Bob
    age: 25"#;
        let result = parse_yaml(content).unwrap();
        assert_eq!(result[0].array_item_type, Some(ValueType::Object));
        let children = result[0].children.as_ref().unwrap();
        assert_eq!(children.len(), 2);
    }

    #[test]
    fn test_parse_nested_object() {
        let content = r#"database:
  host: localhost
  port: 5432"#;
        let result = parse_yaml(content).unwrap();
        assert_eq!(result[0].value_type, ValueType::Object);
        assert_eq!(result[0].children.as_ref().unwrap().len(), 2);
    }

    #[test]
    fn test_parse_deeply_nested() {
        let content = r#"a:
  b:
    c:
      d: deep"#;
        let result = parse_yaml(content).unwrap();
        let a = &result[0];
        let b = &a.children.as_ref().unwrap()[0];
        let c = &b.children.as_ref().unwrap()[0];
        let d = &c.children.as_ref().unwrap()[0];
        assert!(matches!(&d.value, Some(ConfigValue::String(s)) if s == "deep"));
    }

    #[test]
    fn test_parse_multiline_string_literal() {
        let content = r#"description: |
  This is a
  multiline string"#;
        let result = parse_yaml(content).unwrap();
        assert!(matches!(&result[0].value, Some(ConfigValue::String(s)) if s.contains('\n')));
    }

    #[test]
    fn test_parse_multiline_string_folded() {
        let content = r#"description: >
  This is a
  folded string"#;
        let result = parse_yaml(content).unwrap();
        assert_eq!(result[0].value_type, ValueType::String);
    }

    #[test]
    fn test_parse_anchor_and_alias() {
        let content = r#"defaults: &defaults
  adapter: postgres
development:
  <<: *defaults
  database: dev_db"#;
        let result = parse_yaml(content).unwrap();
        assert!(result.len() >= 2);
    }

    #[test]
    fn test_parse_empty_value() {
        let content = "empty:";
        let result = parse_yaml(content).unwrap();
        assert!(matches!(&result[0].value, Some(ConfigValue::Null)));
    }

    #[test]
    fn test_parse_document_separator() {
        let content = r#"---
name: test"#;
        let result = parse_yaml(content).unwrap();
        assert_eq!(result[0].key, "name");
    }

    #[test]
    fn test_parse_invalid_yaml() {
        let content = "invalid:\n  - item\n item2"; // bad indentation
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
    fn test_serialize_array() {
        let fields = vec![ConfigField {
            id: "1".to_string(),
            key: "items".to_string(),
            value_type: ValueType::Array,
            value: None,
            children: Some(vec![ConfigField {
                id: "2".to_string(),
                key: "0".to_string(),
                value_type: ValueType::String,
                value: Some(ConfigValue::String("a".to_string())),
                children: None,
                array_item_type: None,
            }]),
            array_item_type: Some(ValueType::String),
        }];
        let result = serialize_yaml(&fields).unwrap();
        assert!(result.contains("items"));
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
        assert!(
            matches!(&result[0].value, Some(ConfigValue::String(s)) if s == "postgres://localhost/db")
        );
    }

    #[test]
    fn test_parse_quoted_value() {
        let content = r#"MESSAGE="Hello World""#;
        let result = parse_env(content).unwrap();
        assert!(matches!(&result[0].value, Some(ConfigValue::String(s)) if s == "Hello World"));
    }

    #[test]
    fn test_parse_single_quoted() {
        let content = "PATH='/usr/local/bin'";
        let result = parse_env(content).unwrap();
        assert!(matches!(&result[0].value, Some(ConfigValue::String(s)) if s == "/usr/local/bin"));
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
    fn test_parse_inline_comment_not_supported() {
        // ENV format typically doesn't support inline comments
        let content = "KEY=value # comment";
        let result = parse_env(content).unwrap();
        // The comment becomes part of the value
        assert!(matches!(&result[0].value, Some(ConfigValue::String(s)) if s.contains("#")));
    }

    #[test]
    fn test_parse_multiple_lines() {
        let content = "KEY1=value1\nKEY2=value2\nKEY3=value3";
        let result = parse_env(content).unwrap();
        assert_eq!(result.len(), 3);
    }

    #[test]
    fn test_parse_empty_lines() {
        let content = "KEY1=value1\n\n\nKEY2=value2";
        let result = parse_env(content).unwrap();
        assert_eq!(result.len(), 2);
    }

    #[test]
    fn test_parse_whitespace_trimming() {
        let content = "  KEY  =  value  ";
        let result = parse_env(content).unwrap();
        assert_eq!(result[0].key, "KEY");
        assert!(matches!(&result[0].value, Some(ConfigValue::String(s)) if s == "value"));
    }

    #[test]
    fn test_parse_lowercase_key() {
        let content = "lowercase_key=value";
        let result = parse_env(content).unwrap();
        assert_eq!(result[0].key, "lowercase_key");
    }

    #[test]
    fn test_parse_special_characters_in_value() {
        let content = r#"SPECIAL="!@#$%^&*()""#;
        let result = parse_env(content).unwrap();
        assert!(matches!(&result[0].value, Some(ConfigValue::String(s)) if s == "!@#$%^&*()"));
    }

    #[test]
    fn test_parse_url_value() {
        let content = "API_URL=https://api.example.com/v1?key=abc&secret=xyz";
        let result = parse_env(content).unwrap();
        assert!(matches!(&result[0].value, Some(ConfigValue::String(s)) if s.contains("https://")));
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
    fn test_serialize_uppercase_key() {
        let fields = vec![ConfigField {
            id: "1".to_string(),
            key: "myKey".to_string(),
            value_type: ValueType::String,
            value: Some(ConfigValue::String("value".to_string())),
            children: None,
            array_item_type: None,
        }];
        let result = serialize_env(&fields, None);
        assert!(result.contains("MYKEY="));
    }

    #[test]
    fn test_serialize_with_spaces() {
        let fields = vec![ConfigField {
            id: "1".to_string(),
            key: "MESSAGE".to_string(),
            value_type: ValueType::String,
            value: Some(ConfigValue::String("Hello World".to_string())),
            children: None,
            array_item_type: None,
        }];
        let result = serialize_env(&fields, None);
        assert!(result.contains("\"Hello World\""));
    }

    #[test]
    fn test_serialize_number() {
        let fields = vec![ConfigField {
            id: "1".to_string(),
            key: "PORT".to_string(),
            value_type: ValueType::Number,
            value: Some(ConfigValue::Number(3000.0)),
            children: None,
            array_item_type: None,
        }];
        let result = serialize_env(&fields, None);
        assert!(result.contains("PORT=3000"));
    }

    #[test]
    fn test_serialize_boolean() {
        let fields = vec![ConfigField {
            id: "1".to_string(),
            key: "DEBUG".to_string(),
            value_type: ValueType::Boolean,
            value: Some(ConfigValue::Boolean(true)),
            children: None,
            array_item_type: None,
        }];
        let result = serialize_env(&fields, None);
        assert!(result.contains("DEBUG=true"));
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
    fn test_serialize_array() {
        let fields = vec![ConfigField {
            id: "1".to_string(),
            key: "HOSTS".to_string(),
            value_type: ValueType::Array,
            value: None,
            children: Some(vec![
                ConfigField {
                    id: "2".to_string(),
                    key: "0".to_string(),
                    value_type: ValueType::String,
                    value: Some(ConfigValue::String("host1".to_string())),
                    children: None,
                    array_item_type: None,
                },
                ConfigField {
                    id: "3".to_string(),
                    key: "1".to_string(),
                    value_type: ValueType::String,
                    value: Some(ConfigValue::String("host2".to_string())),
                    children: None,
                    array_item_type: None,
                },
            ]),
            array_item_type: Some(ValueType::String),
        }];
        let result = serialize_env(&fields, None);
        assert!(result.contains("HOSTS="));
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
mod detect_format_tests {
    use crate::config::converter::detect_format;
    use crate::config::types::ConfigFormat;

    #[test]
    fn test_detect_json_object() {
        let content = r#"{"name": "test"}"#;
        assert_eq!(detect_format(content), Some(ConfigFormat::Json));
    }

    #[test]
    fn test_detect_json_with_whitespace() {
        let content = r#"
        {
            "name": "test"
        }
        "#;
        assert_eq!(detect_format(content), Some(ConfigFormat::Json));
    }

    #[test]
    fn test_detect_yaml_simple() {
        let content = "name: test\ncount: 42";
        assert_eq!(detect_format(content), Some(ConfigFormat::Yaml));
    }

    #[test]
    fn test_detect_yaml_with_document_start() {
        let content = "---\nname: test";
        assert_eq!(detect_format(content), Some(ConfigFormat::Yaml));
    }

    #[test]
    fn test_detect_toml_with_space_equals() {
        let content = "name = \"test\"";
        assert_eq!(detect_format(content), Some(ConfigFormat::Toml));
    }

    #[test]
    fn test_detect_toml_section() {
        let content = "[database]\nhost = \"localhost\"";
        assert_eq!(detect_format(content), Some(ConfigFormat::Toml));
    }

    #[test]
    fn test_detect_toml_array_of_tables() {
        let content = "[[items]]\nname = \"test\"";
        assert_eq!(detect_format(content), Some(ConfigFormat::Toml));
    }

    #[test]
    fn test_detect_toml_inline_array() {
        let content = "items = [1, 2, 3]";
        assert_eq!(detect_format(content), Some(ConfigFormat::Toml));
    }

    #[test]
    fn test_detect_toml_inline_table_array() {
        let content = "local=[{test=2}]";
        assert_eq!(detect_format(content), Some(ConfigFormat::Toml));
    }

    #[test]
    fn test_detect_toml_inline_table_array_with_spaces() {
        let content = "local = [{test = 2}]";
        assert_eq!(detect_format(content), Some(ConfigFormat::Toml));
    }

    #[test]
    fn test_detect_env_simple() {
        let content = "DATABASE_URL=postgres://localhost";
        assert_eq!(detect_format(content), Some(ConfigFormat::Env));
    }

    #[test]
    fn test_detect_env_multiple() {
        let content = "KEY1=value1\nKEY2=value2";
        assert_eq!(detect_format(content), Some(ConfigFormat::Env));
    }

    #[test]
    fn test_detect_env_with_comments() {
        let content = "# Comment\nKEY=value";
        assert_eq!(detect_format(content), Some(ConfigFormat::Env));
    }

    #[test]
    fn test_detect_env_quoted() {
        let content = r#"MESSAGE="Hello World""#;
        assert_eq!(detect_format(content), Some(ConfigFormat::Env));
    }

    #[test]
    fn test_detect_not_env_with_array() {
        // Should NOT be detected as ENV because value starts with [
        let content = "items=[1,2,3]";
        assert_ne!(detect_format(content), Some(ConfigFormat::Env));
    }

    #[test]
    fn test_detect_not_env_with_object() {
        // Should NOT be detected as ENV because value starts with {
        let content = "config={key=value}";
        assert_ne!(detect_format(content), Some(ConfigFormat::Env));
    }

    #[test]
    fn test_detect_ambiguous_prefers_toml() {
        // This could be ENV or TOML, but TOML patterns should win
        let content = "name = \"test\"";
        assert_eq!(detect_format(content), Some(ConfigFormat::Toml));
    }
}

#[cfg(test)]
mod edge_case_tests {
    use crate::config::json::parse_json;
    use crate::config::toml_format::parse_toml;
    use crate::config::types::*;
    use crate::config::yaml::parse_yaml;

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
    fn test_json_scientific_notation() {
        let content = r#"{"scientific": 1.23e10}"#;
        let result = parse_json(content).unwrap();
        assert!(matches!(&result[0].value, Some(ConfigValue::Number(_))));
    }

    #[test]
    fn test_json_empty_string() {
        let content = r#"{"empty": ""}"#;
        let result = parse_json(content).unwrap();
        assert!(matches!(&result[0].value, Some(ConfigValue::String(s)) if s.is_empty()));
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
    fn test_toml_hex_number() {
        let content = "hex = 0xDEADBEEF";
        let result = parse_toml(content).unwrap();
        assert_eq!(result[0].value_type, ValueType::Number);
    }

    #[test]
    fn test_toml_binary_number() {
        let content = "bin = 0b11010110";
        let result = parse_toml(content).unwrap();
        assert_eq!(result[0].value_type, ValueType::Number);
    }

    #[test]
    fn test_toml_octal_number() {
        let content = "oct = 0o755";
        let result = parse_toml(content).unwrap();
        assert_eq!(result[0].value_type, ValueType::Number);
    }

    #[test]
    fn test_toml_inf() {
        let content = "inf_val = inf";
        let result = parse_toml(content).unwrap();
        assert_eq!(result[0].value_type, ValueType::Number);
    }

    #[test]
    fn test_toml_nan() {
        let content = "nan_val = nan";
        let result = parse_toml(content).unwrap();
        assert_eq!(result[0].value_type, ValueType::Number);
    }

    #[test]
    fn test_yaml_special_string_true() {
        // "true" as string, not boolean
        let content = r#"value: "true""#;
        let result = parse_yaml(content).unwrap();
        assert_eq!(result[0].value_type, ValueType::String);
    }

    #[test]
    fn test_yaml_special_string_null() {
        // "null" as string, not null
        let content = r#"value: "null""#;
        let result = parse_yaml(content).unwrap();
        assert_eq!(result[0].value_type, ValueType::String);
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
                        "ports": [8080, 8443],
                        "ssl": {
                            "enabled": true,
                            "cert": "/path/to/cert"
                        }
                    }
                }
            ]
        }"#;
        let result = parse_json(content).unwrap();
        assert_eq!(result[0].key, "servers");
        assert_eq!(result[0].value_type, ValueType::Array);
    }
}
