use super::options::LiveOptions;
use std::io;

pub struct DecorationConfig {
    pub rounding: f32,
    pub blur: bool,
    pub blur_size: u32,
    pub blur_passes: u32,
    pub blur_vibrancy: f32,
    pub blur_noise: f32,
    pub blur_ignore_opacity: bool,
    pub blur_new_optimizations: bool,
    pub shadows: bool,
    pub active_opacity: f32,
    pub inactive_opacity: f32,
}

impl Default for DecorationConfig {
    fn default() -> Self {
        Self {
            rounding: 10.0,
            blur: true,
            blur_size: 6,
            blur_passes: 4,
            blur_vibrancy: 0.12,
            blur_noise: 0.035,
            blur_ignore_opacity: true,
            blur_new_optimizations: true,
            shadows: true,
            active_opacity: 1.0,
            inactive_opacity: 0.9,
        }
    }
}

impl DecorationConfig {
    pub fn load() -> io::Result<Self> {
        let values = LiveOptions::load(&[
            "decoration.rounding",
            "decoration.blur.enabled",
            "decoration.blur.size",
            "decoration.blur.passes",
            "decoration.blur.vibrancy",
            "decoration.blur.noise",
            "decoration.blur.ignore_opacity",
            "decoration.blur.new_optimizations",
            "decoration.shadow.enabled",
            "decoration.active_opacity",
            "decoration.inactive_opacity",
        ])?;
        Ok(Self {
            rounding: values.number("decoration.rounding")?,
            blur: values.boolean("decoration.blur.enabled")?,
            blur_size: values.number("decoration.blur.size")? as u32,
            blur_passes: values.number("decoration.blur.passes")? as u32,
            blur_vibrancy: values.number("decoration.blur.vibrancy")?,
            blur_noise: values.number("decoration.blur.noise")?,
            blur_ignore_opacity: values.boolean("decoration.blur.ignore_opacity")?,
            blur_new_optimizations: values.boolean("decoration.blur.new_optimizations")?,
            shadows: values.boolean("decoration.shadow.enabled")?,
            active_opacity: values.number("decoration.active_opacity")?,
            inactive_opacity: values.number("decoration.inactive_opacity")?,
        })
    }
}
