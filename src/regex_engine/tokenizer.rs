#[derive(Debug, PartialEq)]
pub enum Token {
    Literal(char),
    Digit,
    Word,
    CharGroup(Vec<char>),
}

pub fn tokenize(pattern: &str) -> Vec<Token> {
    if pattern.starts_with('[') && pattern.ends_with(']') {
        let chars_inside = &pattern[1..pattern.len() - 1];
        let chars: Vec<char> = chars_inside.chars().collect();
        return vec![Token::CharGroup(chars)];
    }

    if pattern == r"\w" {
        return vec![Token::Word];
    } else if pattern == r"\d" {
        return vec![Token::Digit];
    }

    if pattern.chars().count() == 1 {
        return vec![Token::Literal(pattern.chars().next().unwrap())];
    }

    panic!("Unhandled pattern: {}", pattern)
}
