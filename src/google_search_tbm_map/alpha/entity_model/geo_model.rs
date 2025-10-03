// ————————————————————————————————————————————————————————————————————————————
// TYPES - BASICS
// ————————————————————————————————————————————————————————————————————————————

#[derive(Debug, Clone)]
pub struct GeoPoint {
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(Debug, Clone)]
pub struct GeoContainmentHierarchyEntry {
    pub area: String,
    pub score: f64,
}

// ————————————————————————————————————————————————————————————————————————————
// TYPES - Main
// ————————————————————————————————————————————————————————————————————————————

#[derive(Debug, Clone)]
pub struct Geographical {
    pub location_point: GeoPoint,
    pub containment_hierarchy: Vec<GeoContainmentHierarchyEntry>,
}

// ————————————————————————————————————————————————————————————————————————————
// ENTRYPOINT
// ————————————————————————————————————————————————————————————————————————————

#[derive(Debug, Clone, Copy)]
pub struct RawGeographicalFields<'a>(
    pub Option<&'a autogen_serp_types::google_search_tbm_map::alpha::serp_entity::Root9>,
    pub Option<&'a autogen_serp_types::google_search_tbm_map::alpha::serp_entity::Root245>,
);

impl<'a> RawGeographicalFields<'a> {
    pub fn ingest(self) -> Option<Geographical> {
        let latitude = self.0.as_ref()?.2.0;
        let longitude = self.0.as_ref()?.3.0;
        let location_point = GeoPoint {
            latitude,
            longitude,
        };
        let containment_hierarchy = self.1
            .map(|field| {
                // super::print_field(&field, 0);
                field.0.clone()
            })
            .unwrap_or_default()
            .into_iter()
            .map(|field| {
                GeoContainmentHierarchyEntry {
                    score: field.1.0,
                    area: field.2.0.0.clone(),
                }
            })
            .collect::<Vec<_>>();
        Some(Geographical {
            location_point,
            containment_hierarchy,
        })
    }
}