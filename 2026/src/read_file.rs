pub type Text = Vec<String>;

pub fn read_lines(path: &str) -> Text {
    std::fs::read_to_string(path)
        .expect("Should have been able to read the file")
        .lines()
        .map(String::from)
        .collect()
}
