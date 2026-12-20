use std::{fs, process::Command};

pub struct Action {
    pub label: String,
    pub command: String,
}

impl Action {
    pub(super) fn new(label: impl Into<String>, command: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            command: command.into(),
        }
    }
}

pub fn actions() -> Vec<Action> {
    let Ok(output) = Command::new("noctalia").args(["msg", "--help"]).output() else {
        return Vec::new();
    };
    if !output.status.success() {
        return Vec::new();
    }
    let mut actions = help_actions(&String::from_utf8_lossy(&output.stdout));

    for (label, command) in [
        ("Launcher", "panel-toggle launcher"),
        ("Control center", "panel-toggle control-center"),
        ("Clipboard", "panel-toggle clipboard"),
        ("Wallpaper picker", "panel-toggle wallpaper"),
        ("Session menu", "panel-toggle session"),
        ("Lock session", "session lock"),
        ("Play or pause media", "media toggle"),
        ("Next track", "media next"),
        ("Previous track", "media previous"),
    ] {
        actions.push(Action::new(label, format!("noctalia msg {command}")));
    }

    if let Some(directory) = dirs::data_local_dir().map(|path| path.join("noctalia/plugins")) {
        if let Ok(plugins) = fs::read_dir(directory) {
            for plugin in plugins.flatten() {
                let path = plugin.path();
                if let Ok(manifest) = fs::read_to_string(path.join("plugin.toml")) {
                    actions.extend(plugin_actions(
                        &manifest,
                        fs::read_to_string(path.join("README.md")).ok().as_deref(),
                    ));
                }
            }
        }
    }
    actions.sort_by(|a, b| a.command.cmp(&b.command).then(a.label.cmp(&b.label)));
    actions.dedup_by(|a, b| a.command == b.command);
    actions.sort_by(|a, b| a.label.cmp(&b.label).then(a.command.cmp(&b.command)));
    actions
}

fn help_actions(help: &str) -> Vec<Action> {
    help.lines()
        .filter_map(|line| {
            let line = line.strip_prefix("  ")?;
            let (signature, _) = line.split_once("  ")?;
            if signature.contains('<') {
                return None;
            }
            let command = signature.split_whitespace().next()?;
            if !command.chars().all(|c| c.is_ascii_lowercase() || c == '-') {
                return None;
            }
            Some(Action::new(
                command.replace('-', " "),
                format!("noctalia msg {command}"),
            ))
        })
        .collect()
}

// shortcut: Custom onIpc events have no manifest schema; include documented events until Noctalia exposes one.
fn plugin_actions(manifest: &str, readme: Option<&str>) -> Vec<Action> {
    let Ok(manifest) = manifest.parse::<toml::Value>() else {
        return Vec::new();
    };
    let Some(id) = manifest.get("id").and_then(toml::Value::as_str) else {
        return Vec::new();
    };
    if !id.contains('/')
        || !id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_/".contains(c))
    {
        return Vec::new();
    }
    let name = manifest
        .get("name")
        .and_then(toml::Value::as_str)
        .unwrap_or(id);
    let mut actions = Vec::new();
    if let Some(panels) = manifest.get("panel").and_then(toml::Value::as_array) {
        for panel in panels {
            if let Some(entry) = panel.get("id").and_then(toml::Value::as_str) {
                if !entry.is_empty()
                    && entry
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || "-_".contains(c))
                {
                    actions.push(Action::new(
                        format!("{name}: {entry} panel"),
                        format!("noctalia msg panel-toggle {id}:{entry}"),
                    ));
                }
            }
        }
    }
    for line in readme.unwrap_or("").lines() {
        let line = line.trim().trim_matches('`').trim();
        let Some(command) = line.strip_prefix("noctalia msg ") else {
            continue;
        };
        let command = command.trim_end_matches(|c: char| c.is_whitespace());
        if command
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || " -_./:+".contains(c))
            && (command.starts_with(&format!("plugin {id}:"))
                || command.starts_with(&format!("panel-toggle {id}:")))
        {
            actions.push(Action::new(
                format!("{name}: {command}"),
                format!("noctalia msg {command}"),
            ));
        }
    }
    actions
}

#[cfg(test)]
mod tests {
    use super::{help_actions, plugin_actions};

    #[test]
    fn discovers_only_runnable_help_and_plugin_actions() {
        let help = "  dock-toggle                 Toggle dock\n  panel-toggle <id>            Toggle panel\n";
        assert_eq!(help_actions(help)[0].command, "noctalia msg dock-toggle");
        assert_eq!(help_actions(help).len(), 1);
        let manifest = "id = \"me/example\"\nname = \"Example\"\n[[panel]]\nid = \"picker\"\n";
        let actions = plugin_actions(
            manifest,
            Some(
                "`noctalia msg plugin me/example:service all toggle`\n`noctalia msg plugin me/example:service all toggle; bad`",
            ),
        );
        assert_eq!(actions.len(), 2);
        assert!(
            actions
                .iter()
                .any(|action| action.command == "noctalia msg panel-toggle me/example:picker")
        );
    }
}
