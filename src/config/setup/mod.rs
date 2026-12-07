use std::{ fs };
use std::io::{ self, Write };
use std::path::PathBuf;

//Locate the Hyprland configuration directory.
// Returns the location of the existing Hyprland configuration directory. ~/.config/hypr/
pub fn config_dir() -> PathBuf {
    dirs::config_dir().expect("could not find the config directory").join("hypr")
}
//Create the managed directory.
// Determines where our application will store its configuration files. ~/.config/hypr/hyprflow/
// this function only returns the path. It doesn't create the directory.
pub fn hyprflow_dir() -> PathBuf {
    config_dir().join("hyprflow")
}

// Returns the location of the original Hyprland configuration file.~/.config/hypr/hyprland.lua
pub fn main_config() -> PathBuf {
    config_dir().join("hyprland.lua")
}

//Physically create the Hyprflow directory.

// If the directory already exists, nothing will be overwritten.

pub fn create_hyprflow_dir() -> io::Result<()> {
    let directory = hyprflow_dir();
    fs::create_dir_all(directory)?;
    Ok(())
}

// Create an individual configuration file
pub fn create_config_file(filename: &str, content: &str) -> io::Result<()> {
    let path = hyprflow_dir().join(filename);
    if !path.exists() {
        fs::write(path, content)?;
    }
    Ok(())
}

pub fn create_config_files() -> io::Result<()> {
    create_config_file("general.lua", "-- Hyprflow general settings\n")?;

    create_config_file("decoration.lua", "-- Hyprflow decoration settings\n")?;

    create_config_file("keybinds.lua", "-- Hyprflow keybind settings\n")?;
    create_config_file("animations.lua", "--hyprflow animations settings\n")?;

    Ok(())
}

pub fn create_init_file() -> io::Result<()> {
    let content =
        r#"
        require("hyprflow.decoration")
        require("hyprflow.general")
        require("hyprflow.keybinds")
        require("hyprflow.animations")
        "#;

    create_config_file("init.lua", content)?;
    ensure_animation_import(&hyprflow_dir().join("init.lua"))?;

    Ok(())
}

fn ensure_animation_import(path: &std::path::Path) -> io::Result<()> {
    let import = r#"require("hyprflow.animations")"#;
    if !fs::read_to_string(path)?.lines().any(|line| line.trim() == import) {
        writeln!(fs::OpenOptions::new().append(true).open(path)?, "\n{import}")?;
    }
    Ok(())
}

pub fn backup_config() -> io::Result<()> {
    let directory = config_dir();
    let original = directory.join("hyprland.lua");
    let backup = directory.join("hyprland.lua.backup");
    if !backup.exists() {
        fs::copy(original, backup)?;
    }
    Ok(())
}
pub fn register_hyprflow() -> io::Result<()> {
    let path = main_config();

    let content = fs::read_to_string(&path)?;

    let import = r#"require("hyprflow.init")"#;

    if content.lines().any(|line| line.trim() == import) {
        return Ok(());
    }

    let mut file = fs::OpenOptions::new().append(true).open(&path)?;

    writeln!(file, "\n-- Hyprflow configuration\n{}", import)?;

    Ok(())
}

pub fn is_configured() -> bool {
    let directory = hyprflow_dir();

    let files = ["init.lua", "general.lua", "decoration.lua", "keybinds.lua", "animations.lua"];

    let files_exist = files.iter().all(|file| {
        directory.join(file).is_file()
    });

    let registered = fs::read_to_string(main_config())
        .map(|content| {
            content.lines().any(|line| {
                line.trim() == r#"require("hyprflow.init")"#
            })
        })
        .unwrap_or(false);

    let animations_loaded = fs::read_to_string(directory.join("init.lua"))
        .map(|content| content.lines().any(|line| line.trim() == r#"require("hyprflow.animations")"#))
        .unwrap_or(false);

    files_exist && registered && animations_loaded
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repairs_existing_init_without_duplicate_imports() {
        let file = tempfile::NamedTempFile::new().unwrap();
        fs::write(file.path(), "require(\"hyprflow.general\")\n").unwrap();
        ensure_animation_import(file.path()).unwrap();
        ensure_animation_import(file.path()).unwrap();
        let content = fs::read_to_string(file.path()).unwrap();
        assert!(content.contains("require(\"hyprflow.general\")"));
        assert_eq!(content.matches("require(\"hyprflow.animations\")").count(), 1);
    }
}

pub fn setup() -> io::Result<()> {
    let main_config = main_config();

    // Ensure the original configuration exists
    fs::metadata(&main_config)?;

    backup_config()?;

    create_hyprflow_dir()?;

    create_config_files()?;

    create_init_file()?;

    register_hyprflow()?;

    Ok(())
}
