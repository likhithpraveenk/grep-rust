use crate::{
    ast::{AstNode, QuantifierKind},
    lexer::Token,
};

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser {
            tokens: tokens,
            pos: 0,
        }
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn next(&mut self) -> Option<Token> {
        if self.pos < self.tokens.len() {
            let t = self.tokens[self.pos].clone();
            self.pos += 1;
            Some(t)
        } else {
            None
        }
    }

    pub fn parse(&mut self) -> Result<AstNode, String> {
        self.parse_alternation()
    }

    fn parse_alternation(&mut self) -> Result<AstNode, String> {
        let mut branches = vec![self.parse_sequence()?];

        while let Some(Token::Pipe) = self.peek() {
            self.next();
            branches.push(self.parse_sequence()?);
        }

        if branches.len() == 1 {
            Ok(branches.remove(0))
        } else {
            Ok(AstNode::Alternation(branches))
        }
    }

    fn parse_sequence(&mut self) -> Result<AstNode, String> {
        let mut nodes = Vec::new();

        while let Some(token) = self.peek() {
            match token {
                Token::RParen | Token::Pipe => break,
                _ => nodes.push(self.parse_piece()?),
            }
        }

        if nodes.len() == 1 {
            Ok(nodes.remove(0))
        } else {
            Ok(AstNode::Sequence(nodes))
        }
    }

    fn parse_piece(&mut self) -> Result<AstNode, String> {
        let atom = self.parse_atom()?;

        if let Some(q) = self.peek() {
            let kind = match q {
                Token::Star => Some(QuantifierKind::Star),
                Token::Plus => Some(QuantifierKind::Plus),
                Token::Question => Some(QuantifierKind::Optional),
                _ => None,
            };

            if let Some(kind) = kind {
                self.next();
                return Ok(AstNode::Quantifier {
                    kind: kind,
                    node: Box::new(atom),
                });
            }
        }

        Ok(atom)
    }

    fn parse_atom(&mut self) -> Result<AstNode, String> {
        match self.next() {
            Some(Token::Literal(c)) => Ok(AstNode::Literal(c)),
            Some(Token::Caret) => Ok(AstNode::AnchorStart),
            Some(Token::Dollar) => Ok(AstNode::AnchorEnd),
            Some(Token::Dot) => Ok(AstNode::Wildcard),
            Some(Token::LParen) => {
                let inner = self.parse_alternation()?;
                if self.next() != Some(Token::RParen) {
                    return Err("Unclosed group".to_string());
                }
                Ok(AstNode::Group(Box::new(inner)))
            }
            Some(Token::LBracket) => self.parse_char_group(),
            Some(Token::Backslash) => self.parse_escape(),
            _ => return Err("Unexpected or Invalid token".to_string()),
        }
    }

    fn parse_char_group(&mut self) -> Result<AstNode, String> {
        let mut chars = Vec::new();
        let mut negative = false;

        if let Some(Token::Caret) = self.peek() {
            negative = true;
            self.next();
        }

        let mut last_char: Option<char> = None;

        while let Some(token) = self.next() {
            match token {
                Token::RBracket => break,
                Token::Dash => {
                    if last_char.is_none() || matches!(self.peek(), Some(Token::RBracket)) {
                        chars.push('-');
                        last_char = Some('-');
                    } else {
                        let peeked = self.peek().cloned();
                        if let Some(Token::Literal(end_char)) = peeked {
                            self.next();
                            let start_char = last_char.expect("Range must have a start character");
                            if start_char > end_char {
                                return Err(format!("Invalid range: {}-{}", start_char, end_char));
                            }

                            for c in (start_char as u32 + 1)..=end_char as u32 {
                                chars.push(char::from_u32(c).unwrap());
                            }

                            last_char = None;
                        } else {
                            return Err("Invalid character group range".to_string());
                        }
                    }
                }
                Token::Literal(c) => {
                    chars.push(c);
                    last_char = Some(c);
                }
                _ => return Err("Invalid Character Group".to_string()),
            }
        }

        if negative {
            Ok(AstNode::NegativeCharGroup(chars))
        } else {
            Ok(AstNode::CharGroup(chars))
        }
    }

    fn parse_escape(&mut self) -> Result<AstNode, String> {
        match self.next() {
            Some(Token::Literal('d')) => Ok(AstNode::Digit),
            Some(Token::Literal('w')) => Ok(AstNode::Word),
            other => Ok(AstNode::Literal(other.unwrap().to_char())),
        }
    }
}
