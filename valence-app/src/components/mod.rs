//! Reusable Valence UI building blocks (tables, help copy, field-type display).
//!
//! Pages compose these under [`crate::pages`]. They are crate-private; host integrators
//! mount [`crate::ValenceRoutes`] rather than importing components directly.

pub mod bordered_table;
pub mod code_styles;
pub mod data_uses_panel;
pub mod download;
pub mod field_type;
pub mod help;
pub mod owner_identity;
pub mod policy_copy;
pub mod stored_time;
pub mod valence_card;

pub use bordered_table::bordered_table_styles;
pub use code_styles::code_style_classes;
pub use data_uses_panel::{DataUsesLoadError, DataUsesPanel};
pub use download::download_text_file;
pub use field_type::{FieldTypeDisplay, FieldTypeTypography};
pub use help::{
    cardinality_badge_tooltip, ref_badge_tooltip, BadgeHint, ConnectionRowLayout,
    InverseSchemaConnectionRow, OnDeleteHint, SchemaConnectionRow, TruncatedRecordLink,
    ValenceHelpCardHeader, ValenceHelpColumnHeader,
};
pub use owner_identity::{ValenceOwnerIdentity, ValenceOwnerTransferHistory};
pub use policy_copy::{hidden_field_reason, policy_allows, policy_audience, read_denial_clause};
pub use stored_time::stored_time;
pub use valence_card::ValenceCard;
