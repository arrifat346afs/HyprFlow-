
use gpui_kit::*;
use gpui_kit::component::*;

use gpui_kit::base::slider::{ Slider, SliderIndicator, SliderState, SliderTrack, SliderThumb };
pub fn create_slider(min: f32, max: f32, value: f32, step: f32, cx: &mut App) -> Entity<SliderState> {
    cx.new(|_| SliderState::new().min(min).max(max).default_value(value).step(step))
}

pub fn slider_row(label: &'static str, state: &Entity<SliderState>, cx: &App) -> impl IntoElement {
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
                .child(div().w(px(180.0)).child(custom_slider(label, state, cx)))
                .child(
                    div()
                        .w(px(70.0))
                        .flex_shrink_0()
                        .whitespace_nowrap()
                        .text_right()
                        .child(format!("{value:.3}").trim_end_matches('0').trim_end_matches('.').to_string())
                )
        )
}

pub fn custom_slider(
    id: &'static str,
    state: &Entity<SliderState>,
    cx: &App
) -> impl IntoElement {
    let slider = state.read(cx);
    let value = slider.value().start();
    let min = slider.min_value();
    let max = slider.max_value();

    let percentage = if max > min { ((value - min) / (max - min)).clamp(0.0, 1.0) } else { 0.0 };
    // let decrease = state.clone();
    // let increase = state.clone();

    let accent = rgb(0xdfbfc8);
    let track = rgb(0x625c60);

    div()
        .id(id)
        .flex()
        .flex_row()
        .items_start()
        .gap_3()
        .w_full()
        // .child(
        //     div()
        //         .id("decrease")
        //         .cursor_pointer()
        //         .child("-")
        //         .on_click(move |_, window, cx| {
        //             decrease.update(cx, |state: &mut SliderState, cx| {
        //                 state.step_thumb(false, -state.step_value(), window, cx);
        //             });
        //         })
        // )
        .child(
            Slider::new(state)
                .accessibility_label(id)
                .flex_1()
                .h(px(28.0))
                .child(
                    SliderTrack::new(state)
                        .relative()
                        .w_full()
                        .h_full()
                        .child(
                            SliderIndicator::new(state)
                                .relative()
                                .w_full()
                                .h_full()
                                .child(
                                    div().absolute().top(px(6.0)).w_full().h(px(16.0)).rounded_full().bg(track)
                                )
                                .child(div().absolute().top(px(6.0)).w(relative(percentage)).h(px(16.0)).rounded_full().bg(accent))
                                .child(
                                    SliderThumb::new(state)
                                        .absolute().top(px(2.0)).left(relative(percentage)).ml(-px(3.0)).w(px(6.0)).h(px(24.0)).rounded(px(3.0)).bg(accent).border_2().border_color(rgb(0x252323))
                                )
                        )
                )
        )
        // .child(div().id("increase").cursor_pointer().child("+").on_click(move |_, window, cx|{
        //     increase.update(cx, |state: &mut SliderState, cx|{
        //         state.step_thumb(false, state.step_value(), window, cx);
        //     });
        // }))
}
