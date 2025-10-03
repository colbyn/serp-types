#[derive(Debug, Clone, Copy)]
pub struct RawDescriptionFields<'a>(
    pub Option<&'a autogen_serp_types::google_search_tbm_map::alpha::serp_entity::Root32>,
);

impl<'a> RawDescriptionFields<'a> {
    pub fn ingest(self) -> Option<Descriptions> {
        let short_description = self.0?.0.1.clone();
        let long_description = self.0?.1.1.clone();
        Some(Descriptions { short_description, long_description })
    }
}

#[derive(Debug, Clone)]
pub struct Descriptions {
    pub short_description: String,
    pub long_description: String,
}

