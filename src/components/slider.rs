use gpui_kit::*;
use gpui_kit::component::*;
use gpui_kit::component::slider::{ Slider, SliderState };

pub fn create_slider(
    min: f32,
    max: f32,
    value: f32,
    step: f32,
    cx: &mut App
) -> Entity<SliderState> {
    cx.new(|_| { SliderState::new().min(min).max(max).default_value(value).step(step) })
}

pub fn slider_row(label: &str, state: &Entity<SliderState>, cx: &App) -> impl IntoElement {
    let value = state.read(cx).value().start();

    h_flex()
        .w_full()
        .items_center()
        .justify_between()
        .gap_4()
        .py_2()
        .child(label.to_string())
        .child(
            h_flex()
                .gap_3()
                .items_center()
                .child(Slider::new(state).w(px(180.0)))
                .child(
                    div()
                        .w(px(70.0))
                        .flex_shrink_0()
                        .whitespace_nowrap()
                        .text_right()
                        .child(format!("{:.3}", value))
                )
        )
}
