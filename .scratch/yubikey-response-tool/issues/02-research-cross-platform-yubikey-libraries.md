# Research cross-platform YubiKey libraries

Type: research
Status: resolved

## Question

For the YubiKey mechanisms relevant to this effort, what reliable, maintained libraries or official SDKs are available to Rust and TypeScript applications? Use primary sources (official docs, project repositories, specifications) to compare API coverage, OS/device support, user-touch support, maintenance and security posture, packaging/runtime constraints, and whether each path can preserve both OTP slots. Recommend feasible cross-platform combinations without selecting the product's final interface or language.

## Answer

For the slot-preserving symmetric-response path, FIDO2 `hmac-secret` is the leading mechanism, but it requires a credential-scoped 32-byte-salt mapping. Native Rust or TypeScript could use Yubico's cross-platform `libfido2` through FFI/native bindings, subject to verifying the exact extension API and hardware behavior; browser TypeScript can use WebAuthn's PRF flow where browser, authenticator, and origin support it. The review found no first-party local TypeScript YubiKey SDK. `ykman` is an official subprocess option for an already-configured OTP HMAC slot, but it invokes that slot and therefore only fits if slot use—not just reconfiguration—is acceptable. PIV/OpenPGP integrations preserve OTP slots but return signatures, not HMACs. Native packaging, credential lifecycle, extension availability, touch, and OS behavior require prototype validation before selecting a stack.

Research note: [Cross-platform YubiKey libraries and SDKs](../research/cross-platform-yubikey-libraries.md).
