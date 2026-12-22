//! Content-Length framing of the base protocol.
use std::io::{self, BufRead, Read, Write};

/// The most bytes the header part of one message may take.
pub const HEADER_LIMIT: u64 = 8 * 1024;
/// The most bytes the body of one message may take.
pub const BODY_LIMIT: usize = 16 * 1024 * 1024;

/// Read the body of the next message, or `None` at the end of the input
/// before a message starts. Headers are ASCII lines ended by carriage return
/// and line feed. Exactly one Content-Length header, in decimal digits, is
/// required, and other headers are ignored. Anything else is `InvalidData`,
/// and so is a header part over [`HEADER_LIMIT`] or a body over
/// [`BODY_LIMIT`]. The end of the input inside a message is
/// `UnexpectedEof`.
pub fn read(input: &mut impl BufRead) -> io::Result<Option<Vec<u8>>> {
    let mut headers = input.by_ref().take(HEADER_LIMIT);
    let mut length = None;
    loop {
        let mut line = Vec::new();
        if headers.read_until(b'\n', &mut line)? == 0 {
            if headers.limit() == HEADER_LIMIT {
                return Ok(None);
            }
            return Err(io::ErrorKind::InvalidData.into());
        }
        if line == b"\r\n" {
            break;
        }
        let line = line
            .strip_suffix(b"\r\n")
            .ok_or(io::ErrorKind::InvalidData)?;
        let line = std::str::from_utf8(line).map_err(|_| io::ErrorKind::InvalidData)?;
        if !line.is_ascii() || line.contains('\r') {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let (key, value) = line.split_once(':').ok_or(io::ErrorKind::InvalidData)?;
        if key.eq_ignore_ascii_case("Content-Length") {
            let value = value.trim_matches([' ', '\t']);
            if length.is_some() || value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
                return Err(io::ErrorKind::InvalidData.into());
            }
            length = value.parse::<usize>().ok().filter(|&n| n <= BODY_LIMIT);
            if length.is_none() {
                return Err(io::ErrorKind::InvalidData.into());
            }
        }
    }
    let length = length.ok_or(io::ErrorKind::InvalidData)?;
    let mut bytes = Vec::new();
    input.take(length as u64).read_to_end(&mut bytes)?;
    if bytes.len() < length {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    Ok(Some(bytes))
}

/// Write one message with its Content-Length header and flush it.
pub fn write(out: &mut dyn Write, body: &[u8]) -> io::Result<()> {
    write!(out, "Content-Length: {}\r\n\r\n", body.len())?;
    out.write_all(body)?;
    out.flush()
}

#[cfg(test)]
mod tests {
    use super::read;
    use std::io;

    #[test]
    fn framing_limits_and_errors() {
        for data in [
            "Content-Length: +2\r\n\r\n{}",
            "Content-Length: 2\n\r\n{}",
            "Content-Length: 2\r\nContent-Length: 2\r\n\r\n{}",
            "Content-Length: 16777217\r\n\r\n",
            "Content-Length: \r\n\r\n",
            "Content-Type: x\r\n\r\n{}",
        ] {
            assert_eq!(
                read(&mut data.as_bytes()).unwrap_err().kind(),
                io::ErrorKind::InvalidData,
                "{data:?}"
            );
        }
        assert_eq!(
            read(&mut "Content-Length: 9\r\n\r\n{}".as_bytes())
                .unwrap_err()
                .kind(),
            io::ErrorKind::UnexpectedEof
        );
        let long = format!("X: {}\r\n", "y".repeat(9000));
        assert_eq!(
            read(&mut long.as_bytes()).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        assert_eq!(read(&mut "".as_bytes()).unwrap(), None);
        let two = "Content-Length: 2\r\n\r\n{}content-length:1\r\n\r\n7";
        let mut input = two.as_bytes();
        assert_eq!(read(&mut input).unwrap().unwrap(), b"{}");
        assert_eq!(read(&mut input).unwrap().unwrap(), b"7");
        assert_eq!(read(&mut input).unwrap(), None);
    }
}
