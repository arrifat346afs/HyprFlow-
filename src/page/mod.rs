use gpui_kit::component::*;
use gpui_kit::*;

pub mod animations;
pub mod decoration;
pub mod general;
pub mod window_rules;
pub mod keybinds;
pub mod monitors;
pub mod workspaces;

pub fn page_layout(
    title: &'static str,
    description: &'static str,
    content: impl IntoElement,
) -> impl IntoElement {
    v_flex()
        .w_full()
        .p_8()
        .gap_6()
        .child(
            v_flex()
                .gap_1()
                .child(div().text_3xl().font_semibold().child(title))
                .child(div().text_base().child(description)),
        )
        .child(content)
}

pub fn setting_row(label: &'static str, value: &'static str) -> impl IntoElement {
    h_flex()
        .w_full()
        .justify_between()
        .items_center()
        .py_3()
        .child(label)
        .child(value)
}
