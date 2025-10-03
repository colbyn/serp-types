#[derive(Debug, Clone, Copy)]
pub struct RawAddressFields<'a> {
    pub address_parts: Option<&'a Vec<String>>,
    pub display_name_address: Option<&'a String>,
    pub full_address: Option<&'a String>,
    pub address_block_array: Option<&'a autogen_serp_types::google_search_tbm_map::alpha::serp_entity::Root82>,
}

impl<'a> RawAddressFields<'a> {
    pub fn ingest(self) -> Option<Address> {
        let full_address = self.full_address?.clone();
        Some(Address { full_address })
    }
}

#[derive(Debug, Clone)]
pub struct Address {
    pub full_address: String,
}

