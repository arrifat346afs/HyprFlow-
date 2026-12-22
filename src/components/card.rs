use gpui_kit::base::StyledExt as _;
use gpui_kit::component::{ ActiveTheme, v_flex };
use gpui_kit::*;

pub struct BackgroundOpacity(pub Entity<gpui_kit::base::slider::SliderState>);
impl Global for BackgroundOpacity {}

#[derive(IntoElement)]
pub struct SettingCard {
    title: SharedString,
    description: SharedString,
    content: AnyElement,
}

impl SettingCard {
    pub fn background(cx: &App) -> Hsla {
        let opacity = cx.global::<BackgroundOpacity>().0.read(cx).value().start();
        let base = cx.theme().background.opacity(opacity).a;
        // The panel already supplies base alpha. The card adds (1 - base) * alpha.
        let mut color = cx.theme().group_box;
        color.a = 0.1 / (1.0 - base).max(0.1);
        color
    }

    pub fn new(
        title: impl Into<SharedString>,
        description: impl Into<SharedString>,
        content: impl IntoElement
    ) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            content: content.into_any_element(),
        }
    }
}

impl RenderOnce for SettingCard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        v_flex()
            .w_full()
            .gap_5()
            .p_5()
            .rounded_xl()
            .border_1()
            .border_color(cx.theme().border)
            .bg(Self::background(cx))
            .child(
                v_flex()
                    .gap_1()
                    .child(div().text_lg().font_semibold().child(self.title))
                    .child(
                        div()
                            .text_sm()
                            .text_color(cx.theme().muted_foreground)
                            .child(self.description)
                    )
            )
            .child(self.content)
    }
}
