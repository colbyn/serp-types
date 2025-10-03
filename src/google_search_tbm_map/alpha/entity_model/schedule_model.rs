use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy)]
pub struct BusinessHoursFields<'a>(
    /// BUSINESS HOURS
    pub Option<&'a autogen_serp_types::google_search_tbm_map::alpha::serp_entity::Root34>,
    /// BUSINESS HOURS BY CATEGORY
    pub Option<&'a Vec<autogen_serp_types::google_search_tbm_map::alpha::serp_entity::Root118Item>>,
    /// LONGFORM HOURS OF OPERATION
    pub Option<&'a Vec<Option<autogen_serp_types::google_search_tbm_map::alpha::serp_entity::Root203Item>>>,
);

impl<'a> BusinessHoursFields<'a> {
    pub fn ingest(self) -> Option<Schedule> {
        let hours = self.0
            .into_iter()
            .filter_map(|field| {
                field.1.as_ref()
            })
            .filter_map(|field| {
                let days = [
                    ( field.0.0.clone(),  field.0.1[0].clone()),
                    ( field.1.0.clone(),  field.1.1[0].clone()),
                    ( field.2.0.clone(),  field.2.1[0].clone()),
                    ( field.3.0.clone(),  field.3.1[0].clone()),
                    ( field.4.0.clone(),  field.4.1[0].clone()),
                    ( field.5.0.clone(),  field.5.1[0].clone()),
                    ( field.6.0.clone(),  field.6.1[0].clone()),
                ];
                let schedule = days
                    .into_iter()
                    .collect::<BTreeMap<String, String>>();
                let sunday = schedule.get("Sunday")?
                    .replace("\u{202f}", " ")
                    .replace("–", " – ");
                let monday = schedule.get("Monday")?
                    .replace("\u{202f}", " ")
                    .replace("–", " – ");
                let tuesday = schedule.get("Tuesday")?
                    .replace("\u{202f}", " ")
                    .replace("–", " – ");
                let wednesday = schedule.get("Wednesday")?
                    .replace("\u{202f}", " ")
                    .replace("–", " – ");
                let thursday = schedule.get("Thursday")?
                    .replace("\u{202f}", " ")
                    .replace("–", " – ");
                let friday = schedule.get("Friday")?
                    .replace("\u{202f}", " ")
                    .replace("–", " – ");
                let saturday = schedule.get("Saturday")?
                    .replace("\u{202f}", " ")
                    .replace("–", " – ");
                Some(BusinessHoursSchedule {
                    sunday,
                    monday,
                    tuesday,
                    wednesday,
                    thursday,
                    friday,
                    saturday,
                })
            })
            .collect::<Vec<_>>();

        // - -
        Some(Schedule { hours })
    }
}

#[derive(Debug, Clone)]
pub struct Schedule {
    pub hours: Vec<BusinessHoursSchedule>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessHoursSchedule {
    pub sunday: String,
    pub monday: String,
    pub tuesday: String,
    pub wednesday: String,
    pub thursday: String,
    pub friday: String,
    pub saturday: String,
}

