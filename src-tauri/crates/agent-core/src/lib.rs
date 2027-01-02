//! Data-only capabilities shared by Milan adapters. This crate has no GUI,
//! operating-system automation, filesystem grants or network capabilities.

#![forbid(unsafe_code)]

pub mod knowledge;
mod language;
#[cfg(feature = "office")]
pub mod office;
pub mod plan;
#[cfg(feature = "office")]
pub mod runtime;
#[cfg(feature = "office")]
pub mod workbook;

pub use language::{Language, literal, normalize};
