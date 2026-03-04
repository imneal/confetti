use axum::Json;

use crate::config::{
    parse_config as do_parse, serialize_config as do_serialize, 
    detect_format as do_detect, convert_config as do_convert, 
    ConfigFormat, ParseRequest, ParseResponse, SerializeRequest, 
    SerializeResponse, DetectRequest, DetectResponse, ConvertRequest,
};
use crate::error::AppError;

pub async fn health_check() -> Json<serde_json::Value> {
    Json(serde_json::json!({
        "status": "ok",
        "service": "confetti-api"
    }))
}

pub async fn parse_config(
    Json(payload): Json<ParseRequest>,
) -> Result<Json<ParseResponse>, AppError> {
    let format = ConfigFormat::from_str(&payload.format)
        .ok_or_else(|| AppError::InvalidFormat(format!("Unknown format: {}", payload.format)))?;

    match do_parse(&payload.content, &format) {
        Ok(fields) => Ok(Json(ParseResponse {
            success: true,
            fields: Some(fields),
            error: None,
            detected_format: Some(format.as_str().to_string()),
        })),
        Err(e) => Ok(Json(ParseResponse {
            success: false,
            fields: None,
            error: Some(e),
            detected_format: None,
        })),
    }
}

pub async fn serialize_config(
    Json(payload): Json<SerializeRequest>,
) -> Result<Json<SerializeResponse>, AppError> {
    let format = ConfigFormat::from_str(&payload.format)
        .ok_or_else(|| AppError::InvalidFormat(format!("Unknown format: {}", payload.format)))?;

    match do_serialize(&payload.fields, &format) {
        Ok(content) => Ok(Json(SerializeResponse {
            success: true,
            content: Some(content),
            error: None,
        })),
        Err(e) => Ok(Json(SerializeResponse {
            success: false,
            content: None,
            error: Some(e),
        })),
    }
}

pub async fn detect_format(
    Json(payload): Json<DetectRequest>,
) -> Json<DetectResponse> {
    let format = do_detect(&payload.content);
    Json(DetectResponse {
        success: format.is_some(),
        format: format.map(|f| f.as_str().to_string()),
    })
}

pub async fn convert_config(
    Json(payload): Json<ConvertRequest>,
) -> Result<Json<SerializeResponse>, AppError> {
    let from_format = ConfigFormat::from_str(&payload.from_format)
        .ok_or_else(|| AppError::InvalidFormat(format!("Unknown format: {}", payload.from_format)))?;
    let to_format = ConfigFormat::from_str(&payload.to_format)
        .ok_or_else(|| AppError::InvalidFormat(format!("Unknown format: {}", payload.to_format)))?;

    match do_convert(&payload.fields, &from_format, &to_format) {
        Ok(content) => Ok(Json(SerializeResponse {
            success: true,
            content: Some(content),
            error: None,
        })),
        Err(e) => Ok(Json(SerializeResponse {
            success: false,
            content: None,
            error: Some(e),
        })),
    }
}
