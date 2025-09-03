use std::{char, vec};

#[derive(Debug, PartialEq)]
pub enum Token {
    Literal(char),
    Digit,
    Word,
    CharGroup(Vec<char>),
    NegativeCharGroup(Vec<char>),
}

pub fn tokenize(pattern: &str) -> Vec<Token> {
    if pattern.starts_with('[') && pattern.ends_with(']') {
        let chars_inside = &pattern[1..pattern.len() - 1];

        if chars_inside.starts_with('^') {
            let chars: Vec<char> = chars_inside[1..].chars().collect();
            return vec![Token::NegativeCharGroup(chars)];
        }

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
