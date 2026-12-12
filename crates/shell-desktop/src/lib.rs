//! The KDE part: asking the desktop, through its portal, for one screen and
//! the pointer, and receiving the screen's frames. A thin shell: it decides
//! nothing, and it cannot be run where there is no desktop.

#[cfg(feature = "capture")]
pub mod frames;
pub mod portal;
