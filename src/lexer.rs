#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    LParen,
    RParen,
    LBracket,
    RBracket,
    Pipe,
    Star,
    Plus,
    Question,
    Caret,
    Dollar,
    Backslash,
    Dash,
    Dot,
    Literal(char),
}

impl Token {
    pub fn to_char(&self) -> char {
        match self {
            Token::LParen => '(',
            Token::RParen => ')',
            Token::LBracket => '[',
            Token::RBracket => ']',
            Token::Pipe => '|',
            Token::Star => '*',
            Token::Plus => '+',
            Token::Question => '?',
            Token::Caret => '^',
            Token::Dollar => '$',
            Token::Backslash => '\\',
            Token::Dash => '-',
            Token::Dot => '.',
            Token::Literal(c) => *c,
        }
    }
}

pub fn lex(pattern: &str) -> Result<Vec<Token>, String> {
    let mut tokens = Vec::new();

    for ch in pattern.chars() {
        match ch {
            '(' => tokens.push(Token::LParen),
            ')' => tokens.push(Token::RParen),
            '[' => tokens.push(Token::LBracket),
            ']' => tokens.push(Token::RBracket),
            '|' => tokens.push(Token::Pipe),
            '*' => tokens.push(Token::Star),
            '+' => tokens.push(Token::Plus),
            '?' => tokens.push(Token::Question),
            '^' => tokens.push(Token::Caret),
            '$' => tokens.push(Token::Dollar),
            '\\' => tokens.push(Token::Backslash),
            '-' => tokens.push(Token::Dash),
            '.' => tokens.push(Token::Dot),
            other => tokens.push(Token::Literal(other)),
        }
    }

    Ok(tokens)
}
