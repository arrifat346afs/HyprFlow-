use std::rc::Rc;

use crate::{
    components::card::SettingCard,
    config::{
        input::{self, InputKind},
        options::{self, OptionValue},
    },
};
use gpui_kit::component::*;
use gpui_kit::component::{
    button::{Button, ButtonVariants},
    input::{Input, InputState},
    popover::Popover,
    switch::Switch,
};
use gpui_kit::*;

use super::page_layout;

pub enum InputAction {
    Refresh,
    Save(usize),
    Set(usize, String),
}

pub struct InputField {
    value: OptionValue,
    text: Option<Entity<InputState>>,
}

pub struct InputSettingsState {
    fields: Vec<InputField>,
    pub message: Option<String>,
}

impl InputSettingsState {
    pub fn new(window: &mut Window, cx: &mut App) -> Self {
        match input::load() {
            Ok(values) => Self {
                fields: values
                    .into_iter()
                    .zip(input::SETTINGS)
                    .map(|(value, setting)| {
                        let text = if matches!(
                            setting.kind,
                            InputKind::Text | InputKind::Integer(..) | InputKind::Number(..)
                        ) {
                            let initial = value_text(&value);
                            Some(cx.new(|cx| {
                                InputState::new(window, cx)
                                    .placeholder(setting.label)
                                    .default_value(initial)
                            }))
                        } else {
                            None
                        };
                        InputField { value, text }
                    })
                    .collect(),
                message: None,
            },
            Err(error) => Self {
                fields: Vec::new(),
                message: Some(format!(
                    "Could not load input settings: {error}. Refresh to try again."
                )),
            },
        }
    }

    pub fn apply(&mut self, action: &InputAction, cx: &App) {
        let (index, chosen) = match action {
            InputAction::Save(index) => (*index, None),
            InputAction::Set(index, value) => (*index, Some(value.as_str())),
            InputAction::Refresh => return,
        };
        let Some(field) = self.fields.get_mut(index) else {
            return;
        };
        let setting = &input::SETTINGS[index];
        let text = chosen
            .map(str::to_owned)
            .or_else(|| {
                field
                    .text
                    .as_ref()
                    .map(|text| text.read(cx).value().to_string())
            })
            .unwrap_or_else(|| value_text(&field.value));
        self.message = Some(
            match setting.parse(&text).and_then(|value| {
                options::save("input.lua", setting.key, &value)?;
                field.value = value;
                Ok(())
            }) {
                Ok(()) => format!("{} saved and applied.", setting.label),
                Err(error) => {
                    if let Ok(values) = input::load() {
                        for (field, value) in self.fields.iter_mut().zip(values) {
                            field.value = value;
                        }
                    }
                    format!("Could not update {}: {error}", setting.label)
                }
            },
        );
    }
}

fn value_text(value: &OptionValue) -> String {
    match value {
        OptionValue::Text(value) => value.clone(),
        OptionValue::Number(value) => value.to_string(),
        OptionValue::Boolean(value) => value.to_string(),
    }
}

pub fn render(
    state: &InputSettingsState,
    on_action: impl Fn(&InputAction, &mut Window, &mut App) + 'static,
    cx: &App,
) -> impl IntoElement {
    let action = Rc::new(on_action);
    let refresh = action.clone();
    let mut content = v_flex().gap_4().child(
        Button::new("refresh-input-settings")
            .label("Refresh settings")
            .on_click(move |_, window, cx| refresh(&InputAction::Refresh, window, cx)),
    );
    if let Some(message) = &state.message {
        content = content.child(div().text_sm().child(message.clone()));
    }
    for group in ["Keyboard", "Mouse", "Touchpad"] {
        let mut rows = v_flex().gap_4();
        for (index, (field, setting)) in state
            .fields
            .iter()
            .zip(input::SETTINGS)
            .enumerate()
            .filter(|(_, (_, setting))| setting.group == group)
        {
            let mut row = h_flex().w_full().items_center().gap_4().child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap_1()
                    .child(div().font_semibold().child(setting.label))
                    .child(
                        div()
                            .text_sm()
                            .text_color(cx.theme().muted_foreground)
                            .child(setting.hint),
                    ),
            );
            let choose = action.clone();
            match setting.kind {
                InputKind::Boolean => {
                    row = row.child(
                        Switch::new(format!("input-{index}"))
                            .accessibility_label(setting.label)
                            .checked(field.value == OptionValue::Boolean(true))
                            .on_change(move |value, window, cx| {
                                choose(&InputAction::Set(index, value.to_string()), window, cx)
                            }),
                    );
                }
                InputKind::Choice(choices, _) => {
                    let current = value_text(&field.value);
                    let label = choices
                        .iter()
                        .find(|(value, _)| *value == current)
                        .map(|(_, label)| *label)
                        .unwrap_or(&current)
                        .to_owned();
                    let action = action.clone();
                    row = row.child(
                        Popover::new(format!("input-choice-{index}"))
                            .trigger(
                                Button::new(format!("input-choice-trigger-{index}"))
                                    .accessibility_label(setting.label)
                                    .label(format!("{label}  ▾")),
                            )
                            .content(move |_, _, cx| {
                                let popover = cx.entity().downgrade();
                                v_flex()
                                    .gap_1()
                                    .children(choices.iter().map(|(value, label)| {
                                        let choose = action.clone();
                                        let popover = popover.clone();
                                        let value = value.to_string();
                                        Button::new(format!("input-choice-{index}-{value}"))
                                            .label(*label)
                                            .ghost()
                                            .on_click(move |_, window, cx| {
                                                let _ = popover.update(cx, |state, cx| {
                                                    state.dismiss(window, cx)
                                                });
                                                choose(
                                                    &InputAction::Set(index, value.clone()),
                                                    window,
                                                    cx,
                                                )
                                            })
                                    }))
                            }),
                    );
                }
                _ => {
                    if let Some(text) = &field.text {
                        row = row.child(div().w(px(220.0)).child(Input::new(text))).child(
                            Button::new(format!("apply-input-{index}"))
                                .label("Apply")
                                .on_click(move |_, window, cx| {
                                    choose(&InputAction::Save(index), window, cx)
                                }),
                        );
                    }
                }
            }
            rows = rows.child(row);
        }
        if !state.fields.is_empty() {
            content = content.child(SettingCard::new(
                group,
                "Changes apply to global device defaults.",
                rows,
            ));
        }
    }
    page_layout(
        "Input",
        "Configure keyboards, mice, and touchpads. Per-device settings may override these defaults.",
        content,
    )
}
