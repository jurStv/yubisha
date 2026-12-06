# Research libfido2 1.16 hmac-secret compatibility and security

Type: research
Status: resolved

## Question

Does libfido2 1.16.0 expose the APIs/extensions needed for this tool's FIDO2 credential initialization and 32-byte `hmac-secret` assertion flow on Linux/macOS? Use version-pinned upstream source, headers, manuals, and release notes to identify when the relevant API support landed and what changed in 1.17.0. Separately check whether any published security advisories or known critical/high issues affect libfido2 1.16 on non-Windows; distinguish Windows-only CVE-2026-40947 from cross-platform findings. Explain whether 1.16 is a defensible non-Windows minimum, what still needs hardware validation, and whether using the newest patched version within a minimum floor is preferable. Do not claim a hardware test or decide the user's version policy.

## Answer

Version-pinned libfido2 1.16.0 headers and implementation expose the credential-extension setup, 32-byte `hmac-secret` salt input, assertion, and result-reading APIs required by this flow on Linux/macOS. The ordinary `hmac-secret` API dates to libfido2 0.3.0; 1.17.0 adds other support, including 64-byte salts through Windows Hello. The 32-byte input contract does not require that 1.17-only behavior.

The reviewed published security sources found no critical/high libfido2 advisory affecting 1.16.0 on Linux or macOS. CVE-2026-40947/YSA-2026-01 is specifically a Windows DLL search-path issue affecting versions before 1.17.0, so Windows must use 1.17.0+. Therefore `>=1.16.0` is a defensible technical minimum on Linux/macOS and `>=1.17.0` on Windows; prefer the newest maintained release at or above each floor. Hardware, credential lifecycle, packaging, and real PIN/UV/touch behavior remain untested.

Research note: [libfido2 1.16 hmac-secret compatibility and security](../research/libfido2-1-16-hmac-secret-compatibility.md).
