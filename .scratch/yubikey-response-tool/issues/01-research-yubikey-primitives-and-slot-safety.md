# Research YubiKey primitives and OTP-slot safety

Type: research
Status: resolved

## Question

Which YubiKey-supported primitives can produce a repeatable response from a user-provided string while requiring physical touch, if possible, and leaving both OTP slots undisturbed? Use primary sources (Yubico documentation/specifications and relevant implementation docs) to compare at least OTP HMAC-SHA1 challenge-response, FIDO2 `hmac-secret`, and relevant private-key operations such as PIV/OpenPGP signing where useful. Establish what each mechanism requires to provision/use, whether it reads, writes, configures, or otherwise affects either OTP slot, user-presence/touch behavior, input restrictions/maximum size, output form/length, determinism, and relevant security caveats. Distinguish true HMAC output from signatures or other derived outputs; do not assume they are interchangeable.

## Answer

OTP HMAC-SHA1 challenge-response is a true HMAC of the challenge and can require touch, but it must be provisioned in and uses one OTP slot. It cannot satisfy the requirement to leave both existing OTP slot configurations untouched. FIDO2 `hmac-secret` does not access OTP slots and is the leading candidate for a repeatable symmetric response: it returns HMAC-SHA-256-derived output for a credential and a fixed 32-byte salt, with physical touch supported. It is not a generic variable-length string HMAC API; input canonicalization and mapping to a 32-byte salt must be specified, and credential setup/lifecycle and target-device support remain to be decided. PIV/OpenPGP can keep OTP slots separate and can require touch, but produce public-key signatures, not HMAC responses.

Research note: [YubiKey response primitives and OTP-slot safety](../research/yubikey-primitives-and-slot-safety.md).
