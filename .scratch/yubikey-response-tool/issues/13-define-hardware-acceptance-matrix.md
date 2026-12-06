# Define hardware acceptance matrix

Type: grilling
Status: resolved
Blocked by: 03, 05, 06, 07, 11

## Question

What real-hardware acceptance checks must pass before the specification treats a platform/key combination as supported? Set a minimum matrix for the selected YubiKey 5 firmware 5.2+ baseline across Windows 11 x64, supported Apple Silicon macOS releases, Ubuntu 24.04 x86-64, current Fedora x86-64, and Ubuntu 26.04 ARM64. Consider credential init/persistence, `hmac-secret` extension discovery, stable same-input output and changed-input output, touch/PIN/UV behavior, no OTP-slot access, clipboard clearing, permissions, reconnects, and clear fail-closed errors. Distinguish mandatory smoke tests from broader regression coverage.

## Answer

Run physical acceptance tests only on the available hardware: YubiKey 5 firmware 5.4.3 with Ubuntu 26.04 ARM64 and with an Apple Silicon Mac (record the exact macOS version when tested). Other matrix targets and YubiKey 5 firmware versions may be described as supported from upstream documentation, but must not be described as directly hardware-tested. No special public-facing support labels are required; document the actual tested combinations.

Run all tests completely offline. Do not use AI/LLM agents or providers during test execution or send them test inputs, PINs, outputs, clipboard contents, logs, crash data, or results. Use synthetic test strings, keep test data and results local, and pre-fetch any dependencies before disconnecting. Tests must not contact external services.

Mandatory local hardware smoke checks:

- Confirm `hmac-secret` is advertised; initialize a dedicated credential and verify it persists across process restarts/reconnects.
- Verify identical normalized input with the same credential returns identical 32-byte output/Base64, while a different input returns a different response; exercise NFC and the 256-code-point limit.
- Verify physical touch on initialization and each response, and both PIN states: configured (request UV) and unconfigured (touch-only unless authenticator policy mandates UV).
- Verify the implementation invokes only FIDO2 APIs and never calls or activates OTP APIs; do not inspect either OTP slot as part of the test.
- Verify the response goes only to the clipboard, then the active clipboard is cleared after confirmation if unchanged; no response is printed or logged.
- Verify missing key, unsupported extension, permission denial, touch timeout, PIN/UV failure, reconnect failure, and clipboard failure all fail closed with sanitized errors.

Unit tests may cover text normalization, domain-separated SHA-256 salt derivation, length enforcement, Base64, and error mapping using synthetic fixtures. They do not replace the local hardware smoke tests.
