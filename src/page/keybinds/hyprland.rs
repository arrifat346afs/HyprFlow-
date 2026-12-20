use super::noctalia::Action;

pub fn actions() -> Vec<Action> {
    [
        ("Close active window", "killactive"),
        ("Toggle fullscreen", "fullscreen 0"),
        ("Toggle floating", "togglefloating"),
        ("Toggle pseudo tiling", "pseudo"),
        ("Toggle split direction", "togglesplit"),
        ("Pin active window", "pin"),
        ("Focus left", "movefocus l"),
        ("Focus right", "movefocus r"),
        ("Focus up", "movefocus u"),
        ("Focus down", "movefocus d"),
        ("Move window left", "movewindow l"),
        ("Move window right", "movewindow r"),
        ("Move window up", "movewindow u"),
        ("Move window down", "movewindow d"),
        ("Next workspace", "workspace e+1"),
        ("Previous workspace", "workspace e-1"),
    ]
    .into_iter()
    .map(|(label, dispatcher)| Action::new(label, format!("hyprctl dispatch {dispatcher}")))
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn includes_window_and_workspace_dispatchers() {
        let actions = actions();
        assert!(actions.iter().any(|action| {
            action.label == "Close active window" && action.command == "hyprctl dispatch killactive"
        }));
        assert!(actions.iter().any(|action| {
            action.label == "Toggle fullscreen" && action.command == "hyprctl dispatch fullscreen 0"
        }));
        assert!(
            actions
                .iter()
                .any(|action| action.command == "hyprctl dispatch workspace e+1")
        );
    }
}
