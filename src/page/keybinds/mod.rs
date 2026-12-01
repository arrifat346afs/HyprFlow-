use gpui_kit::*;
use gpui_kit::component::*;
use super::{page_layout, setting_row};

pub fn render() -> impl IntoElement {
    page_layout(
        "Keybinds",
        "Manage keyboard shortcuts.",
        v_flex()
            .gap_2()
            .child(setting_row("Open terminal", "SUPER + Q"))
            .child(setting_row("Close window", "SUPER + C"))
            .child(setting_row("File manager", "SUPER + E"))
            .child(setting_row("App launcher", "SUPER + R"))
            .child(setting_row("Toggle floating", "SUPER + V")),
    )
}