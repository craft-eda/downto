//! The helpers of the test suite, compiled once in its root. Each module
//! reaches them through its own `mod common;`, which re-exports them.
pub mod corpus;
pub mod edits;
pub mod lsp;
pub mod mutate;
pub mod reject;
pub mod session;
pub use downto_testdata::pool;
