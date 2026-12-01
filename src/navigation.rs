#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    General,
    Monitors,
    Decoration,
    Animations,
    Keybinds,
    Input,
    Workspaces,
}

impl Page {
    pub fn label(self) -> &'static str {
        match self {
            Self::General => "General",
            Self::Monitors => "Monitors",
            Self::Decoration => "Decoration",
            Self::Animations => "Animations",
            Self::Keybinds => "Keybinds",
            Self::Input => "Input",
            Self::Workspaces => "Workspaces",
        }
    }
}