#[derive(Debug, Clone, PartialEq)]
pub struct BezierConfig {
    pub name: String,
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
}


impl BezierConfig {
    pub fn new(
        name: &str,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
    ) -> Self {
        Self {
            name: name.to_string(),
            x1,
            y1,
            x2,
            y2,
        }
    }
    pub fn to_lua(&self) -> String {
    format!(
        r#"hl.curve("{}", {{ type = "bezier", points = {{ {{{}, {}}}, {{{}, {}}} }} }})"#,
        self.name,
        self.x1,
        self.y1,
        self.x2,
        self.y2,
    )
}
}
