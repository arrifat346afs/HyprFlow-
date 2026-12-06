use gpui_kit::*;
use gpui_kit::component::*;
use gpui_kit::component::button::*;
use gpui_kit::assets::IconName;

pub use crate::navigation::Page;

#[derive(IntoElement)]
pub struct Sidebar {
    selected: Page,
    on_select: Box<dyn Fn(Page, &mut App)>,
}

impl Sidebar {
    pub fn new(
        selected: Page,
        on_select: impl Fn(Page, &mut App) + 'static,
    ) -> Self {
        Self {
            selected,
            on_select: Box::new(on_select),
        }
    }
}

impl RenderOnce for Sidebar {
    fn render(
        self,
        _window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let items = [
            (Page::General, "general", IconName::Settings2),
            (Page::Monitors, "monitors", IconName::Monitor),
            (Page::Decoration, "decoration", IconName::Palette),
            (Page::Animations, "animations", IconName::Play),
            (Page::Keybinds, "keybinds", IconName::Keyboard),
            (Page::Input, "input", IconName::MousePointer2),
            (Page::Workspaces, "workspaces", IconName::LayoutGrid),
        ];

        let on_select = std::rc::Rc::new(self.on_select);

        v_flex()
            .w(px(220.0))
            .h_full()
            .justify_start()
            .flex_shrink_0()
            .bg(cx.theme().sidebar)
            .border_r_1()
            .border_color(cx.theme().border)
            .p_3()
            .gap_2()
            .child(
                div()
                    .text_xl()
                    .font_semibold()
                    .p_2()
                    .child("HyprFlow"),
            )
            .children(items.into_iter().map(|(page, id, icon)| {
                let on_select = on_select.clone();

                let button = Button::new(id)
                    .w_full()
                    .justify_start()
                    .accessibility_label(page.label())
                    .child(
                        h_flex()
                            .w_full()
                            .items_center()
                            .gap_3()
                            .child(Icon::new(icon).size_4())
                            .child(page.label())
                    );

                let button = if self.selected == page {
                    button.primary()
                } else {
                    button.ghost()
                };

                button.on_click(move |_, _, cx| {
                    on_select(page, cx);
                })
            }))
    }
}
