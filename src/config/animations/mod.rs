use crate::config::{animations::{ animation::AnimationConfig, bezier::BezierConfig }, manager::write_config};

pub mod animation;
pub mod bezier;
pub mod presets;

#[derive(Debug, Clone)]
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
    pub fn to_lua(&self) -> String {
        let mut content = String::from(
            "--gennereted by Hyprflow\n\
         --menage this file using Hyprflow.\n\n"
        );
        content.push_str(
            &format!("hl.config({{\n    animations = {{ enabled = {} }},\n}})\n\n", self.enabled)
        );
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

        write_config("animations.lua", &lua)
    }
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
}
