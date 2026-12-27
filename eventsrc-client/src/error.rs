use std::{borrow::Cow, error, fmt};

/// Error categories for event source.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ErrorKind {
    /// Transport error.
    Transport,
    /// Invalid request error.
    InvalidRequest,
    /// Invalid response (status != 200, content-type != text/event-stream or body stream error).
    InvalidResponse,
    /// Event source protocol error.
    Protocol,
}

impl fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Transport => write!(f, "Transport")?,
            Self::InvalidRequest => write!(f, "InvalidRequest")?,
            Self::InvalidResponse => write!(f, "InvalidResponse")?,
            Self::Protocol => write!(f, "SseProtocol")?,
        }
        Ok(())
    }
}

/// The lower-level source of [`Error`].
pub type ErrorSource = Box<dyn error::Error + Send + Sync + 'static>;

/// Error type for event source.
pub struct Error {
    kind: ErrorKind,
    message: Cow<'static, str>,
    context: Vec<(&'static str, String)>,
    source: Option<ErrorSource>,
}

impl Error {
    /// Creates a new error with the given kind and message.
    pub fn new(kind: ErrorKind, message: impl Into<Cow<'static, str>>) -> Self {
        Self { kind, message: message.into(), context: Vec::new(), source: None }
    }

    /// Returns the error kind.
    pub const fn kind(&self) -> ErrorKind {
        self.kind
    }

    /// Returns the error message.
    pub fn message(&self) -> &str {
        &self.message
    }

    /// Returns the error context entries.
    pub fn context(&self) -> &[(&'static str, String)] {
        &self.context
    }

    /// Returns the source error, if any.
    pub fn source(&self) -> Option<&(dyn error::Error + Send + Sync + 'static)> {
        self.source.as_deref()
    }

    /// Adds a context entry to the error.
    pub fn with_context(mut self, key: &'static str, value: impl ToString) -> Self {
        self.context.push((key, value.to_string()));
        self
    }

    /// Attaches an error source.
    pub fn with_source(mut self, source: impl Into<ErrorSource>) -> Self {
        debug_assert!(self.source.is_none(), "source already set");
        self.source = Some(source.into());
        self
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.kind, self.message)?;

        if !self.context.is_empty() {
            f.write_str(" { ")?;
            for (index, (key, value)) in self.context.iter().enumerate() {
                if index > 0 {
                    f.write_str(", ")?;
                }
                write!(f, "{key}={value}")?;
            }
            f.write_str(" }")?;
        }

        Ok(())
    }
}

impl fmt::Debug for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "{}: {}", self.kind, self.message)?;
        if !self.context.is_empty() {
            writeln!(f, "Context:")?;
            for (key, value) in &self.context {
                writeln!(f, "    {key}: {value}")?;
            }
        }
        if let Some(source) = &self.source {
            writeln!(f, "Source: {source}")?;
        }
        Ok(())
    }
}

impl error::Error for Error {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        self.source.as_deref().map(|err| err as &(dyn error::Error + 'static))
    }
}

impl From<eventsrc::ProtocolError> for Error {
    fn from(err: eventsrc::ProtocolError) -> Self {
        Self {
            kind: ErrorKind::Protocol,
            message: Cow::Owned(err.to_string()),
            context: Vec::new(),
            source: Some(Box::new(err)),
        }
    }
}

impl<E> From<eventsrc::StreamError<E>> for Error
where
    E: error::Error + Send + Sync + 'static,
{
    fn from(err: eventsrc::StreamError<E>) -> Self {
        match err {
            eventsrc::StreamError::Source(e) => Self {
                kind: ErrorKind::InvalidResponse,
                message: "invalid response body stream error".into(),
                context: Vec::new(),
                source: Some(Box::new(e)),
            },
            eventsrc::StreamError::Protocol(e) => Self::from(e),
        }
    }
}
