//! Warna, huruf, dan ikon. Huruf dan ikon diambil dari Windows saat aplikasi dibuka, jadi tidak menambah ukuran .exe.

use crate::rules::{Kind, Level, Rule};
use eframe::egui::{self, Color32, FontData, FontDefinitions, FontFamily, FontId};
use crate::win;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::Arc;

const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// Warna satu tema. Di luar peta folder, warna hanya dipakai untuk status; navigasi dan tindakan umum memakai warna tinta.
#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub side: Color32,
    pub panel: Color32,
    /// Isian lembut untuk tombol biasa dan ikon netral.
    pub soft: Color32,
    /// Baris yang disorot mouse.
    pub hover: Color32,
    pub line: Color32,
    pub track: Color32,
    pub ink: Color32,
    pub muted: Color32,
    pub faint: Color32,
    /// Teks dan centang di atas bidang berwarna.
    pub on_color: Color32,
    /// Warna tindakan utama: tombol Pindai, pilihan aktif, dan cincin kemajuan.
    pub accent: Color32,
    /// Bayangan lembut di bawah kartu.
    pub shadow: Color32,
    pub mint: Color32,
    pub amber: Color32,
    pub blue: Color32,
    pub steel: Color32,
    /// Hanya untuk tindakan yang tidak bisa dibatalkan.
    pub coral: Color32,
    pub pink: Color32,
    pub teal: Color32,
    pub sand: Color32,
    pub sky: Color32,
    /// Kepekatan bidang kecil di belakang ikon.
    pub tint: f32,
    pub dark: bool,
}

// Tema Clay Pastel: latar lila lembut, kartu putih yang empuk, dan satu warna utama ungu.
static LIGHT: Palette = Palette {
    bg: rgb(0xF1EBFF),
    side: rgb(0xF1EBFF),
    panel: Color32::WHITE,
    soft: rgb(0xF2EDFF),
    hover: rgb(0xF7F3FF),
    line: rgb(0xE5DDF9),
    track: rgb(0xECE5FB),
    ink: rgb(0x2D2545),
    muted: rgb(0x655A86),
    faint: rgb(0xABA2C7),
    on_color: Color32::WHITE,
    accent: rgb(0x6A50EE),
    shadow: Color32::from_rgba_premultiplied(11, 6, 26, 48),
    mint: rgb(0x1C8758),
    amber: rgb(0xBC5A26),
    blue: rgb(0x3A68D4),
    steel: rgb(0x766C93),
    coral: rgb(0xCF3E36),
    pink: rgb(0xBC3C86),
    teal: rgb(0x107F89),
    sand: rgb(0x8E6C0C),
    sky: rgb(0x1F7FB4),
    tint: 0.12,
    dark: false,
};

static DARK: Palette = Palette {
    bg: rgb(0x1C1830),
    side: rgb(0x1C1830),
    panel: rgb(0x272141),
    soft: rgb(0x332B54),
    hover: rgb(0x2E274B),
    line: rgb(0x3A3162),
    track: rgb(0x3A3264),
    ink: rgb(0xF2EEFF),
    muted: rgb(0xB9AFDC),
    faint: rgb(0x6F6598),
    on_color: rgb(0x15111F),
    accent: rgb(0xA996FF),
    shadow: Color32::from_rgba_premultiplied(0, 0, 0, 0x60),
    mint: rgb(0x5FD6A1),
    amber: rgb(0xFFAE7A),
    blue: rgb(0x92B2FF),
    steel: rgb(0xA79FC8),
    coral: rgb(0xFF8E84),
    pink: rgb(0xF59AD0),
    teal: rgb(0x5DCFD7),
    sand: rgb(0xE6C766),
    sky: rgb(0x7CC6F0),
    tint: 0.18,
    dark: true,
};

/// Warna pastel untuk hiasan: gelembung, bola pemuat, dan bidang ikon di menu.
pub const PASTEL: [Color32; 5] = [rgb(0xB8A4FF), rgb(0xFFB4A2), rgb(0x8FD3FF), rgb(0x9EE6BC), rgb(0xFFD98A)];

/// Tinta gelap yang sama di kedua tema: teks di atas peta berwarna.
pub const DEEP: Color32 = rgb(0x1B2530);

static NIGHT: AtomicBool = AtomicBool::new(false);

pub fn pal() -> &'static Palette {
    if NIGHT.load(Relaxed) { &DARK } else { &LIGHT }
}

pub fn set_dark(on: bool) {
    NIGHT.store(on, Relaxed);
}

pub fn level_color(l: Level) -> Color32 {
    match l {
        Level::Safe => pal().mint,
        Level::Unused => pal().amber,
        Level::Review => pal().blue,
        Level::Protected => pal().steel,
    }
}

pub fn level_name(l: Level) -> &'static str {
    match l {
        Level::Safe => t!("Aman dihapus", "Safe to delete"),
        Level::Unused => t!("Mungkin tak terpakai", "Possibly unused"),
        Level::Review => t!("Periksa dulu", "Review first"),
        Level::Protected => t!("Dilindungi", "Protected"),
    }
}

pub fn level_icon(l: Level) -> char {
    match l {
        Level::Safe => icon::BROOM,
        Level::Unused => icon::CLOCK,
        Level::Review => icon::SEARCH_FILE,
        Level::Protected => icon::LOCK,
    }
}

/// Kode dari Segoe Fluent Icons, sama dengan Segoe MDL2 Assets di Windows 10.
pub mod icon {
    pub const HOME: char = '\u{E80F}';
    pub const BROOM: char = '\u{EA99}';
    pub const CLOCK: char = '\u{E823}';
    pub const SEARCH_FILE: char = '\u{E8A5}';
    pub const LOCK: char = '\u{E72E}';
    pub const MAP: char = '\u{ECA5}';
    pub const HISTORY: char = '\u{E81C}';
    pub const SCAN: char = '\u{E9D9}';
    pub const REFRESH: char = '\u{E72C}';
    pub const ADMIN: char = '\u{E7EF}';
    pub const SEARCH: char = '\u{E721}';
    pub const CHECK: char = '\u{E73E}';
    pub const CLOSE: char = '\u{E711}';
    pub const DELETE: char = '\u{E74D}';
    pub const WARNING: char = '\u{E7BA}';
    pub const FOLDER: char = '\u{E8B7}';
    pub const OPEN: char = '\u{E838}';
    pub const UP: char = '\u{E74A}';
    pub const RIGHT: char = '\u{E76C}';
    pub const SORT_UP: char = '\u{E70E}';
    pub const SORT_DOWN: char = '\u{E70D}';
    pub const DRIVE: char = '\u{EDA2}';
    pub const SETTINGS: char = '\u{E713}';
    pub const GLOBE: char = '\u{E774}';
    pub const APPS: char = '\u{E71D}';
    pub const CODE: char = '\u{E943}';
    pub const GAME: char = '\u{E7FC}';
    pub const DOWNLOAD: char = '\u{E896}';
    pub const BUG: char = '\u{EBE8}';
    pub const SYNC: char = '\u{E895}';
    pub const FILE: char = '\u{E7C3}';
    pub const VIDEO: char = '\u{E714}';
    pub const AUDIO: char = '\u{E8D6}';
    pub const PHOTO: char = '\u{E91B}';
    pub const ARCHIVE: char = '\u{F012}';
    pub const PACKAGE: char = '\u{E7B8}';
    pub const DISC: char = '\u{E958}';
    pub const SAVE: char = '\u{E74E}';
    pub const DATABASE: char = '\u{E8F1}';
    pub const BRUSH: char = '\u{E790}';
    pub const MAIL: char = '\u{E715}';
    pub const CHIP: char = '\u{E950}';
    pub const POWER: char = '\u{E7E8}';
    pub const HEART: char = '\u{E95E}';
    pub const CALENDAR: char = '\u{E787}';
    pub const INFO: char = '\u{E946}';
    pub const BATTERY: char = '\u{E83F}';
    pub const HEAT: char = '\u{E9CA}';
    pub const BROKEN: char = '\u{E8CD}';
    pub const GROWTH: char = '\u{E9D2}';
    pub const SUN: char = '\u{E706}';
    pub const MOON: char = '\u{E708}';
    pub const PLAY: char = '\u{E768}';
    pub const MOVE: char = '\u{E8DE}';
    pub const UNDO: char = '\u{E7A7}';
    pub const ZOOM: char = '\u{E8A3}';
}

pub fn rule_icon(r: Option<Rule>) -> char {
    match r {
        Some(Rule::Temp | Rule::WindowsTemp) => icon::CLOCK,
        Some(Rule::Browser | Rule::WebCache) => icon::GLOBE,
        Some(Rule::AppCache) => icon::APPS,
        Some(Rule::Dev) => icon::CODE,
        Some(Rule::Shader) => icon::GAME,
        Some(Rule::Updater) => icon::DOWNLOAD,
        Some(Rule::Crash) => icon::BUG,
        Some(Rule::WindowsUpdate) => icon::SYNC,
        None => icon::DELETE,
    }
}

pub fn kind_look(k: Kind) -> (char, Color32) {
    match k {
        Kind::Video => (icon::VIDEO, pal().pink),
        Kind::Audio => (icon::AUDIO, pal().pink),
        Kind::Image => (icon::PHOTO, pal().teal),
        Kind::Archive => (icon::ARCHIVE, pal().sand),
        Kind::Installer => (icon::PACKAGE, pal().sky),
        Kind::DiskImage => (icon::DISC, pal().sky),
        Kind::VirtualDisk => (icon::DRIVE, pal().steel),
        Kind::Backup => (icon::SAVE, pal().sand),
        Kind::Database => (icon::DATABASE, pal().steel),
        Kind::Project => (icon::BRUSH, pal().blue),
        Kind::Document => (icon::SEARCH_FILE, pal().teal),
        Kind::Email => (icon::MAIL, pal().teal),
        Kind::AiModel => (icon::CHIP, pal().blue),
        Kind::Broken => (icon::BROKEN, pal().coral),
        Kind::Log => (icon::FILE, pal().steel),
        Kind::Other => (icon::FILE, pal().steel),
    }
}

// ---------------------------------------------------------------- peta folder

/// Jenis isi folder di peta. Warnanya dipilih supaya setiap pasangan tetap bisa dibedakan, termasuk oleh mata buta warna,
/// dan teks di atasnya berkontras minimal 4,5 : 1.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Area {
    Yours,
    Media,
    Program,
    Data,
    Safe,
    Windows,
    Rest,
}

impl Area {
    pub const ALL: [Area; 7] = [Area::Yours, Area::Media, Area::Program, Area::Data, Area::Safe, Area::Windows, Area::Rest];

    pub fn color(self) -> Color32 {
        match self {
            Area::Yours => rgb(0x6FB4F4),
            Area::Media => rgb(0xF28CC0),
            Area::Program => rgb(0x6A50EE),
            Area::Data => rgb(0xFFB25C),
            Area::Safe => rgb(0x5FD69A),
            Area::Windows => if pal().dark { rgb(0x655C8C) } else { rgb(0x5A5180) },
            Area::Rest => if pal().dark { rgb(0x9C93BE) } else { rgb(0xC9C1E2) },
        }
    }

    /// Warna teks dan ikon di atas bidang berwarna penuh.
    pub fn ink(self) -> Color32 {
        if matches!(self, Area::Program | Area::Windows) { Color32::WHITE } else { DEEP }
    }

    pub fn name(self) -> &'static str {
        match self {
            Area::Yours => t!("Folder Anda", "Your folders"),
            Area::Media => t!("Video, foto, musik", "Videos, photos, music"),
            Area::Program => t!("Program", "Programs"),
            Area::Data => t!("Data aplikasi", "App data"),
            Area::Safe => t!("Aman dihapus", "Safe to delete"),
            Area::Windows => "Windows",
            Area::Rest => t!("Lainnya", "Other"),
        }
    }
}

// ---------------------------------------------------------------- huruf

fn family(name: &str) -> FontFamily {
    FontFamily::Name(name.into())
}

pub fn text(size: f32) -> FontId {
    FontId::proportional(size)
}
pub fn bold(size: f32) -> FontId {
    FontId::new(size, family("bold"))
}
/// Huruf untuk judul dan angka.
pub fn display(size: f32) -> FontId {
    bold(size)
}
pub fn icons(size: f32) -> FontId {
    FontId::new(size, family("icons"))
}

fn load(files: &[&str]) -> Option<FontData> {
    let windows = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into());
    files.iter().find_map(|f| win::map_file(&format!(r"{windows}\Fonts\{f}"))).map(FontData::from_static)
}

/// `extra`: huruf tambahan untuk nama file berbahasa Asia Timur, hanya dimuat bila memang ada.
pub fn install_fonts(ctx: &egui::Context, han: bool, hangul: bool) -> bool {
    let mut defs = FontDefinitions::empty();
    let wanted: [(&str, &[&str]); 4] = [
        ("body", &["segoeui.ttf", "tahoma.ttf", "arial.ttf"]),
        ("semibold", &["seguisb.ttf", "segoeuib.ttf", "tahomabd.ttf", "arialbd.ttf"]),
        ("symbols", &["SegoeIcons.ttf", "segmdl2.ttf"]),
        ("more", &["seguisym.ttf"]),
    ];
    let mut fallback: Vec<String> = vec!["more".into()];
    for (name, files) in wanted {
        if let Some(data) = load(files) {
            defs.font_data.insert(name.into(), Arc::new(data));
        }
    }
    let asian: [(&str, bool, &[&str]); 2] = [("han", han, &["msyh.ttc", "YuGothR.ttc", "msgothic.ttc"]), ("hangul", hangul, &["malgun.ttf"])];
    for (name, on, files) in asian {
        if let Some(data) = on.then(|| load(files)).flatten() {
            defs.font_data.insert(name.into(), Arc::new(data));
            fallback.push(name.into());
        }
    }
    if !defs.font_data.contains_key("body") {
        return false;
    }
    let have = |names: Vec<String>| -> Vec<String> { names.into_iter().filter(|n| defs.font_data.contains_key(n)).collect() };
    let list = |first: &[&str]| have(first.iter().map(|s| s.to_string()).chain(fallback.clone()).collect());
    let families = [
        (FontFamily::Proportional, list(&["body"])),
        (FontFamily::Monospace, list(&["body"])),
        (family("bold"), list(&["semibold", "body"])),
        (family("icons"), list(&["symbols", "body"])),
    ];
    defs.families.extend(families);
    ctx.set_fonts(defs);
    true
}

pub fn install_style(ctx: &egui::Context, animate: bool) {
    // Warnanya selalu dari palet sendiri, jadi tema egui tidak perlu ikut berganti.
    ctx.set_theme(egui::Theme::Light);
    let title = if pal().dark { egui::SystemTheme::Dark } else { egui::SystemTheme::Light };
    ctx.send_viewport_cmd(egui::ViewportCommand::SetTheme(title));
    ctx.style_mut_of(egui::Theme::Light, |s| {
        s.visuals = if pal().dark { egui::Visuals::dark() } else { egui::Visuals::light() };
        let v = &mut s.visuals;
        v.window_stroke = egui::Stroke::new(1.0_f32, pal().line);
        v.override_text_color = Some(pal().ink);
        v.panel_fill = pal().bg;
        v.window_fill = pal().panel;
        v.extreme_bg_color = pal().bg;
        v.selection.bg_fill = pal().accent.gamma_multiply(0.22);
        v.selection.stroke = egui::Stroke::new(1.0_f32, pal().ink);
        v.text_cursor.stroke = egui::Stroke::new(1.5_f32, pal().ink);
        for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active] {
            w.corner_radius = egui::CornerRadius::same(8);
            w.expansion = 0.0;
        }
        // Batang gulir
        v.widgets.inactive.bg_fill = pal().track;
        v.widgets.hovered.bg_fill = pal().line;
        v.widgets.active.bg_fill = pal().line;
        v.widgets.inactive.fg_stroke.color = if pal().dark { rgb(0x4A4170) } else { rgb(0xD3CAEE) };
        v.widgets.hovered.fg_stroke.color = pal().faint;
        v.widgets.active.fg_stroke.color = pal().muted;
        s.spacing.scroll = egui::style::ScrollStyle::solid();
        s.spacing.scroll.bar_width = 8.0;
        s.spacing.scroll.bar_inner_margin = 4.0;
        s.spacing.item_spacing = egui::vec2(0.0, 0.0);
        s.interaction.selectable_labels = false;
        s.animation_time = if animate { 0.14 } else { 0.0 };
        s.text_styles.insert(egui::TextStyle::Body, text(14.0));
        s.text_styles.insert(egui::TextStyle::Button, text(14.0));
        s.text_styles.insert(egui::TextStyle::Small, text(12.0));
    });
}
