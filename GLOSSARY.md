# YubiKey Response Tool

This context defines a local utility that derives repeatable responses from user-provided strings using a YubiKey-held credential, while leaving the OTP application untouched.

## Language

**HMAC response**:
A deterministic value derived from message bytes and a symmetric secret. It is not a public-key signature.

**FIDO2 credential**:
An authenticator credential scoped to an application identity; credential identity determines the scope of an `hmac-secret` response.

**Discoverable credential**:
A FIDO2 credential whose identifier is stored by the authenticator and can be found using its application identity, without a local credential-ID file.

**`hmac-secret` salt**:
A 32-byte input supplied to the FIDO2 `hmac-secret` extension to request a credential-derived response. It is input to the keyed operation, not the credential secret.

**User presence (UP)**:
Evidence that the person is physically interacting with the authenticator, normally by touching the YubiKey. It is distinct from user verification.

**User verification (UV)**:
An authenticator check that the person is authorized, such as a FIDO2 PIN on a standard YubiKey. A client can request it and authenticator policy can require it; it is separate from touch.

**OTP slot**:
One of the YubiKey's two programmable slots in its OTP application. This effort requires the tool to neither access nor activate either slot.
