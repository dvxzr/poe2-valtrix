//! Real PoE 2 item texts bundled for demo mode
//! (from Exiled Exchange 2 test fixtures, MIT — see tests/fixtures/items/ee2/LICENSE-EE2).

use valtrix_poe_data::{ItemData, parse_item};

macro_rules! fixture {
    ($name:literal) => {
        include_str!(concat!("../../../tests/fixtures/items/ee2/", $name, ".txt"))
    };
}

const TEXTS: &[&str] = &[
    fixture!("RareItem"),
    fixture!("ArmourHighValueRareItem"),
    fixture!("HighDamageRareItem"),
    fixture!("NewExplicitTypeDefinitions"),
    fixture!("TwoImplicitItem"),
    fixture!("RareWithImplicit"),
    fixture!("WandRareItem"),
    fixture!("BowThreeAugments"),
    fixture!("UniqueItem"),
    fixture!("MagicItem"),
    fixture!("CharmQuality"),
    fixture!("RareMap"),
    fixture!("NormalItem"),
    fixture!("UncutSkillGem"),
];

pub struct DemoItem {
    pub item: ItemData,
    pub text: &'static str,
}

pub fn load() -> Vec<DemoItem> {
    TEXTS
        .iter()
        .filter_map(|text| match parse_item(text) {
            Ok(r) => Some(DemoItem { item: r.item, text }),
            Err(e) => {
                tracing::warn!("bundled demo item failed to parse: {e}");
                None
            }
        })
        .collect()
}
