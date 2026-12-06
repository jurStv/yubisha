# Research libfido2 OS and packaging matrix

Type: research
Status: resolved

## Question

For a Rust CLI using `libfido2` 1.17.0+ and FIDO2 `hmac-secret`, what minimum Windows and macOS versions and practical Linux distribution/package baselines can be supported? Use primary sources (libfido2 releases/build docs, OS hardware-access documentation, Yubico guidance). Cover native build/runtime dependencies, device permissions/driver requirements, secure Windows DLL packaging, and relevant distribution differences. Recommend a tractable desktop support matrix, but do not make the user's final support-scope decision or claim hardware-tested support.

## Answer

Upstream `libfido2` 1.17.0 names Linux, macOS, and Windows as known-working but publishes no minimum OS versions. Candidate packaging targets are Windows 11 x64, currently supported macOS major versions, Ubuntu 24.04 LTS x86-64, and one currently supported Fedora x86-64 release; these are suggestions, not support commitments or hardware-tested claims. Require `libfido2` 1.17.0+ on Windows and verify the actual native dependency version on every platform.

The native dependency closure includes libcbor, OpenSSL 3+, and zlib; Linux also needs libudev. Linux may require a distro-appropriate udev rule for non-root HID access; do not solve it with root execution or world-writable device permissions. Windows packaging must use trusted, non-user-writable DLL locations, safe loading, matching architecture, and verify Visual C++ runtime needs. macOS has no upstream deployment target; set one by policy and test HID/device access and signing.

Check `hmac-secret` support from the authenticator at runtime; OS/library platform support does not guarantee extension support on a particular key. Exact OS floors, distro/package choices, and release support remain for the user to decide after this research.

Research note: [libfido2 OS and packaging matrix](../research/libfido2-os-packaging-matrix.md).
