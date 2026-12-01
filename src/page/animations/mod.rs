use gpui_kit::*;
use gpui_kit::component::*;
use super::{page_layout, setting_row};

pub fn render() -> impl IntoElement {
    page_layout(
        "Animations",
        "Customize Hyprland animations.",
        v_flex()
            .gap_2()
            .child(setting_row("Animations", "Enabled"))
            .child(setting_row("Window animation", "Enabled"))
            .child(setting_row("Workspace animation", "Enabled"))
            .child(setting_row("Animation curve", "Default")),
    )
}