pub mod address_model;
pub mod description_model;
pub mod geo_model;
pub mod phone_model;
pub mod photos_model;
pub mod reviews_model;
pub mod schedule_model;
pub mod website_model;

pub use crate::db::entity_table::BusinessEntityRow;

#[allow(unused)]
use colored::Colorize;
use colored_json::{prelude::*, ColoredFormatter, CompactFormatter, Styler};

#[allow(unused)]
pub fn load(
    root: &autogen_serp_types::google_search_tbm_map::alpha::serp_entity::Root
) {
    // print_field(&root.0, 0); // IGNORE — MAY BE A SERP BUSINESS, TRACKING OR SESSION TOKEN
    // print_field(&root.1, 0); // IGNORE - MAY BE A SERP BUSINESS, TRACKING OR SESSION TOKEN
    // print_field(&root.10, 0); // COMPOSITE BUSINESS ID
    // pretty_print_field(&root.24, 0); // UNKNOWN & IGNORE
    // print_field(&root.25, 0); // UI DATA & IGNORE
    // print_field(&root.30, 0); // TIME ZONE
    // print_field_if_non_null(&root.35, 0); // HOTEL OR LOGGING INFO
    // print_field(&root.40, 0); // UNKNOWN & IGNORE
    // print_field(&root.46, 0); // RARE & UNKNOWN / IGNORE
    // print_field(&root.49, 0); // CLAIM THIS BUSINESS METADATA
    // print_field(&root.57.as_ref().map(|x| x.1), 2); // GMB ACCOUNT OWNERSHIP METADATA BLOCK
    // print_field(&root.61, 0); // IGNORE & UNKNOWN / SEEMS TO ALWAYS BE 1
    // print_field(&root.64, 0); // IGNORE & VERY RARE & SEEMS TO RELATE TO HOTELS
    // print_field(&root.67, 0); // IGNORE & UNKNOWN / SEEMS TO ALMOST ALWAYS BE 1
    // print_field(&root.75, 0); // CTA & CALENDER LINKS
    // print_field(&root.76, 1); // INTERNAL CATEGORY LABELS
    // print_field(&root.78, 1); // GOOGLE PLACE ID
    // print_field(&root.86, 1); // UNKNOWN & ALMOST ALWAYS NULL
    // print_field(&root.88, 1); // SEARCH RESULT TYPES
    // print_field(&root.89, 1); // GOOGLE KNOWLEDGE GRAPH ID
    // print_field(&root.100, 1); // WEIRD ATTRIBUTES / INTERNAL BUSINESS FEATURE SET OR ONTOLOGY CATEGORIES
    // print_field(&root.110, 1); // SEEMS TO BE A LANGUAGE CODE
    // print_field(&root.112, 1); // SEEMS TO BE A LANGUAGE DISPLAY LABEL
    // print_field(&root.113, 1); // IGNORE / SEEMS TO ALMOST ALWAYS BE NULL
    // print_field(&root.119, 1); // UNKNOWN MAY BE COORDINATES OF SOME SORT
    // print_field(&root.125, 1); // SERVICE TAXONOMY AND SERVICE LABELS/DESCRIPTIONS
    // print_field(&root.130, 1); // IGNORE / UNKNOWN / SEEMS TO ALMOST ALWAYS BE 0
    // print_field(&root.134, 1); // OTHER SERVICES & DEPARTMENTS
    // print_field(&root.136, 1); // IGNORE : UNKNOWN & SEEMS TO EITHER BE NULL OR 1.
    // print_field(&root.145, 1); // UNKNOWN : SEEMS TO ALMOST ALWAYS BE NULL
    // print_field(&root.146, 1); // UNKNOWN: SEEMS TO EITHER BE 9, 10, 4, 6, or 0
    // print_field(&root.157, 1); // ACCOUNT AVATARS
    // print_field(&root.160, 1); // SEEMS TO ALWAYS BE NULL
    // print_field(&root.161, 1); // SEEMS TO ALWAYS BE NULL
    // print_field(&root.164, 1); // primary category & See similar places
    // print_field(&root.165, 1); // UNKNOWN SEEMS TO BE A BOOLEAN INT FLAG
    // print_field(&root.170, 1); // SEEMS TO ALWAYS BE NULL
    // print_field(&root.174, 1); // indirect business profile links
    // print_field(&root.181, 1); // UNKNOWN 
    // print_field(&root.183, 1); // BUSINESS NAME & LOCATION PARTS ARRAY / CONTAINS LONGFORM STATE NAMES
    // print_field(&root.196, 1); // POLITICAL IDENTITIES ARRAY
    // print_field(&root.205, 1); // UNKNOWN: SEEMS TO BE EITHER NULL, 1 OR 2
    // print_field(&root.208, 1); // SEEMS TO BE COORDINATES OF SOME SORT
    // print_field(&root.209, 1); // MAYBE: base64 concept ids
    // print_field(&root.214, 1); // UNKNOWN: SEEMS TO EITHER BE NULL OR 1
    // print_field(&root.226, 1); // claim this business url
    // print_field(&root.227, 1); // Knowledge Graph IDs
    // print_field(&root.230, 1); // ALMOST ALWAYS NULL / VISIT THIS BUSINESS STOREFRONT PHOTO AND LINKS
    // print_field(&root.243, 1); // COUNTRY CODE
    // print_field(&root.247, 1); // MUSIC / VENUE LINKS, PHOTOS, DATES, INFO
    // print_field(&root.245, 1); // GEO CONTAINMENT HIERARCHY
}

// ————————————————————————————————————————————————————————————————————————————
// TYPES
// ————————————————————————————————————————————————————————————————————————————

#[derive(Debug, Clone)]
pub struct Entity {
    pub display_name: Option<String>,
    pub address: Option<address_model::Address>,
    pub descriptions: Option<description_model::Descriptions>,
    pub geographical: Option<geo_model::Geographical>,
    pub phone: Option<phone_model::Phone>,
    pub reviews: Option<reviews_model::BusinessReviews>,
    pub schedule: Option<schedule_model::Schedule>,
    pub website: Option<website_model::Website>,
    pub neighborhood_name: Option<String>,
    pub google_place_id: Option<String>,
    pub city_and_state: Option<String>,
    pub display_category_labels: Option<Vec<String>>,
}

impl Entity {
    pub fn from_raw(root: &autogen_serp_types::google_search_tbm_map::alpha::serp_entity::Root) -> Self {
        let _ = photos_model::RawPhotos {
            root37: root.37.as_ref(),
            root72: root.72.as_ref(),
            root105: root.105.as_ref(),
        };

        let phone = root.178.as_ref().map(phone_model::Phone::from_raw);

        let website = root.7.as_ref().and_then(website_model::Website::from_raw);

        let address = address_model::RawAddressFields {
            address_parts: root.2.as_ref(),
            display_name_address: root.18.as_ref(),
            full_address: root.39.as_ref(),
            address_block_array: root.82.as_ref(),
        }.ingest();

        let geographical = geo_model::RawGeographicalFields(
            root.9.as_ref(),
            root.245.as_ref(),
        ).ingest();

        let display_name = root.11.clone();

        let neighborhood_name = root.14.clone();

        let google_place_id = root.78.clone();

        let city_and_state = root.166.clone();

        let display_category_labels = root.13.clone();

        let descriptions = description_model::RawDescriptionFields(
            root.32.as_ref()
        ).ingest();

        let schedule = schedule_model::BusinessHoursFields(
            root.34.as_ref(),
            root.118.as_ref(),
            root.203.as_ref(),
        ).ingest();
        
        let reviews = reviews_model::RawReviewsFields(
            root.4.as_ref(),
            root.142.as_ref(),
        ).ingest();

        // print_field(&root.245, 0);

        Self {
            display_name,
            address,
            descriptions,
            geographical,
            phone,
            reviews,
            schedule,
            website,
            neighborhood_name,
            google_place_id,
            city_and_state,
            display_category_labels,
        }
    }
}

// ————————————————————————————————————————————————————————————————————————————
// DEBUG
// ————————————————————————————————————————————————————————————————————————————

#[allow(unused)]
pub(super) fn print_field<T: serde::Serialize>(value: &T, level: usize) {
    let level = "\t".repeat(level);
    if level.is_empty() {
        eprintln!("{}", format!("\t\t{level} ▷ {}", to_colored_json(value, true)))
    } else {
        eprintln!("{}", format!("\t\t{level} ▷ {}", serde_json::to_string(value).unwrap()))
    }
}

#[allow(unused)]
pub(super) fn print_field_with_token<T: serde::Serialize>(value: &T, level: usize, token: &str) {
    let level = "\t".repeat(level);
    if level.is_empty() {
        eprintln!("{}", format!("\t\t{level} {token} {}", to_colored_json(value, true)))
    } else {
        eprintln!("{}", format!("\t\t{level} {token} {}", serde_json::to_string(value).unwrap()))
    }
}

#[allow(unused)]
pub(super) fn pretty_print_field<T: serde::Serialize>(value: &T, level: usize) {
    let level = "\t".repeat(level);
    if level.is_empty() {
        eprintln!("{}", format!("\t\t{level} ▷ {}", to_colored_json(value, false)))
    } else {
        eprintln!("{}", format!("\t\t{level} ▷ {}", serde_json::to_string_pretty(value).unwrap()))
    }
}

#[allow(unused)]
pub(super) fn print_field_if_non_null<T: serde::Serialize + Clone>(value: &T, level: usize) {
    let level = "\t".repeat(level);
    {
        let value = serde_json::to_value(value.clone()).unwrap();
        if value.is_null() {
            return
        }
    }
    if level.is_empty() {
        eprintln!("{}", format!("\t\t{level} ▷ {}", to_colored_json(value, true)))
    } else {
        eprintln!("{}", format!("\t\t{level} ▷ {}", serde_json::to_string(value).unwrap()))
    }
}

#[allow(unused)]
pub(super) fn pretty_print_field_if_non_null<T: serde::Serialize + Clone>(value: &T, level: usize) {
    let level = "\t".repeat(level);
    {
        let value = serde_json::to_value(value.clone()).unwrap();
        if value.is_null() {
            return
        }
    }
    if level.is_empty() {
        eprintln!("{}", format!("\t\t{level} ▷ {}", to_colored_json(value, false)))
    } else {
        eprintln!("{}", format!("\t\t{level} ▷ {}", serde_json::to_string_pretty(value).unwrap()))
    }
}

pub(super) fn to_colored_json<T: serde::Serialize>(value: &T, compact: bool) -> String {
    if compact {
        let f = ColoredFormatter::with_styler(CompactFormatter {}, Styler::default());
        f.to_colored_json_auto(value).unwrap()
    } else {
        serde_json::to_string_pretty(value).unwrap().to_colored_json_auto().unwrap()
    }
}

// ————————————————————————————————————————————————————————————————————————————
// TODO
// ————————————————————————————————————————————————————————————————————————————

impl Entity {
    pub fn to_db_table(self) -> Result<BusinessEntityRow, ToBusinessEntityTableError> {
        Ok(BusinessEntityRow {
            place_id: self.google_place_id.ok_or(ToBusinessEntityTableError::MissingPlaceId)?,
            display_name: self.display_name,
            full_address: self.address.map(|x| x.full_address),
            description_short: self.descriptions.as_ref().map(|x| x.short_description.clone()),
            description_long: self.descriptions.as_ref().map(|x| x.long_description.clone()),
            phone_display: self.phone.as_ref().map(|x| x.display.clone()),
            phone_uri: self.phone.as_ref().map(|x| x.telephone_uri.clone()),
            reviews_total: self.reviews.as_ref().map(|x| x.reviews_total),
            reviews_score: self.reviews.as_ref().map(|x| x.reviews_score),
            reviews_link: self.reviews.as_ref().and_then(|x| x.reviews_link.clone()),
            review_highlight: self.reviews.as_ref().and_then(|x| x.review_highlight.clone()),
            schedule_hours: self.schedule
                .as_ref()
                .and_then(|x| x.hours.first())
                .map(|x| x.clone())
                .map(Into::into),
            website_link: self.website.as_ref().map(|x| x.link.clone()),
            website_domain: self.website.as_ref().map(|x| x.domain.clone()),
            neighborhood_name: self.neighborhood_name,
            city_and_state: self.city_and_state,
            display_category_labels: self.display_category_labels,
        })
    }
}

#[derive(Debug, Clone)]
pub enum ToBusinessEntityTableError {
    MissingPlaceId
}

impl std::fmt::Display for ToBusinessEntityTableError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingPlaceId => write!(f, "missing place ID")
        }
    }
}

impl std::error::Error for ToBusinessEntityTableError {}
