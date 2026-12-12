//! What is asked of PipeWire for the shared screen's frames. Built only
//! with the `capture` feature.

use pipewire as pw;
use pw::properties::properties;
use pw::spa::param::video::VideoFormat;
use sss_core::frame::Layout;

/// The pixel layouts asked for: four bytes a pixel, the fourth unused.
pub fn layout_of(format: VideoFormat) -> Option<Layout> {
    match format {
        VideoFormat::BGRx | VideoFormat::BGRA => Some(Layout::Bgrx),
        VideoFormat::RGBx | VideoFormat::RGBA => Some(Layout::Rgbx),
        _ => None,
    }
}

/// How this stream describes itself to PipeWire.
pub fn what_we_are() -> pw::properties::PropertiesBox {
    properties! {
        *pw::keys::MEDIA_TYPE => "Video",
        *pw::keys::MEDIA_CATEGORY => "Capture",
        *pw::keys::MEDIA_ROLE => "Screen",
    }
}

/// The description of the frames asked for: raw video, four bytes a pixel,
/// any size and rate the screen has. Each range is given as the likeliest
/// value, then the least and the most.
pub fn wanted_formats() -> Vec<u8> {
    use pw::spa::param::format::{FormatProperties, MediaSubtype, MediaType};
    use pw::spa::pod::{object, property};
    use pw::spa::utils::{Fraction, Rectangle, SpaTypes};
    let size = |width, height| Rectangle { width, height };
    let rate = |num| Fraction { num, denom: 1 };
    let (bgrx, rgbx, bgra, rgba) =
        (VideoFormat::BGRx, VideoFormat::RGBx, VideoFormat::BGRA, VideoFormat::RGBA);
    let wanted = object!(
        SpaTypes::ObjectParamFormat,
        pw::spa::param::ParamType::EnumFormat,
        property!(FormatProperties::MediaType, Id, MediaType::Video),
        property!(FormatProperties::MediaSubtype, Id, MediaSubtype::Raw),
        property!(FormatProperties::VideoFormat, Choice, Enum, Id, bgrx, bgrx, rgbx, bgra, rgba),
        property!(
            FormatProperties::VideoSize,
            Choice,
            Range,
            Rectangle,
            size(1920, 1080),
            size(1, 1),
            size(16384, 16384)
        ),
        property!(
            FormatProperties::VideoFramerate,
            Choice,
            Range,
            Fraction,
            rate(30),
            rate(0),
            rate(240)
        ),
    );
    let serialized = pw::spa::pod::serialize::PodSerializer::serialize(
        std::io::Cursor::new(Vec::new()),
        &pw::spa::pod::Value::Object(wanted),
    );
    serialized.map(|(cursor, _)| cursor.into_inner()).unwrap_or_default()
}
