use crate::components::card::SettingCard;
use super::{page_layout, setting_row};
use gpui_kit::component::*;
use gpui_kit::*;

pub fn render(_cx: &App) -> impl IntoElement {
    page_layout(
        "Layout",
        "Manage workspace layout configuration.",
        SettingCard::new(
            "Workspace settings",
            "Current configuration.",
            v_flex()
                .gap_2()
                .child(setting_row("Default workspace", "1"))
                .child(setting_row("Workspace rules", "Not configured"))
                .child(setting_row("Monitor assignment", "Automatic"))
                .child(setting_row("Persistent workspaces", "Disabled"))),
    )
}
