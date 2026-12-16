//! `Content-Length` framing of JSON-RPC messages, the same as LSP, used on the
//! plugin's stdin and stdout.

use std::io::{self, BufRead, Write};

use serde_json::Value;

/// Largest message accepted, in bytes; Ruvi's `plugin_host.max_message_len`
/// default.
pub const MAX_MESSAGE_LEN: usize = 8 * 1024 * 1024;

const CONTENT_LENGTH: &str = "content-length:";

/// Reads one message. Answers `None` at end of input before a header starts.
pub fn read_message<R: BufRead>(reader: &mut R) -> io::Result<Option<Value>> {
    let mut length = None;
    let mut line = String::new();
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            return if length.is_none() {
                Ok(None)
            } else {
                Err(invalid("input ended inside a header"))
            };
        }
        let header = line.trim_end_matches(['\r', '\n']);
        if header.is_empty() {
            if length.is_some() {
                break;
            }
            continue;
        }
        if header.len() >= CONTENT_LENGTH.len()
            && header[..CONTENT_LENGTH.len()].eq_ignore_ascii_case(CONTENT_LENGTH)
        {
            let value = header[CONTENT_LENGTH.len()..].trim();
            length = Some(
                value
                    .parse::<usize>()
                    .map_err(|_| invalid("bad Content-Length"))?,
            );
        }
    }
    let length = length.unwrap_or_default();
    if length > MAX_MESSAGE_LEN {
        return Err(invalid("message larger than the limit"));
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body)?;
    serde_json::from_slice(&body)
        .map(Some)
        .map_err(io::Error::from)
}

/// Writes one message, header and body in one call.
pub fn write_message<W: Write>(writer: &mut W, message: &Value) -> io::Result<()> {
    let body = serde_json::to_vec(message)?;
    let mut frame = format!("Content-Length: {}\r\n\r\n", body.len()).into_bytes();
    frame.extend_from_slice(&body);
    writer.write_all(&frame)?;
    writer.flush()
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

#[cfg(test)]
#[path = "framing_tests.rs"]
mod tests;
