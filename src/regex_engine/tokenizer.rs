#[derive(Debug, PartialEq)]
pub enum Token {
    StartAnchor,
    EndAnchor,
    Literal(char),
    Digit,
    Word,
    CharGroup(Vec<char>),
    NegativeCharGroup(Vec<char>),
    Star(Box<Token>),
    Plus(Box<Token>),
    Optional(Box<Token>),
    Wildcard,
    Group(Vec<Token>),
    Alternation(Vec<Vec<Token>>),
}

pub fn tokenize(pattern: &str) -> Vec<Token> {
    let mut chars = pattern.chars().peekable();
    return parse_sequence(&mut chars);
}

fn parse_sequence<I>(chars: &mut std::iter::Peekable<I>) -> Vec<Token>
where
    I: Iterator<Item = char>,
{
    let mut tokens = Vec::new();
    let mut branches = Vec::new();

    while let Some(ch) = chars.next() {
        match ch {
            ')' => break,
            '(' => {
                let group_tokens = parse_sequence(chars);
                tokens.push(Token::Group(group_tokens));
            }
            '?' => {
                let prev = tokens.pop().expect("'?' must follow a token");
                tokens.push(Token::Optional(Box::new(prev)));
            }
            '.' => tokens.push(Token::Wildcard),
            '|' => {
                branches.push(tokens);
                tokens = Vec::new();
            }
            '*' => {
                let prev = tokens.pop().expect("'*' must follow a token");
                tokens.push(Token::Star(Box::new(prev)));
            }
            '+' => {
                let prev = tokens.pop().expect("'+' must follow a token");
                tokens.push(Token::Plus(Box::new(prev)));
            }
            '^' => tokens.push(Token::StartAnchor),
            '$' => tokens.push(Token::EndAnchor),
            '\\' => {
                if let Some(next) = chars.next() {
                    match next {
                        'd' => tokens.push(Token::Digit),
                        'w' => tokens.push(Token::Word),
                        '\\' => tokens.push(Token::Literal('\\')),
                        other => tokens.push(Token::Literal(other)),
                    }
                } else {
                    panic!("Invalid regular expression: dangling backslash at end");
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
            _ => tokens.push(Token::Literal(ch)),
        }
    }

    if !branches.is_empty() {
        branches.push(tokens);
        return vec![Token::Alternation(branches)];
    }

    tokens
}
