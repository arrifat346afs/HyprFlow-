use gpui_kit::assets::IconName;
use gpui_kit::component::button::*;
use gpui_kit::component::*;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

pub use crate::navigation::Page;

#[derive(IntoElement)]
pub struct Sidebar {
    selected: Page,
    on_select: Box<dyn Fn(Page, &mut App)>,
}

impl Sidebar {
    pub fn new(selected: Page, on_select: impl Fn(Page, &mut App) + 'static) -> Self {
        Self {
            selected,
            on_select: Box::new(on_select),
        }
    }
}

impl RenderOnce for Sidebar {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let items = [
            (
                "CONFIGURATION",
                Page::General,
                "general",
                IconName::Settings2,
            ),
            ("", Page::Decoration, "decoration", IconName::Palette),
            ("", Page::Animations, "animations", IconName::Play),
            ("SYSTEM", Page::Keybinds, "keybinds", IconName::Keyboard),
            ("", Page::Input, "input", IconName::MousePointer2),
            ("", Page::Monitors, "monitors", IconName::Monitor),
            ("", Page::Workspaces, "workspaces", IconName::LayoutGrid),
            (
                "",
                Page::WindowRules,
                "window-rules",
                IconName::MousePointer2,
            ),
        ];

        let on_select = std::rc::Rc::new(self.on_select);

        v_flex()
            .w(px(250.0))
            .h_full()
            .justify_start()
            .flex_shrink_0()
            .bg(cx.theme().sidebar)
            .border_r_1()
            .border_color(cx.theme().border)
            .p_4()
            .gap_1()
            .child(
                div()
                    .text_lg()
                    .font_semibold()
                    .px_3()
                    .py_5()
                    .child("Hyprland Settings"),
            )
            .children(items.into_iter().map(|(heading, page, id, icon)| {
                let on_select = on_select.clone();

                let button = Button::new(id)
                    .w_full()
                    .justify_start()
                    .rounded_lg()
                    .accessibility_label(page.label())
                    .child(
                        h_flex()
                            .w_full()
                            .items_center()
                            .gap_3()
                            .child(Icon::new(icon).size_4())
                            .child(page.label()),
                    );

                let button = if self.selected == page {
                    button.primary()
                } else {
                    button.ghost()
                };

                v_flex()
                    .gap_1()
                    .when(!heading.is_empty(), |this| {
                        this.child(
                            div()
                                .px_3()
                                .pt_5()
                                .pb_2()
                                .text_xs()
                                .font_semibold()
                                .text_color(cx.theme().muted_foreground)
                                .child(heading),
                        )
                    })
                    .child(button.on_click(move |_, _, cx| {
                        on_select(page, cx);
                    }))
            }))
    }
}
