#![deny(rust_2018_idioms)]
#![doc(
    html_logo_url = "https://raw.githubusercontent.com/z-galaxy/.github/8d9eb5d5bd67d316138c9ffb00bc905054d09de1/data/logo.svg"
)]
#![doc = include_str!("../README.md")]

mod error;
pub use error::*;

pub mod policykit1;
