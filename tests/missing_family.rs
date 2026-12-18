use cosmic_text::{fontdb, Attrs, Buffer, Family, FontSystem, Metrics, Shaping, Weight};

#[test]
fn missing_family_uses_sans_before_unrelated_medium_faces() {
    let mut db = fontdb::Database::new();
    db.load_font_data(include_bytes!("../fonts/FiraMono-Medium.ttf").to_vec());
    db.load_font_data(include_bytes!("../fonts/Inter-Regular.ttf").to_vec());
    db.set_sans_serif_family("Inter");
    let mut system = FontSystem::new_with_locale_and_db("en-US".into(), db);
    let attrs = Attrs::new()
        .family(Family::Name("Unavailable Sans"))
        .weight(Weight::MEDIUM);
    for shaping in [Shaping::Basic, Shaping::Advanced] {
        let mut buffer = Buffer::new(&mut system, Metrics::new(13., 18.));
        buffer.set_text("Add custom engine", &attrs, shaping, None);
        buffer.shape_until_scroll(&mut system, false);
        let mut glyphs = buffer.layout_runs().flat_map(|run| run.glyphs).peekable();
        assert!(glyphs.peek().is_some());
        for glyph in glyphs {
            let face = system.db().face(glyph.font_id).unwrap();
            assert_eq!(face.families[0].0, "Inter", "{shaping:?}");
        }
    }
}
