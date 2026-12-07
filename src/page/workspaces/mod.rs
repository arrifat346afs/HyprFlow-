use super::{page_layout, setting_card, setting_row};
use gpui_kit::component::*;
use gpui_kit::*;

pub fn render(cx: &App) -> impl IntoElement {
    page_layout(
        "Workspaces",
        "Manage workspace configuration.",
        setting_card(
            "Workspace settings",
            "Current configuration.",
            v_flex()
                .gap_2()
                .child(setting_row("Default workspace", "1"))
                .child(setting_row("Workspace rules", "Not configured"))
                .child(setting_row("Monitor assignment", "Automatic"))
                .child(setting_row("Persistent workspaces", "Disabled")),
            cx,
        ),
    )
}
