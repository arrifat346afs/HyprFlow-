use gpui_kit::{
    base::{ StyledExt as _, h_flex, v_flex },
    component::{ ActiveTheme, Theme, ThemeMode },
    *,
};

use crate::{ sidebar::{ Page, Sidebar } };

struct MainWindow {
    selected: Page,
    decoration: crate::page::decoration::DecorationState,
    general: crate::page::general::GeneralState,
}

impl Render for MainWindow {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = match self.selected {
            Page::General => crate::page::general::render(&self.general, cx).into_any_element(),
            Page::Monitors => crate::page::monitors::render().into_any_element(),
            Page::Decoration =>
                crate::page::decoration::render(&self.decoration, cx).into_any_element(),
            Page::Animations => crate::page::animations::render().into_any_element(),
            Page::Keybinds => crate::page::keybinds::render().into_any_element(),
            Page::Input => crate::page::input::render().into_any_element(),
            Page::Workspaces => crate::page::workspaces::render().into_any_element(),
        };
        let on_select = cx.entity().downgrade();
        h_flex()
            .size_full()
            .items_start()
            .child(
                Sidebar::new(self.selected, move |page, cx| {
                    on_select
                        .update(cx, |this, cx| {
                            this.selected = page;
                            cx.notify();
                        })
                        .ok();
                })
            )
            .child(
                v_flex()
                    .flex_1()
                    .h_full()
                    .bg(cx.theme().background)
                    .p_6()
                    .gap_2()
                    .child(div().text_2xl().font_semibold().child(content))
                    .child("Hyprland configuration")
            )
    }
}
pub fn run() {
    gpui_kit::application().run(|cx| {
        gpui_kit::init(cx);
        Theme::change(ThemeMode::Dark, None, cx);

        let bounds = Bounds::centered(None, size(px(1000.0), px(800.0)), cx);
        let option = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        };
        gpui_kit
            ::open_window(option, cx, |_, cx| {
                cx.new(|cx| MainWindow {
                    selected: Page::default(),
                    decoration: crate::page::decoration::DecorationState::new(
                        &crate::page::decoration::DecorationConfig::default(),
                        cx
                    ),
                    general: crate::page::general::GeneralState::new(
                        &crate::page::general::GeneralConfig::default(),
                        cx
                    ),
                })
            })
            .expect("Failed to open window");

        cx.activate(true);
    });
}
