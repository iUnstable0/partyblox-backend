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
// Match if the password contaivalins at least one number
pub static PASSWORD_NUMBER: Lazy<Regex> = Lazy::new(|| Regex::new(r"[0-9]").unwrap());
// Match if the password contains at least one special character
pub static PASSWORD_SPECIAL: Lazy<Regex> = Lazy::new(|| Regex::new(r"[^a-zA-Z0-9]").unwrap());

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_username_allowed_characters() {
        // Test valid usernames with different character combinations
        assert!(USERNAME_ALLOWED_CHARACTERS.is_match("username123")); // Alphanumeric
        assert!(USERNAME_ALLOWED_CHARACTERS.is_match("user_name")); // With underscore
        assert!(USERNAME_ALLOWED_CHARACTERS.is_match("USERNAME")); // All uppercase

        // Test invalid usernames with disallowed characters
        assert!(!USERNAME_ALLOWED_CHARACTERS.is_match("user-name")); // Hyphen not allowed
        assert!(!USERNAME_ALLOWED_CHARACTERS.is_match("user name")); // Space not allowed
        assert!(!USERNAME_ALLOWED_CHARACTERS.is_match("user@name")); // Special character not allowed
    }

    #[test]
    fn test_username_underscore_limit() {
        // Test valid usernames with zero or one underscore
        assert!(USERNAME_UNDERSCORE_LIMIT.is_match("username")); // No underscore
        assert!(USERNAME_UNDERSCORE_LIMIT.is_match("user_name")); // One underscore

        // Test invalid usernames with more than one underscore
        assert!(!USERNAME_UNDERSCORE_LIMIT.is_match("user__name")); // Two consecutive underscores
        assert!(!USERNAME_UNDERSCORE_LIMIT.is_match("user_name_extra")); // Two separated underscores
    }

    #[test]
    fn test_username_underscore_placement() {
        // Test valid usernames with proper underscore placement
        assert!(USERNAME_UNDERSCORE_PLACEMENT.is_match("username")); // No underscore
        assert!(USERNAME_UNDERSCORE_PLACEMENT.is_match("user_name")); // Underscore in middle

        // Test invalid usernames with improper underscore placement
        assert!(!USERNAME_UNDERSCORE_PLACEMENT.is_match("_username")); // Starts with underscore
        assert!(!USERNAME_UNDERSCORE_PLACEMENT.is_match("username_")); // Ends with underscore
    }

    #[test]
    fn test_password_spaces() {
        // Test valid passwords without spaces
        assert!(PASSWORD_SPACES.is_match("password123")); // Alphanumeric
        assert!(PASSWORD_SPACES.is_match("p@ssw0rd!")); // With special characters

        // Test invalid passwords with spaces
        assert!(!PASSWORD_SPACES.is_match("pass word")); // Space in middle
        assert!(!PASSWORD_SPACES.is_match(" password")); // Space at start
        assert!(!PASSWORD_SPACES.is_match("password ")); // Space at end
    }

    #[test]
    fn test_password_uppercase() {
        // Test valid passwords with uppercase letters
        assert!(PASSWORD_UPPERCASE.is_match("Password")); // Uppercase at start
        assert!(PASSWORD_UPPERCASE.is_match("passworD")); // Uppercase at end
        assert!(PASSWORD_UPPERCASE.is_match("PASSWORD")); // All uppercase

        // Test invalid password without uppercase letters
        assert!(!PASSWORD_UPPERCASE.is_match("password")); // All lowercase
    }

    #[test]
    fn test_password_lowercase() {
        // Test valid passwords with lowercase letters
        assert!(PASSWORD_LOWERCASE.is_match("Password")); // Lowercase after uppercase
        assert!(PASSWORD_LOWERCASE.is_match("PASSWORd")); // Lowercase at end
        assert!(PASSWORD_LOWERCASE.is_match("password")); // All lowercase

        // Test invalid password without lowercase letters
        assert!(!PASSWORD_LOWERCASE.is_match("PASSWORD")); // All uppercase
    }

    #[test]
    fn test_password_number() {
        // Test valid passwords with numbers
        assert!(PASSWORD_NUMBER.is_match("password1")); // Number at end
        assert!(PASSWORD_NUMBER.is_match("1password")); // Number at start
        assert!(PASSWORD_NUMBER.is_match("pass2word")); // Number in middle

        // Test invalid password without numbers
        assert!(!PASSWORD_NUMBER.is_match("password")); // No numbers
    }

    #[test]
    fn test_password_special() {
        // Test valid passwords with special characters
        assert!(PASSWORD_SPECIAL.is_match("password!")); // Special character at end
        assert!(PASSWORD_SPECIAL.is_match("p@ssword")); // Special character in middle
        assert!(PASSWORD_SPECIAL.is_match("pass_word")); // Underscore as special character

        // Test invalid password without special characters
        assert!(!PASSWORD_SPECIAL.is_match("password123")); // Only alphanumeric
    }

    #[test]
    fn test_complex_password() {
        let complex_password = "P@ssw0rd!";
        // Test a complex password against all password criteria
        assert!(PASSWORD_SPACES.is_match(complex_password)); // No spaces
        assert!(PASSWORD_UPPERCASE.is_match(complex_password)); // Has uppercase
        assert!(PASSWORD_LOWERCASE.is_match(complex_password)); // Has lowercase
        assert!(PASSWORD_NUMBER.is_match(complex_password)); // Has number
        assert!(PASSWORD_SPECIAL.is_match(complex_password)); // Has special character
    }
}
