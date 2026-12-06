use crate::config::setup;
use gpui_kit::component::slider::SliderEvent;
use gpui_kit::{
    base::{ StyledExt as _, h_flex, v_flex },
    component::{ ActiveTheme, Theme, ThemeMode },
    prelude::FluentBuilder,
    *,
};
// use gpui_kit::*;
// use gpui_kit::component::*;
use crate::sidebar::{ Page, Sidebar };
use gpui_kit::component::button::*;

gpui_kit::assets::icon_assets!(SidebarIcons, [Settings2, Monitor, Palette, Play, Keyboard, MousePointer2, LayoutGrid]);

pub struct MainWindow {
    selected: Page,
    decoration: crate::page::decoration::DecorationState,
    general: crate::page::general::GeneralState,
    configured: bool,
    setup_error: Option<String>,
}

impl Render for MainWindow {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = match self.selected {
            Page::General => crate::page::general::render(&self.general, cx).into_any_element(),
            Page::Monitors => crate::page::monitors::render().into_any_element(),
            Page::Decoration =>
                crate::page::decoration
                    ::render(
                        &self.decoration,
                        cx.listener(|this, checked: &bool, _, cx| {
                            this.decoration.blur = *checked;
                            this.save_decoration(cx);
                        }),
                        cx.listener(|this, checked: &bool, _, cx| {
                            this.decoration.blur_ignore_opacity = *checked;
                            this.save_decoration(cx);
                        }),
                        cx.listener(|this, checked: &bool, _, cx| {
                            this.decoration.blur_new_optimizations = *checked;
                            this.save_decoration(cx);
                        }),
                        cx.listener(|this, checked: &bool, _, cx| {
                            this.decoration.shadows = *checked;
                            this.save_decoration(cx);
                        }),
                        cx
                    )
                    .into_any_element(),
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
                    .child(self.render_setup_button(cx))
                    .child("Hyprland configuration")
            )
    }
}

impl MainWindow {
    fn save_decoration(&mut self, cx: &mut Context<Self>) {
        if self.configured {
            match self.decoration.save(cx) {
                Ok(()) => {
                    self.setup_error = None;
                }
                Err(error) => {
                    self.setup_error = Some(error.to_string());
                    eprintln!("Failed to save the decoration: {error}");
                }
            }
        }
        cx.notify();
    }
    fn save_general(&mut self, cx: &mut Context<Self>) {
        if self.configured {
            match self.general.save(cx) {
                Ok(()) => {
                    self.setup_error = None;
                }
                Err(error) => {
                    self.setup_error = Some(error.to_string());
                    eprintln!("Failed to save general:{error}")
                }
            }
        }
    }
    fn subscribe_decoration_sliders(&mut self, cx: &mut Context<Self>) {
        for slider in self.decoration.slider() {
            cx.subscribe(&slider, |this, _, event: &SliderEvent, cx| {
                if matches!(event, SliderEvent::Release(_)) {
                    this.save_decoration(cx);
                } else {
                    cx.notify();
                }
            }).detach();
        }
    }
    fn subscribe_general_sliders(&mut self, cx: &mut Context<Self>) {
        for slider in self.general.slider() {
            cx.subscribe(&slider, |this, _, event: &SliderEvent, cx| {
                if matches!(event, SliderEvent::Release(_)) {
                    this.save_general(cx);
                }
                cx.notify();
            }).detach();
        }
    }

    fn handle_setup(&mut self, cx: &mut Context<Self>) {
        match setup::setup() {
            Ok(()) => {
                self.configured = setup::is_configured();
                self.setup_error = None;
            }
            Err(error) => {
                self.setup_error = Some(error.to_string());
            }
        }

        cx.notify();
    }
    fn render_setup_button(&self, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .w_full()
            .justify_end()
            .p_4()
            .when(!self.configured, |this| {
                this.child(
                    Button::new("setup-config")
                        .label("Setup Configuration")
                        .primary()
                        .on_click(
                            cx.listener(|this, _, _, cx| {
                                this.handle_setup(cx);
                            })
                        )
                )
            })
    }
}

pub fn run() {
    gpui_kit::application().with_assets(SidebarIcons).run(|cx| {
        gpui_kit::init(cx);
        Theme::change(ThemeMode::Dark, None, cx);

        let bounds = Bounds::centered(None, size(px(1000.0), px(800.0)), cx);
        let option = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        };
        gpui_kit
            ::open_window(option, cx, |_, cx| {
                cx.new(|cx| {
                    let mut main_window = MainWindow {
                        selected: Page::default(),

                        decoration: crate::page::decoration::DecorationState::new(
                            &crate::config::decoration::DecorationConfig::default(),
                            cx
                        ),

                        general: crate::page::general::GeneralState::new(
                            &crate::config::general::GeneralConfig::default(),
                            cx
                        ),

                        configured: setup::is_configured(),

                        setup_error: None,
                    };

                    main_window.subscribe_decoration_sliders(cx);
                    main_window.subscribe_general_sliders(cx);

                    main_window
                })
            })
            .expect("Failed to open window");

        cx.activate(true);
    });
}
