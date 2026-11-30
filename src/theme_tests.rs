use super::*;

#[test]
fn mocha_roles_use_official_values_and_mono_keeps_labels_legible() {
    let theme = Theme::new(ThemeChoice::Mocha, Depth::TrueColor, false);
    assert_eq!(theme.base, Color::Rgb(30, 30, 46));
    assert_eq!(theme.panel, Color::Rgb(24, 24, 37));
    assert_eq!(theme.brand, Color::Rgb(203, 166, 247));
    assert_eq!(theme.download, Color::Rgb(166, 227, 161));
    assert_eq!(theme.upload, Color::Rgb(245, 194, 231));
    let mono = Theme::new(ThemeChoice::Mono, Depth::TrueColor, false);
    assert_eq!(mono.base, Color::Reset);
    assert_eq!(mono.text, Color::Reset);
    assert_eq!(
        mono.selection(),
        Style::default().add_modifier(Modifier::REVERSED | Modifier::BOLD)
    );
    assert_eq!(
        Theme::new(ThemeChoice::Mocha, Depth::Indexed, false).base,
        Color::Indexed(234)
    );
    assert_eq!(
        Theme::new(ThemeChoice::Mocha, Depth::Ansi, true)
            .glyphs
            .fill,
        '#'
    );
}
