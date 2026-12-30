//! Links to [`Example`], [`Example::declaration`], [`Example::definition`], and
//! [`IoError`].
pub use std::io::Error as IoError;
pub trait Example {
    fn declaration(&self);
    fn definition(&self) {}
}
