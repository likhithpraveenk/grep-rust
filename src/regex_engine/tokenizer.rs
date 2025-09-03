#[derive(Debug, PartialEq)]
pub enum Token {
    Literal(char),
    Digit,
    Word,
}

pub fn tokenize(pattern: &str) -> Vec<Token> {
    if pattern == r"\w" {
        vec![Token::Word]
    } else if pattern == r"\d" {
        vec![Token::Digit]
    } else if pattern.chars().count() == 1 {
        vec![Token::Literal(pattern.chars().next().unwrap())]
    } else {
        panic!("Unhandled pattern: {}", pattern)
    }
}
