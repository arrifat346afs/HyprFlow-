use std::rc::Rc;

use crate::{components::card::SettingCard, config::keybinds};
use gpui_kit::assets::IconName as AssetIconName;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::popover::Popover;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::*;
use gpui_kit::*;

use super::page_layout;
pub(crate) mod hyprland;
mod noctalia;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ActionSource {
    Custom,
    Noctalia,
    Hyprland,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum KeybindFilter {
    All,
    Noctalia,
    Hyprland,
    Custom,
}

fn matches_binding(shortcut: &str, command: &str, filter: KeybindFilter, query: &str) -> bool {
    let is_noctalia = command.starts_with("noctalia msg ");
    let is_hyprland = command.starts_with("hl.dsp.");
    (filter == KeybindFilter::All
        || (filter == KeybindFilter::Noctalia && is_noctalia)
        || (filter == KeybindFilter::Hyprland && is_hyprland)
        || (filter == KeybindFilter::Custom && !is_noctalia && !is_hyprland))
        && (shortcut.to_lowercase().contains(query) || command.to_lowercase().contains(query))
}

pub struct KeybindsState {
    pub show_form: bool,
    pub recording: bool,
    pub shortcut: Option<String>,
    pub command: Entity<InputState>,
    pub description: Entity<InputState>,
    pub search: Entity<InputState>,
    pub list_search: Entity<InputState>,
    pub filter: KeybindFilter,
    pub source: ActionSource,
    pub selected_command: Option<String>,
    pub picker_open: bool,
    pub actions: Vec<noctalia::Action>,
    pub focus: FocusHandle,
    pub bindings: Vec<keybinds::Binding>,
    pub editing: Option<usize>,
    pub deleting: Option<usize>,
    pub message: Option<String>,
}

impl KeybindsState {
    pub fn new(window: &mut Window, cx: &mut App) -> Self {
        let (bindings, message) = match keybinds::list() {
            Ok(bindings) => (bindings, None),
            Err(error) => (
                Vec::new(),
                Some(format!("Could not read keybinds.lua: {error}")),
            ),
        };
        Self {
            show_form: false,
            recording: false,
            shortcut: None,
            command: cx.new(|cx| InputState::new(window, cx).placeholder("e.g. kitty")),
            description: cx.new(|cx| InputState::new(window, cx).placeholder("e.g. Open terminal")),
            search: cx
                .new(|cx| InputState::new(window, cx).placeholder("Search Noctalia actions...")),
            list_search: cx.new(|cx| InputState::new(window, cx).placeholder("Search keybinds...")),
            filter: KeybindFilter::All,
            source: ActionSource::Custom,
            selected_command: None,
            picker_open: false,
            actions: Vec::new(),
            focus: cx.focus_handle(),
            bindings,
            editing: None,
            deleting: None,
            message,
        }
    }

    pub fn reset_form(&mut self, window: &mut Window, cx: &mut App) {
        self.show_form = false;
        self.recording = false;
        self.shortcut = None;
        self.editing = None;
        self.deleting = None;
        self.source = ActionSource::Custom;
        self.selected_command = None;
        self.picker_open = false;
        self.command
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.description
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.search
            .update(cx, |input, cx| input.set_value("", window, cx));
    }

    pub fn refresh_actions(&mut self) {
        self.actions = noctalia::actions();
        if self
            .selected_command
            .as_ref()
            .is_some_and(|command| !self.actions.iter().any(|action| &action.command == command))
        {
            self.selected_command = None;
        }
    }
}

pub enum KeybindAction {
    New,
    Refresh,
    Edit(usize),
    Delete(usize),
    ConfirmDelete(usize),
    Cancel,
    Record,
    Key(KeyDownEvent),
    Source(ActionSource),
    Filter(KeybindFilter),
    SetPicker(bool),
    Choose(String),
    Add,
}

// shortcut: Compositor-reserved keys never reach this window; use compositor-level capture if they must be recorded.
pub fn shortcut_from_key(event: &KeyDownEvent) -> Option<String> {
    if event.is_held {
        return None;
    }
    let raw = event.keystroke.key.as_str();
    let key = match raw.to_ascii_lowercase().as_str() {
        "shift" | "shift_l" | "shift_r" | "ctrl" | "control" | "control_l" | "control_r"
        | "alt" | "alt_l" | "alt_r" | "super" | "super_l" | "super_r" | "meta" => return None,
        "enter" | "return" => "Return".to_string(),
        "esc" | "escape" => "Escape".to_string(),
        "backspace" => "BackSpace".to_string(),
        "tab" => "Tab".to_string(),
        "space" | " " => "space".to_string(),
        "up" => "Up".to_string(),
        "down" => "Down".to_string(),
        "left" => "Left".to_string(),
        "right" => "Right".to_string(),
        "delete" => "Delete".to_string(),
        "insert" => "Insert".to_string(),
        "home" => "Home".to_string(),
        "end" => "End".to_string(),
        "pageup" => "Page_Up".to_string(),
        "pagedown" => "Page_Down".to_string(),
        "-" => "minus".to_string(),
        "=" => "equal".to_string(),
        "," => "comma".to_string(),
        "." => "period".to_string(),
        "/" => "slash".to_string(),
        ";" => "semicolon".to_string(),
        "'" => "apostrophe".to_string(),
        "[" => "bracketleft".to_string(),
        "]" => "bracketright".to_string(),
        "\\" => "backslash".to_string(),
        "`" => "grave".to_string(),
        _ if raw.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') => {
            if raw.len() == 1
                || (raw.starts_with('f') && raw[1..].chars().all(|c| c.is_ascii_digit()))
            {
                raw.to_ascii_uppercase()
            } else {
                raw.to_string()
            }
        }
        _ => return None,
    };
    let modifiers = event.keystroke.modifiers;
    if modifiers.function {
        return None;
    }
    let mut parts = Vec::new();
    if modifiers.platform {
        parts.push("SUPER");
    }
    if modifiers.control {
        parts.push("CTRL");
    }
    if modifiers.alt {
        parts.push("ALT");
    }
    if modifiers.shift {
        parts.push("SHIFT");
    }
    parts.push(&key);
    Some(parts.join(" + "))
}

pub fn render(
    state: &KeybindsState,
    on_action: impl Fn(&KeybindAction, &mut Window, &mut App) + 'static,
    cx: &App,
) -> impl IntoElement {
    let on_action = Rc::new(on_action);
    let on_new = on_action.clone();
    let on_refresh = on_action.clone();
    let on_cancel = on_action.clone();
    let on_record = on_action.clone();
    let on_key = on_action.clone();
    let on_add = on_action.clone();
    let on_custom = on_action.clone();
    let on_noctalia = on_action.clone();
    let on_hyprland = on_action.clone();
    let on_all_filter = on_action.clone();
    let on_noctalia_filter = on_action.clone();
    let on_hyprland_filter = on_action.clone();
    let on_custom_filter = on_action.clone();
    let query = state.list_search.read(cx).value().to_lowercase();
    let visible: Vec<_> = state
        .bindings
        .iter()
        .enumerate()
        .filter(|(_, binding)| {
            matches_binding(&binding.shortcut, &binding.command, state.filter, &query)
        })
        .collect();
    let visible_count = visible.len();
    let bindings = if visible.is_empty() {
        div()
            .text_color(cx.theme().muted_foreground)
            .child(if state.bindings.is_empty() {
                "No shortcuts saved yet."
            } else {
                "No matching shortcuts."
            })
            .into_any_element()
    } else {
        v_flex()
            .gap_2()
            .children(visible.into_iter().map(|(index, binding)| {
                let on_edit = on_action.clone();
                let on_delete = on_action.clone();
                let on_confirm = on_action.clone();
                let on_cancel_delete = on_action.clone();
                h_flex()
                    .w_full()
                    .items_center()
                    .gap_3()
                    .p_3()
                    .rounded_md()
                    .border_1()
                    .border_color(cx.theme().border)
                    .bg(cx.theme().background)
                    .child(
                        div()
                            .w(px(140.0))
                            .px_3()
                            .py_2()
                            .rounded_md()
                            .bg(cx.theme().group_box)
                            .text_sm()
                            .font_semibold()
                            .child(binding.shortcut.clone()),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap_1()
                            .child(div().text_sm().child(binding.command.clone()))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(if !binding.description.is_empty() {
                                        binding.description.clone()
                                    } else if binding.command.starts_with("noctalia msg ") {
                                        "Noctalia".to_string()
                                    } else if binding.command.starts_with("hl.dsp.") {
                                        "Hyprland".to_string()
                                    } else {
                                        "Custom command".to_string()
                                    }),
                            ),
                    )
                    .child(
                        Button::new(format!("edit-keybind-{index}"))
                            .icon(AssetIconName::Pencil)
                            .accessibility_label(format!("Edit {}", binding.shortcut))
                            .tooltip("Edit keybind")
                            .ghost()
                            .compact()
                            .on_click(move |_, window, cx| {
                                on_edit(&KeybindAction::Edit(index), window, cx)
                            }),
                    )
                    .child(if state.deleting == Some(index) {
                        Button::new(format!("confirm-delete-keybind-{index}"))
                            .icon(AssetIconName::Check)
                            .accessibility_label(format!("Confirm delete {}", binding.shortcut))
                            .tooltip("Confirm delete")
                            .ghost()
                            .compact()
                            .on_click(move |_, window, cx| {
                                on_confirm(&KeybindAction::ConfirmDelete(index), window, cx)
                            })
                            .into_any_element()
                    } else {
                        Button::new(format!("delete-keybind-{index}"))
                            .icon(AssetIconName::Trash)
                            .accessibility_label(format!("Delete {}", binding.shortcut))
                            .tooltip("Delete keybind")
                            .ghost()
                            .compact()
                            .on_click(move |_, window, cx| {
                                on_delete(&KeybindAction::Delete(index), window, cx)
                            })
                            .into_any_element()
                    })
                    .child(if state.deleting == Some(index) {
                        Button::new(format!("cancel-delete-keybind-{index}"))
                            .icon(AssetIconName::X)
                            .accessibility_label(format!("Cancel deleting {}", binding.shortcut))
                            .tooltip("Cancel delete")
                            .ghost()
                            .compact()
                            .on_click(move |_, window, cx| {
                                on_cancel_delete(&KeybindAction::Delete(index), window, cx)
                            })
                            .into_any_element()
                    } else {
                        div().into_any_element()
                    })
            }))
            .into_any_element()
    };

    let action_field = if state.source == ActionSource::Custom {
        Input::new(&state.command)
            .aria_label("Command to run")
            .w_full()
            .into_any_element()
    } else {
        let selected_label = state
            .selected_command
            .as_deref()
            .and_then(|command| {
                state
                    .actions
                    .iter()
                    .find(|action| action.command == command)
                    .map(|action| action.label.as_str())
            })
            .unwrap_or(match state.source {
                ActionSource::Noctalia => "Choose a Noctalia action",
                ActionSource::Hyprland => "Choose a Hyprland action",
                ActionSource::Custom => "Choose an action",
            });
        let search = state.search.clone();
        let search_focus = state.search.read(cx).focus_handle(cx);
        let actions: Vec<_> = state
            .actions
            .iter()
            .map(|action| (action.label.clone(), action.command.clone()))
            .collect();
        let source_label = match state.source {
            ActionSource::Noctalia => "Noctalia",
            ActionSource::Hyprland => "Hyprland",
            ActionSource::Custom => "Actions",
        };
        let on_open = on_action.clone();
        let on_choose = on_action.clone();
        Popover::new("keybind-action-picker")
            .open(state.picker_open)
            .on_open_change(move |open, window, cx| {
                on_open(&KeybindAction::SetPicker(*open), window, cx)
            })
            .trigger(
                Button::new("noctalia-picker-trigger")
                    .label(format!("{selected_label}  ▾"))
                    .w_full(),
            )
            .track_focus(&search_focus)
            .w(px(400.0))
            .content(move |_, _, cx| {
                let query = search.read(cx).value().to_lowercase();
                let mut builtins = Vec::new();
                let mut plugins = Vec::new();
                for (index, (label, command)) in actions.iter().enumerate() {
                    if !label.to_lowercase().contains(&query)
                        && !command.to_lowercase().contains(&query)
                    {
                        continue;
                    }
                    let on_choose = on_choose.clone();
                    let chosen = command.clone();
                    let row = Button::new(format!("noctalia-action-{index}"))
                        .label(label.clone())
                        .ghost()
                        .w_full()
                        .on_click(move |_, window, cx| {
                            on_choose(&KeybindAction::Choose(chosen.clone()), window, cx)
                        })
                        .into_any_element();
                    if command.starts_with("noctalia msg plugin ")
                        || (command.starts_with("noctalia msg panel-toggle ")
                            && command.contains('/'))
                    {
                        plugins.push(row);
                    } else {
                        builtins.push(row);
                    }
                }
                let empty = builtins.is_empty() && plugins.is_empty();
                let mut list = v_flex().gap_2();
                if !builtins.is_empty() {
                    list = list.child(
                        v_flex()
                            .gap_1()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(source_label),
                            )
                            .children(builtins),
                    );
                }
                if !plugins.is_empty() {
                    list = list.child(
                        v_flex()
                            .gap_1()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child("Plugins"),
                            )
                            .children(plugins),
                    );
                }
                if empty {
                    list = list.child(div().child("No matching actions."));
                }
                v_flex()
                    .gap_3()
                    .child(
                        Input::new(&search)
                            .prefix(Icon::new(IconName::Search))
                            .aria_label("Search actions")
                            .w_full(),
                    )
                    .child(list.max_h(px(280.0)).overflow_y_scrollbar())
            })
            .into_any_element()
    };

    let form = if state.show_form {
        SettingCard::new(
            if state.editing.is_some() {
                "Edit keybind"
            } else {
                "New keybind"
            },
            "Choose a shortcut and the action it should run.",
            v_flex()
                .gap_4()
                .p_4()
                .rounded_lg()
                .border_1()
                .border_color(cx.theme().border)
                .bg(cx.theme().background)
                .track_focus(&state.focus)
                .on_key_down(move |event, window, cx| {
                    on_key(&KeybindAction::Key(event.clone()), window, cx);
                })
                .child(
                    h_flex()
                        .gap_3()
                        .items_center()
                        .child(div().w(px(88.0)).text_sm().child("Key"))
                        .child(
                            div()
                                .flex_1()
                                .p_3()
                                .rounded_md()
                                .border_1()
                                .border_color(cx.theme().border)
                                .child(
                                    state
                                        .shortcut
                                        .as_deref()
                                        .unwrap_or("No shortcut recorded")
                                        .to_string(),
                                ),
                        )
                        .child(
                            Button::new("record-keybind")
                                .label(if state.recording {
                                    "Press a shortcut..."
                                } else {
                                    "Record shortcut"
                                })
                                .on_click(move |_, window, cx| {
                                    on_record(&KeybindAction::Record, window, cx)
                                }),
                        ),
                )
                .child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(div().w(px(88.0)).text_sm().child("Type"))
                        .child({
                            let button = Button::new("custom-action")
                                .label("Custom command")
                                .on_click(move |_, window, cx| {
                                    on_custom(
                                        &KeybindAction::Source(ActionSource::Custom),
                                        window,
                                        cx,
                                    )
                                });
                            if state.source == ActionSource::Custom {
                                button.primary()
                            } else {
                                button.ghost()
                            }
                        })
                        .child({
                            let button = Button::new("noctalia-action").label("Noctalia").on_click(
                                move |_, window, cx| {
                                    on_noctalia(
                                        &KeybindAction::Source(ActionSource::Noctalia),
                                        window,
                                        cx,
                                    )
                                },
                            );
                            if state.source == ActionSource::Noctalia {
                                button.primary()
                            } else {
                                button.ghost()
                            }
                        })
                        .child({
                            let button = Button::new("hyprland-action").label("Hyprland").on_click(
                                move |_, window, cx| {
                                    on_hyprland(
                                        &KeybindAction::Source(ActionSource::Hyprland),
                                        window,
                                        cx,
                                    )
                                },
                            );
                            if state.source == ActionSource::Hyprland {
                                button.primary()
                            } else {
                                button.ghost()
                            }
                        }),
                )
                .child(
                    h_flex()
                        .gap_3()
                        .items_center()
                        .child(div().w(px(88.0)).text_sm().child(
                            if state.source == ActionSource::Custom {
                                "Shell"
                            } else {
                                "Action"
                            },
                        ))
                        .child(div().flex_1().min_w_0().child(action_field)),
                )
                .child(
                    h_flex()
                        .gap_3()
                        .items_center()
                        .child(div().w(px(88.0)).text_sm().child("Description"))
                        .child(
                            Input::new(&state.description)
                                .aria_label("Keybind description")
                                .w_full(),
                        ),
                )
                .child(if state.source == ActionSource::Noctalia {
                    "Installed plugins must be enabled for their actions to work."
                } else if state.source == ActionSource::Hyprland {
                    "Actions run through hyprctl and require an active Hyprland session."
                } else {
                    ""
                })
                .child(
                    h_flex()
                        .gap_2()
                        .justify_end()
                        .child(Button::new("cancel-keybind").label("Cancel").on_click(
                            move |_, window, cx| on_cancel(&KeybindAction::Cancel, window, cx),
                        ))
                        .child(
                            Button::new("add-keybind")
                                .label(if state.editing.is_some() {
                                    "Save changes"
                                } else {
                                    "Add keybind"
                                })
                                .primary()
                                .on_click(move |_, window, cx| {
                                    on_add(&KeybindAction::Add, window, cx)
                                }),
                        ),
                ),
        )
        .into_any_element()
    } else {
        div().into_any_element()
    };

    page_layout(
        "Keybinds",
        "Manage keyboard shortcuts.",
        v_flex()
            .gap_4()
            .child(SettingCard::new(
                "Keyboard shortcuts",
                "Saved to ~/.config/hypr/hyprflow/keybinds.lua",
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        Input::new(&state.list_search)
                            .prefix(Icon::new(IconName::Search))
                            .aria_label("Search keybinds")
                            .flex_1(),
                    )
                    .child(
                        Button::new("new-keybind")
                            .icon(AssetIconName::Plus)
                            .accessibility_label("New keybind")
                            .tooltip("New keybind")
                            .ghost()
                            .on_click(move |_, window, cx| on_new(&KeybindAction::New, window, cx)),
                    )
                    .child(
                        Button::new("refresh-keybinds")
                            .label("Refresh")
                            .ghost()
                            .compact()
                            .on_click(move |_, window, cx| {
                                on_refresh(&KeybindAction::Refresh, window, cx)
                            }),
                    ),
            ))
            .child(
                div()
                    .w_full()
                    .p_4()
                    .rounded_xl()
                    .border_1()
                    .border_color(cx.theme().border)
                    .bg(SettingCard::background(cx))
                    .child(
                        h_flex()
                            .gap_2()
                            .flex_wrap()
                            .child({
                                let button = Button::new("filter-all").label("All").on_click(
                                    move |_, window, cx| {
                                        on_all_filter(
                                            &KeybindAction::Filter(KeybindFilter::All),
                                            window,
                                            cx,
                                        )
                                    },
                                );
                                if state.filter == KeybindFilter::All {
                                    button.primary()
                                } else {
                                    button.ghost()
                                }
                            })
                            .child({
                                let button = Button::new("filter-noctalia")
                                    .label("Noctalia")
                                    .on_click(move |_, window, cx| {
                                        on_noctalia_filter(
                                            &KeybindAction::Filter(KeybindFilter::Noctalia),
                                            window,
                                            cx,
                                        )
                                    });
                                if state.filter == KeybindFilter::Noctalia {
                                    button.primary()
                                } else {
                                    button.ghost()
                                }
                            })
                            .child({
                                let button = Button::new("filter-hyprland")
                                    .label("Hyprland")
                                    .on_click(move |_, window, cx| {
                                        on_hyprland_filter(
                                            &KeybindAction::Filter(KeybindFilter::Hyprland),
                                            window,
                                            cx,
                                        )
                                    });
                                if state.filter == KeybindFilter::Hyprland {
                                    button.primary()
                                } else {
                                    button.ghost()
                                }
                            })
                            .child({
                                let button = Button::new("filter-custom").label("Custom").on_click(
                                    move |_, window, cx| {
                                        on_custom_filter(
                                            &KeybindAction::Filter(KeybindFilter::Custom),
                                            window,
                                            cx,
                                        )
                                    },
                                );
                                if state.filter == KeybindFilter::Custom {
                                    button.primary()
                                } else {
                                    button.ghost()
                                }
                            }),
                    ),
            )
            .child(form)
            .child(state.message.as_deref().unwrap_or("").to_string())
            .child(SettingCard::new(
                format!("Shortcuts ({visible_count})"),
                "Select the pencil to edit or the trash icon to delete.",
                bindings,
            )),
    )
}

#[cfg(test)]
mod tests {
    use super::{KeybindFilter, matches_binding, shortcut_from_key};
    use gpui_kit::{KeyDownEvent, Keystroke, Modifiers};

    #[test]
    fn ignores_repeated_and_modifier_only_keys() {
        let event = KeyDownEvent {
            keystroke: Keystroke {
                key: "a".into(),
                key_char: None,
                modifiers: Modifiers {
                    platform: true,
                    shift: true,
                    ..Default::default()
                },
            },
            is_held: false,
            prefer_character_input: false,
        };
        assert_eq!(
            shortcut_from_key(&event).as_deref(),
            Some("SUPER + SHIFT + A")
        );
        assert!(
            shortcut_from_key(&KeyDownEvent {
                is_held: true,
                ..event.clone()
            })
            .is_none()
        );
        assert!(
            shortcut_from_key(&KeyDownEvent {
                keystroke: Keystroke {
                    key: "Shift".into(),
                    ..event.keystroke
                },
                ..event
            })
            .is_none()
        );
    }

    #[test]
    fn search_and_categories_filter_saved_shortcuts() {
        assert!(matches_binding(
            "SUPER + D",
            "noctalia msg panel-toggle launcher",
            KeybindFilter::Noctalia,
            "launcher"
        ));
        assert!(!matches_binding(
            "SUPER + D",
            "noctalia msg panel-toggle launcher",
            KeybindFilter::Custom,
            ""
        ));
        assert!(matches_binding(
            "SUPER + F",
            "hl.dsp.window.fullscreen()",
            KeybindFilter::Hyprland,
            "fullscreen"
        ));
        assert!(!matches_binding(
            "SUPER + F",
            "hl.dsp.window.fullscreen()",
            KeybindFilter::Custom,
            ""
        ));
        assert!(matches_binding(
            "SUPER + Return",
            "kitty",
            KeybindFilter::Custom,
            "return"
        ));
        assert!(!matches_binding(
            "SUPER + Return",
            "kitty",
            KeybindFilter::All,
            "firefox"
        ));
    }
}
