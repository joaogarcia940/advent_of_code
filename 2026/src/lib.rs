pub type Text = Vec<String>;

pub fn read_file(path: &str) -> Text {
    read_text(std::fs::read_to_string(path).expect("Should have been able to read the file"))
}

pub fn read_text(str: String) -> Text {
    str.lines().map(String::from).collect()
}
