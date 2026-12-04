//! Behaviour that depends on the SDK an app was built with.
//!
//! iOS keeps an app's old behaviour when a new release changes it, until
//! the app is rebuilt with the new SDK: an app built with the iOS 26 SDK
//! keeps the app life cycle on iOS 27, where apps built with the iOS 27
//! SDK must adopt scenes (Apple's TN3187). cerise decides each such
//! difference here, with [`linked_on_or_after`], so they stay few and easy
//! to find. Add one only for a difference a real app needs.

use crate::libsystem::dyld;

/// An SDK version, packed as in Mach-O build version commands.
pub type Version = u32;

/// The iOS 27 SDK: apps built with it must adopt the scene life cycle.
pub const IOS_27: Version = 27 << 16;

/// Whether the app was built with SDK `version` or a later one. An app
/// whose executable names no SDK counts as built with the newest.
pub fn linked_on_or_after(version: Version) -> bool {
    dyld::program_sdk().is_none_or(|sdk| sdk >= version)
}
