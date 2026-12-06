pub struct State {
    pub date: &'static str,
}

impl State {
    pub fn new() -> Self {
        Self { date: "2026-07-08" }
    }
}
