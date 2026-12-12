//! P1 の math.h と det_math.h の呼び分けを再現する。

#![forbid(unsafe_code)]

macro_rules! operation {
    ($name:ident, $method:ident $(, $arg:ident)*) => {
        pub fn $name(x: f32, $($arg: f32),*) -> f32 {
            #[cfg(feature = "det-math")]
            { f64::from(x).$method($(f64::from($arg)),*) as f32 }
            #[cfg(not(feature = "det-math"))]
            { x.$method($($arg),*) }
        }
    };
}

operation!(sinf, sin);
operation!(cosf, cos);
operation!(acosf, acos);
operation!(atan2f, atan2, x_coord);
operation!(powf, powf, exponent);
