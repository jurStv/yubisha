# Define the string and response contract

Type: grilling
Status: resolved
Blocked by: 01, 03

## Question

Given the selected YubiKey mechanism, define exactly what string bytes the tool accepts and emits: text encoding, whether normalization is applied, configurable input-size limit, response representation (for example Base64 or hex), expected response length, and any interoperability requirements. Keep the same configured key and same input deterministic, and do not introduce a second secret input unless the chosen mechanism demonstrably requires one.

## Answer

Accept one text input; no second secret field. Normalize input to Unicode NFC, encode as UTF-8, and preserve case and whitespace. Derive the FIDO2 salt as `SHA-256(UTF8("yubisha:hmac-secret:v1\0") || UTF8(NFC(input)))`; the prefix is a fixed public domain separator, not a secret key. This yields the required 32-byte salt. Cap input at 256 Unicode code points after NFC normalization; make that cap configurable, defaulting to 256, and reject excess input rather than truncating. The maximum normalized input is at most 1,024 UTF-8 bytes. Encode the 32-byte response using standard padded Base64 (44 characters). No external verifier or interoperability format has been specified. The same normalized input and same FIDO2 credential produce the same response.

