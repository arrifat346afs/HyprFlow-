use gpui_kit::*;
use gpui_kit::component::*;
use super::{page_layout, setting_row};

pub fn render() -> impl IntoElement {
    page_layout(
        "Input",
        "Configure keyboard and mouse settings.",
        v_flex()
            .gap_2()
            .child(setting_row("Keyboard layout", "US"))
            .child(setting_row("Mouse sensitivity", "0"))
            .child(setting_row("Natural scrolling", "Disabled"))
            .child(setting_row("Follow mouse", "Enabled"))
            .child(setting_row("Repeat rate", "25")),
    )
}