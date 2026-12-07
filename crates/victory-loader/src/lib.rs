//! Loads an Xbox title's original x86-64 image. Portable PE mapping and import
//! resolution are available on iPadOS; guest instruction execution remains
//! future work and requires translation from x86-64 to ARM64.

#[cfg(windows)] mod stubs;
#[cfg(windows)] mod hooks;
#[cfg(windows)] mod crash;
pub mod frame_rate;
pub mod guest_image;
pub mod prepare;
pub(crate) mod publish;
pub mod resolve;
#[cfg(all(windows, feature = "diagnostics"))] mod profile;
#[cfg(all(windows, feature = "diagnostics"))] mod stacks;
#[cfg(windows)] mod threads;
#[cfg(windows)] mod thunks;
#[cfg(windows)] mod tls;
#[cfg(windows)] pub mod write_sites;
#[cfg(windows)] mod windows;

#[cfg(windows)]
pub use crash::{locate, log_crash, log_crashes_to, note_title_output, report_crashes, report_unhandled};
#[cfg(all(windows, feature = "diagnostics"))] pub use crash::save_on_crash;
pub use guest_image::{map_image, GuestImage, GuestImageError, GuestImportResolver};
pub use prepare::{PrepareError, PreparedImage, prepare};
pub use resolve::{ImportResolver, Provenance, Resolution};
#[cfg(all(windows, feature = "diagnostics"))] pub use stacks::{dump_stacks, dump_stacks_on_schedule};
#[cfg(all(windows, feature = "diagnostics"))] pub use profile::profile_on_schedule;
#[cfg(windows)] pub use threads::disable_thread_calls;
#[cfg(windows)] pub use thunks::{UnimplementedPolicy, unimplemented_call_count};
#[cfg(windows)]
pub use windows::{BindReport, LoadedImage, MissingImport, WithTitleDlls, load, load_prescaled, load_title_dll, load_title_dlls};

/// DLL_PROCESS_ATTACH, for TLS callbacks.
pub const DLL_PROCESS_ATTACH: u32 = 1;
/// DLL_PROCESS_DETACH.
pub const DLL_PROCESS_DETACH: u32 = 0;
