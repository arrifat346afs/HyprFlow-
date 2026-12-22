use gpui_kit::component::*;
use gpui_kit::*;

pub mod animations;
pub mod appearance;
pub mod decoration;
pub mod general;
pub mod input;
pub mod keybinds;
pub mod monitors;
pub mod window_rules;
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
