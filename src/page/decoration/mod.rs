use gpui_kit::*;
use gpui_kit::component::*;
use super::{page_layout, setting_row};

pub fn render() -> impl IntoElement {
    page_layout(
        "Decoration",
        "Customize window appearance.",
        v_flex()
            .gap_2()
            .child(setting_row("Rounding", "10"))
            .child(setting_row("Blur", "Enabled"))
            .child(setting_row("Shadows", "Enabled"))
            .child(setting_row("Active opacity", "1.0"))
            .child(setting_row("Inactive opacity", "0.9")),
    )
}