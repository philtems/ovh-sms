# OVH SMS CLI

A command-line tool to send SMS messages through the OVH http2sms API. The application reads the message content from standard input (stdin) and accepts all necessary parameters via command-line arguments or environment variables.

## Author

Philippe TEMESI - <https://www.tems.be>

## Version

0.1.0 (2026)

## Requirements

- An OVH SMS account with available credits
- An SMS user created in your OVH control panel
- An active sender name declared on your account

## Usage

echo "Your message" | ovh-sms [OPTIONS] --account <ACCOUNT> --login <LOGIN> --password <PASSWORD> --to <TO>

Options
Required
Option	Environment Variable	Description
-a, --account <ACCOUNT>	OVH_SMS_ACCOUNT	SMS account identifier (e.g., sms-xx11111-1)
-l, --login <LOGIN>	OVH_SMS_LOGIN	SMS user login
-p, --password <PASSWORD>	OVH_SMS_PASSWORD	SMS user password
-t, --to <TO>		Recipient phone number(s) in international format. Multiple recipients can be separated by commas (e.g., 0033612345678,0033698765432)
Sender Options
Option	Description
-f, --from <FROM>	Sender name (must be declared on your account)
--sender-for-response	Use short sender that allows replies. When this option is used, --from is ignored
Message Options
Option	Description
--no-stop	Do not append "STOP" to the message (for non-commercial SMS only)
--sms-coding <1|2>	Force encoding: 1=7bit, 2=Unicode. If not specified, auto-detected from message content
Delivery Options
Option	Description
--deferred <DEFERRED>	Deferred sending date in format: hhmmjjMMAAAA (e.g., 125025112019 for 2019-11-25 at 12:50)
--class <0-3>	SMS class: 0=flash, 1=phone memory, 2=SIM card, 3=external device
Other Options
Option	Description
--format <text|json|xml>	Response format (default: text)
--tag <TAG>	Custom tag to identify messages (max 20 characters, alphanumeric + _ and -)
-h, --help	Print help information
-V, --version	Print version information
Environment Variables

All required parameters can also be set using environment variables to avoid exposing sensitive data in command history:

    OVH_SMS_ACCOUNT

    OVH_SMS_LOGIN

    OVH_SMS_PASSWORD

Message Length and Encoding

The application automatically detects the required encoding:

    7-bit encoding (GSM 03.38): 160 characters per SMS

    Unicode encoding: 70 characters per SMS

For commercial SMS (without --no-stop), the "STOP" message is automatically appended and reduces available characters:

    7-bit commercial: 149 characters for first SMS, 153 for subsequent SMS

    Unicode commercial: 59 characters for first SMS, 70 for subsequent SMS

If your message exceeds the limit for a single SMS, it will be automatically split into multiple parts (each part counts as one SMS credit).
Exit Codes

    0: Success

    1: Error (invalid parameters, API error, etc.)

Examples
Basic usage
bash

echo "Hello world" | ovh-sms \
  --account sms-xx11111-1 \
  --login myuser \
  --password mypass \
  --from "MyCompany" \
  --to 0033612345678

Using environment variables
bash

export OVH_SMS_ACCOUNT="sms-xx11111-1"
export OVH_SMS_LOGIN="myuser"
export OVH_SMS_PASSWORD="mypass"

echo "Message from file" | ovh-sms \
  --from "MyCompany" \
  --to 0033612345678

Multiple recipients
bash

echo "Meeting tomorrow at 10am" | ovh-sms \
  --account sms-xx11111-1 \
  --login myuser \
  --password mypass \
  --from "MyCompany" \
  --to 0033612345678,0033612987654

Short sender with reply capability
bash

echo "Please reply to this message" | ovh-sms \
  --account sms-xx11111-1 \
  --login myuser \
  --password mypass \
  --sender-for-response \
  --to 0033612345678

# JSON output for scripting


echo "Status update" | ovh-sms \
  --account sms-xx11111-1 \
  --login myuser \
  --password mypass \
  --from "MyCompany" \
  --to 0033612345678 \
  --format json | jq '.creditLeft'

Commercial SMS (without STOP)
bash

echo "This is a non-commercial message" | ovh-sms \
  --account sms-xx11111-1 \
  --login myuser \
  --password mypass \
  --from "MyCompany" \
  --to 0033612345678 \
  --no-stop

Deferred sending
bash

echo "Reminder for tomorrow" | ovh-sms \
  --account sms-xx11111-1 \
  --login myuser \
  --password mypass \
  --from "MyCompany" \
  --to 0033612345678 \
  --deferred 100001012026

With custom tag and class
bash

echo "High priority alert" | ovh-sms \
  --account sms-xx11111-1 \
  --login myuser \
  --password mypass \
  --from "MyCompany" \
  --to 0033612345678 \
  --tag "alert-2026" \
  --class 1

Reading message from a file
bash

cat newsletter.txt | ovh-sms \
  --account sms-xx11111-1 \
  --login myuser \
  --password mypass \
  --from "MyCompany" \
  --to 0033612345678

Response Formats
Text format (default)

Success:
text

✅ Success!
   Remaining credits: 1987
   SMS ID: 10867690

Error:
text

❌ Failed
   Reason: Missing message

# JSON format

Success:

{"status":100,"creditLeft":"1987","smsIds":["10867690"]}

Error:

{"status":201,"message":"Missing message"}

# XML format

Success:

<?xml version="1.0" encoding="UTF-8" ?>
<response>
  <status>100</status>
  <creditLeft>1987</creditLeft>
  <smsIds>
    <smsId>10867690</smsId>
  </smsIds>
</response>

Error:

<?xml version="1.0" encoding="UTF-8" ?>
<response>
  <status>201</status>
  <message>Missing message</message>
</response>

API Error Codes
Code	Description
100-101	Success
201	Missing parameter
202	Invalid parameter
401	IP address not allowed

# Building from Source
# Prerequisites

    Rust and Cargo (install from rustup.rs)

# Build steps

# Clone the repository
git clone https://github.com/philtems/ovh-sms.git
cd ovh-sms

# Build in release mode
cargo build --release

# The binary will be at target/release/ovh-sms

Cross-compilation for other platforms
bash

# For Linux (x86_64)
cargo build --release --target x86_64-unknown-linux-gnu

# For Windows
cargo build --release --target x86_64-pc-windows-gnu


Platforms

    Linux

    BSD (FreeBSD, OpenBSD, NetBSD)

    macOS

    Windows
