use egui::{Context, FontData, FontDefinitions, FontFamily};

const CJK_FONT: &str = "Noto Sans SC";

pub fn install(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    fonts
        .font_data
        .insert(CJK_FONT.to_owned(), FontData::from_static(FONT_DATA).into());
    for family in [FontFamily::Proportional, FontFamily::Monospace] {
        fonts
            .families
            .entry(family)
            .or_default()
            .push(CJK_FONT.to_owned());
    }
    ctx.set_fonts(fonts);
}

const FONT_DATA: &[u8] = include_bytes!("../assets/fonts/NotoSansSC-Regular.ttf");

#[cfg(test)]
mod tests {
    use super::*;
    use egui::FontId;

    #[test]
    fn bundled_font_covers_chinese_ui_text() {
        let ctx = Context::default();
        install(&ctx);
        let mut output = ctx.run_ui(egui::RawInput::default(), |ctx| {
            for family in [FontFamily::Proportional, FontFamily::Monospace] {
                let font_id = FontId::new(14.0, family);
                assert!(ctx.fonts_mut(|fonts| {
                    fonts.has_glyphs(&font_id, "打开工程保存工程导出")
                }));
            }
        });
        output.textures_delta.clear();
    }
}
