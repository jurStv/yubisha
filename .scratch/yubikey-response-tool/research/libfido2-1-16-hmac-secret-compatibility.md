# libfido2 1.16.0: hmac-secret compatibility and security

**Research date:** 2026-12-04 (UTC)  
**Context:** [Ticket 12 — Research libfido2 1.16 hmac-secret compatibility](../issues/12-research-libfido2-1-16-hmac-secret.md)

## Conclusion

**For Linux and macOS, libfido2 1.16.0 is a defensible minimum floor for the planned FIDO2 credential-initialization and 32-byte `hmac-secret` assertion flow.** The needed credential-extension, assertion-extension, salt-input, and result-reading APIs are present in the version-pinned 1.16.0 headers and implementation. Upstream lists both Linux and macOS as supported platforms. The `hmac-secret` API itself dates back to libfido2 0.3.0, rather than first appearing in 1.16.0. [S1–S5]

This is a library/API compatibility finding, **not a claim that a particular YubiKey, firmware, OS release, package, or application build has been tested**. Validate actual credential creation, extension support, PIN/UV or touch behavior, response handling, reconnect/error behavior, and packaging with the intended hardware on every supported OS before treating them as supported.

Use a **minimum-version policy** (`>= 1.16.0` on non-Windows), not an exact pin to the old 1.16.0 patch. Resolve and test a current maintained release at or above the floor; that allows later fixes and security updates without making 1.16-only code assumptions. Windows needs a separate floor of **1.17.0 or later** because of YSA-2026-01 / CVE-2026-40947. [S6–S8]

## API and platform evidence

The tagged [1.16.0 public header](https://github.com/Yubico/libfido2/blob/1.16.0/src/fido.h) exposes the credential and assertion APIs needed for this flow, including `fido_cred_set_extensions`, `fido_dev_make_cred`, `fido_assert_set_extensions`, `fido_assert_set_hmac_salt`, `fido_dev_get_assert`, and the assertion HMAC-secret result accessors. The tagged [extension definitions](https://github.com/Yubico/libfido2/blob/1.16.0/src/fido/param.h) include `FIDO_EXT_HMAC_SECRET`.

The version-pinned [1.16.0 assertion implementation](https://github.com/Yubico/libfido2/blob/1.16.0/src/assert.c) accepts a salt length of **32 or 64 bytes** in `fido_assert_set_hmac_salt`; therefore the requested 32-byte input is accepted. The assertion-extension flag enables `hmac-secret`, and the assertion result can be read from the returned assertion object. For credential initialization, set `FIDO_EXT_HMAC_SECRET` on a credential and pass it to `fido_dev_make_cred`; no 1.17-only credential-HMAC setter is needed for this ordinary `hmac-secret` setup. The upstream [API manuals](https://developers.yubico.com/libfido2/Manuals/) describe these calls and their extension semantics. [S1–S3]

The version-pinned [1.16.0 README](https://github.com/Yubico/libfido2/blob/1.16.0/README.adoc) identifies Linux and macOS among the platforms on which libfido2 is known to work. That establishes upstream platform support, not a guarantee for every distribution, macOS release, native-library package, key model, or application integration. [S4]

### When the API support landed

The tagged [0.3.0 NEWS entry](https://github.com/Yubico/libfido2/blob/0.3.0/NEWS) (released 2018-09-11) explicitly says “Added support for FIDO 2's hmac-secret extension” and lists the original APIs `fido_assert_hmac_secret_len`, `fido_assert_hmac_secret_ptr`, `fido_assert_set_extensions`, `fido_assert_set_hmac_salt`, and `fido_cred_set_extensions`. Thus the ordinary credential opt-in and assertion flow predates 1.16 by many releases. [S5]

### What changed in 1.17.0

The tagged [1.17.0 NEWS](https://github.com/Yubico/libfido2/blob/1.17.0/NEWS) says it added CTAP 2.3 support, application-managed PIN/UV Auth tokens, and support for **64-byte `hmac-secret` salts when using `windows://hello`**. It also lists new credential-HMAC APIs, including `fido_cred_set_hmac_salt`, `fido_cred_set_hmac_secret`, and credential-HMAC result accessors. Those are additions beyond the ordinary 32-byte assertion flow; the release note does not say that 1.17.0 first added general `hmac-secret` support. [S6]

## Security assessment

As of this research date, **no published critical/high libfido2 advisory affecting 1.16.0 on Linux or macOS was found** in the checked Yubico advisory catalog and CVE/GitHub advisory records. This is a bounded review of published sources, not proof that no undisclosed or unreported defect exists. [S7–S9]

The confirmed high-rated libfido2 issue is **YSA-2026-01 / CVE-2026-40947**. Yubico describes an unsafe Windows DLL search path in libfido2, says versions before 1.17.0 are affected, and identifies affected users as those with those versions installed **on Windows**. The fix in 1.17.0 restricts DLL loading to System32. This is an installation/runtime issue in the Windows build, not a defect in the Linux/macOS `hmac-secret` flow or in YubiKey hardware. Yubico rates it High (CVSS 4.0 7.0); the GitHub Advisory Database gives a lower rating, so severity labels differ by source. [S8–S9]

For context, Yubico's separate **YSA-2025-02 / CVE-2025-29991** concerns a low-severity PIN/UV Protocol Two verification-length nonconformance in particular YubiKey firmware versions (including YubiKey 5 Series 5.4.1–5.7.3); it is a **hardware firmware** advisory, not a libfido2 1.16 platform vulnerability and not a published critical/high libfido2 issue. Check the firmware of target keys against that advisory independently of the library floor. [S10]

## Practical decision and remaining validation

- On **Linux/macOS**, accept `>=1.16.0` as the technical API floor for this specific 32-byte `hmac-secret` flow. Prefer the latest maintained compatible release over pinning 1.16.0 exactly.
- On **Windows**, require `>=1.17.0` and verify the actual packaged/loaded library, because the Windows advisory is version-specific.
- On each intended key/firmware and OS, test credential creation with `FIDO_EXT_HMAC_SECRET`, assertion with a 32-byte salt, reading the 32-byte result, and the user's real PIN/UV/touch path. Confirm credential persistence and behavior after reconnect; check the key's advertised `hmac-secret` support rather than assuming it from the library version. [S11]
- Confirm real OS packaging and device access (including Linux HID permissions and the exact macOS deployment/build environment). No hardware or OS acceptance tests were performed for this report.

This report establishes that 1.16.0 has the relevant non-Windows API surface; it does not choose a final product support policy or claim validated hardware support.

## Sources

1. Yubico, libfido2 **1.16.0** [`src/fido.h`](https://github.com/Yubico/libfido2/blob/1.16.0/src/fido.h) (version-pinned public API declarations).
2. Yubico, libfido2 **1.16.0** [`src/fido/param.h`](https://github.com/Yubico/libfido2/blob/1.16.0/src/fido/param.h) (extension flag definitions).
3. Yubico, libfido2 **1.16.0** [`src/assert.c`](https://github.com/Yubico/libfido2/blob/1.16.0/src/assert.c) (salt-length validation and assertion implementation); [official API manuals](https://developers.yubico.com/libfido2/Manuals/).
4. Yubico, libfido2 **1.16.0** [`README.adoc`](https://github.com/Yubico/libfido2/blob/1.16.0/README.adoc) (supported platforms).
5. Yubico, libfido2 **0.3.0** [`NEWS`](https://github.com/Yubico/libfido2/blob/0.3.0/NEWS) (hmac-secret support and original API calls; release date 2018-09-11).
6. Yubico, libfido2 **1.17.0** [`NEWS`](https://github.com/Yubico/libfido2/blob/1.17.0/NEWS) (release date and changes).
7. Yubico, [Security advisories](https://www.yubico.com/support/security-advisories/) (published advisory index).
8. Yubico, [YSA-2026-01](https://www.yubico.com/support/security-advisories/ysa-2026-01/) (CVE-2026-40947, Windows DLL search path, affected versions/platform, vendor severity and fix).
9. [GitHub Advisory GHSA-6vgr-gf7r-f3jc](https://github.com/advisories/GHSA-6vgr-gf7r-f3jc) and [CVE-2026-40947 record](https://www.cve.org/CVERecord?id=CVE-2026-40947) (cross-check of the published advisory).
10. Yubico, [YSA-2025-02](https://www.yubico.com/support/security-advisories/ysa-2025-02/) (CVE-2025-29991, affected firmware versions and low severity).
11. Yubico, [FIDO2 `hmac-secret` / `hmac-secret-mc` extension guide](https://docs.yubico.com/yesdk/users-manual/application-fido2/hmac-secret.html) (authenticator extension behavior and capability considerations).
