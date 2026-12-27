use core::{mem, str, time::Duration};

use bytes::{BufMut, Bytes, BytesMut};
use memchr::memchr;

use crate::{
    error::{FieldKind, ProtocolError},
    event::{Event, Frame},
    parser::{RawField, RawLine},
};

const MULTI_MIN_RESERVE: usize = 256;
const MULTI_MAX_RESERVE: usize = 4096;

#[derive(Debug, Default)]
enum DataState {
    #[default]
    Empty,
    Single(Bytes),
    Multi,
}

#[derive(Debug)]
struct DataBuffer {
    state: DataState,
    multi_buf: BytesMut,
    next_reserve: usize,
}

impl Default for DataBuffer {
    fn default() -> Self {
        Self {
            state: DataState::Empty,
            multi_buf: BytesMut::new(),
            next_reserve: MULTI_MIN_RESERVE,
        }
    }
}

#[inline]
fn reserve_slab(buf: &mut BytesMut, next_reserve: &mut usize, additional: usize) {
    if buf.capacity() - buf.len() < additional {
        let target = *next_reserve;
        *next_reserve = (*next_reserve * 4).min(MULTI_MAX_RESERVE);
        buf.reserve(additional.max(target));
    }
}

impl DataBuffer {
    #[inline]
    fn push(&mut self, field: RawField<'_>) {
        match &mut self.state {
            DataState::Empty => {
                self.state = DataState::Single(field.into_value_bytes());
            },
            DataState::Single(existing) => {
                let value = field.value();
                let needed = existing.len() + 1 + value.len();
                reserve_slab(&mut self.multi_buf, &mut self.next_reserve, needed);
                self.multi_buf.extend_from_slice(existing.as_ref());
                self.multi_buf.put_u8(b'\n');
                self.multi_buf.extend_from_slice(value);
                self.state = DataState::Multi;
            },
            DataState::Multi => {
                let value = field.value();
                reserve_slab(&mut self.multi_buf, &mut self.next_reserve, 1 + value.len());
                self.multi_buf.put_u8(b'\n');
                self.multi_buf.extend_from_slice(value);
            },
        }
    }

    #[inline]
    fn finish(&mut self) -> Option<Bytes> {
        match mem::take(&mut self.state) {
            DataState::Empty => None,
            DataState::Single(value) => Some(value),
            DataState::Multi => Some(self.multi_buf.split().freeze()),
        }
    }
}

#[derive(Debug, Default)]
pub(crate) struct EventBuilder {
    data: DataBuffer,
    event: Option<Bytes>,
    last_event_id: Bytes,
}

impl EventBuilder {
    #[inline]
    pub(crate) fn last_event_id(&self) -> &str {
        // SAFETY: last-event-id state is only built from validated UTF-8 or UTF-8 input.
        unsafe { str::from_utf8_unchecked(self.last_event_id.as_ref()) }
    }

    pub(crate) fn set_last_event_id(&mut self, last_event_id: impl AsRef<str>) {
        let bytes = last_event_id.as_ref().as_bytes();
        if bytes.is_empty() {
            self.last_event_id = Bytes::new();
        } else {
            self.last_event_id = Bytes::copy_from_slice(bytes);
        }
    }

    pub(crate) fn clear_last_event_id(&mut self) {
        self.last_event_id = Bytes::new();
    }

    #[inline]
    pub(crate) fn feed(&mut self, line: RawLine<'_>) -> Result<Option<Frame>, ProtocolError> {
        match line {
            RawLine::Empty => Ok(self.dispatch().map(Frame::Event)),
            RawLine::Comment => Ok(None),
            RawLine::Field(field) => self.feed_field(field),
        }
    }

    #[inline]
    fn feed_field(&mut self, field: RawField<'_>) -> Result<Option<Frame>, ProtocolError> {
        match field.name() {
            // If the field name is "event"
            // Set the event type buffer to the field value.
            b"event" => {
                let value = field.value();
                validate_utf8(FieldKind::Event, value)?;
                if value.is_empty() || value == b"message" {
                    self.event = None;
                } else {
                    self.event = Some(field.into_value_bytes());
                }
                Ok(None)
            },
            // If the field name is "data"
            // Append the field value to the data buffer, then append a single U+000A LINE FEED (LF)
            // character to the data buffer.
            b"data" => {
                validate_utf8(FieldKind::Data, field.value())?;
                self.data.push(field);
                Ok(None)
            },
            // If the field name is "id"
            // If the field value does not contain U+0000 NULL, then set the last event ID buffer to
            // the field value. Otherwise, ignore the field.
            b"id" => {
                let value = field.value();
                validate_utf8(FieldKind::Id, value)?;
                if memchr(0, value).is_none() {
                    if value.is_empty() {
                        self.last_event_id = Bytes::new();
                    } else if value != self.last_event_id.as_ref() {
                        self.last_event_id = field.into_value_bytes();
                    }
                }
                Ok(None)
            },
            // If the field name is "retry"
            // If the field value consists of only ASCII digits, then interpret the field value as
            // an integer in base ten, and set the event stream's reconnection time to that integer.
            // Otherwise, ignore the field.
            b"retry" => match parse_retry(field.value()) {
                Some(delay) => Ok(Some(Frame::Retry(delay))),
                None => Ok(None),
            },
            // Otherwise, The field is ignored.
            _ => Ok(None),
        }
    }

    #[inline]
    fn dispatch(&mut self) -> Option<Event> {
        let data = match self.data.finish() {
            Some(data) => data,
            None => {
                self.event = None;
                return None;
            },
        };

        let event = self.event.take().unwrap_or_else(default_event);

        Some(Event { event, data, id: self.last_event_id.clone() })
    }
}

#[inline]
fn validate_utf8(field: FieldKind, bytes: &[u8]) -> Result<(), ProtocolError> {
    str::from_utf8(bytes)
        .map(|_| ())
        .map_err(|source| ProtocolError::invalid_utf8(field, source))
}

fn parse_retry(value: &[u8]) -> Option<Duration> {
    // retry value must be ASCII digits
    if value.is_empty() || !value.iter().all(u8::is_ascii_digit) {
        return None;
    }

    let mut n: u64 = 0;
    for &b in value {
        let digit = (b - b'0') as u64;
        n = n.checked_mul(10)?.checked_add(digit)?;
    }
    Some(Duration::from_millis(n))
}

const fn default_event() -> Bytes {
    Bytes::from_static(b"message")
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use super::*;
    use crate::parser::Parser;

    fn feed_field(
        builder: &mut EventBuilder,
        name: impl AsRef<[u8]>,
        value: impl AsRef<[u8]>,
    ) -> Result<Option<Frame>, ProtocolError> {
        let name = name.as_ref();
        let value = value.as_ref();
        let mut raw = Vec::with_capacity(name.len() + value.len() + 3);
        raw.extend_from_slice(name);
        if value.is_empty() {
            raw.extend_from_slice(b":\n");
        } else {
            raw.extend_from_slice(b": ");
            raw.extend_from_slice(value);
            raw.push(b'\n');
        }

        let mut parser = Parser::new();
        parser.push(&raw);
        let line = parser.next().expect("test line should parse");
        builder.feed(line)
    }

    #[test]
    fn data_event_and_id_are_normalized() {
        let mut builder = EventBuilder::default();

        assert!(feed_field(&mut builder, "id", "42").unwrap().is_none());
        assert!(feed_field(&mut builder, "data", "hello").unwrap().is_none());
        let frame = builder.feed(RawLine::Empty).unwrap();

        match frame {
            Some(Frame::Event(event)) => {
                assert_eq!(event.event(), "message");
                assert_eq!(event.data(), "hello");
                assert_eq!(event.id(), "42");
            },
            other => panic!("unexpected frame: {other:?}"),
        }
    }

    #[test]
    fn multiline_data_is_joined_with_newlines() {
        let mut builder = EventBuilder::default();

        assert!(feed_field(&mut builder, "data", "alpha").unwrap().is_none());
        assert!(feed_field(&mut builder, "data", "beta").unwrap().is_none());
        assert!(feed_field(&mut builder, "data", "gamma").unwrap().is_none());
        let frame = builder.feed(RawLine::Empty).unwrap();

        match frame {
            Some(Frame::Event(event)) => assert_eq!(event.data(), "alpha\nbeta\ngamma"),
            other => panic!("unexpected frame: {other:?}"),
        }
    }

    #[test]
    fn event_name_defaults_to_message_when_empty() {
        let mut builder = EventBuilder::default();

        assert!(feed_field(&mut builder, "event", "").unwrap().is_none());
        assert!(feed_field(&mut builder, "data", "payload").unwrap().is_none());
        let frame = builder.feed(RawLine::Empty).unwrap();

        match frame {
            Some(Frame::Event(event)) => assert_eq!(event.event(), "message"),
            other => panic!("unexpected frame: {other:?}"),
        }
    }

    #[test]
    fn retry_is_emitted_as_control_frame() {
        let mut builder = EventBuilder::default();

        let frame = feed_field(&mut builder, "retry", "1500").unwrap();
        assert_eq!(frame, Some(Frame::Retry(Duration::from_millis(1500))));
    }

    #[test]
    fn invalid_retry_is_ignored() {
        let mut builder = EventBuilder::default();

        assert!(feed_field(&mut builder, "retry", "oops").unwrap().is_none());
    }

    #[test]
    fn invalid_retry_with_plus_or_whitespace_is_ignored() {
        let mut builder = EventBuilder::default();

        assert!(feed_field(&mut builder, "retry", "+1").unwrap().is_none());
        assert!(feed_field(&mut builder, "retry", "1 ").unwrap().is_none());
    }

    #[test]
    fn id_with_nul_is_ignored() {
        let mut builder = EventBuilder::default();

        builder.set_last_event_id("42");
        assert!(feed_field(&mut builder, "id", "bad\0id").unwrap().is_none());
        assert_eq!(builder.last_event_id(), "42");
    }

    #[test]
    fn invalid_utf8_in_data_is_a_protocol_error() {
        use alloc::string::ToString;
        use core::error::Error as _;

        let mut builder = EventBuilder::default();

        let error = feed_field(&mut builder, "data", [0xff]).unwrap_err();
        assert!(error.to_string().contains("invalid UTF-8 in SSE data field"));
        assert!(error.source().is_some());
    }

    #[test]
    fn empty_dispatch_without_data_produces_no_event() {
        let mut builder = EventBuilder::default();

        assert!(feed_field(&mut builder, "event", "update").unwrap().is_none());
        assert!(builder.feed(RawLine::Empty).unwrap().is_none());
    }

    #[test]
    fn consecutive_multiline_events_remain_independent_when_reusing_slab() {
        let mut builder = EventBuilder::default();

        assert!(feed_field(&mut builder, "data", "a1").unwrap().is_none());
        assert!(feed_field(&mut builder, "data", "a2").unwrap().is_none());
        let first = match builder.feed(RawLine::Empty).unwrap() {
            Some(Frame::Event(event)) => event,
            other => panic!("unexpected frame: {other:?}"),
        };

        assert!(feed_field(&mut builder, "data", "b1").unwrap().is_none());
        assert!(feed_field(&mut builder, "data", "b2").unwrap().is_none());
        let second = match builder.feed(RawLine::Empty).unwrap() {
            Some(Frame::Event(event)) => event,
            other => panic!("unexpected frame: {other:?}"),
        };

        assert_eq!(first.data(), "a1\na2");
        assert_eq!(second.data(), "b1\nb2");
    }

    #[test]
    fn handles_explicit_message_event_and_id_reuse_or_reset() {
        let mut builder = EventBuilder::default();

        assert!(feed_field(&mut builder, "event", "message").unwrap().is_none());
        assert!(feed_field(&mut builder, "id", "same").unwrap().is_none());
        assert!(feed_field(&mut builder, "id", "same").unwrap().is_none());
        assert!(feed_field(&mut builder, "data", "one").unwrap().is_none());
        let first = match builder.feed(RawLine::Empty).unwrap() {
            Some(Frame::Event(event)) => event,
            other => panic!("unexpected frame: {other:?}"),
        };
        assert_eq!(first.event(), "message");
        assert_eq!(first.id(), "same");

        assert!(feed_field(&mut builder, "id", "").unwrap().is_none());
        assert!(feed_field(&mut builder, "data", "two").unwrap().is_none());
        let second = match builder.feed(RawLine::Empty).unwrap() {
            Some(Frame::Event(event)) => event,
            other => panic!("unexpected frame: {other:?}"),
        };
        assert_eq!(second.id(), "");
    }
}
