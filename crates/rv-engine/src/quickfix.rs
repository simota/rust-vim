//! The quickfix list: `errorformat` parsing, navigation and the commands
//! that fill it.

pub mod errorformat;

pub use errorformat::{ErrorFormat, QuickfixEntry, QuickfixFs, parse_lines, split_error_lines};
