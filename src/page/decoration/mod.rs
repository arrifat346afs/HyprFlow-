use gpui_kit::{ base::slider::SliderState, * };
use gpui_kit::component::*;
use super::page_layout;

use crate::components::slider::{ create_slider, slider_row };

pub struct DecorationState {
    rounding: Entity<SliderState>,
    blur: Entity<SliderState>,
    shadows: Entity<SliderState>,
    active_opacity: Entity<SliderState>,
    inactive_opacity: Entity<SliderState>,
}

pub struct DecorationConfig {
    pub rounding: f32,
    pub blur: f32,
    pub shadows: f32,
    pub active_opacity: f32,
    pub inactive_opacity: f32,
}

impl Default for DecorationConfig {
    fn default() -> Self {
        Self {
            rounding: 10.0,
            blur: 1.0,
            shadows: 1.0,
            active_opacity: 1.0,
            inactive_opacity: 0.9,
        }
    }
}

impl DecorationState {
    pub fn new(config: &DecorationConfig, cx: &mut App) -> Self {
        Self {
            rounding: create_slider(0.0, 30.0, config.rounding, 1.0, cx),
            blur: create_slider(0.0, 1.0, config.blur, 1.0, cx),
            shadows: create_slider(0.0, 1.0, config.shadows, 1.0, cx),
            active_opacity: create_slider(0.0, 1.0, config.active_opacity, 0.01, cx),
            inactive_opacity: create_slider(0.0, 1.0, config.inactive_opacity, 0.01, cx),
        }
    }
}

pub fn render(state: &DecorationState, cx: &App) -> impl IntoElement {
    page_layout(
        "Decoration",
        "Customize window appearance.",
        v_flex()
            .gap_2()
            .child(slider_row("Rounding", &state.rounding, cx))
            .child(slider_row("Blur", &state.blur, cx))
            .child(slider_row("Shadows", &state.shadows, cx))
            .child(slider_row("Active opacity", &state.active_opacity, cx))
            .child(slider_row("Inactive opacity", &state.inactive_opacity, cx))
    )
}
