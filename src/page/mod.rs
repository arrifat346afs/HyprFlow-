use gpui_kit::*;
use gpui_kit::component::*;

pub mod general;
pub mod monitors;
pub mod decoration;
pub mod animations;
pub mod keybinds;
pub mod input;
pub mod workspaces;

pub fn page_layout(
    title: &'static str,
    description: &'static str,
    content: impl IntoElement
) -> impl IntoElement {
    v_flex()
        .size_full()
        .p_6()
        .gap_4()
        .child(div().text_2xl().font_semibold().child(title))
        .child(description)
        .child(content)
}

pub fn setting_row(label: &'static str, value: &'static str) -> impl IntoElement {
    h_flex().w_full().justify_between().items_center().p_3().child(label).child(value)
}
