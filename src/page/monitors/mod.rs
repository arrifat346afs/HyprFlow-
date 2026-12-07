use crate::components::card::SettingCard;
use super::{page_layout, setting_row};
use gpui_kit::component::*;
use gpui_kit::*;

pub fn render(_cx: &App) -> impl IntoElement {
    page_layout(
        "Monitors",
        "Manage connected displays.",
        SettingCard::new(
            "Display details",
            "Current configuration.",
            v_flex()
                .gap_2()
                .child(setting_row("Monitor", "DP-2"))
                .child(setting_row("Resolution", "2560x1440"))
                .child(setting_row("Refresh rate", "100 Hz"))
                .child(setting_row("Scale", "1.0667"))
                .child(setting_row("Position", "0x0"))),
    )
}
