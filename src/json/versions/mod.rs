pub(super) mod v61;
use super::*;

pub(super) fn from_slice(
    bytes: &[u8],
    format_version: u32,
) -> Result<Box<dyn RustdocCrate>, ParseJsonError> {
    match format_version {
        v61::FORMAT_VERSION => {
            let crate_ = serde_json::from_slice::<v61::Crate>(bytes)
                .context(InvalidRustdocJsonSnafu { format_version })?;
            Ok(Box::new(crate_))
        }
        _ => Err(UnsupportedFormatVersionSnafu { format_version }.build()),
    }
}
