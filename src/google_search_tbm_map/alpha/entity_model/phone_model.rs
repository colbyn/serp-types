#[derive(Debug, Clone)]
pub struct Phone {
    pub display: String,
    pub telephone_uri: String,
}

impl Phone {
    pub fn from_raw(typed: &autogen_serp_types::google_search_tbm_map::alpha::serp_entity::Root178) -> Self {
        let display = typed.0.0.clone();
        let telephone_uri = typed.0.5.0.0.clone();
        Self { display, telephone_uri }
    }
}