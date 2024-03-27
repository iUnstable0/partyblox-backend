//  _________________________________________
// / Definitions of regexes used throughout  \
// | the project                             |
// |                                         |
// | Match = valid, no match = invalid       |
// |                                         |
// | For example,                            |
// | USERNAME_ALLOWED_CHARACTERS matches if  |
// | the username contains only alphanumeric |
// | characters and underscores.             |
// |                                         |
// | If the username contains any other      |
// | characters, it does not match, and the  |
// | struct validator will mark it as        |
// \ invalid                                 /
//  -----------------------------------------
//         \   ^__^
//          \  (oo)\_______
//             (__)\       )\/\
//                 ||----w |
//                 ||     ||

use once_cell::sync::Lazy;
use regex::Regex;

// Match if the username contains only alphanumeric characters and underscores
pub static USERNAME_ALLOWED_CHARACTERS: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"^[a-zA-Z0-9_]+$").unwrap());
// Match if the username contains no more than one underscore
pub static USERNAME_UNDERSCORE_LIMIT: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"^[^_]*_?[^_]*$").unwrap());
// Match if the username does not start or end with an underscore
pub static USERNAME_UNDERSCORE_PLACEMENT: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"^[^_](.*[^_])?$").unwrap());

// Match if the password contains no spaces
pub static PASSWORD_SPACES: Lazy<Regex> = Lazy::new(|| Regex::new(r"^\S+$").unwrap());
// Match if the password contains at least one uppercase letter
pub static PASSWORD_UPPERCASE: Lazy<Regex> = Lazy::new(|| Regex::new(r"[A-Z]").unwrap());
// Match if the password contains at least one lowercase letter
pub static PASSWORD_LOWERCASE: Lazy<Regex> = Lazy::new(|| Regex::new(r"[a-z]").unwrap());
// Match if the password contains at least one number
pub static PASSWORD_NUMBER: Lazy<Regex> = Lazy::new(|| Regex::new(r"[0-9]").unwrap());
// Match if the password contains at least one special character
pub static PASSWORD_SPECIAL: Lazy<Regex> = Lazy::new(|| Regex::new(r"[^a-zA-Z0-9]").unwrap());

// Generate test cases for the regexes
#[cfg(test)]
mod tests {
    use super::*;

    // Username tests
    #[test]
    fn test_username_allowed_characters() {
        assert!(USERNAME_ALLOWED_CHARACTERS.is_match("a"));
        assert!(USERNAME_ALLOWED_CHARACTERS.is_match("A"));
        assert!(USERNAME_ALLOWED_CHARACTERS.is_match("0"));
        assert!(USERNAME_ALLOWED_CHARACTERS.is_match("_"));
        assert!(USERNAME_ALLOWED_CHARACTERS.is_match("aA0_"));
        assert!(!USERNAME_ALLOWED_CHARACTERS.is_match(" "));
        assert!(!USERNAME_ALLOWED_CHARACTERS.is_match("-"));
        assert!(!USERNAME_ALLOWED_CHARACTERS.is_match("."));
    }

    #[test]
    fn test_username_underscore_limit() {
        assert!(USERNAME_UNDERSCORE_LIMIT.is_match("a"));
        assert!(USERNAME_UNDERSCORE_LIMIT.is_match("a_"));
        assert!(USERNAME_UNDERSCORE_LIMIT.is_match("_a"));
        assert!(USERNAME_UNDERSCORE_LIMIT.is_match("a_a"));
        assert!(USERNAME_UNDERSCORE_LIMIT.is_match("_"));
        assert!(!USERNAME_UNDERSCORE_LIMIT.is_match("__"));
        assert!(!USERNAME_UNDERSCORE_LIMIT.is_match("a_a_"));
        assert!(!USERNAME_UNDERSCORE_LIMIT.is_match("__a"));
    }

    #[test]
    fn test_username_underscore_placement() {
        assert!(USERNAME_UNDERSCORE_PLACEMENT.is_match("a"));
        assert!(USERNAME_UNDERSCORE_PLACEMENT.is_match("a_a"));
        assert!(!USERNAME_UNDERSCORE_PLACEMENT.is_match("a_"));
        assert!(!USERNAME_UNDERSCORE_PLACEMENT.is_match("_"));
        assert!(!USERNAME_UNDERSCORE_PLACEMENT.is_match("_a"));
    }

    // Password tests
    #[test]
    fn test_password_spaces() {
        assert!(PASSWORD_SPACES.is_match("a"));
        assert!(PASSWORD_SPACES.is_match("aA0_!"));
        assert!(!PASSWORD_SPACES.is_match(" "));
        assert!(!PASSWORD_SPACES.is_match(" a"));
        assert!(!PASSWORD_SPACES.is_match("a "));
    }

    #[test]
    fn test_password_uppercase() {
        assert!(PASSWORD_UPPERCASE.is_match("A"));
        assert!(PASSWORD_UPPERCASE.is_match("aA"));
        assert!(!PASSWORD_UPPERCASE.is_match("a"));
    }

    #[test]
    fn test_password_lowercase() {
        assert!(PASSWORD_LOWERCASE.is_match("a"));
        assert!(PASSWORD_LOWERCASE.is_match("aA"));
        assert!(!PASSWORD_LOWERCASE.is_match("A"));
    }

    #[test]
    fn test_password_number() {
        assert!(PASSWORD_NUMBER.is_match("0"));
        assert!(PASSWORD_NUMBER.is_match("a0"));
        assert!(!PASSWORD_NUMBER.is_match("a"));
    }

    #[test]
    fn test_password_special() {
        assert!(PASSWORD_SPECIAL.is_match("!"));
        assert!(PASSWORD_SPECIAL.is_match("a!"));
        assert!(!PASSWORD_SPECIAL.is_match("a"));
    }
}
