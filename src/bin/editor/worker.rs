use crate::model::{Model, camera};
use renderer::render::pixel;
use std::sync::{
    Mutex,
    mpsc::{self, Receiver, Sender, TryRecvError},
};
use std::thread;

pub const PASSES: [(u32, u32); 3] = [(144, 1), (432, 1), (1080, 2)];

pub fn render_threads() -> usize {
    // Leave a logical CPU available for the window and input.
    thread::available_parallelism().map_or(1, |n| n.get().saturating_sub(1).clamp(1, 6))
}

pub struct Frame {
    pub version: u64,
    pub width: u16,
    pub samples: u32,
    pub rgba: Vec<u8>,
}

type Job = (u64, Model);
enum PassOutcome {
    Complete(Frame),
    Edit(Job),
    Closed,
}

fn render_pass(
    model: Model,
    version: u64,
    width: u32,
    n: u32,
    threads: usize,
    inbox: &mut Receiver<Job>,
) -> PassOutcome {
    let height = width * 2 / 3;
    let stride = width as usize * 4;
    let mut rgba = vec![0; stride * height as usize];
    let mut interrupt = None;
    // Only claiming a row needs a lock. Each thread traces its own slice of the image.
    let rows = rgba.chunks_exact_mut(stride).enumerate();
    let stop = &mut interrupt;
    let queue = Mutex::new(rows.take_while(move |_| {
        // Complete previews even during continuous dragging to avoid starvation.
        if width == PASSES[0].0 {
            return true;
        }
        match inbox.try_recv() {
            Ok(job) => *stop = Some(PassOutcome::Edit(job)),
            Err(TryRecvError::Disconnected) => *stop = Some(PassOutcome::Closed),
            Err(TryRecvError::Empty) => return true,
        }
        false
    }));
    thread::scope(|scope| {
        for _ in 0..threads {
            let queue = &queue;
            scope.spawn(move || {
                let camera = camera();
                let scene = model.scene();
                loop {
                    let next = queue.lock().unwrap().next();
                    let Some((y, row)) = next else { break };
                    for (x, dest) in row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                        dest[..3].copy_from_slice(&pixel(
                            &camera, &scene, width, height, x as u32, y as u32, n,
                        ));
                        dest[3] = 255;
                    }
                }
            });
        }
    });
    if let Some(reason) = interrupt {
        return reason;
    }
    PassOutcome::Complete(Frame {
        version,
        width: width as u16,
        samples: n * n,
        rgba,
    })
}

pub fn start() -> (Sender<(u64, Model)>, Receiver<Frame>) {
    let (request, mut jobs) = mpsc::channel::<Job>();
    let (output, frames) = mpsc::channel();
    thread::spawn(move || {
        let threads = render_threads();
        let mut job = jobs.recv().ok();
        'jobs: while let Some((version, model)) = job.take() {
            for (width, n) in PASSES {
                match render_pass(model, version, width, n, threads, &mut jobs) {
                    PassOutcome::Complete(frame) => {
                        if output.send(frame).is_err() {
                            return;
                        }
                    }
                    PassOutcome::Edit(next) => {
                        job = Some(jobs.try_iter().last().unwrap_or(next));
                        continue 'jobs;
                    }
                    PassOutcome::Closed => return,
                }
            }
            job = jobs.recv().ok();
        }
    });
    (request, frames)
}

#[test]
fn edits_interrupt_refinement() {
    let (send, recv) = start();
    send.send((1, Model::default())).unwrap();
    let first = recv.recv().unwrap();
    assert_eq!(first.width, 144);
    assert_eq!(first.rgba.len(), 144 * 96 * 4);
    let changed = Model {
        power: [0., 0.],
        ..Model::default()
    };
    send.send((2, changed)).unwrap();
    let next = recv.iter().find(|f| f.version == 2).unwrap();
    assert_eq!(next.samples, 1);
    assert_ne!(next.rgba, first.rgba);
}

#[test]
fn complete_render_matches_offline_sampler() {
    let (send, recv) = start();
    let model = Model::default();
    send.send((1, model)).unwrap();
    for (width, samples) in [(144, 1), (432, 1), (1080, 4)] {
        let frame = recv
            .recv_timeout(std::time::Duration::from_secs(120))
            .unwrap();
        assert_eq!((frame.width, frame.samples), (width, samples));
        if samples == 4 {
            let offset = (360 * 1080 + 540) * 4;
            assert_eq!(
                frame.rgba[offset..offset + 3],
                pixel(&camera(), &model.scene(), 1080, 720, 540, 360, 2)
            );
        }
    }
}

#[test]
fn cancelled_pass_does_not_publish_partial_rows() {
    let (send, mut recv) = mpsc::channel();
    let m = Model::default();
    send.send((2, m)).unwrap();
    assert!(matches!(
        render_pass(m, 1, 432, 1, 3, &mut recv),
        PassOutcome::Edit((2, _))
    ));
    drop(send);
    assert!(matches!(
        render_pass(m, 2, 432, 1, 3, &mut recv),
        PassOutcome::Closed
    ));
}

#[test]
fn parallel_rows_match_sequential_pixels() {
    let (_send, mut recv) = mpsc::channel();
    let m = Model::default();
    let PassOutcome::Complete(frame) = render_pass(m, 1, 99, 2, 4, &mut recv) else {
        panic!("unexpected cancellation")
    };
    let reference = renderer::render::render(&camera(), &m.scene(), 99, 66, 2);
    for (i, p) in frame.rgba.as_chunks::<4>().0.iter().enumerate() {
        assert_eq!(p[..3], reference.get_pixel(i as u32 % 99, i as u32 / 99));
        assert_eq!(p[3], 255);
    }
}
