use std::{collections::HashMap, fs, io, process::Command};

use serde_json::Value;

use super::{manager::write_config, setup::hyprflow_dir};

pub struct LiveOptions(HashMap<String, Value>);

impl LiveOptions {
    pub fn load(keys: &[&str]) -> io::Result<Self> {
        let commands = keys
            .iter()
            .map(|key| format!("getoption {key}"))
            .collect::<Vec<_>>()
            .join("; ");
        let output = Command::new("hyprctl")
            .args(["-j", "--batch", &commands])
            .output()?;
        if !output.status.success() {
            return Err(io::Error::other(
                String::from_utf8_lossy(&output.stderr).trim().to_owned(),
            ));
        }
        Self::parse(&output.stdout, keys)
    }

    fn parse(bytes: &[u8], keys: &[&str]) -> io::Result<Self> {
        // hyprctl batch replies are successive JSON objects, not a JSON array.
        let mut values = HashMap::new();
        for result in serde_json::Deserializer::from_slice(bytes).into_iter::<Value>() {
            let value = result?;
            let key = value["option"]
                .as_str()
                .ok_or_else(|| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        "Hyprland returned an invalid option",
                    )
                })?
                .to_owned();
            values.insert(key, value);
        }
        for key in keys {
            if !values.contains_key(*key) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("Hyprland did not return {key}"),
                ));
            }
        }
        Ok(Self(values))
    }

    pub fn number(&self, key: &str) -> io::Result<f32> {
        self.0
            .get(key)
            .and_then(|value| value["float"].as_f64().or_else(|| value["int"].as_f64()))
            .filter(|number| number.is_finite() && number.abs() <= f32::MAX as f64)
            .map(|number| number as f32)
            .ok_or_else(|| invalid_value(key))
    }

    pub fn boolean(&self, key: &str) -> io::Result<bool> {
        self.0
            .get(key)
            .and_then(|value| {
                value["bool"]
                    .as_bool()
                    .or_else(|| match value["int"].as_i64() {
                        Some(0) => Some(false),
                        Some(1) => Some(true),
                        _ => None,
                    })
            })
            .ok_or_else(|| invalid_value(key))
    }

    pub fn text(&self, key: &str) -> io::Result<String> {
        let text = self
            .0
            .get(key)
            .and_then(|value| value["str"].as_str())
            .ok_or_else(|| invalid_value(key))?;
        Ok(if text.eq_ignore_ascii_case("[[EMPTY]]") {
            String::new()
        } else {
            text.to_owned()
        })
    }

    pub fn gap(&self, key: &str) -> io::Result<[f32; 4]> {
        let text = self
            .0
            .get(key)
            .and_then(|value| value["css"].as_str())
            .ok_or_else(|| invalid_value(key))?;
        let parts = text
            .split_whitespace()
            .map(str::parse::<f32>)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| invalid_value(key))?;
        if parts.iter().any(|value| !value.is_finite()) {
            return Err(invalid_value(key));
        }
        match parts.as_slice() {
            [a] => Ok([*a; 4]),
            [a, b] => Ok([*a, *b, *a, *b]),
            [a, b, c] => Ok([*a, *b, *c, *b]),
            [a, b, c, d] => Ok([*a, *b, *c, *d]),
            _ => Err(invalid_value(key)),
        }
    }
}

fn invalid_value(key: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        format!("Invalid value for {key}"),
    )
}

#[derive(Clone, Debug, PartialEq)]
pub enum OptionValue {
    Number(f32),
    Boolean(bool),
    Text(String),
}

pub fn lua_string(value: &str) -> String {
    let mut result = String::from("\"");
    for character in value.chars() {
        match character {
            '\\' => result.push_str("\\\\"),
            '"' => result.push_str("\\\""),
            character if character.is_ascii_control() => {
                result.push_str(&format!("\\x{:02x}", character as u32))
            }
            character => result.push(character),
        }
    }
    result.push('"');
    result
}

pub fn option_lua(key: &str, value: &OptionValue) -> io::Result<String> {
    if key.split('.').any(|part| {
        part.is_empty()
            || !part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    }) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Invalid option name",
        ));
    }
    let mut value = match value {
        OptionValue::Number(number) if number.is_finite() => number.to_string(),
        OptionValue::Number(_) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Value must be finite",
            ));
        }
        OptionValue::Boolean(boolean) => boolean.to_string(),
        OptionValue::Text(text) => lua_string(text),
    };
    for part in key.rsplit('.') {
        value = format!("{{ [{}] = {value} }}", lua_string(part));
    }
    Ok(format!("hl.config({value})"))
}

pub fn save(filename: &str, key: &str, value: &OptionValue) -> io::Result<()> {
    let lua = option_lua(key, value)?;
    let path = hyprflow_dir().join(filename);
    if fs::symlink_metadata(&path)?.file_type().is_symlink() {
        return Err(io::Error::other(
            "The managed settings file is a symlink; edit its target directly",
        ));
    }
    let content = fs::read_to_string(path)?;
    let updated = update_content(&content, key, &lua)?;
    let output = Command::new("hyprctl").args(["eval", &lua]).output()?;
    if !output.status.success() || String::from_utf8_lossy(&output.stdout).trim() != "ok" {
        return Err(io::Error::other(format!(
            "Hyprland rejected {key}: {} {}",
            String::from_utf8_lossy(&output.stdout).trim(),
            String::from_utf8_lossy(&output.stderr).trim()
        )));
    }
    write_config(filename, &updated).map_err(|error| {
        io::Error::other(format!(
            "Applied for this session, but could not save: {error}"
        ))
    })
}

fn update_content(content: &str, key: &str, lua: &str) -> io::Result<String> {
    let marker = format!("-- HyprFlow option: {key}");
    if let Some(start) = content.lines().position(|line| line == marker) {
        let mut lines = content.lines().map(str::to_owned).collect::<Vec<_>>();
        if !lines
            .get(start + 1)
            .is_some_and(|line| line.starts_with("hl.config("))
            || lines.iter().skip(start + 1).any(|line| line == &marker)
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Invalid managed option block",
            ));
        }
        lines[start + 1] = lua.to_owned();
        Ok(lines.join("\n") + "\n")
    } else {
        Ok(format!(
            "{content}{}{marker}\n{lua}\n",
            if content.is_empty() || content.ends_with('\n') {
                ""
            } else {
                "\n"
            }
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires a running Hyprland session; reads settings without changing them"]
    fn loads_running_hyprland_settings() {
        let live = LiveOptions::load(&[
            "general.gaps_in",
            "general.gaps_out",
            "general.border_size",
            "decoration.rounding",
        ])
        .unwrap();
        let (general, _) = crate::config::general::GeneralConfig::load().unwrap();
        let decoration = crate::config::decoration::DecorationConfig::load().unwrap();
        let input = crate::config::input::load().unwrap();
        assert_eq!(general.inner_gap, live.gap("general.gaps_in").unwrap()[0]);
        assert_eq!(general.outer_gap, live.gap("general.gaps_out").unwrap()[0]);
        assert_eq!(
            general.border_size,
            live.number("general.border_size").unwrap()
        );
        assert_eq!(
            decoration.rounding,
            live.number("decoration.rounding").unwrap()
        );
        assert_eq!(input.len(), crate::config::input::SETTINGS.len());
        eprintln!(
            "Loaded General, Decoration, and {} input settings from Hyprland",
            input.len()
        );
    }

    #[test]
    fn parses_batch_types_empty_strings_and_css_gaps() {
        let values = LiveOptions::parse(
            br#"{"option":"general.gaps_in","css":"4 8 12 16"}
            {"option":"input.kb_variant","str":"[[EMPTY]]"}
            {"option":"decoration.blur.enabled","bool":true}
            {"option":"input.repeat_rate","int":42}"#,
            &["general.gaps_in", "input.repeat_rate"],
        )
        .unwrap();
        assert_eq!(values.gap("general.gaps_in").unwrap(), [4., 8., 12., 16.]);
        assert_eq!(values.text("input.kb_variant").unwrap(), "");
        assert!(values.boolean("decoration.blur.enabled").unwrap());
        assert_eq!(values.number("input.repeat_rate").unwrap(), 42.);
        assert!(LiveOptions::parse(b"{}", &["general.gaps_in"]).is_err());
        assert!(values.number("input.kb_variant").is_err());
    }

    #[test]
    fn updates_only_the_selected_option_and_preserves_border_colors() {
        let original =
            "-- My theme\nhl.config({ general = { [\"col.active_border\"] = \"rgb(ff0000)\" } })\n";
        let gap = option_lua("general.gaps_in", &OptionValue::Number(8.)).unwrap();
        let updated = update_content(original, "general.gaps_in", &gap).unwrap();
        let changed = option_lua("general.gaps_in", &OptionValue::Number(12.)).unwrap();
        let updated = update_content(&updated, "general.gaps_in", &changed).unwrap();
        assert!(updated.starts_with(original));
        assert_eq!(
            updated
                .matches("-- HyprFlow option: general.gaps_in")
                .count(),
            1
        );
        assert!(updated.contains(&changed));
        assert!(!updated.contains(&gap));
        assert!(!updated.contains("gaps_out"));
    }

    #[test]
    fn safely_quotes_lua_and_hyphenated_input_keys() {
        assert_eq!(
            option_lua("input.touchpad.tap-to-click", &OptionValue::Boolean(true)).unwrap(),
            "hl.config({ [\"input\"] = { [\"touchpad\"] = { [\"tap-to-click\"] = true } } })"
        );
        assert_eq!(lua_string("us\"\\\n"), "\"us\\\"\\\\\\x0a\"");
        assert!(option_lua("input.;bad", &OptionValue::Number(1.)).is_err());
        assert!(option_lua("input.sensitivity", &OptionValue::Number(f32::NAN)).is_err());
    }
}
