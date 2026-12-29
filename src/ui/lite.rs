//! ZapZap Lite's own controls: the choices in Settings > Appearance, the
//! quick reaction bar beside a message, and the folder of muted statuses.

use egui::{Align, CornerRadius, Layout, Rect, Sense, Stroke, StrokeKind, Vec2, pos2, vec2};

use crate::app::App;
use crate::bidi::{PainterExt as _, ResponseExt as _};
use crate::lite::{
    Accent, Animations, Background, Corners, DoubleClick, LiteSettings, SettingsPart,
    SettingsPlace, say,
};
use crate::model::Action;
use crate::theme::{self, Icon, Palette};
use crate::ui::widgets;

/// Asks for the current choices with `change` made to them.
fn choose(app: &mut App, change: impl FnOnce(&mut LiteSettings)) {
    let mut chosen = app.settings.lite.clone();
    change(&mut chosen);
    app.actions.push(Action::SetLite(chosen));
}

/// Tells screen readers what a drawn choice is.
fn describe(ui: &egui::Ui, response: &egui::Response, label: &str, selected: bool) {
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), selected, label)
    });
    theme::reveal_focus(response);
}

/// The conversation's colour, one round swatch each.
pub fn accents(ui: &mut egui::Ui, app: &mut App) {
    const SIZE: f32 = 32.0;
    let palette = app.palette;
    let current = app.settings.lite.accent;
    // The row reads from its end, so the last colour is laid out first.
    for accent in Accent::ALL.into_iter().rev() {
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(SIZE), Sense::click());
        let label = accent.label(app.locale);
        describe(ui, &response, label, accent == current);
        theme::focus_outline(ui, response.id, rect, SIZE / 2.0);
        ui.painter()
            .circle_filled(rect.center(), 11.0, accent.swatch());
        if accent == current {
            ui.painter()
                .circle_stroke(rect.center(), 14.5, Stroke::new(2.0, palette.text));
        } else if response.hovered() {
            ui.painter()
                .circle_stroke(rect.center(), 14.5, Stroke::new(1.0, palette.dim));
        }
        if response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .bidi_hover_text(label)
            .clicked()
        {
            choose(app, |lite| lite.accent = accent);
        }
    }
}

/// The pages of the settings, each with what is on it.
pub fn settings_menu(
    app: &mut App,
    ui: &mut egui::Ui,
    parts: &[(SettingsPart, std::borrow::Cow<'static, str>)],
) {
    const ROW: f32 = 52.0;
    const PAD: f32 = 16.0;
    let palette = app.palette;
    let rtl = super::mirror::rtl(ui.ctx());
    for group in SettingsPart::GROUPS {
        let rows: Vec<_> = group
            .iter()
            .filter_map(|part| parts.iter().find(|(listed, _)| listed == part))
            .collect();
        if rows.is_empty() {
            continue;
        }
        ui.add_space(8.0);
        let (card, _) = ui.allocate_exact_size(
            vec2(ui.available_width(), ROW * rows.len() as f32),
            Sense::hover(),
        );
        let radius = CornerRadius::same(theme::RADIUS + 2);
        ui.painter().rect(
            card,
            radius,
            theme::blend(palette.panel, palette.surface, 0.5),
            Stroke::new(1.0, palette.outline),
            StrokeKind::Inside,
        );
        for (index, (part, title)) in rows.iter().enumerate() {
            let row = Rect::from_min_size(
                card.min + vec2(0.0, ROW * index as f32),
                vec2(card.width(), ROW),
            );
            let response = ui
                .interact(
                    row,
                    egui::Id::unique(("settings-part", title)),
                    Sense::CLICK,
                )
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            response.widget_info(|| {
                egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), title.as_ref())
            });
            theme::reveal_focus(&response);
            if response.hovered() {
                ui.painter()
                    .rect_filled(row.shrink(4.0), theme::RADIUS, palette.surface);
            }
            theme::focus_outline(ui, response.id, row.shrink(4.0), theme::RADIUS.into());
            // Placed from the reading start.
            let at = |from: f32, width: f32, height: f32| {
                let x = if rtl {
                    row.right() - from - width
                } else {
                    row.left() + from
                };
                Rect::from_center_size(pos2(x + width / 2.0, row.center().y), vec2(width, height))
            };
            theme::paint_icon(
                ui,
                part_icon(*part),
                at(PAD, 20.0, 20.0),
                18.0,
                palette.secondary,
            );
            theme::paint_icon(
                ui,
                super::mirror::icon(Icon::ChevronRight, rtl),
                at(row.width() - PAD - 16.0, 16.0, 16.0),
                16.0,
                palette.dim,
            );
            let width = (row.width() - 2.0 * PAD - 20.0 - 12.0 - 28.0).max(1.0);
            let name = widgets::line(ui, title, theme::medium(14.0), palette.text, width, 1);
            let summary = widgets::line(
                ui,
                part.summary(app.locale),
                theme::regular(12.5),
                palette.secondary,
                width,
                1,
            );
            let height = name.size().y + 1.0 + summary.size().y;
            let text = at(PAD + 20.0 + 12.0, width, height);
            let x = |line: f32| {
                if rtl {
                    text.right() - line
                } else {
                    text.left()
                }
            };
            name.paint(ui, pos2(x(name.size().x), text.top()), palette.text);
            summary.paint(
                ui,
                pos2(x(summary.size().x), text.top() + name.size().y + 1.0),
                palette.secondary,
            );
            if response.clicked() {
                app.actions
                    .push(Action::ShowSettings(SettingsPlace::Part(*part)));
            }
        }
    }
}

fn part_icon(part: SettingsPart) -> Icon {
    match part {
        SettingsPart::Account => Icon::User,
        SettingsPart::Appearance => Icon::Sun,
        SettingsPart::Personal => Icon::Image,
        SettingsPart::Visual => Icon::Play,
        SettingsPart::Chats => Icon::MessageCircle,
        SettingsPart::Notifications => Icon::Bell,
        SettingsPart::Devices => Icon::Mic,
        SettingsPart::Privacy => Icon::Lock,
        SettingsPart::System => Icon::Monitor,
        SettingsPart::Files => Icon::Archive,
        SettingsPart::About => Icon::Info,
    }
}

/// A few named choices side by side.
fn segments<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    palette: &Palette,
    choices: &[(T, &'static str)],
    current: T,
) -> Option<T> {
    let mut chosen = None;
    ui.spacing_mut().item_spacing.x = 6.0;
    for (choice, label) in choices.iter().rev() {
        if theme::soft_button(ui, palette, None, label, *choice == current).clicked() {
            chosen = Some(*choice);
        }
    }
    chosen
}

/// How round bubbles are.
pub fn corners(ui: &mut egui::Ui, app: &mut App) {
    let choices = Corners::ALL.map(|choice| (choice, choice.label(app.locale)));
    let palette = app.palette;
    if let Some(corners) = segments(ui, &palette, &choices, app.settings.lite.corners) {
        choose(app, |lite| lite.corners = corners);
    }
}

/// What a double-click on a message does.
pub fn double_click(ui: &mut egui::Ui, app: &mut App) {
    let choices = DoubleClick::ALL.map(|choice| (choice, choice.label(app.locale)));
    let palette = app.palette;
    if let Some(action) = segments(ui, &palette, &choices, app.settings.lite.double_click) {
        choose(app, |lite| lite.double_click = action);
    }
}

/// A text on hold, with the time left and a way to take it back.
pub fn held_strip(app: &mut App, ui: &mut egui::Ui, chat: &str, frame: egui::Frame) {
    let palette = app.palette;
    let Some(held) = app
        .held_text
        .as_ref()
        .filter(|held| held.chat == chat && held.account == app.account().id)
    else {
        return;
    };
    let left = held
        .due
        .saturating_duration_since(std::time::Instant::now())
        .as_secs_f32();
    let (seconds, text) = (left.ceil().max(1.0), held.text.replace('\n', " "));
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_secs_f32(
            (left - (seconds - 1.0)).max(0.05),
        ));
    let locale = app.locale;
    widgets::raised(ui, &palette, frame, |ui| {
        ui.set_width(ui.available_width().max(0.0));
        ui.horizontal(|ui| {
            ui.with_layout(super::mirror::from_end(ui, Align::Center), |ui| {
                if theme::pill_button(ui, &palette, say(locale, "Desfazer", "Undo"), true).clicked()
                {
                    app.actions.push(Action::UndoSend);
                }
                if theme::pill_button(ui, &palette, say(locale, "Enviar já", "Send now"), false)
                    .clicked()
                {
                    app.actions.push(Action::SendHeld);
                }
                ui.with_layout(super::mirror::from_start(ui, Align::Center), |ui| {
                    theme::text(
                        ui,
                        say(locale, "Enviando em {} s", "Sending in {} s")
                            .replace("{}", &seconds.to_string()),
                        theme::semibold(12.5),
                        palette.accent,
                    );
                    let width = ui.available_width().max(1.0);
                    let line =
                        widgets::line(ui, &text, theme::regular(12.5), palette.secondary, width, 1);
                    let (rect, _) = ui.allocate_exact_size(line.size(), Sense::hover());
                    line.paint(ui, rect.min, palette.secondary);
                });
            });
        });
    });
    ui.add_space(6.0);
}

/// Everything about how one chat notifies, on one page.
pub fn chat_alerts(app: &mut App, ui: &mut egui::Ui, id: &str) {
    use crate::settings::NotificationSound;
    let palette = app.palette;
    let locale = app.locale;
    let Some(chat) = app.chat(id).cloned() else {
        app.actions.push(Action::CloseDialog);
        return;
    };
    let name = app.chat_title(&chat);
    widgets::rich_text(ui, &name, theme::regular(13.5), palette.secondary);
    ui.add_space(10.0);
    let mut alert = app
        .account()
        .settings
        .chat_alerts
        .get(id)
        .copied()
        .unwrap_or_default();
    let before = alert;
    let mut on = !chat.muted(crate::util::now());
    if switch_row(ui, &palette, say(locale, "Avisar", "Notify"), "", &mut on) {
        app.actions
            .push(Action::SetMuted(id.to_owned(), (!on).then_some(0)));
    }
    if chat.is_group() {
        switch_row(
            ui,
            &palette,
            say(locale, "Só quando me marcarem", "Only when I am mentioned"),
            say(
                locale,
                "Ou quando responderem a uma mensagem sua. Vale só neste computador.",
                "Or when someone answers you. Only on this computer.",
            ),
            &mut alert.mentions_only,
        );
    }
    switch_row(
        ui,
        &palette,
        say(locale, "Esconder o texto", "Hide the text"),
        say(
            locale,
            "O aviso diz quem mandou, mas não o que escreveu.",
            "The notification says who wrote, not what.",
        ),
        &mut alert.hide_text,
    );
    if alert != before {
        app.actions.push(Action::SetChatAlert {
            chat: id.to_owned(),
            alert,
        });
    }
    ui.add_space(6.0);
    theme::text(
        ui,
        say(locale, "Som", "Sound"),
        theme::medium(14.0),
        palette.text,
    );
    ui.add_space(4.0);
    let sounds = [
        (None, say(locale, "Padrão", "Default")),
        (Some(NotificationSound::Receive), "ZapZap"),
        (
            Some(NotificationSound::Alert),
            say(locale, "Destaque", "Highlight"),
        ),
        (
            Some(NotificationSound::System),
            say(locale, "Do Windows", "System"),
        ),
        (
            Some(NotificationSound::None),
            say(locale, "Sem som", "Silent"),
        ),
    ];
    let custom = matches!(chat.notification_sound, Some(NotificationSound::Custom(_)));
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
        for (sound, label) in sounds {
            let chosen = chat.notification_sound == sound;
            if theme::pill_button(ui, &palette, label, chosen).clicked() {
                app.actions.push(Action::SetChatSound {
                    chat: id.to_owned(),
                    sound,
                });
            }
        }
        let own = say(locale, "Escolher arquivo…", "Choose a file…");
        if theme::pill_button(ui, &palette, own, custom).clicked() {
            app.actions.push(Action::PickChatSound(id.to_owned()));
        }
    });
}

/// A label, what it does, and its switch; whether it was flipped.
fn switch_row(
    ui: &mut egui::Ui,
    palette: &crate::theme::Palette,
    label: &str,
    detail: &str,
    on: &mut bool,
) -> bool {
    let mut flipped = false;
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.set_width((ui.available_width() - 56.0).max(1.0));
            theme::text(ui, label, theme::medium(14.0), palette.text);
            if !detail.is_empty() {
                theme::text(ui, detail, theme::regular(12.5), palette.secondary);
            }
        });
        let response = widgets::switch(ui, on);
        flipped = response.changed() || response.clicked();
        describe(ui, &response, label, *on);
    });
    ui.add_space(8.0);
    flipped
}

/// How much moves, from the wheel to the menus.
pub fn animations(ui: &mut egui::Ui, app: &mut App) {
    let choices = Animations::ALL.map(|choice| (choice, choice.label(app.locale)));
    let palette = app.palette;
    if let Some(choice) = segments(ui, &palette, &choices, app.settings.lite.animations()) {
        choose(app, |lite| lite.animations = Some(choice));
    }
}

/// The conversation's background, as small previews of each.
pub fn backgrounds(ui: &mut egui::Ui, app: &mut App) {
    const HEIGHT: f32 = 64.0;
    const LABEL: f32 = 22.0;
    const GAP: f32 = 8.0;
    let palette = app.palette;
    theme::text(
        ui,
        say(app.locale, "Fundo da conversa", "Chat background"),
        theme::medium(14.0),
        palette.text,
    );
    ui.add_space(4.0);
    let count = Background::ALL.len() as f32;
    let width = ((ui.available_width() - GAP * (count - 1.0)) / count).floor();
    // A picture of the reader's own covers any of these.
    let current = app
        .account()
        .settings
        .wallpaper_image
        .is_none()
        .then_some(app.settings.lite.background);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = GAP;
        for background in Background::ALL {
            let (rect, response) =
                ui.allocate_exact_size(vec2(width, HEIGHT + LABEL), Sense::click());
            let label = background.label(app.locale);
            let selected = current == Some(background);
            describe(ui, &response, label, selected);
            let picture = Rect::from_min_size(rect.min, vec2(width, HEIGHT));
            theme::focus_outline(ui, response.id, picture, 8.0);
            if ui.is_rect_visible(rect) {
                crate::wallpaper::paint_rect(
                    ui,
                    picture.shrink(1.0),
                    &crate::wallpaper::Look {
                        color: app.settings.wallpaper_background(&palette),
                        pattern: background,
                        image: None,
                    },
                );
                let stroke = if selected {
                    Stroke::new(2.0, palette.accent)
                } else if response.hovered() {
                    Stroke::new(1.0, palette.dim)
                } else {
                    Stroke::new(1.0, palette.outline)
                };
                ui.painter().rect_stroke(
                    picture,
                    CornerRadius::same(4),
                    stroke,
                    StrokeKind::Inside,
                );
                ui.painter().bidi_text(
                    pos2(rect.center().x, rect.bottom()),
                    egui::Align2::CENTER_BOTTOM,
                    label,
                    theme::regular(12.5),
                    if selected {
                        palette.text
                    } else {
                        palette.secondary
                    },
                );
            }
            if response
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                choose(app, |lite| lite.background = background);
            }
        }
    });
    ui.add_space(8.0);
}

/// The row that opens and closes the folder of muted statuses. Returns
/// whether it is open.
pub fn muted_folder(app: &App, ui: &mut egui::Ui, count: usize) -> bool {
    let palette = app.palette;
    let id = egui::Id::unique("muted-statuses-open");
    let mut open = ui
        .ctx()
        .data(|data| data.get_temp::<bool>(id))
        .unwrap_or(false);
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::click());
    let label = say(app.locale, "Silenciados", "Muted");
    describe(ui, &response, label, open);
    if response.clicked() {
        open = !open;
        ui.ctx().data_mut(|data| data.insert_temp(id, open));
    }
    if ui.is_rect_visible(rect) {
        if response.hovered() {
            widgets::row_highlight(ui, &palette, rect, palette.surface_hover);
        }
        let mut row = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(rect.shrink2(vec2(20.0, 0.0)))
                .layout(Layout::left_to_right(Align::Center)),
        );
        row.spacing_mut().item_spacing.x = 10.0;
        let icon = if open {
            Icon::ChevronDown
        } else {
            Icon::ChevronRight
        };
        theme::icon(&mut row, icon, 16.0, palette.secondary);
        theme::text(&mut row, label, theme::medium(14.0), palette.secondary);
        theme::text(
            &mut row,
            count.to_string(),
            theme::regular(13.0),
            palette.dim,
        );
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand);
    open
}
