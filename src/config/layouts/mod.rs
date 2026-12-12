use std::{fs, io, process::Command};

use super::{manager::write_config, setup::hyprflow_dir};

pub const LAYOUTS: [(&str, &str); 4] = [
    ("dwindle", "Binary splits that adapt as windows open"),
    ("master", "One main window with a secondary stack"),
    ("scrolling", "Columns on a horizontal scrolling workspace"),
    ("monocle", "One tiled window visible at a time"),
];

pub fn load() -> io::Result<String> {
    let path = hyprflow_dir().join("layout.lua");
    match fs::read_to_string(path) {
        Ok(content) if content.trim().is_empty() => current(),
        Ok(content) => {
            let name = content
                .trim()
                .strip_prefix("hl.config({ general = { layout = \"")
                .and_then(|value| value.strip_suffix("\" } })"))
                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Invalid layout.lua"))?;
            if valid(name) {
                Ok(name.to_owned())
            } else {
                Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Unknown layout in layout.lua",
                ))
            }
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => current(),
        Err(error) => Err(error),
    }
}

fn current() -> io::Result<String> {
    let output = Command::new("hyprctl")
        .args(["-j", "getoption", "general.layout"])
        .output()?;
    if !output.status.success() {
        return Err(io::Error::other(
            String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        ));
    }
    let value: serde_json::Value = serde_json::from_slice(&output.stdout)?;
    value["str"].as_str().map(str::to_owned).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "Hyprland did not return a layout",
        )
    })
}

pub fn valid(name: &str) -> bool {
    LAYOUTS.iter().any(|(layout, _)| *layout == name)
}

pub fn save(name: &str) -> io::Result<()> {
    if !valid(name) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Unsupported layout",
        ));
    }
    write_config("layout.lua", &format!("{}\n", layout_lua(name)))
}

pub fn apply(name: &str) -> io::Result<()> {
    if !valid(name) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Unsupported layout",
        ));
    }
    let output = Command::new("hyprctl")
        .args(["eval", &layout_lua(name)])
        .output()?;
    if output.status.success() {
        Ok(())
    } else {
        Err(io::Error::other(
            String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        ))
    }
}

fn layout_lua(name: &str) -> String {
    format!("hl.config({{ general = {{ layout = \"{name}\" }} }})")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_builtin_layouts_are_accepted() {
        assert_eq!(LAYOUTS.len(), 4);
        for (layout, _) in LAYOUTS {
            assert!(valid(layout));
        }
        assert!(!valid("dwindle\" } }) os.execute('x')"));
        assert_eq!(
            layout_lua("master"),
            "hl.config({ general = { layout = \"master\" } })"
        );
    }
}
