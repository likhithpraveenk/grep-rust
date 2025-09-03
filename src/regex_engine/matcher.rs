use super::tokenizer::{tokenize, Token};

pub fn match_pattern(input_line: &str, pattern: &str) -> bool {
    let tokens = tokenize(pattern);
    let input_chars: Vec<char> = input_line.chars().collect();

    let anchored_at_start = matches!(tokens.first(), Some(Token::StartAnchor));
    let anchored_at_end = matches!(tokens.last(), Some(Token::EndAnchor));

    let tokens = if anchored_at_start {
        &tokens[1..]
    } else {
        &tokens[..]
    };

    if anchored_at_start {
        if anchored_at_end {
            return match_from(&input_chars, &tokens[..tokens.len() - 1])
                && tokens.len() - 1 == input_chars.len();
        } else {
            return match_from(&input_chars, tokens);
        }
    }

    for start in 0..=input_chars.len() {
        if anchored_at_end {
            if match_from(&input_chars[start..], &tokens[..tokens.len() - 1]) {
                if start + (tokens.len() - 1) == input_chars.len() {
                    return true;
                }
            }
        } else {
            if match_from(&input_chars[start..], tokens) {
                return true;
            }
        }
    }

    false
}

fn match_from(input_slice: &[char], tokens: &[Token]) -> bool {
    if tokens.len() > input_slice.len() {
        return false;
    }

    for (i, token) in tokens.iter().enumerate() {
        let c = input_slice[i];
        if !single_token_match(c, token) {
            return false;
        }
    }

    true
}

fn single_token_match(c: char, token: &Token) -> bool {
    match token {
        Token::Literal(ch) => c == *ch,
        Token::Digit => c.is_ascii_digit(),
        Token::Word => c.is_ascii_alphanumeric() || c == '_',
        Token::CharGroup(group) => group.contains(&c),
        Token::NegativeCharGroup(group) => !group.contains(&c),
        Token::StartAnchor => false,
        Token::EndAnchor => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_end_anchor_match() {
        assert!(match_pattern("hello", "hello$"));
        assert!(match_pattern("abc123", "123$"));
        assert!(!match_pattern("123 abc", "123$"));
        assert!(match_pattern("abc$", r"abc\$"));
    }

    #[test]
    fn test_combined_anchors() {
        assert!(match_pattern("abc", "^abc$"));
        assert!(!match_pattern(" abc ", "^abc$"));
    }

    #[test]
    fn test_start_anchor_match() {
        assert!(match_pattern("abc", r"^abc"));
        assert!(match_pattern("abc def", r"^abc"));
        assert!(!match_pattern("123 abc", r"^abc"));
        assert!(match_pattern("^abc", r"\^abc"));
    }

    #[test]
    fn test_digits_then_word() {
        assert!(match_pattern("10 apples", r"\d apple"));
        assert!(!match_pattern("1 apple", r"\d\d\d apple"));
        assert!(!match_pattern("1 dog", r"\d \w\w\ws"));
    }

    #[test]
    fn test_within_larger_text() {
        assert!(match_pattern("The 3 dogs ran fast", r"\d \w\w\ws"));
        assert!(!match_pattern("The dogs ran fast", r"\d \w\w\ws"));
    }

    #[test]
    fn test_negative_char_group_match() {
        assert!(match_pattern("cat", "[^abc]"));
        assert!(!match_pattern("cab", "[^abc]"));
        assert!(!match_pattern("", "[^abc]"));
        assert!(match_pattern("!", "[^abc]"));
    }

    #[test]
    fn test_char_group_match() {
        assert!(!match_pattern("dog", "[abc]"));
        assert!(match_pattern("xray", "[xyz]"));
        assert!(match_pattern("bbbb", "[abc]"));
        assert!(!match_pattern("", "[abc]"));
    }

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
