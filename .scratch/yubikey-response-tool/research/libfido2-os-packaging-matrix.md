# libfido2 OS and packaging matrix

**Date:** 2026-12-04  
**Context:** Research for [ticket 10 — Research libfido2 OS and packaging matrix](../issues/10-research-libfido2-os-packaging-matrix.md). This is a platform and packaging assessment for a Rust CLI using libfido2 1.17.0+ and FIDO2 `hmac-secret`; it proposes a tractable candidate matrix, not a final support commitment. No hardware-tested support is claimed.

## Findings at a glance

- Upstream libfido2 1.17.0 documents Linux, macOS, and Windows as known-working platforms, but does **not** state a minimum OS version for any of them. Its 1.17.0 release notes specifically mention support for 64-byte `hmac-secret` salts through `windows://hello`; this should not be read as the first release to support `hmac-secret` generally. [libfido2 1.17.0 README](https://github.com/Yubico/libfido2/blob/1.17.0/README.adoc) · [1.17.0 NEWS](https://github.com/Yubico/libfido2/blob/1.17.0/NEWS)
- The practical floor is therefore partly an application policy choice: use currently serviced desktop OS releases, and keep the libfido2 version floor explicit. The upstream platform list alone is not a compatibility guarantee for every OS release, machine architecture, authenticator, or backend.
- Yubico documents `hmac-secret` as a FIDO2/CTAP extension and recommends checking authenticator extension support. OS/library packaging does not guarantee that a particular key/firmware supports the extension or the app's requested operation. [Yubico: `hmac-secret`](https://docs.yubico.com/yesdk/users-manual/application-fido2/hmac-secret.html)
- A reasonable *candidate* for a small desktop matrix is **Windows 11 x64**, **currently supported macOS major versions**, and **Ubuntu 24.04 LTS x86-64 plus one currently supported Fedora x86-64 release**. On every target, require libfido2 >=1.17.0. These are candidate package/build targets, not a final scope decision. There is no claim of device or release testing.
- Linux device access is the most visible setup difference: libfido2 says a udev rule may be needed for HID access. Prefer distro-provided rules; do not require running the application as root. [libfido2 README: Linux installation](https://github.com/Yubico/libfido2/blob/1.17.0/README.adoc)

## Platform and package candidates

| Platform | What upstream establishes | Tractable candidate baseline | Packaging and qualification |
| --- | --- | --- | --- |
| **Windows** | Upstream lists Windows as known-working and publishes ARM, ARM64, Win32, and Win64 artifacts. It does not declare a minimum Windows release. Its Windows build enables the Windows Hello FIDO abstraction by default. [README](https://github.com/Yubico/libfido2/blob/1.17.0/README.adoc) | **Windows 11 x64**, using the official x64 release artifact or a controlled build. Treat ARM64 as a separate optional target; do not promise it solely because an upstream artifact exists. | Bundle the matching DLL set next to the CLI in an application-owned, non-user-writable directory; account for the Visual C++ runtime (see below). If the Windows Hello backend is selected, validate its API availability on the chosen OS floor. Windows 11 is a conservative product baseline, not libfido2's asserted technical minimum. |
| **macOS** | Upstream lists macOS as known-working, and documents Homebrew installation. It does not state a deployment-target version. [README](https://github.com/Yubico/libfido2/blob/1.17.0/README.adoc) | **Currently supported macOS major releases** (set the numeric floor when the product support window is decided). | Build and sign for the chosen architecture(s), and test the actual HID access and app packaging. Do not infer a minimum macOS version from upstream CI or the generic “known to work” statement. |
| **Ubuntu/Debian family** | Upstream documents Ubuntu 20.04+ package installation names (`libfido2-1`, `libfido2-dev`, `fido2-tools`) and mentions its PPA for newer versions; its sample Ubuntu 18.04 instructions are older and not a sensible new support baseline. The README does not promise that the distro repository has >=1.17.0. [README](https://github.com/Yubico/libfido2/blob/1.17.0/README.adoc) | **Ubuntu 24.04 LTS x86-64** as a practical packaging baseline, contingent on meeting the 1.17.0 version floor. | Check the actual package version; the package name alone is not enough. Use a trusted, maintained source for >=1.17.0 (distro package when available, otherwise a controlled app build/package). Debian-derived distributions vary in release cadence and backports. |
| **Fedora family** | Upstream documents `dnf install libfido2 libfido2-devel fido2-tools` for Fedora 34 and later. This is a package-name / installation example, not a guarantee that a given Fedora release contains 1.17.0. [README](https://github.com/Yubico/libfido2/blob/1.17.0/README.adoc) | **One currently supported Fedora x86-64 release**, with package version checked against >=1.17.0. | Choose a specific Fedora release at implementation time and test its runtime dependency versions. Fedora's faster release cycle differs from Ubuntu LTS; avoid pinning the support promise to a stale version number without refreshing it. |

### Minimum OS version versus candidate support floor

For all three desktop OSes, the cited libfido2 release documentation names platforms but no OS minimum. A minimum practical baseline cannot honestly be derived from that statement alone. The candidate matrix above intentionally leans on supported OS releases and straightforward packaging rather than claiming an upstream compatibility floor. In particular:

- **Windows:** a lower Windows version may work with some libfido2 backends/builds, but no minimum is asserted here. Validate the selected backend and all bundled binaries before supporting an older release.
- **macOS:** the upstream README supplies no minimum deployment target. Set it based on the app's supported-OS policy and validate the build target and USB/HID behavior on that minimum.
- **Linux:** the app's actual minimum depends on its Rust target, native-library linkage, libc/runtime baseline, and package availability, not merely on libfido2's supported-platform list. Build/test separately for the selected distro baseline(s).

## Native dependencies and build/runtime implications

Yubico's `hmac-secret` guidance describes the extension's credential-scoped operation and distinguishes `hmac-secret` from `hmac-secret-mc`; clients should check authenticator capability rather than infer support from OS or library version. The libfido2 1.17.0 release note is narrower: it adds support for 64-byte salts when using `windows://hello`. [Yubico: `hmac-secret`](https://docs.yubico.com/yesdk/users-manual/application-fido2/hmac-secret.html) · [libfido2 NEWS](https://github.com/Yubico/libfido2/blob/1.17.0/NEWS)

The libfido2 1.17.0 README lists **libcbor, OpenSSL 3.0 or newer, and zlib** as dependencies; **Linux additionally requires libudev**. Its build instructions use CMake and `make` on Unix-like systems and note that `pkg-config` may be needed. Building the optional HIDAPI backend requires hidapi; the README marks `USE_HIDAPI` off by default, so do not add hidapi as a requirement unless the selected build enables it. [libfido2 README: Dependencies and Building](https://github.com/Yubico/libfido2/blob/1.17.0/README.adoc)

For a Rust FFI application, the practical split is:

- **Build environment:** Rust toolchain plus CMake, a C compiler, and make; package metadata / `pkg-config` where the selected build requires it. When compiling or linking libfido2, provide the development files for its required native dependencies.
- **Linux runtime:** libfido2 >=1.17.0, libcbor, OpenSSL 3, zlib, and libudev (plus the normal system C runtime). This list follows upstream's dependency statement; exact shared-library package names vary by distro.
- **Windows/macOS runtime:** use the matching upstream/platform build's dependency closure and inspect the actual artifact/linkage. Do not assume that a Windows ZIP or macOS build has no non-system runtime requirements. In particular, upstream explicitly warns that its Windows dynamic artifacts are built with `/MD` and may need the corresponding Visual C++ runtime. [README: Windows](https://github.com/Yubico/libfido2/blob/1.17.0/README.adoc)

The upstream release page provides signed release artifacts; where distributing upstream native binaries, verify the release signature and select the right architecture. [Yubico libfido2 releases](https://developers.yubico.com/libfido2/Releases/)

## Device access by OS

### Windows

libfido2 supports Windows and its default build configuration enables `USE_WINHELLO`, which exposes Windows Hello as a FIDO device. The exact transport/backend chosen by the shipped library matters; an app should test the selected backend rather than assuming that all Windows paths behave identically. [README: build options](https://github.com/Yubico/libfido2/blob/1.17.0/README.adoc)

Windows provides a HID class-driver architecture and user-mode HID APIs, but access can still be affected by device policy and backend choice. No separate YubiKey vendor driver requirement is specified by libfido2's platform instructions. Avoid making “works for every standard user or managed PC” a support claim; test the intended account and deployment environment. [Microsoft: HID architecture](https://learn.microsoft.com/en-us/windows-hardware/drivers/hid/hid-architecture)

### macOS

The upstream platform list and Homebrew instructions establish macOS as a supported build/use platform, but do not specify an additional YubiKey driver or a user permission recipe. The macOS HID backend is OS-integrated; there is no upstream instruction to install a vendor kernel driver. Treat device discovery, app signing/notarization, and any OS privacy/security prompts as test items on the chosen deployment floor, rather than inferring universal access from upstream's platform list. [libfido2 README](https://github.com/Yubico/libfido2/blob/1.17.0/README.adoc) · [Apple IOKit HID Manager](https://developer.apple.com/documentation/iokit/iohidmanager)

### Linux

Upstream says a udev rule **may** be needed for FIDO HID access and gives this example for Yubico vendor ID `1050`, granting read/write to `plugdev`:

```udev
KERNEL=="hidraw*", SUBSYSTEM=="hidraw", \
  MODE="0664", GROUP="plugdev", ATTRS{idVendor}=="1050"
```

Prefer a distribution's packaged device-access rule when present. Otherwise document a narrowly scoped udev rule and an appropriate local group for that distro; group conventions such as `plugdev` are not uniform. Do not solve access by instructing users to run the CLI with `sudo` or to make the device world-writable. [libfido2 README: Linux installation and sample udev rule](https://github.com/Yubico/libfido2/blob/1.17.0/README.adoc)

## Secure Windows DLL packaging

The libfido2 1.17.0 README gives unusually specific deployment guidance: unpack its libraries in a **trusted, non-writable directory**, place DLLs alongside the executable, and consult Microsoft guidance for safe DLL deployment. It also notes `/MD` linkage and a possible Visual C++ runtime requirement. [libfido2 README: Windows](https://github.com/Yubico/libfido2/blob/1.17.0/README.adoc)

For an installer/distribution, the safe baseline is:

1. Ship the architecture-matched libfido2 DLL and its required DLL dependencies together in the application install directory, controlled so an unprivileged user cannot replace them.
2. Do not load the library by a bare name from the current working directory or an uncontrolled `PATH`. Use an explicit trusted application directory and Windows' safe DLL-loading mechanisms; Microsoft documents search-order risks and `LoadLibraryEx` search flags. [Microsoft: DLL search order](https://learn.microsoft.com/en-us/windows/win32/dlls/dynamic-link-library-search-order) · [Microsoft: DLL security](https://learn.microsoft.com/en-us/windows/win32/dlls/dynamic-link-library-security) · [Microsoft: LoadLibraryEx](https://learn.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-loadlibraryexw)
3. Include or declare the matching Microsoft Visual C++ runtime as needed by the artifact; verify this from the shipped binary dependency set rather than assuming it is already installed.
4. Pin the upstream release and verify its published signature/checksum before packaging. Avoid modifying upstream DLLs or relying on an ambient search path.

A user-writable portable-app directory does not satisfy upstream's trusted/non-writable directory recommendation. If a portable build is required, its DLL-loading and directory-permission model needs separate security review.

## Recommended candidate matrix (not a decision)

To keep first implementation packaging tractable while covering the main desktop families, consider:

- **Windows 11 x64**, with an architecture-matched, signed/verified libfido2 1.17+ package and trusted side-by-side DLL loading.
- **Currently supported macOS releases** for one selected architecture initially (or universal only if build/test capacity permits). Determine the numeric minimum from the product's OS support policy, since upstream states none.
- **Ubuntu 24.04 LTS x86-64** and **one currently supported Fedora x86-64 release**, both requiring libfido2 >=1.17.0 and functioning non-root udev access. Package versions and native dependency names must be checked on those release targets. If a distro's repo is older, pick one maintained distribution strategy (controlled bundled build or trusted package source), rather than silently accepting an older library.

The support matrix should be narrowed or expanded by the project owner after deciding packaging ownership, architecture coverage, and maintenance capacity. Consider ordinary hardware smoke tests for each promised OS/backend/device combination before making a support claim; this report does not perform or imply those tests.

## Sources

- Yubico, [libfido2 1.17.0 README](https://github.com/Yubico/libfido2/blob/1.17.0/README.adoc) — supported platforms, package examples, dependency/build requirements, Linux udev example, Windows artifact and DLL guidance.
- Yubico, [libfido2 1.17.0 NEWS](https://github.com/Yubico/libfido2/blob/1.17.0/NEWS) — release changes, including Windows Hello 64-byte `hmac-secret` salts.
- Yubico, [libfido2 release artifacts](https://developers.yubico.com/libfido2/Releases/) — signed source and Windows packages.
- Microsoft, [HID architecture](https://learn.microsoft.com/en-us/windows-hardware/drivers/hid/hid-architecture), [DLL search order](https://learn.microsoft.com/en-us/windows/win32/dlls/dynamic-link-library-search-order), [DLL security](https://learn.microsoft.com/en-us/windows/win32/dlls/dynamic-link-library-security), and [LoadLibraryEx](https://learn.microsoft.com/en-us/windows/win32/api/libloaderapi/nf-libloaderapi-loadlibraryexw).
- Apple, [IOKit HID Manager](https://developer.apple.com/documentation/iokit/iohidmanager).
