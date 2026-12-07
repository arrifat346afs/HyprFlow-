

#[derive(Debug, Clone, PartialEq)]
pub struct AnimationConfig {
    pub leaf: String,
    pub enabled: bool,
    pub speed: f32,
    pub bezier: String,
    pub style: Option<String>,
}

impl AnimationConfig {
    pub fn new(leaf: &str, enabled: bool, speed: f32, bezier: &str, style: Option<&str>) -> Self {
        Self {
            leaf: leaf.to_string(),
            enabled,
            speed,
            bezier: bezier.to_string(),
            style: style.map(str::to_string),
        }
    }
    pub fn to_lua(&self) -> String {
    let mut content = format!(
        r#"hl.animation({{ leaf = "{}", enabled = {}, speed = {}, bezier = "{}""#,
        self.leaf,
        self.enabled,
        self.speed,
        self.bezier,
    );

    if let Some(style) = &self.style {
        content.push_str(
            &format!(r#", style = "{}""#, style)
        );
    }

    content.push_str(" })");

    content
}
}
