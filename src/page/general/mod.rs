use gpui_kit::base::slider::SliderState;
use gpui_kit::{ App, Entity, IntoElement, ParentElement, Styled, component::* };
use crate::components::slider::{ create_slider, slider_row };
use crate::config::general::{ GeneralConfig };
use crate::config::manager::write_config;

use super::{ page_layout };

pub struct GeneralState {
    pub(crate) inner_gap: Entity<SliderState>,
    pub(crate) outer_gap: Entity<SliderState>,
    pub(crate) border_size: Entity<SliderState>,
}

impl GeneralState {
    pub fn new(config: &GeneralConfig, cx: &mut App) -> Self {
        Self {
            inner_gap: create_slider(0.0, 10.0, config.inner_gap, 1.0, cx),
            outer_gap: create_slider(0.0, 10.0, config.outer_gap, 1.0, cx),
            border_size: create_slider(0.0, 10.0, config.border_size, 1.0, cx),
        }
    }
    pub fn to_config(&self, cx: &App) -> GeneralConfig {
        GeneralConfig {
            inner_gap: self.inner_gap.read(cx).value().start(),
            outer_gap: self.outer_gap.read(cx).value().start(),
            border_size: self.border_size.read(cx).value().start(),
        }
    }
    pub fn save(&self, cx: &App)-> std::io::Result<()> {
        let config = self.to_config(cx);
        let lua = config.to_lua();
        write_config("general.lua", &lua)
    }
    pub fn slider(&self)-> Vec<Entity<SliderState>> {
        vec![
            self.inner_gap.clone(),
            self.outer_gap.clone(),
            self.border_size.clone(),
        ]
    }
}

pub fn render(state: &GeneralState, cx: &App) -> impl IntoElement {
    page_layout(
        "General",
        "Configure general window settings.",
        v_flex()
            .gap_2()
            .child(slider_row("inner gap", &state.inner_gap, cx))
            .child(slider_row("outer gap", &state.outer_gap, cx))
            .child(slider_row("border size", &state.border_size, cx))
    )
}
