use crate::components::card::SettingCard;
use crate::components::slider::{create_slider, slider_row};
use crate::config::general::GeneralConfig;
use crate::config::manager::write_config;
use gpui_kit::base::slider::SliderState;
use gpui_kit::{App, Entity, IntoElement, ParentElement, Styled, component::*, div, px};

use super::page_layout;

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
    pub fn save(&self, cx: &App) -> std::io::Result<()> {
        let config = self.to_config(cx);
        let lua = config.to_lua();
        write_config("general.lua", &lua)
    }
    pub fn slider(&self) -> Vec<Entity<SliderState>> {
        vec![
            self.inner_gap.clone(),
            self.outer_gap.clone(),
            self.border_size.clone(),
        ]
    }
}

pub fn render(state: &GeneralState, rounding: f32, cx: &App) -> impl IntoElement {
    let config = state.to_config(cx);
    page_layout(
        "General",
        "Configure general window settings.",
        h_flex()
            .w_full()
            .items_start()
            .gap_5()
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap_5()
                    .child(SettingCard::new(
                        "Window spacing",
                        "Control the gaps between tiled windows.",
                        v_flex()
                            .gap_5()
                            .child(slider_row("Inner gap", &state.inner_gap, cx))
                            .child(slider_row("Outer gap", &state.outer_gap, cx))))
                    .child(SettingCard::new(
                        "Borders",
                        "Configure window borders.",
                        slider_row("Border size", &state.border_size, cx))),
            )
            .child(
                v_flex().flex_1().min_w_0().gap_5().child(SettingCard::new(
                    "Tiling preview",
                    "Updates as you adjust gaps, borders, and rounding.",
                    h_flex()
                        .w_full()
                        .h(px(190.0))
                        // Match the existing Lua mapping of these two slider values.
                        .gap(px(config.outer_gap))
                        .p(px(config.inner_gap))
                        .rounded_lg()
                        .border_1()
                        .border_color(cx.theme().border)
                        .bg(cx.theme().background)
                        .child(
                            div()
                                .flex_1()
                                .h_full()
                                .rounded(px(rounding))
                                .border(px(config.border_size))
                                .border_color(cx.theme().border)
                                .bg(cx.theme().group_box)
                                .p_3()
                                .child("Files"),
                        )
                        .child(
                            div()
                                .flex_1()
                                .h_full()
                                .rounded(px(rounding))
                                .border(px(config.border_size))
                                .border_color(cx.theme().border)
                                .bg(cx.theme().group_box)
                                .p_3()
                                .child("Terminal"),
                        ))),
            ),
    )
}
