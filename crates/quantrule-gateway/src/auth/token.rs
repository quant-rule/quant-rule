//! Opaque token generation and hashing.
//!
//! A raw token is a credential: it is returned to the client that earned it or
//! placed in an email, and it is never stored. The store keeps the SHA-256 of
//! the token, which is enough to look it up and useless to an attacker who
//! reads the database.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use quantrule_api::Digest;
use rand::Rng;

/// The alphabet for a short code. Ambiguous characters are omitted so a human
/// can read the code from an email and type it without guessing.
const CODE_ALPHABET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
/// The number of characters in one short code.
const CODE_LENGTH: usize = 8;
/// The number of random bytes in a link, session, or agent token.
const TOKEN_BYTES: usize = 32;
/// The number of random bytes in a stable record id.
const ID_BYTES: usize = 16;

/// The source of every opaque credential the gateway issues.
///
/// Production uses [`RandomTokens`]. A test injects a deterministic factory so
/// a rendered email, a stored hash, and a request can be asserted byte for byte
/// without depending on the random source.
pub trait TokenFactory: Send + Sync {
    /// A link token, prefixed for recognition.
    fn login_token(&self) -> String;
    /// A session or agent token, prefixed for recognition.
    fn session_token(&self, agent: bool) -> String;
    /// A short human-entered code.
    fn code(&self) -> String;
    /// A stable row id.
    fn id(&self) -> String;
}

/// The production factory.
#[derive(Debug, Clone, Copy, Default)]
pub struct RandomTokens;

impl TokenFactory for RandomTokens {
    fn login_token(&self) -> String {
        format!("qrl_{}", random_base64(TOKEN_BYTES))
    }

    fn session_token(&self, agent: bool) -> String {
        if agent {
            format!("qra_{}", random_base64(TOKEN_BYTES))
        } else {
            format!("qrs_{}", random_base64(TOKEN_BYTES))
        }
    }

    fn code(&self) -> String {
        let mut bytes = [0_u8; CODE_LENGTH];
        rand::rng().fill_bytes(&mut bytes);
        let mut code = String::with_capacity(CODE_LENGTH + 1);
        for (index, byte) in bytes.iter().enumerate() {
            if index == 4 {
                code.push('-');
            }
            let alphabet_index = usize::from(*byte) % CODE_ALPHABET.len();
            code.push(char::from(CODE_ALPHABET[alphabet_index]));
        }
        code
    }

    fn id(&self) -> String {
        let mut bytes = [0_u8; ID_BYTES];
        rand::rng().fill_bytes(&mut bytes);
        bytes.iter().map(|byte| format!("{byte:02x}")).collect()
    }
}

fn random_base64(length: usize) -> String {
    let mut bytes = vec![0_u8; length];
    rand::rng().fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

/// Hash one secret for storage or lookup.
#[must_use]
pub fn hash_secret(value: &str) -> String {
    Digest::sha256(value.as_bytes()).to_string()
}

/// Hash a short code with the server-side pepper, so a database reader cannot
/// brute-force the small code space without the separate pepper file.
#[must_use]
pub fn hash_code(pepper: &str, code: &str) -> String {
    Digest::sha256(format!("{pepper}\u{1f}{code}").as_bytes()).to_string()
}

/// Normalize a short code typed by a human.
///
/// Case, spaces, and the display hyphen are not part of the credential.
#[must_use]
pub fn normalize_code(value: &str) -> String {
    value
        .chars()
        .filter(|character| !character.is_whitespace() && *character != '-')
        .flat_map(char::to_uppercase)
        .collect()
}

/// The display form of a code: four characters, a hyphen, four characters.
#[must_use]
pub fn display_code(value: &str) -> String {
    let normalized = normalize_code(value);
    if normalized.len() == CODE_LENGTH {
        format!("{}-{}", &normalized[..4], &normalized[4..])
    } else {
        normalized
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hash_is_stable_and_does_not_contain_the_secret() {
        let token = "qrs_example";
        let hash = hash_secret(token);
        assert_eq!(hash, hash_secret(token));
        assert!(!hash.contains(token));
        assert!(hash.starts_with("sha256:"));
    }

    #[test]
    fn a_code_hash_depends_on_the_server_pepper() {
        assert_eq!(
            hash_code("pepper-a", "ABCD-EFGH"),
            hash_code("pepper-a", "ABCD-EFGH")
        );
        assert_ne!(
            hash_code("pepper-a", "ABCD-EFGH"),
            hash_code("pepper-b", "ABCD-EFGH")
        );
        assert_ne!(hash_code("pepper-a", "ABCD-EFGH"), hash_secret("ABCDEFGH"));
    }

    #[test]
    fn a_code_is_normalized_for_typing() {
        assert_eq!(normalize_code("abcd-efgh"), "ABCDEFGH");
        assert_eq!(normalize_code(" abcd efgh "), "ABCDEFGH");
        assert_eq!(display_code("ABCDEFGH"), "ABCD-EFGH");
    }

    #[test]
    fn random_tokens_have_distinct_prefixes_and_lengths() {
        let factory = RandomTokens;
        let login = factory.login_token();
        let session = factory.session_token(false);
        let agent = factory.session_token(true);
        assert!(login.starts_with("qrl_"));
        assert!(session.starts_with("qrs_"));
        assert!(agent.starts_with("qra_"));
        assert_ne!(login, factory.login_token());
        assert_eq!(factory.code().len(), 9);
    }
}
