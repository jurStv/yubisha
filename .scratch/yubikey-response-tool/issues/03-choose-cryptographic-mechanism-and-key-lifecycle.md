# Choose the cryptographic mechanism and key lifecycle

Type: grilling
Status: resolved
Blocked by: 01, 02

## Question

Given the mechanism and library research, which YubiKey primitive should the specification use, and how will its key/credential be established and used? Decide whether the goal remains HMAC with a symmetric YubiKey-held secret or whether a non-exportable private-key operation (or another primitive) is a better fit. The choice must preserve both OTP slots, provide stable same-input/same-key behavior, and address physical touch where supported. First clarify what preserving both OTP slots means: no reconfiguration only, or no access/activation either (using a preconfigured slot invokes it even if it does not rewrite it). Then decide whether setup or provisioning is required and whether the tool may perform it.

## Answer

Use FIDO2 `hmac-secret` for a credential-scoped, deterministic HMAC-SHA-256-derived response, with neither OTP slot accessed or activated. The user prefers an explicit setup/init step that creates a dedicated discoverable FIDO2 credential on the YubiKey; the authenticator creates and retains the credential secret, and the app uses a stable RP ID/user handle to find it without a local credential-ID file. RP ID and user handle come from `YUBISHA_RP_ID` and `YUBISHA_USER_HANDLE`, defaulting to `yubisha.local` and `yubisha-v1`; keep them identical across platforms and unchanged after initialization. A predetermined SHA-256 string is not that credential or a secret key. A stable public app namespace may be part of a later, domain-separated mapping from user text to the required 32-byte salt; that input contract remains open for its own ticket. Physical touch is preferred. PIN/user-verification behavior is not decided and is being researched separately.

Research: [YubiKey primitives and OTP-slot safety](../research/yubikey-primitives-and-slot-safety.md); [cross-platform YubiKey libraries](../research/cross-platform-yubikey-libraries.md). PIN/touch research is tracked by [Research FIDO2 PIN, user verification, and touch behavior](08-research-fido2-pin-touch.md).
