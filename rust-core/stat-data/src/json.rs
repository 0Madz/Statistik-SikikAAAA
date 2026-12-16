use std::collections::BTreeMap;
use std::fmt;
use std::fmt::Write as FmtWrite;

#[derive(Clone, Debug, PartialEq)]
pub enum JsonValue {
    Null,
    Bool(bool),
    Integer(i64),
    Unsigned(u64),
    Number(f64),
    String(String),
    Array(Vec<JsonValue>),
    Object(BTreeMap<String, JsonValue>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JsonError {
    pub position: usize,
    pub message: String,
}

impl fmt::Display for JsonError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} at byte {}", self.message, self.position)
    }
}

impl std::error::Error for JsonError {}

impl JsonValue {
    pub fn object() -> Self {
        Self::Object(BTreeMap::new())
    }

    pub fn array() -> Self {
        Self::Array(Vec::new())
    }

    pub fn get(&self, key: &str) -> Option<&JsonValue> {
        match self {
            Self::Object(fields) => fields.get(key),
            _ => None,
        }
    }

    pub fn insert(&mut self, key: impl Into<String>, value: JsonValue) {
        if let Self::Object(fields) = self {
            fields.insert(key.into(), value);
        }
    }

    pub fn push(&mut self, value: JsonValue) {
        if let Self::Array(values) = self {
            values.push(value);
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(value) => Some(value),
            _ => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Self::Integer(value) => Some(*value as f64),
            Self::Unsigned(value) => Some(*value as f64),
            Self::Number(value) if value.is_finite() => Some(*value),
            _ => None,
        }
    }

    pub fn as_u64(&self) -> Option<u64> {
        match self {
            Self::Unsigned(value) => Some(*value),
            Self::Integer(value) => u64::try_from(*value).ok(),
            Self::Number(value)
                if value.is_finite() && (0.0..u64::MAX as f64).contains(value) && value.fract() == 0.0 =>
            {
                Some(*value as u64)
            }
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Self::Integer(value) => Some(*value),
            Self::Unsigned(value) => i64::try_from(*value).ok(),
            Self::Number(value)
                if value.is_finite()
                    && (i64::MIN as f64..i64::MAX as f64).contains(value)
                    && value.fract() == 0.0 =>
            {
                Some(*value as i64)
            }
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(value) => Some(*value),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[JsonValue]> {
        match self {
            Self::Array(values) => Some(values),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&BTreeMap<String, JsonValue>> {
        match self {
            Self::Object(fields) => Some(fields),
            _ => None,
        }
    }

    pub fn to_json(&self) -> String {
        let mut output = String::new();
        self.write_json(&mut output);
        output
    }

    fn write_json(&self, output: &mut String) {
        match self {
            Self::Null => output.push_str("null"),
            Self::Bool(value) => output.push_str(if *value { "true" } else { "false" }),
            Self::Integer(value) => {
                let _ = write!(output, "{value}");
            }
            Self::Unsigned(value) => {
                let _ = write!(output, "{value}");
            }
            Self::Number(value) if value.is_finite() => {
                let _ = write!(output, "{value}");
            }
            Self::Number(_) => output.push_str("null"),
            Self::String(value) => write_string(value, output),
            Self::Array(values) => {
                output.push('[');
                for (index, value) in values.iter().enumerate() {
                    if index > 0 {
                        output.push(',');
                    }
                    value.write_json(output);
                }
                output.push(']');
            }
            Self::Object(fields) => {
                output.push('{');
                for (index, (key, value)) in fields.iter().enumerate() {
                    if index > 0 {
                        output.push(',');
                    }
                    write_string(key, output);
                    output.push(':');
                    value.write_json(output);
                }
                output.push('}');
            }
        }
    }
}

impl From<&str> for JsonValue {
    fn from(value: &str) -> Self {
        Self::String(value.to_owned())
    }
}

impl From<String> for JsonValue {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<bool> for JsonValue {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

impl From<f64> for JsonValue {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

impl From<usize> for JsonValue {
    fn from(value: usize) -> Self {
        Self::Unsigned(value as u64)
    }
}

impl From<u64> for JsonValue {
    fn from(value: u64) -> Self {
        Self::Unsigned(value)
    }
}

impl From<i64> for JsonValue {
    fn from(value: i64) -> Self {
        Self::Integer(value)
    }
}

pub fn parse_json(source: &str) -> Result<JsonValue, JsonError> {
    let mut parser = Parser { source, position: 0 };
    let value = parser.parse_value(0)?;
    parser.skip_whitespace();
    if parser.position != source.len() {
        return Err(parser.error("unexpected characters after JSON value"));
    }
    Ok(value)
}

fn write_string(value: &str, output: &mut String) {
    output.push('"');
    for character in value.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\u{08}' => output.push_str("\\b"),
            '\u{0c}' => output.push_str("\\f"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            character if character <= '\u{1f}' => {
                let _ = write!(output, "\\u{:04x}", character as u32);
            }
            character => output.push(character),
        }
    }
    output.push('"');
}

struct Parser<'a> {
    source: &'a str,
    position: usize,
}

impl Parser<'_> {
    fn error(&self, message: &str) -> JsonError {
        JsonError {
            position: self.position,
            message: message.to_owned(),
        }
    }

    fn skip_whitespace(&mut self) {
        while let Some(character) = self.source[self.position..].chars().next() {
            if !matches!(character, ' ' | '\n' | '\r' | '\t') {
                break;
            }
            self.position += character.len_utf8();
        }
    }

    fn parse_value(&mut self, depth: usize) -> Result<JsonValue, JsonError> {
        if depth > 128 {
            return Err(self.error("JSON nesting exceeds the supported depth"));
        }
        self.skip_whitespace();
        match self.source.as_bytes().get(self.position).copied() {
            Some(b'n') => self.parse_literal(b"null", JsonValue::Null),
            Some(b't') => self.parse_literal(b"true", JsonValue::Bool(true)),
            Some(b'f') => self.parse_literal(b"false", JsonValue::Bool(false)),
            Some(b'"') => self.parse_string().map(JsonValue::String),
            Some(b'[') => self.parse_array(depth + 1),
            Some(b'{') => self.parse_object(depth + 1),
            Some(b'-' | b'0'..=b'9') => self.parse_number(),
            Some(_) => Err(self.error("unexpected token")),
            None => Err(self.error("expected a JSON value")),
        }
    }

    fn parse_literal(&mut self, literal: &[u8], value: JsonValue) -> Result<JsonValue, JsonError> {
        let end = self.position + literal.len();
        if self.source.as_bytes().get(self.position..end) == Some(literal) {
            self.position = end;
            Ok(value)
        } else {
            Err(self.error("invalid JSON literal"))
        }
    }

    fn parse_string(&mut self) -> Result<String, JsonError> {
        self.position += 1; // opening quote
        let mut output = String::new();
        loop {
            let byte = self
                .source
                .as_bytes()
                .get(self.position)
                .copied()
                .ok_or_else(|| self.error("unterminated JSON string"))?;
            match byte {
                b'"' => {
                    self.position += 1;
                    return Ok(output);
                }
                b'\\' => {
                    self.position += 1;
                    let escape = self
                        .source
                        .as_bytes()
                        .get(self.position)
                        .copied()
                        .ok_or_else(|| self.error("unterminated JSON escape"))?;
                    self.position += 1;
                    match escape {
                        b'"' => output.push('"'),
                        b'\\' => output.push('\\'),
                        b'/' => output.push('/'),
                        b'b' => output.push('\u{08}'),
                        b'f' => output.push('\u{0c}'),
                        b'n' => output.push('\n'),
                        b'r' => output.push('\r'),
                        b't' => output.push('\t'),
                        b'u' => output.push(self.parse_unicode_escape()?),
                        _ => return Err(self.error("invalid JSON escape")),
                    }
                }
                0x00..=0x1f => return Err(self.error("unescaped control character in JSON string")),
                _ => {
                    let character = self.source[self.position..]
                        .chars()
                        .next()
                        .ok_or_else(|| self.error("invalid UTF-8 in JSON string"))?;
                    output.push(character);
                    self.position += character.len_utf8();
                }
            }
        }
    }

    fn parse_unicode_escape(&mut self) -> Result<char, JsonError> {
        let first = self.parse_hex_quad()?;
        let code_point = match first {
            0xd800..=0xdbff => {
                let remaining = self.source.as_bytes().get(self.position..self.position + 2);
                if remaining != Some(b"\\u") {
                    return Err(self.error("high surrogate is missing a low surrogate"));
                }
                self.position += 2;
                let second = self.parse_hex_quad()?;
                if !(0xdc00..=0xdfff).contains(&second) {
                    return Err(self.error("invalid low surrogate"));
                }
                0x10000 + (((first as u32 - 0xd800) << 10) | (second as u32 - 0xdc00))
            }
            0xdc00..=0xdfff => return Err(self.error("unpaired low surrogate")),
            _ => first as u32,
        };
        char::from_u32(code_point).ok_or_else(|| self.error("invalid Unicode code point"))
    }

    fn parse_hex_quad(&mut self) -> Result<u16, JsonError> {
        let end = self.position + 4;
        let digits = self
            .source
            .as_bytes()
            .get(self.position..end)
            .ok_or_else(|| self.error("short Unicode escape"))?;
        let mut value = 0_u16;
        for digit in digits {
            let nibble = match *digit {
                b'0'..=b'9' => *digit - b'0',
                b'a'..=b'f' => *digit - b'a' + 10,
                b'A'..=b'F' => *digit - b'A' + 10,
                _ => return Err(self.error("invalid hexadecimal digit in Unicode escape")),
            };
            value = (value << 4) | nibble as u16;
        }
        self.position = end;
        Ok(value)
    }

    fn parse_array(&mut self, depth: usize) -> Result<JsonValue, JsonError> {
        self.position += 1; // [
        self.skip_whitespace();
        if self.consume_byte(b']') {
            return Ok(JsonValue::Array(Vec::new()));
        }
        let mut values = Vec::new();
        loop {
            values.push(self.parse_value(depth)?);
            self.skip_whitespace();
            if self.consume_byte(b']') {
                return Ok(JsonValue::Array(values));
            }
            if !self.consume_byte(b',') {
                return Err(self.error("expected ',' or ']' in JSON array"));
            }
        }
    }

    fn parse_object(&mut self, depth: usize) -> Result<JsonValue, JsonError> {
        self.position += 1; // {
        self.skip_whitespace();
        if self.consume_byte(b'}') {
            return Ok(JsonValue::object());
        }
        let mut fields = BTreeMap::new();
        loop {
            self.skip_whitespace();
            if self.source.as_bytes().get(self.position) != Some(&b'"') {
                return Err(self.error("object keys must be strings"));
            }
            let key = self.parse_string()?;
            self.skip_whitespace();
            if !self.consume_byte(b':') {
                return Err(self.error("expected ':' after JSON object key"));
            }
            let value = self.parse_value(depth)?;
            fields.insert(key, value);
            self.skip_whitespace();
            if self.consume_byte(b'}') {
                return Ok(JsonValue::Object(fields));
            }
            if !self.consume_byte(b',') {
                return Err(self.error("expected ',' or '}' in JSON object"));
            }
        }
    }

    fn parse_number(&mut self) -> Result<JsonValue, JsonError> {
        let start = self.position;
        self.consume_byte(b'-');
        match self.source.as_bytes().get(self.position) {
            Some(b'0') => {
                self.position += 1;
                if matches!(self.source.as_bytes().get(self.position), Some(b'0'..=b'9')) {
                    return Err(self.error("leading zero in JSON number"));
                }
            }
            Some(b'1'..=b'9') => {
                self.position += 1;
                while matches!(self.source.as_bytes().get(self.position), Some(b'0'..=b'9')) {
                    self.position += 1;
                }
            }
            _ => return Err(self.error("invalid JSON number")),
        }
        let mut has_fraction_or_exponent = false;
        if self.consume_byte(b'.') {
            has_fraction_or_exponent = true;
            let digits_start = self.position;
            while matches!(self.source.as_bytes().get(self.position), Some(b'0'..=b'9')) {
                self.position += 1;
            }
            if self.position == digits_start {
                return Err(self.error("fraction requires at least one digit"));
            }
        }
        if matches!(self.source.as_bytes().get(self.position), Some(b'e' | b'E')) {
            has_fraction_or_exponent = true;
            self.position += 1;
            if matches!(self.source.as_bytes().get(self.position), Some(b'+' | b'-')) {
                self.position += 1;
            }
            let digits_start = self.position;
            while matches!(self.source.as_bytes().get(self.position), Some(b'0'..=b'9')) {
                self.position += 1;
            }
            if self.position == digits_start {
                return Err(self.error("exponent requires at least one digit"));
            }
        }
        let token = &self.source[start..self.position];
        if !has_fraction_or_exponent {
            if let Ok(value) = token.parse::<i64>() {
                return Ok(JsonValue::Integer(value));
            }
            if let Ok(value) = token.parse::<u64>() {
                return Ok(JsonValue::Unsigned(value));
            }
        }
        let value = token
            .parse::<f64>()
            .map_err(|_| self.error("invalid JSON number"))?;
        if !value.is_finite() {
            return Err(self.error("JSON number is outside the finite f64 range"));
        }
        Ok(JsonValue::Number(value))
    }

    fn consume_byte(&mut self, expected: u8) -> bool {
        if self.source.as_bytes().get(self.position) == Some(&expected) {
            self.position += 1;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{parse_json, JsonValue};

    #[test]
    fn parses_and_serializes_nested_json_deterministically() {
        let input = "{\"text\":\"Aceh, \\\"StatForge\\\"\",\"n\":18446744073709551615,\"missing\":null,\"ok\":true}";
        let parsed = parse_json(input).expect("valid JSON");
        assert_eq!(parsed.get("text").and_then(JsonValue::as_str), Some("Aceh, \"StatForge\""));
        assert_eq!(parsed.get("n").and_then(JsonValue::as_u64), Some(u64::MAX));
        assert_eq!(parse_json(&parsed.to_json()).expect("round trip"), parsed);
    }

    #[test]
    fn decodes_surrogate_pairs_and_rejects_unpaired_surrogates() {
        let parsed = parse_json("\"\\ud83d\\ude80\"").expect("valid surrogate pair");
        assert_eq!(parsed.as_str(), Some("🚀"));
        assert!(parse_json("\"\\ud83d\"").is_err());
    }

    #[test]
    fn rejects_malformed_values_and_non_finite_numbers() {
        for input in ["01", "1.", "1e", "[1,]", "{\"a\" 1}", "1e999"] {
            assert!(parse_json(input).is_err(), "malformed JSON was accepted: {input}");
        }
        assert_eq!(JsonValue::Number(f64::NAN).to_json(), "null");
    }
}
