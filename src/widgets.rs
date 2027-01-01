// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Kapie77
//
// Memori - componentes visuais personalizados (botões, chips, toggle etc.).

use egui::{
    pos2, vec2, Color32, CornerRadius, CursorIcon, Frame, Margin, Rect, Response, RichText, Role,
    Sense, Stroke, StrokeKind, TextureHandle, Ui, Vec2, WidgetInfo,
};

use crate::theme;

// ---------------------------------------------------------------------------
// Botões
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Surface,
    Ghost,
    Success,
    Danger,
    DangerGhost,
}

/// Cor de destaque de um subitem da navegação lateral.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavTone {
    Neutral,
    Success,
    Danger,
}

struct ButtonPalette {
    bg: Color32,
    hover: Color32,
    pressed: Color32,
    fg: Color32,
    stroke: Option<Color32>,
}

fn button_palette(kind: ButtonKind) -> ButtonPalette {
    match kind {
        ButtonKind::Primary => ButtonPalette {
            bg: theme::p().accent,
            hover: theme::p().accent_hover,
            pressed: theme::p().accent_pressed,
            fg: theme::WHITE,
            stroke: None,
        },
        ButtonKind::Secondary => ButtonPalette {
            bg: theme::p().surface_2,
            hover: theme::p().surface_3,
            pressed: theme::p().secondary_pressed,
            fg: theme::p().text,
            stroke: Some(theme::p().border),
        },
        ButtonKind::Surface => ButtonPalette {
            bg: theme::p().surface,
            hover: theme::p().surface_2,
            pressed: theme::p().surface_3,
            fg: theme::p().text,
            stroke: Some(theme::p().border),
        },
        ButtonKind::Ghost => ButtonPalette {
            bg: Color32::TRANSPARENT,
            hover: theme::p().surface_3,
            pressed: theme::p().secondary_pressed,
            fg: theme::p().text_soft,
            stroke: None,
        },
        ButtonKind::Success => ButtonPalette {
            bg: theme::p().success,
            hover: theme::p().success_bright,
            pressed: theme::p().success_pressed,
            fg: theme::p().success_fg,
            stroke: None,
        },
        ButtonKind::Danger => ButtonPalette {
            bg: theme::p().danger_solid,
            hover: theme::p().danger_bright,
            pressed: theme::p().danger_pressed,
            fg: theme::WHITE,
            stroke: None,
        },
        ButtonKind::DangerGhost => ButtonPalette {
            bg: Color32::TRANSPARENT,
            hover: theme::alpha(theme::p().danger, 34),
            pressed: theme::alpha(theme::p().danger, 54),
            fg: theme::p().danger,
            stroke: None,
        },
    }
}

fn button_core(
    ui: &mut Ui,
    label: &str,
    icon: Option<&TextureHandle>,
    kind: ButtonKind,
    height: f32,
    font_size: f32,
    full_width: bool,
    min_width: f32,
    enabled: bool,
) -> Response {
    button_core_padded(
        ui, label, icon, kind, height, font_size, full_width, min_width, enabled, None,
    )
}

fn button_core_padded(
    ui: &mut Ui,
    label: &str,
    icon: Option<&TextureHandle>,
    kind: ButtonKind,
    height: f32,
    font_size: f32,
    full_width: bool,
    min_width: f32,
    enabled: bool,
    pad_x_override: Option<f32>,
) -> Response {
    let heavy = matches!(
        kind,
        ButtonKind::Primary | ButtonKind::Success | ButtonKind::Danger
    );
    let font = if heavy {
        theme::semibold(font_size)
    } else {
        theme::medium(font_size)
    };

    let palette = button_palette(kind);
    let measured = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), palette.fg);
    let text_w = measured.size().x;
    let icon_size = (font_size * 1.15).clamp(14.0, 18.0);
    let icon_gap = if icon.is_some() { 7.0 } else { 0.0 };
    let content_w = text_w
        + if icon.is_some() {
            icon_size + icon_gap
        } else {
            0.0
        };

    let pad_x = pad_x_override.unwrap_or_else(|| (height * 0.44).max(12.0));
    let width = if full_width {
        ui.available_width().max(min_width)
    } else {
        (content_w + pad_x * 2.0).max(min_width)
    };

    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), sense);

    let hover_t = if enabled {
        ui.ctx()
            .animate_bool_with_time(response.id.with("hover"), response.hovered(), 0.12)
    } else {
        0.0
    };
    let pressed = enabled && response.is_pointer_button_down_on();

    let mut bg = theme::blend(palette.bg, palette.hover, hover_t);
    if pressed {
        bg = palette.pressed;
    }
    let fg = if enabled {
        palette.fg
    } else {
        theme::p().faint
    };
    let radius = theme::rounded((height * 0.3).clamp(6.0, 13.0) as u8);

    let painter = ui.painter().clone();
    if bg.a() > 0 {
        painter.rect_filled(rect, radius, bg);
    }
    if let Some(stroke) = palette.stroke {
        if enabled {
            painter.rect_stroke(rect, radius, Stroke::new(1.0, stroke), StrokeKind::Inside);
        }
    }
    if kind == ButtonKind::Secondary && enabled {
        // realce sutil na borda superior
        let highlight = theme::alpha(theme::WHITE, (10.0 + 14.0 * hover_t) as u8);
        painter.line_segment(
            [
                pos2(rect.left() + radius.nw as f32, rect.top() + 1.0),
                pos2(rect.right() - radius.nw as f32, rect.top() + 1.0),
            ],
            Stroke::new(1.0, highlight),
        );
    }

    let galley = painter.layout_no_wrap(label.to_string(), font, fg);
    let start_x = rect.center().x - content_w / 2.0;
    if let Some(texture) = icon {
        let icon_rect = Rect::from_min_size(
            pos2(start_x, rect.center().y - icon_size / 2.0),
            Vec2::splat(icon_size),
        );
        painter.image(
            texture.id(),
            icon_rect,
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    }
    let text_pos = pos2(
        start_x
            + if icon.is_some() {
                icon_size + icon_gap
            } else {
                0.0
            },
        rect.center().y - galley.size().y / 2.0,
    );
    painter.galley(text_pos, galley, fg);

    let mut response = response;
    if enabled {
        response = response.on_hover_cursor(CursorIcon::PointingHand);
    }
    let owned = label.to_string();
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, owned.clone()));
    response
}

pub fn button_sized(
    ui: &mut Ui,
    label: &str,
    kind: ButtonKind,
    height: f32,
    font_size: f32,
) -> Response {
    button_core(ui, label, None, kind, height, font_size, false, 0.0, true)
}

pub fn button_icon_sized(
    ui: &mut Ui,
    icon: Option<&TextureHandle>,
    label: &str,
    kind: ButtonKind,
    height: f32,
    font_size: f32,
) -> Response {
    button_core(ui, label, icon, kind, height, font_size, false, 0.0, true)
}

/// Botão com menos espaço lateral, usado nos controles compactos de backup.
pub fn button_compact(
    ui: &mut Ui,
    label: &str,
    kind: ButtonKind,
    height: f32,
    font_size: f32,
) -> Response {
    button_core_padded(
        ui,
        label,
        None,
        kind,
        height,
        font_size,
        false,
        0.0,
        true,
        Some(10.0),
    )
}

pub fn button_disabled(ui: &mut Ui, label: &str, height: f32, font_size: f32) -> Response {
    button_core(
        ui,
        label,
        None,
        ButtonKind::Secondary,
        height,
        font_size,
        false,
        0.0,
        false,
    )
}

pub fn button_full(ui: &mut Ui, label: &str, kind: ButtonKind, height: f32) -> Response {
    button_core(ui, label, None, kind, height, 14.0, true, 0.0, true)
}

pub fn icon_button(ui: &mut Ui, glyph: &str, kind: ButtonKind, size: f32) -> Response {
    button_core(ui, glyph, None, kind, size, size * 0.46, false, size, true)
}

/// Botão quadrado de ícone com estado habilitado explícito.
pub fn icon_button_enabled(
    ui: &mut Ui,
    glyph: &str,
    kind: ButtonKind,
    size: f32,
    enabled: bool,
) -> Response {
    button_core(
        ui,
        glyph,
        None,
        kind,
        size,
        size * 0.52,
        false,
        size,
        enabled,
    )
}

/// Botão de ações com três pontos verticais desenhados diretamente, evitando
/// glifos de fonte que ficam desalinhados ou cortados.
pub fn three_dots_button(ui: &mut Ui, kind: ButtonKind, size: f32) -> Response {
    let palette = button_palette(kind);
    let (rect, response) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    let hover_t =
        ui.ctx()
            .animate_bool_with_time(response.id.with("hover"), response.hovered(), 0.12);
    let pressed = response.is_pointer_button_down_on();

    let mut bg = theme::blend(palette.bg, palette.hover, hover_t);
    if pressed {
        bg = palette.pressed;
    }
    let radius = theme::rounded((size * 0.3).clamp(6.0, 13.0) as u8);
    let painter = ui.painter().clone();
    if bg.a() > 0 {
        painter.rect_filled(rect, radius, bg);
    }
    if let Some(stroke) = palette.stroke {
        painter.rect_stroke(rect, radius, Stroke::new(1.0, stroke), StrokeKind::Inside);
    }
    if kind == ButtonKind::Secondary {
        let highlight = theme::alpha(theme::WHITE, (10.0 + 14.0 * hover_t) as u8);
        painter.line_segment(
            [
                pos2(rect.left() + radius.nw as f32, rect.top() + 1.0),
                pos2(rect.right() - radius.nw as f32, rect.top() + 1.0),
            ],
            Stroke::new(1.0, highlight),
        );
    }

    let dot_radius = (size * 0.048).clamp(1.5, 2.0);
    let spacing = dot_radius * 3.4;
    let color = palette.fg;
    for offset in [-spacing, 0.0, spacing] {
        painter.circle_filled(
            pos2(rect.center().x, rect.center().y + offset),
            dot_radius,
            color,
        );
    }

    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, "More actions".to_string()));
    response
}

/// Label selecionável que mantém a seleção de texto ativa mesmo quando o
/// widget sai da área visível (por exemplo, ao rolar a página). O `Label` do
/// egui só registra a seleção quando o retângulo está visível, o que faz a
/// seleção ser descartada ao rolar; aqui registramos sempre.
pub fn selectable_label(ui: &mut Ui, label: egui::Label) -> Response {
    let (galley_pos, galley, mut response) = label.layout_in_ui(ui);
    response.widget_info(|| WidgetInfo::labeled(Role::Label, ui.is_enabled(), galley.text()));

    if ui.is_rect_visible(response.rect) && galley.elided {
        let job = egui::text::LayoutJob {
            sections: galley.job.sections.clone(),
            text: galley.job.text.clone(),
            ..egui::text::LayoutJob::default()
        };
        response = response.on_hover_text(job);
    }

    let response_color = ui.style().visuals.text_color();
    let underline = if response.has_focus() || response.highlighted() {
        Stroke::new(1.0, response_color)
    } else {
        Stroke::NONE
    };

    if ui.style().interaction.selectable_labels {
        egui::text_selection::LabelSelectionState::label_text_selection(
            ui,
            &response,
            galley_pos,
            galley,
            response_color,
            underline,
        );
    } else if ui.is_rect_visible(response.rect) {
        ui.painter().add(
            egui::epaint::TextShape::new(galley_pos, galley, response_color)
                .with_underline(underline),
        );
    }
    response
}

// ---------------------------------------------------------------------------
// Navegação lateral
// ---------------------------------------------------------------------------

/// Caixa de grupo da navegação lateral: agrupa o cabeçalho da seção e seus
/// subitens dentro de um único cartão.
pub fn nav_group<R>(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> R {
    let palette = theme::p();
    Frame::new()
        .fill(palette.nav_bg)
        .corner_radius(theme::rounded(11))
        .inner_margin(Margin::symmetric(6, 5))
        .stroke(Stroke::new(1.0, palette.border))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 2.0;
            add_contents(ui)
        })
        .inner
}

/// Cabeçalho de grupo da navegação lateral, com seta de expandir/recolher
/// à esquerda (no lugar onde ficavam os ícones).
pub fn nav_section(ui: &mut Ui, label: &str, expanded: bool, active: bool) -> Response {
    let height = 30.0;
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    let hover_t =
        ui.ctx()
            .animate_bool_with_time(response.id.with("hover"), response.hovered(), 0.12);
    let painter = ui.painter().clone();
    let palette = theme::p();
    let radius = theme::rounded(9);
    let fill = if active && !expanded {
        theme::blend(palette.nav_active_bg, palette.nav_hover, hover_t)
    } else {
        theme::blend(palette.nav_bg, palette.nav_hover, hover_t)
    };
    painter.rect_filled(rect, radius, fill);

    let fg = if active {
        palette.text
    } else {
        palette.text_soft
    };
    let arrow_fg = if active { palette.text } else { palette.muted };
    let center = pos2(rect.left() + 18.0, rect.center().y);
    let chevron = Stroke::new(1.8, arrow_fg);
    if expanded {
        painter.line_segment(
            [
                pos2(center.x - 4.0, center.y - 2.0),
                pos2(center.x, center.y + 2.0),
            ],
            chevron,
        );
        painter.line_segment(
            [
                pos2(center.x, center.y + 2.0),
                pos2(center.x + 4.0, center.y - 2.0),
            ],
            chevron,
        );
    } else {
        painter.line_segment(
            [
                pos2(center.x - 2.0, center.y - 4.0),
                pos2(center.x + 2.0, center.y),
            ],
            chevron,
        );
        painter.line_segment(
            [
                pos2(center.x + 2.0, center.y),
                pos2(center.x - 2.0, center.y + 4.0),
            ],
            chevron,
        );
    }

    let text = painter.layout_no_wrap(label.to_string(), theme::semibold(12.0), fg);
    painter.galley(
        pos2(rect.left() + 34.0, rect.center().y - text.size().y / 2.0),
        text,
        fg,
    );

    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let owned = label.to_string();
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, owned.clone()));
    response
}

/// Subitem de navegação (levemente recuado em relação ao grupo).
pub fn nav_sub_item(
    ui: &mut Ui,
    label: &str,
    count: Option<usize>,
    selected: bool,
    tone: NavTone,
) -> Response {
    nav_item_indented(ui, label, count, selected, tone, 22.0)
}

fn nav_item_indented(
    ui: &mut Ui,
    label: &str,
    count: Option<usize>,
    selected: bool,
    tone: NavTone,
    indent: f32,
) -> Response {
    let height = 30.0;
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    let hover_t =
        ui.ctx()
            .animate_bool_with_time(response.id.with("hover"), response.hovered(), 0.12);

    let painter = ui.painter().clone();
    let palette = theme::p();
    let radius = theme::rounded(9);
    let fill = if selected {
        theme::blend(palette.selected_bg, palette.nav_hover, hover_t * 0.45)
    } else {
        theme::blend(palette.nav_bg, palette.nav_hover, hover_t)
    };
    painter.rect_filled(rect, radius, fill);

    let tone_color = match tone {
        NavTone::Neutral => None,
        NavTone::Success => Some(palette.success),
        NavTone::Danger => Some(palette.danger_bright),
    };
    let fg = if selected {
        palette.selected_fg
    } else if let Some(color) = tone_color {
        color
    } else {
        palette.text_soft
    };

    let font = if selected {
        theme::semibold(13.5)
    } else {
        theme::medium(13.5)
    };
    let text = painter.layout_no_wrap(label.to_string(), font, fg);
    painter.galley(
        pos2(
            rect.left() + 12.0 + indent,
            rect.center().y - text.size().y / 2.0,
        ),
        text,
        fg,
    );

    if let Some(n) = count {
        let badge_fg = if selected {
            palette.selected_badge_fg
        } else if let Some(color) = tone_color {
            color
        } else {
            palette.muted
        };
        let badge_bg = if selected {
            palette.selected_badge_bg
        } else if let Some(color) = tone_color {
            theme::alpha(color, 36)
        } else {
            palette.surface_3
        };
        let count_text = n.to_string();
        let measured = painter.layout_no_wrap(count_text.clone(), theme::semibold(11.5), badge_fg);
        let badge_w = (measured.size().x + 14.0).max(24.0);
        let badge_h = 20.0;
        let badge = Rect::from_min_size(
            pos2(
                rect.right() - 12.0 - badge_w,
                rect.center().y - badge_h / 2.0,
            ),
            vec2(badge_w, badge_h),
        );
        painter.rect_filled(badge, theme::rounded(10), badge_bg);
        let g = painter.layout_no_wrap(count_text, theme::semibold(11.5), badge_fg);
        painter.galley(
            pos2(
                badge.center().x - g.size().x / 2.0,
                badge.center().y - g.size().y / 2.0,
            ),
            g,
            badge_fg,
        );
    }

    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let owned = label.to_string();
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, owned.clone()));
    response
}

// ---------------------------------------------------------------------------
// Chips, pills e barra de progresso
// ---------------------------------------------------------------------------

pub fn pill(ui: &mut Ui, text: &str, bg: Color32, fg: Color32) -> Response {
    let font = theme::semibold(11.5);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, fg);
    let size = galley.size() + vec2(20.0, 10.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    let radius = CornerRadius::same(((size.y * 0.5) as u8).min(60));
    ui.painter().rect_filled(rect, radius, bg);
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, fg);
    response
}

pub fn chip(
    ui: &mut Ui,
    text: &str,
    fg: Color32,
    bg: Color32,
    stroke: Option<Color32>,
) -> Response {
    chip_core(ui, text, fg, bg, stroke, false, theme::p().surface_3)
}

/// Chip de categoria com texto em negrito (ex.: `JOGO GRÁTIS`, `LEMBRETE`).
pub fn category_chip(
    ui: &mut Ui,
    text: &str,
    fg: Color32,
    bg: Color32,
    stroke: Option<Color32>,
) -> Response {
    let font = theme::bold(11.5);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, fg);
    let size = galley.size() + vec2(18.0, 12.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    let radius = CornerRadius::same(((size.y * 0.32) as u8).min(10));
    let painter = ui.painter().clone();
    painter.rect_filled(rect, radius, bg);
    if let Some(stroke_color) = stroke {
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(1.0, stroke_color),
            StrokeKind::Inside,
        );
    }
    painter.galley(rect.center() - galley.size() / 2.0, galley, fg);
    response
}

/// Chip com um ícone opcional à esquerda. Sem ícone, usa o glifo de reserva
/// (por exemplo, um emoji) antes do texto.
pub fn chip_icon(
    ui: &mut Ui,
    icon: Option<&TextureHandle>,
    fallback_glyph: &str,
    text: &str,
    fg: Color32,
    bg: Color32,
    stroke: Option<Color32>,
) -> Response {
    let Some(texture) = icon else {
        return chip(ui, &format!("{fallback_glyph}  {text}"), fg, bg, stroke);
    };
    let font = theme::medium(12.0);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, fg);
    let icon_size = 15.0;
    let gap = 6.0;
    let pad_left = 8.0;
    let pad_right = 10.0;
    let size = vec2(
        pad_left + icon_size + gap + galley.size().x + pad_right,
        galley.size().y.max(icon_size) + 12.0,
    );
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter().clone();
    let radius = CornerRadius::same(((size.y * 0.32) as u8).min(10));
    painter.rect_filled(rect, radius, bg);
    if let Some(stroke_color) = stroke {
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(1.0, stroke_color),
            StrokeKind::Inside,
        );
    }
    let icon_rect = Rect::from_min_size(
        pos2(rect.left() + pad_left, rect.center().y - icon_size / 2.0),
        Vec2::splat(icon_size),
    );
    painter.image(
        texture.id(),
        icon_rect,
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
        Color32::WHITE,
    );
    let text_pos = pos2(
        icon_rect.right() + gap,
        rect.center().y - galley.size().y / 2.0,
    );
    painter.galley(text_pos, galley, fg);
    response
}

pub fn chip_link(ui: &mut Ui, text: &str, fg: Color32, bg: Color32, hover_bg: Color32) -> Response {
    chip_core(ui, text, fg, bg, Some(theme::alpha(fg, 70)), true, hover_bg)
}

/// Chip clicável de contagem com seta desenhada (para cima quando expandido e
/// para baixo quando recolhido), sem depender de glifos de fonte.
pub fn chip_link_expand(
    ui: &mut Ui,
    text: &str,
    expanded: bool,
    fg: Color32,
    bg: Color32,
    hover_bg: Color32,
) -> Response {
    let font = theme::medium(12.0);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, fg);
    let text_size = galley.size();
    let gap = 7.0;
    let chevron_w = 8.0;
    let size = vec2(text_size.x + gap + chevron_w + 18.0, text_size.y + 12.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let t = ui
        .ctx()
        .animate_bool_with_time(response.id.with("hover"), response.hovered(), 0.12);
    let painter = ui.painter().clone();
    let radius = CornerRadius::same(((size.y * 0.32) as u8).min(10));
    painter.rect_filled(rect, radius, theme::blend(bg, hover_bg, t));
    painter.rect_stroke(
        rect,
        radius,
        Stroke::new(1.0, theme::alpha(fg, 70)),
        StrokeKind::Inside,
    );
    let content_w = text_size.x + gap + chevron_w;
    let start_x = rect.center().x - content_w / 2.0;
    painter.galley(
        pos2(start_x, rect.center().y - text_size.y / 2.0),
        galley,
        fg,
    );
    let cx = start_x + text_size.x + gap + chevron_w / 2.0;
    let cy = rect.center().y;
    let chevron = Stroke::new(1.8, fg);
    if expanded {
        painter.line_segment([pos2(cx - 3.5, cy + 1.8), pos2(cx, cy - 1.8)], chevron);
        painter.line_segment([pos2(cx, cy - 1.8), pos2(cx + 3.5, cy + 1.8)], chevron);
    } else {
        painter.line_segment([pos2(cx - 3.5, cy - 1.8), pos2(cx, cy + 1.8)], chevron);
        painter.line_segment([pos2(cx, cy + 1.8), pos2(cx + 3.5, cy - 1.8)], chevron);
    }
    let owned = text.to_string();
    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, owned.clone()));
    response
}

/// Chip clicável com estado selecionado (abas, filtros e lojas).
/// O selecionado usa preto (tema escuro) ou cinza (tema claro), sem azul.
pub fn selectable_chip(ui: &mut Ui, text: &str, selected: bool) -> Response {
    if selected {
        chip_core_with_font(
            ui,
            text,
            theme::p().chip_selected_fg,
            theme::p().chip_selected_bg,
            None,
            true,
            theme::p().chip_selected_hover,
            theme::semibold(12.0),
        )
    } else {
        chip_core_with_font(
            ui,
            text,
            theme::p().text_soft,
            theme::p().surface_2,
            None,
            true,
            theme::p().surface_3,
            theme::medium(12.0),
        )
    }
}

fn chip_core(
    ui: &mut Ui,
    text: &str,
    fg: Color32,
    bg: Color32,
    stroke: Option<Color32>,
    clickable: bool,
    hover_bg: Color32,
) -> Response {
    chip_core_with_font(
        ui,
        text,
        fg,
        bg,
        stroke,
        clickable,
        hover_bg,
        theme::medium(12.0),
    )
}

#[allow(clippy::too_many_arguments)]
fn chip_core_with_font(
    ui: &mut Ui,
    text: &str,
    fg: Color32,
    bg: Color32,
    stroke: Option<Color32>,
    clickable: bool,
    hover_bg: Color32,
    font: egui::FontId,
) -> Response {
    let max_text_w = (ui.available_width() - 18.0).max(40.0);
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_string(), font.clone(), fg);
    let galley = if galley.size().x > max_text_w {
        ui.painter().layout(text.to_string(), font, fg, max_text_w)
    } else {
        galley
    };
    let size = galley.size() + vec2(18.0, 12.0);
    let sense = if clickable {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    let t = if clickable {
        ui.ctx()
            .animate_bool_with_time(response.id.with("hover"), response.hovered(), 0.12)
    } else {
        0.0
    };
    let painter = ui.painter().clone();
    let radius = CornerRadius::same(((size.y * 0.32) as u8).min(10));
    let fill = if clickable {
        theme::blend(bg, hover_bg, t)
    } else {
        bg
    };
    painter.rect_filled(rect, radius, fill);
    if let Some(stroke_color) = stroke {
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(1.0, stroke_color),
            StrokeKind::Inside,
        );
    }
    painter.galley(rect.center() - galley.size() / 2.0, galley, fg);
    if clickable {
        let owned = text.to_string();
        let response = response.on_hover_cursor(CursorIcon::PointingHand);
        response.widget_info(|| WidgetInfo::labeled(Role::Link, true, owned.clone()));
        response
    } else {
        response
    }
}

/// Controle deslizante de porcentagem (0 a 100), com arraste, toque e teclado.
pub fn slider_percent(ui: &mut Ui, value: &mut u32) -> Response {
    let height = 26.0;
    let width = ui.available_width().max(80.0);
    let (rect, mut response) = ui.allocate_exact_size(vec2(width, height), Sense::click_and_drag());
    let pad = 9.0;
    let track_left = rect.left() + pad;
    let track_w = (rect.width() - pad * 2.0).max(1.0);

    if response.is_pointer_button_down_on() {
        if let Some(pos) = ui.ctx().pointer_interact_pos() {
            let fraction = ((pos.x - track_left) / track_w).clamp(0.0, 1.0);
            let next = (fraction * 100.0).round() as u32;
            if next != *value {
                *value = next;
                response.mark_changed();
            }
        }
    }
    if response.has_focus() {
        let step = if ui.input(|i| i.modifiers.shift) {
            10
        } else {
            1
        };
        let decrease = ui
            .input(|i| i.key_pressed(egui::Key::ArrowLeft) || i.key_pressed(egui::Key::ArrowDown));
        let increase =
            ui.input(|i| i.key_pressed(egui::Key::ArrowRight) || i.key_pressed(egui::Key::ArrowUp));
        if decrease {
            let next = value.saturating_sub(step);
            if next != *value {
                *value = next;
                response.mark_changed();
            }
        }
        if increase {
            let next = (*value + step).min(100);
            if next != *value {
                *value = next;
                response.mark_changed();
            }
        }
    }

    *value = (*value).min(100);
    let fraction = *value as f32 / 100.0;
    let painter = ui.painter().clone();
    let palette = theme::p();
    let track_h = 6.0;
    let track_rect = Rect::from_min_size(
        pos2(track_left, rect.center().y - track_h / 2.0),
        vec2(track_w, track_h),
    );
    let track_radius = CornerRadius::same(((track_h * 0.5) as u8).max(2));
    painter.rect_filled(track_rect, track_radius, palette.progress_track);
    if fraction > 0.0 {
        let fill_w = (track_rect.width() * fraction)
            .max(track_h * 0.5)
            .min(track_rect.width());
        let fill_rect = Rect::from_min_size(track_rect.min, vec2(fill_w, track_h));
        painter.rect_filled(fill_rect, track_radius, palette.accent);
    }
    let thumb_x = track_rect.left() + track_rect.width() * fraction;
    let hover_t = ui.ctx().animate_bool_with_time(
        response.id.with("hover"),
        response.hovered() || response.dragged(),
        0.12,
    );
    painter.circle_filled(pos2(thumb_x, rect.center().y), 8.2, palette.surface);
    painter.circle_filled(
        pos2(thumb_x, rect.center().y),
        6.0 + hover_t * 0.8,
        palette.accent_hover,
    );

    let response = response.on_hover_cursor(CursorIcon::PointingHand);
    let accessible_value = (*value) as f64;
    response.widget_info(|| WidgetInfo::slider(true, accessible_value, "%"));
    response
}

pub fn progress_bar(ui: &mut Ui, fraction: f32, color: Color32, height: f32) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let radius = CornerRadius::same(((height * 0.5) as u8).max(2));
    let painter = ui.painter();
    painter.rect_filled(rect, radius, theme::p().progress_track);
    let f = fraction.clamp(0.0, 1.0);
    if f > 0.0 {
        let fill_w = (rect.width() * f).max(height).min(rect.width());
        let fill = Rect::from_min_size(rect.min, vec2(fill_w, height));
        painter.rect_filled(fill, radius, color);
    }
}

// ---------------------------------------------------------------------------
// Controles de formulário
// ---------------------------------------------------------------------------

pub fn toggle(ui: &mut Ui, on: &mut bool, label: &str) -> Response {
    toggle_enabled(ui, on, true, label)
}

/// Toggle com estado habilitado/desabilitado explícito.
pub fn toggle_enabled(ui: &mut Ui, on: &mut bool, enabled: bool, label: &str) -> Response {
    let size = vec2(46.0, 26.0);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, mut response) = ui.allocate_exact_size(size, sense);
    if enabled && response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let active = *on && enabled;
    let t = ui
        .ctx()
        .animate_bool_with_time(response.id.with("t"), active, 0.14);
    let palette = theme::p();
    let track_off = if enabled {
        palette.toggle_track
    } else {
        theme::alpha(palette.toggle_track, 110)
    };
    let track_on = if enabled {
        palette.accent
    } else {
        theme::alpha(palette.accent, 80)
    };
    let track = theme::blend(track_off, track_on, t);
    let painter = ui.painter().clone();
    painter.rect_filled(rect, CornerRadius::same(13), track);
    let pad = 3.0;
    let r = rect.height() / 2.0 - pad;
    let x = rect.left() + pad + r + (rect.width() - 2.0 * pad - 2.0 * r) * t;
    let thumb = if enabled {
        theme::WHITE
    } else {
        theme::alpha(theme::WHITE, 150)
    };
    painter.circle_filled(pos2(x, rect.center().y), r, thumb);
    if enabled {
        response = response.on_hover_cursor(CursorIcon::PointingHand);
    }
    let owned = label.to_string();
    response.widget_info(|| WidgetInfo::labeled(Role::CheckBox, enabled, owned.clone()));
    response
}

pub fn input_frame() -> Frame {
    Frame::new()
        .fill(theme::p().input)
        .corner_radius(theme::rounded(10))
        .inner_margin(Margin::symmetric(12, 10))
        .stroke(Stroke::new(1.0, theme::p().border))
}

pub fn text_input(ui: &mut Ui, value: &mut String, hint: &str) -> Response {
    let id = crate::ime::next_id(ui);
    let pending = crate::ime::before(ui, id, value, crate::ime::FieldKind::Text);
    let mut output = egui::TextEdit::singleline(value)
        .id(id)
        .hint_text(RichText::new(hint).color(theme::p().faint))
        .font(theme::regular(14.0))
        .text_color(theme::p().text)
        .desired_width(f32::INFINITY)
        .frame(input_frame())
        .show(ui);
    crate::ime::after(
        ui,
        id,
        value,
        crate::ime::FieldKind::Text,
        &mut output,
        pending,
    );
    output.response.response
}

/// Campo de texto para credenciais (exibe os caracteres mascarados).
pub fn secret_input(ui: &mut Ui, value: &mut String, hint: &str) -> Response {
    let id = crate::ime::next_id(ui);
    let pending = crate::ime::before(ui, id, value, crate::ime::FieldKind::Password);
    let mut output = egui::TextEdit::singleline(value)
        .id(id)
        .hint_text(RichText::new(hint).color(theme::p().faint))
        .font(theme::regular(13.5))
        .text_color(theme::p().text)
        .password(true)
        .desired_width(f32::INFINITY)
        .frame(input_frame())
        .show(ui);
    crate::ime::after(
        ui,
        id,
        value,
        crate::ime::FieldKind::Password,
        &mut output,
        pending,
    );
    output.response.response
}

pub fn text_area(ui: &mut Ui, value: &mut String, hint: &str, rows: usize) -> Response {
    let id = crate::ime::next_id(ui);
    let pending = crate::ime::before(ui, id, value, crate::ime::FieldKind::Multiline);
    let mut output = egui::TextEdit::multiline(value)
        .id(id)
        .hint_text(RichText::new(hint).color(theme::p().faint))
        .font(theme::regular(14.0))
        .text_color(theme::p().text)
        .desired_rows(rows)
        .desired_width(f32::INFINITY)
        .frame(input_frame())
        .show(ui);
    crate::ime::after(
        ui,
        id,
        value,
        crate::ime::FieldKind::Multiline,
        &mut output,
        pending,
    );
    output.response.response
}

/// Campo numérico somente de digitação, dentro de uma moldura estilizada.
///
/// Não aceita arraste nem setas: apenas dígitos. O valor é aplicado quando o
/// número digitado está dentro do intervalo e normalizado (com ajuste para o
/// limite mais próximo) ao perder o foco ou pressionar Enter.
pub fn number_input(
    ui: &mut Ui,
    value: &mut u32,
    width: f32,
    range: std::ops::RangeInclusive<u32>,
) -> Response {
    let min = *range.start();
    let max = *range.end();
    let max_digits = max.to_string().len();
    Frame::new()
        .fill(theme::p().input)
        .corner_radius(theme::rounded(10))
        .inner_margin(Margin::symmetric(8, 6))
        .stroke(Stroke::new(1.0, theme::p().border))
        .show(ui, |ui| {
            ui.scope(|ui| {
                let id = ui.next_auto_id();
                ui.skip_ahead_auto_ids(1);
                let was_focused = ui.memory(|memory| memory.has_focus(id));
                let mut text = if was_focused {
                    ui.data_mut(|data| data.get_temp::<String>(id))
                        .unwrap_or_else(|| value.to_string())
                } else {
                    value.to_string()
                };

                let visuals = ui.visuals_mut();
                visuals.selection.bg_fill = theme::alpha(theme::p().accent, 96);
                visuals.selection.stroke = Stroke::new(1.0, theme::p().accent_hover);
                ui.spacing_mut().interact_size.y = 26.0;

                let pending = crate::ime::before(ui, id, &mut text, crate::ime::FieldKind::Number);
                let mut output = egui::TextEdit::singleline(&mut text)
                    .id(id)
                    .font(theme::regular(13.5))
                    .text_color(theme::p().text)
                    .frame(Frame::NONE)
                    .margin(Margin::symmetric(3, 4))
                    .desired_width(width)
                    .char_limit(max_digits)
                    .align(egui::Align2::CENTER_CENTER)
                    .show(ui);
                if pending.changed {
                    output.response.response.mark_changed();
                }
                let mut response = output.response.response.clone();

                if response.changed() {
                    let filtered: String = text.chars().filter(|c| c.is_ascii_digit()).collect();
                    if filtered != text {
                        text = filtered;
                    }
                    if let Ok(parsed) = text.parse::<u32>() {
                        if parsed >= min && parsed <= max && parsed != *value {
                            *value = parsed;
                            response.mark_changed();
                        }
                    }
                }

                if response.lost_focus() {
                    let parsed = text.parse::<u32>().unwrap_or(*value);
                    let clamped = parsed.clamp(min, max);
                    if clamped != *value {
                        *value = clamped;
                        response.mark_changed();
                    }
                    text = clamped.to_string();
                } else if !response.has_focus() {
                    text = value.to_string();
                }

                crate::ime::after(
                    ui,
                    id,
                    &text,
                    crate::ime::FieldKind::Number,
                    &mut output,
                    pending,
                );
                ui.data_mut(|data| data.insert_temp(id, text));
                response
            })
            .inner
        })
        .inner
}

/// Campo de horário (hora/minuto) com preenchimento de dois dígitos quando
/// necessário (ex.: `09:00`).
pub fn time_input(
    ui: &mut Ui,
    value: &mut u32,
    width: f32,
    range: std::ops::RangeInclusive<u32>,
    pad: bool,
) -> Response {
    Frame::new()
        .fill(theme::p().input)
        .corner_radius(theme::rounded(10))
        .inner_margin(Margin::symmetric(8, 6))
        .stroke(Stroke::new(1.0, theme::p().border))
        .show(ui, |ui| {
            ui.scope(|ui| {
                let visuals = ui.visuals_mut();
                visuals.extreme_bg_color = Color32::TRANSPARENT;
                visuals.text_edit_bg_color = Some(Color32::TRANSPARENT);
                visuals.selection.bg_fill = theme::alpha(theme::p().accent, 96);
                visuals.selection.stroke = Stroke::new(1.0, theme::p().accent_hover);
                for widget in [
                    &mut visuals.widgets.inactive,
                    &mut visuals.widgets.hovered,
                    &mut visuals.widgets.active,
                    &mut visuals.widgets.open,
                ] {
                    widget.bg_fill = Color32::TRANSPARENT;
                    widget.weak_bg_fill = Color32::TRANSPARENT;
                    widget.bg_stroke = Stroke::NONE;
                    widget.expansion = 0.0;
                }
                ui.spacing_mut().interact_size.y = 26.0;
                ui.spacing_mut().button_padding = vec2(4.0, 0.0);
                #[cfg(target_os = "android")]
                {
                    time_number_field(ui, value, width, range, pad)
                }
                #[cfg(not(target_os = "android"))]
                {
                    ui.add_sized(
                        [width, 26.0],
                        egui::DragValue::new(value)
                            .range(range)
                            .speed(1.0)
                            .custom_formatter(move |n, _| {
                                let value = n.round().max(0.0) as u32;
                                if pad {
                                    format!("{value:02}")
                                } else {
                                    value.to_string()
                                }
                            }),
                    )
                }
            })
            .inner
        })
        .inner
}

/// Campo numérico do horário usando o teclado virtual do Android.
#[cfg(target_os = "android")]
fn time_number_field(
    ui: &mut Ui,
    value: &mut u32,
    width: f32,
    range: std::ops::RangeInclusive<u32>,
    pad: bool,
) -> Response {
    let min = *range.start();
    let max = *range.end();
    let max_digits = max.to_string().len();
    let display = |value: u32| {
        if pad {
            format!("{value:02}")
        } else {
            value.to_string()
        }
    };
    let id = ui.next_auto_id();
    ui.skip_ahead_auto_ids(1);
    let was_focused = ui.memory(|memory| memory.has_focus(id));
    let mut text = if was_focused {
        ui.data_mut(|data| data.get_temp::<String>(id))
            .unwrap_or_else(|| display(*value))
    } else {
        display(*value)
    };

    let visuals = ui.visuals_mut();
    visuals.selection.bg_fill = theme::alpha(theme::p().accent, 96);
    visuals.selection.stroke = Stroke::new(1.0, theme::p().accent_hover);

    let pending = crate::ime::before(ui, id, &mut text, crate::ime::FieldKind::Number);
    let mut output = egui::TextEdit::singleline(&mut text)
        .id(id)
        .font(theme::regular(13.5))
        .text_color(theme::p().text)
        .frame(Frame::NONE)
        .margin(Margin::symmetric(3, 4))
        .desired_width(width)
        .char_limit(max_digits)
        .align(egui::Align2::CENTER_CENTER)
        .show(ui);
    if pending.changed {
        output.response.response.mark_changed();
    }
    let mut response = output.response.response.clone();

    if response.changed() {
        let filtered: String = text.chars().filter(|c| c.is_ascii_digit()).collect();
        if filtered != text {
            text = filtered;
        }
        if let Ok(parsed) = text.parse::<u32>() {
            if parsed >= min && parsed <= max && parsed != *value {
                *value = parsed;
                response.mark_changed();
            }
        }
    }

    if response.lost_focus() {
        let parsed = text.parse::<u32>().unwrap_or(*value);
        let clamped = parsed.clamp(min, max);
        if clamped != *value {
            *value = clamped;
            response.mark_changed();
        }
        text = display(clamped);
    } else if !response.has_focus() {
        text = display(*value);
    }

    crate::ime::after(
        ui,
        id,
        &text,
        crate::ime::FieldKind::Number,
        &mut output,
        pending,
    );
    ui.data_mut(|data| data.insert_temp(id, text));
    response
}

/// Controle segmentado (ex.: Dias | Semanas | Meses | Anos).
pub fn segmented<T: Copy + PartialEq>(
    ui: &mut Ui,
    options: &[(T, &'static str)],
    selected: &mut T,
) -> bool {
    let height = 38.0;
    let font_selected = theme::semibold(13.0);
    let font_unselected = theme::medium(13.0);

    let mut widths = Vec::with_capacity(options.len());
    for (_, label) in options {
        let g = ui.painter().layout_no_wrap(
            (*label).to_string(),
            font_unselected.clone(),
            theme::p().muted,
        );
        widths.push(g.size().x + 24.0);
    }
    let base_width: f32 = widths.iter().sum::<f32>() + 8.0;
    let available_width = ui.available_width();
    if base_width > available_width {
        let mut changed = false;
        let height = 36.0;
        for (index, (value, label)) in options.iter().enumerate() {
            let (rect, response) =
                ui.allocate_exact_size(vec2(available_width, height), Sense::click());
            let is_selected = *selected == *value;
            let radius = theme::rounded(9);
            if is_selected {
                ui.painter().rect_filled(rect, radius, theme::p().accent);
            } else {
                ui.painter().rect_filled(rect, radius, theme::p().input);
                ui.painter().rect_stroke(
                    rect,
                    radius,
                    Stroke::new(1.0, theme::p().border),
                    StrokeKind::Inside,
                );
            }
            let fg = if is_selected {
                theme::WHITE
            } else {
                theme::p().text_soft
            };
            let font = if is_selected {
                font_selected.clone()
            } else {
                font_unselected.clone()
            };
            let galley = ui.painter().layout_no_wrap((*label).to_string(), font, fg);
            ui.painter()
                .galley(rect.center() - galley.size() / 2.0, galley, fg);
            if response.clicked() && !is_selected {
                *selected = *value;
                changed = true;
            }
            let owned = (*label).to_string();
            response
                .on_hover_cursor(CursorIcon::PointingHand)
                .widget_info(|| WidgetInfo::labeled(Role::RadioButton, true, owned.clone()));
            if index + 1 < options.len() {
                ui.add_space(6.0);
            }
        }
        return changed;
    }
    let total_width = available_width.max(base_width);
    let (rect, base_response) = ui.allocate_exact_size(vec2(total_width, height), Sense::hover());
    let painter = ui.painter().clone();
    let outer_radius = theme::rounded(11);
    painter.rect_filled(rect, outer_radius, theme::p().input);
    painter.rect_stroke(
        rect,
        outer_radius,
        Stroke::new(1.0, theme::p().border),
        StrokeKind::Inside,
    );

    let extra = (rect.width() - 8.0 - widths.iter().sum::<f32>()).max(0.0);
    let per_option = extra / options.len() as f32;
    let mut x = rect.left() + 4.0;
    let mut changed = false;

    for (index, (value, label)) in options.iter().enumerate() {
        let w = widths[index] + per_option;
        let option_rect = Rect::from_min_size(pos2(x, rect.top() + 4.0), vec2(w, height - 8.0));
        let response = ui.interact(option_rect, base_response.id.with(index), Sense::click());
        let is_selected = *selected == *value;
        let radius = theme::rounded(8);
        if is_selected {
            painter.rect_filled(option_rect, radius, theme::p().accent);
        } else if response.hovered() {
            painter.rect_filled(option_rect, radius, theme::p().surface_2);
        }
        let fg = if is_selected {
            theme::WHITE
        } else if response.hovered() {
            theme::p().text
        } else {
            theme::p().muted
        };
        let font = if is_selected {
            font_selected.clone()
        } else {
            font_unselected.clone()
        };
        let galley = painter.layout_no_wrap((*label).to_string(), font, fg);
        painter.galley(option_rect.center() - galley.size() / 2.0, galley, fg);
        if response.clicked() && !is_selected {
            *selected = *value;
            changed = true;
        }
        let response = response.on_hover_cursor(CursorIcon::PointingHand);
        let owned = (*label).to_string();
        response.widget_info(|| WidgetInfo::labeled(Role::RadioButton, true, owned.clone()));
        x += w;
    }

    changed
}

// ---------------------------------------------------------------------------
// Marca do aplicativo
// ---------------------------------------------------------------------------

/// Ícone do app sobre um fundo arredondado, destacando a marca do menu lateral.
pub fn app_mark_framed(
    ui: &mut Ui,
    texture: &TextureHandle,
    size: f32,
    bg: Color32,
    stroke: Option<Color32>,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let radius = theme::rounded((size * 0.3).clamp(8.0, 16.0) as u8);
    let painter = ui.painter().clone();
    painter.rect_filled(rect, radius, bg);
    if let Some(stroke_color) = stroke {
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(1.0, stroke_color),
            StrokeKind::Inside,
        );
    }
    let pad = (size * 0.11).max(3.0);
    let inner = rect.shrink(pad);
    let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    painter.image(texture.id(), inner, uv, Color32::WHITE);
    response
}

/// Rótulo de seção em maiúsculas discretas.
pub fn section_label(ui: &mut Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .font(theme::semibold(11.5))
            .color(theme::p().faint),
    );
}
