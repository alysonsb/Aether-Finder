use egui::{Color32, CornerRadius, FontFamily, FontId, Margin, Stroke, Style, TextStyle, Visuals};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy)]
pub struct MacPalette {
    pub bg_window: Color32,
    pub bg_sidebar: Color32,
    pub bg_titlebar: Color32,
    pub bg_content: Color32,
    pub bg_content_alt: Color32,
    pub bg_card: Color32,
    pub bg_hover: Color32,
    pub bg_selected: Color32,
    pub bg_selected_unfocused: Color32,
    pub bg_input: Color32,
    pub bg_popup: Color32,
    pub border_subtle: Color32,
    pub border_strong: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub text_on_accent: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub folder_blue: Color32,
    pub folder_blue_dark: Color32,
    pub traffic_red: Color32,
    pub traffic_yellow: Color32,
    pub traffic_green: Color32,
    pub danger: Color32,
    pub success: Color32,
    pub warning: Color32,
}

impl MacPalette {
    pub fn from_mode_and_accent(mode: ThemeMode, rgb: [u8; 3]) -> Self {
        let mut pal = Self::from_mode(mode);
        let accent = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
        let darken = |v: u8, f: f32| -> u8 { ((v as f32) * f).clamp(0.0, 255.0) as u8 };
        let lighten = |v: u8, amt: f32| -> u8 {
            ((v as f32) + (255.0 - v as f32) * amt).clamp(0.0, 255.0) as u8
        };
        let dark_col = Color32::from_rgb(
            darken(rgb[0], 0.78),
            darken(rgb[1], 0.78),
            darken(rgb[2], 0.78),
        );
        let light_col = Color32::from_rgb(
            lighten(rgb[0], 0.12),
            lighten(rgb[1], 0.12),
            lighten(rgb[2], 0.12),
        );

        pal.accent = accent;
        pal.accent_soft = Color32::from_rgba_unmultiplied(
            rgb[0],
            rgb[1],
            rgb[2],
            if mode == ThemeMode::Dark { 54 } else { 34 },
        );
        pal.bg_selected = accent;
        pal.bg_selected_unfocused = Color32::from_rgba_unmultiplied(
            rgb[0],
            rgb[1],
            rgb[2],
            if mode == ThemeMode::Dark { 48 } else { 32 },
        );
        pal.folder_blue = if mode == ThemeMode::Dark {
            light_col
        } else {
            accent
        };
        pal.folder_blue_dark = dark_col;
        pal
    }

    pub fn from_mode(mode: ThemeMode) -> Self {
        match mode {
            // FileOS / macOS Dark Violet-Glass Palette
            ThemeMode::Dark => Self {
                bg_window: Color32::from_rgb(24, 24, 29),
                bg_sidebar: Color32::from_rgb(31, 31, 38),
                bg_titlebar: Color32::from_rgb(25, 25, 31),
                bg_content: Color32::from_rgb(22, 22, 27),
                bg_content_alt: Color32::from_rgb(28, 28, 34),
                bg_card: Color32::from_rgb(33, 33, 41),
                bg_hover: Color32::from_rgba_unmultiplied(255, 255, 255, 14),
                bg_selected: Color32::from_rgb(112, 98, 242),
                bg_selected_unfocused: Color32::from_rgba_unmultiplied(124, 110, 248, 48),
                bg_input: Color32::from_rgb(38, 38, 47),
                bg_popup: Color32::from_rgb(34, 34, 42),
                border_subtle: Color32::from_rgba_unmultiplied(255, 255, 255, 16),
                border_strong: Color32::from_rgba_unmultiplied(255, 255, 255, 34),
                text_primary: Color32::from_rgb(242, 242, 248),
                text_secondary: Color32::from_rgb(174, 174, 188),
                text_muted: Color32::from_rgb(118, 118, 134),
                text_on_accent: Color32::WHITE,
                accent: Color32::from_rgb(122, 108, 252),
                accent_soft: Color32::from_rgba_unmultiplied(122, 108, 252, 46),
                folder_blue: Color32::from_rgb(134, 114, 255),
                folder_blue_dark: Color32::from_rgb(98, 82, 232),
                traffic_red: Color32::from_rgb(255, 95, 87),
                traffic_yellow: Color32::from_rgb(254, 188, 46),
                traffic_green: Color32::from_rgb(40, 200, 64),
                danger: Color32::from_rgb(255, 69, 58),
                success: Color32::from_rgb(48, 209, 88),
                warning: Color32::from_rgb(255, 159, 10),
            },
            ThemeMode::Light => Self {
                bg_window: Color32::from_rgb(244, 244, 248),
                bg_sidebar: Color32::from_rgb(235, 235, 242),
                bg_titlebar: Color32::from_rgb(246, 246, 250),
                bg_content: Color32::from_rgb(252, 252, 255),
                bg_content_alt: Color32::from_rgb(244, 244, 249),
                bg_card: Color32::from_rgb(238, 238, 246),
                bg_hover: Color32::from_rgba_unmultiplied(0, 0, 0, 10),
                bg_selected: Color32::from_rgb(104, 90, 238),
                bg_selected_unfocused: Color32::from_rgba_unmultiplied(104, 90, 238, 34),
                bg_input: Color32::from_rgb(228, 228, 238),
                bg_popup: Color32::from_rgb(250, 250, 254),
                border_subtle: Color32::from_rgba_unmultiplied(0, 0, 0, 16),
                border_strong: Color32::from_rgba_unmultiplied(0, 0, 0, 30),
                text_primary: Color32::from_rgb(26, 26, 32),
                text_secondary: Color32::from_rgb(96, 96, 110),
                text_muted: Color32::from_rgb(142, 142, 156),
                text_on_accent: Color32::WHITE,
                accent: Color32::from_rgb(104, 90, 238),
                accent_soft: Color32::from_rgba_unmultiplied(104, 90, 238, 34),
                folder_blue: Color32::from_rgb(120, 102, 248),
                folder_blue_dark: Color32::from_rgb(88, 72, 218),
                traffic_red: Color32::from_rgb(255, 95, 87),
                traffic_yellow: Color32::from_rgb(254, 188, 46),
                traffic_green: Color32::from_rgb(40, 200, 64),
                danger: Color32::from_rgb(255, 59, 48),
                success: Color32::from_rgb(52, 199, 89),
                warning: Color32::from_rgb(255, 149, 0),
            },
        }
    }
}

pub fn apply_macos_style(ctx: &egui::Context, mode: ThemeMode, accent_rgb: [u8; 3]) {
    let p = MacPalette::from_mode_and_accent(mode, accent_rgb);
    let mut style = Style::default();

    style.text_styles = [
        (TextStyle::Heading, FontId::new(16.0, FontFamily::Proportional)),
        (TextStyle::Body, FontId::new(13.0, FontFamily::Proportional)),
        (TextStyle::Monospace, FontId::new(12.5, FontFamily::Monospace)),
        (TextStyle::Button, FontId::new(12.5, FontFamily::Proportional)),
        (TextStyle::Small, FontId::new(11.0, FontFamily::Proportional)),
    ]
    .into();

    let mut visuals = match mode {
        ThemeMode::Dark => Visuals::dark(),
        ThemeMode::Light => Visuals::light(),
    };

    visuals.window_fill = p.bg_popup;
    visuals.panel_fill = p.bg_content;
    visuals.faint_bg_color = p.bg_content_alt;
    visuals.extreme_bg_color = p.bg_input;
    visuals.window_stroke = Stroke::new(1.0_f32, p.border_strong);
    visuals.window_corner_radius = CornerRadius::same(12);
    visuals.menu_corner_radius = CornerRadius::same(10);
    visuals.selection.bg_fill = p.bg_selected;
    visuals.selection.stroke = Stroke::new(1.0_f32, p.accent);
    visuals.override_text_color = Some(p.text_primary);

    visuals.widgets.noninteractive.bg_fill = p.bg_content;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border_subtle);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(7);

    visuals.widgets.inactive.bg_fill = Color32::TRANSPARENT;
    visuals.widgets.inactive.weak_bg_fill = p.bg_card;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.inactive.bg_stroke = Stroke::NONE;
    visuals.widgets.inactive.corner_radius = CornerRadius::same(7);

    visuals.widgets.hovered.bg_fill = p.bg_hover;
    visuals.widgets.hovered.weak_bg_fill = p.bg_hover;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    visuals.widgets.hovered.corner_radius = CornerRadius::same(7);

    visuals.widgets.active.bg_fill = p.accent_soft;
    visuals.widgets.active.weak_bg_fill = p.accent_soft;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.accent);
    visuals.widgets.active.corner_radius = CornerRadius::same(7);

    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(6.0, 4.0);
    style.spacing.button_padding = egui::vec2(8.0, 4.0);
    style.spacing.window_margin = Margin::same(12);
    style.spacing.scroll.bar_width = 7.0;
    style.spacing.scroll.floating = true;

    ctx.set_style(style);
}
