#![cfg(all(unix, not(any(target_os = "android", target_os = "macos"))))]

use cosmic_text::{
    Attrs, Buffer, Fallback, Family, FontSystem, Metrics, PlatformFallback, Shaping, Weight,
};
use unicode_script::Script;

#[test]
fn han_locale_mapping_honors_script_precedence() {
    let cases = [
        ("zh", "Noto Sans CJK SC", "zh-cn"),
        ("zh-Hans", "Noto Sans CJK SC", "zh-cn"),
        ("zh-CN", "Noto Sans CJK SC", "zh-cn"),
        ("zh-SG", "Noto Sans CJK SC", "zh-cn"),
        ("zh_CN.UTF-8", "Noto Sans CJK SC", "zh-cn"),
        ("zh-Hans-HK", "Noto Sans CJK SC", "zh-cn"),
        ("zh-Hans-TW", "Noto Sans CJK SC", "zh-cn"),
        ("zh-CN-x-hk", "Noto Sans CJK SC", "zh-cn"),
        ("zh-Hant", "Noto Sans CJK TC", "zh-tw"),
        ("zh-TW", "Noto Sans CJK TC", "zh-tw"),
        ("zh_TW.UTF-8", "Noto Sans CJK TC", "zh-tw"),
        ("zh-TW-x-hans", "Noto Sans CJK TC", "zh-tw"),
        ("zh-Hant-TW", "Noto Sans CJK TC", "zh-tw"),
        ("zh-Hant-CN", "Noto Sans CJK TC", "zh-tw"),
        ("zh-HK", "Noto Sans CJK HK", "zh-hk"),
        ("zh-MO", "Noto Sans CJK HK", "zh-hk"),
        ("zh_HK.UTF-8", "Noto Sans CJK HK", "zh-hk"),
        ("zh-Hant-HK", "Noto Sans CJK HK", "zh-hk"),
        ("zh-Hant-MO", "Noto Sans CJK HK", "zh-hk"),
        ("ja", "Noto Sans CJK JP", "ja"),
        ("ja-JP", "Noto Sans CJK JP", "ja"),
        ("ja_JP.UTF-8", "Noto Sans CJK JP", "ja"),
        ("ko", "Noto Sans CJK KR", "ko"),
        ("ko-KR", "Noto Sans CJK KR", "ko"),
        ("ko_KR.UTF-8", "Noto Sans CJK KR", "ko"),
        ("en-US", "Noto Sans CJK SC", "zh-cn"),
    ];
    let fb = PlatformFallback;
    for (locale, expected_family, expected_fc_lang) in cases {
        let list = fb.script_fallback(Script::Han, locale);
        assert_eq!(
            list.first().copied(),
            Some(expected_family),
            "locale {locale} mapped to {list:?}"
        );
        #[cfg(feature = "fontconfig")]
        assert_eq!(
            cosmic_text::fontconfig::script_language(Script::Han, locale),
            Some(expected_fc_lang),
            "fontconfig script_language mismatch for {locale}"
        );
        let _ = expected_fc_lang;
    }
}

#[test]
fn script_fallback_prefers_built_in_sans_before_fontconfig() {
    let fb = PlatformFallback;
    for (script, expected) in [
        (Script::Tamil, "Noto Sans Tamil"),
        (Script::Thai, "Noto Sans Thai"),
        (Script::Ethiopic, "Noto Sans Ethiopic"),
        (Script::Ol_Chiki, "Noto Sans Ol Chiki"),
        (Script::Meetei_Mayek, "Noto Sans Meetei Mayek"),
    ] {
        let list = fb.script_fallback(script, "en-US");
        assert_eq!(list.first().copied(), Some(expected), "{script:?}: {list:?}");
        assert!(
            list.iter().all(|name| !name.contains("Serif")),
            "serif family leaked into sans script fallback for {script:?}: {list:?}"
        );
    }
}

#[test]
fn set_locale_switches_han_variant_on_reused_buffer() {
    let mut fonts = FontSystem::new();
    let has_cjk = ["Noto Sans CJK SC", "Noto Sans CJK TC", "Noto Sans CJK JP", "Noto Sans CJK KR"]
        .iter()
        .all(|fam| {
            fonts
                .db()
                .faces()
                .any(|face| face.families.iter().any(|(name, _)| name == fam))
        });
    if !has_cjk {
        return;
    }

    let sample = "骨直海門語";
    let mut buf = Buffer::new(&mut fonts, Metrics::new(20.0, 26.0));
    buf.set_size(Some(400.0), Some(60.0));

    for (locale, expected) in [
        ("zh-Hans", "Noto Sans CJK SC"),
        ("zh-Hant", "Noto Sans CJK TC"),
        ("ja", "Noto Sans CJK JP"),
        ("ko", "Noto Sans CJK KR"),
    ] {
        fonts.set_locale(locale.to_owned());
        assert_eq!(fonts.locale(), locale);

        buf.set_text(
            sample,
            &Attrs::new().family(Family::SansSerif),
            Shaping::Advanced,
            None,
        );
        buf.shape_until_scroll(&mut fonts, false);

        let families: Vec<String> = buf
            .layout_runs()
            .flat_map(|run| run.glyphs.iter())
            .filter_map(|g| {
                fonts
                    .db()
                    .face(g.font_id)
                    .and_then(|f| f.families.first().map(|(n, _)| n.clone()))
            })
            .collect();
        assert!(!families.is_empty(), "no glyphs shaped for {locale}");
        assert!(
            families.iter().all(|f| f == expected),
            "locale {locale} resolved to {families:?}, expected {expected}"
        );
    }
}

#[test]
fn semibold_sans_never_jumps_to_serif_family() {
    let mut fonts = FontSystem::new();
    let has_cjk_sans = fonts
        .db()
        .faces()
        .any(|f| f.families.iter().any(|(n, _)| n == "Noto Sans CJK JP"));
    if !has_cjk_sans {
        return;
    }

    fonts.set_locale("ja".to_owned());
    let mut buf = Buffer::new(&mut fonts, Metrics::new(20.0, 26.0));
    buf.set_size(Some(400.0), Some(60.0));
    buf.set_text(
        "システム設定",
        &Attrs::new()
            .family(Family::SansSerif)
            .weight(Weight::SEMIBOLD),
        Shaping::Advanced,
        None,
    );
    buf.shape_until_scroll(&mut fonts, false);

    let families: Vec<String> = buf
        .layout_runs()
        .flat_map(|run| run.glyphs.iter())
        .filter_map(|g| {
            fonts
                .db()
                .face(g.font_id)
                .and_then(|f| f.families.first().map(|(n, _)| n.clone()))
        })
        .collect();
    assert!(!families.is_empty());
    assert!(
        families.iter().all(|f| !f.contains("Serif")),
        "semibold sans jumped to serif: {families:?}"
    );
    assert!(
        families.iter().all(|f| f == "Noto Sans CJK JP"),
        "expected Noto Sans CJK JP, got {families:?}"
    );
}
