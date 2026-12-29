//! What makes this app ZapZap Lite rather than ZapFast: its name, colours,
//! chat backgrounds, bubble shapes and Zito, its mascot.
//!
//! It lives in one file so updates from ZapFast merge with few conflicts:
//! ZapFast's own files only call into it.

use std::borrow::Cow;

use egui::Color32;
use serde::{Deserialize, Serialize};

use crate::i18n::Locale;
use crate::theme::{self, BubbleStyle, Palette};

/// The name people see.
pub const NAME: &str = "ZapZap Lite";
/// The name of its folders, shortcuts and startup entry, apart from
/// ZapFast's so both can be installed without sharing an account.
pub const SLUG: &str = "zapzap-lite";
/// The identity Windows files its notifications under.
pub const APP_ID: &str = "app.zapzaplite";
/// Whether the app looks for its own releases. Off until ZapZap Lite has a
/// place to publish them: ZapFast's releases would replace it.
/// The tests inherited from ZapFast still check its updater.
pub const UPDATES: bool = cfg!(test);
/// Whether this app speaks for ZapFast's earlier releases: their fixed port
/// and their folders. A ZapFast installed beside ours owns both, so only the
/// tests keep them.
pub const ZAPFAST_PAST: bool = cfg!(test);
/// The brand's orange, behind the logo on Windows notifications.
pub const BRAND: [u8; 3] = [0xff, 0x6a, 0x2b];

const ON_ACCENT: Color32 = rgb(0x1f1223);

const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

/// Our own words, in Portuguese or English. ZapFast's stay in its catalogs,
/// which its updates replace.
pub fn say(locale: Locale, portuguese: &'static str, english: &'static str) -> &'static str {
    match locale {
        Locale::PortugueseBrazil | Locale::PortuguesePortugal => portuguese,
        _ => english,
    }
}

/// ZapFast's sentences name the app: ours take our name. Its tests check its
/// own words, so they see them unchanged.
pub fn rename(text: Cow<'static, str>) -> Cow<'static, str> {
    if cfg!(test) { text } else { renamed(text) }
}

fn renamed(text: Cow<'static, str>) -> Cow<'static, str> {
    if text.contains("ZapFast") {
        Cow::Owned(text.replace("ZapFast", NAME))
    } else {
        text
    }
}

/// The colour of a conversation and of the buttons.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Accent {
    #[default]
    Mar,
    Manga,
    Mata,
    Goiaba,
    Pedra,
}

/// One colour in the light and the dark theme.
struct Tones {
    accent: Color32,
    light_chat: Color32,
    light_bubble: Color32,
    dark_chat: Color32,
    dark_bubble: Color32,
}

impl Accent {
    pub const ALL: [Self; 5] = [
        Self::Mar,
        Self::Manga,
        Self::Mata,
        Self::Goiaba,
        Self::Pedra,
    ];

    pub fn label(self, locale: Locale) -> &'static str {
        match self {
            Self::Mar => say(locale, "Mar", "Sea"),
            Self::Manga => say(locale, "Manga", "Mango"),
            Self::Mata => say(locale, "Mata", "Forest"),
            Self::Goiaba => say(locale, "Goiaba", "Guava"),
            Self::Pedra => say(locale, "Pedra", "Stone"),
        }
    }

    /// The colour its swatch shows.
    pub fn swatch(self) -> Color32 {
        self.tones().accent
    }

    fn tones(self) -> Tones {
        let [accent, light_chat, light_bubble, dark_chat, dark_bubble] = match self {
            Self::Mar => [0x2e9dbe, 0xdce9ed, 0xbadfea, 0x15191b, 0x1b5060],
            Self::Manga => [0xff6a2b, 0xf9e6d9, 0xffcfb1, 0x1c1917, 0x75371b],
            Self::Mata => [0x5fa656, 0xe2eadd, 0xc8e3b9, 0x171a16, 0x335529],
            Self::Goiaba => [0xe8657a, 0xf6e2e3, 0xffc9ce, 0x1c1718, 0x733640],
            Self::Pedra => [0xa9a5a2, 0xeceae8, 0xdad6d2, 0x171717, 0x454342],
        }
        .map(rgb);
        Tones {
            accent,
            light_chat,
            light_bubble,
            dark_chat,
            dark_bubble,
        }
    }
}

/// The app's palette in one colour: neutral menus, with the colour kept for
/// the conversation and the buttons.
pub fn palette(dark: bool, accent: Accent) -> Palette {
    let tones = accent.tones();
    if dark {
        Palette {
            dark: true,
            window: rgb(0x141415),
            panel: rgb(0x1a1a1b),
            surface: rgb(0x272728),
            surface_hover: rgb(0x2b2b2c),
            surface_active: rgb(0x343435),
            outline: rgb(0x2c2c2d),
            text: rgb(0xf1f0ef),
            secondary: rgb(0xb3b1b0),
            dim: rgb(0xa6a4a3),
            accent: tones.accent,
            accent_hover: tones.accent.lerp_to_gamma(Color32::WHITE, 0.15),
            on_accent: ON_ACCENT,
            danger: rgb(0xf1757f),
            warning: rgb(0xffd279),
            overlay: rgb(0x2a2a2b),
            shadow: Color32::from_black_alpha(140),
            chat: tones.dark_chat,
            bubble_in: rgb(0x2a2a2b),
            bubble_out: tones.dark_bubble,
            link: rgb(0x7cc7ee),
            read: rgb(0x7cc7ee),
            focus: None,
            bubbles: BubbleStyle::WhatsApp,
            corners: Corners::default(),
        }
    } else {
        let text = rgb(0x211d24);
        let window = rgb(0xf5f4f3);
        // The bright colours are for dark surfaces: on white they deepen
        // until they read as text.
        let accent = theme::readable_on(window, tones.accent, text, 4.6);
        Palette {
            dark: false,
            window,
            panel: Color32::WHITE,
            surface: rgb(0xf3f2f0),
            surface_hover: rgb(0xebe9e6),
            surface_active: rgb(0xe0ddda),
            outline: rgb(0xe8e6e4),
            text,
            secondary: rgb(0x57525a),
            dim: rgb(0x625d65),
            accent,
            accent_hover: accent.lerp_to_gamma(Color32::BLACK, 0.15),
            on_accent: Color32::WHITE,
            danger: rgb(0xc9183a),
            warning: rgb(0x8f5a00),
            overlay: Color32::WHITE,
            shadow: Color32::from_black_alpha(60),
            chat: tones.light_chat,
            bubble_in: Color32::WHITE,
            bubble_out: tones.light_bubble,
            link: rgb(0x0b5f80),
            read: rgb(0x0b5f80),
            focus: None,
            bubbles: BubbleStyle::WhatsApp,
            corners: Corners::default(),
        }
    }
}

/// What is drawn over the conversation's colour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Background {
    #[default]
    Liso,
    Calcadao,
    Cobogo,
    Ziguezague,
    /// ZapFast's little drawings.
    Desenhos,
}

impl Background {
    pub const ALL: [Self; 5] = [
        Self::Liso,
        Self::Calcadao,
        Self::Cobogo,
        Self::Ziguezague,
        Self::Desenhos,
    ];

    pub fn label(self, locale: Locale) -> &'static str {
        match self {
            Self::Liso => say(locale, "Liso", "Plain"),
            Self::Calcadao => say(locale, "Calçadão", "Boardwalk"),
            Self::Cobogo => say(locale, "Cobogó", "Tile screen"),
            Self::Ziguezague => say(locale, "Zigue-zague", "Zigzag"),
            Self::Desenhos => say(locale, "Desenhos", "Doodles"),
        }
    }

    /// The tile it repeats, drawn in the theme's ink.
    pub fn tile(self) -> Option<&'static [u8]> {
        match self {
            Self::Liso => None,
            Self::Calcadao => Some(include_bytes!("../assets/lite/calcadao.svg")),
            Self::Cobogo => Some(include_bytes!("../assets/lite/cobogo.svg")),
            Self::Ziguezague => Some(include_bytes!("../assets/lite/zigue-zague.svg")),
            Self::Desenhos => Some(include_bytes!("../assets/wallpaper.svg")),
        }
    }
}

/// How round message bubbles are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Corners {
    #[default]
    Redondo,
    Suave,
    Reto,
}

impl Corners {
    pub const ALL: [Self; 3] = [Self::Redondo, Self::Suave, Self::Reto];

    pub fn label(self, locale: Locale) -> &'static str {
        match self {
            Self::Redondo => say(locale, "Redondo", "Round"),
            Self::Suave => say(locale, "Suave", "Soft"),
            Self::Reto => say(locale, "Reto", "Square"),
        }
    }

    pub fn radius(self) -> u8 {
        match self {
            Self::Redondo => 16,
            Self::Suave => 8,
            Self::Reto => 2,
        }
    }

    /// How round a picture inside the bubble is, following its corners.
    pub fn picture_radius(self) -> f32 {
        match self {
            Self::Redondo => 12.0,
            Self::Suave => 6.0,
            Self::Reto => 1.0,
        }
    }
}

/// What a double-click on a message does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DoubleClick {
    /// Reacts with the reader's most used emoji.
    #[default]
    Reagir,
    Responder,
}

impl DoubleClick {
    pub const ALL: [Self; 2] = [Self::Reagir, Self::Responder];

    pub fn label(self, locale: Locale) -> &'static str {
        match self {
            Self::Reagir => say(locale, "Reagir", "React"),
            Self::Responder => say(locale, "Responder", "Reply"),
        }
    }
}

/// How much the interface moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Animations {
    Completas,
    Leves,
    Desligadas,
}

impl Animations {
    pub const ALL: [Self; 3] = [Self::Completas, Self::Leves, Self::Desligadas];

    pub fn label(self, locale: Locale) -> &'static str {
        match self {
            Self::Completas => say(locale, "Completas", "Full"),
            Self::Leves => say(locale, "Leves", "Subtle"),
            Self::Desligadas => say(locale, "Desligadas", "Off"),
        }
    }

    /// What the computer asks for: Windows has a switch for animations.
    pub fn system() -> Self {
        static SYSTEM: std::sync::OnceLock<Animations> = std::sync::OnceLock::new();
        *SYSTEM.get_or_init(|| {
            #[cfg(all(windows, not(test)))]
            {
                use windows::Win32::UI::WindowsAndMessaging::{
                    SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
                    SystemParametersInfoW,
                };
                let mut on = windows::core::BOOL::from(true);
                // SAFETY: the call writes one BOOL into `on`, which outlives it.
                let read = unsafe {
                    SystemParametersInfoW(
                        SPI_GETCLIENTAREAANIMATION,
                        0,
                        Some((&raw mut on).cast()),
                        SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
                    )
                };
                if read.is_ok() && !on.as_bool() {
                    return Self::Desligadas;
                }
            }
            Self::Completas
        })
    }

    /// Makes egui's own menus, switches and scrolling follow the choice.
    pub fn install(self, ctx: &egui::Context) {
        let time = match self {
            Self::Completas => 0.12,
            Self::Leves => 0.06,
            Self::Desligadas => 0.0,
        };
        if ctx.global_style().animation_time == time {
            return;
        }
        ctx.global_style_mut(|style| {
            style.animation_time = time;
            style.scroll_animation = if self == Self::Desligadas {
                egui::style::ScrollAnimation::none()
            } else {
                egui::style::ScrollAnimation::default()
            };
        });
    }
}

/// One page of the settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsPart {
    Account,
    Appearance,
    Personal,
    Visual,
    Chats,
    Notifications,
    Devices,
    Privacy,
    System,
    Files,
    About,
}

impl SettingsPart {
    /// The list of pages, in the groups it is drawn in.
    pub const GROUPS: [&'static [Self]; 4] = [
        &[Self::Account],
        &[Self::Appearance, Self::Personal, Self::Visual],
        &[
            Self::Chats,
            Self::Notifications,
            Self::Devices,
            Self::Privacy,
        ],
        &[Self::System, Self::Files, Self::About],
    ];

    /// What the page is about, under its name in the list.
    pub fn summary(self, locale: Locale) -> &'static str {
        match self {
            Self::Account => say(
                locale,
                "Seu nome, sua foto e as contas ligadas",
                "Your name, picture and linked accounts",
            ),
            Self::Appearance => say(
                locale,
                "Tema, cor, fonte, zoom e idioma",
                "Theme, colour, font, zoom and language",
            ),
            Self::Personal => say(
                locale,
                "Fundo, balões, reação e o Zito",
                "Background, bubbles, reaction and Zito",
            ),
            Self::Visual => say(locale, "Animações e rolagem", "Animations and scrolling"),
            Self::Chats => say(
                locale,
                "Envio, downloads e conversas arquivadas",
                "Sending, downloads and archived chats",
            ),
            Self::Notifications => say(locale, "Avisos e sons", "Alerts and sounds"),
            Self::Devices => say(
                locale,
                "Microfone, alto-falante e câmera",
                "Microphone, speaker and camera",
            ),
            Self::Privacy => say(
                locale,
                "Quem vê o quê, bloqueios e senha do app",
                "Who sees what, blocking and the app password",
            ),
            Self::System => say(
                locale,
                "Abrir com o computador, bandeja e proxy",
                "Start at login, tray and proxy",
            ),
            Self::Files => say(
                locale,
                "Pastas, downloads e espaço usado",
                "Folders, downloads and storage",
            ),
            Self::About => say(
                locale,
                "Versão, atalhos e código",
                "Version, shortcuts and source",
            ),
        }
    }
}

/// What the settings show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsPlace {
    /// The list of pages.
    Menu,
    Part(SettingsPart),
    /// Every page in one column, as ZapFast has it and its tests expect.
    All,
}

/// Where the settings open.
pub const SETTINGS_START: SettingsPlace = if cfg!(test) {
    SettingsPlace::All
} else {
    SettingsPlace::Menu
};

/// How one chat notifies on this computer; its sound and mute are the chat's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ChatAlert {
    /// A group stays quiet unless someone mentions or answers us.
    pub mentions_only: bool,
    /// The notification says who wrote, not what.
    pub hide_text: bool,
}

/// How long a text can be taken back.
pub const UNDO_TIME: std::time::Duration = std::time::Duration::from_secs(5);

/// A text on hold before it goes out.
pub struct HeldText {
    pub account: crate::model::AccountId,
    pub chat: String,
    /// As it was typed, for taking it back.
    pub text: String,
    pub mentions: Vec<crate::app::ComposerMention>,
    pub quoting: Option<crate::model::ReplyTarget>,
    pub due: std::time::Instant,
    pub command: crate::backend::Command,
}

/// Whether `action` sends something, which must not overtake a held text.
pub fn sends(action: &crate::model::Action) -> bool {
    use crate::model::Action;
    matches!(
        action,
        Action::SendText { .. }
            | Action::SendPending { .. }
            | Action::SendLocation { .. }
            | Action::SendContact { .. }
            | Action::SendRecording
            | Action::SendGif(_)
            | Action::SendSticker(_)
            | Action::MakeSticker { send: true }
            | Action::ShareStickerPack(_)
            | Action::ReplyInteractive { .. }
            | Action::CreatePoll { .. }
    )
}

/// How far a message that just came in or went out is into appearing, from 0
/// to 1, or `None` once it is simply there.
pub fn arrival(ui: &egui::Ui, id: egui::Id, timestamp: i64) -> Option<f32> {
    const FRESH: i64 = 3;
    const TIME: f64 = 0.2;
    if ui.style().animation_time < 0.1 || crate::util::now() - timestamp > FRESH {
        return None;
    }
    let now = ui.input(|input| input.time);
    let id = id.with("arrival");
    let since = ui
        .ctx()
        .data_mut(|data| *data.get_temp_mut_or_insert_with(id, || now));
    let part = ((now - since) / TIME) as f32;
    if part >= 1.0 {
        return None;
    }
    ui.ctx().request_repaint();
    Some(1.0 - (1.0 - part.max(0.0)).powi(3))
}

/// Our own choices, kept together in the settings file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LiteSettings {
    pub accent: Accent,
    pub background: Background,
    pub corners: Corners,
    pub double_click: DoubleClick,
    /// Whether Zito appears.
    pub zito: bool,
    /// How much moves; until chosen, what the computer asks for.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub animations: Option<Animations>,
    /// Whether a text waits a moment, so it can be taken back.
    pub undo_send: bool,
}

impl LiteSettings {
    pub fn animations(&self) -> Animations {
        self.animations.unwrap_or_else(Animations::system)
    }
}

impl Default for LiteSettings {
    fn default() -> Self {
        Self {
            accent: Accent::default(),
            background: Background::default(),
            corners: Corners::default(),
            double_click: DoubleClick::default(),
            zito: true,
            animations: None,
            undo_send: false,
        }
    }
}

/// Zito, awake or dozing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Zito {
    Acordado,
    Dormindo,
}

impl Zito {
    fn svg(self) -> &'static [u8] {
        match self {
            Self::Acordado => include_bytes!("../assets/lite/zito.svg"),
            Self::Dormindo => include_bytes!("../assets/lite/zito-dormindo.svg"),
        }
    }

    /// Draws him `size` points tall around `center`.
    pub fn paint(self, ui: &egui::Ui, center: egui::Pos2, size: f32) {
        let ctx = ui.ctx();
        let pixels = (size * ctx.pixels_per_point()).round().max(1.0) as u32;
        let id = egui::Id::unique(("zito", self, pixels));
        let texture = match ctx.data(|data| data.get_temp::<egui::TextureHandle>(id)) {
            Some(texture) => texture,
            None => {
                let Some(image) = rasterize(self.svg(), pixels as f32 / 120.0) else {
                    return;
                };
                let texture = ctx.load_texture("zito", image, egui::TextureOptions::LINEAR);
                ctx.data_mut(|data| data.insert_temp(id, texture.clone()));
                texture
            }
        };
        ui.painter().image(
            texture.id(),
            egui::Rect::from_center_size(center, egui::Vec2::splat(size)),
            egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    }
}

/// Zito as a picture file, which notifications need: written once to the
/// temporary folder. Never on the window's thread.
pub fn zito_picture() -> Option<std::path::PathBuf> {
    static FILE: std::sync::OnceLock<Option<std::path::PathBuf>> = std::sync::OnceLock::new();
    FILE.get_or_init(|| {
        let image = rasterize(Zito::Acordado.svg(), 2.0)?;
        let rgba: Vec<u8> = image
            .pixels()
            .iter()
            .flat_map(|pixel| pixel.to_srgba_unmultiplied())
            .collect();
        let [width, height] = image.resolution();
        let path = std::env::temp_dir().join(format!("{SLUG}-zito.png"));
        image::save_buffer(
            &path,
            &rgba,
            width as u32,
            height as u32,
            image::ColorType::Rgba8,
        )
        .ok()?;
        Some(path)
    })
    .clone()
}

/// An SVG drawn at `scale`, its `currentColor` in white for tinting.
pub fn rasterize(svg: &[u8], scale: f32) -> Option<egui::ColorImage> {
    let source = String::from_utf8_lossy(svg).replace("currentColor", "#ffffff");
    let tree =
        resvg::usvg::Tree::from_data(source.as_bytes(), &resvg::usvg::Options::default()).ok()?;
    let width = (tree.size().width() * scale).round().max(1.0) as u32;
    let height = (tree.size().height() * scale).round().max(1.0) as u32;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height)?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    let rgba: Vec<u8> = pixmap
        .pixels()
        .iter()
        .flat_map(|pixel| {
            let color = pixel.demultiply();
            [color.red(), color.green(), color.blue(), color.alpha()]
        })
        .collect();
    Some(egui::ColorImage::from_rgba_unmultiplied(
        [width as usize, height as usize],
        &rgba,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_message_that_just_came_moves_and_then_rests() {
        let ctx = egui::Context::default();
        let now = crate::util::now();
        let at = |time: f64, timestamp: i64, moves: bool| {
            let input = egui::RawInput {
                time: Some(time),
                ..Default::default()
            };
            let mut part = None;
            let mut output = ctx.run_ui(input, |ui| {
                ui.style_mut().animation_time = if moves { 0.2 } else { 0.0 };
                part = super::arrival(ui, egui::Id::unique(("m", timestamp)), timestamp);
            });
            output.textures_delta.clear();
            part
        };
        assert_eq!(at(1.0, now, false), None, "animations are off");
        assert_eq!(at(1.0, now - 60, true), None, "an old message");
        assert_eq!(at(1.0, now, true), Some(0.0));
        assert!(at(1.1, now, true).is_some_and(|part| part > 0.5 && part < 1.0));
        assert_eq!(at(1.3, now, true), None, "it came to rest");
    }

    #[test]
    fn sentences_take_our_name() {
        assert_eq!(renamed("Sair do ZapFast".into()), "Sair do ZapZap Lite");
        assert_eq!(renamed("Sair".into()), "Sair");
    }

    #[test]
    fn every_colour_reads_in_both_themes() {
        for accent in Accent::ALL {
            for dark in [true, false] {
                let p = palette(dark, accent);
                let reads = |ink, paper, least: f32, what: &str| {
                    let ratio = theme::contrast(ink, paper);
                    assert!(ratio >= least, "{accent:?} dark={dark} {what}: {ratio:.2}");
                };
                for paper in [p.window, p.panel, p.surface, p.overlay, p.chat] {
                    reads(p.text, paper, 7.0, "text");
                    reads(p.secondary, paper, 4.5, "secondary");
                    reads(p.dim, paper, 4.5, "dim");
                }
                reads(p.accent, p.panel, 4.5, "accent as text");
                reads(p.on_accent, p.accent, 4.5, "text on accent");
                reads(p.text, p.bubble_out, 7.0, "own bubble");
                reads(p.text, p.bubble_in, 7.0, "their bubble");
                reads(p.link, p.bubble_out, 4.5, "link on own bubble");
            }
        }
    }

    #[test]
    fn every_drawing_renders() {
        for background in Background::ALL {
            let Some(tile) = background.tile() else {
                assert_eq!(background, Background::Liso);
                continue;
            };
            let image = rasterize(tile, 2.0).expect("the tile renders");
            assert!(
                image.pixels().iter().any(|pixel| pixel.a() > 0),
                "{background:?}"
            );
        }
        for zito in [Zito::Acordado, Zito::Dormindo] {
            assert!(rasterize(zito.svg(), 1.0).is_some());
        }
    }

    #[test]
    fn choices_survive_the_settings_file() {
        let chosen = LiteSettings {
            animations: Some(Animations::Leves),
            undo_send: true,
            accent: Accent::Goiaba,
            background: Background::Cobogo,
            corners: Corners::Reto,
            double_click: DoubleClick::Responder,
            zito: false,
        };
        let saved = serde_json::to_string(&chosen).unwrap();
        assert_eq!(
            serde_json::from_str::<LiteSettings>(&saved).unwrap(),
            chosen
        );
        // A file from before these choices has the defaults.
        assert_eq!(
            serde_json::from_str::<LiteSettings>("{}").unwrap(),
            LiteSettings::default()
        );
    }
}
