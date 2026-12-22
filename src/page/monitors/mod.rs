use crate::{
    components::card::SettingCard,
    config::monitors::{self, Monitor},
};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::popover::Popover;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::switch::Switch;
use gpui_kit::component::*;
use gpui_kit::*;

use super::page_layout;

pub struct MonitorsState {
    pub monitors: Vec<Monitor>,
    pub message: Option<String>,
    pub open: Option<String>,
    pub selected: Option<String>,
    pub use_model: bool,
    pub on_demand: std::collections::HashSet<String>,
}

impl MonitorsState {
    pub fn new() -> Self {
        let mut state = Self {
            monitors: Vec::new(),
            message: None,
            open: None,
            selected: None,
            use_model: false,
            on_demand: Default::default(),
        };
        state.refresh();
        state
    }

    pub fn refresh(&mut self) {
        match monitors::list() {
            Ok(monitors) => {
                self.monitors = monitors;
                if self
                    .selected
                    .as_ref()
                    .is_none_or(|name| !self.monitors.iter().any(|monitor| &monitor.name == name))
                {
                    self.selected = self
                        .monitors
                        .iter()
                        .find(|monitor| !monitor.disabled)
                        .or_else(|| self.monitors.first())
                        .map(|monitor| monitor.name.clone());
                }
                self.message = None;
            }
            Err(error) => {
                self.monitors.clear();
                self.open = None;
                self.message = Some(format!("Could not load monitors: {error}"));
            }
        }
    }
}

#[derive(Clone)]
pub enum MonitorAction {
    Refresh,
    Select(String),
    Format(bool),
    Open(String, bool),
    Setting(String, MonitorSetting),
}

#[derive(Clone)]
pub enum MonitorSetting {
    Mode(String),
    Scale(f64),
    Transform(u64),
    Vrr(u8),
    Disabled(bool),
    Move(i64, i64),
}

pub fn render(
    state: &MonitorsState,
    on_action: impl Fn(&MonitorAction, &mut Window, &mut App) + 'static,
    cx: &App,
) -> impl IntoElement {
    let on_action = std::rc::Rc::new(on_action);
    let refresh = on_action.clone();
    let format_name = on_action.clone();
    let format_model = on_action.clone();
    let mut content = v_flex().gap_4()
        .child(h_flex().w_full().justify_between().items_center()
            .child(v_flex().gap_1()
                .child(div().text_lg().font_semibold().child("Monitor Configuration"))
                .child(div().text_sm().text_color(cx.theme().muted_foreground)
                    .child("Arrange displays and configure resolution, refresh rate, and VRR")))
            .child(v_flex().gap_1().child("Config Format")
                .child(h_flex().gap_1()
                    .child(if state.use_model {
                        Button::new("monitor-format-name").label("Name").on_click(move |_, window, cx| format_name(&MonitorAction::Format(false), window, cx)).ghost()
                    } else {
                        Button::new("monitor-format-name").label("Name").on_click(move |_, window, cx| format_name(&MonitorAction::Format(false), window, cx)).primary()
                    })
                    .child(if state.use_model {
                        Button::new("monitor-format-model").label("Model").on_click(move |_, window, cx| format_model(&MonitorAction::Format(true), window, cx)).primary()
                    } else {
                        Button::new("monitor-format-model").label("Model").on_click(move |_, window, cx| format_model(&MonitorAction::Format(true), window, cx)).ghost()
                    }))))
        .child(Button::new("refresh-monitors").label("Refresh displays").on_click(move |_, window, cx| refresh(&MonitorAction::Refresh, window, cx)));

    if let Some(message) = &state.message {
        content = content.child(
            div()
                .text_sm()
                .text_color(cx.theme().muted_foreground)
                .child(message.clone()),
        );
    }
    if state.monitors.is_empty() {
        content = content.child(
            div()
                .p_6()
                .rounded_lg()
                .border_1()
                .border_color(cx.theme().border)
                .child("No displays available."),
        );
    } else {
        let active: Vec<_> = state
            .monitors
            .iter()
            .filter(|monitor| !monitor.disabled)
            .collect();
        let min_x = active.iter().map(|monitor| monitor.x).min().unwrap_or(0);
        let min_y = active.iter().map(|monitor| monitor.y).min().unwrap_or(0);
        let max_x = active
            .iter()
            .map(|monitor| monitor.x as f64 + monitor.width as f64 / monitor.scale)
            .fold(min_x as f64 + 1.0, f64::max);
        let max_y = active
            .iter()
            .map(|monitor| monitor.y as f64 + monitor.height as f64 / monitor.scale)
            .fold(min_y as f64 + 1.0, f64::max);
        let zoom = (540.0 / (max_x - min_x as f64)).min(175.0 / (max_y - min_y as f64));
        let mut overview = div()
            .relative()
            .w_full()
            .h(px(270.0))
            .rounded_xl()
            .border_1()
            .border_color(cx.theme().border)
            .bg(SettingCard::background(cx));
        for (index, monitor) in state.monitors.iter().enumerate() {
            let selected = state.selected.as_deref() == Some(monitor.name.as_str());
            let label = if state.use_model && !monitor.model.is_empty() {
                monitor.model.clone()
            } else {
                monitor.name.clone()
            };
            let status = if monitor.disabled {
                "Disconnected".to_owned()
            } else {
                format!("{}x{}", monitor.width, monitor.height)
            };
            let (x, y, width, height) = if monitor.disabled {
                (20.0 + index as f32 * 115.0, 205.0, 108.0, 48.0)
            } else {
                (
                    20.0 + (monitor.x - min_x) as f32 * zoom as f32,
                    15.0 + (monitor.y - min_y) as f32 * zoom as f32,
                    (monitor.width as f64 / monitor.scale * zoom).max(95.0) as f32,
                    (monitor.height as f64 / monitor.scale * zoom).max(65.0) as f32,
                )
            };
            let select = on_action.clone();
            let name = monitor.name.clone();
            overview = overview.child(
                div()
                    .id(format!("monitor-tile-{name}"))
                    .absolute()
                    .left(px(x))
                    .top(px(y))
                    .w(px(width))
                    .h(px(height))
                    .cursor_pointer()
                    .rounded_xl()
                    .border_2()
                    .border_color(if selected {
                        cx.theme().primary
                    } else {
                        cx.theme().border
                    })
                    .bg(cx.theme().background)
                    .child(
                        v_flex()
                            .size_full()
                            .items_center()
                            .justify_center()
                            .gap_1()
                            .child(div().font_semibold().child(label))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child(status),
                            ),
                    )
                    .on_click(move |_, window, cx| {
                        select(&MonitorAction::Select(name.clone()), window, cx)
                    }),
            );
        }
        content = content.child(overview);
    }

    for monitor in &state.monitors {
        if monitor.disabled {
            let select = on_action.clone();
            let name = monitor.name.clone();
            content = content.child(
                div()
                    .id(format!("disconnected-{name}"))
                    .cursor_pointer()
                    .p_4()
                    .rounded_lg()
                    .border_1()
                    .border_color(cx.theme().border)
                    .child(format!(
                        "{}  ·  Disconnected — select to restore this output",
                        monitor.name
                    ))
                    .on_click(move |_, window, cx| {
                        select(&MonitorAction::Select(name.clone()), window, cx)
                    }),
            );
        }
    }

    if let Some(monitor) = state
        .monitors
        .iter()
        .find(|monitor| state.selected.as_deref() == Some(monitor.name.as_str()))
    {
        let name = monitor.name.clone();
        let current = if monitor.disabled {
            "Disabled".to_owned()
        } else {
            format!(
                "{}x{}@{:.2}Hz",
                monitor.width, monitor.height, monitor.refresh_rate
            )
        };
        let modes = monitor.available_modes.clone();
        let mode_name = name.clone();
        let mode_open = on_action.clone();
        let mode_choose = on_action.clone();
        let mode_picker = Popover::new(format!("mode-{name}"))
            .open(state.open.as_deref() == Some("mode"))
            .on_open_change(move |open, window, cx| {
                mode_open(&MonitorAction::Open("mode".into(), *open), window, cx)
            })
            .trigger(Button::new(format!("mode-trigger-{name}")).label(format!("{current}  ▾")))
            .w(px(260.0))
            .content(move |_, _, _| {
                v_flex()
                    .gap_1()
                    .max_h(px(280.0))
                    .overflow_y_scrollbar()
                    .children(modes.iter().enumerate().map(|(index, mode)| {
                        let name = mode_name.clone();
                        let mode = mode.clone();
                        let choose = mode_choose.clone();
                        Button::new(format!("mode-{index}"))
                            .label(mode.clone())
                            .ghost()
                            .w_full()
                            .on_click(move |_, window, cx| {
                                choose(
                                    &MonitorAction::Setting(
                                        name.clone(),
                                        MonitorSetting::Mode(mode.clone()),
                                    ),
                                    window,
                                    cx,
                                )
                            })
                    }))
            });
        let scales = [0.75, 1.0, 1.1, 1.25, 1.5, 1.75, 2.0];
        let scale_open = on_action.clone();
        let scale_choose = on_action.clone();
        let scale_name = name.clone();
        let scale_picker = Popover::new(format!("scale-{name}"))
            .open(state.open.as_deref() == Some("scale"))
            .on_open_change(move |open, window, cx| {
                scale_open(&MonitorAction::Open("scale".into(), *open), window, cx)
            })
            .trigger(
                Button::new(format!("scale-trigger-{name}"))
                    .label(format!("{:.2}  ▾", monitor.scale))
                    .w_full(),
            )
            .w(px(180.0))
            .content(move |_, _, _| {
                v_flex().children(scales.iter().enumerate().map(|(index, scale)| {
                    let choose = scale_choose.clone();
                    let name = scale_name.clone();
                    let scale = *scale;
                    Button::new(format!("scale-{index}"))
                        .label(format!("{scale:.2}"))
                        .ghost()
                        .w_full()
                        .on_click(move |_, window, cx| {
                            choose(
                                &MonitorAction::Setting(name.clone(), MonitorSetting::Scale(scale)),
                                window,
                                cx,
                            )
                        })
                }))
            });
        let transforms = [
            "Normal",
            "90°",
            "180°",
            "270°",
            "Flipped",
            "Flipped 90°",
            "Flipped 180°",
            "Flipped 270°",
        ];
        let transform_open = on_action.clone();
        let transform_choose = on_action.clone();
        let transform_name = name.clone();
        let transform_picker = Popover::new(format!("transform-{name}"))
            .open(state.open.as_deref() == Some("transform"))
            .on_open_change(move |open, window, cx| {
                transform_open(&MonitorAction::Open("transform".into(), *open), window, cx)
            })
            .trigger(
                Button::new(format!("transform-trigger-{name}"))
                    .label(format!(
                        "{}  ▾",
                        transforms
                            .get(monitor.transform as usize)
                            .unwrap_or(&"Normal")
                    ))
                    .w_full(),
            )
            .w(px(190.0))
            .content(move |_, _, _| {
                v_flex().children(transforms.iter().enumerate().map(|(index, label)| {
                    let choose = transform_choose.clone();
                    let name = transform_name.clone();
                    Button::new(format!("transform-{index}"))
                        .label(*label)
                        .ghost()
                        .w_full()
                        .on_click(move |_, window, cx| {
                            choose(
                                &MonitorAction::Setting(
                                    name.clone(),
                                    MonitorSetting::Transform(index as u64),
                                ),
                                window,
                                cx,
                            )
                        })
                }))
            });
        let vrr_action = on_action.clone();
        let vrr_name = name.clone();
        let demand_action = on_action.clone();
        let demand_name = name.clone();
        let disabled_action = on_action.clone();
        let disabled_name = name.clone();
        let demand = state.on_demand.contains(&name);
        let move_left = on_action.clone();
        let left_name = name.clone();
        let move_right = on_action.clone();
        let right_name = name.clone();
        let move_up = on_action.clone();
        let up_name = name.clone();
        let move_down = on_action.clone();
        let down_name = name.clone();
        content = content.child(SettingCard::new(
            format!("{}  ·  {}", name, monitor.description),
            "Selected display",
            v_flex()
                .gap_5()
                .child(
                    h_flex()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .child("Resolution & Refresh")
                        .child(mode_picker),
                )
                .child(
                    h_flex()
                        .w_full()
                        .gap_4()
                        .child(v_flex().flex_1().gap_1().child("Scale").child(scale_picker))
                        .child(
                            v_flex()
                                .flex_1()
                                .gap_1()
                                .child("Transform")
                                .child(transform_picker),
                        ),
                )
                .child(
                    h_flex()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .child("Variable Refresh Rate")
                        .child(
                            Switch::new(format!("vrr-{name}"))
                                .checked(monitor.vrr)
                                .on_change(move |checked, window, cx| {
                                    vrr_action(
                                        &MonitorAction::Setting(
                                            vrr_name.clone(),
                                            MonitorSetting::Vrr(if *checked { 1 } else { 0 }),
                                        ),
                                        window,
                                        cx,
                                    )
                                }),
                        ),
                )
                .child(
                    h_flex()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .child(
                            v_flex().child("VRR On-Demand").child(
                                div()
                                    .text_xs()
                                    .text_color(cx.theme().muted_foreground)
                                    .child("VRR activates only when applications request it"),
                            ),
                        )
                        .child(
                            Switch::new(format!("demand-{name}"))
                                .checked(demand)
                                .on_change(move |checked, window, cx| {
                                    demand_action(
                                        &MonitorAction::Setting(
                                            demand_name.clone(),
                                            MonitorSetting::Vrr(if *checked { 3 } else { 1 }),
                                        ),
                                        window,
                                        cx,
                                    )
                                }),
                        ),
                )
                .child(
                    div()
                        .border_t_1()
                        .border_color(cx.theme().border)
                        .pt_4()
                        .child("Compositor Settings"),
                )
                .child(
                    h_flex()
                        .w_full()
                        .justify_between()
                        .items_center()
                        .child("Disable Output")
                        .child(
                            Switch::new(format!("disabled-{name}"))
                                .checked(monitor.disabled)
                                .on_change(move |checked, window, cx| {
                                    disabled_action(
                                        &MonitorAction::Setting(
                                            disabled_name.clone(),
                                            MonitorSetting::Disabled(*checked),
                                        ),
                                        window,
                                        cx,
                                    );
                                }),
                        ),
                )
                .child(
                    v_flex()
                        .gap_2()
                        .child("Display position")
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child("Move the selected display in the layout"),
                        )
                        .child(
                            h_flex()
                                .gap_2()
                                .child(
                                    Button::new(format!("left-{name}"))
                                        .label("← Left")
                                        .on_click(move |_, window, cx| {
                                            move_left(
                                                &MonitorAction::Setting(
                                                    left_name.clone(),
                                                    MonitorSetting::Move(-100, 0),
                                                ),
                                                window,
                                                cx,
                                            )
                                        }),
                                )
                                .child(
                                    Button::new(format!("right-{name}"))
                                        .label("Right →")
                                        .on_click(move |_, window, cx| {
                                            move_right(
                                                &MonitorAction::Setting(
                                                    right_name.clone(),
                                                    MonitorSetting::Move(100, 0),
                                                ),
                                                window,
                                                cx,
                                            )
                                        }),
                                )
                                .child(Button::new(format!("up-{name}")).label("↑ Up").on_click(
                                    move |_, window, cx| {
                                        move_up(
                                            &MonitorAction::Setting(
                                                up_name.clone(),
                                                MonitorSetting::Move(0, -100),
                                            ),
                                            window,
                                            cx,
                                        )
                                    },
                                ))
                                .child(
                                    Button::new(format!("down-{name}"))
                                        .label("Down ↓")
                                        .on_click(move |_, window, cx| {
                                            move_down(
                                                &MonitorAction::Setting(
                                                    down_name.clone(),
                                                    MonitorSetting::Move(0, 100),
                                                ),
                                                window,
                                                cx,
                                            )
                                        }),
                                ),
                        ),
                ),
        ));
    }
    page_layout("Monitors", "Configure connected displays.", content)
}
