//! OVH SMS sender CLI
//!
//! This application sends SMS through OVH http2sms API.
//! Identifiers can be passed as command-line arguments or environment variables.
//! The message is read from standard input (stdin).

use anyhow::{bail, Context, Result};
use clap::Parser;
use reqwest::blocking::Client;
use std::collections::HashMap;
use std::io::{self, Read};
use unicode_segmentation::UnicodeSegmentation;

// SMS length constants
const MAX_SMS_7BIT: usize = 160;
const MAX_SMS_UNICODE: usize = 70;
const MAX_SMS_7BIT_COMMERCIAL: usize = 149; // With STOP
const MAX_SMS_UNICODE_COMMERCIAL: usize = 59; // With STOP
const STOP_MESSAGE_LENGTH: usize = 11; // "STOP XXXXX" length

/// GSM 03.38 7-bit character set
const GSM_7BIT_CHARS: &[char] = &[
    '@', '£', '$', '¥', 'è', 'é', 'ù', 'ì', 'ò', 'ç', '\n', 'Ø', 'ø', '\r', 'Å', 'å',
    'Δ', '_', 'Φ', 'Γ', 'Λ', 'Ω', 'Π', 'Ψ', 'Σ', 'Θ', 'Ξ', 'Æ', 'æ', 'ß', 'É',
    ' ', '!', '"', '#', '¤', '%', '&', '\'', '(', ')', '*', '+', ',', '-', '.', '/',
    '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', ':', ';', '<', '=', '>', '?',
    '¡', 'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O',
    'P', 'Q', 'R', 'S', 'T', 'U', 'V', 'W', 'X', 'Y', 'Z', 'Ä', 'Ö', 'Ñ', 'Ü', '§',
    '¿', 'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', 'i', 'j', 'k', 'l', 'm', 'n', 'o',
    'p', 'q', 'r', 's', 't', 'u', 'v', 'w', 'x', 'y', 'z', 'ä', 'ö', 'ñ', 'ü', 'à',
];

/// GSM 03.38 7-bit extension characters (count as 2)
const GSM_7BIT_EXT_CHARS: &[char] = &[
    '^', '{', '}', '\\', '[', '~', ']', '|', '€',
];

/// Command-line arguments
#[derive(Parser, Debug)]
#[command(
    author = "Philippe TEMESI <https://www.tems.be>",
    version = "0.1.0",
    about = "Send SMS via OVH http2sms API",
    long_about = "Send SMS using OVH http2sms API.\n\
                  Identifiers can be passed as arguments or via environment variables.\n\
                  The message is read from standard input (stdin)."
)]
struct Args {
    /// SMS account (e.g., sms-xx11111-1)
    #[arg(short, long, env = "OVH_SMS_ACCOUNT")]
    account: String,

    /// SMS user login
    #[arg(short, long, env = "OVH_SMS_LOGIN")]
    login: String,

    /// SMS user password
    #[arg(short, long, env = "OVH_SMS_PASSWORD")]
    password: String,

    /// Sender name (declared on your account)
    #[arg(short, long)]
    from: Option<String>,

    /// Recipient(s) - comma separated (e.g., 0033612345678,0033698765432)
    #[arg(short, long, value_delimiter = ',', required = true)]
    to: Vec<String>,

    /// Response format (text, json, xml)
    #[arg(long, default_value = "text", value_parser = ["text", "json", "xml"])]
    format: String,

    /// Deferred sending date (format hhmmjjMMAAAA, e.g., 125025112019)
    #[arg(long)]
    deferred: Option<String>,

    /// SMS class (0-3)
    #[arg(long, value_parser = clap::value_parser!(u8).range(0..=3))]
    class: Option<u8>,

    /// Encoding (1=7bit, 2=Unicode) - auto-detected if not specified
    #[arg(long, value_parser = clap::value_parser!(u8).range(1..=2))]
    sms_coding: Option<u8>,

    /// Do not append STOP (for non-commercial SMS)
    #[arg(long)]
    no_stop: bool,

    /// Custom tag (max 20 characters)
    #[arg(long)]
    tag: Option<String>,

    /// Use short sender with response (--from is ignored in this case)
    #[arg(long)]
    sender_for_response: bool,
}

/// Analyzed message structure
struct AnalyzedMessage {
    content: String,
    encoding: u8, // 1 = 7bit, 2 = Unicode
    character_count: usize,
    sms_count: usize,
    commercial: bool,
}

impl AnalyzedMessage {
    /// Analyze message to determine encoding and SMS count
    fn new(content: &str, no_stop: bool) -> Self {
        let commercial = !no_stop;
        
        // Determine required encoding
        let (encoding, char_count) = Self::detect_encoding(content);
        
        // Calculate SMS count
        let sms_count = if commercial {
            if encoding == 1 {
                // 7bit with STOP
                if char_count <= MAX_SMS_7BIT_COMMERCIAL {
                    1
                } else {
                    // From 2nd SMS onward, we have 153 characters
                    1 + ((char_count - MAX_SMS_7BIT_COMMERCIAL) + 152) / 153
                }
            } else {
                // Unicode with STOP
                if char_count <= MAX_SMS_UNICODE_COMMERCIAL {
                    1
                } else {
                    1 + ((char_count - MAX_SMS_UNICODE_COMMERCIAL) + 69) / 70
                }
            }
        } else {
            if encoding == 1 {
                // 7bit without STOP
                if char_count <= MAX_SMS_7BIT {
                    1
                } else {
                    1 + ((char_count - MAX_SMS_7BIT) + 152) / 153
                }
            } else {
                // Unicode without STOP
                if char_count <= MAX_SMS_UNICODE {
                    1
                } else {
                    1 + ((char_count - MAX_SMS_UNICODE) + 69) / 70
                }
            }
        };

        Self {
            content: content.to_string(),
            encoding,
            character_count: char_count,
            sms_count,
            commercial,
        }
    }

    /// Detect if message requires Unicode encoding
    fn detect_encoding(text: &str) -> (u8, usize) {
        let mut needs_unicode = false;
        let mut char_count = 0;
        
        for c in text.graphemes(true) {
            let chars: Vec<char> = c.chars().collect();
            if chars.len() == 1 {
                let ch = chars[0];
                if GSM_7BIT_CHARS.contains(&ch) {
                    char_count += 1;
                } else if GSM_7BIT_EXT_CHARS.contains(&ch) {
                    char_count += 2; // Extension characters count double
                } else {
                    needs_unicode = true;
                    break;
                }
            } else {
                // Grapheme with multiple characters (e.g., emoji) => Unicode
                needs_unicode = true;
                break;
            }
        }

        if needs_unicode {
            // Count real Unicode characters (graphemes)
            let unicode_count = text.graphemes(true).count();
            (2, unicode_count)
        } else {
            (1, char_count)
        }
    }

    /// Check if message exceeds acceptable limits
    fn validate(&self) -> Result<()> {
        let max_sms = 10; // Reasonable limit, OVH doesn't specify
        
        if self.sms_count > max_sms {
            bail!(
                "Message too long: {} SMS required (maximum recommended: {}).\n\
                 Current message: {} characters {}",
                self.sms_count, max_sms, self.character_count,
                if self.encoding == 1 { "(7bit)" } else { "(Unicode)" }
            );
        }

        if self.commercial && self.sms_count > 1 {
            eprintln!(
                "⚠️  Warning: commercial message of {} SMS ({} characters).",
                self.sms_count, self.character_count
            );
        }

        Ok(())
    }
}

/// Validate phone numbers (simple international format check)
fn validate_phone_numbers(numbers: &[String]) -> Result<()> {
    for num in numbers {
        if !num.starts_with("00") && !num.starts_with('+') {
            bail!(
                "Number '{}' must be in international format (00... or +...)",
                num
            );
        }
        if !num.chars().all(|c| c.is_ascii_digit() || c == '+') {
            bail!("Number '{}' contains invalid characters", num);
        }
    }
    Ok(())
}

/// Validate deferred date format
fn validate_deferred_format(deferred: &str) -> Result<()> {
    if deferred.len() != 12 {
        bail!("Deferred format must be hhmmjjMMAAAA (12 digits)");
    }
    if !deferred.chars().all(|c| c.is_ascii_digit()) {
        bail!("Deferred must contain only digits");
    }
    Ok(())
}

/// Process API response according to requested format
fn process_response(body: &str, format: &str, sms_count: usize) -> Result<()> {
    match format {
        "json" | "xml" => {
            // For JSON/XML, output raw response
            println!("{}", body);
        }
        _ => {
            // Plain text format: parse for user-friendly display
            let lines: Vec<&str> = body.lines().collect();
            if lines.is_empty() {
                bail!("Empty response");
            }

            if lines[0] == "OK" && lines.len() >= 3 {
                println!("✅ Success!");
                println!("   Remaining credits: {}", lines[1]);
                
                let ids = &lines[2..];
                if ids.len() == 1 {
                    println!("   SMS ID: {}", ids[0]);
                } else {
                    println!("   SMS IDs: {}", ids.join(", "));
                }
                
                if sms_count > 1 {
                    println!("   (Message sent in {} SMS parts)", sms_count);
                }
            } else if lines[0] == "KO" && lines.len() >= 2 {
                eprintln!("❌ Failed");
                eprintln!("   Reason: {}", lines[1]);
                std::process::exit(1);
            } else {
                eprintln!("Unexpected response:");
                eprintln!("{}", body);
                std::process::exit(1);
            }
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    let args = Args::parse();

    // Validate recipients
    validate_phone_numbers(&args.to)?;

    // Validate tag
    if let Some(tag) = &args.tag {
        if tag.len() > 20 {
            bail!("Tag must not exceed 20 characters");
        }
        if !tag.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
            bail!("Tag must contain only letters, numbers, underscores and hyphens");
        }
    }

    // Validate sender
    if !args.sender_for_response && args.from.is_none() {
        bail!("Sender (--from) is required unless --sender-for-response is used");
    }

    // Read message from stdin
    let mut message = String::new();
    io::stdin().read_to_string(&mut message)
        .context("Failed to read message from stdin")?;

    let message = message.trim();
    if message.is_empty() {
        bail!("Message cannot be empty");
    }

    // Analyze and validate message
    let analyzed = AnalyzedMessage::new(message, args.no_stop);
    analyzed.validate()?;

    // Display debug info if needed
    if analyzed.sms_count > 1 {
        eprintln!(
            "📨 Message: {} characters ({}) -> {} SMS",
            analyzed.character_count,
            if analyzed.encoding == 1 { "7bit" } else { "Unicode" },
            analyzed.sms_count
        );
    }

    // Build parameters
    let mut params = HashMap::new();
    params.insert("account", args.account.as_str());
    params.insert("login", args.login.as_str());
    params.insert("password", args.password.as_str());

    // Handle joined recipients (needs to live long enough)
    let to_joined = args.to.join(",");
    params.insert("to", to_joined.as_str());

    params.insert("message", message);
    params.insert("contentType", match args.format.as_str() {
        "json" => "application/json",
        "xml" => "application/xml",
        _ => "text/plain",
    });

    // Handle sender
    if args.sender_for_response {
        params.insert("senderForResponse", "1");
        params.insert("from", ""); // Must be empty
    } else if let Some(from) = &args.from {
        params.insert("from", from.as_str());
    }

    // Optional parameters
    if let Some(deferred) = &args.deferred {
        validate_deferred_format(deferred)?;
        params.insert("deferred", deferred.as_str());
    }

    // For class, we need to keep the string alive
    let class_str = if let Some(class) = args.class {
        Some(class.to_string())
    } else {
        None
    };

    if let Some(class_str) = &class_str {
        params.insert("class", class_str.as_str());
    }

    // Use detected encoding if not specified
    let sms_coding = args.sms_coding.unwrap_or(analyzed.encoding);
    let sms_coding_str = sms_coding.to_string();
    params.insert("smsCoding", sms_coding_str.as_str());

    if args.no_stop {
        params.insert("noStop", "1");
    }

    if let Some(tag) = &args.tag {
        params.insert("tag", tag.as_str());
    }

    // Build URL with automatic encoding
    let base_url = "https://www.ovh.com/cgi-bin/sms/http2sms.cgi";
    let url = reqwest::Url::parse_with_params(base_url, &params)?;

    // Send request
    let client = Client::new();
    let response = client.get(url).send()?;

    // Check HTTP status
    if !response.status().is_success() {
        bail!("HTTP error: {}", response.status());
    }

    // Read response body
    let body = response.text()?;

    // Process and display response
    process_response(&body, &args.format, analyzed.sms_count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_encoding_7bit() {
        let msg = "Hello world!";
        let (encoding, count) = AnalyzedMessage::detect_encoding(msg);
        assert_eq!(encoding, 1);
        assert_eq!(count, msg.len());
    }

    #[test]
    fn test_detect_encoding_7bit_with_ext() {
        let msg = "Hello {world}";
        let (encoding, count) = AnalyzedMessage::detect_encoding(msg);
        assert_eq!(encoding, 1);
        assert_eq!(count, 13); // { and } count double each
    }

    #[test]
    fn test_detect_encoding_unicode() {
        let msg = "Hello 世界";
        let (encoding, count) = AnalyzedMessage::detect_encoding(msg);
        assert_eq!(encoding, 2);
        assert_eq!(count, 8); // "Hello " (6) + "世界" (2) = 8 Unicode characters
    }

    #[test]
    fn test_detect_encoding_emoji() {
        let msg = "Hello 👋";
        let (encoding, count) = AnalyzedMessage::detect_encoding(msg);
        assert_eq!(encoding, 2);
        assert_eq!(count, 7); // "Hello " (6) + "👋" (1) = 7 Unicode characters
    }

    #[test]
    fn test_sms_count_7bit_normal() {
        let msg = AnalyzedMessage::new("A".repeat(160).as_str(), true);
        assert_eq!(msg.sms_count, 1);
        assert_eq!(msg.encoding, 1);

        let msg = AnalyzedMessage::new("A".repeat(161).as_str(), true);
        assert_eq!(msg.sms_count, 2);
    }

    #[test]
    fn test_sms_count_7bit_commercial() {
        let msg = AnalyzedMessage::new("A".repeat(149).as_str(), false);
        assert_eq!(msg.sms_count, 1);
        assert_eq!(msg.commercial, true);

        let msg = AnalyzedMessage::new("A".repeat(150).as_str(), false);
        assert_eq!(msg.sms_count, 2);
    }

    #[test]
    fn test_sms_count_unicode_normal() {
        let msg = AnalyzedMessage::new("世".repeat(70).as_str(), true);
        assert_eq!(msg.sms_count, 1);
        assert_eq!(msg.encoding, 2);

        let msg = AnalyzedMessage::new("世".repeat(71).as_str(), true);
        assert_eq!(msg.sms_count, 2);
    }

    #[test]
    fn test_sms_count_unicode_commercial() {
        let msg = AnalyzedMessage::new("世".repeat(59).as_str(), false);
        assert_eq!(msg.sms_count, 1);
        assert_eq!(msg.commercial, true);

        let msg = AnalyzedMessage::new("世".repeat(60).as_str(), false);
        assert_eq!(msg.sms_count, 2);
    }

    #[test]
    fn test_validate_phone_numbers() {
        assert!(validate_phone_numbers(&["0033612345678".to_string()]).is_ok());
        assert!(validate_phone_numbers(&["+33612345678".to_string()]).is_ok());
        assert!(validate_phone_numbers(&["0612345678".to_string()]).is_err());
        assert!(validate_phone_numbers(&["00336ABC".to_string()]).is_err());
    }

    #[test]
    fn test_validate_deferred_format() {
        assert!(validate_deferred_format("125025112019").is_ok());
        assert!(validate_deferred_format("12502").is_err());
        assert!(validate_deferred_format("12502511201A").is_err());
    }
}

