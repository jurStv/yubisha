# Research FIDO2 PIN, user verification, and touch behavior

Type: research
Status: resolved

## Question

For YubiKey FIDO2 credential creation and `hmac-secret` assertion use, when does the authenticator require physical touch, a FIDO2 PIN/user verification, both, or neither? Use primary Yubico/CTAP/WebAuthn sources to distinguish user presence from user verification; cover relevant firmware/protocol support, authenticator policy, what a native client can request, browser-mediated constraints, and the observable prompt/error behavior. Confirm that these operations remain in the FIDO2 application and do not access either OTP slot. Do not decide the product's PIN policy.

## Answer

For ordinary interactive FIDO2 credential creation and `hmac-secret` assertions, expect physical touch (user presence). Touch and PIN-based user verification are separate: a PIN is needed when the client requests user verification or the authenticator's policy requires it, not simply because the request uses `hmac-secret`. A native CTAP client can request UV separately and handle PIN entry; WebAuthn offers `required`/`preferred`/`discouraged` UV preferences but the browser controls prompts and requires normal user presence. Silent CTAP assertions with `up: false` are a non-portable low-level exception and should not be assumed. `hmac-secret` is available from YubiKey 5 firmware 5.2; `hmac-secret-mc` creation output requires firmware 5.8+. Query the authenticator for actual extension/policy support. All these are FIDO2 operations and leave both OTP slots untouched. Product PIN policy remains open.

Research note: [FIDO2 PIN, user verification, and touch behavior](../research/fido2-pin-touch-behavior.md).
