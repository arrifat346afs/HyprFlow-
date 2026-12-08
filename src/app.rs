use crate::config::setup;
use gpui_kit::base::input::InputState;
use gpui_kit::component::input::InputEvent;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::slider::SliderEvent;
use gpui_kit::{
    base::{ h_flex, v_flex },
    component::{ ActiveTheme, Theme, ThemeMode },
    prelude::FluentBuilder,
    *,
};
// use gpui_kit::*;
// use gpui_kit::component::*;
use crate::sidebar::{ Page, Sidebar };
use gpui_kit::component::button::*;

gpui_kit::assets::icon_assets!(SidebarIcons, [
    Settings2,
    Monitor,
    Palette,
    Play,
    Keyboard,
    MousePointer2,
    LayoutGrid,
]);

pub struct MainWindow {
    selected: Page,
    animations: crate::page::animations::AnimationsState,
    animation_load_error: Option<String>,
    animation_error: Option<String>,
    decoration: crate::page::decoration::DecorationState,
    general: crate::page::general::GeneralState,
    configured: bool,
    setup_error: Option<String>,
    show_keybind_form: bool,
    command_input: Entity<InputState>,
}

impl Render for MainWindow {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = match self.selected {
            Page::General =>
                crate::page::general
                    ::render(&self.general, self.decoration.rounding_value(cx), cx)
                    .into_any_element(),
            Page::Monitors => crate::page::monitors::render(cx).into_any_element(),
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
            Page::Animations =>
                crate::page::animations
                    ::render(
                        &self.animations,
                        cx.listener(
                            |this, action: &crate::page::animations::AnimationAction, window, cx| {
                                if this.animations.apply(action.clone(), window, cx) {
                                    this.save_animations(cx);
                                } else {
                                    cx.notify();
                                }
                            }
                        ),
                        self.animation_load_error.as_deref(),
                        self.animation_error.as_deref(),
                        cx
                    )
                    .into_any_element(),
            Page::Keybinds => 
                crate::page::keybinds
                    ::render(
                        self.show_keybind_form,
                        &self.command_input,
                        cx.listener(|this, show: &bool, _, cx| {
                            this.show_keybind_form = *show;
                            cx.notify();
                        })
                    )
                    .into_any_element(),
            Page::Input => crate::page::input::render(cx).into_any_element(),
            Page::Workspaces => crate::page::workspaces::render(cx).into_any_element(),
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
                    .min_w_0()
                    .overflow_y_scrollbar()
                    .child(content)
                    .child(self.render_setup_button(cx))
            )
    }
}

impl MainWindow {
    fn save_animations(&mut self, cx: &mut Context<Self>) {
        if self.animation_load_error.is_some() {
            return;
        }
        if !self.configured {
            if let Err(error) = setup::setup() {
                self.animation_error = Some(error.to_string());
                cx.notify();
                return;
            }
            self.configured = setup::is_configured();
            if !self.configured {
                self.animation_error = Some("HyprFlow setup did not complete.".into());
                cx.notify();
                return;
            }
        }
        if self.configured {
            match self.animations.to_config(cx).save() {
                Ok(()) => {
                    self.animation_error = match
                        std::process::Command::new("hyprctl").arg("reload").output()
                    {
                        Ok(output) if output.status.success() => None,
                        Ok(output) => {
                            let detail = if output.stderr.is_empty() {
                                &output.stdout
                            } else {
                                &output.stderr
                            };
                            Some(
                                format!(
                                    "Saved, but Hyprland reload failed: {}",
                                    String::from_utf8_lossy(detail).trim()
                                )
                            )
                        }
                        Err(error) => Some(format!("Saved, but Hyprland reload failed: {error}")),
                    };
                }
                Err(error) => {
                    self.animation_error = Some(error.to_string());
                    eprintln!("Failed to save animations: {error}");
                }
            }
        }
        cx.notify();
    }

    fn subscribe_animation_sliders(&mut self, cx: &mut Context<Self>) {
        for slider in self.animations.sliders() {
            cx.subscribe(&slider, |this, _, event: &SliderEvent, cx| {
                if matches!(event, SliderEvent::Release(_)) {
                    this.save_animations(cx);
                } else {
                    cx.notify();
                }
            }).detach();
        }
    }

    fn subscribe_animation_styles(&mut self, cx: &mut Context<Self>) {
        for (index, input) in self.animations.styles.iter().enumerate() {
            cx.subscribe(input, move |this, input, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Blur | InputEvent::PressEnter { .. }) {
                    let style = input.read(cx).value().trim().to_string();
                    if !crate::config::animations::valid_style(&style) {
                        this.animation_error = Some(
                            "Style can contain letters, numbers, spaces, hyphens, and %.".into()
                        );
                        cx.notify();
                        return;
                    }
                    this.animations.config.animations[index].style = if style.is_empty() {
                        None
                    } else {
                        Some(style)
                    };
                    this.save_animations(cx);
                }
            }).detach();
        }
    }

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
    gpui_kit
        ::application()
        .with_assets(SidebarIcons)
        .run(|cx| {
            gpui_kit::init(cx);
            Theme::change(ThemeMode::Dark, None, cx);

            let bounds = Bounds::centered(None, size(px(1000.0), px(800.0)), cx);
            let option = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            };
            gpui_kit
                ::open_window(option, cx, |window, cx| {
                    cx.new(|cx| {
                        let (animation_config, animation_load_error) = match
                            crate::config::animations::AnimationsConfig::load()
                        {
                            Ok(config) => (config, None),
                            Err(error) =>
                                (
                                    crate::config::animations::AnimationsConfig::default(),
                                    Some(error.to_string()),
                                ),
                        };
                        let mut main_window = MainWindow {
                            selected: Page::default(),
                            animations: crate::page::animations::AnimationsState::new(
                                animation_config,
                                window,
                                cx
                            ),
                            animation_load_error,
                            animation_error: None,

                            decoration: crate::page::decoration::DecorationState::new(
                                &crate::config::decoration::DecorationConfig::default(),
                                cx
                            ),

                            general: crate::page::general::GeneralState::new(
                                &crate::config::general::GeneralConfig::default(),
                                cx
                            ),

                            configured: setup::is_configured(),
                            show_keybind_form: false,
                            command_input: cx.new(|cx| {
                                InputState::new(window, cx).placeholder("eg kitty")
                            }),
                            setup_error: None,
                        };

                        main_window.subscribe_decoration_sliders(cx);
                        main_window.subscribe_general_sliders(cx);
                        main_window.subscribe_animation_sliders(cx);
                        main_window.subscribe_animation_styles(cx);

                        main_window
                    })
                })
                .expect("Failed to open window");

            cx.activate(true);
        });
}
