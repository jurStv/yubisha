# libfido2 open issues and security snapshot

**Snapshot date:** 2026-12-04 (UTC)  
**Context:** Research for [ticket 09 — Research libfido2 open issues and security](../issues/09-research-libfido2-open-issues-and-security.md).

## Summary

- GitHub's issue-search API returned **13 open issues** for `repo:Yubico/libfido2 is:issue is:open` (`incomplete_results: false`; all 13 fit in one 100-result page). The repository metadata reports 27 open items because that counter includes pull requests; a separate search returned 14 open PRs. [Open issues](https://github.com/Yubico/libfido2/issues?q=is%3Aissue+is%3Aopen) · [Repository](https://github.com/Yubico/libfido2)
- The open backlog includes credential/API edge cases, macOS device behavior, Windows/CMake build constraints, and Linux integration reports. It does **not** show a currently open issue dedicated to implementing or generally supporting FIDO2 `hmac-secret`; one open PIN-error report does explicitly involve an `hmac-secret` assertion.
- One relevant published vulnerability was found: **CVE-2026-40947 / YSA-2026-01**, a Windows DLL search-path issue affecting libfido2 versions before **1.17.0**. Yubico rates it **High (CVSS 4.0 7.0)** and says it is fixed in 1.17.0; GitHub Advisory Database and the CVE record separately show **Low** severity scores. It is a software-installation issue, not a YubiKey hardware vulnerability. [Yubico advisory](https://www.yubico.com/support/security-advisories/ysa-2026-01/) · [GHSA-6vgr-gf7r-f3jc](https://github.com/advisories/GHSA-6vgr-gf7r-f3jc) · [CVE record](https://cveawg.mitre.org/api/cve/CVE-2026-40947)
- **Conclusion:** No blanket block on using libfido2, provided the Windows distribution uses **1.17.0 or later** and the selected platform/key/PIN flows are tested. Any affected pre-1.17.0 Windows build is a release blocker. The open API and macOS issues warrant targeted compatibility/error-handling tests, not a conclusion that normal `hmac-secret` use is unsafe or unavailable.

## Open issues

Every item below was `open` in the issue-only query on the snapshot date. Age is approximate, measured from the opened date; last-updated dates are included to distinguish old backlog from recently reported behavior. Titles link to the upstream reports.

### Credential, assertion, and authenticator API behavior

| Open issue | Opened / age | Last updated | Summary / relevance |
| --- | --- | --- | --- |
| [#1011 — `fido_do_ecdh()` reports any `getKeyAgreement` failure as `FIDO_ERR_INTERNAL`](https://github.com/Yubico/libfido2/issues/1011) | 2026-10-20 / ~1 month | 2026-10-20 | Reporter describes an `hmac-secret` assertion with PIN on macOS: after PIN-auth blocking, the authenticator's CTAP error is collapsed to `FIDO_ERR_INTERNAL`, obscuring recovery guidance. Relevant to error reporting and PIN/UV edge cases; not evidence that normal assertions fail. |
| [#1006 — `fido_dev_get_puat` silently ignores `perm` and `rpid` on the legacy `getPinToken` path](https://github.com/Yubico/libfido2/issues/1006) | 2026-10-17 / ~1 month | 2026-10-17 | Report says a successful fallback can return/cache a token without the requested permission/RP scope when the authenticator lacks permission support. Security-sensitive API semantics if an application relies on scoped PIN/UV tokens; upstream issue has no severity or CVE classification. |
| [#140 — Making credentials using `fido_dev_make_cred`: only one algorithm at a time supported](https://github.com/Yubico/libfido2/issues/140) | 2020-02-28 / ~6 years 9 months | 2023-05-10 | Credential creation API accepts one algorithm rather than a list. A client selecting a single known algorithm (for example, ES256) can avoid needing multi-algorithm negotiation; still worth testing the target authenticator. |
| [#960 — Remove strict checks in bio](https://github.com/Yubico/libfido2/issues/960) | 2026-03-27 / ~8 months | 2026-03-27 | Biometric (`bio`) API/check behavior. Narrower than ordinary FIDO2 credential/assertion use on a non-Bio YubiKey. |

### Device access, OS support, and integration behavior

| Open issue | Opened / age | Last updated | Summary / relevance |
| --- | --- | --- | --- |
| [#983 — Device Open problems and a Crash on Mac OS](https://github.com/Yubico/libfido2/issues/983) | 2026-06-10 / ~6 months | 2026-06-10 | Reporter on macOS 26.3.1 sees intermittent device-open failures and a crash after repeated open/close attempts, with libfido2 1.17.0 and multiple authenticator models. Directly relevant to macOS device-lifecycle testing. |
| [#650 — `fido_dev_set_sigmask` is broken on macOS](https://github.com/Yubico/libfido2/issues/650) | 2022-11-26 / ~4 years | 2023-10-03 | Open macOS signal-mask API issue (labels include `help wanted`). Relevant to cancellation/signal handling, not the core FIDO credential operation. |
| [#852 — unlocking LUKS device using FIDO2 token fails roughly every other time between reboot/replugging](https://github.com/Yubico/libfido2/issues/852) | 2025-02-10 / ~1 year 10 months | 2025-11-25 | Linux LUKS/systemd-cryptenroll consumer reports intermittent replug/reboot behavior. It is a specific integration path, not a generic report about every assertion. |
| [#297 — Feature Request: Ability to build verify-only routines without udev being present](https://github.com/Yubico/libfido2/issues/297) | 2021-03-13 / ~5 years 9 months | 2021-03-13 | Linux/dependency/build feature request for verification-only builds without udev. Relevant only if this tool needs a minimal/no-device verification build. |
| [#247 — Android support](https://github.com/Yubico/libfido2/issues/247) | 2020-12-08 / ~6 years | 2025-04-11 | Android support request; outside the stated Windows/macOS/Linux target. |

### Build, packaging, and documentation

| Open issue | Opened / age | Last updated | Summary / relevance |
| --- | --- | --- | --- |
| [#1010 — CMake/MSVC: `/sdl` turns `C4996` back into an error with Ninja](https://github.com/Yubico/libfido2/issues/1010) | 2026-10-19 / ~1 month | 2026-10-21 | Windows 11/MSVC 2022 build from the 1.17.0 release tarball fails with single-config Ninja/NMake generators, while the reporter says the Visual Studio generator works. Narrow build-system constraint, not a runtime FIDO failure. |
| [#990 — OpenSSL 3.x deprecated the low-level `HMAC_CTX_*` API](https://github.com/Yubico/libfido2/issues/990) | 2026-07-06 / ~5 months | 2026-07-09 | Reporter says building 1.17.0 on macOS 26.5.2 with OpenSSL 3.x can fail when deprecation warnings are errors. Validate the actual compiler/OpenSSL configuration used for packaging. |
| [#897 — Bad CMake usage leading to compilation issues](https://github.com/Yubico/libfido2/issues/897) | 2025-10-21 / ~1 year 1 month | 2026-07-17 | General CMake variable/configuration concerns, labeled `bug report`; packaging/build integration issue. |
| [#883 — `man/*.3`: use `.Lb` in the SYNOPSIS section](https://github.com/Yubico/libfido2/issues/883) | 2025-07-09 / ~1 year 5 months | 2025-07-09 | Documentation formatting request; no direct runtime impact. |

## Security advisory and CVE

### CVE-2026-40947 — YSA-2026-01 (Windows DLL search path)

Yubico published [YSA-2026-01](https://www.yubico.com/support/security-advisories/ysa-2026-01/) on 2026-04-15 for an unintended DLL search path in Windows builds of libfido2 and two related Yubico software projects. The advisory says **libfido2 versions before 1.17.0 are affected**; it describes possible code execution if an attacker can place a malicious DLL in the directory where the affected software/Python is installed. If that directory is administrator-protected, the attacker needs administrator-level access. Yubico says YubiKey and other listed Yubico hardware are not affected.

Yubico says the fix changes DLL loading to `LoadLibraryExW(..., LOAD_LIBRARY_SEARCH_SYSTEM32)` and recommends updating to the latest library. Thus, for this tool on Windows, use and verify a **1.17.0+** library (including the actual packaged DLL); do not ship an affected pre-1.17.0 version. The advisory is about local software loading, not an `hmac-secret` protocol weakness.

**Severity differs by source:** Yubico explicitly rates the issue **High, CVSS 4.0 7.0**. The [GitHub Advisory Database](https://github.com/advisories/GHSA-6vgr-gf7r-f3jc) classifies it as `low`; the [published CVE record](https://cveawg.mitre.org/api/cve/CVE-2026-40947) contains a CVSS 3.1 score of 2.9 (`LOW`). These use different scoring versions/assessments; this report preserves the vendor's explicit High rating while noting the discrepancy rather than implying consensus.

The open issue [#1006](https://github.com/Yubico/libfido2/issues/1006) also concerns token-scope semantics, but it is a bug report, not a published advisory or CVE. Treat the behavior as a client/API caveat if using `fido_dev_get_puat()` on authenticators that take the legacy token path; do not assign it a critical/high vulnerability label without an upstream severity/advisory or further evidence.

Yubico's repository [SECURITY.md](https://github.com/Yubico/libfido2/blob/main/SECURITY.md) directs security reports to `security@yubico.com`. The repository-scoped GitHub advisories API returned 404 during this check, so that response is not interpreted as proof that no advisory exists. The Yubico advisory, global GHSA entry, and published CVE record above are the sources used for the confirmed CVE.

## Use decision

**Not blocked overall; conditionally blocked on vulnerable Windows binaries.** Require libfido2 **1.17.0 or newer** on Windows, and record the version of the actual bundled/loaded library. Before release, acceptance-test the intended YubiKey and FIDO2 firmware on each supported OS, especially:

1. macOS open/close/replug behavior and failure handling in light of [#983](https://github.com/Yubico/libfido2/issues/983);
2. PIN/UV and `hmac-secret` errors, including blocked-PIN recovery messaging, in light of [#1011](https://github.com/Yubico/libfido2/issues/1011);
3. whether the chosen PIN/UV token API path meets the tool's authorization assumptions in light of [#1006](https://github.com/Yubico/libfido2/issues/1006); and
4. the exact Windows CMake generator/compiler and native dependency packaging, given [#1010](https://github.com/Yubico/libfido2/issues/1010) and [#990](https://github.com/Yubico/libfido2/issues/990).

These reports identify integration and error-reporting risks; they do not establish that all libfido2 builds or ordinary `hmac-secret` assertions are broken. No currently open issue was found that directly blocks the planned single-algorithm credential + assertion flow as a whole.

## Method and limitations

- Snapshot queried on **2026-12-04 UTC** through GitHub's public REST issue-search and repository/tag/commit APIs, plus the official Yubico advisory, GitHub Advisory Database, and CVE record. Issue states, counts, and ages can change after the snapshot.
- The issue-only query returned all 13 records in one `per_page=100` response with `incomplete_results=false`; the GitHub `open_issues_count` repository field is not an issue-only count because it includes pull requests. The open-issue list here is therefore the issue-search result, not the repository metadata counter.
- GitHub's repository-scoped security-advisories endpoint returned 404. That endpoint result alone cannot establish absence of advisories; the named CVE was independently confirmed through Yubico's published advisory and the global GHSA/CVE records. No additional relevant published libfido2 advisory/CVE surfaced in those checked sources.
- The GitHub Releases API returned no release objects; the latest repository tag returned by the tags API was `1.17.0` ([tags](https://github.com/Yubico/libfido2/tags)). The upstream `main` branch had a commit on 2026-12-02 ([commit](https://github.com/Yubico/libfido2/commit/18810eb91d4fa8e60fe9a706478074d562945b0d)).
- This is a source/issue-tracker review, not a build or hardware test. Open reports do not by themselves establish prevalence, and a lack of a matching issue is not proof that a platform/authenticator combination works.
