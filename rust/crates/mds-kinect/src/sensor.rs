//! What a running capture reads from DxOpenNI.dll each frame, behind one
//! trait so the application drives a [`Fake`] the same way as the device:
//! `OpenNIIsTracking`, `OpenNIGetSkeltonJointPosition`, `OpenNIDrawDepthMap`
//! and `OpenNIClean` (`src/app/frame_driver.cpp` 444-458,
//! `src/app/oni_skeleton_pump.cpp`, `src/app/oni_kinect.cpp`
//! `DisableKinect`).

use std::sync::{Arc, Mutex, MutexGuard};

use crate::joints::{JOINT_COUNT, LOST};
use crate::session::Version;

/// DxOpenNI のテクスチャからコピーした不透明な RGBA 画像。
pub struct DepthImage {
    pub size: [usize; 2],
    pub rgba: Vec<u8>,
}

/// # Safety
/// 成功した LockRect が返した画像をアンロックする前に呼ぶ。
/// bits から各行の width × 4 バイトが読み取れること。
#[cfg(any(test, all(windows, feature = "dxopenni")))]
pub(crate) unsafe fn copy_surface(
    bits: *const u8,
    pitch: i32,
    width: usize,
    height: usize,
    bgra: bool,
) -> Option<DepthImage> {
    let pitch = usize::try_from(pitch).ok()?;
    let row = width.checked_mul(4)?;
    if bits.is_null()
        || width == 0
        || height == 0
        || row > pitch
        || pitch.checked_mul(height)? > isize::MAX as usize
    {
        return None;
    }
    let mut rgba = Vec::new();
    rgba.try_reserve_exact(row * height).ok()?;
    for y in 0..height {
        let bytes = unsafe { std::slice::from_raw_parts(bits.add(y * pitch), row) };
        rgba.extend_from_slice(bytes);
    }
    for pixel in rgba.chunks_exact_mut(4) {
        if bgra {
            pixel.swap(0, 2);
        }
        pixel[3] = 255;
    }
    Some(DepthImage {
        size: [width, height],
        rgba,
    })
}

/// A started sensor or `.oni` player.
pub trait Sensor: Send {
    /// `OpenNIGetVersion`, read when the session started.
    fn version(&self) -> Version;
    /// `OpenNIIsTracking`.
    fn is_tracking(&mut self) -> bool;
    /// Whether the input is over: it tracks nobody any more. A device does not say.
    fn ended(&self) -> bool {
        false
    }
    /// `OpenNIGetSkeltonJointPosition(id, slot)`.
    fn joint(&mut self, id: i32, slot: &mut [f32; 3]);
    /// `OpenNIDrawDepthMap`.
    fn draw_depth_map(&mut self, draw: bool);
    /// デバイスのテクスチャを持たない場合は何も表示しない。
    fn depth_image(&mut self) -> Option<DepthImage> {
        None
    }
    /// `OpenNIClean`.
    fn stop(self: Box<Self>);
}

#[cfg(all(windows, feature = "dxopenni"))]
impl Sensor for crate::dll::OpenNi {
    fn version(&self) -> Version {
        self.version
    }
    fn is_tracking(&mut self) -> bool {
        crate::dll::OpenNi::is_tracking(self)
    }
    fn joint(&mut self, id: i32, slot: &mut [f32; 3]) {
        crate::dll::OpenNi::joint(self, id, slot)
    }
    fn draw_depth_map(&mut self, draw: bool) {
        crate::dll::OpenNi::draw_depth_map(self, draw)
    }
    fn stop(self: Box<Self>) {
        crate::dll::OpenNi::stop(*self)
    }
}

/// What a [`Fake`] answers and what it was asked, shared with its [`FakeHandle`].
#[derive(Clone, Debug, PartialEq)]
pub struct FakeState {
    pub tracking: bool,
    /// The position of each OpenNI joint id; every id starts lost.
    pub joints: [[f32; 3]; JOINT_COUNT],
    /// The ids read since the last [`FakeHandle::take_reads`].
    pub reads: Vec<i32>,
    /// The last `OpenNIDrawDepthMap` argument.
    pub depth_map: Option<bool>,
    pub depth_reads: usize,
    pub stopped: bool,
}

/// A sensor without a device, for tests.
pub struct Fake {
    version: Version,
    handle: FakeHandle,
}

/// The test's side of a [`Fake`].
#[derive(Clone)]
pub struct FakeHandle(Arc<Mutex<FakeState>>);

impl Fake {
    /// A fake that tracks a performer whose every joint is lost.
    pub fn start(version: Version) -> (Box<dyn Sensor>, FakeHandle) {
        let handle = FakeHandle(Arc::new(Mutex::new(FakeState {
            tracking: true,
            joints: [[0.0, LOST, 0.0]; JOINT_COUNT],
            reads: Vec::new(),
            depth_map: None,
            depth_reads: 0,
            stopped: false,
        })));
        (
            Box::new(Fake {
                version,
                handle: handle.clone(),
            }),
            handle,
        )
    }
}

impl FakeHandle {
    pub fn state(&self) -> MutexGuard<'_, FakeState> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn take_reads(&self) -> Vec<i32> {
        std::mem::take(&mut self.state().reads)
    }
}

impl Sensor for Fake {
    fn version(&self) -> Version {
        self.version
    }
    fn is_tracking(&mut self) -> bool {
        self.handle.state().tracking
    }
    fn joint(&mut self, id: i32, slot: &mut [f32; 3]) {
        let mut s = self.handle.state();
        s.reads.push(id);
        if let Some(p) = usize::try_from(id).ok().and_then(|i| s.joints.get(i)) {
            *slot = *p;
        }
    }
    fn draw_depth_map(&mut self, draw: bool) {
        self.handle.state().depth_map = Some(draw);
    }
    fn depth_image(&mut self) -> Option<DepthImage> {
        self.handle.state().depth_reads += 1;
        None
    }
    fn stop(self: Box<Self>) {
        self.handle.state().stopped = true;
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn depth_pixels_skip_padding_and_ignore_alpha() {
        let bytes = [1u8, 2, 3, 0, 99, 99, 99, 99, 4, 5, 6, 7];
        for (bgra, expected) in [
            (true, [3, 2, 1, 255, 6, 5, 4, 255]),
            (false, [1, 2, 3, 255, 4, 5, 6, 255]),
        ] {
            // 最終行の後にパディングを置かない。
            let image = unsafe { super::copy_surface(bytes.as_ptr(), 8, 1, 2, bgra) }.unwrap();
            assert_eq!(image.size, [1, 2]);
            assert_eq!(image.rgba, expected);
        }
    }

    #[test]
    fn invalid_depth_layout_does_not_read_the_buffer() {
        let bytes = [0u8; 4];
        for (pitch, width, height) in [
            (-4, 1, 1),
            (0, 1, 1),
            (3, 1, 1),
            (4, 0, 1),
            (4, 1, 0),
            (4, usize::MAX, 1),
            (4, 1, usize::MAX),
        ] {
            assert!(
                unsafe { super::copy_surface(bytes.as_ptr(), pitch, width, height, true) }
                    .is_none()
            );
        }
        assert!(unsafe { super::copy_surface(std::ptr::null(), 4, 1, 1, true) }.is_none());
    }

    use super::*;
    use crate::joints::{self, Joints, TrackedJoint};

    /// `CaptureSkeletonJoints`: ids 0..=17, then 18 and 19 from 1.40, 20..=22 for 1.50.
    #[test]
    fn a_fake_answers_the_ids_each_version_reads() {
        for (version, last) in [
            (Version::V130, 17),
            (Version::V140, 19),
            (Version::V150, 22),
        ] {
            let (mut sensor, handle) = Fake::start(version);
            handle.state().joints[0] = [1.0, 2.0, 3.0];
            let mut j = Joints::default();
            joints::capture(&mut j, u32::from(sensor.version().code()), |id, slot| {
                sensor.joint(id, slot)
            });
            assert_eq!(handle.take_reads(), (0..=last).collect::<Vec<_>>());
            assert_eq!(j[TrackedJoint::Center], [1.0, 2.0, 3.0]);
            assert_eq!(j[TrackedJoint::Neck][1], LOST);
            sensor.draw_depth_map(true);
            assert!(sensor.is_tracking());
            sensor.stop();
            assert!(handle.state().stopped && handle.state().depth_map == Some(true));
        }
    }
}
