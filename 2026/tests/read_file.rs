use y2026::read_file::read_lines;

const EXAMPLE: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/data/read_file/example.txt"
);

#[test]
fn reads_example_file() {
    let lines = read_lines(EXAMPLE);
    assert_eq!(lines.len(), 9);
    assert_eq!(lines[0], "I'm nobody! Who are you?");
    assert_eq!(lines[4], "");
    assert_eq!(lines[8], "To an admiring bog!");
}
