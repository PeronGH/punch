use anyhow::Result;
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};
use std::io::IsTerminal;
use tokio::io::{AsyncRead, AsyncWrite};

pub type DynRead = Box<dyn AsyncRead + Send + Unpin>;
pub type DynWrite = Box<dyn AsyncWrite + Send + Unpin>;

pub struct StdioHandles {
    pub input: DynRead,
    pub output: DynWrite,
    pub raw_mode_guard: Option<RawStdinGuard>,
}

impl StdioHandles {
    pub fn from_process_stdio() -> Result<Self> {
        Ok(Self {
            input: Box::new(tokio::io::stdin()),
            output: Box::new(tokio::io::stdout()),
            raw_mode_guard: RawStdinGuard::stdin()?,
        })
    }

    #[cfg(test)]
    pub fn from_parts<R, W>(input: R, output: W) -> Self
    where
        R: AsyncRead + Send + Unpin + 'static,
        W: AsyncWrite + Send + Unpin + 'static,
    {
        Self {
            input: Box::new(input),
            output: Box::new(output),
            raw_mode_guard: None,
        }
    }
}

pub struct RawStdinGuard(());

impl RawStdinGuard {
    pub fn stdin() -> Result<Option<Self>> {
        if !std::io::stdin().is_terminal() {
            return Ok(None);
        }

        enable_raw_mode()?;
        Ok(Some(Self(())))
    }
}

impl Drop for RawStdinGuard {
    fn drop(&mut self) {
        if let Err(error) = disable_raw_mode() {
            eprintln!("failed to restore terminal mode: {error}");
        }
    }
}
