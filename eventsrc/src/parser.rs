use bytes::{Buf, Bytes, BytesMut};
use memchr::{memchr, memchr2};

const BOM: &[u8; 3] = b"\xEF\xBB\xBF";
const CR: u8 = b'\r';
const LF: u8 = b'\n';
const COLON: u8 = b':';
const SPACE: u8 = b' ';

const MIN_RESERVE_CAPACITY: usize = 256;
const MAX_RESERVE_CAPACITY: usize = 4096;

#[derive(Debug)]
pub(crate) enum RawLine<'a> {
    Empty,
    Comment,
    Field(RawField<'a>),
}

#[derive(Debug)]
pub(crate) struct RawField<'a> {
    buf: &'a mut BytesMut,
    line_end: usize,
    remainder_start: usize,
    name_len: usize,
    value_start: usize,
    consumed: bool,
}

impl RawField<'_> {
    #[inline]
    pub(crate) fn name(&self) -> &[u8] {
        &self.buf[..self.name_len]
    }

    #[inline]
    pub(crate) fn value(&self) -> &[u8] {
        &self.buf[self.value_start..self.line_end]
    }

    #[inline]
    pub(crate) fn into_value_bytes(mut self) -> Bytes {
        self.consumed = true;
        if self.value_start == self.line_end {
            self.buf.advance(self.remainder_start);
            return Bytes::new();
        }
        self.buf.advance(self.value_start);
        let value = self.buf.split_to(self.line_end - self.value_start).freeze();
        self.buf.advance(self.remainder_start - self.line_end);
        value
    }
}

impl Drop for RawField<'_> {
    #[inline]
    fn drop(&mut self) {
        if !self.consumed {
            self.buf.advance(self.remainder_start);
        }
    }
}

#[derive(Debug)]
pub(crate) struct Parser {
    buf: BytesMut,
    scan_pos: usize,
    next_reserve: usize,
    leading_bom_pending: bool,
    skip_next_lf: bool,
}

impl Default for Parser {
    fn default() -> Self {
        Self {
            buf: BytesMut::new(),
            scan_pos: 0,
            next_reserve: MIN_RESERVE_CAPACITY,
            leading_bom_pending: true,
            skip_next_lf: false,
        }
    }
}

impl Parser {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    #[inline]
    pub(crate) fn push(&mut self, chunk: &[u8]) {
        if chunk.is_empty() {
            return;
        }

        if self.buf.capacity() - self.buf.len() < chunk.len() {
            let target = self.next_reserve;
            self.next_reserve = (self.next_reserve * 4).min(MAX_RESERVE_CAPACITY);
            self.buf.reserve(chunk.len().max(target));
        }

        self.buf.extend_from_slice(chunk);

        if self.leading_bom_pending {
            self.resolve_leading_bom();
        }
    }

    #[inline]
    pub(crate) fn next(&mut self) -> Option<RawLine<'_>> {
        if self.leading_bom_pending {
            return None;
        }

        if self.skip_next_lf {
            if self.buf.is_empty() {
                return None;
            }

            if self.buf[0] == LF {
                self.buf.advance(1);
            }
            self.skip_next_lf = false;
        }

        let Some((line_end, remainder_start, skip_next_lf)) =
            find_line_boundary(self.buf.as_ref(), self.scan_pos)
        else {
            self.scan_pos = self.buf.len();
            return None;
        };

        self.scan_pos = 0;
        self.skip_next_lf = skip_next_lf;

        if line_end == 0 {
            self.buf.advance(remainder_start);
            return Some(RawLine::Empty);
        }

        if self.buf[0] == COLON {
            self.buf.advance(remainder_start);
            return Some(RawLine::Comment);
        }

        let line = &self.buf[..line_end];
        let (name_len, value_start) = match memchr(COLON, line) {
            Some(pos) => {
                let value_start = if line.get(pos + 1) == Some(&SPACE) { pos + 2 } else { pos + 1 };
                (pos, value_start)
            },
            None => (line_end, line_end),
        };

        Some(RawLine::Field(RawField {
            buf: &mut self.buf,
            line_end,
            remainder_start,
            name_len,
            value_start,
            consumed: false,
        }))
    }

    fn resolve_leading_bom(&mut self) {
        match starts_with_bom(self.buf.as_ref()) {
            Some(true) => {
                self.buf.advance(BOM.len());
                self.leading_bom_pending = false;
            },
            Some(false) => {
                self.leading_bom_pending = false;
            },
            None => {},
        }
    }
}

fn starts_with_bom(bytes: &[u8]) -> Option<bool> {
    match bytes.len() {
        0 => None,
        1 if bytes[0] == BOM[0] => None,
        2 if bytes[..2] == BOM[..2] => None,
        _ => Some(bytes.starts_with(BOM)),
    }
}

#[inline]
fn find_line_boundary(bytes: &[u8], start: usize) -> Option<(usize, usize, bool)> {
    let offset = memchr2(CR, LF, &bytes[start..])?;
    let line_end = start + offset;
    let (remainder_start, skip_next_lf) = match bytes[line_end] {
        LF => (line_end + 1, false),
        CR => match bytes.get(line_end + 1) {
            Some(&LF) => (line_end + 2, false),
            Some(_) => (line_end + 1, false),
            None => (line_end + 1, true),
        },
        _ => unreachable!(),
    };

    Some((line_end, remainder_start, skip_next_lf))
}

#[cfg(test)]
mod tests {
    use alloc::{vec, vec::Vec};

    use super::*;

    #[derive(Clone, Debug, PartialEq, Eq)]
    enum OwnedLine {
        Empty,
        Comment,
        Field { name: Vec<u8>, value: Vec<u8> },
    }

    impl OwnedLine {
        fn field(name: impl AsRef<[u8]>, value: impl AsRef<[u8]>) -> Self {
            Self::Field { name: name.as_ref().to_vec(), value: value.as_ref().to_vec() }
        }

        fn from_raw(line: RawLine<'_>) -> Self {
            match line {
                RawLine::Empty => Self::Empty,
                RawLine::Comment => Self::Comment,
                RawLine::Field(field) => {
                    Self::Field { name: field.name().to_vec(), value: field.value().to_vec() }
                },
            }
        }
    }

    fn parse_chunk(chunk: impl AsRef<[u8]>) -> Vec<OwnedLine> {
        let mut parser = Parser::new();
        parser.push(chunk.as_ref());
        collect_lines(&mut parser)
    }

    fn next_owned(parser: &mut Parser) -> Option<OwnedLine> {
        parser.next().map(OwnedLine::from_raw)
    }

    fn collect_lines(parser: &mut Parser) -> Vec<OwnedLine> {
        let mut lines = Vec::new();

        while let Some(line) = next_owned(parser) {
            lines.push(line);
        }

        lines
    }

    #[test]
    fn parses_blank_line_as_empty() {
        assert_eq!(parse_chunk(b"\n"), vec![OwnedLine::Empty]);
    }

    #[test]
    fn parses_comment_line_starting_with_colon() {
        assert_eq!(parse_chunk(b": keepalive\n"), vec![OwnedLine::Comment]);
    }

    #[test]
    fn parses_field_without_colon_as_empty_value() {
        assert_eq!(parse_chunk(b"event\n"), vec![OwnedLine::field("event", "")]);
    }

    #[test]
    fn parses_field_with_empty_value_after_colon() {
        assert_eq!(parse_chunk(b"event:\n"), vec![OwnedLine::field("event", "")]);
    }

    #[test]
    fn strips_one_optional_space_after_colon() {
        assert_eq!(parse_chunk(b"data: hello\n"), vec![OwnedLine::field("data", "hello")]);
    }

    #[test]
    fn preserves_additional_space_after_optional_space() {
        assert_eq!(parse_chunk(b"data:  hello\n"), vec![OwnedLine::field("data", " hello")]);
    }

    #[test]
    fn preserves_bytes_without_utf8_validation() {
        assert_eq!(parse_chunk(b"\xff: \xfe\n"), vec![OwnedLine::field(b"\xff", b"\xfe")]);
    }

    #[test]
    fn parses_multiple_complete_lines_in_order() {
        assert_eq!(
            parse_chunk(b": keepalive\n\ndata: hello\n"),
            vec![OwnedLine::Comment, OwnedLine::Empty, OwnedLine::field("data", "hello")]
        );
    }

    #[test]
    fn parses_field_lines_incrementally_across_chunks() {
        let mut parser = Parser::new();

        parser.push(b"da");
        assert!(parser.next().is_none());

        parser.push(b"ta: hello\n");
        assert_eq!(next_owned(&mut parser), Some(OwnedLine::field("data", "hello")));
    }

    #[test]
    fn accepts_lf_crlf_and_lone_cr_as_line_endings() {
        let mut parser = Parser::new();

        parser.push(b"data: lf\ndata: crlf\r\ndata: lone-cr\r");
        assert_eq!(next_owned(&mut parser), Some(OwnedLine::field("data", "lf")));
        assert_eq!(next_owned(&mut parser), Some(OwnedLine::field("data", "crlf")));
        assert_eq!(next_owned(&mut parser), Some(OwnedLine::field("data", "lone-cr")));
        assert_eq!(next_owned(&mut parser), None);
    }

    #[test]
    fn handles_split_crlf_across_chunks_including_empty_chunks() {
        let mut parser = Parser::new();

        parser.push(b"data: hello\r");
        assert_eq!(next_owned(&mut parser), Some(OwnedLine::field("data", "hello")));
        assert_eq!(next_owned(&mut parser), None);

        parser.push(b"");
        assert_eq!(next_owned(&mut parser), None);

        parser.push(b"\n");
        assert_eq!(next_owned(&mut parser), None);

        parser.push(b"\r");
        assert_eq!(next_owned(&mut parser), Some(OwnedLine::Empty));
        assert_eq!(next_owned(&mut parser), None);

        parser.push(b"\n");
        assert_eq!(next_owned(&mut parser), None);
    }

    #[test]
    fn handles_consecutive_lone_cr_across_chunks() {
        let mut parser = Parser::new();

        parser.push(b"data: hello\r");
        assert_eq!(next_owned(&mut parser), Some(OwnedLine::field("data", "hello")));

        parser.push(b"\r");
        assert_eq!(next_owned(&mut parser), Some(OwnedLine::Empty));

        parser.push(b"\n");
        assert_eq!(next_owned(&mut parser), None);
    }

    #[test]
    fn eof_does_not_complete_partial_lines() {
        let mut parser = Parser::new();

        parser.push(b"data: payload");

        assert_eq!(next_owned(&mut parser), None);
        assert_eq!(next_owned(&mut parser), None);
    }

    #[test]
    fn waits_for_full_bom_prefix_before_parsing() {
        let mut parser = Parser::new();

        parser.push(&BOM[..2]);
        assert_eq!(next_owned(&mut parser), None);
    }

    #[test]
    fn strips_bom_once_across_chunks() {
        let mut parser = Parser::new();

        parser.push(&BOM[..2]);
        let mut chunk = BOM[2..].to_vec();
        chunk.extend_from_slice(b"data: hello\n");
        parser.push(&chunk);

        assert_eq!(next_owned(&mut parser), Some(OwnedLine::field("data", "hello")));
    }

    #[test]
    fn does_not_strip_bom_after_startup_has_completed() {
        let mut parser = Parser::new();

        parser.push(b"data: one\n");
        assert_eq!(next_owned(&mut parser), Some(OwnedLine::field("data", "one")));

        let mut chunk = BOM.to_vec();
        chunk.extend_from_slice(b"data: two\n");
        parser.push(&chunk);

        assert_eq!(next_owned(&mut parser), Some(OwnedLine::field(b"\xEF\xBB\xBFdata", "two")));
    }

    #[test]
    fn incremental_scan_handles_byte_by_byte_input() {
        let mut parser = Parser::new();
        let input = b"event: update\r\nid: 99\ndata: hello world\r\n\n";
        let mut lines = Vec::new();

        for byte in input {
            parser.push(core::slice::from_ref(byte));
            while let Some(line) = next_owned(&mut parser) {
                lines.push(line);
            }
        }

        assert_eq!(
            lines,
            vec![
                OwnedLine::field("event", "update"),
                OwnedLine::field("id", "99"),
                OwnedLine::field("data", "hello world"),
                OwnedLine::Empty,
            ]
        );
    }
}
