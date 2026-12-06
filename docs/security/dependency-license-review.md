# Dependency License Review

**Review date:** 2026-12-06  
**Version source:** committed `Cargo.lock`  
**Scope:** Cargo package license metadata for the locked dependency graph. This is an inventory, not legal advice or a source-by-source legal opinion.

## Summary

`cargo metadata --offline --locked --format-version 1` reported declared license metadata for all **80 third-party Cargo packages** in the lockfile. No package had missing license metadata. The expressions are predominantly MIT and Apache-2.0 alternatives; no GPL-only expression was found.

The project's direct dependencies resolve to:

- `arboard` 3.7.0 — MIT OR Apache-2.0
- `base64` 0.22.1 — MIT OR Apache-2.0
- `getrandom` 0.3.4 — MIT OR Apache-2.0
- `rpassword` 7.5.5 — Apache-2.0
- `sha2` 0.10.9 — MIT OR Apache-2.0
- `unicode-normalization` 0.1.26 — (MIT OR Apache-2.0) AND Unicode-3.0
- `zeroize` 1.9.2 — Apache-2.0 OR MIT

## Transitive license notes

- `unicode-ident` 1.0.27 and `unicode-normalization` 0.1.26 declare `(MIT OR Apache-2.0) AND Unicode-3.0`; preserve the Unicode license notice when redistributing.
- `clipboard-win` 5.5.0 and `error-code` 3.4.0 declare BSL-1.0.
- `r-efi` 5.3.0 declares `MIT OR Apache-2.0 OR LGPL-2.1-or-later`; its manifest provides MIT and Apache-2.0 alternatives.
- `downcast-rs` 1.2.1 and `version_check` 0.9.5 use the legacy `MIT/Apache-2.0` spelling. Their published source packages contain both MIT and Apache license texts.
- Other transitive packages declare Zlib or Zlib/Apache/MIT alternatives. Preserve applicable notices in source and binary distributions.

## Native dependencies

Native libraries are not represented as Cargo packages and are outside this Cargo metadata review. The application links to Yubico `libfido2` (whose public headers declare BSD-2-Clause); the system package closure includes libraries such as OpenSSL, libcbor, zlib, and Linux libudev. Before bundling any native binary, review the licenses and include notices for the exact artifacts and platform package closure. The current prototype relies on system-provided native libraries.

## Security scan (separate from licensing)

A RustSec `cargo audit` scan of the 81-package lock graph found zero known advisories and no audit warnings against the advisory database updated 2026-12-05. This does not prove packages are benign, vulnerability-free, or correctly used; it is not a license check. The separate native `libfido2` version/platform requirements are documented in the README.

## Method and limitations

The review grouped the `license` and `license_file` fields reported by Cargo metadata for the committed lockfile. It did not inspect every source file, validate binary notices, check all native operating-system package licenses, or provide legal advice. Repeat the review when dependencies or release packaging change.
