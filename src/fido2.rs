//! Narrow FFI boundary for Yubico `libfido2`.
//!
//! This module talks only to the YubiKey's FIDO2 application. It filters devices by
//! Yubico's USB vendor ID, verifies `hmac-secret` support before use, and never calls
//! OTP APIs. Credential secrets remain on the authenticator; only the opaque
//! credential ID and derived response cross this boundary.

use std::{
    ffi::{CStr, CString, c_char, c_int},
    fmt, ptr, slice,
};

use crate::identity::AppIdentity;
use zeroize::Zeroizing;

// USB vendor ID used by Yubico's YubiKey devices.
const YUBICO_VENDOR_ID: i16 = 0x1050;
// Keep these constants aligned with libfido2's public fido/param.h definitions.
const MAX_DEVICE_COUNT: usize = 64;
// libfido2 accepts this operation timeout in milliseconds.
const DEVICE_TIMEOUT_MS: c_int = 60_000;
const FIDO_EXT_HMAC_SECRET: c_int = 0x01;
const COSE_ES256: c_int = -7;
const FIDO_OPT_OMIT: c_int = 0;
const FIDO_OPT_TRUE: c_int = 2;
const FIDO_ERR_NO_CREDENTIALS: c_int = 0x2e;
const FIDO_ERR_NOTFOUND: c_int = -10;
const RP_NAME: &str = "Yubisha";
const USER_NAME: &str = "yubisha";
const USER_DISPLAY_NAME: &str = "Yubisha CLI";

// libfido2 objects are opaque in the public header; Rust only passes their pointers
// back to the matching allocation/free and operation functions.
#[repr(C)]
struct FidoDev {
    _private: [u8; 0],
}

#[repr(C)]
struct FidoDevInfo {
    _private: [u8; 0],
}

#[repr(C)]
struct FidoCborInfo {
    _private: [u8; 0],
}

#[repr(C)]
struct FidoCred {
    _private: [u8; 0],
}

#[repr(C)]
struct FidoAssert {
    _private: [u8; 0],
}

// SAFETY: These signatures mirror the installed public `fido.h` declarations.
// The wrappers below check returned pointers, retain each allocated object in an
// owning RAII wrapper, and only dereference libfido2 pointers while that owner lives.
#[link(name = "fido2")]
unsafe extern "C" {
    fn fido_init(flags: c_int);
    fn fido_dev_info_new(count: usize) -> *mut FidoDevInfo;
    fn fido_dev_info_free(infos: *mut *mut FidoDevInfo, count: usize);
    fn fido_dev_info_manifest(infos: *mut FidoDevInfo, count: usize, found: *mut usize) -> c_int;
    fn fido_dev_info_ptr(infos: *const FidoDevInfo, index: usize) -> *const FidoDevInfo;
    fn fido_dev_info_vendor(info: *const FidoDevInfo) -> i16;
    fn fido_dev_info_path(info: *const FidoDevInfo) -> *const c_char;

    fn fido_dev_new() -> *mut FidoDev;
    fn fido_dev_free(dev: *mut *mut FidoDev);
    fn fido_dev_open(dev: *mut FidoDev, path: *const c_char) -> c_int;
    fn fido_dev_close(dev: *mut FidoDev) -> c_int;
    fn fido_dev_set_timeout(dev: *mut FidoDev, ms: c_int) -> c_int;
    fn fido_dev_is_fido2(dev: *const FidoDev) -> bool;
    fn fido_dev_has_pin(dev: *const FidoDev) -> bool;
    fn fido_dev_get_cbor_info(dev: *mut FidoDev, info: *mut FidoCborInfo) -> c_int;
    fn fido_dev_make_cred(dev: *mut FidoDev, cred: *mut FidoCred, pin: *const c_char) -> c_int;
    fn fido_dev_get_assert(dev: *mut FidoDev, assert: *mut FidoAssert, pin: *const c_char)
    -> c_int;

    fn fido_cbor_info_new() -> *mut FidoCborInfo;
    fn fido_cbor_info_free(info: *mut *mut FidoCborInfo);
    fn fido_cbor_info_extensions_len(info: *const FidoCborInfo) -> usize;
    fn fido_cbor_info_extensions_ptr(info: *const FidoCborInfo) -> *mut *mut c_char;

    fn fido_cred_new() -> *mut FidoCred;
    fn fido_cred_free(cred: *mut *mut FidoCred);
    fn fido_cred_set_type(cred: *mut FidoCred, cose_type: c_int) -> c_int;
    fn fido_cred_set_clientdata_hash(cred: *mut FidoCred, hash: *const u8, len: usize) -> c_int;
    fn fido_cred_set_extensions(cred: *mut FidoCred, extensions: c_int) -> c_int;
    fn fido_cred_set_rk(cred: *mut FidoCred, resident: c_int) -> c_int;
    fn fido_cred_set_rp(cred: *mut FidoCred, id: *const c_char, name: *const c_char) -> c_int;
    fn fido_cred_set_uv(cred: *mut FidoCred, uv: c_int) -> c_int;
    fn fido_cred_set_user(
        cred: *mut FidoCred,
        id: *const u8,
        id_len: usize,
        name: *const c_char,
        display_name: *const c_char,
        icon: *const c_char,
    ) -> c_int;

    fn fido_assert_new() -> *mut FidoAssert;
    fn fido_assert_free(assert: *mut *mut FidoAssert);
    fn fido_assert_set_count(assert: *mut FidoAssert, count: usize) -> c_int;
    fn fido_assert_count(assert: *const FidoAssert) -> usize;
    fn fido_assert_user_id_len(assert: *const FidoAssert, index: usize) -> usize;
    fn fido_assert_user_id_ptr(assert: *const FidoAssert, index: usize) -> *const u8;
    fn fido_assert_set_clientdata_hash(
        assert: *mut FidoAssert,
        hash: *const u8,
        len: usize,
    ) -> c_int;
    fn fido_assert_set_extensions(assert: *mut FidoAssert, extensions: c_int) -> c_int;
    fn fido_assert_set_hmac_salt(assert: *mut FidoAssert, salt: *const u8, len: usize) -> c_int;
    fn fido_assert_set_rp(assert: *mut FidoAssert, rp_id: *const c_char) -> c_int;
    fn fido_assert_set_up(assert: *mut FidoAssert, up: c_int) -> c_int;
    fn fido_assert_set_uv(assert: *mut FidoAssert, uv: c_int) -> c_int;
    fn fido_assert_hmac_secret_len(assert: *const FidoAssert, index: usize) -> usize;
    fn fido_assert_hmac_secret_ptr(assert: *const FidoAssert, index: usize) -> *const u8;

    fn fido_strerr(code: c_int) -> *const c_char;
}

/// Sanitized failures from device discovery and FIDO2 operations.
///
/// Variants never contain the user's input, PIN, response, or credential ID.
#[derive(Debug)]
pub enum FidoError {
    NoYubiKey,
    MultipleYubiKeys,
    HmacSecretUnsupported,
    MissingCredential,
    AlreadyInitialized,
    ApplicationIdentityConflict,
    InvalidPin,
    InvalidHmacOutput,
    Allocation(&'static str),
    RandomSource,
    Operation { name: &'static str, code: c_int },
}

impl fmt::Display for FidoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoYubiKey => write!(f, "No YubiKey was found. Connect one and try again."),
            Self::MultipleYubiKeys => write!(
                f,
                "Multiple YubiKeys were found. Disconnect all but one and try again."
            ),
            Self::HmacSecretUnsupported => write!(
                f,
                "This YubiKey does not advertise FIDO2 hmac-secret support."
            ),
            Self::MissingCredential => write!(
                f,
                "No discoverable Yubisha credential was found. Run `yubisha init` first."
            ),
            Self::AlreadyInitialized => write!(f, "This YubiKey already has a Yubisha credential."),
            Self::ApplicationIdentityConflict => write!(
                f,
                "A different discoverable credential uses the Yubisha application identity. Refusing to create or use another."
            ),
            Self::InvalidPin => write!(f, "The PIN contains an unsupported character."),
            Self::InvalidHmacOutput => write!(
                f,
                "The YubiKey did not return the expected hmac-secret output."
            ),
            Self::Allocation(name) => write!(f, "Could not allocate {name}."),
            Self::RandomSource => {
                write!(f, "Could not obtain randomness from the operating system.")
            }
            Self::Operation { name, code } => {
                // SAFETY: `fido_strerr` returns a library-owned, NUL-terminated
                // diagnostic string whose lifetime is managed by libfido2.
                let detail = unsafe {
                    let ptr = fido_strerr(*code);
                    if ptr.is_null() {
                        None
                    } else {
                        Some(CStr::from_ptr(ptr).to_string_lossy())
                    }
                };
                if let Some(detail) = detail {
                    write!(f, "FIDO2 operation `{name}` failed: {detail}.")
                } else {
                    write!(f, "FIDO2 operation `{name}` failed with error {code}.")
                }
            }
        }
    }
}

impl std::error::Error for FidoError {}

fn check(operation: &'static str, code: c_int) -> Result<(), FidoError> {
    if code == 0 {
        Ok(())
    } else {
        Err(FidoError::Operation {
            name: operation,
            code,
        })
    }
}

/// An opened YubiKey FIDO2 device. Dropping it closes and frees the libfido2 handle.
pub struct Device(*mut FidoDev);

impl Device {
    /// Find exactly one connected YubiKey, open its FIDO2 interface, and require
    /// that the authenticator advertises `hmac-secret`.
    pub fn connect() -> Result<Self, FidoError> {
        // SAFETY: libfido2's global initializer has no pointer arguments and is
        // documented to accept zero flags for normal operation.
        unsafe { fido_init(0) };

        let capacity = MAX_DEVICE_COUNT;
        let infos = unsafe { fido_dev_info_new(capacity) };
        if infos.is_null() {
            return Err(FidoError::Allocation("device list"));
        }

        let infos = DeviceInfoList {
            ptr: infos,
            capacity,
        };
        let mut found = 0usize;
        // SAFETY: `infos` owns a list allocated for `capacity` entries; libfido2
        // writes the number of populated entries into `found`.
        check("device discovery", unsafe {
            fido_dev_info_manifest(infos.ptr, capacity, &mut found)
        })?;

        // Copy NUL-terminated paths while the manifest is alive; its pointers
        // become invalid when `infos` is freed below.
        let mut paths = Vec::new();
        for index in 0..found {
            // SAFETY: `index` is bounded by the count returned for this live manifest.
            let info = unsafe { fido_dev_info_ptr(infos.ptr, index) };
            if info.is_null() || unsafe { fido_dev_info_vendor(info) } != YUBICO_VENDOR_ID {
                continue;
            }
            // SAFETY: the info record belongs to the live manifest and libfido2
            // returns its path as a NUL-terminated string.
            let path = unsafe { fido_dev_info_path(info) };
            if !path.is_null() {
                paths.push(unsafe { CStr::from_ptr(path) }.to_owned());
            }
        }
        drop(infos);

        let path = match paths.len() {
            0 => return Err(FidoError::NoYubiKey),
            1 => &paths[0],
            _ => return Err(FidoError::MultipleYubiKeys),
        };
        let dev = unsafe { fido_dev_new() };
        if dev.is_null() {
            return Err(FidoError::Allocation("FIDO2 device"));
        }
        let dev = Self(dev);
        // SAFETY: `path` is a live CString copied from the device manifest.
        check("open YubiKey", unsafe {
            fido_dev_open(dev.0, path.as_ptr())
        })?;
        // Set an explicit deadline so a missed or canceled touch does not leave the CLI
        // waiting indefinitely.
        check("set YubiKey operation timeout", unsafe {
            fido_dev_set_timeout(dev.0, DEVICE_TIMEOUT_MS)
        })?;
        if !unsafe { fido_dev_is_fido2(dev.0) } {
            return Err(FidoError::HmacSecretUnsupported);
        }
        dev.require_hmac_secret()?;
        Ok(dev)
    }

    /// Query CTAP capabilities and reject authenticators without the required
    /// FIDO2 extension; this does not read or activate the OTP application.
    fn require_hmac_secret(&self) -> Result<(), FidoError> {
        let info = unsafe { fido_cbor_info_new() };
        if info.is_null() {
            return Err(FidoError::Allocation("FIDO2 capability information"));
        }
        let info = CborInfo(info);
        // SAFETY: both pointers are live libfido2 objects owned by RAII wrappers.
        check("read FIDO2 capabilities", unsafe {
            fido_dev_get_cbor_info(self.0, info.0)
        })?;
        // SAFETY: `info` remains alive until this method returns; its length bounds
        // the extension-name array returned by libfido2.
        let count = unsafe { fido_cbor_info_extensions_len(info.0) };
        let extensions = unsafe { fido_cbor_info_extensions_ptr(info.0) };
        if extensions.is_null() {
            return Err(FidoError::HmacSecretUnsupported);
        }
        // SAFETY: libfido2 reports `count` entries and `extensions` points to that
        // array for the lifetime of `info`; each element is a NUL-terminated name.
        for index in 0..count {
            let extension = unsafe { *extensions.add(index) };
            if !extension.is_null()
                && unsafe { CStr::from_ptr(extension) }.to_bytes() == b"hmac-secret"
            {
                return Ok(());
            }
        }
        Err(FidoError::HmacSecretUnsupported)
    }

    /// Return whether this authenticator has a FIDO2 PIN; does not prompt or alter it.
    pub fn pin_configured(&self) -> bool {
        // SAFETY: `self.0` is a live device handle owned by this wrapper.
        unsafe { fido_dev_has_pin(self.0) }
    }

    /// Look for the app's resident credential without storing its handle locally.
    ///
    /// The authenticator may require touch (and configured UV) to enumerate a
    /// discoverable credential. A different user handle under the same RP ID fails
    /// closed rather than being reused.
    pub fn app_credential_exists(
        &self,
        identity: &AppIdentity,
        pin: Option<&str>,
    ) -> Result<bool, FidoError> {
        let assert = unsafe { fido_assert_new() };
        if assert.is_null() {
            return Err(FidoError::Allocation("FIDO2 assertion"));
        }
        let assert = Assertion(assert);
        let pin = pin_bytes(pin)?;
        let pin_ptr = pin.as_ref().map_or(ptr::null(), |pin| pin.as_ptr().cast());
        let uv = if pin.is_some() {
            FIDO_OPT_TRUE
        } else {
            FIDO_OPT_OMIT
        };
        let mut client_data_hash = Zeroizing::new([0u8; 32]);
        getrandom::fill(&mut *client_data_hash).map_err(|_| FidoError::RandomSource)?;

        check("set credential lookup count", unsafe {
            fido_assert_set_count(assert.0, 1)
        })?;
        check("select application identity", unsafe {
            fido_assert_set_rp(assert.0, identity.rp_id().as_ptr())
        })?;
        check("request touch for credential lookup", unsafe {
            fido_assert_set_up(assert.0, FIDO_OPT_TRUE)
        })?;
        check("set credential lookup PIN policy", unsafe {
            fido_assert_set_uv(assert.0, uv)
        })?;
        check("set credential lookup challenge", unsafe {
            fido_assert_set_clientdata_hash(
                assert.0,
                client_data_hash.as_ptr(),
                client_data_hash.len(),
            )
        })?;

        let result = unsafe { fido_dev_get_assert(self.0, assert.0, pin_ptr) };
        if result == FIDO_ERR_NO_CREDENTIALS || result == FIDO_ERR_NOTFOUND {
            return Ok(false);
        }
        check("check existing Yubisha credential", result)?;
        if assertion_is_yubisha_user(assert.0, identity.user_handle())? {
            Ok(true)
        } else {
            Err(FidoError::ApplicationIdentityConflict)
        }
    }

    /// Create a discoverable app-specific credential with `hmac-secret` enabled.
    ///
    /// The credential and its private material remain on the YubiKey. A stable RP ID
    /// and user handle let every platform find the same credential without a local
    /// credential-ID file.
    pub fn initialize(&self, identity: &AppIdentity, pin: Option<&str>) -> Result<(), FidoError> {
        let cred = unsafe { fido_cred_new() };
        if cred.is_null() {
            return Err(FidoError::Allocation("FIDO2 credential"));
        }
        // The RAII wrapper releases the FIDO credential on every return path.
        let cred = Credential(cred);
        let rp_name = CString::new(RP_NAME).expect("static RP name has no NUL");
        let user_name = CString::new(USER_NAME).expect("static user name has no NUL");
        let display_name = CString::new(USER_DISPLAY_NAME).expect("static display name has no NUL");
        let pin = pin_bytes(pin)?;
        let pin_ptr = pin.as_ref().map_or(ptr::null(), |pin| pin.as_ptr().cast());
        // A configured PIN requests UV; OMIT leaves authenticator policy in force.
        let uv = if pin.is_some() {
            FIDO_OPT_TRUE
        } else {
            FIDO_OPT_OMIT
        };
        let mut client_data_hash = Zeroizing::new([0u8; 32]);
        getrandom::fill(&mut *client_data_hash).map_err(|_| FidoError::RandomSource)?;

        check("configure credential algorithm", unsafe {
            fido_cred_set_type(cred.0, COSE_ES256)
        })?;
        check("configure application identity", unsafe {
            fido_cred_set_rp(cred.0, identity.rp_id().as_ptr(), rp_name.as_ptr())
        })?;
        check("configure credential user", unsafe {
            fido_cred_set_user(
                cred.0,
                identity.user_handle().as_ptr(),
                identity.user_handle().len(),
                user_name.as_ptr(),
                display_name.as_ptr(),
                ptr::null(),
            )
        })?;
        check("enable hmac-secret", unsafe {
            fido_cred_set_extensions(cred.0, FIDO_EXT_HMAC_SECRET)
        })?;
        // Store the discoverable identity on the YubiKey so no local credential
        // handle file is needed to find the same app credential on another platform.
        check("request a discoverable credential", unsafe {
            fido_cred_set_rk(cred.0, FIDO_OPT_TRUE)
        })?;
        check("set credential PIN policy", unsafe {
            fido_cred_set_uv(cred.0, uv)
        })?;
        check("set credential challenge", unsafe {
            fido_cred_set_clientdata_hash(cred.0, client_data_hash.as_ptr(), client_data_hash.len())
        })?;
        check("initialize FIDO2 credential", unsafe {
            fido_dev_make_cred(self.0, cred.0, pin_ptr)
        })?;

        Ok(())
    }

    /// Request one 32-byte credential-scoped HMAC-SHA-256 output for `salt`.
    ///
    /// User presence is explicitly required. UV is requested when a PIN is
    /// configured; no OTP command or software-HMAC fallback exists here.
    pub fn response(
        &self,
        identity: &AppIdentity,
        salt: &[u8; 32],
        pin: Option<&str>,
    ) -> Result<[u8; 32], FidoError> {
        let assert = unsafe { fido_assert_new() };
        if assert.is_null() {
            return Err(FidoError::Allocation("FIDO2 assertion"));
        }
        let assert = Assertion(assert);
        let pin = pin_bytes(pin)?;
        let pin_ptr = pin.as_ref().map_or(ptr::null(), |pin| pin.as_ptr().cast());
        // A configured PIN requests UV; OMIT leaves authenticator policy in force.
        let uv = if pin.is_some() {
            FIDO_OPT_TRUE
        } else {
            FIDO_OPT_OMIT
        };
        let mut client_data_hash = Zeroizing::new([0u8; 32]);
        getrandom::fill(&mut *client_data_hash).map_err(|_| FidoError::RandomSource)?;

        check("set assertion count", unsafe {
            fido_assert_set_count(assert.0, 1)
        })?;
        check("select application identity", unsafe {
            fido_assert_set_rp(assert.0, identity.rp_id().as_ptr())
        })?;
        check("set assertion challenge", unsafe {
            fido_assert_set_clientdata_hash(
                assert.0,
                client_data_hash.as_ptr(),
                client_data_hash.len(),
            )
        })?;
        // Explicitly request user presence so the assertion cannot use CTAP's
        // optional silent path.
        check("request physical touch", unsafe {
            fido_assert_set_up(assert.0, FIDO_OPT_TRUE)
        })?;
        check("set assertion PIN policy", unsafe {
            fido_assert_set_uv(assert.0, uv)
        })?;
        check("request hmac-secret", unsafe {
            fido_assert_set_extensions(assert.0, FIDO_EXT_HMAC_SECRET)
        })?;
        check("set hmac-secret salt", unsafe {
            fido_assert_set_hmac_salt(assert.0, salt.as_ptr(), salt.len())
        })?;
        let result = unsafe { fido_dev_get_assert(self.0, assert.0, pin_ptr) };
        if result == FIDO_ERR_NO_CREDENTIALS || result == FIDO_ERR_NOTFOUND {
            return Err(FidoError::MissingCredential);
        }
        check("get FIDO2 assertion", result)?;
        if !assertion_is_yubisha_user(assert.0, identity.user_handle())? {
            return Err(FidoError::ApplicationIdentityConflict);
        }

        // SAFETY: assertion result index zero is valid because we requested one
        // credential and the assertion object is still alive.
        let output_len = unsafe { fido_assert_hmac_secret_len(assert.0, 0) };
        if output_len != 32 {
            return Err(FidoError::InvalidHmacOutput);
        }
        // SAFETY: the output pointer is owned by the live assertion object.
        let output = unsafe { fido_assert_hmac_secret_ptr(assert.0, 0) };
        if output.is_null() {
            return Err(FidoError::InvalidHmacOutput);
        }
        let mut result = [0u8; 32];
        // SAFETY: `output` is owned by `assert`, and libfido2 reported its length
        // as exactly 32 bytes. The bytes are copied before the assertion is freed.
        result.copy_from_slice(unsafe { slice::from_raw_parts(output, output_len) });
        Ok(result)
    }
}

/// Verify that a discoverable assertion belongs to Yubisha's stable user handle.
/// SAFETY: The caller keeps the assertion object alive for the duration of the call.
fn assertion_is_yubisha_user(
    assert: *const FidoAssert,
    user_handle: &[u8],
) -> Result<bool, FidoError> {
    let count = unsafe { fido_assert_count(assert) };
    if count != 1 {
        return Err(FidoError::ApplicationIdentityConflict);
    }
    let user_id_len = unsafe { fido_assert_user_id_len(assert, 0) };
    if user_id_len != user_handle.len() {
        return Ok(false);
    }
    let user_id = unsafe { fido_assert_user_id_ptr(assert, 0) };
    if user_id.is_null() {
        return Err(FidoError::ApplicationIdentityConflict);
    }
    Ok(unsafe { slice::from_raw_parts(user_id, user_id_len) } == user_handle)
}

// Each wrapper owns one libfido2 allocation; its matching C free routine takes a
// pointer-to-pointer and nulls it after release.
impl Drop for Device {
    fn drop(&mut self) {
        unsafe {
            let _ = fido_dev_close(self.0);
            fido_dev_free(&mut self.0);
        }
    }
}

/// Owns the allocated device manifest and frees its original capacity on drop.
struct DeviceInfoList {
    ptr: *mut FidoDevInfo,
    capacity: usize,
}

impl Drop for DeviceInfoList {
    fn drop(&mut self) {
        unsafe { fido_dev_info_free(&mut self.ptr, self.capacity) };
    }
}

/// RAII owner for the authenticator capability response.
struct CborInfo(*mut FidoCborInfo);

impl Drop for CborInfo {
    fn drop(&mut self) {
        unsafe { fido_cbor_info_free(&mut self.0) };
    }
}

/// RAII owner for a MakeCredential request and its result.
struct Credential(*mut FidoCred);

impl Drop for Credential {
    fn drop(&mut self) {
        unsafe { fido_cred_free(&mut self.0) };
    }
}

/// RAII owner for a GetAssertion request and its returned extension output.
struct Assertion(*mut FidoAssert);

impl Drop for Assertion {
    fn drop(&mut self) {
        unsafe { fido_assert_free(&mut self.0) };
    }
}

/// Convert the prompted PIN to a temporary NUL-terminated C buffer that is zeroized
/// on drop. The PIN is never formatted into an error or written to disk.
fn pin_bytes(pin: Option<&str>) -> Result<Option<Zeroizing<Vec<u8>>>, FidoError> {
    let Some(pin) = pin else {
        return Ok(None);
    };
    if pin.as_bytes().contains(&0) {
        return Err(FidoError::InvalidPin);
    }
    let mut bytes = Zeroizing::new(Vec::with_capacity(pin.len() + 1));
    bytes.extend_from_slice(pin.as_bytes());
    bytes.push(0);
    Ok(Some(bytes))
}
