use crate::config::animations::{AnimationsConfig, animation::AnimationConfig, bezier::BezierConfig};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Preset {
    Lightning,
    Smooth,
    Instant,
}

impl Preset {
    pub const ALL: [Self; 3] = [Self::Lightning, Self::Smooth, Self::Instant];

    pub fn label(self) -> &'static str {
        match self {
            Self::Lightning => "Lightning",
            Self::Smooth => "Smooth",
            Self::Instant => "Instant",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Lightning => "Quick window motion with gentle fades.",
            Self::Smooth => "Longer, softer motion throughout the desktop.",
            Self::Instant => "Turn off animations for immediate changes.",
        }
    }

    pub fn config(self) -> AnimationsConfig {
        match self {
            Self::Lightning => lightning(),
            Self::Smooth => smooth(),
            Self::Instant => instant(),
        }
    }
}

pub fn lightning() -> AnimationsConfig {
    AnimationsConfig {
        enabled: true,

        global: AnimationConfig::new(
            "global",
            true,
            1.15,
            "default",
            None,
        ),

        curves: vec![
            BezierConfig::new(
                "lightning",
                0.05, 0.9, 0.1, 1.05,
            ),

            BezierConfig::new(
                "smooth",
                0.25, 1.0, 0.5, 1.0,
            ),

            BezierConfig::new(
                "instant",
                0.0, 1.0, 0.0, 1.0,
            ),
        ],

        animations: vec![
            AnimationConfig::new(
                "windowsIn",
                true,
                2.0,
                "lightning",
                Some("popin 80%"),
            ),

            AnimationConfig::new(
                "windowsOut",
                true,
                1.5,
                "lightning",
                Some("popin 80%"),
            ),

            AnimationConfig::new(
                "windowsMove",
                true,
                1.5,
                "instant",
                Some("slide"),
            ),

            AnimationConfig::new(
                "fade",
                true,
                2.0,
                "smooth",
                None,
            ),

            AnimationConfig::new(
                "layers",
                true,
                2.0,
                "lightning",
                Some("fade"),
            ),

            AnimationConfig::new(
                "layersIn",
                true,
                2.0,
                "lightning",
                Some("fade"),
            ),

            AnimationConfig::new(
                "layersOut",
                true,
                1.5,
                "lightning",
                Some("fade"),
            ),

            AnimationConfig::new(
                "workspaces",
                true,
                2.5,
                "lightning",
                Some("slidefade 20%"),
            ),

            AnimationConfig::new(
                "specialWorkspace",
                true,
                2.5,
                "lightning",
                Some("slide"),
            ),
        ],
    }
}

pub fn smooth() -> AnimationsConfig {
    let mut config = lightning();

    config.global.speed = 4.0;
    config.global.bezier = "smooth".to_string();

    for animation in &mut config.animations {
        animation.speed = 4.0;
        animation.bezier = "smooth".to_string();
    }

    config
}

pub fn instant() -> AnimationsConfig {
    let mut config = lightning();
    config.enabled = false;
    config.global.enabled = false;
    config.global.speed = 0.1;
    config.global.bezier = "instant".to_string();
    for animation in &mut config.animations {
        animation.enabled = false;
        animation.speed = 0.1;
        animation.bezier = "instant".to_string();
    }
    config
}

