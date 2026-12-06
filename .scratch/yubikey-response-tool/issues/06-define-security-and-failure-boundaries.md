# Define security and failure boundaries

Type: grilling
Status: resolved
Blocked by: 03, 04, 07, 08

## Question

Given the selected mechanism and interface, what security guarantees and failure behavior must the specification require beyond the settled constraints of no network, no persistent history, and preserving both OTP slots? Decide how to handle touch/presence and PIN/user verification, missing or unsupported keys, permission errors and timeouts, clipboard use, in-memory input/response handling, diagnostics, and error messages without promising guarantees the platform cannot provide.

## Answer

- Require physical touch for credential initialization and each response; do not use silent assertions.
- Request FIDO2 user verification/PIN for operations when a PIN is configured or the authenticator policy requires UV. If no PIN is configured and policy does not require UV, allow touch-only operation. Never set/change the PIN automatically or downgrade when the authenticator requires UV.
- Read the input using a hidden interactive prompt; do not accept it as a command-line argument, echo it, or include it in errors/logs. Keep no application-managed input/response history and use no network.
- Do not print the response to the terminal. Put it on the system clipboard; after the user pastes it and confirms, clear the active clipboard only if it still contains this response, best-effort clear application-owned buffers, and exit. Clipboard-history tools, OS copies, swap, crash dumps, and terminal/clipboard-manager memory cannot be reliably erased by the tool; the user accepts this external retention risk.
- Fail closed on missing/unsupported keys, unsupported extensions, permission errors, touch timeout, PIN/UV failures, or clipboard errors. Give a concise actionable error without input, response, or PIN, and never fall back to OTP or software-only HMAC.
- Best-effort zeroize application-owned input/response buffers when no longer needed, without claiming guaranteed erasure from the OS or other processes.

