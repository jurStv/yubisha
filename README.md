# Yubisha

A local Rust CLI that uses a YubiKey FIDO2 `hmac-secret` credential to derive repeatable responses. It never accesses the OTP application.

## Current prototype

This is an early implementation, not yet hardware-validated. It requires a YubiKey that advertises FIDO2 `hmac-secret` and a compatible local `libfido2` installation.

- `yubisha init` creates a dedicated discoverable FIDO2 credential on the YubiKey under a stable RP ID and user handle. The authenticator generates/stores its credential ID and secret; the app stores no credential-ID file, input strings, PINs, or responses.
- `yubisha respond [--max-input-chars N]` reads a hidden string, derives the configured 32-byte salt, discovers the same resident credential by RP ID/user handle, performs the FIDO2 assertion, and copies the Base64 response to the system clipboard. After pasting, press Enter to clear the active clipboard if it still contains this response.
- Touch is required for every FIDO2 operation. The CLI prints a touch prompt and limits each device operation to 60 seconds. If the key has a PIN configured, the CLI prompts for it and requests user verification. The CLI never sets or changes a PIN.
- The program does not use the network or keep input/response history. The OS or clipboard manager may retain clipboard contents; clearing the active clipboard cannot erase those copies.

## FIDO2 application identity

The defaults are `YUBISHA_RP_ID=yubisha.local` and `YUBISHA_USER_HANDLE=yubisha-v1`. These are public identifiers, not secrets. Set the same values on every platform that must use the same resident credential; changing them after `init` may make that credential undiscoverable or select a different identity. The same physical YubiKey and same resident credential are required for identical responses across platforms; another key or a newly created credential has a different secret and output.

## Build

Install the native `libfido2` development package for the host, then build offline after Cargo dependencies have been fetched:

```sh
cargo build --release --offline --locked
```

The planned library floor is `libfido2 >=1.16.0` on Linux/macOS and `>=1.17.0` on Windows. Windows packaging must use a trusted, non-user-writable DLL location. Linux may require the distribution's non-root HID/udev access rule.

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
