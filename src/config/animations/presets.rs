use crate::config::animations::{AnimationsConfig, animation::AnimationConfig, bezier::BezierConfig};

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

    for animation in &mut config.animations {
        animation.speed = 4.0;
        animation.bezier = "smooth".to_string();
    }

    config
}

