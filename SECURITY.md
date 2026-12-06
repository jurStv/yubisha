# Security Policy

Yubisha is pre-release software. No stable release or long-term support policy has been declared; until then, security review applies to the current `main` branch.

## Reporting a vulnerability

Please report suspected vulnerabilities through GitHub's private vulnerability reporting for this repository. If private reporting is unavailable, contact the maintainer privately through the GitHub profile. Do not publish exploit details in a public issue before coordinated disclosure.

A useful report includes the affected commit or build, operating system/architecture, `libfido2` version, YubiKey model/firmware, and a minimal reproduction using synthetic input. Never include real input strings, PINs, HMAC responses, credential identifiers, clipboard contents, or unredacted logs/crash dumps.

Vulnerabilities in YubiKey firmware, `libfido2`, operating systems, or other third-party components should also be reported through their maintainers' security channels.

## Test-data handling

Hardware tests must run offline on the local test host. Do not use AI/LLM services during test execution or send them test inputs, PINs, responses, credential metadata, clipboard contents, logs, crash data, or results. Automated repository tests use synthetic fixtures and must not access a physical YubiKey.
