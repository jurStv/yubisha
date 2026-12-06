# Research libfido2 open issues and security status

Type: research
Status: resolved

## Question

As a dated snapshot, inspect the official `Yubico/libfido2` repository's currently open GitHub issues and published security advisories/CVEs. Group and summarize the open issues (title, link, topic, current status/age where useful), highlight issues relevant to FIDO2 `hmac-secret`, credential creation/assertions, touch/PIN/UV, and Windows/macOS/Linux support or packaging, and identify any credible critical/high security concerns. Distinguish an open backlog issue from a vulnerability; base severity on official advisories/CVSS or clear upstream evidence, not issue titles. Conclude whether any finding blocks using `libfido2` for this tool, and list limitations of the snapshot.

## Answer

The 2026-12-04 issue-only snapshot found 13 open GitHub issues. The relevant backlog concerns FIDO credential/assertion edge cases, macOS device open/close behavior, cross-platform build/packaging, and PIN/UV error handling; the report lists all issue titles, links, dates, and relevance. No open issue alone blocks the planned `hmac-secret` flow, but the macOS device-lifecycle and PIN/error reports merit targeted tests.

Yubico published CVE-2026-40947 / YSA-2026-01 for a Windows DLL search-path flaw affecting libfido2 before 1.17.0, fixed in 1.17.0. Yubico rates it High (CVSS 4.0 7.0); GHSA/CVE records rate it Low. Treat any pre-1.17.0 Windows binary as a release blocker, verify the actual bundled version, and preserve the severity-source discrepancy. No blanket block applies to libfido2 overall.

Research note: [libfido2 open issues and security snapshot](../research/libfido2-open-issues-and-security.md).
