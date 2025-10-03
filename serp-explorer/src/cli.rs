pub mod utils;

use std::path::PathBuf;
use colored::Colorize;

use clap::Parser;
// use clap::Args;
// use clap::Subcommand;
// use clap::ValueEnum;

use serp_types::google_search_tbm_map::alpha;

/// Top-level CLI
#[derive(Parser, Debug)]
pub struct CommandLineInterface {
    /// One or more inputs:
    /// - literal paths
    /// - quoted glob patterns
    #[arg(long, short, num_args = 1.., required = true, value_name = "PATH|GLOB")]
    input: Vec<String>,
}

// --------------------------- IMPL ---------------------------

impl CommandLineInterface {
    pub fn load() -> Self {
        Self::parse()
    }
    pub async fn run(&self) {
        let source_paths = utils::resolve_file_path_patterns(&self.input)
            .expect("failed to resolve input file paths");
        process_files(&source_paths).await;
    }
}

// --------------------------- PIPELINE -----------------------

async fn process_files(src_paths: &[PathBuf]) {
    let total_files = src_paths.len();
    eprintln!("{}", format!("▷ total files: {}", total_files).cyan());
    for src_path in src_paths {
        eprintln!("{}", format!("▶︎ loading {}", src_path.to_str().unwrap().magenta()).cyan());
        let src = std::fs::read_to_string(&src_path).expect("read source file");
        let mut pipeline_ingestion = PipelineIngestion::new().await;
        let pipeline_result = alpha::ingest_payload(&src, &mut pipeline_ingestion).await;
        match pipeline_result {
            Ok(()) => (),
            Err(error) => {
                eprintln!("{}", format!("❌ {}", error.to_string().red()).cyan());
            }
        }
    }
}

pub struct PipelineIngestion {
    pub db_handle: sqlx::PgPool,
}

impl PipelineIngestion {
    pub async fn new() -> Self {
        let db_url = || -> &'static str {
            unimplemented!("TODO")
        };
        let db_handle = sqlx::postgres::PgPoolOptions::new()
            .connect(db_url())
            .await
            .unwrap();
        Self { db_handle }
    }
}

impl serp_types::google_search_tbm_map::alpha::HeaderPipelineSink for PipelineIngestion {
    async fn ingest_header_ok(
        &mut self,
        header: serp_types::google_search_tbm_map::alpha::payload_header::types::ResolvedHeaderInfo,
    ) {
        // TODO
        let _ = header;
        // eprintln!("{}", format!("  • header: ✅").green());
    }
    async fn ingest_header_err(
        &mut self,
        error: serp_types::google_search_tbm_map::alpha::payload_header::types::HeaderPipelineError,
    ) {
        eprintln!("{}", format!("  ❌ {}", error.to_string().red()).cyan());
    }
}

impl serp_types::google_search_tbm_map::alpha::EntityPipelineSink for PipelineIngestion {
    async fn ingest_entity_ok(
        &mut self,
        entity: serp_types::google_search_tbm_map::alpha::entity_model::Entity,
    ) {
        // TODO
        let _ = entity;
        // eprintln!("{}", format!("  • entity: ✅").green());
    }
    async fn ingest_entity_err(
        &mut self,
        error: serp_types::google_search_tbm_map::alpha::payload_page::types::RawTypedEntityError,
    ) {
        eprintln!("{}", format!("  ❌ {}", error.to_string().red()).cyan());
    }
}

impl serp_types::google_search_tbm_map::alpha::PipelineSink for PipelineIngestion {}

