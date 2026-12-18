//! Real panels of the 1920x1080 client (RuneHelper test data, MIT, see
//! `data/LICENSE-RuneHelper`): the language and the rewards are read.

use valtrix_expedition::{GameLang, Picture, read};

fn rewards(name: &str) -> (GameLang, Vec<(String, Option<u32>)>) {
    let path = format!("{}/tests/panels/{name}.png", env!("CARGO_MANIFEST_DIR"));
    let img = image::open(path).expect("picture").to_rgba8();
    let (w, h) = img.dimensions();
    let bgra: Vec<u8> = img.pixels().flat_map(|p| [p[2], p[1], p[0], 255]).collect();
    let pic = Picture {
        width: w as usize,
        height: h as usize,
        bgra: &bgra,
        window_height: 1080,
    };
    let panel = read(pic, None, None).expect("panel");
    let rows = panel.rows.iter().filter_map(|r| r.found);
    (panel.lang, rows.map(|m| (m.reward.name.clone(), m.quantity)).collect())
}

#[test]
fn a_russian_panel() {
    let (lang, rows) = rewards("ru");
    assert_eq!(lang, GameLang::Ru);
    for want in [("Divine Orb", 2), ("Chaos Orb", 3), ("Greater Chaos Orb", 3)] {
        assert!(
            rows.contains(&(want.0.to_owned(), Some(want.1))),
            "{want:?} in {rows:?}"
        );
    }
}

#[test]
fn a_japanese_panel() {
    let (lang, rows) = rewards("ja");
    assert_eq!(lang, GameLang::Ja);
    assert!(rows.len() >= 6, "{rows:?}");
}
