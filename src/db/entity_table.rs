use serde::{Deserialize, Serialize};
use sqlx::types::Json;
use sqlx::FromRow;
use crate::google_search_tbm_map::alpha::entity_model::schedule_model::BusinessHoursSchedule;

#[derive(Debug, Clone, FromRow, Serialize, Deserialize)]
pub struct BusinessEntityRow {
    pub place_id: String,
    pub display_name: Option<String>,
    pub full_address: Option<String>,
    pub description_short: Option<String>,
    pub description_long: Option<String>,
    pub phone_display: Option<String>,
    pub phone_uri: Option<String>,
    pub reviews_total: Option<i64>,
    pub reviews_score: Option<f64>,
    pub reviews_link: Option<String>,
    pub review_highlight: Option<String>,
    /// Serialized/Deserialized as JSON
    pub schedule_hours: Option<Json<BusinessHoursSchedule>>,
    pub website_link: Option<String>,
    pub website_domain: Option<String>,
    pub neighborhood_name: Option<String>,
    pub city_and_state: Option<String>,
    pub display_category_labels: Option<Vec<String>>,
}

impl BusinessEntityRow {
    // Adjust the path/types to match your crate layout.
    ///
    /// Upsert a single business entity.
    /// Requires: `sql/upsert_business.sql` (the statement you wrote)
    pub async fn upsert(&self, pool: &sqlx::PgPool) -> Result<(), sqlx::Error> {
        let sql = include_str!("../../sql/upsert_business.sql");
        // - -
        let _ = sqlx::query(sql)
            .bind(&self.place_id)
            .bind(&self.display_name)
            .bind(&self.full_address)
            .bind(&self.description_short)
            .bind(&self.description_long)
            .bind(&self.phone_display)
            .bind(&self.phone_uri)
            .bind(&self.reviews_total)
            .bind(&self.reviews_score)
            .bind(&self.reviews_link)
            .bind(&self.review_highlight)
            .bind(self.schedule_hours.as_ref().map(sqlx::types::Json))
            .bind(&self.website_link)
            .bind(&self.website_domain)
            .bind(&self.neighborhood_name)
            .bind(&self.city_and_state)
            .bind(&self.display_category_labels)
            .execute(pool)
            .await?;
        // - -
        Ok(())
    }
    pub async fn get_by_place_id(pool: &sqlx::PgPool, place_id: &str) -> Result<Option<BusinessEntityRow>, sqlx::Error> {
        let sql = r#"
        SELECT
            place_id, display_name, full_address, description_short, description_long,
            phone_display, phone_uri, reviews_total, reviews_score, reviews_link,
            review_highlight, schedule_hours, website_link, website_domain,
            neighborhood_name, city_and_state, display_category_labels
        FROM business_entities
        WHERE place_id = $1
        "#;
        let row = sqlx::query_as::<_, BusinessEntityRow>(sql)
            .bind(place_id)
            .fetch_optional(pool)
            .await?
            .map(Into::into);
        // - -
        Ok(row)
    }
}





