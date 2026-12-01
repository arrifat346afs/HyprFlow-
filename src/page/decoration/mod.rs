use gpui_kit::{base::slider::SliderState, *};
use gpui_kit::component::*;
use super::page_layout;


use crate::components::slider::{
    create_slider, slider_row,
};

pub struct DecorationState {
    rounding: Entity<SliderState>,
    blur: Entity<SliderState>,
    shadows: Entity<SliderState>,
    active_opacity: Entity<SliderState>,
    inactive_opacity: Entity<SliderState>,
}

impl DecorationState {
    pub fn new(cx: &mut App) -> Self {
        Self {
            rounding: create_slider(
                0., 30., 10., 1., cx
            ),
            blur: create_slider(
                0., 1., 1., 1., cx
            ),
            shadows: create_slider(
                0., 1., 1., 1., cx
            ),
            active_opacity: create_slider(
                0., 1., 1., 0.01, cx
            ),
            inactive_opacity: create_slider(
                0., 1., 0.9, 0.01, cx
            ),
        }
    }
}


pub fn render(
    state: &DecorationState,
    cx: &App,
) -> impl IntoElement {
    page_layout(
        "Decoration",
        "Customize window appearance.",
        v_flex()
            .gap_2()
            .child(slider_row(
                "Rounding", &state.rounding, cx
            ))
            .child(slider_row(
                "Blur", &state.blur, cx
            ))
            .child(slider_row(
                "Shadows", &state.shadows, cx
            ))
            .child(slider_row(
                "Active opacity", &state.active_opacity, cx
            ))
            .child(slider_row(
                "Inactive opacity", &state.inactive_opacity, cx
            )),
    )
}