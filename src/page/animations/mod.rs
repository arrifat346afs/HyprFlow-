use crate::components::card::SettingCard;
use std::rc::Rc;

use super::page_layout;
use crate::components::slider::{create_slider, slider_row};
use crate::components::switch::switch_row;
use crate::config::animations::{AnimationsConfig, presets::Preset};
use gpui_kit::base::slider::SliderState;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::switch::Switch;
use gpui_kit::component::*;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

#[derive(Clone)]
pub enum AnimationAction {
    Preset(Preset),
    Advanced(bool),
    ShowLeaf(usize),
    Enabled(bool),
    GlobalEnabled(bool),
    LeafEnabled(usize, bool),
    GlobalCurve(String),
    LeafCurve(usize, String),
    ShowCurve(usize),
}

pub struct AnimationsState {
    pub config: AnimationsConfig,
    pub advanced: bool,
    pub selected_leaf: usize,
    pub selected_curve: usize,
    global_speed: Entity<SliderState>,
    speeds: Vec<Entity<SliderState>>,
    pub styles: Vec<Entity<InputState>>,
    points: Vec<[Entity<SliderState>; 4]>,
}

impl AnimationsState {
    pub fn new(config: AnimationsConfig, window: &mut Window, cx: &mut App) -> Self {
        let global_speed = create_slider(
            0.1,
            config.global.speed.max(10.0),
            config.global.speed,
            0.05,
            cx,
        );
        let speeds = config
            .animations
            .iter()
            .map(|animation| {
                create_slider(0.1, animation.speed.max(10.0), animation.speed, 0.05, cx)
            })
            .collect();
        let styles = config
            .animations
            .iter()
            .map(|animation| {
                cx.new(|cx| {
                    InputState::new(window, cx)
                        .default_value(animation.style.as_deref().unwrap_or(""))
                })
            })
            .collect();
        let points = config
            .curves
            .iter()
            .map(|curve| {
                let min_y = curve.y1.min(curve.y2).min(-0.5);
                let max_y = curve.y1.max(curve.y2).max(1.5);
                [
                    create_slider(0.0, 1.0, curve.x1, 0.01, cx),
                    create_slider(min_y, max_y, curve.y1, 0.01, cx),
                    create_slider(0.0, 1.0, curve.x2, 0.01, cx),
                    create_slider(min_y, max_y, curve.y2, 0.01, cx),
                ]
            })
            .collect();
        Self {
            config,
            advanced: false,
            selected_leaf: 0,
            selected_curve: 0,
            global_speed,
            speeds,
            styles,
            points,
        }
    }

    pub fn to_config(&self, cx: &App) -> AnimationsConfig {
        let mut config = self.config.clone();
        config.global.speed = self.global_speed.read(cx).value().start();
        for (animation, speed) in config.animations.iter_mut().zip(&self.speeds) {
            animation.speed = speed.read(cx).value().start();
        }
        for (curve, points) in config.curves.iter_mut().zip(&self.points) {
            [curve.x1, curve.y1, curve.x2, curve.y2] = points
                .each_ref()
                .map(|point| point.read(cx).value().start());
        }
        config
    }

    pub fn sliders(&self) -> Vec<Entity<SliderState>> {
        std::iter::once(self.global_speed.clone())
            .chain(self.speeds.iter().cloned())
            .chain(self.points.iter().flat_map(|points| points.iter().cloned()))
            .collect()
    }

    pub fn apply(&mut self, action: AnimationAction, window: &mut Window, cx: &mut App) -> bool {
        match action {
            AnimationAction::Preset(preset) => {
                let config = preset.config();
                self.global_speed.update(cx, |slider, cx| {
                    slider.set_value(config.global.speed, window, cx)
                });
                for (slider, animation) in self.speeds.iter().zip(&config.animations) {
                    slider.update(cx, |slider, cx| {
                        slider.set_value(animation.speed, window, cx)
                    });
                }
                for (sliders, curve) in self.points.iter().zip(&config.curves) {
                    for (slider, value) in
                        sliders.iter().zip([curve.x1, curve.y1, curve.x2, curve.y2])
                    {
                        slider.update(cx, |slider, cx| slider.set_value(value, window, cx));
                    }
                }
                for (input, animation) in self.styles.iter().zip(&config.animations) {
                    input.update(cx, |input, cx| {
                        input.set_value(animation.style.as_deref().unwrap_or(""), window, cx)
                    });
                }
                self.config = config;
                debug_assert_eq!(self.to_config(cx), self.config);
                self.selected_curve = 0;
                self.selected_leaf = 0;
                self.advanced = false;
            }
            AnimationAction::Advanced(value) => {
                self.advanced = value;
                return false;
            }
            AnimationAction::ShowLeaf(index) => {
                self.selected_leaf = index;
                return false;
            }
            AnimationAction::Enabled(value) => self.config.enabled = value,
            AnimationAction::GlobalEnabled(value) => self.config.global.enabled = value,
            AnimationAction::LeafEnabled(index, value) => {
                if let Some(animation) = self.config.animations.get_mut(index) {
                    animation.enabled = value;
                }
            }
            AnimationAction::GlobalCurve(name) => self.config.global.bezier = name,
            AnimationAction::LeafCurve(index, name) => {
                if let Some(animation) = self.config.animations.get_mut(index) {
                    animation.bezier = name;
                }
            }
            AnimationAction::ShowCurve(index) => {
                self.selected_curve = index;
                return false;
            }
        }
        true
    }
}

pub fn render(
    state: &AnimationsState,
    on_change: impl Fn(&AnimationAction, &mut Window, &mut App) + 'static,
    load_error: Option<&str>,
    error: Option<&str>,
    cx: &App,
) -> AnyElement {
    if let Some(load_error) = load_error {
        return page_layout(
            "Animations",
            "Choose a preset or tune its details.",
            SettingCard::new(
                "Animation file",
                load_error,
                div().child("The existing file was left unchanged.")),
        )
        .into_any_element();
    }

    let on_change = Rc::new(on_change);
    let config = state.to_config(cx);
    let selected_curve = state.selected_curve.min(config.curves.len() - 1);
    let curve = &config.curves[selected_curve];
    let points = &state.points[selected_curve];
    let curve_names: Vec<String> = std::iter::once("default".to_string())
        .chain(config.curves.iter().map(|curve| curve.name.clone()))
        .collect();
    let selected_leaf = state
        .selected_leaf
        .min(config.animations.len().saturating_sub(1));
    let active_preset = Preset::ALL
        .into_iter()
        .find(|preset| config == preset.config());

    let leaf_card = if let Some(animation) = config.animations.get(selected_leaf) {
        let on_toggle = on_change.clone();
        SettingCard::new(
            animation.leaf.clone(),
            "Adjust this animation only.",
            v_flex()
                .gap_4()
                .child(switch_row(
                    "Enabled",
                    Switch::new(format!("animation-enabled-{selected_leaf}"))
                        .checked(animation.enabled)
                        .on_change(move |value, window, cx| {
                            on_toggle(
                                &AnimationAction::LeafEnabled(selected_leaf, *value),
                                window,
                                cx,
                            )
                        }),
                ))
                .child(slider_row(
                    "Speed (100 ms units)",
                    &state.speeds[selected_leaf],
                    cx,
                ))
                .child(curve_choices(
                    "Curve",
                    &animation.leaf,
                    &animation.bezier,
                    &curve_names,
                    on_change.clone(),
                    Some(selected_leaf),
                ))
                .child(
                    v_flex()
                        .gap_2()
                        .child(div().font_semibold().child("Style"))
                        .child(
                            Input::new(&state.styles[selected_leaf])
                                .aria_label(format!("{} style", animation.leaf))
                                .w_full(),
                        ),
                ))
        .into_any_element()
    } else {
        div().into_any_element()
    };

    page_layout(
        "Animations",
        "Choose a preset or tune its details.",
        v_flex()
            .gap_5()
            .when(error.is_some(), |this| {
                this.child(
                    div()
                        .text_color(cx.theme().danger)
                        .child(error.unwrap_or_default().to_string()),
                )
            })
            .child(
                h_flex()
                    .gap_2()
                    .child({
                        let on_change = on_change.clone();
                        let button = Button::new("animation-presets-tab")
                            .label("Presets")
                            .on_click(move |_, window, cx| {
                                on_change(&AnimationAction::Advanced(false), window, cx)
                            });
                        if !state.advanced {
                            button.primary()
                        } else {
                            button.ghost()
                        }
                    })
                    .child({
                        let on_change = on_change.clone();
                        let button = Button::new("animation-advanced-tab")
                            .label("Advanced")
                            .on_click(move |_, window, cx| {
                                on_change(&AnimationAction::Advanced(true), window, cx)
                            });
                        if state.advanced {
                            button.primary()
                        } else {
                            button.ghost()
                        }
                    }),
            )
            .when(!state.advanced, |this| {
                this.child(
                    v_flex()
                        .gap_4()
                        .child(div().text_color(cx.theme().muted_foreground).child(format!(
                            "Current: {}",
                            active_preset.map_or("Custom", Preset::label)
                        )))
                        .children(Preset::ALL.into_iter().map(|preset| {
                            let on_change = on_change.clone();
                            let active = config == preset.config();
                            SettingCard::new(
                                preset.label(),
                                preset.description(),
                                h_flex()
                                    .w_full()
                                    .justify_between()
                                    .items_center()
                                    .child(
                                        div()
                                            .text_sm()
                                            .text_color(cx.theme().muted_foreground)
                                            .child(if active {
                                                "Selected"
                                            } else {
                                                "Apply to all animations"
                                            }),
                                    )
                                    .child({
                                        let button =
                                            Button::new(format!("preset-{}", preset.label()))
                                                .label(if active {
                                                    "Active"
                                                } else {
                                                    "Apply preset"
                                                })
                                                .on_click(move |_, window, cx| {
                                                    on_change(
                                                        &AnimationAction::Preset(preset),
                                                        window,
                                                        cx,
                                                    )
                                                });
                                        if active {
                                            button.primary()
                                        } else {
                                            button.ghost()
                                        }
                                    }))
                        })),
                )
            })
            .when(state.advanced, |this| {
                this.child(SettingCard::new(
                    "Global animation",
                    "The base timing for the selected preset.",
                    v_flex()
                        .gap_4()
                        .child(switch_row(
                            "Animations",
                            Switch::new("animations-enabled")
                                .checked(config.enabled)
                                .on_change({
                                    let on_change = on_change.clone();
                                    move |value, window, cx| {
                                        on_change(&AnimationAction::Enabled(*value), window, cx)
                                    }
                                }),
                        ))
                        .child(switch_row(
                            "Global rule",
                            Switch::new("global-animation-enabled")
                                .checked(config.global.enabled)
                                .on_change({
                                    let on_change = on_change.clone();
                                    move |value, window, cx| {
                                        on_change(
                                            &AnimationAction::GlobalEnabled(*value),
                                            window,
                                            cx,
                                        )
                                    }
                                }),
                        ))
                        .child(slider_row(
                            "Global speed (100 ms units)",
                            &state.global_speed,
                            cx,
                        ))
                        .child(curve_choices(
                            "Global curve",
                            "global",
                            &config.global.bezier,
                            &curve_names,
                            on_change.clone(),
                            None,
                        ))))
                .child(SettingCard::new(
                    "Curve editor",
                    "Edit a curve used by the selected preset.",
                    v_flex()
                        .gap_4()
                        .child(h_flex().flex_wrap().gap_2().children(
                            config.curves.iter().enumerate().map(|(index, curve)| {
                                let on_change = on_change.clone();
                                let button = Button::new(format!("curve-tab-{index}"))
                                    .label(curve.name.clone())
                                    .on_click(move |_, window, cx| {
                                        on_change(&AnimationAction::ShowCurve(index), window, cx)
                                    });
                                if index == selected_curve {
                                    button.primary()
                                } else {
                                    button.ghost()
                                }
                            }),
                        ))
                        .child(curve_preview(curve.x1, curve.y1, curve.x2, curve.y2, cx))
                        .child(slider_row("X1", &points[0], cx))
                        .child(slider_row("Y1", &points[1], cx))
                        .child(slider_row("X2", &points[2], cx))
                        .child(slider_row("Y2", &points[3], cx))))
                .child(SettingCard::new(
                    "Individual animations",
                    "Choose one animation to adjust.",
                    h_flex().flex_wrap().gap_2().children(
                        config
                            .animations
                            .iter()
                            .enumerate()
                            .map(|(index, animation)| {
                                let on_change = on_change.clone();
                                let button = Button::new(format!("leaf-tab-{index}"))
                                    .label(animation.leaf.clone())
                                    .on_click(move |_, window, cx| {
                                        on_change(&AnimationAction::ShowLeaf(index), window, cx)
                                    });
                                if index == selected_leaf {
                                    button.primary()
                                } else {
                                    button.ghost()
                                }
                            }),
                    )))
                .child(leaf_card)
            }),
    )
    .into_any_element()
}

fn curve_choices(
    label: &'static str,
    id: &str,
    current: &str,
    curves: &[String],
    on_change: Rc<impl Fn(&AnimationAction, &mut Window, &mut App) + 'static>,
    index: Option<usize>,
) -> impl IntoElement {
    let id = id.to_string();
    v_flex()
        .gap_2()
        .child(div().font_semibold().child(label))
        .child(
            h_flex()
                .flex_wrap()
                .gap_2()
                .children(curves.iter().map(move |name| {
                    let on_change = on_change.clone();
                    let name = name.clone();
                    let selected = current == name;
                    let button = Button::new(format!("{id}-curve-{name}"))
                        .label(name.clone())
                        .on_click(move |_, window, cx| match index {
                            Some(index) => on_change(
                                &AnimationAction::LeafCurve(index, name.clone()),
                                window,
                                cx,
                            ),
                            None => {
                                on_change(&AnimationAction::GlobalCurve(name.clone()), window, cx)
                            }
                        });
                    if selected {
                        button.primary()
                    } else {
                        button.ghost()
                    }
                })),
        )
}

fn curve_preview(x1: f32, y1: f32, x2: f32, y2: f32, cx: &App) -> impl IntoElement {
    let line = cx.theme().foreground;
    let guide = cx.theme().border;
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let x = |value: f32| bounds.origin.x + bounds.size.width * value;
            let y = |value: f32| bounds.origin.y + bounds.size.height * ((1.5 - value) / 2.0);
            let mut axes = PathBuilder::stroke(px(1.0));
            axes.move_to(point(x(0.0), y(1.0)));
            axes.line_to(point(x(1.0), y(1.0)));
            axes.move_to(point(x(0.0), y(0.0)));
            axes.line_to(point(x(1.0), y(0.0)));
            if let Ok(path) = axes.build() {
                window.paint_path(path, guide);
            }
            let mut path = PathBuilder::stroke(px(2.0));
            path.move_to(point(x(0.0), y(0.0)));
            path.cubic_bezier_to(
                point(x(1.0), y(1.0)),
                point(x(x1), y(y1)),
                point(x(x2), y(y2)),
            );
            if let Ok(path) = path.build() {
                window.paint_path(path, line);
            }
        },
    )
    .w_full()
    .h(px(180.0))
}
