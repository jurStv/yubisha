# YubiKey response tool — map

## Destination

An implementation-ready specification for a secure, cross-platform Rust CLI that initializes a dedicated discoverable FIDO2 credential and returns repeatable credential-scoped HMAC-SHA-256-derived responses to user strings, requiring physical touch for initialization and each response. It must use no network, keep no application-managed history, and never access or activate either OTP slot. The response is transferred through the system clipboard and cleared best-effort; OS clipboard history may retain copies.

## Notes

- Domain: security-focused local utility.
- Requirements so far: string-to-string use; same input and same discoverable credential should yield the same response; RP ID/user handle are configurable via environment variables with fixed defaults and no local credential-ID file; require touch for each operation; use PIN/UV when configured or required by key policy; no network or app-managed history; never access or activate either YubiKey OTP slot, leaving both available for the user's other purposes. Transfer output via clipboard only, then clear active clipboard on user confirmation; external clipboard history cannot be guaranteed cleared.
- Cross-platform support is preferred. Use a simple interactive Rust CLI for now; revisit TypeScript only if evidence shows clear benefits.
- The HMAC key is a symmetric secret, not an asymmetric private key. Research may compare other YubiKey-held primitives, including private-key operations, if they fit the goal better.
- Consult `research` for primary-source investigations; use `grilling` and `domain-modeling` for user decisions as the frontier advances.

## Decisions so far

- [Research YubiKey primitives and OTP-slot safety](issues/01-research-yubikey-primitives-and-slot-safety.md): OTP challenge-response is true HMAC-SHA1 but occupies an OTP slot; FIDO2 `hmac-secret` preserves OTP slots and returns a stable credential-scoped HMAC-SHA-256 result for a 32-byte salt, while PIV/OpenPGP produce signatures instead.
- [Research cross-platform YubiKey libraries](issues/02-research-cross-platform-yubikey-libraries.md): `libfido2` is the strongest native Rust/TypeScript integration candidate for FIDO2; browser TypeScript can use WebAuthn PRF where supported, while `ykman` requires invoking a preconfigured OTP slot.
- [Choose the cryptographic mechanism and key lifecycle](issues/03-choose-cryptographic-mechanism-and-key-lifecycle.md): use credential-scoped FIDO2 `hmac-secret`; setup/init creates a dedicated discoverable credential on the key, located by a stable RP ID/user handle with no local credential-ID file, and neither OTP slot is accessed or activated. A fixed public SHA-256 string is not the secret key; input mapping is specified in the response contract.
- [Research FIDO2 PIN, user verification, and touch behavior](issues/08-research-fido2-pin-touch.md): normal interactive use requires touch; PIN is separate and only needed when requested by the client or required by authenticator policy. Native CTAP and browsers expose different control; target support must be queried.
- [Choose the interface and implementation language](issues/04-choose-interface-and-implementation-language.md): start with a simple interactive CLI in Rust; use `libfido2` FFI as the leading path, and revisit TypeScript only if evidence shows clear benefits.
- [Define the string and response contract](issues/05-define-string-and-response-contract.md): one NFC-normalized UTF-8 input, SHA-256 with a fixed public domain separator to a 32-byte `hmac-secret` salt, configurable 256-code-point default limit, and 32-byte output as standard padded Base64.
- [Research libfido2 open issues and security status](issues/09-research-libfido2-open-issues-and-security.md): no blanket blocker; use libfido2 1.17.0+ on Windows to avoid Yubico's High-rated DLL search-path flaw, and test relevant macOS/device and PIN/UV cases.
- [Research libfido2 OS and packaging matrix](issues/10-research-libfido2-os-packaging-matrix.md): upstream gives no OS minimum; candidate targets are Windows 11 x64, current macOS releases, Ubuntu 24.04 LTS, and current Fedora, with native dependencies, Linux udev access, and secure Windows DLL packaging to account for.
- [Research libfido2 1.16 hmac-secret compatibility and security](issues/12-research-libfido2-1-16-hmac-secret.md): version 1.16.0 has the required 32-byte credential/assertion APIs for Linux/macOS; no published high/critical issue was found there. Use 1.17.0+ on Windows because of its DLL search-path vulnerability; hardware validation remains necessary.
- [Choose exact OS and package targets](issues/11-choose-exact-os-and-package-targets.md): target Windows 11 x64, latest two security-supported macOS majors on Apple Silicon, Ubuntu 24.04 x86-64, one current Fedora x86-64, and Ubuntu 26.04 ARM64; use libfido2 1.17+ on Windows and 1.16+ elsewhere.
- [Define hardware acceptance matrix](issues/13-define-hardware-acceptance-matrix.md): physically test only YubiKey 5 firmware 5.4.3 on Ubuntu 26.04 ARM64 and Apple Silicon Mac; document other targets as documentation-supported but untested. Run tests offline with synthetic data and no AI/LLM involvement or test-data disclosure.
- [Choose supported YubiKeys and operating systems](issues/07-choose-supported-yubikeys-and-operating-systems.md): target desktop Windows, macOS, and Linux; support YubiKey 5 firmware 5.2+ only when `hmac-secret` is advertised, require libfido2 1.17.0+ on Windows, and hardware-test the matrix.
- [Define security and failure boundaries](issues/06-define-security-and-failure-boundaries.md): require touch; request PIN/UV when configured or required by key policy; hide input; use clipboard-only output and clear it after user confirmation; fail closed and avoid logging values. External OS/clipboard history cannot be guaranteed cleared.

## Not yet specified

None presently known. The remaining work is implementation and offline hardware validation, not an unresolved planning decision.

## Out of scope

- Network access and persistent input/response history maintained by the tool. External OS/clipboard-manager history is outside the tool's control and may retain output.
- Any access, activation, change, or reconfiguration of either OTP slot; both remain available for the user's other purposes.
