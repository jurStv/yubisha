# Choose supported YubiKeys and operating systems

Type: grilling
Status: resolved
Blocked by: 01, 02, 03

## Question

Given the researched mechanism and library support matrix, which YubiKey models and operating systems should the implementation-ready specification support? Cross-platform use is preferred; set a concrete minimum support matrix that is feasible without touching either OTP slot.

## Answer

Target desktop Windows, macOS, and Linux; mobile is out of the initial support matrix. Target YubiKey 5 firmware 5.2+ with FIDO2 `hmac-secret` reported by authenticator capability discovery; do not infer support from model name alone, and fail clearly when the extension is absent. Require `libfido2` 1.17.0 or newer on Windows because earlier versions are affected by YSA-2026-01/CVE-2026-40947. Treat the open macOS device-lifecycle report as a compatibility-test requirement. The 5.8+ `hmac-secret-mc` extension is not a baseline requirement unless the chosen init flow needs output during credential creation; validate the init/assertion path on target hardware before publishing exact OS-version support.

Research: [cross-platform YubiKey libraries](../research/cross-platform-yubikey-libraries.md), [libfido2 open issues and security snapshot](../research/libfido2-open-issues-and-security.md), and [YubiKey primitives and OTP-slot safety](../research/yubikey-primitives-and-slot-safety.md).
