use super::page_layout;
use crate::components::card::SettingCard;

use crate::components::slider::{create_slider, slider_row};
use crate::components::switch::switch_row;
use crate::config::decoration::DecorationConfig;
use crate::config::options::{self, OptionValue};
use gpui_kit::component::switch::Switch;
use gpui_kit::component::*;
use gpui_kit::{base::slider::SliderState, *};

pub struct DecorationState {
    pub load_error: Option<String>,
    rounding: Entity<SliderState>,
    pub blur: bool,
    blur_size: Entity<SliderState>,
    blur_passes: Entity<SliderState>,
    blur_vibrancy: Entity<SliderState>,
    blur_noise: Entity<SliderState>,
    pub blur_ignore_opacity: bool,
    pub blur_new_optimizations: bool,
    pub shadows: bool,
    active_opacity: Entity<SliderState>,
    inactive_opacity: Entity<SliderState>,
}

impl DecorationState {
    pub fn load(cx: &mut App) -> Self {
        match DecorationConfig::load() {
            Ok(config) => Self::new(&config, cx),
            Err(error) => {
                let mut state = Self::new(&DecorationConfig::default(), cx);
                state.load_error = Some(error.to_string());
                state
            }
        }
    }
    pub fn rounding_value(&self, cx: &App) -> f32 {
        self.rounding.read(cx).value().start()
    }

    pub fn new(config: &DecorationConfig, cx: &mut App) -> Self {
        Self {
            load_error: None,
            rounding: create_slider(0.0, config.rounding.max(30.0), config.rounding, 1.0, cx),
            blur: config.blur,
            blur_size: create_slider(
                0.0,
                (config.blur_size as f32).max(20.0),
                config.blur_size as f32,
                1.0,
                cx,
            ),
            blur_passes: create_slider(
                0.0,
                (config.blur_passes as f32).max(10.0),
                config.blur_passes as f32,
                1.0,
                cx,
            ),
            blur_vibrancy: create_slider(0.0, 1.0, config.blur_vibrancy, 0.01, cx),
            blur_noise: create_slider(0.0, 1.0, config.blur_noise, 0.005, cx),
            blur_ignore_opacity: config.blur_ignore_opacity,
            blur_new_optimizations: config.blur_new_optimizations,
            shadows: config.shadows,
            active_opacity: create_slider(0.0, 1.0, config.active_opacity, 0.01, cx),
            inactive_opacity: create_slider(0.0, 1.0, config.inactive_opacity, 0.01, cx),
        }
    }
    pub fn to_config(&self, cx: &App) -> DecorationConfig {
        DecorationConfig {
            rounding: self.rounding.read(cx).value().start(),
            blur: self.blur,
            blur_size: self.blur_size.read(cx).value().start().round() as u32,
            blur_passes: self.blur_passes.read(cx).value().start().round() as u32,
            blur_vibrancy: self.blur_vibrancy.read(cx).value().start(),
            blur_noise: self.blur_noise.read(cx).value().start(),
            blur_ignore_opacity: self.blur_ignore_opacity,
            blur_new_optimizations: self.blur_new_optimizations,
            shadows: self.shadows,
            active_opacity: self.active_opacity.read(cx).value().start(),
            inactive_opacity: self.inactive_opacity.read(cx).value().start(),
        }
    }

    pub fn save(&self, key: &str, cx: &App) -> std::io::Result<()> {
        let config = self.to_config(cx);
        let value = match key {
            "decoration.rounding" => OptionValue::Number(config.rounding),
            "decoration.blur.size" => OptionValue::Number(config.blur_size as f32),
            "decoration.blur.passes" => OptionValue::Number(config.blur_passes as f32),
            "decoration.blur.vibrancy" => OptionValue::Number(config.blur_vibrancy),
            "decoration.blur.noise" => OptionValue::Number(config.blur_noise),
            "decoration.active_opacity" => OptionValue::Number(config.active_opacity),
            "decoration.inactive_opacity" => OptionValue::Number(config.inactive_opacity),
            "decoration.blur.enabled" => OptionValue::Boolean(config.blur),
            "decoration.blur.ignore_opacity" => OptionValue::Boolean(config.blur_ignore_opacity),
            "decoration.blur.new_optimizations" => {
                OptionValue::Boolean(config.blur_new_optimizations)
            }
            "decoration.shadow.enabled" => OptionValue::Boolean(config.shadows),
            _ => return Err(std::io::Error::other("Unknown decoration setting")),
        };
        options::save("decoration.lua", key, &value)
    }
    pub fn slider(&self) -> Vec<(&'static str, Entity<SliderState>)> {
        vec![
            ("decoration.rounding", self.rounding.clone()),
            ("decoration.blur.size", self.blur_size.clone()),
            ("decoration.blur.passes", self.blur_passes.clone()),
            ("decoration.blur.vibrancy", self.blur_vibrancy.clone()),
            ("decoration.blur.noise", self.blur_noise.clone()),
            ("decoration.active_opacity", self.active_opacity.clone()),
            ("decoration.inactive_opacity", self.inactive_opacity.clone()),
        ]
    }
}

pub fn render(
    state: &DecorationState,
    on_blur: impl Fn(&bool, &mut Window, &mut App) + 'static,
    on_blur_ignore_opacity: impl Fn(&bool, &mut Window, &mut App) + 'static,
    on_blur_new_optimizations: impl Fn(&bool, &mut Window, &mut App) + 'static,
    on_shadows: impl Fn(&bool, &mut Window, &mut App) + 'static,
    cx: &mut App,
) -> impl IntoElement {
    page_layout(
        "Decoration",
        "Customize window appearance.",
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
                        "Window appearance",
                        "Shape and opacity of windows.",
                        v_flex()
                            .gap_5()
                            .child(slider_row("Rounding", &state.rounding, cx))
                            .child(slider_row("Active opacity", &state.active_opacity, cx))
                            .child(slider_row("Inactive opacity", &state.inactive_opacity, cx)),
                    ))
                    .child(SettingCard::new(
                        "Shadows",
                        "Window shadow effects.",
                        switch_row(
                            "Shadows",
                            Switch::new("shadows")
                                .checked(state.shadows)
                                .on_change(on_shadows),
                        ),
                    )),
            )
            .child(
                v_flex().flex_1().min_w_0().gap_5().child(SettingCard::new(
                    "Blur",
                    "Control background blur.",
                    v_flex()
                        .gap_5()
                        .child(switch_row(
                            "Blur",
                            Switch::new("blur").checked(state.blur).on_change(on_blur),
                        ))
                        .child(slider_row("Blur size", &state.blur_size, cx))
                        .child(slider_row("Blur passes", &state.blur_passes, cx))
                        .child(slider_row("Blur vibrancy", &state.blur_vibrancy, cx))
                        .child(slider_row("Blur noise", &state.blur_noise, cx))
                        .child(switch_row(
                            "Blur ignore opacity",
                            Switch::new("blur-ignore-opacity")
                                .checked(state.blur_ignore_opacity)
                                .on_change(on_blur_ignore_opacity),
                        ))
                        .child(switch_row(
                            "Blur new optimizations",
                            Switch::new("blur-new-optimizations")
                                .checked(state.blur_new_optimizations)
                                .on_change(on_blur_new_optimizations),
                        )),
                )),
            ),
    )
}
/*  */
