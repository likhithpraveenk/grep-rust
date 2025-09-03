#[derive(Debug, PartialEq)]
pub enum Token {
    Literal(char),
    Digit,
    Word,
    CharGroup(Vec<char>),
    NegativeCharGroup(Vec<char>),
}

pub fn tokenize(pattern: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut chars = pattern.chars().peekable();

    while let Some(ch) = chars.next() {
        match ch {
            '\\' => {
                if let Some(next) = chars.next() {
                    match next {
                        'd' => tokens.push(Token::Digit),
                        'w' => tokens.push(Token::Word),
                        '\\' => tokens.push(Token::Literal('\\')),
                        _ => panic!("Unsupported escape sequence: \\{}", next),
                    }
                } else {
                    panic!("Dangling \\ at end of pattern");
                }
            }
            '[' => {
                let mut group = Vec::new();
                let mut is_negative = false;

                if let Some(&first_inside) = chars.peek() {
                    if first_inside == '^' {
                        is_negative = true;
                        chars.next();
                    }
                }

                while let Some(&next) = chars.peek() {
                    if next == ']' {
                        chars.next();
                        break;
                    }
                    group.push(next);
                    chars.next();
                }

                if is_negative {
                    tokens.push(Token::NegativeCharGroup(group));
                } else {
                    tokens.push(Token::CharGroup(group));
                }
            }
            _ => {
                tokens.push(Token::Literal(ch));
            }
        }
    }

    tokens
}
