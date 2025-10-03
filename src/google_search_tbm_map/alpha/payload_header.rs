// ————————————————————————————————————————————————————————————————————————————
// TYPES
// ————————————————————————————————————————————————————————————————————————————

pub mod types {
    use serde::Deserialize;

    pub const JQ_FILTER_EXPRESSION: &'static str = "del(.[64])";
    
    #[derive(Debug, Clone)]
    pub struct JsonHeaderExtract(pub serde_json::Value);

    #[derive(Debug, Clone)]
    pub enum JsonHeaderExtractError {
        FilterFailed { msg: String },
        InvalidJson { msg: String },
    }
    
    #[derive(Debug, Clone, Deserialize)]
    pub struct TypedHeaderExtract(pub autogen_serp_types::google_search_tbm_map::alpha::payload_header::Root);

    #[derive(Debug, Clone)]
    pub enum TypedHeaderExtractError {
        DeserializationFailed(String),
    }

    #[derive(Debug, Clone)]
    pub struct ResolvedHeaderInfo {
        pub search_query: String,
    }

    #[derive(Debug, Clone)]
    pub enum HeaderPipelineError {
        JsonHeaderExtractError(JsonHeaderExtractError),
        TypedHeaderExtractError(TypedHeaderExtractError),
    }
}

// ————————————————————————————————————————————————————————————————————————————
// JSON HEADER EXTRACT IMPLs
// ————————————————————————————————————————————————————————————————————————————

impl types::JsonHeaderExtract {
    pub fn load(payload: &serde_json::Value) -> Result<Self, types::JsonHeaderExtractError> {
        crate::jq_exec::run_jaq(types::JQ_FILTER_EXPRESSION, payload)
            .map_err(|error| {
                types::JsonHeaderExtractError::FilterFailed { msg: error.to_string() }
            })
            .and_then(|results| {
                if results.len() != 1 {
                    return Err(types::JsonHeaderExtractError::FilterFailed {
                        msg: String::from("expecting a single json stream output"),
                    })
                }
                Ok(results.into_iter().next().unwrap())
            })
            .and_then(|src| {
                serde_json::from_str::<serde_json::Value>(&src)
                    .map_err(|error| {
                        types::JsonHeaderExtractError::InvalidJson { msg: error.to_string() }
                    })
            })
            .map(types::JsonHeaderExtract)
    }
}
impl std::fmt::Display for types::JsonHeaderExtractError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::FilterFailed { msg } => write!(f, "JsonHeaderExtractError::FilterFailed: {msg}"),
            Self::InvalidJson { msg } => write!(f, "JsonHeaderExtractError::InvalidJson: {msg}"),
        }
    }
}
impl std::error::Error for types::JsonHeaderExtractError {}

// ————————————————————————————————————————————————————————————————————————————
// TYPED HEADER EXTRACT IMPLs
// ————————————————————————————————————————————————————————————————————————————

impl types::TypedHeaderExtract {
    pub fn load(payload: types::JsonHeaderExtract) -> Result<Self, types::TypedHeaderExtractError> {
        serde_json::from_value::<Self>(payload.0)
            .map_err(|error| {
                types::TypedHeaderExtractError::DeserializationFailed(error.to_string())
            })
    }
}

impl std::fmt::Display for types::TypedHeaderExtractError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DeserializationFailed(msg) => write!(f, "TypedHeaderExtractError::DeserializationFailed: {msg}")
        }
    }
}

// ————————————————————————————————————————————————————————————————————————————
// RESOLVED HEADER INFO IMPLs
// ————————————————————————————————————————————————————————————————————————————

impl types::ResolvedHeaderInfo {
    pub fn load(extract: &types::TypedHeaderExtract) -> Self {
        let search_query = extract.0.0.0.clone();
        Self { search_query: search_query }
    }
}

// ————————————————————————————————————————————————————————————————————————————
// PIPELINE
// ————————————————————————————————————————————————————————————————————————————

pub fn header_pipeline(
    payload: &serde_json::Value,
) -> Result<types::ResolvedHeaderInfo, types::HeaderPipelineError> {
    types::JsonHeaderExtract::load(&payload)
        .map_err(types::HeaderPipelineError::JsonHeaderExtractError)
        .and_then(|value| {
            types::TypedHeaderExtract::load(value.clone())
                .map_err(types::HeaderPipelineError::TypedHeaderExtractError)
        })
        .map(|ty| types::ResolvedHeaderInfo::load(&ty))
}


impl std::fmt::Display for types::HeaderPipelineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::JsonHeaderExtractError(error) => error.fmt(f),
            Self::TypedHeaderExtractError(error) => error.fmt(f),
        }
    }
}
