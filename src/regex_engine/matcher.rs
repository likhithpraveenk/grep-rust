use super::tokenizer::{tokenize, Token};

pub fn match_pattern(input_line: &str, pattern: &str) -> bool {
    let tokens = tokenize(pattern);

    match tokens.as_slice() {
        [Token::Word] => input_line
            .chars()
            .any(|c| c.is_ascii_alphanumeric() || c == '_'),
        [Token::Digit] => input_line.chars().any(|c| c.is_ascii_digit()),
        [Token::Literal(ch)] => input_line.contains(*ch),
        _ => panic!("Unhandled token sequence: {:?}", pattern),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_word_match() {
        assert!(match_pattern("abc123", r"\w"));
        assert!(match_pattern("_", r"\w"));
        assert!(!match_pattern("$!", r"\w"));
    }

    #[test]
    fn test_digit_match() {
        assert!(match_pattern("abc123", r"\d"));
        assert!(!match_pattern("abcdef", r"\d"));
    }

    #[test]
    fn test_literal_match() {
        assert!(match_pattern("hello", "h"));
        assert!(!match_pattern("world", "z"));
    }
}
