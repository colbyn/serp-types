
// ————————————————————————————————————————————————————————————————————————————
// TYPES
// ————————————————————————————————————————————————————————————————————————————

pub mod types {
    use serde::Deserialize;

    pub const JQ_FILTER_EXPRESSION: &'static str = "select(.[64] != null) | .[64] | .[] | select(length == 2) | .[1] | .";

    #[derive(Debug, Clone)]
    pub enum SerpEtlError {
        FilterFailed { msg: String },
        InvalidJson { msg: String },
    }

    #[derive(Debug, Clone, Deserialize)]
    pub struct RawTypedEntity(pub autogen_serp_types::google_search_tbm_map::alpha::serp_entity::Root);

    #[derive(Debug, Clone)]
    pub enum RawTypedEntityError {
        UnexpectedJson { msg: String },
    }
}

// ————————————————————————————————————————————————————————————————————————————
// ENTITY LIST EXTRACT
// ————————————————————————————————————————————————————————————————————————————

pub fn extract_serp_from_payload(
    payload: &serde_json::Value,
) -> Result<Vec<serde_json::Value>, types::SerpEtlError> {
    let outputs = crate::jq_exec::run_jaq(types::JQ_FILTER_EXPRESSION, payload)
        .map_err(|error| {
            types::SerpEtlError::FilterFailed { msg: error.to_string() }
        })
        .map(|value| {
            value
                .into_iter()
                .map(|s| {
                    serde_json::from_str::<serde_json::Value>(&s)
                        .map_err(|error| {
                            types::SerpEtlError::InvalidJson { msg: error.to_string() }
                        })
                })
                .collect::<Vec<_>>()
        })?;
    let mut entities = Vec::<serde_json::Value>::with_capacity(outputs.len());
    for stream in outputs {
        entities.push(stream?);
    }
    Ok(entities)
}

impl std::fmt::Display for types::SerpEtlError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::FilterFailed { msg } => write!(f, "SerpEtlError::FilterFailed {msg}"),
            Self::InvalidJson { msg } => write!(f, "SerpEtlError::InvalidJson {msg}"),
        }
    }
}
impl std::error::Error for types::SerpEtlError {}

// ————————————————————————————————————————————————————————————————————————————
// TODO IMPLs
// ————————————————————————————————————————————————————————————————————————————
impl types::RawTypedEntity {
    pub fn load(json_entity: serde_json::Value) -> Result<Self, types::RawTypedEntityError> {
        serde_json::from_value::<Self>(json_entity)
            .map_err(|error| {
                types::RawTypedEntityError::UnexpectedJson {
                    msg: error.to_string()
                }
            })
    }
}

impl std::fmt::Display for types::RawTypedEntityError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnexpectedJson { msg } => write!(f, "RawTypedEntityError::UnexpectedJson: {msg}")
        }
    }
}

// ————————————————————————————————————————————————————————————————————————————
// TODO IMPLs
// ————————————————————————————————————————————————————————————————————————————

// ————————————————————————————————————————————————————————————————————————————
// TODO IMPLs
// ————————————————————————————————————————————————————————————————————————————

