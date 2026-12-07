use super::{page_layout, setting_card, setting_row};
use gpui_kit::component::*;
use gpui_kit::*;

pub fn render(cx: &App) -> impl IntoElement {
    page_layout(
        "Animations",
        "Customize Hyprland animations.",
        setting_card(
            "Animation settings",
            "Current configuration.",
            v_flex()
                .gap_2()
                .child(setting_row("Animations", "Enabled"))
                .child(setting_row("Window animation", "Enabled"))
                .child(setting_row("Workspace animation", "Enabled"))
                .child(setting_row("Animation curve", "Default")),
            cx,
        ),
    )
}
