//! Extension registry and dynamic extension containers.

pub mod container;
pub mod dynamic;
pub mod registry;
pub mod validation;

pub use container::ExtensionContainer;
pub use dynamic::DynamicExtension;
pub use registry::ExtensionRegistry;
