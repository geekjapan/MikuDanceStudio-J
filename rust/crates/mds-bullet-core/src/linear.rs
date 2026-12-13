//! Altered Rust translation of Bullet 2.75 LinearMath inline methods.
//! See mds-bullet/src/core/mod.rs for the retained zlib notice.
use crate::math::{Basis, Quat, Vec3};
use mds_crtmath::{acosf, asinf, atan2f, cosf, powf, sinf};
use std::f32::consts::{FRAC_PI_2, PI};

impl Quat {
    pub fn from_euler_zyx(yaw: f32, pitch: f32, roll: f32) -> Self {
        let [cy, cp, cr] = [yaw, pitch, roll].map(|a| cosf(a * 0.5));
        let [sy, sp, sr] = [yaw, pitch, roll].map(|a| sinf(a * 0.5));
        Self([
            sr * cp * cy - cr * sp * sy,
            cr * sp * cy + sr * cp * sy,
            cr * cp * sy - sr * sp * cy,
            cr * cp * cy + sr * sp * sy,
        ])
    }

    pub fn dot(self, q: Self) -> f32 {
        let [x, y, z, w] = self.0;
        let [a, b, c, d] = q.0;
        x * a + y * b + z * c + w * d
    }

    pub fn angle(self, q: Self) -> f32 {
        acosf(self.dot(q) / (self.length2() * q.length2()).sqrt())
    }

    pub fn rotation_angle(self) -> f32 {
        2. * acosf(self.0[3])
    }

    pub fn axis(self) -> Vec3 {
        let [x, y, z, w] = self.0;
        let d = 1. - powf(w, 2.);
        if d < 10. * f32::EPSILON {
            return Vec3([1., 0., 0.]);
        }
        Vec3([x, y, z].map(|v| v / d.sqrt()))
    }

    fn distances(self, q: Self) -> (f32, f32) {
        let diff = Self(std::array::from_fn(|i| self.0[i] - q.0[i]));
        let sum = Self(std::array::from_fn(|i| self.0[i] + q.0[i]));
        (diff.length2(), sum.length2())
    }

    pub fn nearest(self, q: Self) -> Self {
        let (a, b) = self.distances(q);
        if a < b {
            q
        } else {
            Self(q.0.map(|x| -x))
        }
    }

    pub fn farthest(self, q: Self) -> Self {
        let (a, b) = self.distances(q);
        if a > b {
            q
        } else {
            Self(q.0.map(|x| -x))
        }
    }

    /// 2.75 では補間前に符号を反転しない。短い弧を選ぶ場合は nearest を先に呼ぶ。
    pub fn slerp(self, q: Self, t: f32) -> Self {
        let theta = self.angle(q);
        if theta == 0. {
            return self;
        }
        let d = 1. / sinf(theta);
        let a = sinf((1. - t) * theta);
        let b = sinf(t * theta);
        Self(std::array::from_fn(|i| (self.0[i] * a + q.0[i] * b) * d))
    }
}

impl Basis {
    /// btMatrix3x3::setEulerZYX の引数順は X, Y, Z。
    pub fn from_euler_zyx(x: f32, y: f32, z: f32) -> Self {
        let [ci, cj, ch] = [x, y, z].map(cosf);
        let [si, sj, sh] = [x, y, z].map(sinf);
        let (cc, cs, sc, ss) = (ci * ch, ci * sh, si * ch, si * sh);
        Self([
            [cj * ch, sj * sc - cs, sj * cc + ss],
            [cj * sh, sj * ss + cc, sj * cs - sc],
            [-sj, cj * si, cj * ci],
        ])
    }

    /// [yaw, pitch, roll]。特異点での角度補正は getEulerZYX と異なる。
    pub fn euler_ypr(self) -> [f32; 3] {
        let [[a, _, _], [b, _, _], [c, d, e]] = self.0;
        let pitch = asinf(-c);
        let adjust = |v: f32| {
            if pitch.abs() == FRAC_PI_2 {
                if v > 0. {
                    v - PI
                } else {
                    v + PI
                }
            } else {
                v
            }
        };
        [adjust(atan2f(b, a)), pitch, adjust(atan2f(d, e))]
    }

    /// [yaw, pitch, roll] の 2 解を btMatrix3x3::getEulerZYX の順で返す。
    pub fn euler_zyx(self) -> [[f32; 3]; 2] {
        let [[a, _, z], [b, _, _], [c, d, e]] = self.0;
        if c.abs() >= 1. {
            let pitch = FRAC_PI_2.copysign(c);
            return [[0., pitch, FRAC_PI_2 + atan2f(a, z)]; 2];
        }
        let first = -asinf(c);
        [first, PI - first].map(|pitch| {
            let cos = cosf(pitch);
            [atan2f(b / cos, a / cos), pitch, atan2f(d / cos, e / cos)]
        })
    }
}
