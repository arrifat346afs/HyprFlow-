use crate::{components::card::SettingCard, config::layouts};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::*;
use gpui_kit::*;

use super::page_layout;

pub struct LayoutState {
    pub selected: Option<String>,
    pub message: Option<String>,
}

impl LayoutState {
    pub fn new() -> Self {
        match layouts::load() {
            Ok(selected) => Self {
                selected: Some(selected),
                message: None,
            },
            Err(error) => Self {
                selected: None,
                message: Some(format!("Could not read current layout: {error}")),
            },
        }
    }
}

pub fn render(
    state: &LayoutState,
    on_select: impl Fn(&String, &mut Window, &mut App) + 'static,
    cx: &App,
) -> impl IntoElement {
    let on_select = std::rc::Rc::new(on_select);
    let mut choices = v_flex().gap_3();
    for (name, description) in layouts::LAYOUTS {
        let choose = on_select.clone();
        let button = Button::new(format!("layout-{name}"))
            .label(if state.selected.as_deref() == Some(name) {
                format!("✓  {}", title(name))
            } else {
                title(name).to_owned()
            })
            .on_click(move |_, window, cx| choose(&name.to_owned(), window, cx));
        choices = choices.child(
            h_flex()
                .w_full()
                .justify_between()
                .items_center()
                .gap_4()
                .child(
                    v_flex()
                        .gap_1()
                        .child(div().font_semibold().child(title(name)))
                        .child(
                            div()
                                .text_sm()
                                .text_color(cx.theme().muted_foreground)
                                .child(description),
                        ),
                )
                .child(if state.selected.as_deref() == Some(name) {
                    button.primary()
                } else {
                    button.ghost()
                }),
        );
    }
    page_layout(
        "Layout",
        "Choose the default tiling layout for Hyprland.",
        v_flex()
            .gap_4()
            .child(SettingCard::new(
                "Tiling layout",
                "Applies now and on the next Hyprland session.",
                choices,
            ))
            .child(
                div()
                    .text_sm()
                    .child(state.message.clone().unwrap_or_default()),
            ),
    )
}

fn title(name: &str) -> &'static str {
    match name {
        "dwindle" => "Dwindle",
        "master" => "Master",
        "scrolling" => "Scrolling",
        "monocle" => "Monocle",
        _ => "Custom",
    }
}
