use gpui_kit::*;
use gpui_kit::component::*;
use super::{page_layout, setting_row};

pub fn render() -> impl IntoElement {
    page_layout(
        "Monitors",
        "Manage connected displays.",
        v_flex()
            .gap_2()
            .child(setting_row("Monitor", "DP-2"))
            .child(setting_row("Resolution", "2560x1440"))
            .child(setting_row("Refresh rate", "100 Hz"))
            .child(setting_row("Scale", "1.0667"))
            .child(setting_row("Position", "0x0")),
    )
}