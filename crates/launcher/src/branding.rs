//! EVO-branded artwork embedded into the native launcher windows.

/// EVO title artwork drawn before game resources are installed.
pub const TITLE: &[u8] = include_bytes!("../../../assets/branding/title.png");
/// EVO app icon, also rasterized from the shared vector identity for platform packages.
pub const ICON: &[u8] = include_bytes!("../../../assets/branding/icon.png");
