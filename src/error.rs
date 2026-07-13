use thiserror::Error;

/// Errors returned by this crate.
#[derive(Debug, Error)]
pub enum Error {
    /// No serial port matching the BRIDGEplate USB VID/PID was found.
    #[error("no BRIDGEplate found (USB VID 2E8A, PID 10E3); is it plugged in?")]
    DeviceNotFound,

    /// Error from the underlying serial-port layer.
    #[error("serial port error: {0}")]
    Serial(#[from] serialport::Error),

    /// I/O error while talking to the device.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// The device replied, but the reply could not be parsed as expected.
    #[error("could not parse response {response:?} to command {command:?}")]
    Parse {
        /// The command that was sent.
        command: String,
        /// The raw response received.
        response: String,
    },

    /// The device did not reply before the read timeout.
    #[error("empty response to command {command:?} (timeout — wrong address or plate type?)")]
    EmptyResponse {
        /// The command that was sent.
        command: String,
    },
}

/// Convenience alias used throughout the crate.
pub type Result<T> = std::result::Result<T, Error>;
