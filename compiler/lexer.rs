// updated lexer
pub fn tokenize(src: &str) -> Vec<&str> {
    src.split(|c: char| c.is_whitespace()).filter(|s| !s.is_empty()).collect()
}
