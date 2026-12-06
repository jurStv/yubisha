//! Stable, non-secret FIDO2 application identifiers.
//!
//! These values name the credential; they are not keys. Keep them identical on every
//! platform that must find the same discoverable credential and reproduce responses.

use std::{env, ffi::CString, fmt};

const DEFAULT_RP_ID: &str = "yubisha.local";
const DEFAULT_USER_HANDLE: &str = "yubisha-v1";
const MAX_RP_ID_BYTES: usize = 253;
const MAX_USER_HANDLE_BYTES: usize = 64;

/// The public relying-party namespace and user handle used to find the resident credential.
pub struct AppIdentity {
    rp_id: CString,
    user_handle: Vec<u8>,
}

/// Errors validating environment-provided application identifiers.
#[derive(Debug)]
pub enum IdentityError {
    InvalidEnvironmentValue(&'static str),
    InvalidRpId,
    InvalidUserHandle,
}

impl fmt::Display for IdentityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidEnvironmentValue(name) => {
                write!(f, "{name} must be valid Unicode text")
            }
            Self::InvalidRpId => write!(
                f,
                "YUBISHA_RP_ID must be a lowercase ASCII DNS name with valid labels"
            ),
            Self::InvalidUserHandle => write!(
                f,
                "YUBISHA_USER_HANDLE must contain between 1 and 64 UTF-8 bytes and no NUL"
            ),
        }
    }
}

impl std::error::Error for IdentityError {}

impl AppIdentity {
    /// Read the stable identity from the environment, falling back to the original defaults.
    pub fn from_env() -> Result<Self, IdentityError> {
        let rp_id = env_value("YUBISHA_RP_ID", DEFAULT_RP_ID)?;
        let user_handle = env_value("YUBISHA_USER_HANDLE", DEFAULT_USER_HANDLE)?;
        Self::from_values(&rp_id, &user_handle)
    }

    fn from_values(rp_id: &str, user_handle: &str) -> Result<Self, IdentityError> {
        if !valid_rp_id(rp_id) {
            return Err(IdentityError::InvalidRpId);
        }
        if user_handle.is_empty()
            || user_handle.len() > MAX_USER_HANDLE_BYTES
            || user_handle.as_bytes().contains(&0)
        {
            return Err(IdentityError::InvalidUserHandle);
        }
        let rp_id = CString::new(rp_id).map_err(|_| IdentityError::InvalidRpId)?;
        Ok(Self {
            rp_id,
            user_handle: user_handle.as_bytes().to_vec(),
        })
    }

    /// RP ID passed to CTAP; this value is public and scopes the credential to the app.
    pub fn rp_id(&self) -> &CString {
        &self.rp_id
    }

    /// Stable public user handle stored with a discoverable credential.
    pub fn user_handle(&self) -> &[u8] {
        &self.user_handle
    }
}

fn env_value(name: &'static str, default: &str) -> Result<String, IdentityError> {
    match env::var(name) {
        Ok(value) => Ok(value),
        Err(env::VarError::NotPresent) => Ok(default.to_owned()),
        Err(env::VarError::NotUnicode(_)) => Err(IdentityError::InvalidEnvironmentValue(name)),
    }
}

fn valid_rp_id(value: &str) -> bool {
    if value.is_empty() || value.len() > MAX_RP_ID_BYTES || !value.is_ascii() {
        return false;
    }
    value.split('.').all(|label| {
        let bytes = label.as_bytes();
        !bytes.is_empty()
            && bytes.len() <= 63
            && is_dns_alphanumeric(bytes[0])
            && is_dns_alphanumeric(bytes[bytes.len() - 1])
            && bytes
                .iter()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || *byte == b'-')
    })
}

fn is_dns_alphanumeric(byte: u8) -> bool {
    byte.is_ascii_lowercase() || byte.is_ascii_digit()
}
