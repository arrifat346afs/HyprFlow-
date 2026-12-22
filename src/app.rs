use crate::config::setup;
use gpui_kit::component::input::InputEvent;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::slider::SliderEvent;
use gpui_kit::{
    base::{h_flex, v_flex},
    component::{ActiveTheme, Theme, ThemeMode},
    prelude::FluentBuilder,
    *,
};
// use gpui_kit::*;
// use gpui_kit::component::*;
use crate::page::keybinds::{ActionSource, KeybindAction, KeybindsState};
use crate::page::monitors::{MonitorAction, MonitorSetting, MonitorsState};
use crate::sidebar::{Page, Sidebar};
use gpui_kit::component::button::*;

gpui_kit::assets::icon_assets!(
    SidebarIcons,
    [
        Settings2,
        Monitor,
        Palette,
        Play,
        Keyboard,
        MousePointer2,
        LayoutGrid,
        Pencil,
        Trash,
        Check,
        X,
        Plus,
    ]
);

pub struct MainWindow {
    selected: Page,
    animations: crate::page::animations::AnimationsState,
    animation_load_error: Option<String>,
    animation_error: Option<String>,
    decoration: crate::page::decoration::DecorationState,
    general: crate::page::general::GeneralState,
    configured: bool,
    setup_error: Option<String>,
    keybinds: KeybindsState,
    monitors: MonitorsState,
    layout: crate::page::workspaces::LayoutState,
    window_rules: crate::page::window_rules::WindowRulesState,
    input: crate::page::input::InputSettingsState,
    appearance: crate::page::appearance::AppearanceState,
}

impl Render for MainWindow {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let load_error = match self.selected {
            Page::General => self.general.load_error.clone(),
            Page::Decoration => self.decoration.load_error.clone(),
            _ => None,
        };
        let content = if let Some(error) = load_error {
            crate::page::page_layout(
                self.selected.label(),
                "Could not load current settings from Hyprland.",
                div().child(error),
            )
            .into_any_element()
        } else {
            match self.selected {
                Page::General => crate::page::general::render(
                    &self.general,
                    self.decoration.rounding_value(cx),
                    cx,
                )
                .into_any_element(),
                Page::Appearance => crate::page::appearance::render(
                    &self.appearance,
                    cx,
                    cx.listener(|this, _, _, cx| {
                        let path = this.appearance.path(cx);
                        this.appearance.error =
                            crate::page::appearance::apply_theme(&path, cx).err();
                        if this.appearance.error.is_none() {
                            this.appearance.error =
                                this.appearance.save(cx).err().map(|e| e.to_string());
                        }
                        cx.notify();
                    }),
                )
                .into_any_element(),
                Page::Monitors => crate::page::monitors::render(
                    &self.monitors,
                    cx.listener(|this, action: &MonitorAction, _, cx| {
                        match action {
                            MonitorAction::Refresh => this.monitors.refresh(),
                            MonitorAction::Select(name) => {
                                this.monitors.selected = Some(name.clone())
                            }
                            MonitorAction::Format(use_model) => {
                                this.monitors.use_model = *use_model
                            }
                            MonitorAction::Open(name, open) => {
                                this.monitors.open = if *open { Some(name.clone()) } else { None }
                            }
                            MonitorAction::Setting(name, setting) => {
                                if matches!(setting, MonitorSetting::Disabled(true))
                                    && this
                                        .monitors
                                        .monitors
                                        .iter()
                                        .filter(|monitor| !monitor.disabled)
                                        .count()
                                        <= 1
                                {
                                    this.monitors.message =
                                        Some("At least one output must remain enabled.".into());
                                    cx.notify();
                                    return;
                                }
                                if let Some(monitor) = this
                                    .monitors
                                    .monitors
                                    .iter()
                                    .find(|monitor| monitor.name == *name)
                                {
                                    let current_mode = format!(
                                        "{}x{}@{:.2}Hz",
                                        monitor.width, monitor.height, monitor.refresh_rate
                                    );
                                    let mut mode = monitor
                                        .available_modes
                                        .iter()
                                        .find(|candidate| candidate.as_str() == current_mode)
                                        .cloned()
                                        .unwrap_or_else(|| "preferred".into());
                                    let (
                                        mut x,
                                        mut y,
                                        mut scale,
                                        mut transform,
                                        mut vrr,
                                        mut disabled,
                                    ) = (
                                        monitor.x,
                                        monitor.y,
                                        monitor.scale,
                                        monitor.transform,
                                        if this.monitors.on_demand.contains(name) {
                                            3
                                        } else if monitor.vrr {
                                            1
                                        } else {
                                            0
                                        },
                                        monitor.disabled,
                                    );
                                    match setting {
                                        MonitorSetting::Mode(value) => mode = value.clone(),
                                        MonitorSetting::Scale(value) => scale = *value,
                                        MonitorSetting::Transform(value) => transform = *value,
                                        MonitorSetting::Vrr(value) => vrr = *value,
                                        MonitorSetting::Disabled(value) => disabled = *value,
                                        MonitorSetting::Move(dx, dy) => {
                                            x += dx;
                                            y += dy;
                                        }
                                    }
                                    this.monitors.message = crate::config::monitors::apply(
                                        monitor,
                                        &mode,
                                        x,
                                        y,
                                        scale,
                                        transform,
                                        vrr,
                                        disabled,
                                        this.monitors.use_model,
                                    )
                                    .err()
                                    .map(|error| format!("Could not update monitor: {error}"));
                                    if this.monitors.message.is_none() {
                                        if vrr == 3 {
                                            this.monitors.on_demand.insert(name.clone());
                                        } else {
                                            this.monitors.on_demand.remove(name);
                                        }
                                        this.monitors.refresh();
                                    }
                                }
                                this.monitors.open = None;
                            }
                        }
                        cx.notify();
                    }),
                    cx,
                )
                .into_any_element(),
                Page::Decoration => crate::page::decoration::render(
                    &self.decoration,
                    cx.listener(|this, checked: &bool, _, cx| {
                        this.decoration.blur = *checked;
                        this.save_decoration("decoration.blur.enabled", cx);
                    }),
                    cx.listener(|this, checked: &bool, _, cx| {
                        this.decoration.blur_ignore_opacity = *checked;
                        this.save_decoration("decoration.blur.ignore_opacity", cx);
                    }),
                    cx.listener(|this, checked: &bool, _, cx| {
                        this.decoration.blur_new_optimizations = *checked;
                        this.save_decoration("decoration.blur.new_optimizations", cx);
                    }),
                    cx.listener(|this, checked: &bool, _, cx| {
                        this.decoration.shadows = *checked;
                        this.save_decoration("decoration.shadow.enabled", cx);
                    }),
                    cx,
                )
                .into_any_element(),
                Page::Animations => crate::page::animations::render(
                    &self.animations,
                    cx.listener(
                        |this, action: &crate::page::animations::AnimationAction, window, cx| {
                            if this.animations.apply(action.clone(), window, cx) {
                                this.save_animations(cx);
                            } else {
                                cx.notify();
                            }
                        },
                    ),
                    self.animation_load_error.as_deref(),
                    self.animation_error.as_deref(),
                    cx,
                )
                .into_any_element(),
                Page::Keybinds => crate::page::keybinds::render(
                    &self.keybinds,
                    cx.listener(|this, action: &KeybindAction, window, cx| {
                        this.handle_keybind_action(action, window, cx);
                    }),
                    cx,
                )
                .into_any_element(),
                Page::Input => crate::page::input::render(
                    &self.input,
                    cx.listener(
                        |this, action: &crate::page::input::InputAction, window, cx| {
                            if matches!(action, crate::page::input::InputAction::Refresh) {
                                this.input =
                                    crate::page::input::InputSettingsState::new(window, cx);
                            } else {
                                match this.ensure_settings_setup() {
                                    Ok(()) => {
                                        this.setup_error = None;
                                        this.input.apply(action, cx);
                                    }
                                    Err(error) => {
                                        this.input.message = Some(format!(
                                            "Could not set up input settings: {error}"
                                        ))
                                    }
                                }
                            }
                            cx.notify();
                        },
                    ),
                    cx,
                )
                .into_any_element(),
                Page::WindowRules => crate::page::window_rules::render(
                    &self.window_rules,
                    cx.listener(
                        |this, action: &crate::page::window_rules::WindowRuleAction, _, cx| {
                            match action {
                                crate::page::window_rules::WindowRuleAction::Refresh => {
                                    this.window_rules.refresh()
                                }
                                crate::page::window_rules::WindowRuleAction::Select(index) => {
                                    if this.window_rules.windows.get(*index).is_some() {
                                        this.window_rules.selected = *index;
                                    }
                                }
                                crate::page::window_rules::WindowRuleAction::ToggleMenu => {
                                    this.window_rules.menu_open = !this.window_rules.menu_open
                                }
                                crate::page::window_rules::WindowRuleAction::Add(effect) => {
                                    this.window_rules.menu_open = false;
                                    this.window_rules.message = match this
                                        .window_rules
                                        .windows
                                        .get(this.window_rules.selected)
                                    {
                                        Some(selected) => {
                                            crate::config::window_rules::add(selected, effect)
                                                .err()
                                                .map(|error| format!("Could not add rule: {error}"))
                                                .or_else(|| {
                                                    Some("Rule saved and Hyprland reloaded.".into())
                                                })
                                        }
                                        None => Some(
                                            "Refresh the window list before adding a rule.".into(),
                                        ),
                                    };
                                }
                            }
                            cx.notify();
                        },
                    ),
                    cx,
                )
                .into_any_element(),
                Page::Workspaces => crate::page::workspaces::render(
                    &self.layout,
                    cx.listener(|this, name: &String, _, cx| this.select_layout(name, cx)),
                    cx,
                )
                .into_any_element(),
            }
        };
        let on_select = cx.entity().downgrade();
        h_flex()
            .size_full()
            .items_start()
            .child(Sidebar::new(self.selected, self.appearance.opacity(cx), move |page, cx| {
                on_select
                    .update(cx, |this, cx| {
                        this.selected = page;
                        if page == Page::Monitors {
                            this.monitors.refresh();
                        }
                        cx.notify();
                    })
                    .ok();
            }))
            .child(
                v_flex()
                    .flex_1()
                    .h_full()
                    .bg(cx.theme().background.opacity(self.appearance.opacity(cx)))
                    .min_w_0()
                    .overflow_y_scrollbar()
                    .when(matches!(self.selected, Page::General | Page::Decoration), |this| this.child(
                        h_flex().justify_end().px_8().pt_4().child(
                            Button::new("refresh-current-settings").label("Refresh settings").on_click(cx.listener(|this, _, _, cx| {
                                match this.selected {
                                    Page::General => { this.general = crate::page::general::GeneralState::load(cx); this.subscribe_general_sliders(cx); }
                                    Page::Decoration => { this.decoration = crate::page::decoration::DecorationState::load(cx); this.subscribe_decoration_sliders(cx); }
                                    _ => {}
                                }
                                this.setup_error = None;
                                cx.notify();
                            }))
                        )
                    ))
                    .child(content)
                    .child(self.render_setup_button(cx)),
            )
    }
}

impl MainWindow {
    fn start_theme_watch(&mut self, cx: &mut Context<Self>) {
        let state = cx.entity().downgrade();
        let executor = cx.background_executor().clone();
        cx.spawn(async move |_, cx| {
            let mut observed: Option<(String, Result<Vec<u8>, String>)> = None;
            loop {
                executor.timer(std::time::Duration::from_millis(500)).await;
                let Ok(path) = state.update(cx, |this, cx| this.appearance.path(cx)) else {
                    break;
                };
                if path.is_empty() {
                    observed = None;
                    continue;
                }
                let read_path = path.clone();
                let contents = executor
                    .spawn(async move {
                        std::fs::read(&read_path)
                            .map_err(|error| format!("Could not reload theme file: {error}"))
                    })
                    .await;
                if observed
                    .as_ref()
                    .is_some_and(|(old_path, old)| old_path == &path && old == &contents)
                {
                    continue;
                }
                observed = Some((path.clone(), contents.clone()));
                if state
                    .update(cx, |this, cx| {
                        if this.appearance.path(cx) != path {
                            return;
                        }
                        this.appearance.error = match contents {
                            Ok(bytes) => std::str::from_utf8(&bytes)
                                .map_err(|error| format!("Invalid theme text: {error}"))
                                .and_then(crate::page::appearance::parse_theme)
                                .map(|config| {
                                    let config = std::rc::Rc::new(config);
                                    Theme::update(cx, |theme| theme.apply_config(&config));
                                })
                                .err(),
                            Err(error) => Some(error),
                        };
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
    }

    fn select_layout(&mut self, name: &str, cx: &mut Context<Self>) {
        if !self.configured {
            if let Err(error) = setup::setup() {
                self.layout.message = Some(format!("Could not set up HyprFlow: {error}"));
                cx.notify();
                return;
            }
            self.configured = setup::is_configured();
            if !self.configured {
                self.layout.message = Some("HyprFlow setup did not complete.".into());
                cx.notify();
                return;
            }
        }
        match crate::config::layouts::save(name) {
            Ok(()) => {
                self.layout.selected = Some(name.to_owned());
                let path = setup::hyprflow_dir().join("layout.lua");
                self.layout.message = Some(match crate::config::layouts::apply(name) {
                    Ok(()) => format!("Saved and applied: {}", path.display()),
                    Err(error) => format!(
                        "Saved to {}, but could not apply now: {error}",
                        path.display()
                    ),
                });
            }
            Err(error) => self.layout.message = Some(format!("Could not save layout: {error}")),
        }
        cx.notify();
    }

    fn handle_keybind_action(
        &mut self,
        action: &KeybindAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            KeybindAction::New => {
                self.keybinds.reset_form(window, cx);
                self.keybinds.show_form = true;
                self.keybinds.message = None;
            }
            KeybindAction::Refresh => match crate::config::keybinds::list() {
                Ok(bindings) => {
                    self.keybinds.reset_form(window, cx);
                    self.keybinds.bindings = bindings;
                    self.keybinds.message = None;
                }
                Err(error) => {
                    self.keybinds.message = Some(format!("Could not refresh keybinds: {error}"))
                }
            },
            KeybindAction::Edit(index) => {
                if let Some(binding) = self.keybinds.bindings.get(*index).cloned() {
                    self.keybinds.reset_form(window, cx);
                    self.keybinds.show_form = true;
                    self.keybinds.editing = Some(*index);
                    self.keybinds.shortcut = Some(binding.shortcut);
                    self.keybinds.command.update(cx, |input, cx| {
                        input.set_value(binding.command.clone(), window, cx)
                    });
                    self.keybinds.description.update(cx, |input, cx| {
                        input.set_value(binding.description.clone(), window, cx)
                    });
                    if binding.is_hyprland {
                        self.keybinds.actions = crate::page::keybinds::hyprland::actions();
                        self.keybinds.source = ActionSource::Hyprland;
                        self.keybinds.selected_command = Some(binding.command);
                    } else if binding.command.starts_with("noctalia msg ") {
                        self.keybinds.refresh_actions();
                        if self
                            .keybinds
                            .actions
                            .iter()
                            .any(|action| action.command == binding.command)
                        {
                            self.keybinds.source = ActionSource::Noctalia;
                            self.keybinds.selected_command = Some(binding.command);
                        }
                    }
                    self.keybinds.message = None;
                }
            }
            KeybindAction::Delete(index) => {
                self.keybinds.deleting = if self.keybinds.deleting == Some(*index) {
                    None
                } else {
                    Some(*index)
                };
            }
            KeybindAction::ConfirmDelete(index) => {
                if self.keybinds.deleting == Some(*index) {
                    if let Some(binding) = self.keybinds.bindings.get(*index).cloned() {
                        match crate::config::keybinds::change(&binding, None) {
                            Ok(()) => {
                                self.keybinds.reset_form(window, cx);
                                self.finish_keybind_change("Keybind deleted from keybinds.lua.");
                            }
                            Err(error) => {
                                self.keybinds.message =
                                    Some(format!("Could not delete keybind: {error}"))
                            }
                        }
                    }
                }
            }
            KeybindAction::Cancel => self.keybinds.reset_form(window, cx),
            KeybindAction::Record => {
                self.keybinds.recording = !self.keybinds.recording;
                self.keybinds.message = None;
                if self.keybinds.recording {
                    window.focus(&self.keybinds.focus, cx);
                }
            }
            KeybindAction::Key(event) if self.keybinds.recording => {
                cx.stop_propagation();
                if event.keystroke.key.eq_ignore_ascii_case("escape") {
                    self.keybinds.recording = false;
                } else if let Some(shortcut) = crate::page::keybinds::shortcut_from_key(event) {
                    self.keybinds.shortcut = Some(shortcut);
                    self.keybinds.recording = false;
                    self.keybinds.message = None;
                }
            }
            KeybindAction::Key(_) => {}
            KeybindAction::Source(source) => {
                self.keybinds.source = *source;
                self.keybinds.message = None;
                if *source == ActionSource::Noctalia {
                    self.keybinds.refresh_actions();
                    self.keybinds.picker_open = true;
                    if self.keybinds.actions.is_empty() {
                        self.keybinds.source = ActionSource::Custom;
                        self.keybinds.picker_open = false;
                        self.keybinds.message =
                            Some("Noctalia actions were not found on this system.".into());
                    }
                } else if *source == ActionSource::Hyprland {
                    self.keybinds.selected_command = None;
                    self.keybinds.actions = crate::page::keybinds::hyprland::actions();
                    self.keybinds.picker_open = true;
                } else {
                    self.keybinds.picker_open = false;
                }
            }
            KeybindAction::Filter(filter) => self.keybinds.filter = *filter,
            KeybindAction::SetPicker(open) => {
                self.keybinds.picker_open = *open;
                if *open {
                    match self.keybinds.source {
                        ActionSource::Noctalia => self.keybinds.refresh_actions(),
                        ActionSource::Hyprland => {
                            self.keybinds.actions = crate::page::keybinds::hyprland::actions()
                        }
                        ActionSource::Custom => {}
                    }
                }
            }
            KeybindAction::Choose(command) => {
                if self
                    .keybinds
                    .actions
                    .iter()
                    .any(|action| action.command == *command)
                {
                    self.keybinds.selected_command = Some(command.clone());
                    self.keybinds.picker_open = false;
                    self.keybinds.message = None;
                    self.keybinds
                        .search
                        .update(cx, |input, cx| input.set_value("", window, cx));
                }
            }
            KeybindAction::Add => self.add_keybind(window, cx),
        }
        cx.notify();
    }

    fn add_keybind(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(shortcut) = self.keybinds.shortcut.as_deref() else {
            self.keybinds.message = Some("Record a shortcut first.".into());
            return;
        };
        let command = match self.keybinds.source {
            ActionSource::Custom => self.keybinds.command.read(cx).value().trim().to_string(),
            ActionSource::Noctalia | ActionSource::Hyprland => {
                self.keybinds.selected_command.clone().unwrap_or_default()
            }
        };
        let description = self
            .keybinds
            .description
            .read(cx)
            .value()
            .trim()
            .to_string();
        if command.is_empty() {
            self.keybinds.message = Some("Choose an action or enter a command.".into());
            return;
        }
        if !self.configured {
            if let Err(error) = setup::setup() {
                self.keybinds.message = Some(format!("Could not set up HyprFlow: {error}"));
                return;
            }
            self.configured = setup::is_configured();
            if !self.configured {
                self.keybinds.message = Some("HyprFlow setup did not complete.".into());
                return;
            }
        }
        let result = if let Some(index) = self.keybinds.editing {
            self.keybinds
                .bindings
                .get(index)
                .map(|binding| {
                    crate::config::keybinds::change_kind(
                        binding,
                        Some((
                            shortcut,
                            &command,
                            self.keybinds.source == ActionSource::Hyprland,
                            &description,
                        )),
                    )
                })
                .unwrap_or_else(|| {
                    Err(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        "The selected keybind is no longer available.",
                    ))
                })
        } else {
            if self.keybinds.source == ActionSource::Hyprland {
                crate::config::keybinds::add_hyprland(shortcut, &command, &description)
            } else {
                crate::config::keybinds::add(shortcut, &command, &description)
            }
        };
        if let Err(error) = result {
            self.keybinds.message = Some(format!("Could not save keybind: {error}"));
            return;
        }
        self.keybinds.reset_form(window, cx);
        self.finish_keybind_change("Keybind saved to keybinds.lua.");
    }

    fn finish_keybind_change(&mut self, success: &str) {
        self.keybinds.message = match crate::config::keybinds::list() {
            Ok(bindings) => {
                self.keybinds.bindings = bindings;
                Some(success.into())
            }
            Err(error) => Some(format!("Saved, but could not refresh the list: {error}")),
        };
        match std::process::Command::new("hyprctl").arg("reload").output() {
            Ok(output) if output.status.success() => {}
            Ok(output) => {
                let detail = if output.stderr.is_empty() {
                    &output.stdout
                } else {
                    &output.stderr
                };
                self.keybinds.message = Some(format!(
                    "Saved, but Hyprland reload failed: {}",
                    String::from_utf8_lossy(detail).trim()
                ));
            }
            Err(error) => {
                self.keybinds.message = Some(format!("Saved, but Hyprland reload failed: {error}"))
            }
        }
    }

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
                    self.animation_error = match std::process::Command::new("hyprctl")
                        .arg("reload")
                        .output()
                    {
                        Ok(output) if output.status.success() => None,
                        Ok(output) => {
                            let detail = if output.stderr.is_empty() {
                                &output.stdout
                            } else {
                                &output.stderr
                            };
                            Some(format!(
                                "Saved, but Hyprland reload failed: {}",
                                String::from_utf8_lossy(detail).trim()
                            ))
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
            })
            .detach();
        }
    }

    fn subscribe_animation_styles(&mut self, cx: &mut Context<Self>) {
        for (index, input) in self.animations.styles.iter().enumerate() {
            cx.subscribe(input, move |this, input, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Blur | InputEvent::PressEnter { .. }) {
                    let style = input.read(cx).value().trim().to_string();
                    if !crate::config::animations::valid_style(&style) {
                        this.animation_error = Some(
                            "Style can contain letters, numbers, spaces, hyphens, and %.".into(),
                        );
                        cx.notify();
                        return;
                    }
                    this.animations.config.animations[index].style =
                        if style.is_empty() { None } else { Some(style) };
                    this.save_animations(cx);
                }
            })
            .detach();
        }
    }

    fn ensure_settings_setup(&mut self) -> std::io::Result<()> {
        if !self.configured {
            setup::setup()?;
            self.configured = setup::is_configured();
            if !self.configured {
                return Err(std::io::Error::other("HyprFlow setup did not complete"));
            }
        }
        Ok(())
    }

    fn save_decoration(&mut self, key: &str, cx: &mut Context<Self>) {
        self.setup_error = self
            .ensure_settings_setup()
            .and_then(|()| self.decoration.save(key, cx))
            .err()
            .map(|error| error.to_string());
        if self.setup_error.is_some() {
            self.decoration = crate::page::decoration::DecorationState::load(cx);
            self.subscribe_decoration_sliders(cx);
        }
        cx.notify();
    }
    fn save_general(&mut self, key: &str, cx: &mut Context<Self>) {
        self.setup_error = self
            .ensure_settings_setup()
            .and_then(|()| self.general.save(key, cx))
            .err()
            .map(|error| error.to_string());
        if self.setup_error.is_some() {
            self.general = crate::page::general::GeneralState::load(cx);
            self.subscribe_general_sliders(cx);
        }
        cx.notify();
    }
    fn subscribe_decoration_sliders(&mut self, cx: &mut Context<Self>) {
        for (key, slider) in self.decoration.slider() {
            cx.subscribe(&slider, move |this, _, event: &SliderEvent, cx| {
                if matches!(event, SliderEvent::Release(_)) {
                    this.save_decoration(key, cx);
                } else {
                    cx.notify();
                }
            })
            .detach();
        }
    }
    fn subscribe_general_sliders(&mut self, cx: &mut Context<Self>) {
        for (key, slider) in self.general.slider() {
            cx.subscribe(&slider, move |this, _, event: &SliderEvent, cx| {
                if matches!(event, SliderEvent::Release(_)) {
                    this.save_general(key, cx);
                }
                cx.notify();
            })
            .detach();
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
            .gap_3()
            .when_some(self.setup_error.clone(), |this, error| {
                this.child(div().text_sm().child(error))
            })
            .when(!self.configured, |this| {
                this.child(
                    Button::new("setup-config")
                        .label("Setup Configuration")
                        .primary()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.handle_setup(cx);
                        })),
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
            titlebar: Some(TitlebarOptions {
                title: Some("HyprFlow".into()),
                ..Default::default()
            }),
            window_background: WindowBackgroundAppearance::Transparent,
            app_id: Some("hyprflow".into()),
            ..Default::default()
        };
        cx.open_window(option, |window, cx| {
            let view = cx.new(|cx| {
                let (animation_config, animation_load_error) =
                    match crate::config::animations::AnimationsConfig::load() {
                        Ok(config) => (config, None),
                        Err(error) => (
                            crate::config::animations::AnimationsConfig::default(),
                            Some(error.to_string()),
                        ),
                    };
                let mut main_window = MainWindow {
                    selected: Page::default(),
                    animations: crate::page::animations::AnimationsState::new(
                        animation_config,
                        window,
                        cx,
                    ),
                    animation_load_error,
                    animation_error: None,

                    decoration: crate::page::decoration::DecorationState::load(cx),

                    general: crate::page::general::GeneralState::load(cx),

                    configured: setup::is_configured(),
                    keybinds: KeybindsState::new(window, cx),
                    monitors: MonitorsState::new(),
                    layout: crate::page::workspaces::LayoutState::new(),
                    window_rules: crate::page::window_rules::WindowRulesState::new(),
                    input: crate::page::input::InputSettingsState::new(window, cx),
                    appearance: crate::page::appearance::AppearanceState::new(window, cx),
                    setup_error: None,
                };

                main_window.subscribe_decoration_sliders(cx);
                main_window.subscribe_general_sliders(cx);
                main_window.subscribe_animation_sliders(cx);
                main_window.subscribe_animation_styles(cx);
                let path = main_window.appearance.path(cx);
                if !path.is_empty() {
                    main_window.appearance.error =
                        crate::page::appearance::apply_theme(&path, cx).err();
                }
                main_window.start_theme_watch(cx);
                cx.subscribe(
                    &main_window.appearance.opacity,
                    |this, _, event: &SliderEvent, cx| {
                        if matches!(event, SliderEvent::Release(_)) {
                            this.appearance.error =
                                this.appearance.save(cx).err().map(|e| e.to_string());
                        }
                        cx.notify();
                    },
                )
                .detach();
                cx.subscribe(
                    &main_window.keybinds.search,
                    |_, _, event: &InputEvent, cx| {
                        if matches!(event, InputEvent::Change) {
                            cx.notify();
                        }
                    },
                )
                .detach();
                cx.subscribe(
                    &main_window.keybinds.list_search,
                    |_, _, event: &InputEvent, cx| {
                        if matches!(event, InputEvent::Change) {
                            cx.notify();
                        }
                    },
                )
                .detach();

                main_window
            });
            // GPUI Kit otherwise paints an opaque theme background behind both panels.
            cx.new(|cx| gpui_kit::base::Root::new(view, window, cx).bg(transparent_black()))
        })
        .expect("Failed to open window");

        cx.activate(true);
    });
}
