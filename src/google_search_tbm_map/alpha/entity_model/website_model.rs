#[derive(Debug, Clone)]
pub struct Website {
    pub link: String,
    pub domain: String,
}

impl Website {
    pub fn from_raw(
        root7: &autogen_serp_types::google_search_tbm_map::alpha::serp_entity::Root7
    ) -> Option<Self> {
        let link = root7.0.as_ref()?.0.clone();
        let domain = root7.1.as_ref()?.clone();
        Some(Self { link, domain })
    }
}