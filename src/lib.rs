//! Commodore Amiga chipset and boards for the rsemu emulator.
//!
//! Part of [rsemu](https://github.com/rsemu/rsemu); see its README for the
//! crate map.

#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(docsrs, feature(doc_cfg))]

extern crate alloc;

/// Package version of this crate, for recording the build alongside a snapshot.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(feature = "dev-amiga")]
#[cfg_attr(docsrs, doc(cfg(feature = "dev-amiga")))]
pub mod amiga;

#[cfg(feature = "dev-mos8520")]
#[cfg_attr(docsrs, doc(cfg(feature = "dev-mos8520")))]
pub mod mos;

/// Register every family this crate holds with a
/// [`Catalog`](rsemu_core::machine::Catalog): each module's own `register`,
/// under the feature that compiles it. A second call is a no-op.
///
/// # Errors
///
/// If another family already claimed one of the classes or migration steps.
#[allow(unused_variables)]
pub fn register(c: &mut rsemu_core::machine::Catalog) -> rsemu_core::Result<()> {
    #[cfg(feature = "dev-amiga")]
    amiga::register(c)?;
    #[cfg(feature = "dev-mos8520")]
    mos::register(c)?;
    Ok(())
}
