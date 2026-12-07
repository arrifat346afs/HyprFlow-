use crate::config::{
    animations::{animation::AnimationConfig, bezier::BezierConfig},
    manager::write_config,
    setup::hyprflow_dir,
};
use std::{fs, io};

pub mod animation;
pub mod bezier;
pub mod presets;

#[derive(Debug, Clone, PartialEq)]
pub struct AnimationsConfig {
    pub enabled: bool,
    pub global: AnimationConfig,
    pub curves: Vec<BezierConfig>,
    pub animations: Vec<AnimationConfig>,
}
impl Default for AnimationsConfig {
    fn default() -> Self {
        presets::lightning()
    }
}

impl AnimationsConfig {
    pub fn load() -> io::Result<Self> {
        let text = match fs::read_to_string(hyprflow_dir().join("animations.lua")) {
            Ok(text) => text,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(error) => return Err(error),
        };
        Self::parse(&text)
    }

    fn parse(text: &str) -> io::Result<Self> {
        if text.trim() == "--hyprflow animations settings" || text.trim().is_empty() {
            return Ok(Self::default());
        }
        if !text.starts_with("--gennereted by Hyprflow") {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Animation file is not managed by HyprFlow; editing is disabled to protect it",
            ));
        }
        let invalid = || {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "Invalid HyprFlow animation file; editing is disabled to protect it",
            )
        };
        let mut enabled = None;
        let mut global = None;
        let mut curves = Vec::new();
        let mut animations = Vec::new();
        for line in text.lines().map(str::trim) {
            if line.is_empty() || line.starts_with("--") {
                continue;
            }
            if line == "hl.config({" || line == "})" {
                continue;
            } else if line.starts_with("animations = {") {
                enabled = Some(
                    field(line, "enabled")
                        .and_then(|value| value.parse().ok())
                        .ok_or_else(invalid)?,
                );
            } else if line.starts_with("hl.curve(") {
                let name = line.split('"').nth(1).ok_or_else(invalid)?;
                if !valid_name(name) {
                    return Err(invalid());
                }
                let values: Vec<f32> = line
                    .split_once("points =")
                    .ok_or_else(invalid)?
                    .1
                    .split(|ch: char| !ch.is_ascii_digit() && ch != '.' && ch != '-')
                    .filter(|part| !part.is_empty())
                    .map(str::parse)
                    .collect::<Result<_, _>>()
                    .map_err(|_| invalid())?;
                if values.len() != 4
                    || !values.iter().all(|value| value.is_finite())
                    || !(0.0..=1.0).contains(&values[0])
                    || !(0.0..=1.0).contains(&values[2])
                {
                    return Err(invalid());
                }
                curves.push(BezierConfig::new(
                    name, values[0], values[1], values[2], values[3],
                ));
            } else if line.starts_with("hl.animation(") {
                let leaf = field(line, "leaf").ok_or_else(invalid)?;
                if !valid_name(leaf) {
                    return Err(invalid());
                }
                let enabled = field(line, "enabled")
                    .and_then(|value| value.parse().ok())
                    .ok_or_else(invalid)?;
                let speed: f32 = field(line, "speed")
                    .and_then(|value| value.parse().ok())
                    .ok_or_else(invalid)?;
                if !speed.is_finite() || speed < 0.1 {
                    return Err(invalid());
                }
                let bezier = field(line, "bezier").ok_or_else(invalid)?;
                let style = field(line, "style");
                if !valid_name(bezier) || style.is_some_and(|style| !valid_style(style)) {
                    return Err(invalid());
                }
                let animation = AnimationConfig::new(leaf, enabled, speed, bezier, style);
                if leaf == "global" {
                    global = Some(animation);
                } else {
                    animations.push(animation);
                }
            } else {
                return Err(invalid());
            }
        }
        let (Some(enabled), Some(global)) = (enabled, global) else {
            return Err(invalid());
        };
        // shortcut: the editor supports three curves and nine rules; rebuild its controls before accepting other counts.
        if curves.len() != 3 || animations.len() != 9 {
            return Err(invalid());
        }
        Ok(Self {
            enabled,
            global,
            curves,
            animations,
        })
    }

    pub fn to_lua(&self) -> String {
        let mut content = String::from(
            "--gennereted by Hyprflow\n\
         --menage this file using Hyprflow.\n\n",
        );
        content.push_str(&format!(
            "hl.config({{\n    animations = {{ enabled = {} }},\n}})\n\n",
            self.enabled
        ));
        content.push_str("--bezier curces\n");
        for curve in &self.curves {
            content.push_str(&curve.to_lua());
            content.push_str("\n");
        }
        content.push_str("\n-- Global animation\n");

        content.push_str(&self.global.to_lua());
        content.push_str("\n\n");

        content.push_str("-- Individual animations\n");

        for animation in &self.animations {
            content.push_str(&animation.to_lua());
            content.push('\n');
        }

        content
    }
    pub fn save(&self) -> std::io::Result<()> {
        let lua = self.to_lua();

        let path = hyprflow_dir().join("animations.lua");
        let backup = hyprflow_dir().join("animations.lua.bak");
        if path.exists() && !backup.exists() {
            fs::copy(path, backup)?;
        }

        write_config("animations.lua", &lua)
    }
}

fn field<'a>(line: &'a str, name: &str) -> Option<&'a str> {
    let value = line.split_once(&format!("{name} = "))?.1;
    if let Some(value) = value.strip_prefix('"') {
        value.split_once('"').map(|(value, _)| value)
    } else {
        Some(value.split([',', ' ', '}']).next()?)
    }
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-'))
}

pub fn valid_style(style: &str) -> bool {
    style.len() <= 64
        && style
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, ' ' | '-' | '%'))
}

impl Default for BezierConfig {
    fn default() -> Self {
        Self {
            name: "ease".to_string(),
            x1: 0.25,
            y1: 0.1,
            x2: 0.25,
            y2: 1.0,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_animation_lua() {
        let config = AnimationsConfig::default();
        let lua = config.to_lua();

        println!("{}", lua);

        assert!(lua.contains("hl.config"));
        assert!(lua.contains("hl.curve"));
        assert!(lua.contains("hl.animation"));

        assert!(lua.contains(r#"leaf = "global""#));
        assert!(lua.contains(r#"bezier = "lightning""#));
        assert!(lua.contains(r#"style = "popin 80%""#));

        assert!(!lua.contains("curve ="));
        assert_eq!(config.curves.len(), 3);
        assert_eq!(config.animations.len(), 9);
    }

    #[test]
    fn edits_keep_other_animation_rules() {
        let mut config = AnimationsConfig::default();
        config.curves[0].x1 = 0.42;
        config.animations[0].bezier = "smooth".into();
        let lua = config.to_lua();

        assert!(lua.contains("{0.42, 0.9}"));
        assert!(
            lua.contains("leaf = \"windowsIn\", enabled = true, speed = 2, bezier = \"smooth\"")
        );
        assert!(lua.contains("leaf = \"specialWorkspace\""));
        assert_eq!(lua.matches("hl.animation(").count(), 10);
    }

    #[test]
    fn generated_animation_round_trip() {
        let mut config = AnimationsConfig::default();
        config.curves[0].y2 = 1.31;
        config.animations[0].speed = 3.25;
        let parsed = AnimationsConfig::parse(&config.to_lua()).unwrap();
        assert_eq!(parsed.curves[0].y2, 1.31);
        assert_eq!(parsed.animations[0].speed, 3.25);
        assert_eq!(parsed.animations.len(), config.animations.len());
        assert!(AnimationsConfig::parse("hl.animation({})").is_err());
        assert!(valid_style("popin 80%"));
        assert!(!valid_style("popin \"80%\""));
    }

    #[test]
    fn instant_preset_disables_every_animation() {
        let instant = presets::Preset::Instant.config();
        assert!(!instant.enabled);
        assert!(!instant.global.enabled);
        assert!(
            instant
                .animations
                .iter()
                .all(|animation| !animation.enabled && animation.bezier == "instant")
        );
        assert!(
            instant
                .to_lua()
                .contains("animations = { enabled = false }")
        );

        let smooth = presets::Preset::Smooth.config();
        assert_eq!(smooth.global.bezier, "smooth");
        assert!(
            smooth
                .animations
                .iter()
                .all(|animation| animation.bezier == "smooth")
        );
    }
}
