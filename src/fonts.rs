//! Typefaces. Inter and the Lucide icon font ship inside the program.
//! Chinese, Japanese and Korean need fonts of 10–20 MB each, so instead of
//! shipping them Levha borrows one the operating system already has.

use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui::{self, FontData, FontDefinitions, FontFamily};

use crate::i18n::Lang;

/// A font file the system may have, and which face to use if it is a
/// collection (.ttc).
struct SystemFont {
    path: PathBuf,
    index: u32,
}

/// Sets up every font family the interface draws with. Call again after the
/// language changes, so the right Chinese, Japanese or Korean font leads.
pub fn install(ctx: &egui::Context, lang: Lang) {
    let mut fonts = FontDefinitions::default();
    for (name, bytes) in [
        (
            "inter",
            include_bytes!("../assets/Inter-Regular.ttf").as_slice(),
        ),
        (
            "inter-medium",
            include_bytes!("../assets/Inter-Medium.ttf").as_slice(),
        ),
        (
            "inter-semibold",
            include_bytes!("../assets/Inter-SemiBold.ttf").as_slice(),
        ),
        ("lucide", include_bytes!("../assets/Lucide.ttf").as_slice()),
    ] {
        fonts
            .font_data
            .insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    }

    // After Inter: a CJK font, if the system has one, then egui's own
    // fallbacks, which carry icons such as 🕒 and ☑.
    let mut fallbacks: Vec<String> = Vec::new();
    for (index, font) in cjk_fonts(lang).into_iter().enumerate() {
        if let Ok(bytes) = std::fs::read(&font.path) {
            let name = format!("cjk-{index}");
            let mut data = FontData::from_owned(bytes);
            data.index = font.index;
            fonts.font_data.insert(name.clone(), Arc::new(data));
            fallbacks.push(name);
        }
    }
    fallbacks.extend(fonts.families[&FontFamily::Proportional].iter().cloned());

    let mut proportional = vec!["inter".to_owned()];
    proportional.extend(fallbacks.iter().cloned());
    fonts
        .families
        .insert(FontFamily::Proportional, proportional);
    for (family, face) in [("semibold", "inter-semibold"), ("medium", "inter-medium")] {
        let mut stack = vec![face.to_owned()];
        stack.extend(fallbacks.iter().cloned());
        fonts
            .families
            .insert(FontFamily::Name(family.into()), stack);
    }
    fonts
        .families
        .insert(FontFamily::Name("icons".into()), vec!["lucide".to_owned()]);
    ctx.set_fonts(fonts);
}

/// One font for the interface language when it is Chinese, Japanese or Korean,
/// then a Chinese and a Korean one, so that CJK text typed into cards shows in
/// any language: on Windows and macOS the Chinese font has kana but no Hangul,
/// while the Linux ones cover all three. Han characters look different in each
/// language, which is why the language's own font goes first.
fn cjk_fonts(lang: Lang) -> Vec<SystemFont> {
    let mut chosen: Vec<SystemFont> = Vec::new();
    let mut order = Vec::new();
    if lang.is_cjk() {
        order.push(lang);
    }
    order.push(Lang::Zh);
    if !cfg!(target_os = "linux") {
        order.push(Lang::Ko);
    }
    for wanted in order {
        if let Some(font) = candidates(wanted)
            .into_iter()
            .find(|font| font.path.is_file())
            && !chosen
                .iter()
                .any(|c| c.path == font.path && c.index == font.index)
        {
            chosen.push(font);
        }
    }
    chosen
}

/// Where each system keeps a font for the language, best first.
fn candidates(lang: Lang) -> Vec<SystemFont> {
    let font = |path: PathBuf, index: u32| SystemFont { path, index };
    let mut list = Vec::new();

    if cfg!(windows) {
        let dir = PathBuf::from(std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into()))
            .join("Fonts");
        let names: &[&str] = match lang {
            Lang::Ja => &["YuGothM.ttc", "meiryo.ttc", "msgothic.ttc"],
            Lang::Ko => &["malgun.ttf", "gulim.ttc"],
            Lang::ZhHant => &["msjh.ttc", "msjh.ttf", "mingliu.ttc"],
            _ => &["msyh.ttc", "msyh.ttf", "simsun.ttc", "simhei.ttf"],
        };
        list.extend(names.iter().map(|name| font(dir.join(name), 0)));
    } else if cfg!(target_os = "macos") {
        let names: &[&str] = match lang {
            Lang::Ja => &["/System/Library/Fonts/ヒラギノ角ゴシック W3.ttc"],
            Lang::Ko => &["/System/Library/Fonts/AppleSDGothicNeo.ttc"],
            _ => &[
                "/System/Library/Fonts/PingFang.ttc",
                "/System/Library/Fonts/STHeiti Light.ttc",
            ],
        };
        list.extend(names.iter().map(|name| font(name.into(), 0)));
    } else {
        // Noto Sans CJK collections hold JP, KR, SC and TC faces, in that order.
        let index = match lang {
            Lang::Ja => 0,
            Lang::Ko => 1,
            Lang::ZhHant => 3,
            _ => 2,
        };
        for dir in [
            "/usr/share/fonts/opentype/noto",
            "/usr/share/fonts/noto-cjk",
            "/usr/share/fonts/google-noto-cjk",
            "/usr/share/fonts/opentype/noto-cjk",
        ] {
            list.push(font(
                PathBuf::from(dir).join("NotoSansCJK-Regular.ttc"),
                index,
            ));
        }
        if lang == Lang::Ja {
            list.push(font(
                "/usr/share/fonts/opentype/ipafont-gothic/ipag.ttf".into(),
                0,
            ));
        }
        // WenQuanYi covers Hangul and kana as well as Chinese.
        list.push(font(
            "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc".into(),
            0,
        ));
        list.push(font(
            "/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc".into(),
            0,
        ));
        list.push(font(
            "/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf".into(),
            0,
        ));
    }
    list
}
