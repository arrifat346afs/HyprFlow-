use std::{fs, path::Path, rc::Rc};

use crate::{
    components::{
        card::{BackgroundOpacity, SettingCard},
        slider::{create_slider, slider_row},
    },
    config::setup,
};
use gpui_kit::base::slider::SliderState;
use gpui_kit::base::{h_flex, v_flex};
use gpui_kit::component::{
    Theme, ThemeConfig, ThemeSet,
    button::{Button, ButtonVariants},
    input::{Input, InputState},
};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{App, AppContext, Entity, IntoElement, ParentElement, Styled, div};

pub struct AppearanceState {
    pub path: Entity<InputState>,
    pub opacity: Entity<SliderState>,
    pub error: Option<String>,
}

impl AppearanceState {
    pub fn new(window: &mut gpui_kit::Window, cx: &mut App) -> Self {
        let (path_value, opacity_value) = load_preferences();
        let path =
            cx.new(|cx| InputState::new(window, cx).placeholder("/path/to/generated-colors.json"));
        path.update(cx, |input, cx| input.set_value(path_value, window, cx));
        let opacity = create_slider(0.2, 1.0, opacity_value, 0.01, cx);
        cx.set_global(BackgroundOpacity(opacity.clone()));
        Self {
            path,
            opacity,
            error: None,
        }
    }

    pub fn path(&self, cx: &App) -> String {
        self.path.read(cx).value().trim().to_owned()
    }

    pub fn opacity(&self, cx: &App) -> f32 {
        self.opacity.read(cx).value().start()
    }

    pub fn save(&self, cx: &App) -> std::io::Result<()> {
        save_preferences(&self.path(cx), self.opacity(cx))
    }
}

pub fn render(
    state: &AppearanceState,
    cx: &App,
    on_apply: impl Fn(&gpui_kit::ClickEvent, &mut gpui_kit::Window, &mut App) + 'static,
) -> impl IntoElement {
    crate::page::page_layout(
        "Appearance",
        "Load generated colors and adjust HyprFlow background transparency.",
        v_flex().gap_4()
            .when_some(state.error.clone(), |this, error| this.child(div().text_sm().child(error)))
            .child(SettingCard::new(
                "Live color theme",
                "Choose a GPUI Kit theme or a Matugen/Noctalia palette JSON file. Changes reload automatically.",
                v_flex().gap_3()
                    .child(Input::new(&state.path).w_full())
                    .child(h_flex().justify_end().child(Button::new("apply-theme-file").label("Load theme").primary().on_click(on_apply))),
            ))
            .child(SettingCard::new(
                "Background opacity",
                "Cards stay 10 percentage points more opaque than the background, up to 100%.",
                slider_row("Opacity", &state.opacity, cx),
            )),
    )
}

fn preferences_path() -> std::path::PathBuf {
    setup::hyprflow_dir().join("appearance.json")
}

fn load_preferences() -> (String, f32) {
    fs::read_to_string(preferences_path())
        .ok()
        .and_then(|source| serde_json::from_str::<serde_json::Value>(&source).ok())
        .map(|value| {
            (
                value
                    .get("theme_file")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_owned(),
                value
                    .get("background_opacity")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(1.0) as f32,
            )
        })
        .unwrap_or_else(|| (String::new(), 1.0))
}

fn save_preferences(path: &str, opacity: f32) -> std::io::Result<()> {
    fs::create_dir_all(setup::hyprflow_dir())?;
    fs::write(
        preferences_path(),
        serde_json::to_vec_pretty(&serde_json::json!({
            "theme_file": path,
            "background_opacity": opacity.clamp(0.2, 1.0),
        }))?,
    )
}

pub fn parse_theme(source: &str) -> Result<ThemeConfig, String> {
    let value: serde_json::Value =
        serde_json::from_str(source).map_err(|e| format!("Invalid theme JSON: {e}"))?;
    if value.get("themes").is_some() {
        let set: ThemeSet =
            serde_json::from_value(value).map_err(|e| format!("Invalid theme file: {e}"))?;
        return set
            .themes
            .into_iter()
            .next()
            .ok_or_else(|| "Theme file contains no themes".into());
    }
    if value.get("colors").is_some() {
        return serde_json::from_value(value).map_err(|e| format!("Invalid theme file: {e}"));
    }

    let object = value.as_object().ok_or("Theme must be a JSON object")?;
    let color = |key: &str, fallback: &str| -> Result<String, String> {
        let text = object
            .get(key)
            .map(|v| {
                v.as_str()
                    .ok_or_else(|| format!("{key} must be a color string"))
            })
            .transpose()?
            .unwrap_or(fallback);
        if text.len() != 7 || !text.starts_with('#') || u32::from_str_radix(&text[1..], 16).is_err()
        {
            return Err(format!("{key} must be a #RRGGBB color"));
        }
        Ok(text.to_owned())
    };
    let background = color("background", "#200f0c")?;
    let foreground = color("backgroundText", "#fddbd4")?;
    let surface = color("surface", &background)?;
    let surface_text = color("surfaceText", &foreground)?;
    let muted = color("surfaceContainerLow", &surface)?;
    let hover = color("surfaceContainerHigh", &muted)?;
    let active = color("surfaceContainerHighest", &hover)?;
    let muted_text = color("surfaceVariantText", &foreground)?;
    let primary = color("primary", &foreground)?;
    let secondary = color("secondary", &primary)?;
    let error = color("error", &primary)?;
    let warning = color("warning", &primary)?;
    let info = color("info", &primary)?;
    let primary_text = color("primaryText", &background)?;
    let border = color("outline", &muted_text)?;
    let mut colors = serde_json::Map::new();
    for (keys, value) in [
        (
            vec!["background", "list.background", "table.background"],
            &background,
        ),
        (
            vec!["foreground", "sidebar.foreground", "group_box.foreground"],
            &foreground,
        ),
        (
            vec![
                "popover.background",
                "accordion.background",
                "tab.background",
            ],
            &surface,
        ),
        (
            vec![
                "muted.background",
                "sidebar.background",
                "group_box.background",
                "button.background",
                "switch.background",
                "secondary.background",
            ],
            &muted,
        ),
        (
            vec!["muted.foreground", "description_list.label.foreground"],
            &muted_text,
        ),
        (
            vec![
                "accent.background",
                "list.hover.background",
                "button.hover.background",
                "secondary.hover.background",
            ],
            &hover,
        ),
        (
            vec![
                "accent.foreground",
                "button.foreground",
                "secondary.foreground",
                "sidebar.accent.foreground",
            ],
            &surface_text,
        ),
        (
            vec!["button.active.background", "secondary.active.background"],
            &active,
        ),
        (
            vec![
                "primary.background",
                "ring",
                "caret",
                "link",
                "slider.background",
            ],
            &primary,
        ),
        (vec!["primary.foreground"], &primary_text),
        (
            vec![
                "switch.thumb.background",
                "base.cyan",
                "base.magenta",
                "base.green",
            ],
            &secondary,
        ),
        (
            vec!["border", "input.border", "sidebar.border", "window.border"],
            &border,
        ),
        (vec!["base.blue"], &primary),
        (vec!["danger.background", "base.red"], &error),
        (vec!["warning.background", "base.yellow"], &warning),
        (vec!["info.background"], &info),
    ] {
        for key in keys {
            colors.insert(key.into(), value.clone().into());
        }
    }
    let mode = if is_light(&background) {
        "light"
    } else {
        "dark"
    };
    serde_json::from_value(
        serde_json::json!({"name":"Generated palette", "mode":mode, "colors":colors}),
    )
    .map_err(|e| format!("Invalid palette colors: {e}"))
}

fn is_light(hex: &str) -> bool {
    let rgb = u32::from_str_radix(&hex[1..], 16).unwrap_or_default();
    (299 * ((rgb >> 16) & 255) + 587 * ((rgb >> 8) & 255) + 114 * (rgb & 255)) / 1000 > 128
}

pub fn apply_theme(path: &str, cx: &mut App) -> Result<(), String> {
    if path.trim().is_empty() {
        return Ok(());
    }
    let source = fs::read_to_string(Path::new(path.trim()))
        .map_err(|e| format!("Could not read theme file: {e}"))?;
    let config = Rc::new(parse_theme(&source)?);
    Theme::update(cx, |theme| theme.apply_config(&config));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_generated_palette_and_gpui_theme_set() {
        assert!(parse_theme(r##"{"background":"#101820","primary":"#ffcc00"}"##).is_ok());
        assert!(
            parse_theme(
                r##"{"themes":[{"name":"test","mode":"dark","colors":{"background":"#101820"}}]}"##
            )
            .is_ok()
        );
        assert!(parse_theme(r##"{"primary":"bad"}"##).is_err());
    }
}
