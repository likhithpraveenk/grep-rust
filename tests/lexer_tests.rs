#[cfg(test)]
mod tests {
    use codecrafters_grep::lexer::{lex, Token};

    #[test]
    fn test_simple_literals() {
        let pattern = "abc";
        let tokens = lex(pattern).unwrap();
        assert_eq!(
            tokens,
            vec![
                Token::Literal('a'),
                Token::Literal('b'),
                Token::Literal('c'),
            ]
        );
    }

    #[test]
    fn test_special_characters() {
        let pattern = "^a.c$";
        let tokens = lex(pattern).unwrap();
        assert_eq!(
            tokens,
            vec![
                Token::Caret,
                Token::Literal('a'),
                Token::Literal('.'),
                Token::Literal('c'),
                Token::Dollar,
            ]
        );
    }

    #[test]
    fn test_escaped_characters() {
        let pattern = "\\d\\w\\\\";
        let tokens = lex(pattern).unwrap();
        assert_eq!(
            tokens,
            vec![
                Token::Backslash,
                Token::Literal('d'),
                Token::Backslash,
                Token::Literal('w'),
                Token::Backslash,
                Token::Backslash,
            ]
        );
    }

    #[test]
    fn test_group_and_alternation() {
        let pattern = "(ab|cd)";
        let tokens = lex(pattern).unwrap();
        assert_eq!(
            tokens,
            vec![
                Token::LParen,
                Token::Literal('a'),
                Token::Literal('b'),
                Token::Pipe,
                Token::Literal('c'),
                Token::Literal('d'),
                Token::RParen,
            ]
        );
    }

    #[test]
    fn test_quantifiers() {
        let pattern = "a*+?";
        let tokens = lex(pattern).unwrap();
        assert_eq!(
            tokens,
            vec![
                Token::Literal('a'),
                Token::Star,
                Token::Plus,
                Token::Question,
            ]
        );
    }

    #[test]
    fn test_character_class_simple() {
        let pattern = "[abc]";
        let tokens = lex(pattern).unwrap();
        assert_eq!(
            tokens,
            vec![
                Token::LBracket,
                Token::Literal('a'),
                Token::Literal('b'),
                Token::Literal('c'),
                Token::RBracket,
            ]
        );
    }

    #[test]
    fn test_character_class_with_dash_and_negation() {
        let pattern = "[^a-z]";
        let tokens = lex(pattern).unwrap();
        assert_eq!(
            tokens,
            vec![
                Token::LBracket,
                Token::Caret,
                Token::Literal('a'),
                Token::Dash,
                Token::Literal('z'),
                Token::RBracket,
            ]
        );
    }

    #[test]
    fn test_mixed_complex_pattern() {
        let pattern = "^(ab|cd)+[x-z]?\\d$";
        let tokens = lex(pattern).unwrap();
        assert_eq!(
            tokens,
            vec![
                Token::Caret,
                Token::LParen,
                Token::Literal('a'),
                Token::Literal('b'),
                Token::Pipe,
                Token::Literal('c'),
                Token::Literal('d'),
                Token::RParen,
                Token::Plus,
                Token::LBracket,
                Token::Literal('x'),
                Token::Dash,
                Token::Literal('z'),
                Token::RBracket,
                Token::Question,
                Token::Backslash,
                Token::Literal('d'),
                Token::Dollar,
            ]
        );
    }
}
