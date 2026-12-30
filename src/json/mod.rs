use serde::Deserialize;
use snafu::{ResultExt as _, Snafu};

pub use self::types::*;

#[cfg(test)]
mod tests;
mod types;
mod versions;

#[derive(Debug, Snafu)]
pub enum ParseJsonError {
    #[snafu(display("failed to determine rustdoc JSON format version"))]
    CannotDetermineFormatVersion { source: serde_json::Error },
    #[snafu(display("invalid rustdoc JSON for format version {format_version}"))]
    InvalidRustdocJson {
        source: serde_json::Error,
        format_version: u32,
    },
    #[snafu(display("unsupported rustdoc JSON format version: {format_version}"))]
    UnsupportedFormatVersion { format_version: u32 },
}

pub fn from_slice(bytes: &[u8]) -> Result<Box<dyn RustdocCrate>, ParseJsonError> {
    let format_version = get_format_version(bytes)?;
    let crate_ = versions::from_slice(bytes, format_version)?;
    Ok(crate_)
}

fn get_format_version(bytes: &[u8]) -> Result<u32, ParseJsonError> {
    #[derive(Deserialize)]
    struct FormatVersion {
        format_version: u32,
    }
    let FormatVersion { format_version } =
        serde_json::from_slice(bytes).context(CannotDetermineFormatVersionSnafu)?;
    Ok(format_version)
}
