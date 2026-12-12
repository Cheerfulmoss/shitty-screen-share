//! Receiving the shared screen's frames from PipeWire (design 02, row K5).
//! Built only with the `capture` feature.

use std::os::fd::OwnedFd;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use pipewire as pw;
use pw::properties::properties;
use pw::spa::param::video::{VideoFormat, VideoInfoRaw};
use pw::spa::pod::Pod;
use sss_core::frame::{Frame, Layout};

/// The screen's frames, as they arrive. Only the newest is kept waiting
/// (rows F1, F2).
pub struct Frames {
    arriving: Receiver<Frame>,
    stop: pw::channel::Sender<()>,
    thread: Option<JoinHandle<Result<(), String>>>,
    refused: Arc<AtomicU32>,
}

/// What the receiving thread keeps between frames.
struct Seen {
    format: VideoInfoRaw,
    out: SyncSender<Frame>,
    refused: Arc<AtomicU32>,
}

impl Frames {
    /// Starts receiving the frames of `stream` through `handle`.
    pub fn watch(handle: OwnedFd, stream: u32) -> Frames {
        let (out, arriving) = mpsc::sync_channel(1);
        let (stop, stopped) = pw::channel::channel();
        let refused = Arc::new(AtomicU32::new(0));
        let seen = Seen { format: VideoInfoRaw::default(), out, refused: refused.clone() };
        let thread = thread::Builder::new()
            .name("frames".into())
            .spawn(move || receive(handle, stream, seen, stopped).map_err(|e| e.to_string()))
            .ok();
        Frames { arriving, stop, thread, refused }
    }

    /// The next frame, waiting at most `wait`. `Ok(None)` when none came in
    /// time; `Err` when there will be no more.
    pub fn next(&self, wait: Duration) -> Result<Option<Frame>, Ended> {
        match self.arriving.recv_timeout(wait) {
            Ok(frame) => Ok(Some(frame)),
            Err(RecvTimeoutError::Timeout) => Ok(None),
            Err(RecvTimeoutError::Disconnected) => Err(Ended),
        }
    }

    /// How many frames were refused because their bytes did not fit what
    /// the stream said of itself (row K5).
    pub fn refused(&self) -> u32 {
        self.refused.load(Ordering::SeqCst)
    }

    /// Stops receiving and says how the receiving ended.
    pub fn stop(mut self) -> Result<(), String> {
        let _ = self.stop.send(());
        match self.thread.take().map(JoinHandle::join) {
            Some(Ok(ended)) => ended,
            Some(Err(_)) => Err("the thread receiving frames failed".into()),
            None => Err("the thread receiving frames could not be started".into()),
        }
    }
}

/// There will be no more frames.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ended;

/// The pixel layouts asked for: four bytes a pixel, the fourth unused.
fn layout_of(format: VideoFormat) -> Option<Layout> {
    match format {
        VideoFormat::BGRx | VideoFormat::BGRA => Some(Layout::Bgrx),
        VideoFormat::RGBx | VideoFormat::RGBA => Some(Layout::Rgbx),
        _ => None,
    }
}

/// Runs until told to stop or the stream ends. Mutates: this is the thread
/// that talks to PipeWire.
fn receive(
    handle: OwnedFd,
    stream_id: u32,
    seen: Seen,
    stopped: pw::channel::Receiver<()>,
) -> Result<(), pw::Error> {
    pw::init();
    let mainloop = pw::main_loop::MainLoopRc::new(None)?;
    let context = pw::context::ContextRc::new(&mainloop, None)?;
    let core = context.connect_fd_rc(handle, None)?;
    let for_stop = mainloop.clone();
    let _stopping = stopped.attach(mainloop.loop_(), move |()| for_stop.quit());
    let stream = pw::stream::StreamBox::new(&core, "shitty-screen-share", what_we_are())?;
    let for_end = mainloop.clone();
    let _listener = stream
        .add_local_listener_with_user_data(seen)
        .state_changed(move |_, _, was, now| {
            if is_over(&was, &now) {
                for_end.quit();
            }
        })
        .param_changed(|_, seen, id, param| note_format(seen, id, param))
        .process(take_frame)
        .register()?;
    let wanted = wanted_formats();
    let mut params = [Pod::from_bytes(&wanted).ok_or(pw::Error::CreationFailed)?];
    let flags = pw::stream::StreamFlags::AUTOCONNECT | pw::stream::StreamFlags::MAP_BUFFERS;
    stream.connect(pw::spa::utils::Direction::Input, Some(stream_id), flags, &mut params)?;
    mainloop.run();
    Ok(())
}

/// How this stream describes itself to PipeWire.
fn what_we_are() -> pw::properties::PropertiesBox {
    properties! {
        *pw::keys::MEDIA_TYPE => "Video",
        *pw::keys::MEDIA_CATEGORY => "Capture",
        *pw::keys::MEDIA_ROLE => "Screen",
    }
}

/// Whether a change of the stream's state means there will be no more
/// frames: it failed, it was cut loose, or it stopped after having run.
fn is_over(was: &pw::stream::StreamState, now: &pw::stream::StreamState) -> bool {
    use pw::stream::StreamState::{Error, Paused, Streaming, Unconnected};
    matches!(now, Unconnected | Error(_)) || (matches!(was, Streaming) && matches!(now, Paused))
}

/// Remembers what the stream says its frames look like.
fn note_format(seen: &mut Seen, id: u32, param: Option<&Pod>) {
    let Some(param) = param else { return };
    if id != pw::spa::param::ParamType::Format.as_raw() {
        return;
    }
    if seen.format.parse(param).is_err() {
        seen.format = VideoInfoRaw::default();
    }
}

/// Takes one frame from the stream and hands it on, or refuses it.
fn take_frame(stream: &pw::stream::Stream, seen: &mut Seen) {
    let Some(mut buffer) = stream.dequeue_buffer() else { return };
    let Some(data) = buffer.datas_mut().first_mut() else { return };
    let (offset, size) = (data.chunk().offset() as usize, data.chunk().size() as usize);
    let row_length = usize::try_from(data.chunk().stride()).unwrap_or(0);
    let size_said = (seen.format.size().width, seen.format.size().height);
    let frame = layout_of(seen.format.format()).and_then(|layout| {
        let rows = data.data()?.get(offset..offset.checked_add(size)?)?;
        Frame::from_rows(size_said, layout, row_length, rows).ok()
    });
    match frame {
        // A full place means the last frame was not taken yet: this newer
        // one is dropped rather than queued.
        Some(frame) => drop(seen.out.try_send(frame)),
        None => drop(seen.refused.fetch_add(1, Ordering::SeqCst)),
    }
}

/// The description of the frames asked for: raw video, four bytes a pixel,
/// any size and rate the screen has. Each range is given as the likeliest
/// value, then the least and the most.
fn wanted_formats() -> Vec<u8> {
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
