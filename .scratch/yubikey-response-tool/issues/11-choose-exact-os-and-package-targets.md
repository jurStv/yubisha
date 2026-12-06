# Choose exact OS and package targets

Type: grilling
Status: resolved
Blocked by: 10, 12

## Question

After reviewing the platform and packaging research, which concrete Windows and macOS versions and Linux distribution/package targets should the implementation-ready specification promise? Choose a support commitment that matches the broad desktop matrix already selected and is maintainable for a Rust CLI using `libfido2`, while distinguishing supported targets from untested possibilities.

## Answer

Initial desktop matrix: Windows 11 x64; the latest and immediately previous macOS major releases that Apple still supports with security updates, Apple Silicon (ARM64) only; Linux on Ubuntu 24.04 LTS x86-64 and one currently supported Fedora x86-64 release. Also include Ubuntu 26.04 ARM64, matching the current development host. Do not promise support for arbitrary Linux distributions or architectures.

Use `libfido2 >=1.17.0` on Windows because of the Windows DLL search-path advisory, and `>=1.16.0` on Linux/macOS for the required 32-byte hmac-secret flow; use the newest maintained release at or above each floor. On Linux, require non-root HID access using the distro's appropriate udev rules. For Fedora, select the exact supported release at implementation/release time; package availability must meet the version floor. These are target commitments, not claims that the whole matrix has already been hardware-tested.

Research: [libfido2 OS and packaging matrix](../research/libfido2-os-packaging-matrix.md); [libfido2 1.16 hmac-secret compatibility and security](../research/libfido2-1-16-hmac-secret-compatibility.md).
