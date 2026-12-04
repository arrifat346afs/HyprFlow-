use gpui_kit::*;
use gpui_kit::component::*;
use gpui_kit::component::switch::Switch;

pub fn switch_row(
    label: &'static str,
    switch: Switch,
) -> impl IntoElement {
    h_flex()
        .w_full()
        .items_center()
        .justify_between()
        .child(label)
        .child(switch)
}