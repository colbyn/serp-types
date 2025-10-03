use colored::Colorize;

#[derive(Debug, Clone, Copy)]
pub struct RawPhotos<'a> {
    /// the “cluster summary” (cover image + count)
    pub root37: Option<&'a autogen_serp_types::google_search_tbm_map::alpha::serp_entity::Root37>,
    /// Responsive variants: two or three cropped/resized variants (thumbnail, preview)
    pub root72: Option<&'a autogen_serp_types::google_search_tbm_map::alpha::serp_entity::Root72>,
    /// Photo strip items: as one tile in the strip, again with its own cropped `=w###-h###` URL
    pub root105: Option<&'a autogen_serp_types::google_search_tbm_map::alpha::serp_entity::Root105>,
}

impl<'a> RawPhotos<'a> {
    pub fn load(self) {
        if let Some(root37) = self.root37 {
            load_root37(root37);
        }
    }
    #[allow(unused)]
    fn debug1(self) {
        let availability = [
            self.root37.is_some(),
            self.root72.is_some(),
            self.root105.is_some(),
        ];
        let all_available = availability.into_iter().all(std::convert::identity);
        let some_available = availability.into_iter().any(std::convert::identity);
        if some_available && !all_available {
            eprintln!("{}", format!("\t\t ⚠️ TODO").red());
            eprintln!("{}", format!("\t\t\t • self.root37.is_some(): {}", self.root37.is_some()).cyan());
            eprintln!("{}", format!("\t\t\t • self.root72.is_some(): {}", self.root72.is_some()).cyan());
            eprintln!("{}", format!("\t\t\t • self.root105.is_some(): {}", self.root105.is_some()).cyan());
        }
    }
}

fn load_root37(root37: &autogen_serp_types::google_search_tbm_map::alpha::serp_entity::Root37) {
    #[allow(unused)]
    let hero_tiles = root37.0
        .clone()
        .unwrap_or_default()
        .iter()
        .map(load_root370_item)
        .collect::<Vec<_>>();
    // // super::print_field_with_token(&root37.0, 0, ".[1][0]".blue().to_string().as_str()); // hero tile
    // super::print_field_with_token(&root37.1, 0, ".[1][1]".blue().to_string().as_str()); // total photo count
    // super::print_field_with_token(&root37.3, 0, ".[1][3]".blue().to_string().as_str()); // context token
    // super::print_field_with_token(&root37.5, 0, ".[1][5]".blue().to_string().as_str()); // long base64-ish proto blob
    // super::print_field_with_token(&root37.8, 0, ".[1][8]".blue().to_string().as_str()); // grid/pagination hint
}

fn load_root370_item(root370_item: &autogen_serp_types::google_search_tbm_map::alpha::serp_entity::Root370Item) {
    // super::print_field_with_token(&root370_item.0, 0, "[1][0][0]"); // media id,
    // super::print_field_with_token(&root370_item.1, 0, "[1][0][1]"); // type code
    // super::print_field_with_token(&root370_item.2, 0, "[1][0][2]"); // subtype code
    // super::print_field_with_token(&root370_item.3, 0, "[1][0][3]"); // caption
    // super::print_field_with_token(&root370_item.6, 0, "[1][0][6]"); // display


    super::print_field_with_token(&root370_item.6.0, 0, "[1][0][6][0]"); // url
    super::print_field_with_token(&root370_item.6.1, 0, "[1][0][6][1]"); // badge_text
    super::print_field_with_token(&root370_item.6.2, 0, "[1][0][6][2]"); // [orig_w, orig_h]
    super::print_field_with_token(&root370_item.6.2, 0, "[1][0][6][2]"); // [orig_w, orig_h]
    super::print_field_with_token(&root370_item.6.3, 0, "[1][0][6][3]"); // [thumb_w, thumb_h]

    // super::print_field_with_token(&root370_item.8, 0, "[1][0][8]"); // view params: [[3, lng, lat], [tilt, heading], [src_w, src_h], zoom]
    // super::print_field_with_token(&root370_item.9, 0, "[1][0][9]"); // page token token ctx: similar as cluster
    // super::print_field_with_token(&root370_item.10, 0, "[1][0][10]"); // click token: SERP/click telemetry token
    // super::print_field_with_token(&root370_item.15, 0, "[1][0][15]"); // place feature id: Google place feature/compound id
    // super::print_field_with_token(&root370_item.17, 0, "[1][0][17]"); // address
    // super::print_field_with_token(&root370_item.20, 0, "[1][0][20]"); // media kind
    // super::print_field_with_token(&root370_item.21, 0, "[1][0][21]"); // photo meta: 
    // super::print_field_with_token(&root370_item.22, 0, "[1][0][22]"); // some number; either 1 or 2
    // super::print_field_with_token(&root370_item.29, 0, "[1][0][29]"); // cache keys
    // super::print_field_with_token(&root370_item.31, 0, "[1][0][31]"); // event id
}

