//! Turns the text typed into the editor's content field into content bytes.
//!
//! The parsers here are the inverse of the editable representation produced by
//! `Token::to_string_pretty` (content element 2), so opening a field and saving it
//! unchanged keeps its bytes. A value starting with "0x" writes raw bytes.
//!
//! Encoding is lenient: anything that can be turned into bytes is used. Values that are
//! not valid DER for the type are still written and reported as warnings. Errors are
//! reserved for input that has no byte representation at all (e.g. "abc" for an INTEGER).

use chrono::{Datelike, NaiveDate, NaiveDateTime, NaiveTime, Utc};
use regex::Regex;

/// Universal types whose tag number is >= 31 (DATE, TIME-OF-DAY, DATE-TIME, DURATION).
/// They need a two byte identifier (0x1F, number); the frontend refers to them by number.
pub const HIGH_TAG_TYPES: std::ops::RangeInclusive<u8> = 31..=34;

/// Content bytes plus warnings about the value. Warnings never block an edit.
#[derive(Debug, Default, PartialEq)]
pub struct Encoded {
    pub bytes: Vec<u8>,
    pub warnings: Vec<String>,
}

impl Encoded {
    fn new(bytes: Vec<u8>) -> Self {
        Encoded { bytes, warnings: vec![] }
    }

    fn warn(mut self, warning: impl Into<String>) -> Self {
        self.warnings.push(warning.into());
        self
    }
}

/// Types whose content is parsed from a specific notation. For all other types the text is
/// written literally, so text that only looks like "0x..." is kept as text.
fn is_structured(typ: u8) -> bool {
    matches!(typ, 0x01 | 0x02 | 0x0A | 0x03 | 0x23 | 0x04 | 0x24 | 0x05 | 0x06 | 0x26 | 0x09 | 0x0D | 0x0E | 0x17 | 0x18)
}

/// Encodes `value` as content for a node whose identifier byte is `typ`.
pub fn encode_content(typ: u8, value: &str) -> Result<Encoded, String> {
    let mut encoded = parse_content(typ, value)?;
    encoded.warnings.extend(der_warnings(typ, &encoded.bytes));
    Ok(encoded)
}

/// Encodes content for DATE (31), TIME-OF-DAY (32), DATE-TIME (33) and DURATION (34).
pub fn encode_high_tag_content(number: u8, value: &str) -> Result<Encoded, String> {
    let t = value.trim();
    if let Some(raw) = t.strip_prefix("0x").and_then(parse_raw_hex) {
        return Ok(with_high_tag_warnings(number, raw));
    }
    // Normalize the readable notation; anything that does not parse is stored as typed
    let normalized = match number {
        31 => NaiveDate::parse_from_str(t, "%Y-%m-%d").ok().map(|d| d.format("%Y%m%d").to_string()),
        32 => NaiveTime::parse_from_str(t, "%H:%M:%S").ok().map(|d| d.format("%H%M%S").to_string()),
        33 => ["%Y-%m-%dT%H:%M:%S", "%Y-%m-%d %H:%M:%S"].iter()
            .find_map(|f| NaiveDateTime::parse_from_str(t, f).ok())
            .map(|d| d.format("%Y%m%dT%H%M%S").to_string()),
        // DURATION content is the ISO 8601 duration without the leading "P" (as shown in the editor)
        34 => Some(t.strip_prefix('P').unwrap_or(t).to_string()),
        _ => return Err(format!("Unsupported tag number {}", number)),
    };
    let bytes = normalized.unwrap_or_else(|| t.to_string()).into_bytes();
    Ok(with_high_tag_warnings(number, Encoded::new(bytes)))
}

fn with_high_tag_warnings(number: u8, mut encoded: Encoded) -> Encoded {
    let text = std::str::from_utf8(&encoded.bytes).unwrap_or("");
    let (valid, expected) = match number {
        31 => (NaiveDate::parse_from_str(text, "%Y%m%d").is_ok(), "a date like 2020-12-24"),
        32 => (NaiveTime::parse_from_str(text, "%H%M%S").is_ok(), "a time like 11:35:33"),
        33 => (NaiveDateTime::parse_from_str(text, "%Y%m%dT%H%M%S").is_ok(), "a date and time like 2025-02-13T08:30:00"),
        _ => {
            let re = Regex::new(r"^(?:\d+Y)?(?:\d+M)?(?:\d+W)?(?:\d+D)?(?:T(?:\d+H)?(?:\d+M)?(?:\d+(?:[.,]\d+)?S)?)?$").unwrap();
            (re.is_match(text) && !text.is_empty() && !text.ends_with('T'), "an ISO 8601 duration like P1Y2M3DT4H5M6S")
        }
    };
    if !valid {
        let name = match number { 31 => "DATE", 32 => "TIME-OF-DAY", 33 => "DATE-TIME", _ => "DURATION" };
        encoded.warnings.push(format!("Not a valid {} (expected {}); stored as typed", name, expected));
    }
    encoded
}

/// Raw content from "0x..." input. None if the text is not hex (then it is parsed normally).
fn parse_raw_hex(hex_part: &str) -> Option<Encoded> {
    let mut cleaned: String = hex_part.chars().filter(|c| !c.is_whitespace()).collect();
    if !cleaned.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let mut warnings = vec![];
    if cleaned.len() % 2 != 0 {
        cleaned.insert(0, '0');
        warnings.push("Odd number of hex digits; a leading 0 was added".to_string());
    }
    Some(Encoded { bytes: hex::decode(cleaned).ok()?, warnings })
}

fn parse_content(typ: u8, value: &str) -> Result<Encoded, String> {
    if value.is_empty() {
        // An empty BIT STRING still carries its unused-bits byte
        return Ok(Encoded::new(if typ == 0x03 { vec![0] } else { vec![] }));
    }

    // OCTET STRING handles its own hex notation
    if !matches!(typ, 0x04 | 0x24) {
        let candidate = if is_structured(typ) { value.trim() } else { value };
        if let Some(raw) = candidate.strip_prefix("0x").and_then(parse_raw_hex) {
            // For text types, "0x" with an odd digit count is more likely text than hex
            if is_structured(typ) || raw.warnings.is_empty() {
                return Ok(raw);
            }
        }
    }

    let trimmed = value.trim();
    let literal = || Encoded::new(value.as_bytes().to_vec());
    Ok(match typ {
        0x01 => match trimmed.to_lowercase().as_str() {
            "true" => Encoded::new(vec![0xFF]),
            "false" => Encoded::new(vec![0x00]),
            other => Encoded::new(vec![other.parse::<u8>()
                .map_err(|_| "Invalid BOOLEAN: use true, false, a number 0 - 255 or 0x.. hex".to_string())?]),
        },
        0x02 | 0x0A => Encoded::new(decimal_to_der_int(trimmed)?),
        0x03 | 0x23 => Encoded::new(encode_bit_string(trimmed)?),
        0x04 | 0x24 => match parse_hex_notation(trimmed) {
            Some(bytes) => Encoded::new(bytes),
            None => literal().warn("Not a hex value; stored as UTF-8 text"),
        },
        0x05 if trimmed.eq_ignore_ascii_case("null") => Encoded::new(vec![]),
        0x06 | 0x26 => encode_oid(trimmed)?,
        0x09 => Encoded::new(encode_real(trimmed)?),
        0x0D => Encoded::new(encode_relative_oid(trimmed)?),
        0x0E => {
            // Accept RFC 3339 (with offset) as well as the format shown in the interface
            let parsed = chrono::DateTime::parse_from_rfc3339(trimmed)
                .map(|dt| dt.with_timezone(&Utc).naive_utc())
                .ok()
                .or_else(|| parse_display_datetime(trimmed, false));
            match parsed {
                Some(dt) => Encoded::new(dt.format("%Y%m%d%H%M%SZ").to_string().into_bytes()),
                None => literal().warn("Not a recognized date and time; stored as typed"),
            }
        }
        0x17 => {
            // UTCTime: YYMMDDHHMMSSZ. Text already in UTCTime syntax is used as typed.
            if Regex::new(r"^\d{10}(\d{2})?(Z|[+-]\d{4})$").unwrap().is_match(trimmed) {
                Encoded::new(trimmed.as_bytes().to_vec())
            } else if let Some(dt) = parse_display_datetime(trimmed, true) {
                let encoded = Encoded::new(dt.format("%y%m%d%H%M%SZ").to_string().into_bytes());
                if (1950..=2049).contains(&dt.year()) {
                    encoded
                } else {
                    let read_back = if dt.year() % 100 >= 50 { 1900 } else { 2000 } + dt.year() % 100;
                    encoded.warn(format!(
                        "UTCTime only covers the years 1950-2049; {} will be read back as {}. Use GeneralizedTime instead.",
                        dt.year(), read_back
                    ))
                }
            } else {
                literal()
            }
        }
        0x18 => {
            // GeneralizedTime: YYYYMMDDHHMMSSZ. Text already in GeneralizedTime syntax is used as typed.
            if Regex::new(r"^\d{10}(\d{2}(\d{2}([.,]\d+)?)?)?(Z|[+-]\d{4})?$").unwrap().is_match(trimmed) {
                Encoded::new(trimmed.as_bytes().to_vec())
            } else if let Some(dt) = parse_display_datetime(trimmed, false) {
                Encoded::new(dt.format("%Y%m%d%H%M%SZ").to_string().into_bytes())
            } else {
                literal()
            }
        }
        0x1E => {
            // BMPString: UTF-16BE
            let encoded = Encoded::new(value.encode_utf16().flat_map(|u| u.to_be_bytes()).collect());
            if value.chars().any(|c| c as u32 > 0xFFFF) {
                encoded.warn("BMPString cannot hold characters outside the Basic Multilingual Plane; they were stored as UTF-16 surrogate pairs")
            } else {
                encoded
            }
        }
        0x1C => Encoded::new(value.chars().flat_map(|c| (c as u32).to_be_bytes()).collect()), // UniversalString: UTF-32BE
        0x10 | 0x30 | 0x11 | 0x31 => Encoded::new(vec![]), // SEQUENCE / SET content comes from the children
        _ => literal(),
    })
}

/// Checks content bytes against the DER rules of the type.
fn der_warnings(typ: u8, bytes: &[u8]) -> Vec<String> {
    let text = std::str::from_utf8(bytes);
    let charset = |name: &str, allowed: &dyn Fn(char) -> bool, rule: &str| -> Vec<String> {
        match text {
            Ok(t) if t.chars().all(allowed) => vec![],
            _ => vec![format!("{} only allows {}", name, rule)],
        }
    };
    match typ {
        0x01 => match bytes {
            [0x00] | [0xFF] => vec![],
            [_] => vec!["BOOLEAN TRUE must be encoded as 0xFF in DER".to_string()],
            _ => vec!["BOOLEAN content must be exactly one byte".to_string()],
        },
        0x02 | 0x0A => {
            let name = if typ == 0x02 { "INTEGER" } else { "ENUMERATED" };
            match bytes {
                [] => vec![format!("{} content must not be empty", name)],
                [0x00, b, ..] if b & 0x80 == 0 => vec![format!("{} is not minimally encoded (redundant leading 0x00)", name)],
                [0xFF, b, ..] if b & 0x80 != 0 => vec![format!("{} is not minimally encoded (redundant leading 0xFF)", name)],
                _ => vec![],
            }
        }
        0x03 => match bytes {
            [] => vec!["BIT STRING content needs at least the unused-bits byte".to_string()],
            [unused, ..] if *unused > 7 => vec![format!("BIT STRING unused-bits count must be 0 - 7, is {}", unused)],
            [unused] if *unused != 0 => vec!["An empty BIT STRING must have 0 unused bits".to_string()],
            [unused, .., last] if last & ((1u8 << unused) - 1) != 0 => vec!["The unused bits of a BIT STRING must be zero in DER".to_string()],
            _ => vec![],
        },
        0x05 if !bytes.is_empty() => vec!["NULL must have empty content".to_string()],
        0x06 | 0x0D => {
            let name = if typ == 0x06 { "OBJECT IDENTIFIER" } else { "RELATIVE-OID" };
            let mut w = vec![];
            if bytes.is_empty() {
                w.push(format!("{} must not be empty", name));
            }
            if bytes.last().map_or(false, |b| b & 0x80 != 0) {
                w.push(format!("{} ends in a truncated subidentifier", name));
            }
            let starts_subid = std::iter::once(true).chain(bytes.iter().map(|b| b & 0x80 == 0));
            if starts_subid.zip(bytes).any(|(start, b)| start && *b == 0x80) {
                w.push(format!("{} has a subidentifier with a redundant leading 0x80 byte", name));
            }
            w
        }
        0x17 => {
            let ok = text.map_or(false, |t| {
                Regex::new(r"^\d{12}Z$").unwrap().is_match(t) && NaiveDateTime::parse_from_str(t, "%y%m%d%H%M%SZ").is_ok()
            });
            if ok { vec![] } else { vec!["Not a valid DER UTCTime (YYMMDDHHMMSSZ, e.g. 2025-01-30 11:21:43); stored as typed".to_string()] }
        }
        0x18 => {
            let ok = text.map_or(false, |t| {
                Regex::new(r"^\d{14}(\.\d*[1-9])?Z$").unwrap().is_match(t)
                    && NaiveDateTime::parse_from_str(&t[..14], "%Y%m%d%H%M%S").is_ok()
            });
            if ok { vec![] } else { vec!["Not a valid DER GeneralizedTime (YYYYMMDDHHMMSSZ, e.g. 2025-01-30 11:21:43); stored as typed".to_string()] }
        }
        0x0C if text.is_err() => vec!["UTF8String content is not valid UTF-8".to_string()],
        0x12 => charset("NumericString", &|c| c.is_ascii_digit() || c == ' ', "digits and spaces"),
        0x13 => charset("PrintableString", &|c| c.is_ascii_alphanumeric() || " '()+,-./:=?".contains(c), "A-Z, a-z, 0-9, space and '()+,-./:=?"),
        0x16 => charset("IA5String", &|c| c.is_ascii(), "ASCII characters"),
        0x1A => charset("VisibleString", &|c| (' '..='~').contains(&c), "printable ASCII characters"),
        0x1E if bytes.len() % 2 != 0 => vec!["BMPString content must have an even number of bytes".to_string()],
        0x1C if bytes.len() % 4 != 0 => vec!["UniversalString content must be a multiple of 4 bytes".to_string()],
        _ => vec![],
    }
}

/// Parses a decimal integer of any size into minimal two's complement big-endian bytes.
pub fn decimal_to_der_int(value: &str) -> Result<Vec<u8>, String> {
    let (negative, digits) = match value.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, value.strip_prefix('+').unwrap_or(value)),
    };
    let digits: String = digits.chars().filter(|c| *c != '_' && !c.is_whitespace()).collect();
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err("Invalid integer (use a whole number, or 0x.. for raw bytes)".to_string());
    }

    // Magnitude as big-endian bytes (multiply by 10 and add each digit)
    let mut magnitude: Vec<u8> = vec![];
    for d in digits.bytes() {
        let mut carry = (d - b'0') as u32;
        for b in magnitude.iter_mut().rev() {
            let v = *b as u32 * 10 + carry;
            *b = v as u8;
            carry = v >> 8;
        }
        while carry > 0 {
            magnitude.insert(0, carry as u8);
            carry >>= 8;
        }
    }
    while magnitude.first() == Some(&0) {
        magnitude.remove(0);
    }

    if magnitude.is_empty() {
        return Ok(vec![0]);
    }
    let mut out = vec![0];
    out.extend(magnitude);
    if negative {
        for b in out.iter_mut() { *b = !*b; }
        for b in out.iter_mut().rev() {
            let (v, overflow) = b.overflowing_add(1);
            *b = v;
            if !overflow { break; }
        }
    }
    // Drop redundant sign bytes
    while out.len() > 1 && ((out[0] == 0x00 && out[1] & 0x80 == 0) || (out[0] == 0xFF && out[1] & 0x80 != 0)) {
        out.remove(0);
    }
    Ok(out)
}

/// Accepts bits ("101", '101'B, 101B) or an IP prefix (10.0.0.0/8, 2001:db8::/32).
fn encode_bit_string(value: &str) -> Result<Vec<u8>, String> {
    if value.contains('.') || value.contains(':') {
        return cure_asn1::rpki::rpki_utils::parse_ip_from_string(value);
    }
    let body = value.strip_suffix('B').or_else(|| value.strip_suffix('b')).unwrap_or(value).trim_matches('\'');
    let bits: Vec<u8> = body.chars().filter(|c| !c.is_whitespace()).map(|c| match c {
        '0' => Ok(0u8),
        '1' => Ok(1u8),
        _ => Err("Invalid bit string (use 0 and 1, an IP prefix, or 0x.. for raw bytes)".to_string()),
    }).collect::<Result<_, _>>()?;

    let unused = (8 - bits.len() % 8) % 8;
    let mut out = vec![unused as u8];
    for chunk in bits.chunks(8) {
        let byte = chunk.iter().fold(0u8, |acc, b| (acc << 1) | b);
        out.push(byte << (8 - chunk.len()));
    }
    Ok(out)
}

/// Accepts "0xA0F1", "A0F1", 'A0F1'H, A0F1H, and separators like "a0:f1" or "a0 f1".
fn parse_hex_notation(value: &str) -> Option<Vec<u8>> {
    let body = value.strip_prefix("0x").unwrap_or(value);
    let body = body.strip_suffix('H').or_else(|| body.strip_suffix('h')).unwrap_or(body).trim_matches('\'');
    let mut cleaned: String = body.chars().filter(|c| !c.is_whitespace() && *c != ':').collect();
    if cleaned.is_empty() || !cleaned.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    if cleaned.len() % 2 != 0 {
        cleaned.insert(0, '0');
    }
    hex::decode(cleaned).ok()
}

fn parse_arcs(value: &str, what: &str) -> Result<Vec<u128>, String> {
    value.split('.')
        .map(|a| a.trim().parse::<u128>())
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| format!("Invalid {}: use dot separated numbers (E.g. 1.2.840.113549)", what))
}

fn encode_base128(mut value: u128, out: &mut Vec<u8>) {
    let mut stack = vec![(value & 0x7F) as u8];
    value >>= 7;
    while value > 0 {
        stack.push((value & 0x7F) as u8 | 0x80);
        value >>= 7;
    }
    out.extend(stack.iter().rev());
}

pub fn encode_oid(value: &str) -> Result<Encoded, String> {
    let arcs = parse_arcs(value, "OID")?;
    let mut out = vec![];
    if arcs.len() == 1 {
        encode_base128(arcs[0], &mut out);
        let shown = cure_asn1::tree_parser::decode_oid_to_string(&out);
        return Ok(Encoded::new(out).warn(format!("An OID needs at least two arcs; it will be read back as {}", shown)));
    }
    let first = arcs[0].checked_mul(40).and_then(|v| v.checked_add(arcs[1])).ok_or("Invalid OID: arc too large")?;
    encode_base128(first, &mut out);
    for arc in &arcs[2..] {
        encode_base128(*arc, &mut out);
    }
    let encoded = Encoded::new(out);
    if arcs[0] > 2 || (arcs[0] < 2 && arcs[1] >= 40) {
        let shown = cure_asn1::tree_parser::decode_oid_to_string(&encoded.bytes);
        let rule = if arcs[0] > 2 { "The first arc must be 0, 1 or 2" } else { "The second arc must be below 40 when the first is 0 or 1" };
        return Ok(encoded.warn(format!("{}; this OID will be read back as {}", rule, shown)));
    }
    Ok(encoded)
}

fn encode_relative_oid(value: &str) -> Result<Vec<u8>, String> {
    let mut out = vec![];
    for arc in parse_arcs(value, "RELATIVE-OID")? {
        encode_base128(arc, &mut out);
    }
    Ok(out)
}

/// DER encoding of REAL (X.690 8.5, 11.3): base 2, odd mantissa, minimal exponent.
pub fn encode_real(value: &str) -> Result<Vec<u8>, String> {
    let normalized = match value.to_uppercase().as_str() {
        "PLUS-INFINITY" => "inf".to_string(),
        "MINUS-INFINITY" => "-inf".to_string(),
        _ => value.replace(',', "."),
    };
    let v = normalized.parse::<f64>().map_err(|_| "Invalid REAL value (E.g. 3.1415, -2e10, inf, nan)".to_string())?;
    if v.is_nan() {
        return Ok(vec![0x42]);
    }
    if v.is_infinite() {
        return Ok(vec![if v > 0.0 { 0x40 } else { 0x41 }]);
    }
    if v == 0.0 {
        return Ok(if v.is_sign_negative() { vec![0x43] } else { vec![] });
    }

    let bits = v.to_bits();
    let negative = bits >> 63 == 1;
    let exp_bits = ((bits >> 52) & 0x7FF) as i64;
    let fraction = bits & ((1u64 << 52) - 1);
    let (mut mantissa, mut exponent) = if exp_bits == 0 {
        (fraction, -1074i64)
    } else {
        (fraction | (1u64 << 52), exp_bits - 1075)
    };
    while mantissa & 1 == 0 {
        mantissa >>= 1;
        exponent += 1;
    }

    let mut exp_bytes = exponent.to_be_bytes().to_vec();
    while exp_bytes.len() > 1
        && ((exp_bytes[0] == 0x00 && exp_bytes[1] & 0x80 == 0) || (exp_bytes[0] == 0xFF && exp_bytes[1] & 0x80 != 0))
    {
        exp_bytes.remove(0);
    }
    let mut mantissa_bytes = mantissa.to_be_bytes().to_vec();
    while mantissa_bytes.len() > 1 && mantissa_bytes[0] == 0 {
        mantissa_bytes.remove(0);
    }

    let mut first = 0x80u8;
    if negative {
        first |= 0x40;
    }
    let mut out = vec![];
    match exp_bytes.len() {
        1..=3 => out.push(first | (exp_bytes.len() - 1) as u8),
        n => {
            out.push(first | 0x03);
            out.push(n as u8);
        }
    }
    out.extend(exp_bytes);
    out.extend(mantissa_bytes);
    Ok(out)
}

/// Parses a date as entered in or shown by the interface, interpreted as UTC unless an
/// offset is given. Accepted:
///   "2025-01-30 11:21:43" (optionally with "T", without seconds, or with " UTC" / "Z")
///   compact "250130112143" (UTCTime, `two_digit_year`) or "20250130112143"
///   a trailing offset such as "+01:00" or "-0500"
pub fn parse_display_datetime(value: &str, two_digit_year: bool) -> Option<NaiveDateTime> {
    let mut t = value.trim();
    t = t.strip_suffix("UTC").or_else(|| t.strip_suffix('Z')).unwrap_or(t).trim();

    // Trailing UTC offset: +HH:MM or +HHMM
    let mut offset_minutes: i64 = 0;
    let offset_re = Regex::new(r"([+-])(\d{2}):?(\d{2})$").unwrap();
    if let Some(caps) = offset_re.captures(t) {
        let date_part = &t[..caps.get(0).unwrap().start()];
        // Only treat it as an offset if what is left still contains a time ("2025-01-30" must stay a date)
        if date_part.len() >= 10 {
            let sign = if &caps[1] == "-" { -1 } else { 1 };
            offset_minutes = sign * (caps[2].parse::<i64>().unwrap() * 60 + caps[3].parse::<i64>().unwrap());
            t = date_part.trim();
        }
    }

    let parsed = if !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit()) {
        parse_compact_datetime(t, two_digit_year)
    } else {
        ["%Y-%m-%d %H:%M:%S", "%Y-%m-%dT%H:%M:%S", "%Y-%m-%d %H:%M", "%Y-%m-%dT%H:%M"].iter()
            .find_map(|f| NaiveDateTime::parse_from_str(t, f).ok())
    };
    parsed.map(|dt| dt - chrono::Duration::minutes(offset_minutes))
}

/// YYMMDDHHMM[SS] (two digit year, RFC 5280 window 1950-2049) or YYYYMMDDHHMM[SS].
fn parse_compact_datetime(t: &str, two_digit_year: bool) -> Option<NaiveDateTime> {
    let year_len = if two_digit_year { 2 } else { 4 };
    let rest = t.get(year_len..)?;
    if rest.len() != 8 && rest.len() != 10 {
        return None;
    }
    let mut year = t[..year_len].parse::<i32>().ok()?;
    if two_digit_year {
        year += if year >= 50 { 1900 } else { 2000 };
    }
    let num = |i: usize| rest.get(i..i + 2)?.parse::<u32>().ok();
    let seconds = if rest.len() == 10 { num(8)? } else { 0 };
    NaiveDate::from_ymd_opt(year, num(0)?, num(2)?)?.and_hms_opt(num(4)?, num(6)?, seconds)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn enc(typ: u8, v: &str) -> Vec<u8> {
        encode_content(typ, v).unwrap().bytes
    }

    /// Bytes and warnings
    fn full(typ: u8, v: &str) -> (Vec<u8>, Vec<String>) {
        let e = encode_content(typ, v).unwrap();
        (e.bytes, e.warnings)
    }

    fn assert_clean(typ: u8, v: &str, expected: &[u8]) {
        let (bytes, warnings) = full(typ, v);
        assert_eq!(bytes, expected, "{:#04x} {:?}", typ, v);
        assert!(warnings.is_empty(), "{:#04x} {:?} warned: {:?}", typ, v, warnings);
    }

    fn assert_warns(typ: u8, v: &str, expected: &[u8]) {
        let (bytes, warnings) = full(typ, v);
        assert_eq!(bytes, expected, "{:#04x} {:?}", typ, v);
        assert!(!warnings.is_empty(), "{:#04x} {:?} should warn", typ, v);
    }

    #[test]
    fn integers_are_signed_minimal_and_unbounded() {
        assert_clean(0x02, "0", &[0x00]);
        assert_clean(0x02, "127", &[0x7f]);
        assert_clean(0x02, "128", &[0x00, 0x80]);
        assert_clean(0x02, "200", &[0x00, 0xc8]);
        assert_clean(0x02, "-1", &[0xff]);
        assert_clean(0x02, "-128", &[0x80]);
        assert_clean(0x02, "-129", &[0xff, 0x7f]);
        assert_clean(0x02, "-256", &[0xff, 0x00]);
        assert_clean(0x02, "1_000", &[0x03, 0xe8]);
        assert_clean(0x02, "4294967295", &[0x00, 0xff, 0xff, 0xff, 0xff]);
        // 17 byte serial number
        assert_eq!(hex::encode(enc(0x02, "675339565116369047127618138688160395")), "008210cfb0d240e3594463e0bb63828b");
        assert_clean(0x0A, "1", &[0x01]);
        assert!(encode_content(0x02, "1.5").is_err());
        // Raw bytes are used, but flagged when not DER
        assert_warns(0x02, "0x0001", &[0x00, 0x01]);
        assert_warns(0x02, "", &[]);
    }

    #[test]
    fn bit_strings_keep_order_and_unused_bits() {
        assert_clean(0x03, "1111111100000000", &[0x00, 0xff, 0x00]);
        assert_clean(0x03, "10000000111", &[0x05, 0x80, 0xe0]);
        assert_clean(0x03, "1", &[0x07, 0x80]);
        assert_clean(0x03, "'101'B", &[0x05, 0xa0]);
        assert_clean(0x03, "100101B", &[0x02, 0x94]);
        assert_clean(0x03, "", &[0x00]);
        assert_clean(0x03, "10.0.1.0/24", &[0x00, 0x0a, 0x00, 0x01]);
        assert_clean(0x03, "10.0.0.0/9", &[0x07, 0x0a, 0x00]);
        assert_clean(0x03, "10.0.0.1", &[0x00, 0x0a, 0x00, 0x00, 0x01]);
        assert_clean(0x03, "2001:db8::/32", &[0x00, 0x20, 0x01, 0x0d, 0xb8]);
        assert_clean(0x03, "0x0006", &[0x00, 0x06]);
        assert_warns(0x03, "0x0907", &[0x09, 0x07]);
        assert_warns(0x03, "0x01ff", &[0x01, 0xff]);
        assert!(encode_content(0x03, "12").is_err());
    }

    #[test]
    fn oids_are_used_even_when_invalid() {
        assert_clean(0x06, "1.2.840.113549.1.1.11", &hex::decode("2a864886f70d01010b").unwrap());
        assert_clean(0x06, "2.999", &[0x88, 0x37]);
        assert_clean(0x06, "2.5", &[0x55]);
        assert_warns(0x06, "7.1.1", &[0x82, 0x19, 0x01]);
        let (bytes, warnings) = full(0x06, "0.1222.32423");
        assert_eq!(bytes, hex::decode("894681fd27").unwrap());
        assert!(warnings[0].contains("read back as 2.1142.32423"), "{:?}", warnings);
        assert_warns(0x06, "1", &[0x01]);
        assert_warns(0x06, "0x2a80", &[0x2a, 0x80]);
        assert!(encode_content(0x06, "1.2.abc").is_err());
        assert_clean(0x0D, "1.2.300", &[0x01, 0x02, 0x82, 0x2c]);
    }

    #[test]
    fn reals() {
        assert_clean(0x09, "1", &[0x80, 0x00, 0x01]);
        assert_clean(0x09, "0.5", &[0x80, 0xff, 0x01]);
        assert_clean(0x09, "-3", &[0xc0, 0x00, 0x03]);
        assert_clean(0x09, "0", &[]);
        assert_clean(0x09, "-0", &[0x43]);
        assert_clean(0x09, "inf", &[0x40]);
        assert_clean(0x09, "MINUS-INFINITY", &[0x41]);
        assert_clean(0x09, "0,5", &[0x80, 0xff, 0x01]);
        for v in ["3.1415", "-2e10", "1e-300", "123456.789"] {
            let shown = cure_asn1::tree_parser::decode_real(&enc(0x09, v)).unwrap();
            assert_eq!(shown.parse::<f64>().unwrap(), v.parse::<f64>().unwrap(), "{v}");
        }
    }

    #[test]
    fn hex_text_and_null() {
        assert_clean(0x04, "A0F1H", &[0xa0, 0xf1]);
        assert_clean(0x04, "'A0F1'H", &[0xa0, 0xf1]);
        assert_clean(0x04, "a0:f1", &[0xa0, 0xf1]);
        assert_clean(0x04, "0xabc", &[0x0a, 0xbc]);
        assert_warns(0x04, "hello", b"hello");
        assert_warns(0x04, "aäa", "aäa".as_bytes());
        assert_clean(0x16, "0xabc", b"0xabc");
        assert_clean(0x16, "0x41", b"A");
        assert_warns(0x16, "äh", "äh".as_bytes());
        assert_warns(0x13, "a@b", b"a@b");
        assert_clean(0x13, "Example CA", b"Example CA");
        assert_clean(0x1E, "Hi", &[0x00, 0x48, 0x00, 0x69]);
        assert_warns(0x1E, "😀", &[0xd8, 0x3d, 0xde, 0x00]);
        assert_clean(0x1C, "Hi", &[0, 0, 0, 0x48, 0, 0, 0, 0x69]);
        assert_clean(0x80, "0xdeadbeef", &[0xde, 0xad, 0xbe, 0xef]);
        assert_clean(0x05, "NULL", &[]);
        assert_warns(0x05, "abc", b"abc");
        assert_clean(0x01, "True", &[0xff]);
        assert_warns(0x01, "5", &[0x05]);
        assert_warns(0x02, "0xabc", &[0x0a, 0xbc]);
        assert!(encode_content(0x02, "0xzz").is_err());
        assert!(encode_content(0x01, "maybe").is_err());
    }

    #[test]
    fn dates() {
        assert_clean(0x17, "2025-01-30 11:21:43", b"250130112143Z");
        assert_clean(0x17, "2025-01-30 11:21:43 UTC", b"250130112143Z");
        assert_clean(0x17, "250130112143Z", b"250130112143Z");
        assert_clean(0x17, "1950-01-01 00:00:00", b"500101000000Z");
        assert_clean(0x17, "2025-01-30 12:21:43+01:00", b"250130112143Z");
        // Typed BER syntax is kept as typed, with a warning when it is not DER
        assert_warns(0x17, "8804152030Z", b"8804152030Z");
        assert_warns(0x17, "250130122143+0100", b"250130122143+0100");
        // Out of range years and unparseable text are still stored
        let (bytes, warnings) = full(0x17, "2050-01-01 00:00:00");
        assert_eq!(bytes, b"500101000000Z");
        assert!(warnings[0].contains("read back as 1950"), "{:?}", warnings);
        assert_warns(0x17, "30.01.2025", b"30.01.2025");
        assert_warns(0x17, "2025-02-30 00:00:00", b"2025-02-30 00:00:00");

        assert_clean(0x18, "2025-01-30 11:21:43 UTC", b"20250130112143Z");
        assert_clean(0x18, "19880415203000Z", b"19880415203000Z");
        assert_clean(0x18, "19880415203000.5Z", b"19880415203000.5Z");
        assert_clean(0x18, "2025-01-30 11:21", b"20250130112100Z");
        assert_warns(0x18, "19880415203000", b"19880415203000");

        assert_clean(0x0E, "2025-01-30 11:21:43 UTC", b"20250130112143Z");
        assert_clean(0x0E, "2025-01-30T13:21:43+02:00", b"20250130112143Z");
        assert_clean(0x0E, "2025-01-30T11:21:43", b"20250130112143Z");
        assert_warns(0x0E, "14:30", b"14:30");
    }

    #[test]
    fn high_tag_types() {
        let clean = |n: u8, v: &str, expected: &[u8]| {
            let e = encode_high_tag_content(n, v).unwrap();
            assert_eq!(e.bytes, expected, "{n} {v:?}");
            assert!(e.warnings.is_empty(), "{n} {v:?} warned {:?}", e.warnings);
        };
        clean(31, "2020-12-24", b"20201224");
        clean(32, "11:35:33", b"113533");
        clean(33, "2025-02-13T08:30:00", b"20250213T083000");
        clean(34, "P1Y2M3DT4H5M6S", b"1Y2M3DT4H5M6S");
        clean(34, "PT0S", b"T0S");
        for (n, v, expected) in [(34u8, "P", &b""[..]), (31, "2020-13-24", b"2020-13-24"), (32, "25:00", b"25:00")] {
            let e = encode_high_tag_content(n, v).unwrap();
            assert_eq!(e.bytes, expected);
            assert!(!e.warnings.is_empty(), "{n} {v:?} should warn");
        }
        // Identifier bytes 0x20-0x22 (constructed EOC/BOOLEAN/INTEGER) are not parsed as dates
        assert_eq!(enc(0x22, "P1D"), b"P1D");
    }
}
