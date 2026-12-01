use gpui_kit::*;
use gpui_kit::component::*;
use super::{page_layout, setting_row};

pub fn render() -> impl IntoElement {
    page_layout(
        "Workspaces",
        "Manage workspace configuration.",
        v_flex()
            .gap_2()
            .child(setting_row("Default workspace", "1"))
            .child(setting_row("Workspace rules", "Not configured"))
            .child(setting_row("Monitor assignment", "Automatic"))
            .child(setting_row("Persistent workspaces", "Disabled")),
    )
}