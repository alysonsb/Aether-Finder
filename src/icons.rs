use egui::{pos2, vec2, Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Shape, Stroke, StrokeKind};

use crate::fs_engine::FileKind;
use crate::theme::MacPalette;

/// Draws a crisp macOS-style vector icon for list/column rows.
pub fn paint_file_icon(painter: &Painter, rect: Rect, kind: FileKind, p: &MacPalette) {
    match kind {
        FileKind::Folder => paint_macos_folder(painter, rect, p.folder_blue, p.folder_blue_dark),
        FileKind::Image => paint_doc_badge(
            painter,
            rect,
            Color32::from_rgb(255, 159, 10),
            Color32::from_rgb(245, 240, 232),
            "IMG",
        ),
        FileKind::Video => paint_doc_badge(
            painter,
            rect,
            Color32::from_rgb(90, 200, 250),
            Color32::from_rgb(232, 244, 252),
            "VID",
        ),
        FileKind::Audio => paint_doc_badge(
            painter,
            rect,
            Color32::from_rgb(191, 90, 242),
            Color32::from_rgb(242, 232, 252),
            "AUD",
        ),
        FileKind::Code => paint_doc_badge(
            painter,
            rect,
            Color32::from_rgb(48, 209, 88),
            Color32::from_rgb(228, 248, 234),
            "</>",
        ),
        FileKind::Pdf => paint_doc_badge(
            painter,
            rect,
            Color32::from_rgb(255, 69, 58),
            Color32::from_rgb(252, 236, 234),
            "PDF",
        ),
        FileKind::Archive => paint_doc_badge(
            painter,
            rect,
            Color32::from_rgb(152, 152, 164),
            Color32::from_rgb(236, 236, 242),
            "ZIP",
        ),
        FileKind::Executable => paint_doc_badge(
            painter,
            rect,
            Color32::from_rgb(122, 108, 252),
            Color32::from_rgb(236, 234, 252),
            "APP",
        ),
        FileKind::Document => paint_doc_badge(
            painter,
            rect,
            Color32::from_rgb(64, 156, 255),
            Color32::from_rgb(236, 244, 254),
            "DOC",
        ),
        FileKind::Other => paint_doc_badge(
            painter,
            rect,
            Color32::from_rgb(124, 124, 138),
            Color32::from_rgb(236, 236, 242),
            "",
        ),
    }
}

/// Classic macOS layered folder icon (small size for List / Columns).
pub fn paint_macos_folder(painter: &Painter, rect: Rect, front: Color32, back: Color32) {
    let w = rect.width();
    let h = rect.height();
    let x = rect.min.x;
    let y = rect.min.y;

    let tab = Rect::from_min_size(pos2(x + w * 0.04, y + h * 0.12), vec2(w * 0.44, h * 0.28));
    painter.rect_filled(tab, CornerRadius::same((w * 0.12).max(2.0) as u8), back);

    let back_body = Rect::from_min_size(pos2(x + w * 0.04, y + h * 0.22), vec2(w * 0.92, h * 0.66));
    painter.rect_filled(back_body, CornerRadius::same((w * 0.12).max(2.0) as u8), back);

    let front_body =
        Rect::from_min_size(pos2(x + w * 0.04, y + h * 0.30), vec2(w * 0.92, h * 0.58));
    painter.rect_filled(
        front_body,
        CornerRadius::same((w * 0.12).max(2.0) as u8),
        front,
    );

    let highlight_y = y + h * 0.31;
    painter.line_segment(
        [pos2(x + w * 0.12, highlight_y), pos2(x + w * 0.88, highlight_y)],
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 75)),
    );
}

/// FileOS-style 3D Accent-Glass Folder with stacked white papers peeking out and item count badge!
pub fn paint_fileos_folder_card(
    painter: &Painter,
    rect: Rect,
    item_count: Option<usize>,
    selected: bool,
    hovered: bool,
    p: &MacPalette,
) {
    let w = rect.width();
    let h = rect.height();
    let x = rect.min.x;
    let y = rect.min.y;

    let lift = |c: Color32, amt: f32| -> Color32 {
        let f = |v: u8| ((v as f32) + (255.0 - v as f32) * amt).clamp(0.0, 255.0) as u8;
        Color32::from_rgb(f(c.r()), f(c.g()), f(c.b()))
    };
    let back_col = if selected {
        lift(p.folder_blue_dark, 0.16)
    } else {
        p.folder_blue_dark
    };
    let base_front = if selected {
        lift(p.folder_blue, 0.14)
    } else if hovered {
        lift(p.folder_blue, 0.07)
    } else {
        p.folder_blue
    };
    let front_col = Color32::from_rgba_unmultiplied(
        base_front.r(),
        base_front.g(),
        base_front.b(),
        if selected { 245 } else if hovered { 238 } else { 224 },
    );

    // Subtle drop shadow
    let shadow = Rect::from_min_size(pos2(x + 4.0, y + h * 0.24), vec2(w - 8.0, h * 0.74));
    painter.rect_filled(
        shadow.translate(vec2(0.0, 3.0)),
        CornerRadius::same(12),
        Color32::from_rgba_unmultiplied(0, 0, 0, 60),
    );

    // Folder back tab
    let tab = Rect::from_min_size(pos2(x + 4.0, y + h * 0.04), vec2(w * 0.42, h * 0.26));
    painter.rect_filled(tab, CornerRadius::same(8), back_col);

    // Folder back body
    let back_body = Rect::from_min_size(pos2(x + 4.0, y + h * 0.14), vec2(w - 8.0, h * 0.80));
    painter.rect_filled(back_body, CornerRadius::same(11), back_col);

    // Stacked white paper sheets peeking out from inside the folder
    let paper_back = Rect::from_min_size(pos2(x + w * 0.16, y + h * 0.19), vec2(w * 0.72, h * 0.45));
    painter.rect_filled(
        paper_back,
        CornerRadius::same(5),
        Color32::from_rgba_unmultiplied(235, 236, 248, 210),
    );
    let paper_front = Rect::from_min_size(pos2(x + w * 0.12, y + h * 0.24), vec2(w * 0.76, h * 0.48));
    painter.rect_filled(paper_front, CornerRadius::same(5), Color32::WHITE);

    // Translucent Violet-Glass front pocket
    let front_body = Rect::from_min_size(pos2(x + 4.0, y + h * 0.34), vec2(w - 8.0, h * 0.61));
    painter.rect_filled(front_body, CornerRadius::same(11), front_col);
    painter.rect_stroke(
        front_body,
        CornerRadius::same(11),
        Stroke::new(
            if selected { 1.6_f32 } else { 1.0_f32 },
            if selected {
                Color32::WHITE
            } else {
                Color32::from_rgba_unmultiplied(255, 255, 255, 72)
            },
        ),
        StrokeKind::Inside,
    );

    // Top specular glass highlight on pocket
    painter.line_segment(
        [
            pos2(front_body.min.x + 12.0, front_body.min.y + 1.2),
            pos2(front_body.max.x - 12.0, front_body.min.y + 1.2),
        ],
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 115)),
    );

    // Item count badge in top-left of front pocket (just like FileOS!)
    if let Some(count) = item_count {
        let lbl = if count == 1 {
            "1 item".to_string()
        } else {
            format!("{} itens", count)
        };
        painter.text(
            front_body.min + vec2(10.0, 9.0),
            Align2::LEFT_TOP,
            lbl,
            FontId::proportional(10.5),
            Color32::from_rgba_unmultiplied(255, 255, 255, 225),
        );
    }

    // Subtle minimal folder glyph in center of pocket
    let c = front_body.center() + vec2(0.0, 4.0);
    let mini = Rect::from_center_size(c, vec2(16.0, 19.0));
    painter.rect_stroke(
        mini,
        CornerRadius::same(3),
        Stroke::new(1.3_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 175)),
        StrokeKind::Inside,
    );
    painter.line_segment(
        [pos2(mini.min.x + 4.0, c.y - 2.0), pos2(mini.max.x - 4.0, c.y - 2.0)],
        Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 175)),
    );
    painter.line_segment(
        [pos2(mini.min.x + 4.0, c.y + 2.5), pos2(mini.max.x - 5.0, c.y + 2.5)],
        Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 175)),
    );
}

/// Rich stylized FileOS card preview for non-image files (adapts cleanly to Dark & Light Mode!).
pub fn paint_file_card_preview(painter: &Painter, rect: Rect, kind: FileKind, p: &MacPalette) {
    let c = rect.center();
    let is_light = p.bg_content.r() > 200;
    let top_r = CornerRadius {
        nw: 12,
        ne: 12,
        sw: 0,
        se: 0,
    };
    let surface_neutral = if is_light {
        Color32::from_rgb(234, 236, 246)
    } else {
        Color32::from_rgb(34, 34, 42)
    };
    let surface_code = if is_light {
        Color32::from_rgb(232, 236, 248)
    } else {
        Color32::from_rgb(26, 28, 38)
    };
    let surface_media = if is_light {
        Color32::from_rgb(236, 230, 250)
    } else {
        Color32::from_rgb(42, 34, 58)
    };

    match kind {
        FileKind::Document | FileKind::Pdf => {
            painter.rect_filled(rect, top_r, surface_neutral);
            let page = Rect::from_center_size(c, vec2(rect.width() * 0.56, rect.height() * 0.84));
            painter.rect_filled(page, CornerRadius::same(5), Color32::WHITE);
            painter.rect_stroke(
                page,
                CornerRadius::same(5),
                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0, 0, 0, 22)),
                StrokeKind::Inside,
            );
            let bar_col = if kind == FileKind::Pdf {
                Color32::from_rgb(245, 76, 68)
            } else {
                Color32::from_rgb(48, 196, 108)
            };
            let header = Rect::from_min_size(page.min + vec2(8.0, 8.0), vec2(page.width() * 0.42, 6.0));
            painter.rect_filled(header, CornerRadius::same(2), bar_col);
            for i in 0..5 {
                let y = page.min.y + 22.0 + i as f32 * 9.0;
                if y > page.max.y - 8.0 {
                    break;
                }
                let line_w = if i == 4 { page.width() * 0.52 } else { page.width() - 16.0 };
                painter.line_segment(
                    [pos2(page.min.x + 8.0, y), pos2(page.min.x + 8.0 + line_w, y)],
                    Stroke::new(2.0_f32, Color32::from_rgb(206, 210, 222)),
                );
            }
        }
        FileKind::Code => {
            painter.rect_filled(rect, top_r, surface_code);
            let colors = [
                Color32::from_rgb(232, 72, 146),
                Color32::from_rgb(66, 148, 245),
                Color32::from_rgb(44, 186, 114),
                Color32::from_rgb(235, 162, 42),
                Color32::from_rgb(142, 108, 245),
            ];
            for i in 0..5 {
                let y = rect.min.y + 18.0 + i as f32 * 13.0;
                let indent = if i % 2 == 1 { 24.0 } else { 14.0 };
                let lw = (rect.width() * (0.45 + ((i * 19) % 30) as f32 * 0.01))
                    .min(rect.width() - indent - 14.0);
                painter.line_segment(
                    [pos2(rect.min.x + indent, y), pos2(rect.min.x + indent + lw, y)],
                    Stroke::new(3.5_f32, colors[i % colors.len()]),
                );
            }
        }
        FileKind::Video => {
            painter.rect_filled(rect, top_r, surface_media);
            let r = 18.0_f32;
            painter.circle_filled(c, r, p.accent);
            let tri = vec![
                pos2(c.x - 5.0, c.y - 7.0),
                pos2(c.x + 8.0, c.y),
                pos2(c.x - 5.0, c.y + 7.0),
            ];
            painter.add(Shape::convex_polygon(tri, Color32::WHITE, Stroke::NONE));
        }
        FileKind::Audio => {
            painter.rect_filled(rect, top_r, surface_media);
            let heights = [16.0, 32.0, 24.0, 44.0, 28.0, 38.0, 20.0];
            let start_x = c.x - (heights.len() as f32 * 10.0) * 0.5 + 3.0;
            for (i, h) in heights.iter().enumerate() {
                let bx = start_x + i as f32 * 10.0;
                painter.rect_filled(
                    Rect::from_center_size(pos2(bx, c.y), vec2(5.0, *h)),
                    CornerRadius::same(3),
                    p.accent,
                );
            }
        }
        FileKind::Archive => {
            painter.rect_filled(rect, top_r, surface_neutral);
            let box_r = Rect::from_center_size(c, vec2(46.0, 46.0));
            painter.rect_filled(box_r, CornerRadius::same(8), Color32::from_rgb(196, 148, 92));
            painter.rect_filled(
                Rect::from_center_size(c, vec2(10.0, 46.0)),
                CornerRadius::same(1),
                Color32::from_rgb(154, 112, 64),
            );
        }
        FileKind::Executable => {
            painter.rect_filled(rect, top_r, surface_neutral);
            let disk = Rect::from_center_size(c, vec2(48.0, 40.0));
            painter.rect_filled(disk, CornerRadius::same(8), Color32::WHITE);
            painter.rect_stroke(
                disk,
                CornerRadius::same(8),
                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0, 0, 0, 28)),
                StrokeKind::Inside,
            );
            painter.rect_filled(
                Rect::from_min_size(pos2(disk.min.x + 8.0, disk.max.y - 10.0), vec2(32.0, 4.0)),
                CornerRadius::same(2),
                p.accent,
            );
        }
        _ => {
            painter.rect_filled(rect, top_r, surface_neutral);
            let page = Rect::from_center_size(c, vec2(38.0, 48.0));
            painter.rect_filled(page, CornerRadius::same(6), Color32::WHITE);
            painter.rect_stroke(
                page,
                CornerRadius::same(6),
                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0, 0, 0, 22)),
                StrokeKind::Inside,
            );
        }
    }
}

/// Draws a tiny crisp extension badge pill (e.g. PNG, PDF, RS) inside FileOS file cards.
pub fn paint_mini_ext_badge(painter: &Painter, rect: Rect, kind: FileKind, ext: &str) {
    let accent = match kind {
        FileKind::Image => Color32::from_rgb(255, 159, 10),
        FileKind::Pdf => Color32::from_rgb(255, 69, 58),
        FileKind::Video => Color32::from_rgb(90, 200, 250),
        FileKind::Audio => Color32::from_rgb(191, 90, 242),
        FileKind::Code => Color32::from_rgb(48, 209, 88),
        FileKind::Document => Color32::from_rgb(64, 156, 255),
        FileKind::Executable => Color32::from_rgb(122, 108, 252),
        _ => Color32::from_rgb(132, 132, 148),
    };
    painter.rect_filled(rect, CornerRadius::same(4), Color32::from_rgb(242, 244, 250));
    let band = Rect::from_min_size(
        pos2(rect.min.x + 1.0, rect.max.y - 9.0),
        vec2(rect.width() - 2.0, 8.0),
    );
    painter.rect_filled(band, CornerRadius::same(2), accent);
    let short: String = if ext.is_empty() {
        "DOC".into()
    } else {
        ext.chars().take(3).collect()
    };
    painter.text(
        band.center(),
        Align2::CENTER_CENTER,
        short,
        FontId::proportional(6.5),
        Color32::WHITE,
    );
}

fn paint_doc_badge(
    painter: &Painter,
    rect: Rect,
    accent: Color32,
    paper: Color32,
    label: &str,
) {
    let w = rect.width();
    let h = rect.height();
    let doc_w = w * 0.78;
    let doc_h = h * 0.88;
    let doc_rect = Rect::from_center_size(rect.center(), vec2(doc_w, doc_h));
    let radius = (w * 0.12).max(2.0) as u8;

    painter.rect_filled(doc_rect, CornerRadius::same(radius), paper);
    painter.rect_stroke(
        doc_rect,
        CornerRadius::same(radius),
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(0, 0, 0, 35)),
        StrokeKind::Inside,
    );

    if !label.is_empty() && w >= 28.0 {
        let band = Rect::from_min_size(
            pos2(doc_rect.min.x + 2.0, doc_rect.max.y - doc_h * 0.38),
            vec2(doc_w - 4.0, doc_h * 0.30),
        );
        painter.rect_filled(band, CornerRadius::same(3), accent);
        painter.text(
            band.center(),
            Align2::CENTER_CENTER,
            label,
            FontId::proportional((w * 0.21).clamp(7.5, 11.0)),
            Color32::WHITE,
        );
    } else {
        let bar = Rect::from_min_size(
            pos2(doc_rect.min.x + 2.0, doc_rect.max.y - doc_h * 0.32),
            vec2(doc_w - 4.0, (doc_h * 0.22).max(3.0)),
        );
        painter.rect_filled(bar, CornerRadius::same(2), accent);
    }
}

pub fn paint_drive_icon(painter: &Painter, rect: Rect, color: Color32) {
    let r = rect.shrink(1.5);
    painter.rect_filled(r, CornerRadius::same(3), color);
    let led = Pos2::new(r.max.x - 4.0, r.max.y - 4.0);
    painter.circle_filled(led, 1.5, Color32::from_rgb(48, 209, 88));
}

pub fn paint_sidebar_glyph(painter: &Painter, rect: Rect, kind: SidebarGlyph, color: Color32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.36;
    let stroke = Stroke::new(1.5_f32, color);

    match kind {
        SidebarGlyph::Home => {
            painter.line_segment([pos2(c.x - r, c.y), pos2(c.x, c.y - r)], stroke);
            painter.line_segment([pos2(c.x, c.y - r), pos2(c.x + r, c.y)], stroke);
            let base = Rect::from_min_max(
                pos2(c.x - r * 0.7, c.y),
                pos2(c.x + r * 0.7, c.y + r * 0.85),
            );
            painter.rect_stroke(base, CornerRadius::same(1), stroke, StrokeKind::Inside);
        }
        SidebarGlyph::Desktop => {
            let monitor = Rect::from_center_size(pos2(c.x, c.y - 1.0), vec2(r * 2.1, r * 1.45));
            painter.rect_stroke(monitor, CornerRadius::same(2), stroke, StrokeKind::Inside);
            painter.line_segment(
                [pos2(c.x - r * 0.5, c.y + r * 0.95), pos2(c.x + r * 0.5, c.y + r * 0.95)],
                stroke,
            );
        }
        SidebarGlyph::Documents => {
            let doc = Rect::from_center_size(c, vec2(r * 1.5, r * 1.9));
            painter.rect_stroke(doc, CornerRadius::same(2), stroke, StrokeKind::Inside);
            painter.line_segment(
                [pos2(c.x - r * 0.35, c.y - 1.5), pos2(c.x + r * 0.35, c.y - 1.5)],
                stroke,
            );
            painter.line_segment(
                [pos2(c.x - r * 0.35, c.y + 2.0), pos2(c.x + r * 0.25, c.y + 2.0)],
                stroke,
            );
        }
        SidebarGlyph::Downloads => {
            painter.line_segment([pos2(c.x, c.y - r * 0.85), pos2(c.x, c.y + r * 0.55)], stroke);
            painter.line_segment([pos2(c.x - r * 0.5, c.y + r * 0.1), pos2(c.x, c.y + r * 0.65)], stroke);
            painter.line_segment([pos2(c.x + r * 0.5, c.y + r * 0.1), pos2(c.x, c.y + r * 0.65)], stroke);
            painter.line_segment([pos2(c.x - r * 0.75, c.y + r * 0.9), pos2(c.x + r * 0.75, c.y + r * 0.9)], stroke);
        }
        SidebarGlyph::Pictures => {
            let frame = Rect::from_center_size(c, vec2(r * 2.0, r * 1.6));
            painter.rect_stroke(frame, CornerRadius::same(2), stroke, StrokeKind::Inside);
            painter.circle_filled(pos2(c.x - r * 0.4, c.y - r * 0.25), 1.5, color);
            painter.line_segment([pos2(c.x - r * 0.7, c.y + r * 0.55), pos2(c.x + r * 0.1, c.y - r * 0.05)], stroke);
            painter.line_segment([pos2(c.x + r * 0.1, c.y - r * 0.05), pos2(c.x + r * 0.75, c.y + r * 0.55)], stroke);
        }
        SidebarGlyph::Music => {
            painter.circle_filled(pos2(c.x - r * 0.4, c.y + r * 0.5), 2.3, color);
            painter.line_segment([pos2(c.x - r * 0.2, c.y + r * 0.4), pos2(c.x - r * 0.2, c.y - r * 0.75)], stroke);
            painter.line_segment([pos2(c.x - r * 0.2, c.y - r * 0.75), pos2(c.x + r * 0.65, c.y - r * 0.4)], stroke);
        }
        SidebarGlyph::Videos => {
            let tri = vec![
                pos2(c.x - r * 0.45, c.y - r * 0.65),
                pos2(c.x + r * 0.75, c.y),
                pos2(c.x - r * 0.45, c.y + r * 0.65),
            ];
            painter.add(Shape::convex_polygon(tri, color, Stroke::NONE));
        }
        SidebarGlyph::Pin => {
            painter.circle_filled(c, r * 0.55, color);
        }
        SidebarGlyph::Gauge => {
            // Crisp speedometer / gauge arc + needle (FileOS Free Up Space icon!)
            let mut arc_pts = Vec::with_capacity(9);
            for i in 0..=8 {
                let ang = std::f32::consts::PI + (i as f32 / 8.0) * std::f32::consts::PI;
                arc_pts.push(pos2(c.x + ang.cos() * r, c.y + r * 0.35 + ang.sin() * r));
            }
            painter.add(Shape::line(arc_pts, stroke));
            painter.line_segment(
                [pos2(c.x, c.y + r * 0.35), pos2(c.x + r * 0.55, c.y - r * 0.35)],
                stroke,
            );
            painter.circle_filled(pos2(c.x, c.y + r * 0.35), 1.6, color);
        }
        SidebarGlyph::Package => {
            // Crisp isometric 3D package cube icon (FileOS Installed icon!)
            let top = pos2(c.x, c.y - r * 0.95);
            let left_t = pos2(c.x - r * 0.85, c.y - r * 0.42);
            let right_t = pos2(c.x + r * 0.85, c.y - r * 0.42);
            let mid = pos2(c.x, c.y + r * 0.08);
            let left_b = pos2(c.x - r * 0.85, c.y + r * 0.48);
            let right_b = pos2(c.x + r * 0.85, c.y + r * 0.48);
            let bot = pos2(c.x, c.y + r * 0.98);
            let st = Stroke::new(1.35_f32, color);
            painter.add(Shape::closed_line(
                vec![top, right_t, right_b, bot, left_b, left_t],
                st,
            ));
            painter.line_segment([left_t, mid], st);
            painter.line_segment([right_t, mid], st);
            painter.line_segment([mid, bot], st);
        }
        SidebarGlyph::Disk => {
            // Crisp drive / disk utility icon
            let box_r = Rect::from_center_size(c, vec2(r * 2.1, r * 1.45));
            painter.rect_stroke(box_r, CornerRadius::same(3), stroke, StrokeKind::Inside);
            painter.line_segment(
                [
                    pos2(box_r.min.x + 2.0, box_r.max.y - 4.0),
                    pos2(box_r.max.x - 2.0, box_r.max.y - 4.0),
                ],
                Stroke::new(1.1_f32, color),
            );
            painter.circle_filled(pos2(box_r.max.x - 3.5, box_r.max.y - 2.0), 1.3, color);
        }
        SidebarGlyph::Restore => {
            // Crisp counter-clockwise recovery arc + arrow
            let mut pts = Vec::with_capacity(11);
            for i in 0..=10 {
                let ang = -std::f32::consts::FRAC_PI_2 - (i as f32 / 10.0) * std::f32::consts::PI * 1.55;
                pts.push(pos2(c.x + ang.cos() * r * 0.9, c.y + ang.sin() * r * 0.9));
            }
            painter.add(Shape::line(pts, stroke));
            let tip = pos2(c.x - r * 0.1, c.y - r * 0.9);
            painter.line_segment([tip, pos2(tip.x + 3.5, tip.y - 2.2)], stroke);
            painter.line_segment([tip, pos2(tip.x + 3.2, tip.y + 2.6)], stroke);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SidebarGlyph {
    Home,
    Desktop,
    Documents,
    Downloads,
    Pictures,
    Music,
    Videos,
    Pin,
    Gauge,
    Package,
    Disk,
    Restore,
}
