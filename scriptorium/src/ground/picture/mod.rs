//! Pictures: JPEG and PNG decoded and encoded by us.

/// The most bytes of decoded pictures one document keeps; the pictures past it show as an empty frame
/// (the file keeps them). A few kilobytes of file can hold a picture of half a gigabyte.
pub const DOCUMENT_BUDGET: usize = 768 * 1024 * 1024;

pub mod jpeg;
pub mod png;
