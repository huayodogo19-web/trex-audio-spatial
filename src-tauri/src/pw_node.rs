use std::cell::UnsafeCell;
use std::io::Cursor;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};

use pipewire as pw;
use pw::context::ContextRc;
use pw::main_loop::MainLoopRc;
use pw::properties::properties;
use pw::spa;
use pw::stream::{StreamBox, StreamFlags};

use crate::dsp::chain::{ControlWorker, DspChain, RtUpdate, SharedDspState};
use crate::dsp::spatial::SofaBank;

const SAMPLE_RATE: u32 = 48_000;
const RING_FLOATS: usize = 16_384; // 8192 frames estereo (~170 ms max)
const RING_MASK: usize = RING_FLOATS - 1;
const MAX_QUEUED_FLOATS: usize = 4_096; // Tope de seguridad (~42 ms)

struct SpscRing {
    buf: UnsafeCell<Vec<f32>>,
    head: AtomicUsize,
    tail: AtomicUsize,
}

unsafe impl Send for SpscRing {}
unsafe impl Sync for SpscRing {}

impl SpscRing {
    fn new() -> Self {
        Self {
            buf: UnsafeCell::new(vec![0.0; RING_FLOATS]),
            head: AtomicUsize::new(0),
            tail: AtomicUsize::new(0),
        }
    }

    #[inline]
    fn push_stereo(&self, l: f32, r: f32) {
        let head = self.head.load(Ordering::Relaxed);
        let tail = self.tail.load(Ordering::Acquire);
        if head.wrapping_sub(tail) >= RING_FLOATS - 2 {
            return;
        }
        unsafe {
            let data = &mut *self.buf.get();
            data[head & RING_MASK] = l;
            data[head.wrapping_add(1) & RING_MASK] = r;
        }
        self.head.store(head.wrapping_add(2), Ordering::Release);
    }

    #[inline]
    fn available_frames(&self) -> usize {
        let head = self.head.load(Ordering::Acquire);
        let tail = self.tail.load(Ordering::Relaxed);
        head.wrapping_sub(tail) / 2
    }

    #[inline]
    fn drop_excess(&self) {
        let head = self.head.load(Ordering::Acquire);
        let tail = self.tail.load(Ordering::Relaxed);
        let queued = head.wrapping_sub(tail);
        if queued > MAX_QUEUED_FLOATS {
            let new_tail = head.wrapping_sub(MAX_QUEUED_FLOATS / 2) & !1;
            self.tail.store(new_tail, Ordering::Release);
        }
    }

    #[inline]
    fn pop_stereo(&self) -> (f32, f32) {
        let tail = self.tail.load(Ordering::Relaxed);
        let head = self.head.load(Ordering::Acquire);
        if head.wrapping_sub(tail) < 2 {
            return (0.0, 0.0);
        }
        let (l, r) = unsafe {
            let data = &*self.buf.get();
            (
                data[tail & RING_MASK],
                data[tail.wrapping_add(1) & RING_MASK],
            )
        };
        self.tail.store(tail.wrapping_add(2), Ordering::Release);
        (l, r)
    }
}

fn build_audio_format_pod(channels: u32) -> Vec<u8> {
    let obj = spa::pod::Object {
        type_: spa::sys::SPA_TYPE_OBJECT_Format,
        id: spa::sys::SPA_PARAM_EnumFormat,
        properties: vec![
            spa::pod::Property {
                key: spa::sys::SPA_FORMAT_mediaType,
                flags: spa::pod::PropertyFlags::empty(),
                value: spa::pod::Value::Id(spa::utils::Id(spa::sys::SPA_MEDIA_TYPE_audio)),
            },
            spa::pod::Property {
                key: spa::sys::SPA_FORMAT_mediaSubtype,
                flags: spa::pod::PropertyFlags::empty(),
                value: spa::pod::Value::Id(spa::utils::Id(spa::sys::SPA_MEDIA_SUBTYPE_raw)),
            },
            spa::pod::Property {
                key: spa::sys::SPA_FORMAT_AUDIO_format,
                flags: spa::pod::PropertyFlags::empty(),
                value: spa::pod::Value::Id(spa::utils::Id(spa::sys::SPA_AUDIO_FORMAT_F32_LE)),
            },
            spa::pod::Property {
                key: spa::sys::SPA_FORMAT_AUDIO_rate,
                flags: spa::pod::PropertyFlags::empty(),
                value: spa::pod::Value::Int(SAMPLE_RATE as i32),
            },
            spa::pod::Property {
                key: spa::sys::SPA_FORMAT_AUDIO_channels,
                flags: spa::pod::PropertyFlags::empty(),
                value: spa::pod::Value::Int(channels as i32),
            },
        ],
    };

    let (cursor, _) = spa::pod::serialize::PodSerializer::serialize(
        Cursor::new(Vec::new()),
        &spa::pod::Value::Object(obj),
    )
    .expect("No se pudo serializar formato de audio SPA");

    cursor.into_inner()
}

pub struct AudioEngineHandle {
    quit_tx: pw::channel::Sender<()>,
    thread: Option<JoinHandle<()>>,
    ctrl_worker: Option<ControlWorker>,
}

pub fn sanitize_quantum_frames(frames: u32) -> u32 {
    match frames {
        256 | 512 | 1024 => frames,
        _ => 512,
    }
}

impl AudioEngineHandle {
    pub fn start(shared: Arc<SharedDspState>) -> Self {
        Self::start_with_quantum(shared, 512)
    }

    pub fn start_with_quantum(shared: Arc<SharedDspState>, quantum_frames: u32) -> Self {
        let (quit_tx, quit_rx) = pw::channel::channel::<()>();
        let (ctrl_worker, update_rx, recycle_tx) =
            ControlWorker::spawn(SAMPLE_RATE as f32, shared.clone());
        let q = sanitize_quantum_frames(quantum_frames);

        let thread = thread::spawn(move || {
            if let Err(e) = run_pipewire_loop(shared, quit_rx, update_rx, recycle_tx, q) {
                eprintln!("[SpatialAudio] Error en motor PipeWire: {}", e);
            }
        });

        Self {
            quit_tx,
            thread: Some(thread),
            ctrl_worker: Some(ctrl_worker),
        }
    }

    pub fn stop(&mut self) {
        let _ = self.quit_tx.send(());
        if let Some(mut worker) = self.ctrl_worker.take() {
            worker.stop();
        }
        if let Some(handle) = self.thread.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for AudioEngineHandle {
    fn drop(&mut self) {
        self.stop();
    }
}

struct CaptureData {
    chain: DspChain,
    shared: Arc<SharedDspState>,
    ring: Arc<SpscRing>,
    update_rx: rtrb::Consumer<RtUpdate>,
    recycle_tx: rtrb::Producer<Box<SofaBank>>,
}

struct PlaybackData {
    ring: Arc<SpscRing>,
}

fn run_pipewire_loop(
    shared: Arc<SharedDspState>,
    quit_rx: pw::channel::Receiver<()>,
    update_rx: rtrb::Consumer<RtUpdate>,
    recycle_tx: rtrb::Producer<Box<SofaBank>>,
    quantum_frames: u32,
) -> Result<(), Box<dyn std::error::Error>> {
    pw::init();
    let latency_str = format!("{}/{}", sanitize_quantum_frames(quantum_frames), SAMPLE_RATE);

    let mainloop = MainLoopRc::new(None)?;
    let context = ContextRc::new(&mainloop, None)?;
    let core = context.connect_rc(None)?;

    let ml_quit = mainloop.clone();
    let _quit_attached = quit_rx.attach(mainloop.loop_(), move |_| {
        ml_quit.quit();
    });

    let ring = Arc::new(SpscRing::new());

    // 1. Dispositivo virtual de entrada 7.1 (aparece como salida en el sistema)
    let sink_props = properties! {
        "media.type" => "Audio",
        "media.class" => "Audio/Sink",
        "node.name" => "spatial_audio_71",
        "node.description" => "Spatial Audio 7.1",
        "node.group" => "spatial_audio_group",
        "node.link-group" => "spatial_audio_group",
        "node.virtual" => "true",
        "node.latency" => latency_str.as_str(),
        "audio.channels" => "8",
        "audio.position" => "FL,FR,FC,LFE,RL,RR,SL,SR",
    };

    let sink_stream = StreamBox::new(&core, "Spatial Audio 7.1", sink_props)?;
    let capture_data = CaptureData {
        chain: DspChain::new_rt(SAMPLE_RATE as f32),
        shared,
        ring: ring.clone(),
        update_rx,
        recycle_tx,
    };

    let _sink_listener = sink_stream
        .add_local_listener_with_user_data(capture_data)
        .process(|stream, data| {
            data.chain
                .poll_rt_updates(&data.shared, &mut data.update_rx, &mut data.recycle_tx);

            if let Some(mut buffer) = stream.dequeue_buffer() {
                let datas = buffer.datas_mut();
                if let Some(d) = datas.first_mut() {
                    let chunk = d.chunk();
                    let offset = chunk.offset() as usize;
                    let size = chunk.size() as usize;
                    if let Some(bytes) = d.data() {
                        let end = (offset + size).min(bytes.len());
                        if end > offset {
                            let slice = &bytes[offset..end];
                            for frame_bytes in slice.as_chunks::<32>().0 {
                                let mut ch = [0.0_f32; 8];
                                for (i, slot) in ch.iter_mut().enumerate() {
                                    let b = i * 4;
                                    *slot = f32::from_le_bytes([
                                        frame_bytes[b],
                                        frame_bytes[b + 1],
                                        frame_bytes[b + 2],
                                        frame_bytes[b + 3],
                                    ]);
                                }
                                let (l, r) = data.chain.process_frame(&ch);
                                data.ring.push_stereo(l, r);
                            }
                        }
                    }
                }
            }
        })
        .register()?;

    let sink_pod_bytes = build_audio_format_pod(8);
    let sink_pod = spa::pod::Pod::from_bytes(&sink_pod_bytes).unwrap();
    let mut sink_params = [sink_pod];
    sink_stream.connect(
        spa::utils::Direction::Input,
        None,
        StreamFlags::MAP_BUFFERS | StreamFlags::RT_PROCESS,
        &mut sink_params,
    )?;

    // 2. Flujo de salida estereo hacia tus audifonos fisicos
    let out_props = properties! {
        "media.type" => "Audio",
        "media.category" => "Playback",
        "media.role" => "DSP",
        "node.name" => "spatial_audio_out",
        "node.description" => "Spatial Audio Output",
        "node.group" => "spatial_audio_group",
        "node.link-group" => "spatial_audio_group",
        "node.passive" => "true",
        "node.latency" => latency_str.as_str(),
        "stream.dont-remix" => "true",
        "audio.channels" => "2",
        "audio.position" => "FL,FR",
    };

    let out_stream = StreamBox::new(&core, "Spatial Audio Out", out_props)?;
    let _out_listener = out_stream
        .add_local_listener_with_user_data(PlaybackData { ring })
        .process(|stream, data| {
            data.ring.drop_excess();

            if let Some(mut buffer) = stream.dequeue_buffer() {
                let datas = buffer.datas_mut();
                if let Some(d) = datas.first_mut() {
                    let stride = 8_usize; // 2 canales * 4 bytes (f32)
                    let mut written = 0_usize;

                    if let Some(slice) = d.data() {
                        let max_frames = slice.len() / stride;
                        let avail = data.ring.available_frames();
                        let n_frames = if avail > 0 {
                            avail.min(max_frames)
                        } else {
                            512.min(max_frames)
                        };

                        for i in 0..n_frames {
                            let (l, r) = data.ring.pop_stereo();
                            let b = i * stride;
                            slice[b..b + 4].copy_from_slice(&l.to_le_bytes());
                            slice[b + 4..b + 8].copy_from_slice(&r.to_le_bytes());
                        }
                        written = n_frames * stride;
                    }

                    let chunk = d.chunk_mut();
                    *chunk.offset_mut() = 0;
                    *chunk.stride_mut() = stride as i32;
                    *chunk.size_mut() = written as u32;
                }
            }
        })
        .register()?;

    let out_pod_bytes = build_audio_format_pod(2);
    let out_pod = spa::pod::Pod::from_bytes(&out_pod_bytes).unwrap();
    let mut out_params = [out_pod];
    out_stream.connect(
        spa::utils::Direction::Output,
        None,
        StreamFlags::AUTOCONNECT | StreamFlags::MAP_BUFFERS | StreamFlags::RT_PROCESS,
        &mut out_params,
    )?;

    mainloop.run();
    Ok(())
}
