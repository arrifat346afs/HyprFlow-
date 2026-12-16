use super::options::LiveOptions;
use std::io;

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            inner_gap: 5.0,
            outer_gap: 5.0,
            border_size: 2.0,
        }
    }
}

pub struct GeneralConfig {
    pub inner_gap: f32,
    pub outer_gap: f32,
    pub border_size: f32,
}

impl GeneralConfig {
    pub fn load() -> io::Result<(Self, Option<String>)> {
        let values =
            LiveOptions::load(&["general.gaps_in", "general.gaps_out", "general.border_size"])?;
        let inner = values.gap("general.gaps_in")?;
        let outer = values.gap("general.gaps_out")?;
        let note = (inner.iter().any(|side| *side != inner[0]) || outer.iter().any(|side| *side != outer[0]))
            .then(|| format!("Loaded per-side gaps (top/right/bottom/left): inner {inner:?}, outer {outer:?}. Each slider shows the top value and sets all four sides when adjusted."));
        Ok((
            Self {
                inner_gap: inner[0],
                outer_gap: outer[0],
                border_size: values.number("general.border_size")?,
            },
            note,
        ))
    }
}
