//! Interactive `init` and `respond` commands.
//!
//! The user's string and PIN are accepted only through hidden prompts. The response
//! is sent to the system clipboard, never printed; the user explicitly confirms when
//! to clear it. Clipboard managers and the OS may retain their own copies.

use std::{
    env,
    error::Error,
    io::{self, Write},
};

use arboard::Clipboard;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use yubisha::{derive_salt, fido2::Device, identity::AppIdentity};
use zeroize::Zeroizing;

// Counts Unicode code points after NFC normalization, as specified in the response contract.
const DEFAULT_INPUT_LIMIT: usize = 256;

fn main() {
    if let Err(error) = run() {
        eprintln!("Error: {error}");
        std::process::exit(1);
    }
}

/// Parse the deliberately small CLI surface without accepting input or PINs as args.
fn run() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    // Only command names and the numeric cap are accepted as args; secrets are prompted later.
    match args.as_slice() {
        [command] if command == "init" => initialize(),
        [command] if command == "respond" => respond(DEFAULT_INPUT_LIMIT),
        [command, flag, limit] if command == "respond" && flag == "--max-input-chars" => {
            let limit = limit.parse::<usize>().map_err(|_| {
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "max input chars must be a non-negative integer",
                )
            })?;
            respond(limit)
        }
        [command] if command == "--help" || command == "-h" => {
            print_help();
            Ok(())
        }
        _ => {
            print_help();
            Err(io::Error::new(io::ErrorKind::InvalidInput, "invalid command or arguments").into())
        }
    }
}

/// Create one discoverable app credential on the YubiKey; persist no local handle.
fn initialize() -> Result<(), Box<dyn Error>> {
    // The stable public RP ID/user handle identify this app on every platform.
    let identity = AppIdentity::from_env()?;
    let device = Device::connect()?;
    let pin = prompt_pin_if_configured(&device)?;
    eprintln!("Checking for an existing Yubisha credential; touch if requested.");
    io::stderr().flush()?;
    if device.app_credential_exists(&identity, pin.as_deref().map(String::as_str))? {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "a Yubisha credential already exists on this YubiKey; use respond instead",
        )
        .into());
    }

    eprintln!(
        "Touch your YubiKey to create its discoverable Yubisha credential (60-second timeout)."
    );
    io::stderr().flush()?;
    device.initialize(&identity, pin.as_deref().map(String::as_str))?;
    println!(
        "Discoverable YubiKey credential initialized. No credential metadata was written locally."
    );
    Ok(())
}

/// Derive a response with the resident credential found by RP ID and transfer it clipboard-only.
fn respond(max_input_chars: usize) -> Result<(), Box<dyn Error>> {
    // Use the same public identity values that `init` used to create the resident credential.
    let identity = AppIdentity::from_env()?;
    let device = Device::connect()?;
    let pin = prompt_pin_if_configured(&device)?;
    // Hidden input avoids shell history, terminal echo, and command-line exposure.
    let input = Zeroizing::new(rpassword::prompt_password("Input: ")?);
    let salt = Zeroizing::new(derive_salt(input.as_str(), max_input_chars)?);
    drop(input);

    eprintln!("Touch your YubiKey to generate the response (60-second timeout).");
    io::stderr().flush()?;
    let response =
        Zeroizing::new(device.response(&identity, &salt, pin.as_deref().map(String::as_str))?);
    let output = Zeroizing::new(STANDARD.encode(response.as_ref()));
    drop(salt);

    let mut clipboard = Clipboard::new().map_err(|_| {
        io::Error::other("system clipboard is unavailable; no response was displayed")
    })?;
    // Do not display or log the response; the clipboard is the only output channel.
    clipboard
        .set_text(output.as_str())
        .map_err(|_| io::Error::other("could not copy response to the system clipboard"))?;
    println!("Response copied to clipboard. Paste it, then press Enter here to clear it.");
    io::stdout().flush()?;

    let mut confirmation = String::new();
    if io::stdin().read_line(&mut confirmation)? == 0 {
        return Err(io::Error::other(
            "no confirmation received; the response may remain in the clipboard, clear it manually",
        )
        .into());
    }

    let current = Zeroizing::new(clipboard.get_text().map_err(|_| {
        io::Error::other("could not verify clipboard contents; clear the clipboard manually")
    })?);
    // Clear only our own still-current value; never erase a newer clipboard item.
    if current.as_str() == output.as_str() {
        clipboard
            .clear()
            .map_err(|_| io::Error::other("could not clear the clipboard; clear it manually"))?;
        println!("Clipboard cleared.");
    } else {
        println!("Clipboard changed; left untouched to avoid clearing other content.");
    }

    Ok(())
}

/// Prompt only when the YubiKey reports a configured FIDO2 PIN; never change it.
fn prompt_pin_if_configured(device: &Device) -> Result<Option<Zeroizing<String>>, Box<dyn Error>> {
    if device.pin_configured() {
        Ok(Some(Zeroizing::new(rpassword::prompt_password(
            "YubiKey FIDO2 PIN: ",
        )?)))
    } else {
        Ok(None)
    }
}

/// Print command syntax without reading credentials or touching the YubiKey.
fn print_help() {
    println!(
        "Usage:\n  yubisha init\n  yubisha respond [--max-input-chars N]\n\nInput is hidden. Responses are copied only to the system clipboard."
    );
}
