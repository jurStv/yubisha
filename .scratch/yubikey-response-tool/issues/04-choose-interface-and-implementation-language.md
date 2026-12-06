# Choose the interface and implementation language

Type: grilling
Status: resolved
Blocked by: 02, 03

## Question

Given the selected YubiKey mechanism and library options, should the implementation be a CLI or desktop app, and should it use Rust or TypeScript? Choose the smallest cross-platform approach that can reliably access the required YubiKey behavior and meet the security boundaries. Consider the user's preference that a CLI may be simpler, without treating that as settled.

## Answer

Specify a CLI, using a simple interactive prompt rather than a desktop app or full-screen TUI. Use Rust for now; the leading FIDO2 integration path is Rust FFI to Yubico's `libfido2`, subject to a working `hmac-secret` feasibility check. This is a provisional language choice: switch to TypeScript if subsequent evidence demonstrates clear benefits for this tool.
