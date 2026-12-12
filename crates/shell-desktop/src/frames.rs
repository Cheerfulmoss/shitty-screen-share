//! Receiving the shared screen's frames from PipeWire (design 02, row K5).
//! Built only with the `capture` feature.

use std::os::fd::OwnedFd;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use pipewire as pw;
use pw::properties::properties;
use pw::spa::buffer::ChunkFlags;
use pw::spa::param::video::{VideoFormat, VideoInfoRaw};
use pw::spa::pod::Pod;
use sss_core::desktop::Given;
use sss_core::frame::{Frame, Layout, Part, rows_fit};
use sss_core::tuning::STILL_SCREEN_WAIT;

/// The screen's frames. Only the newest is kept, whole and as it came,
/// replaced by the next (rows F1, F2; design 04 on why whole); pictures
/// are cut from it when asked for. Receiving stops when this is dropped,
/// and the frame kept goes with it.
pub struct Frames {
    shared: Arc<Shared>,
    stop: pw::channel::Sender<()>,
    thread: Option<JoinHandle<()>>,
}

/// What the receiving thread and the taker of frames both see.
#[derive(Default)]
struct Shared {
    place: Mutex<Place>,
    changed: Condvar,
}

#[derive(Default)]
struct Place {
    /// The newest frame's rows as they came, and what they are rows of.
    rows: Vec<u8>,
    row_length: usize,
    size: (u32, u32),
    layout: Option<Layout>,
    /// How many frames have come, and what was last given of them.
    came: u64,
    given: Given,
    /// Frames refused because their bytes did not fit what the stream
    /// said of itself (row K5).
    refused: u32,
    /// The stream's last state and the format it settled on, in words.
    state: String,
    format: String,
    /// Set once there will be no more frames: how the receiving ended.
    ended: Option<Result<(), String>>,
}

impl Place {
    /// The part asked for, cut from the frame kept. `None` only if the
    /// rows kept do not fit their size, which they were checked to do
    /// when they were kept.
    fn cut_out(&self, part: Part, longest: u32) -> Option<Frame> {
        let layout = self.layout?;
        Frame::cut_from_rows(self.size, layout, self.row_length, &self.rows, part, longest).ok()
    }
}

impl Shared {
    fn place(&self) -> MutexGuard<'_, Place> {
        self.place.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

/// There will be no more frames.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ended;

impl Frames {
    /// Starts receiving the frames of `stream` through `handle`.
    pub fn watch(handle: OwnedFd, stream: u32) -> Frames {
        let shared = Arc::new(Shared::default());
        let (stop, stopped) = pw::channel::channel();
        let for_thread = shared.clone();
        let spawned = thread::Builder::new().name("frames".into()).spawn(move || {
            let ended = receive(handle, stream, &for_thread, stopped);
            for_thread.place().ended = Some(ended);
            for_thread.changed.notify_all();
        });
        if spawned.is_err() {
            shared.place().ended = Some(Err("the thread receiving frames could not start".into()));
        }
        Frames { shared, stop, thread: spawned.ok() }
    }

    /// `part` of the newest frame, no longer than `longest` on its longer
    /// side, if it has not been given yet: that is, if a frame has come
    /// since the last time, or another part is asked for than was last
    /// cut (row V5). Waits at most `wait` for a new frame. `Ok(None)` when
    /// there is nothing new; `Err` when there will be no more.
    pub fn next(&self, wait: Duration, part: Part, longest: u32) -> Result<Option<Frame>, Ended> {
        let give_up = Instant::now() + wait;
        let mut place = self.shared.place();
        loop {
            let came = place.came;
            if place.given.due(came, part) {
                return Ok(place.cut_out(part, longest));
            }
            if place.ended.is_some() {
                return Err(Ended);
            }
            let left = give_up.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Ok(None);
            }
            let waited = self.shared.changed.wait_timeout(place, left);
            place = waited.map(|(place, _)| place).unwrap_or_else(|p| p.into_inner().0);
        }
    }

    /// Whether, `waited` after the frames were first asked for, every one
    /// that came had to be refused and none could be kept (row K5).
    pub fn none_usable(&self, waited: Duration) -> bool {
        let place = self.shared.place();
        waited >= STILL_SCREEN_WAIT && place.came == 0 && place.refused > 0
    }

    /// Why the receiving ended, if it ended because something went wrong.
    pub fn failure(&self) -> Option<String> {
        self.shared.place().ended.clone()?.err()
    }

    /// Where the stream stands, for a report: its state, the format it
    /// settled on, how many frames were refused, and how it ended if it has.
    pub fn standing(&self) -> String {
        let place = self.shared.place();
        let ended = match &place.ended {
            None => "still receiving".to_owned(),
            Some(Ok(())) => "ended".to_owned(),
            Some(Err(why)) => format!("ended with: {why}"),
        };
        let (state, format) = (&place.state, &place.format);
        format!("state {state:?}; format {format:?}; {} refused; {ended}", place.refused)
    }
}

impl Drop for Frames {
    fn drop(&mut self) {
        let _ = self.stop.send(());
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// The pixel layouts asked for: four bytes a pixel, the fourth unused.
fn layout_of(format: VideoFormat) -> Option<Layout> {
    match format {
        VideoFormat::BGRx | VideoFormat::BGRA => Some(Layout::Bgrx),
        VideoFormat::RGBx | VideoFormat::RGBA => Some(Layout::Rgbx),
        _ => None,
    }
}

/// What the receiving thread keeps between frames.
struct Seen {
    format: VideoInfoRaw,
    shared: Arc<Shared>,
}

/// Runs until told to stop or the stream ends. Mutates: this is the thread
/// that talks to PipeWire.
fn receive(
    handle: OwnedFd,
    stream_id: u32,
    shared: &Arc<Shared>,
    stopped: pw::channel::Receiver<()>,
) -> Result<(), String> {
    let failed = |e: pw::Error| e.to_string();
    pw::init();
    let mainloop = pw::main_loop::MainLoopRc::new(None).map_err(failed)?;
    let context = pw::context::ContextRc::new(&mainloop, None).map_err(failed)?;
    let core = context.connect_fd_rc(handle, None).map_err(failed)?;
    let for_stop = mainloop.clone();
    let _stopping = stopped.attach(mainloop.loop_(), move |()| for_stop.quit());
    let stream =
        pw::stream::StreamBox::new(&core, "shitty-screen-share", what_we_are()).map_err(failed)?;
    let for_end = mainloop.clone();
    let seen = Seen { format: VideoInfoRaw::default(), shared: shared.clone() };
    let _listener = stream
        .add_local_listener_with_user_data(seen)
        .state_changed(move |_, seen, was, now| {
            seen.shared.place().state = format!("{now:?}");
            if is_over(&was, &now) {
                for_end.quit();
            }
        })
        .param_changed(|_, seen, id, param| note_format(seen, id, param))
        .process(take_frame)
        .register()
        .map_err(failed)?;
    let wanted = wanted_formats();
    let mut params = [Pod::from_bytes(&wanted).ok_or("the wanted formats could not be written")?];
    let flags = pw::stream::StreamFlags::AUTOCONNECT | pw::stream::StreamFlags::MAP_BUFFERS;
    stream
        .connect(pw::spa::utils::Direction::Input, Some(stream_id), flags, &mut params)
        .map_err(failed)?;
    mainloop.run();
    let state = shared.place().state.clone();
    if state.starts_with("Error") { Err(state) } else { Ok(()) }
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
/// The owner's probe showed KDE pausing the stream when the session is
/// closed (rulings log O3, line P7). [ASSUMED] That KDE pauses a running
/// stream for no other reason; if it does, the session ends, which is the
/// safe side.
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
    let (format, size) = (seen.format.format(), seen.format.size());
    seen.shared.place().format = format!("{format:?} {}x{}", size.width, size.height);
}

/// Takes one frame from the stream and keeps it, whole, in place of the
/// one kept before; or refuses it. The copy is made into the room the
/// last frame used, so nothing is asked of the memory but the copying.
fn take_frame(stream: &pw::stream::Stream, seen: &mut Seen) {
    let Some(mut buffer) = stream.dequeue_buffer() else { return };
    let Some(data) = buffer.datas_mut().first_mut() else { return };
    let chunk = data.chunk();
    let (offset, size) = (chunk.offset() as usize, chunk.size() as usize);
    // A buffer that carries no picture (only news of the pointer, say) is
    // not a frame at all: neither taken nor counted as refused.
    if size == 0 || chunk.flags().contains(ChunkFlags::CORRUPTED) {
        return;
    }
    let row_length = usize::try_from(chunk.stride()).unwrap_or(0);
    let size_said = (seen.format.size().width, seen.format.size().height);
    let usable = layout_of(seen.format.format()).and_then(|layout| {
        let rows = data.data()?.get(offset..offset.checked_add(size)?)?;
        rows_fit(size_said, row_length, rows.len()).ok()?;
        Some((layout, rows))
    });
    let mut place = seen.shared.place();
    match usable {
        Some((layout, rows)) => {
            place.rows.clear();
            place.rows.extend_from_slice(rows);
            (place.row_length, place.size, place.layout) = (row_length, size_said, Some(layout));
            place.came += 1;
        }
        None => place.refused = place.refused.saturating_add(1),
    }
    drop(place);
    seen.shared.changed.notify_all();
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
