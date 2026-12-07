use gpui_kit::base::StyledExt as _;
use gpui_kit::component::{ ActiveTheme, v_flex };
use gpui_kit::*;

#[derive(IntoElement)]
pub struct SettingCard {
    title: SharedString,
    description: SharedString,
    content: AnyElement,
}

impl SettingCard {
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
            .bg(cx.theme().group_box)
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
