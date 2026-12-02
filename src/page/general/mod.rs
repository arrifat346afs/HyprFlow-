use gpui_kit::{ base::slider::SliderState, * };
use gpui_kit::component::*;
use crate::components::slider::{create_slider, slider_row};

use super::{ page_layout };

pub struct GeneralState {
    inner_gap: Entity<SliderState>,
    outer_gap: Entity<SliderState>,
    border_size: Entity<SliderState>,
}

pub struct GeneralConfig {
    pub inner_gap: f32,
    pub outer_gap: f32,
    pub border_size: f32,
}

impl GeneralState {
    pub fn new(config: &GeneralConfig, cx: &mut App) -> Self {
        Self {
            inner_gap: create_slider(0.0, 10.0, config.inner_gap, 1.0, cx),
            outer_gap: create_slider(0.0, 10.0, config.outer_gap, 1.0, cx),
            border_size: create_slider(0.0, 10.0, config.border_size, 1.0, cx),
        }
    }
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            inner_gap: 5.0,
            outer_gap: 5.0,
            border_size: 2.0,
        }
    }
}



pub fn render(
    state: &GeneralState,
    cx: &App,
) -> impl IntoElement {
    page_layout(
        "General",
        "Configure general window settings.",
        v_flex()
            .gap_2()
            .child(slider_row("inner gap", &state.inner_gap, cx))
            .child(slider_row("outer gap", &state.outer_gap, cx))
            .child(slider_row("border size",&state.border_size, cx))
    )
}
