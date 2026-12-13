use crate::model::{Model, camera};
use renderer::render::pixel;
use std::sync::mpsc::{self, Receiver, Sender};

pub struct Frame {
    pub version: u64,
    pub width: u16,
    pub samples: u32,
    pub rgba: Vec<u8>,
}
pub fn start() -> (Sender<(u64, Model)>, Receiver<Frame>) {
    let (request, jobs) = mpsc::channel::<(u64, Model)>();
    let (output, frames) = mpsc::channel();
    std::thread::spawn(move || {
        let camera = camera();
        let mut job = jobs.recv().ok();
        'jobs: while let Some((version, model)) = job {
            let scene = model.scene();
            for (width, n) in [(144u32, 1), (432, 1), (1080, 1), (1080, 2)] {
                let height = width * 2 / 3;
                let mut rgba = Vec::with_capacity((width * height * 4) as usize);
                for y in 0..height {
                    // Finish tiny previews even during continuous input to avoid starvation.
                    if width > 144 {
                        match jobs.try_recv() {
                            Ok(next) => {
                                job = Some(jobs.try_iter().last().unwrap_or(next));
                                continue 'jobs;
                            }
                            Err(mpsc::TryRecvError::Disconnected) => return,
                            Err(mpsc::TryRecvError::Empty) => {}
                        }
                    }
                    for x in 0..width {
                        rgba.extend_from_slice(&pixel(&camera, &scene, width, height, x, y, n));
                        rgba.push(255);
                    }
                }
                if output
                    .send(Frame {
                        version,
                        width: width as u16,
                        samples: n * n,
                        rgba,
                    })
                    .is_err()
                {
                    return;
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
    let mut changed = Model::default();
    changed.power = [0., 0.];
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
    for (width, samples) in [(144, 1), (432, 1), (1080, 1), (1080, 4)] {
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
