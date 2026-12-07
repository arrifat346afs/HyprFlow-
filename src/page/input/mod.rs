use super::{page_layout, setting_card, setting_row};
use gpui_kit::component::*;
use gpui_kit::*;

pub fn render(cx: &App) -> impl IntoElement {
    page_layout(
        "Input",
        "Configure keyboard and mouse settings.",
        setting_card(
            "Input settings",
            "Current configuration.",
            v_flex()
                .gap_2()
                .child(setting_row("Keyboard layout", "US"))
                .child(setting_row("Mouse sensitivity", "0"))
                .child(setting_row("Natural scrolling", "Disabled"))
                .child(setting_row("Follow mouse", "Enabled"))
                .child(setting_row("Repeat rate", "25")),
            cx,
        ),
    )
}
