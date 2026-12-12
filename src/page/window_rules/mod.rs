use crate::{
    components::card::SettingCard,
    config::window_rules::{self, ActiveWindow},
};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::*;
use gpui_kit::*;

use super::page_layout;

pub enum WindowRuleAction {
    Refresh,
    ToggleMenu,
    Add(&'static str),
}

pub struct WindowRulesState {
    pub active: Option<ActiveWindow>,
    pub message: Option<String>,
    pub menu_open: bool,
}

impl WindowRulesState {
    pub fn new() -> Self {
        let mut state = Self {
            active: None,
            message: None,
            menu_open: false,
        };
        state.refresh();
        state
    }

    pub fn refresh(&mut self) {
        match window_rules::active_window() {
            Ok(active) => {
                self.active = Some(active);
                self.message = None;
            }
            Err(error) => {
                self.active = None;
                self.message = Some(format!("Could not read active window: {error}"));
            }
        }
    }
}

pub fn render(
    state: &WindowRulesState,
    on_action: impl Fn(&WindowRuleAction, &mut Window, &mut App) + 'static,
    cx: &App,
) -> impl IntoElement {
    let action = std::rc::Rc::new(on_action);
    let mut window_info = v_flex().gap_2();
    if let Some(active) = &state.active {
        window_info = window_info
            .child(div().child(format!(
                "Title: {}",
                if active.title.is_empty() {
                    "(empty)"
                } else {
                    &active.title
                }
            )))
            .child(div().child(format!(
                "Class: {}",
                if active.class.is_empty() {
                    "(empty)"
                } else {
                    &active.class
                }
            )));
    } else {
        window_info = window_info.child(div().child("No other Hyprland window detected."));
    }
    let refresh = action.clone();
    let mut controls = h_flex().gap_3().items_center().child(
        Button::new("refresh-active-window")
            .label("Refresh window")
            .on_click(move |_, window, cx| refresh(&WindowRuleAction::Refresh, window, cx)),
    );
    if state.active.is_some() {
        let toggle = action.clone();
        controls = controls.child(
            Button::new("add-window-rule")
                .label("Add a rule")
                .primary()
                .on_click(move |_, window, cx| toggle(&WindowRuleAction::ToggleMenu, window, cx)),
        );
    }
    let mut body = v_flex()
        .gap_4()
        .child(SettingCard::new(
            "Target window",
            "Uses the most recently focused window, excluding HyprFlow.",
            window_info,
        ))
        .child(controls);
    if state.menu_open {
        let mut options = v_flex().gap_2();
        for (effect, label) in window_rules::EFFECTS {
            let choose = action.clone();
            options = options.child(
                Button::new(format!("window-rule-{effect}"))
                    .label(label)
                    .on_click(move |_, window, cx| {
                        choose(&WindowRuleAction::Add(effect), window, cx)
                    }),
            );
        }
        body = body.child(SettingCard::new(
            "Choose a rule",
            "Select a rule effect for this window.",
            options,
        ));
    }
    body = body.child(
        div()
            .text_sm()
            .text_color(cx.theme().muted_foreground)
            .child(state.message.clone().unwrap_or_default()),
    );
    page_layout(
        "Window Rules",
        "Save a persistent rule for a Hyprland window. Static rules apply when matching windows are created.",
        body,
    )
}
