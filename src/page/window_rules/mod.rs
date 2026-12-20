use crate::{
    components::card::SettingCard,
    config::window_rules::{self, Window as HyprWindow},
};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::*;
use gpui_kit::*;

use super::page_layout;

pub enum WindowRuleAction {
    Refresh,
    Select(usize),
    ToggleMenu,
    Add(&'static str),
}

pub struct WindowRulesState {
    pub windows: Vec<HyprWindow>,
    pub selected: usize,
    pub message: Option<String>,
    pub menu_open: bool,
}

impl WindowRulesState {
    pub fn new() -> Self {
        let mut state = Self {
            windows: Vec::new(),
            selected: 0,
            message: None,
            menu_open: false,
        };
        state.refresh();
        state
    }

    pub fn refresh(&mut self) {
        self.selected = 0;
        self.menu_open = false;
        match window_rules::windows() {
            Ok(windows) => {
                self.windows = windows;
                self.message = None;
            }
            Err(error) => {
                self.windows = Vec::new();
                self.message = Some(format!("Could not read open windows: {error}"));
            }
        }
    }
}

fn window_label(window: &HyprWindow) -> String {
    let title = if window.title.is_empty() {
        "(empty)"
    } else {
        &window.title
    };
    let class = if window.class.is_empty() {
        "(empty)"
    } else {
        &window.class
    };
    let workspace = if window.workspace.is_empty() {
        "unknown"
    } else {
        &window.workspace
    };
    format!("Workspace {workspace} · {title} · Class: {class}")
}

pub fn render(
    state: &WindowRulesState,
    on_action: impl Fn(&WindowRuleAction, &mut Window, &mut App) + 'static,
    cx: &App,
) -> impl IntoElement {
    let action = std::rc::Rc::new(on_action);
    let mut window_info = v_flex().gap_2();
    if state.windows.is_empty() {
        window_info = window_info.child(div().child("No other Hyprland window detected."));
    } else {
        for (index, window) in state.windows.iter().enumerate() {
            let choose = action.clone();
            let mut row = Button::new(format!("window-{index}"))
                .label(window_label(window))
                .accessibility_label(window_label(window))
                .w_full()
                .on_click(move |_, window, cx| {
                    choose(&WindowRuleAction::Select(index), window, cx)
                });
            if index == state.selected {
                row = row.primary();
            }
            window_info = window_info.child(row);
        }
    }
    let refresh = action.clone();
    let mut controls = h_flex().gap_3().items_center().child(
        Button::new("refresh-active-window")
            .label("Refresh window")
            .on_click(move |_, window, cx| refresh(&WindowRuleAction::Refresh, window, cx)),
    );
    if !state.windows.is_empty() {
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
            "All open windows across every workspace, excluding HyprFlow. Select one, then add a rule.",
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
