pub struct RawReviewsFields<'a> (
    pub Option<&'a autogen_serp_types::google_search_tbm_map::alpha::serp_entity::Root4>,
    pub Option<&'a autogen_serp_types::google_search_tbm_map::alpha::serp_entity::Root142>,
);

impl<'a> RawReviewsFields<'a> {
    pub fn ingest(self) -> Option<BusinessReviews> {
        // super::print_field(&self.0?, 0);
        let reviews_score = self.0?.7.as_ref()?.0;
        let reviews_total = self.0?.8.as_ref()?.0;
        let reviews_link = self.0?.3
            .as_ref()
            .map(|field| {
                field.0.0.clone()
            });
        let review_highlight = self.1
            .and_then(|field| {
                field.1.0.1.as_ref()
            })
            .and_then(|field| {
                field.0.get(0)
            })
            .and_then(|field| {
                match &field {
                    autogen_serp_types::google_search_tbm_map::alpha::serp_entity::Root1421010Item::V1(str) => Some(str),
                    _ => None
                }
            })
            .cloned();
        Some(BusinessReviews { reviews_total, reviews_score, reviews_link, review_highlight })
    }
}

#[derive(Debug, Clone)]
pub struct BusinessReviews {
    pub reviews_total: i64,
    pub reviews_score: f64,
    pub reviews_link: Option<String>,
    pub review_highlight: Option<String>,
}


