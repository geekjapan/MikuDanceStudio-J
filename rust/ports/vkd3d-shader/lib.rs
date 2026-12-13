#![allow(clippy::missing_safety_doc)]
#![allow(dead_code)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(unsafe_op_in_unsafe_fn)]
#![allow(unused_assignments)]
#![allow(unused_mut)]

#[macro_use]
extern crate c2rust_bitfields;
extern crate libc;

mod c2rust_stable_varargs;
pub mod src {
pub mod vkd3d_common {
pub mod blob;
pub mod debug;
pub mod error;
pub mod memory;
pub mod utf8;
} // mod vkd3d_common
pub mod vkd3d_shader {
pub mod checksum;
pub mod d3d_asm;
pub mod d3dbc;
pub mod dxbc;
pub mod dxil;
pub mod fx;
pub mod glsl;
pub mod hlsl;
pub mod hlsl_codegen;
pub mod hlsl_constant_ops;
pub mod hlsl_tab;
pub mod hlsl_yy;
pub mod ir;
pub mod msl;
pub mod preproc_tab;
pub mod preproc_yy;
pub mod spirv;
pub mod tpf;
pub mod vkd3d_shader_main;
} // mod vkd3d_shader
} // mod src

// FFI の生ポインターは参照を作らずに検査する。const と mut の区別を保ち、
// 呼び出し側での別名参照やライフタイムに関する前提を変えない。
trait RequiredPointer: Copy {
    fn checked(self) -> Option<Self>;
}

impl<T> RequiredPointer for *mut T {
    #[inline]
    fn checked(self) -> Option<Self> {
        core::ptr::NonNull::new(self).map(core::ptr::NonNull::as_ptr)
    }
}

impl<T> RequiredPointer for *const T {
    #[inline]
    fn checked(self) -> Option<Self> {
        core::ptr::NonNull::new(self.cast_mut()).map(|ptr| ptr.as_ptr().cast_const())
    }
}

#[inline]
fn required<P: RequiredPointer>(ptr: P) -> P {
    ptr.checked().expect("vkd3d: required internal pointer was null")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn required_pointer_keeps_the_original_address() {
        let mut value = 7;
        let ptr = &raw mut value;
        assert_eq!(required(ptr), ptr);
        assert_eq!(required(ptr.cast_const()), ptr.cast_const());
        assert_eq!(core::ptr::null::<u32>().checked(), None);
        assert_eq!(core::ptr::null_mut::<u32>().checked(), None);
    }

    #[test]
    #[should_panic(expected = "required internal pointer was null")]
    fn null_fails_before_access() {
        required(core::ptr::null_mut::<i32>());
    }
}
