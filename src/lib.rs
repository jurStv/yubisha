//! Core response-input contract and the native integrations used by the CLI.
//!
//! This crate keeps no input or response history. FIDO2 responses are derived from a
//! normalized text input by `derive_salt`, then computed by the YubiKey credential.

pub mod fido2;
pub mod identity;

use sha2::{Digest, Sha256};
use std::fmt;
use unicode_normalization::UnicodeNormalization;
use zeroize::Zeroizing;

// Public, versioned domain tag: it separates this application's input mapping from
// any other use of the same FIDO2 credential. It is not a secret or a key.
const DOMAIN_SEPARATOR: &[u8] = b"yubisha:hmac-secret:v1\0";

/// Validation failures for user-provided response input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputError {
    TooLong { limit: usize },
}

impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLong { limit } => {
                write!(
                    f,
                    "input exceeds the configured limit of {limit} code points"
                )
            }
        }
    }
}

impl std::error::Error for InputError {}

/// Convert user text into the fixed-size salt accepted by FIDO2 `hmac-secret`.
///
/// The text is normalized to NFC, counted in Unicode code points, and encoded as
/// UTF-8. Case and whitespace are preserved. The resulting salt is
/// `SHA-256(DOMAIN_SEPARATOR || normalized_utf8)`; it is public input to the
/// credential operation, not the credential secret. Errors never include input.
pub fn derive_salt(input: &str, max_codepoints: usize) -> Result<[u8; 32], InputError> {
    // Bound our normalized copy as we build it, and clear that buffer on drop.
    let mut normalized = Zeroizing::new(String::with_capacity(input.len().min(max_codepoints)));
    for (count, codepoint) in input.nfc().enumerate() {
        if count == max_codepoints {
            return Err(InputError::TooLong {
                limit: max_codepoints,
            });
        }
        normalized.push(codepoint);
    }

    let mut hasher = Sha256::new();
    hasher.update(DOMAIN_SEPARATOR);
    hasher.update(normalized.as_bytes());
    Ok(hasher.finalize().into())
}
