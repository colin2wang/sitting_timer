use eframe::egui::{self, FontData, FontDefinitions, FontFamily};
use std::sync::Arc;

pub fn load_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    let system_fonts = [
        r"C:\Windows\Fonts\msyh.ttc",
        r"C:\Windows\Fonts\msyhbd.ttc",
        r"C:\Windows\Fonts\simsun.ttc",
        r"C:\Windows\Fonts\simhei.ttf",
    ];

    for path in &system_fonts {
        if let Ok(data) = std::fs::read(path) {
            fonts.font_data.insert(
                "chinese".to_string(),
                Arc::new(FontData::from_owned(data)),
            );
            if let Some(family) = fonts.families.get_mut(&FontFamily::Proportional) {
                family.insert(0, "chinese".to_string());
            }
            break;
        }
    }

    ctx.set_fonts(fonts);
}
