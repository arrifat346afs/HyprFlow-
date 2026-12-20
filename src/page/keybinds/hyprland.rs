use super::noctalia::Action;

pub fn actions() -> Vec<Action> {
    let mut actions: Vec<_> = [
        ("Close window", "hl.dsp.window.close()"),
        ("Toggle fullscreen", "hl.dsp.window.fullscreen()"),
        (
            "Toggle floating",
            "hl.dsp.window.float({ action = \"toggle\" })",
        ),
        ("Toggle pseudo tiling", "hl.dsp.window.pseudo()"),
        ("Toggle split direction", "hl.dsp.layout(\"togglesplit\")"),
        ("Pin active window", "hl.dsp.window.pin()"),
        ("Focus left", "hl.dsp.focus({ direction = \"left\" })"),
        ("Focus right", "hl.dsp.focus({ direction = \"right\" })"),
        ("Focus up", "hl.dsp.focus({ direction = \"up\" })"),
        ("Focus down", "hl.dsp.focus({ direction = \"down\" })"),
        (
            "Move window left",
            "hl.dsp.window.move({ direction = \"l\" })",
        ),
        (
            "Move window right",
            "hl.dsp.window.move({ direction = \"r\" })",
        ),
        (
            "Move window up",
            "hl.dsp.window.move({ direction = \"u\" })",
        ),
        (
            "Move window down",
            "hl.dsp.window.move({ direction = \"d\" })",
        ),
        ("Next workspace", "hl.dsp.focus({ workspace = \"next\" })"),
        (
            "Previous workspace",
            "hl.dsp.focus({ workspace = \"previous\" })",
        ),
    ]
    .into_iter()
    .map(|(label, dispatcher)| Action::new(label, dispatcher))
    .collect();
    for workspace in 1..=10 {
        let key = workspace % 10;
        actions.push(Action::new(
            format!("Switch to workspace {workspace} (Mod+{key})"),
            format!("hl.dsp.focus({{ workspace = {workspace} }})"),
        ));
        actions.push(Action::new(
            format!("Move window to workspace {workspace} (Mod+Shift+{key})"),
            format!("hl.dsp.window.move({{ workspace = {workspace} }})"),
        ));
    }
    actions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn includes_window_and_workspace_dispatchers() {
        let actions = actions();
        assert!(actions.iter().any(|action| {
            action.label == "Close window" && action.command == "hl.dsp.window.close()"
        }));
        assert!(actions.iter().any(|action| {
            action.label == "Toggle fullscreen" && action.command == "hl.dsp.window.fullscreen()"
        }));
        assert!(
            actions
                .iter()
                .any(|action| action.command == "hl.dsp.focus({ workspace = \"next\" })")
        );
        assert!(actions.iter().any(|action| {
            action.label == "Switch to workspace 10 (Mod+0)"
                && action.command == "hl.dsp.focus({ workspace = 10 })"
        }));
        assert!(actions.iter().any(|action| {
            action.label == "Move window to workspace 1 (Mod+Shift+1)"
                && action.command == "hl.dsp.window.move({ workspace = 1 })"
        }));
    }
}
