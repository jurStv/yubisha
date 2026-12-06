# Yubisha

A local Rust CLI that uses a YubiKey FIDO2 `hmac-secret` credential to derive repeatable responses. It never accesses the OTP application.

## Current prototype

It requires a YubiKey 5 firmware 5.2+ that advertises FIDO2 `hmac-secret` and a compatible local [`libfido2`](https://github.com/yubico/libfido2) installation. The user reports the complete flow working on a YubiKey 5 firmware 5.4.3 with Ubuntu 26.04 ARM64; other support-matrix combinations have not been hardware-verified.

- `yubisha init` creates a dedicated discoverable FIDO2 credential on the YubiKey under a stable RP ID and user handle. The authenticator generates/stores its credential ID and secret; the app stores no credential-ID file, input strings, PINs, or responses.
- `yubisha respond [--max-input-chars N]` reads a hidden string, derives the configured 32-byte salt, discovers the same resident credential by RP ID/user handle, performs the FIDO2 assertion, and copies the Base64 response to the system clipboard. After pasting, press Enter to clear the active clipboard if it still contains this response.
- Touch is required for every FIDO2 operation. The CLI prints a touch prompt and limits each device operation to 60 seconds. If the key has a PIN configured, the CLI prompts for it and requests user verification. The CLI never sets or changes a PIN.
- The program does not use the network or keep input/response history. The OS or clipboard manager may retain clipboard contents; clearing the active clipboard cannot erase those copies.

## FIDO2 application identity

The defaults are `YUBISHA_RP_ID=yubisha.local` and `YUBISHA_USER_HANDLE=yubisha-v1`. These are public identifiers, not secrets. Set the same values on every platform that must use the same resident credential; changing them after `init` may make that credential undiscoverable or select a different identity. The same physical YubiKey and same resident credential are required for identical responses across platforms; another key or a newly created credential has a different secret and output.

## Build

Build separately for each target OS/architecture; the executable is dynamically linked and is not portable between Windows, macOS, and Linux. The Rust code binds to the native `libfido2` C ABI. On Linux, install the distribution's development package (for example, Ubuntu's `libfido2-dev`) to provide the linker library; `pkgconf` is useful for checking the installed version. Keep the native runtime dependency closure managed by the OS package manager rather than copying arbitrary shared libraries.

Build offline after Cargo dependencies have been fetched:

```sh
cargo build --release --offline --locked
```

## Documented platform targets

These are documentation-based support targets; they are **not** all directly hardware-tested:

- **Windows 11 x64:** `libfido2 >=1.17.0`; earlier Windows builds are affected by Yubico's DLL search-path advisory. Package architecture-matched DLLs in a trusted, non-user-writable directory and include the required Visual C++ runtime.
- **macOS:** the latest two major releases Apple still security-supports, Apple Silicon only; `libfido2 >=1.16.0`.
- **Linux:** Ubuntu 24.04 LTS x86-64, one currently supported Fedora x86-64 release, and Ubuntu 26.04 ARM64; `libfido2 >=1.16.0`. Use distro-supported non-root HID/udev access rules.

**Hardware-tested:** YubiKey 5 firmware 5.4.3 on Ubuntu 26.04 ARM64; the user confirms the flow works. No test inputs, PINs, outputs, or logs are recorded. An Apple Silicon Mac M1 is available for testing, but no result is recorded; all other listed combinations remain documentation-supported but untested.

`libfido2` is a native shared library, so a built executable is target-OS/architecture-specific and requires its native dependency closure. Linux runtime packages include OpenSSL 3, libcbor, zlib, and libudev as required by the selected distro package. Use `libfido2-dev` and `pkgconf` for Linux development. Upstream lists no minimum OS version; these support floors are project policy, not upstream guarantees.

## Run

```sh
cargo run --offline --locked -- init
cargo run --offline --locked -- respond
cargo run --offline --locked -- respond --max-input-chars 128
```
The default input limit is 256 Unicode code points after NFC normalization. The input is encoded as UTF-8 and hashed with the fixed public domain separator `yubisha:hmac-secret:v1\0` to produce a 32-byte salt. The 32-byte response is standard padded Base64.

## FIDO2 identity

`YUBISHA_RP_ID` defaults to `yubisha.local`; `YUBISHA_USER_HANDLE` defaults to `yubisha-v1`. Both are public identifiers, not secrets. Set the same values on every platform that must find the same resident credential, and keep them unchanged after `init`. The app stores the discoverable credential on the YubiKey and writes no local credential-ID file. Changing the RP ID or user handle selects a different identity; initializing a new credential changes outputs.
## Tests

The unit tests use synthetic inputs only and do not access a YubiKey. Run them after dependencies are available:

```sh
CARGO_NET_OFFLINE=true cargo test --offline --locked
```

Cargo's offline flags prevent registry access; they do not sandbox test code or block application network calls. For a no-egress test guarantee, run on a disconnected host or inside an OS-level network-isolated sandbox. The tests and hardware acceptance flow need only local USB/HID and local terminal/clipboard interfaces. Use synthetic input only; do not send test inputs, PINs, responses, clipboard contents, logs, or results to AI/LLM services. Initial physical validation is planned with YubiKey 5 firmware 5.4.3 on Ubuntu 26.04 ARM64 and Apple Silicon macOS; other listed targets are documentation-supported but not yet hardware-tested.
