use gpui_kit::*;
use gpui_kit::component::*;
use super::{page_layout, setting_row};

pub fn render() -> impl IntoElement {
    page_layout(
        "General",
        "Configure general window settings.",
        v_flex()
            .gap_2()
            .child(setting_row("Border size", "2"))
            .child(setting_row("Inner gaps", "5"))
            .child(setting_row("Outer gaps", "10"))
            .child(setting_row("Layout", "Dwindle")),
    )
}