pub fn parse_obfuscated_json_payload(src: &str) -> Result<serde_json::Value, ParseRawPayloadError> {
    let src = match src.strip_suffix("/*\"\"*/") {
        Some(x) => x,
        None => {
            return Err(ParseRawPayloadError::UnexpectedObfuscatedJson {
                msg: String::from("unexpected top level payload obfuscation format")
            })
        }
    };
    let object = match serde_json::from_str::<serde_json::Value>(&src) {
        Ok(serde_json::Value::Object(xs)) => xs,
        Ok(_) => {
            return Err(ParseRawPayloadError::UnexpectedJson {
                msg: String::from("expecting JSON object")
            })
        }
        Err(error) => {
            return Err(ParseRawPayloadError::InvalidJson {
                msg: error.to_string(),
            })
        }
    };
    let target = match object.get("d") {
        Some(serde_json::Value::String(str)) => str,
        Some(_) => {
            return Err(ParseRawPayloadError::UnexpectedJson {
                msg: String::from("expecting JSON object with field 'd' as a string value")
            })
        }
        None => {
            return Err(ParseRawPayloadError::UnexpectedJson {
                msg: String::from("expecting JSON object with field 'd' (missing field)")
            })
        }
    };
    let target = match target.strip_prefix(")]}'\n") {
        Some(x) => x,
        None => {
            return Err(ParseRawPayloadError::UnexpectedObfuscatedJson {
                msg: String::from("unexpected inner target payload obfuscation format")
            })
        }
    };
    let result_target = match serde_json::from_str::<serde_json::Value>(target) {
        Ok(x) => x,
        Err(error) => {
            return Err(ParseRawPayloadError::InvalidJson {
                msg: format!("sub-level JSON: {error}"),
            })
        }
    };
    Ok(result_target)
}

#[derive(Debug, Clone)]
pub enum ParseRawPayloadError {
    UnexpectedObfuscatedJson { msg: String },
    InvalidJson { msg: String },
    UnexpectedJson { msg: String },
}

impl std::fmt::Display for ParseRawPayloadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnexpectedObfuscatedJson { msg } => {
                write!(f, "ParseRawPayloadError::UnexpectedObfuscatedJson: {msg}")
            }
            Self::InvalidJson { msg } => {
                write!(f, "ParseRawPayloadError::InvalidJson: {msg}")
            }
            Self::UnexpectedJson { msg } => {
                write!(f, "ParseRawPayloadError::UnexpectedJson: {msg}")
            }
        }
    }
}

impl std::error::Error for ParseRawPayloadError {}
