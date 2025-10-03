pub mod entity_model;
pub mod payload_page;
pub mod payload_header;
pub mod payload_parser;

#[allow(async_fn_in_trait)]
pub trait HeaderPipelineSink {
    async fn ingest_header_ok(&mut self, header: payload_header::types::ResolvedHeaderInfo);
    async fn ingest_header_err(&mut self, error: payload_header::types::HeaderPipelineError);
}

#[allow(async_fn_in_trait)]
pub trait EntityPipelineSink {
    async fn ingest_entity_ok(&mut self, entity: entity_model::Entity);
    async fn ingest_entity_err(&mut self, error: payload_page::types::RawTypedEntityError);
}

pub trait PipelineSink: HeaderPipelineSink + EntityPipelineSink {}

pub async fn ingest_payload<S: PipelineSink>(src: &str, sink: &mut S) -> Result<(), PipelineError> {
    let json_payload = payload_parser::parse_obfuscated_json_payload(src)
        .map_err(|error| {
            PipelineError::ParseRawPayloadError(error)
        })?;
    // - -
    match payload_header::header_pipeline(&json_payload) {
        Ok(header) => {
            sink.ingest_header_ok(header).await;
        }
        Err(error) => {
            sink.ingest_header_err(error).await;
        }
    }
    // - -
    let entities = match payload_page::extract_serp_from_payload(&json_payload) {
        Err(error) => {
            return Err(PipelineError::EntitySerpEtlError(error))
        }
        Ok(page) => page,
    };
    for entity_value in entities {
        let typed = payload_page::types::RawTypedEntity::load(entity_value);
        let typed = match typed {
            Ok(x) => x,
            Err(error) => {
                sink.ingest_entity_err(error).await;
                continue;
            }
        };
        // - -
        let resolved = entity_model::Entity::from_raw(&typed.0);
        sink.ingest_entity_ok(resolved).await;
    }
    // - -
    Ok(())
}

#[derive(Debug, Clone)]
pub enum PipelineError {
    ParseRawPayloadError(payload_parser::ParseRawPayloadError),
    EntitySerpEtlError(payload_page::types::SerpEtlError),
}
impl std::fmt::Display for PipelineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ParseRawPayloadError(error) => error.fmt(f),
            Self::EntitySerpEtlError(error) => error.fmt(f),
        }
    }
}
impl std::error::Error for PipelineError {}

