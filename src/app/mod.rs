//! App module
//!
//! GUI application components and tabs.

mod builder;
mod compilation_app;
mod compiler_state;
mod items_tab;
mod layout;
mod lexer_tab;
// mod ll1_analysis_tab; // Replacing with analysis_tab
mod ll1_trace_tab;
pub mod sdt_trace_tab;
mod sets_tab;
// mod slr1_analysis_tab; // Replacing with analysis_tab
pub mod analysis_tab;
mod slr1_table_tab;
mod slr1_trace_tab;
mod transform_tab;

pub use compilation_app::CompilerApp;
