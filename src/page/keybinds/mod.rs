
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::button::Button;
use gpui_kit::component::*;
use gpui_kit::*;


pub fn render(
    show_form: bool,
    command_input: &Entity<InputState>,
    on_toggle: impl Fn(&bool, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let content = if show_form {
        v_flex()
            .gap_3()
            .child("Key: No shortcut recorded")
            .child(Input::new(command_input).aria_label("Command").w_full())
            .child(
                Button::new("cancel-keybind")
                    .label("Cancel")
                    .on_click(move |_, window, cx| on_toggle(&false, window, cx))
            )
            .into_any_element()
    } else {
        Button::new("new keybind")
            .label("new keybind")
            .on_click(move |_, window, cx| on_toggle(&true, window, cx))
            .into_any_element()
    };
    super::page_layout("keybind", "manage your keybinds", content)
}
