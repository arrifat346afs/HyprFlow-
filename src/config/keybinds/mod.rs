use std::{fs, io};

use super::{manager::write_config, setup::hyprflow_dir};

const FILE: &str = "keybinds.lua";

#[derive(Clone)]
pub struct Binding {
    pub shortcut: String,
    pub command: String,
    pub is_hyprland: bool,
    line_index: usize,
    original: String,
}

fn parse_string(input: &str) -> Option<(String, &str)> {
    let mut chars = input.char_indices();
    if chars.next()?.1 != '"' {
        return None;
    }
    let mut value = String::new();
    while let Some((index, character)) = chars.next() {
        match character {
            '"' => return Some((value, &input[index + 1..])),
            '\\' => {
                let escaped = chars.next()?.1;
                value.push(match escaped {
                    '\\' => '\\',
                    '"' => '"',
                    'n' => '\n',
                    'r' => '\r',
                    't' => '\t',
                    'x' => {
                        let hex = format!("{}{}", chars.next()?.1, chars.next()?.1);
                        char::from(u8::from_str_radix(&hex, 16).ok()?)
                    }
                    _ => return None,
                });
            }
            character => value.push(character),
        }
    }
    None
}

// shortcut: Only single-line exec_cmd binds are editable; use a Lua parser if arbitrary bind expressions need editing.
fn parse_binding(line: &str, line_index: usize) -> Option<Binding> {
    let line = line.trim();
    let rest = line.strip_prefix("hl.bind(")?;
    let (shortcut, rest) = parse_string(rest)?;
    let (command, is_hyprland) = if let Some(rest) = rest.strip_prefix(", hl.dsp.exec_cmd(") {
        let (command, rest) = parse_string(rest)?;
        if rest != "))" {
            return None;
        }
        (command, false)
    } else {
        let command = rest.strip_prefix(", ")?.strip_suffix(')')?;
        if !command.starts_with("hl.dsp.") || command.contains('\n') {
            return None;
        }
        (command.to_string(), true)
    };
    Some(Binding {
        shortcut,
        command,
        is_hyprland,
        line_index,
        original: line.to_string(),
    })
}

fn binding_line(shortcut: &str, command: &str) -> String {
    format!(
        "hl.bind({}, hl.dsp.exec_cmd({}))",
        lua_string(shortcut),
        lua_string(command.trim())
    )
}

fn dispatcher_line(shortcut: &str, dispatcher: &str) -> String {
    format!("hl.bind({}, {})", lua_string(shortcut), dispatcher)
}

fn lua_string(value: &str) -> String {
    let mut quoted = String::from("\"");
    for character in value.chars() {
        match character {
            '\\' => quoted.push_str("\\\\"),
            '"' => quoted.push_str("\\\""),
            '\n' => quoted.push_str("\\n"),
            '\r' => quoted.push_str("\\r"),
            '\t' => quoted.push_str("\\t"),
            character if character.is_control() => {
                quoted.push_str(&format!("\\x{:02X}", character as u32))
            }
            character => quoted.push(character),
        }
    }
    quoted.push('"');
    quoted
}

fn add_to_content(content: &str, shortcut: &str, command: &str) -> io::Result<String> {
    if shortcut.is_empty() || command.trim().is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Record a shortcut and enter a command.",
        ));
    }
    let prefix = format!("hl.bind({},", lua_string(shortcut));
    if content
        .lines()
        .any(|line| line.trim_start().starts_with(&prefix))
    {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "That shortcut is already in keybinds.lua.",
        ));
    }
    let mut updated = content.to_owned();
    if !updated.is_empty() && !updated.ends_with('\n') {
        updated.push('\n');
    }
    updated.push_str(&binding_line(shortcut, command));
    updated.push('\n');
    Ok(updated)
}

fn add_dispatcher_to_content(
    content: &str,
    shortcut: &str,
    dispatcher: &str,
) -> io::Result<String> {
    if shortcut.is_empty()
        || !dispatcher.starts_with("hl.dsp.")
        || !dispatcher
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "._{}() =\",+-".contains(c))
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Invalid Hyprland dispatcher.",
        ));
    }
    let prefix = format!("hl.bind({},", lua_string(shortcut));
    if content
        .lines()
        .any(|line| line.trim_start().starts_with(&prefix))
    {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "That shortcut is already in keybinds.lua.",
        ));
    }
    let mut updated = content.to_owned();
    if !updated.is_empty() && !updated.ends_with('\n') {
        updated.push('\n');
    }
    updated.push_str(&dispatcher_line(shortcut, dispatcher));
    updated.push('\n');
    Ok(updated)
}

pub fn add(shortcut: &str, command: &str) -> io::Result<()> {
    let path = hyprflow_dir().join(FILE);
    if fs::symlink_metadata(&path)?.file_type().is_symlink() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "keybinds.lua is a symlink; edit its target directly.",
        ));
    }
    let content = fs::read_to_string(path)?;
    write_config(FILE, &add_to_content(&content, shortcut, command)?)
}

pub fn add_hyprland(shortcut: &str, dispatcher: &str) -> io::Result<()> {
    let path = hyprflow_dir().join(FILE);
    if fs::symlink_metadata(&path)?.file_type().is_symlink() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "keybinds.lua is a symlink; edit its target directly.",
        ));
    }
    let content = fs::read_to_string(path)?;
    write_config(
        FILE,
        &add_dispatcher_to_content(&content, shortcut, dispatcher)?,
    )
}

pub fn list() -> io::Result<Vec<Binding>> {
    match fs::read_to_string(hyprflow_dir().join(FILE)) {
        Ok(content) => Ok(content
            .lines()
            .enumerate()
            .filter_map(|(index, line)| parse_binding(line, index))
            .collect()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error),
    }
}

fn change_content(
    content: &str,
    binding: &Binding,
    replacement: Option<(&str, &str, bool)>,
) -> io::Result<String> {
    let mut lines: Vec<&str> = content.split_inclusive('\n').collect();
    let current = lines.get(binding.line_index).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "The binding changed on disk. Click Refresh.",
        )
    })?;
    if current.trim() != binding.original {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "The binding changed on disk. Click Refresh.",
        ));
    }
    let replacement = if let Some((shortcut, command, is_hyprland)) = replacement {
        if shortcut.is_empty() || command.trim().is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Record a shortcut and enter a command.",
            ));
        }
        if is_hyprland
            && (!command.starts_with("hl.dsp.")
                || !command
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "._{}() =\",+-".contains(c)))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Invalid Hyprland dispatcher.",
            ));
        }
        let prefix = format!("hl.bind({},", lua_string(shortcut));
        if lines.iter().enumerate().any(|(index, line)| {
            index != binding.line_index && line.trim_start().starts_with(&prefix)
        }) {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "That shortcut is already in keybinds.lua.",
            ));
        }
        Some(if is_hyprland {
            dispatcher_line(shortcut, command)
        } else {
            binding_line(shortcut, command)
        })
    } else {
        None
    };
    let newline = if current.ends_with("\r\n") {
        "\r\n"
    } else if current.ends_with('\n') {
        "\n"
    } else {
        ""
    };
    let mut updated = String::new();
    for (index, line) in lines.drain(..).enumerate() {
        if index == binding.line_index {
            if let Some(replacement) = &replacement {
                updated.push_str(&line[..line.len() - line.trim_start().len()]);
                updated.push_str(replacement);
                updated.push_str(newline);
            }
        } else {
            updated.push_str(line);
        }
    }
    Ok(updated)
}

pub fn change(binding: &Binding, replacement: Option<(&str, &str)>) -> io::Result<()> {
    change_kind(
        binding,
        replacement.map(|(shortcut, command)| (shortcut, command, binding.is_hyprland)),
    )
}

pub fn change_kind(binding: &Binding, replacement: Option<(&str, &str, bool)>) -> io::Result<()> {
    let path = hyprflow_dir().join(FILE);
    if fs::symlink_metadata(&path)?.file_type().is_symlink() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "keybinds.lua is a symlink; edit its target directly.",
        ));
    }
    let content = fs::read_to_string(path)?;
    write_config(FILE, &change_content(&content, binding, replacement)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_existing_lua_and_escapes_commands() {
        let existing = "-- custom bind\nhl.bind(\"ALT + A\", custom)";
        let result = add_to_content(existing, "SUPER + Q", "notify-send \"hi\"\\there").unwrap();
        assert!(result.starts_with(existing));
        assert!(result.contains(
            "hl.bind(\"SUPER + Q\", hl.dsp.exec_cmd(\"notify-send \\\"hi\\\"\\\\there\"))"
        ));
        assert!(add_to_content(&result, "SUPER + Q", "other").is_err());
    }

    #[test]
    fn adds_and_reads_direct_hyprland_dispatchers() {
        let line =
            add_dispatcher_to_content("-- existing binds\n", "SUPER + Q", "hl.dsp.window.close()")
                .unwrap();
        assert!(line.contains("hl.bind(\"SUPER + Q\", hl.dsp.window.close())"));
        let binding = parse_binding(line.lines().last().unwrap(), 1).unwrap();
        assert!(binding.is_hyprland);
        assert_eq!(binding.command, "hl.dsp.window.close()");
        assert!(add_dispatcher_to_content(&line, "SUPER + Q", "hl.dsp.window.close()").is_err());
        assert!(add_dispatcher_to_content(&line, "SUPER + W", "os.execute('bad')").is_err());
    }

    #[test]
    fn edits_and_deletes_only_the_selected_line() {
        let content = "-- custom\nhl.bind(\"ALT + A\", custom)\nhl.bind(\"SUPER + Q\", hl.dsp.exec_cmd(\"say \\\"hi\\\"\"))\n-- keep\n";
        let binding = parse_binding(content.lines().nth(2).unwrap(), 2).unwrap();
        assert_eq!(binding.command, "say \"hi\"");
        let edited =
            change_content(content, &binding, Some(("SUPER + E", "files", false))).unwrap();
        assert!(edited.contains("hl.bind(\"SUPER + E\", hl.dsp.exec_cmd(\"files\"))"));
        assert!(edited.contains("hl.bind(\"ALT + A\", custom)"));
        assert!(edited.ends_with("-- keep\n"));
        let fresh = parse_binding(edited.lines().nth(2).unwrap(), 2).unwrap();
        assert_eq!(
            change_content(&edited, &fresh, None).unwrap(),
            "-- custom\nhl.bind(\"ALT + A\", custom)\n-- keep\n"
        );
        assert!(change_content(&edited, &binding, None).is_err());
        assert!(change_content(&edited, &fresh, Some(("ALT + A", "other", false))).is_err());
    }

    #[test]
    fn edits_a_dispatcher_without_wrapping_it_as_a_shell_command() {
        let content = "hl.bind(\"SUPER + Q\", hl.dsp.window.close())\n";
        let binding = parse_binding(content.lines().next().unwrap(), 0).unwrap();
        let changed = change_content(
            content,
            &binding,
            Some(("SUPER + F", "hl.dsp.window.fullscreen()", true)),
        )
        .unwrap();
        assert_eq!(
            changed,
            "hl.bind(\"SUPER + F\", hl.dsp.window.fullscreen())\n"
        );
    }
}
