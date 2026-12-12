use ::c2rust_bitfields;
unsafe extern "C" {
    unsafe fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    #[link_name = "c2rust_internal_varargs_vkd3d_debug_channel_printf"]
    unsafe fn vkd3d_debug_channel_printf(
        channel: *mut vkd3d_debug_channel,
        vkd3d_dbg_env_name: *const ::core::ffi::c_char,
        cls: vkd3d_debug_class,
        function: *const ::core::ffi::c_char,
        fmt: *const ::core::ffi::c_char,
        _: *const crate::c2rust_stable_varargs::Slot,
    );
    unsafe fn vkd3d_shader_free_shader_code(code: *mut vkd3d_shader_code);
    unsafe fn vsir_opcode_get_name(
        op: vkd3d_shader_opcode,
        error: *const ::core::ffi::c_char,
    ) -> *const ::core::ffi::c_char;
    unsafe fn vsir_register_type_get_name(
        r#type: vsir_register_type,
        error: *const ::core::ffi::c_char,
    ) -> *const ::core::ffi::c_char;
    unsafe fn vsir_data_type_get_name(
        t: vsir_data_type,
        error: *const ::core::ffi::c_char,
    ) -> *const ::core::ffi::c_char;
    unsafe fn vsir_denorm_mode_get_name(
        m: vkd3d_shader_denormal_mode,
        error: *const ::core::ffi::c_char,
    ) -> *const ::core::ffi::c_char;
    unsafe fn vsir_compile_info_init(
        vsir: *mut vsir_compile_info,
        vkd3d: *const vkd3d_shader_compile_info,
    );
    unsafe fn vkd3d_string_buffer_cleanup(buffer: *mut vkd3d_string_buffer);
    unsafe fn vkd3d_string_buffer_init(buffer: *mut vkd3d_string_buffer);
    unsafe fn vkd3d_string_buffer_clear(buffer: *mut vkd3d_string_buffer);
    unsafe fn vkd3d_string_buffer_print_f16(
        buffer: *mut vkd3d_string_buffer,
        f: uint16_t,
    ) -> ::core::ffi::c_int;
    unsafe fn vkd3d_string_buffer_print_f32(
        buffer: *mut vkd3d_string_buffer,
        f: ::core::ffi::c_float,
    ) -> ::core::ffi::c_int;
    unsafe fn vkd3d_string_buffer_print_f64(
        buffer: *mut vkd3d_string_buffer,
        d: ::core::ffi::c_double,
    ) -> ::core::ffi::c_int;
    #[link_name = "c2rust_internal_varargs_vkd3d_string_buffer_printf"]
    unsafe fn vkd3d_string_buffer_printf(
        buffer: *mut vkd3d_string_buffer,
        format: *const ::core::ffi::c_char,
        _: *const crate::c2rust_stable_varargs::Slot,
    ) -> ::core::ffi::c_int;
    unsafe fn vkd3d_shader_code_from_string_buffer(
        code: *mut vkd3d_shader_code,
        buffer: *mut vkd3d_string_buffer,
    );
    unsafe fn vkd3d_shader_message_context_cleanup(
        context: *mut vkd3d_shader_message_context,
    );
    unsafe fn vkd3d_shader_message_context_init(
        context: *mut vkd3d_shader_message_context,
        log_level: vkd3d_shader_log_level,
    );
}
pub type size_t = usize;
pub type int16_t = i16;
pub type int64_t = i64;
pub type uint8_t = u8;
pub type uint16_t = u16;
pub type uint32_t = u32;
pub type uint64_t = u64;
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_result(pub ::core::ffi::c_int);
impl vkd3d_result {
    pub const VKD3D_OK: Self = Self(0);
    pub const VKD3D_FALSE: Self = Self(1);
    pub const VKD3D_ERROR: Self = Self(-1);
    pub const VKD3D_ERROR_OUT_OF_MEMORY: Self = Self(-2);
    pub const VKD3D_ERROR_INVALID_ARGUMENT: Self = Self(-3);
    pub const VKD3D_ERROR_INVALID_SHADER: Self = Self(-4);
    pub const VKD3D_ERROR_NOT_IMPLEMENTED: Self = Self(-5);
    pub const VKD3D_ERROR_KEY_ALREADY_EXISTS: Self = Self(-6);
    pub const VKD3D_ERROR_NOT_FOUND: Self = Self(-7);
    pub const VKD3D_ERROR_MORE_DATA: Self = Self(-8);
    pub const VKD3D_RESULT_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_debug_class(pub ::core::ffi::c_uint);
impl vkd3d_debug_class {
    pub const VKD3D_DEBUG_CLASS_MESSAGE: Self = Self(0);
    pub const VKD3D_DEBUG_CLASS_ERR: Self = Self(1);
    pub const VKD3D_DEBUG_CLASS_FIXME: Self = Self(2);
    pub const VKD3D_DEBUG_CLASS_WARN: Self = Self(3);
    pub const VKD3D_DEBUG_CLASS_TRACE: Self = Self(4);
    pub const VKD3D_DEBUG_CLASS_INIT: Self = Self(7);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_debug_channel {
    pub flags: uint8_t,
    pub name: [::core::ffi::c_char; 15],
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_api_version(pub ::core::ffi::c_uint);
impl vkd3d_shader_api_version {
    pub const VKD3D_SHADER_API_VERSION_1_0: Self = Self(0);
    pub const VKD3D_SHADER_API_VERSION_1_1: Self = Self(1);
    pub const VKD3D_SHADER_API_VERSION_1_2: Self = Self(2);
    pub const VKD3D_SHADER_API_VERSION_1_3: Self = Self(3);
    pub const VKD3D_SHADER_API_VERSION_1_4: Self = Self(4);
    pub const VKD3D_SHADER_API_VERSION_1_5: Self = Self(5);
    pub const VKD3D_SHADER_API_VERSION_1_6: Self = Self(6);
    pub const VKD3D_SHADER_API_VERSION_1_7: Self = Self(7);
    pub const VKD3D_SHADER_API_VERSION_1_8: Self = Self(8);
    pub const VKD3D_SHADER_API_VERSION_1_9: Self = Self(9);
    pub const VKD3D_SHADER_API_VERSION_1_10: Self = Self(10);
    pub const VKD3D_SHADER_API_VERSION_1_11: Self = Self(11);
    pub const VKD3D_SHADER_API_VERSION_1_12: Self = Self(12);
    pub const VKD3D_SHADER_API_VERSION_1_13: Self = Self(13);
    pub const VKD3D_SHADER_API_VERSION_1_14: Self = Self(14);
    pub const VKD3D_SHADER_API_VERSION_1_15: Self = Self(15);
    pub const VKD3D_SHADER_API_VERSION_1_16: Self = Self(16);
    pub const VKD3D_SHADER_API_VERSION_1_17: Self = Self(17);
    pub const VKD3D_SHADER_API_VERSION_1_18: Self = Self(18);
    pub const VKD3D_SHADER_API_VERSION_1_19: Self = Self(19);
    pub const VKD3D_SHADER_API_VERSION_2_0: Self = Self(20);
    pub const VKD3D_SHADER_API_VERSION_2_1: Self = Self(21);
    pub const VKD3D_SHADER_API_VERSION_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_structure_type(pub ::core::ffi::c_uint);
impl vkd3d_shader_structure_type {
    pub const VKD3D_SHADER_STRUCTURE_TYPE_COMPILE_INFO: Self = Self(0);
    pub const VKD3D_SHADER_STRUCTURE_TYPE_INTERFACE_INFO: Self = Self(1);
    pub const VKD3D_SHADER_STRUCTURE_TYPE_SCAN_DESCRIPTOR_INFO: Self = Self(2);
    pub const VKD3D_SHADER_STRUCTURE_TYPE_SPIRV_DOMAIN_SHADER_TARGET_INFO: Self = Self(
        3,
    );
    pub const VKD3D_SHADER_STRUCTURE_TYPE_SPIRV_TARGET_INFO: Self = Self(4);
    pub const VKD3D_SHADER_STRUCTURE_TYPE_TRANSFORM_FEEDBACK_INFO: Self = Self(5);
    pub const VKD3D_SHADER_STRUCTURE_TYPE_HLSL_SOURCE_INFO: Self = Self(6);
    pub const VKD3D_SHADER_STRUCTURE_TYPE_PREPROCESS_INFO: Self = Self(7);
    pub const VKD3D_SHADER_STRUCTURE_TYPE_DESCRIPTOR_OFFSET_INFO: Self = Self(8);
    pub const VKD3D_SHADER_STRUCTURE_TYPE_SCAN_SIGNATURE_INFO: Self = Self(9);
    pub const VKD3D_SHADER_STRUCTURE_TYPE_VARYING_MAP_INFO: Self = Self(10);
    pub const VKD3D_SHADER_STRUCTURE_TYPE_SCAN_COMBINED_RESOURCE_SAMPLER_INFO: Self = Self(
        11,
    );
    pub const VKD3D_SHADER_STRUCTURE_TYPE_PARAMETER_INFO: Self = Self(12);
    pub const VKD3D_SHADER_STRUCTURE_TYPE_SCAN_HULL_SHADER_TESSELLATION_INFO: Self = Self(
        13,
    );
    pub const VKD3D_SHADER_STRUCTURE_TYPE_SCAN_THREAD_GROUP_SIZE_INFO: Self = Self(14);
    pub const VKD3D_SHADER_STRUCTURE_TYPE_D3DBC_SOURCE_INFO: Self = Self(15);
    pub const VKD3D_SHADER_STRUCTURE_TYPE_SCAN_DENORMAL_MODE_INFO: Self = Self(16);
    pub const VKD3D_SHADER_STRUCTURE_TYPE_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_compile_option_formatting_flags(pub ::core::ffi::c_uint);
impl vkd3d_shader_compile_option_formatting_flags {
    pub const VKD3D_SHADER_COMPILE_OPTION_FORMATTING_NONE: Self = Self(0);
    pub const VKD3D_SHADER_COMPILE_OPTION_FORMATTING_COLOUR: Self = Self(1);
    pub const VKD3D_SHADER_COMPILE_OPTION_FORMATTING_INDENT: Self = Self(2);
    pub const VKD3D_SHADER_COMPILE_OPTION_FORMATTING_OFFSETS: Self = Self(4);
    pub const VKD3D_SHADER_COMPILE_OPTION_FORMATTING_HEADER: Self = Self(8);
    pub const VKD3D_SHADER_COMPILE_OPTION_FORMATTING_RAW_IDS: Self = Self(16);
    pub const VKD3D_SHADER_COMPILE_OPTION_FORMATTING_IO_SIGNATURES: Self = Self(32);
    pub const VKD3D_SHADER_COMPILE_OPTION_FORMATTING_FLAGS_FORCE_32BIT: Self = Self(
        2147483647,
    );
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_compile_option_pack_matrix_order(pub ::core::ffi::c_uint);
impl vkd3d_shader_compile_option_pack_matrix_order {
    pub const VKD3D_SHADER_COMPILE_OPTION_PACK_MATRIX_ROW_MAJOR: Self = Self(1);
    pub const VKD3D_SHADER_COMPILE_OPTION_PACK_MATRIX_COLUMN_MAJOR: Self = Self(2);
    pub const VKD3D_SHADER_COMPILE_OPTION_PACK_MATRIX_ORDER_FORCE_32BIT: Self = Self(
        2147483647,
    );
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_compile_option_name(pub ::core::ffi::c_uint);
impl vkd3d_shader_compile_option_name {
    pub const VKD3D_SHADER_COMPILE_OPTION_STRIP_DEBUG: Self = Self(1);
    pub const VKD3D_SHADER_COMPILE_OPTION_BUFFER_UAV: Self = Self(2);
    pub const VKD3D_SHADER_COMPILE_OPTION_FORMATTING: Self = Self(3);
    pub const VKD3D_SHADER_COMPILE_OPTION_API_VERSION: Self = Self(4);
    pub const VKD3D_SHADER_COMPILE_OPTION_TYPED_UAV: Self = Self(5);
    pub const VKD3D_SHADER_COMPILE_OPTION_WRITE_TESS_GEOM_POINT_SIZE: Self = Self(6);
    pub const VKD3D_SHADER_COMPILE_OPTION_PACK_MATRIX_ORDER: Self = Self(7);
    pub const VKD3D_SHADER_COMPILE_OPTION_BACKWARD_COMPATIBILITY: Self = Self(8);
    pub const VKD3D_SHADER_COMPILE_OPTION_FRAGMENT_COORDINATE_ORIGIN: Self = Self(9);
    pub const VKD3D_SHADER_COMPILE_OPTION_FEATURE: Self = Self(10);
    pub const VKD3D_SHADER_COMPILE_OPTION_CHILD_EFFECT: Self = Self(11);
    pub const VKD3D_SHADER_COMPILE_OPTION_WARN_IMPLICIT_TRUNCATION: Self = Self(12);
    pub const VKD3D_SHADER_COMPILE_OPTION_INCLUDE_EMPTY_BUFFERS_IN_EFFECTS: Self = Self(
        13,
    );
    pub const VKD3D_SHADER_COMPILE_OPTION_DENORMAL_MODE_F16: Self = Self(14);
    pub const VKD3D_SHADER_COMPILE_OPTION_DENORMAL_MODE_F32: Self = Self(15);
    pub const VKD3D_SHADER_COMPILE_OPTION_DENORMAL_MODE_F64: Self = Self(16);
    pub const VKD3D_SHADER_COMPILE_OPTION_NAME_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_compile_option {
    pub name: vkd3d_shader_compile_option_name,
    pub value: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_code {
    pub code: *const ::core::ffi::c_void,
    pub size: size_t,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_descriptor_type(pub ::core::ffi::c_uint);
impl vkd3d_shader_descriptor_type {
    pub const VKD3D_SHADER_DESCRIPTOR_TYPE_SRV: Self = Self(0);
    pub const VKD3D_SHADER_DESCRIPTOR_TYPE_UAV: Self = Self(1);
    pub const VKD3D_SHADER_DESCRIPTOR_TYPE_CBV: Self = Self(2);
    pub const VKD3D_SHADER_DESCRIPTOR_TYPE_SAMPLER: Self = Self(3);
    pub const VKD3D_SHADER_DESCRIPTOR_TYPE_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_parameter_type(pub ::core::ffi::c_uint);
impl vkd3d_shader_parameter_type {
    pub const VKD3D_SHADER_PARAMETER_TYPE_UNKNOWN: Self = Self(0);
    pub const VKD3D_SHADER_PARAMETER_TYPE_IMMEDIATE_CONSTANT: Self = Self(1);
    pub const VKD3D_SHADER_PARAMETER_TYPE_SPECIALIZATION_CONSTANT: Self = Self(2);
    pub const VKD3D_SHADER_PARAMETER_TYPE_BUFFER: Self = Self(3);
    pub const VKD3D_SHADER_PARAMETER_TYPE_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_parameter_data_type(pub ::core::ffi::c_uint);
impl vkd3d_shader_parameter_data_type {
    pub const VKD3D_SHADER_PARAMETER_DATA_TYPE_UNKNOWN: Self = Self(0);
    pub const VKD3D_SHADER_PARAMETER_DATA_TYPE_UINT32: Self = Self(1);
    pub const VKD3D_SHADER_PARAMETER_DATA_TYPE_FLOAT32: Self = Self(2);
    pub const VKD3D_SHADER_PARAMETER_DATA_TYPE_FLOAT32_VEC4: Self = Self(3);
    pub const VKD3D_SHADER_PARAMETER_DATA_TYPE_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_parameter_name(pub ::core::ffi::c_uint);
impl vkd3d_shader_parameter_name {
    pub const VKD3D_SHADER_PARAMETER_NAME_UNKNOWN: Self = Self(0);
    pub const VKD3D_SHADER_PARAMETER_NAME_RASTERIZER_SAMPLE_COUNT: Self = Self(1);
    pub const VKD3D_SHADER_PARAMETER_NAME_ALPHA_TEST_FUNC: Self = Self(2);
    pub const VKD3D_SHADER_PARAMETER_NAME_ALPHA_TEST_REF: Self = Self(3);
    pub const VKD3D_SHADER_PARAMETER_NAME_FLAT_INTERPOLATION: Self = Self(4);
    pub const VKD3D_SHADER_PARAMETER_NAME_CLIP_PLANE_MASK: Self = Self(5);
    pub const VKD3D_SHADER_PARAMETER_NAME_CLIP_PLANE_0: Self = Self(6);
    pub const VKD3D_SHADER_PARAMETER_NAME_CLIP_PLANE_1: Self = Self(7);
    pub const VKD3D_SHADER_PARAMETER_NAME_CLIP_PLANE_2: Self = Self(8);
    pub const VKD3D_SHADER_PARAMETER_NAME_CLIP_PLANE_3: Self = Self(9);
    pub const VKD3D_SHADER_PARAMETER_NAME_CLIP_PLANE_4: Self = Self(10);
    pub const VKD3D_SHADER_PARAMETER_NAME_CLIP_PLANE_5: Self = Self(11);
    pub const VKD3D_SHADER_PARAMETER_NAME_CLIP_PLANE_6: Self = Self(12);
    pub const VKD3D_SHADER_PARAMETER_NAME_CLIP_PLANE_7: Self = Self(13);
    pub const VKD3D_SHADER_PARAMETER_NAME_POINT_SIZE: Self = Self(14);
    pub const VKD3D_SHADER_PARAMETER_NAME_POINT_SIZE_MIN: Self = Self(15);
    pub const VKD3D_SHADER_PARAMETER_NAME_POINT_SIZE_MAX: Self = Self(16);
    pub const VKD3D_SHADER_PARAMETER_NAME_POINT_SPRITE: Self = Self(17);
    pub const VKD3D_SHADER_PARAMETER_NAME_FOG_FRAGMENT_MODE: Self = Self(18);
    pub const VKD3D_SHADER_PARAMETER_NAME_FOG_COLOUR: Self = Self(19);
    pub const VKD3D_SHADER_PARAMETER_NAME_FOG_END: Self = Self(20);
    pub const VKD3D_SHADER_PARAMETER_NAME_FOG_SCALE: Self = Self(21);
    pub const VKD3D_SHADER_PARAMETER_NAME_FOG_SOURCE: Self = Self(22);
    pub const VKD3D_SHADER_PARAMETER_NAME_BUMP_MATRIX_0: Self = Self(23);
    pub const VKD3D_SHADER_PARAMETER_NAME_BUMP_MATRIX_1: Self = Self(24);
    pub const VKD3D_SHADER_PARAMETER_NAME_BUMP_MATRIX_2: Self = Self(25);
    pub const VKD3D_SHADER_PARAMETER_NAME_BUMP_MATRIX_3: Self = Self(26);
    pub const VKD3D_SHADER_PARAMETER_NAME_BUMP_MATRIX_4: Self = Self(27);
    pub const VKD3D_SHADER_PARAMETER_NAME_BUMP_MATRIX_5: Self = Self(28);
    pub const VKD3D_SHADER_PARAMETER_NAME_BUMP_LUMINANCE_SCALE_0: Self = Self(29);
    pub const VKD3D_SHADER_PARAMETER_NAME_BUMP_LUMINANCE_SCALE_1: Self = Self(30);
    pub const VKD3D_SHADER_PARAMETER_NAME_BUMP_LUMINANCE_SCALE_2: Self = Self(31);
    pub const VKD3D_SHADER_PARAMETER_NAME_BUMP_LUMINANCE_SCALE_3: Self = Self(32);
    pub const VKD3D_SHADER_PARAMETER_NAME_BUMP_LUMINANCE_SCALE_4: Self = Self(33);
    pub const VKD3D_SHADER_PARAMETER_NAME_BUMP_LUMINANCE_SCALE_5: Self = Self(34);
    pub const VKD3D_SHADER_PARAMETER_NAME_BUMP_LUMINANCE_OFFSET_0: Self = Self(35);
    pub const VKD3D_SHADER_PARAMETER_NAME_BUMP_LUMINANCE_OFFSET_1: Self = Self(36);
    pub const VKD3D_SHADER_PARAMETER_NAME_BUMP_LUMINANCE_OFFSET_2: Self = Self(37);
    pub const VKD3D_SHADER_PARAMETER_NAME_BUMP_LUMINANCE_OFFSET_3: Self = Self(38);
    pub const VKD3D_SHADER_PARAMETER_NAME_BUMP_LUMINANCE_OFFSET_4: Self = Self(39);
    pub const VKD3D_SHADER_PARAMETER_NAME_BUMP_LUMINANCE_OFFSET_5: Self = Self(40);
    pub const VKD3D_SHADER_PARAMETER_NAME_PROJECTED_TEXTURE_MASK: Self = Self(41);
    pub const VKD3D_SHADER_PARAMETER_NAME_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_parameter_immediate_constant1 {
    pub u: C2Rust_Unnamed,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2Rust_Unnamed {
    pub u32: uint32_t,
    pub f32: ::core::ffi::c_float,
    pub f32_vec4: [::core::ffi::c_float; 4],
    pub _pointer_pad: *mut ::core::ffi::c_void,
    pub _pad: [uint32_t; 4],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_parameter_specialization_constant {
    pub id: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_parameter_buffer {
    pub set: ::core::ffi::c_uint,
    pub binding: ::core::ffi::c_uint,
    pub offset: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_parameter1 {
    pub name: vkd3d_shader_parameter_name,
    pub r#type: vkd3d_shader_parameter_type,
    pub data_type: vkd3d_shader_parameter_data_type,
    pub u: C2Rust_Unnamed_0,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2Rust_Unnamed_0 {
    pub immediate_constant: vkd3d_shader_parameter_immediate_constant1,
    pub specialization_constant: vkd3d_shader_parameter_specialization_constant,
    pub buffer: vkd3d_shader_parameter_buffer,
    pub _pointer_pad: *mut ::core::ffi::c_void,
    pub _pad: [uint32_t; 4],
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_source_type(pub ::core::ffi::c_uint);
impl vkd3d_shader_source_type {
    pub const VKD3D_SHADER_SOURCE_NONE: Self = Self(0);
    pub const VKD3D_SHADER_SOURCE_DXBC_TPF: Self = Self(1);
    pub const VKD3D_SHADER_SOURCE_HLSL: Self = Self(2);
    pub const VKD3D_SHADER_SOURCE_D3D_BYTECODE: Self = Self(3);
    pub const VKD3D_SHADER_SOURCE_DXBC_DXIL: Self = Self(4);
    pub const VKD3D_SHADER_SOURCE_FX: Self = Self(5);
    pub const VKD3D_SHADER_SOURCE_TX: Self = Self(6);
    pub const VKD3D_SHADER_SOURCE_TYPE_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_target_type(pub ::core::ffi::c_uint);
impl vkd3d_shader_target_type {
    pub const VKD3D_SHADER_TARGET_NONE: Self = Self(0);
    pub const VKD3D_SHADER_TARGET_SPIRV_BINARY: Self = Self(1);
    pub const VKD3D_SHADER_TARGET_SPIRV_TEXT: Self = Self(2);
    pub const VKD3D_SHADER_TARGET_D3D_ASM: Self = Self(3);
    pub const VKD3D_SHADER_TARGET_D3D_BYTECODE: Self = Self(4);
    pub const VKD3D_SHADER_TARGET_DXBC_TPF: Self = Self(5);
    pub const VKD3D_SHADER_TARGET_GLSL: Self = Self(6);
    pub const VKD3D_SHADER_TARGET_FX: Self = Self(7);
    pub const VKD3D_SHADER_TARGET_MSL: Self = Self(8);
    pub const VKD3D_SHADER_TARGET_TYPE_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_log_level(pub ::core::ffi::c_uint);
impl vkd3d_shader_log_level {
    pub const VKD3D_SHADER_LOG_NONE: Self = Self(0);
    pub const VKD3D_SHADER_LOG_ERROR: Self = Self(1);
    pub const VKD3D_SHADER_LOG_WARNING: Self = Self(2);
    pub const VKD3D_SHADER_LOG_INFO: Self = Self(3);
    pub const VKD3D_SHADER_LOG_LEVEL_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_compile_info {
    pub r#type: vkd3d_shader_structure_type,
    pub next: *const ::core::ffi::c_void,
    pub source: vkd3d_shader_code,
    pub source_type: vkd3d_shader_source_type,
    pub target_type: vkd3d_shader_target_type,
    pub options: *const vkd3d_shader_compile_option,
    pub option_count: ::core::ffi::c_uint,
    pub log_level: vkd3d_shader_log_level,
    pub source_name: *const ::core::ffi::c_char,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_tessellator_output_primitive(pub ::core::ffi::c_uint);
impl vkd3d_shader_tessellator_output_primitive {
    pub const VKD3D_SHADER_TESSELLATOR_OUTPUT_POINT: Self = Self(1);
    pub const VKD3D_SHADER_TESSELLATOR_OUTPUT_LINE: Self = Self(2);
    pub const VKD3D_SHADER_TESSELLATOR_OUTPUT_TRIANGLE_CW: Self = Self(3);
    pub const VKD3D_SHADER_TESSELLATOR_OUTPUT_TRIANGLE_CCW: Self = Self(4);
    pub const VKD3D_SHADER_TESSELLATOR_OUTPUT_PRIMITIVE_FORCE_32BIT: Self = Self(
        2147483647,
    );
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_tessellator_partitioning(pub ::core::ffi::c_uint);
impl vkd3d_shader_tessellator_partitioning {
    pub const VKD3D_SHADER_TESSELLATOR_PARTITIONING_INTEGER: Self = Self(1);
    pub const VKD3D_SHADER_TESSELLATOR_PARTITIONING_POW2: Self = Self(2);
    pub const VKD3D_SHADER_TESSELLATOR_PARTITIONING_FRACTIONAL_ODD: Self = Self(3);
    pub const VKD3D_SHADER_TESSELLATOR_PARTITIONING_FRACTIONAL_EVEN: Self = Self(4);
    pub const VKD3D_SHADER_TESSELLATOR_PARTITIONING_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_resource_type(pub ::core::ffi::c_uint);
impl vkd3d_shader_resource_type {
    pub const VKD3D_SHADER_RESOURCE_NONE: Self = Self(0);
    pub const VKD3D_SHADER_RESOURCE_BUFFER: Self = Self(1);
    pub const VKD3D_SHADER_RESOURCE_TEXTURE_1D: Self = Self(2);
    pub const VKD3D_SHADER_RESOURCE_TEXTURE_2D: Self = Self(3);
    pub const VKD3D_SHADER_RESOURCE_TEXTURE_2DMS: Self = Self(4);
    pub const VKD3D_SHADER_RESOURCE_TEXTURE_3D: Self = Self(5);
    pub const VKD3D_SHADER_RESOURCE_TEXTURE_CUBE: Self = Self(6);
    pub const VKD3D_SHADER_RESOURCE_TEXTURE_1DARRAY: Self = Self(7);
    pub const VKD3D_SHADER_RESOURCE_TEXTURE_2DARRAY: Self = Self(8);
    pub const VKD3D_SHADER_RESOURCE_TEXTURE_2DMSARRAY: Self = Self(9);
    pub const VKD3D_SHADER_RESOURCE_TEXTURE_CUBEARRAY: Self = Self(10);
    pub const VKD3D_SHADER_RESOURCE_TYPE_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_denormal_mode(pub ::core::ffi::c_uint);
impl vkd3d_shader_denormal_mode {
    pub const VKD3D_SHADER_DENORMAL_MODE_ANY: Self = Self(0);
    pub const VKD3D_SHADER_DENORMAL_MODE_PRESERVE: Self = Self(1);
    pub const VKD3D_SHADER_DENORMAL_MODE_FLUSH_TO_ZERO: Self = Self(2);
    pub const VKD3D_SHADER_DENORMAL_MODE_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_component_type(pub ::core::ffi::c_uint);
impl vkd3d_shader_component_type {
    pub const VKD3D_SHADER_COMPONENT_VOID: Self = Self(0);
    pub const VKD3D_SHADER_COMPONENT_UINT: Self = Self(1);
    pub const VKD3D_SHADER_COMPONENT_INT: Self = Self(2);
    pub const VKD3D_SHADER_COMPONENT_FLOAT: Self = Self(3);
    pub const VKD3D_SHADER_COMPONENT_BOOL: Self = Self(4);
    pub const VKD3D_SHADER_COMPONENT_DOUBLE: Self = Self(5);
    pub const VKD3D_SHADER_COMPONENT_UINT64: Self = Self(6);
    pub const VKD3D_SHADER_COMPONENT_INT64: Self = Self(7);
    pub const VKD3D_SHADER_COMPONENT_FLOAT16: Self = Self(8);
    pub const VKD3D_SHADER_COMPONENT_UINT16: Self = Self(9);
    pub const VKD3D_SHADER_COMPONENT_INT16: Self = Self(10);
    pub const VKD3D_SHADER_COMPONENT_TYPE_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_sysval_semantic(pub ::core::ffi::c_uint);
impl vkd3d_shader_sysval_semantic {
    pub const VKD3D_SHADER_SV_NONE: Self = Self(0);
    pub const VKD3D_SHADER_SV_POSITION: Self = Self(1);
    pub const VKD3D_SHADER_SV_CLIP_DISTANCE: Self = Self(2);
    pub const VKD3D_SHADER_SV_CULL_DISTANCE: Self = Self(3);
    pub const VKD3D_SHADER_SV_RENDER_TARGET_ARRAY_INDEX: Self = Self(4);
    pub const VKD3D_SHADER_SV_VIEWPORT_ARRAY_INDEX: Self = Self(5);
    pub const VKD3D_SHADER_SV_VERTEX_ID: Self = Self(6);
    pub const VKD3D_SHADER_SV_PRIMITIVE_ID: Self = Self(7);
    pub const VKD3D_SHADER_SV_INSTANCE_ID: Self = Self(8);
    pub const VKD3D_SHADER_SV_IS_FRONT_FACE: Self = Self(9);
    pub const VKD3D_SHADER_SV_SAMPLE_INDEX: Self = Self(10);
    pub const VKD3D_SHADER_SV_TESS_FACTOR_QUADEDGE: Self = Self(11);
    pub const VKD3D_SHADER_SV_TESS_FACTOR_QUADINT: Self = Self(12);
    pub const VKD3D_SHADER_SV_TESS_FACTOR_TRIEDGE: Self = Self(13);
    pub const VKD3D_SHADER_SV_TESS_FACTOR_TRIINT: Self = Self(14);
    pub const VKD3D_SHADER_SV_TESS_FACTOR_LINEDET: Self = Self(15);
    pub const VKD3D_SHADER_SV_TESS_FACTOR_LINEDEN: Self = Self(16);
    pub const VKD3D_SHADER_SV_TARGET: Self = Self(64);
    pub const VKD3D_SHADER_SV_DEPTH: Self = Self(65);
    pub const VKD3D_SHADER_SV_COVERAGE: Self = Self(66);
    pub const VKD3D_SHADER_SV_DEPTH_GREATER_EQUAL: Self = Self(67);
    pub const VKD3D_SHADER_SV_DEPTH_LESS_EQUAL: Self = Self(68);
    pub const VKD3D_SHADER_SV_STENCIL_REF: Self = Self(69);
    pub const VKD3D_SHADER_SYSVAL_SEMANTIC_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_minimum_precision(pub ::core::ffi::c_uint);
impl vkd3d_shader_minimum_precision {
    pub const VKD3D_SHADER_MINIMUM_PRECISION_NONE: Self = Self(0);
    pub const VKD3D_SHADER_MINIMUM_PRECISION_FLOAT_16: Self = Self(1);
    pub const VKD3D_SHADER_MINIMUM_PRECISION_FIXED_8_2: Self = Self(2);
    pub const VKD3D_SHADER_MINIMUM_PRECISION_INT_16: Self = Self(4);
    pub const VKD3D_SHADER_MINIMUM_PRECISION_UINT_16: Self = Self(5);
    pub const VKD3D_SHADER_MINIMUM_PRECISION_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_swizzle_component(pub ::core::ffi::c_uint);
impl vkd3d_shader_swizzle_component {
    pub const VKD3D_SHADER_SWIZZLE_X: Self = Self(0);
    pub const VKD3D_SHADER_SWIZZLE_Y: Self = Self(1);
    pub const VKD3D_SHADER_SWIZZLE_Z: Self = Self(2);
    pub const VKD3D_SHADER_SWIZZLE_W: Self = Self(3);
    pub const VKD3D_SHADER_SWIZZLE_COMPONENT_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_opcode(pub ::core::ffi::c_uint);
impl vkd3d_shader_opcode {
    pub const VSIR_OP_ABS: Self = Self(0);
    pub const VSIR_OP_ACOS: Self = Self(1);
    pub const VSIR_OP_ADD: Self = Self(2);
    pub const VSIR_OP_AND: Self = Self(3);
    pub const VSIR_OP_ASIN: Self = Self(4);
    pub const VSIR_OP_ATAN: Self = Self(5);
    pub const VSIR_OP_ATOMIC_AND: Self = Self(6);
    pub const VSIR_OP_ATOMIC_CMP_STORE: Self = Self(7);
    pub const VSIR_OP_ATOMIC_IADD: Self = Self(8);
    pub const VSIR_OP_ATOMIC_IMAX: Self = Self(9);
    pub const VSIR_OP_ATOMIC_IMIN: Self = Self(10);
    pub const VSIR_OP_ATOMIC_OR: Self = Self(11);
    pub const VSIR_OP_ATOMIC_UMAX: Self = Self(12);
    pub const VSIR_OP_ATOMIC_UMIN: Self = Self(13);
    pub const VSIR_OP_ATOMIC_XOR: Self = Self(14);
    pub const VSIR_OP_BEM: Self = Self(15);
    pub const VSIR_OP_BFI: Self = Self(16);
    pub const VSIR_OP_BFREV: Self = Self(17);
    pub const VSIR_OP_BRANCH: Self = Self(18);
    pub const VSIR_OP_BREAK: Self = Self(19);
    pub const VSIR_OP_BREAKC: Self = Self(20);
    pub const VSIR_OP_BREAKP: Self = Self(21);
    pub const VSIR_OP_BUFINFO: Self = Self(22);
    pub const VSIR_OP_CALL: Self = Self(23);
    pub const VSIR_OP_CALLNZ: Self = Self(24);
    pub const VSIR_OP_CASE: Self = Self(25);
    pub const VSIR_OP_CHECK_ACCESS_FULLY_MAPPED: Self = Self(26);
    pub const VSIR_OP_CMP: Self = Self(27);
    pub const VSIR_OP_CND: Self = Self(28);
    pub const VSIR_OP_CONTINUE: Self = Self(29);
    pub const VSIR_OP_CONTINUEP: Self = Self(30);
    pub const VSIR_OP_COS: Self = Self(31);
    pub const VSIR_OP_COUNTBITS: Self = Self(32);
    pub const VSIR_OP_CRS: Self = Self(33);
    pub const VSIR_OP_CUT: Self = Self(34);
    pub const VSIR_OP_CUT_STREAM: Self = Self(35);
    pub const VSIR_OP_DADD: Self = Self(36);
    pub const VSIR_OP_DCL: Self = Self(37);
    pub const VSIR_OP_DCL_CONSTANT_BUFFER: Self = Self(38);
    pub const VSIR_OP_DCL_FUNCTION_BODY: Self = Self(39);
    pub const VSIR_OP_DCL_FUNCTION_TABLE: Self = Self(40);
    pub const VSIR_OP_DCL_GLOBAL_FLAGS: Self = Self(41);
    pub const VSIR_OP_DCL_GS_INSTANCES: Self = Self(42);
    pub const VSIR_OP_DCL_HS_FORK_PHASE_INSTANCE_COUNT: Self = Self(43);
    pub const VSIR_OP_DCL_HS_JOIN_PHASE_INSTANCE_COUNT: Self = Self(44);
    pub const VSIR_OP_DCL_HS_MAX_TESSFACTOR: Self = Self(45);
    pub const VSIR_OP_DCL_IMMEDIATE_CONSTANT_BUFFER: Self = Self(46);
    pub const VSIR_OP_DCL_INDEX_RANGE: Self = Self(47);
    pub const VSIR_OP_DCL_INDEXABLE_TEMP: Self = Self(48);
    pub const VSIR_OP_DCL_INPUT: Self = Self(49);
    pub const VSIR_OP_DCL_INPUT_CONTROL_POINT_COUNT: Self = Self(50);
    pub const VSIR_OP_DCL_INPUT_PRIMITIVE: Self = Self(51);
    pub const VSIR_OP_DCL_INPUT_PS: Self = Self(52);
    pub const VSIR_OP_DCL_INPUT_PS_SGV: Self = Self(53);
    pub const VSIR_OP_DCL_INPUT_PS_SIV: Self = Self(54);
    pub const VSIR_OP_DCL_INPUT_SGV: Self = Self(55);
    pub const VSIR_OP_DCL_INPUT_SIV: Self = Self(56);
    pub const VSIR_OP_DCL_INTERFACE: Self = Self(57);
    pub const VSIR_OP_DCL_OUTPUT: Self = Self(58);
    pub const VSIR_OP_DCL_OUTPUT_CONTROL_POINT_COUNT: Self = Self(59);
    pub const VSIR_OP_DCL_OUTPUT_SGV: Self = Self(60);
    pub const VSIR_OP_DCL_OUTPUT_SIV: Self = Self(61);
    pub const VSIR_OP_DCL_OUTPUT_TOPOLOGY: Self = Self(62);
    pub const VSIR_OP_DCL_RESOURCE_RAW: Self = Self(63);
    pub const VSIR_OP_DCL_RESOURCE_STRUCTURED: Self = Self(64);
    pub const VSIR_OP_DCL_SAMPLER: Self = Self(65);
    pub const VSIR_OP_DCL_STREAM: Self = Self(66);
    pub const VSIR_OP_DCL_TEMPS: Self = Self(67);
    pub const VSIR_OP_DCL_TESSELLATOR_DOMAIN: Self = Self(68);
    pub const VSIR_OP_DCL_TESSELLATOR_OUTPUT_PRIMITIVE: Self = Self(69);
    pub const VSIR_OP_DCL_TESSELLATOR_PARTITIONING: Self = Self(70);
    pub const VSIR_OP_DCL_TGSM_RAW: Self = Self(71);
    pub const VSIR_OP_DCL_TGSM_STRUCTURED: Self = Self(72);
    pub const VSIR_OP_DCL_THREAD_GROUP: Self = Self(73);
    pub const VSIR_OP_DCL_UAV_RAW: Self = Self(74);
    pub const VSIR_OP_DCL_UAV_STRUCTURED: Self = Self(75);
    pub const VSIR_OP_DCL_UAV_TYPED: Self = Self(76);
    pub const VSIR_OP_DCL_VERTICES_OUT: Self = Self(77);
    pub const VSIR_OP_DDIV: Self = Self(78);
    pub const VSIR_OP_DEF: Self = Self(79);
    pub const VSIR_OP_DEFAULT: Self = Self(80);
    pub const VSIR_OP_DEFB: Self = Self(81);
    pub const VSIR_OP_DEFI: Self = Self(82);
    pub const VSIR_OP_DEQO: Self = Self(83);
    pub const VSIR_OP_DFMA: Self = Self(84);
    pub const VSIR_OP_DGEO: Self = Self(85);
    pub const VSIR_OP_DISCARD: Self = Self(86);
    pub const VSIR_OP_DIV: Self = Self(87);
    pub const VSIR_OP_DLT: Self = Self(88);
    pub const VSIR_OP_DMAX: Self = Self(89);
    pub const VSIR_OP_DMIN: Self = Self(90);
    pub const VSIR_OP_DMOV: Self = Self(91);
    pub const VSIR_OP_DMOVC: Self = Self(92);
    pub const VSIR_OP_DMUL: Self = Self(93);
    pub const VSIR_OP_DNE: Self = Self(94);
    pub const VSIR_OP_DP2: Self = Self(95);
    pub const VSIR_OP_DP2ADD: Self = Self(96);
    pub const VSIR_OP_DP3: Self = Self(97);
    pub const VSIR_OP_DP4: Self = Self(98);
    pub const VSIR_OP_DRCP: Self = Self(99);
    pub const VSIR_OP_DST: Self = Self(100);
    pub const VSIR_OP_DSX: Self = Self(101);
    pub const VSIR_OP_DSX_COARSE: Self = Self(102);
    pub const VSIR_OP_DSX_FINE: Self = Self(103);
    pub const VSIR_OP_DSY: Self = Self(104);
    pub const VSIR_OP_DSY_COARSE: Self = Self(105);
    pub const VSIR_OP_DSY_FINE: Self = Self(106);
    pub const VSIR_OP_DTOF: Self = Self(107);
    pub const VSIR_OP_DTOI: Self = Self(108);
    pub const VSIR_OP_DTOU: Self = Self(109);
    pub const VSIR_OP_ELSE: Self = Self(110);
    pub const VSIR_OP_EMIT: Self = Self(111);
    pub const VSIR_OP_EMIT_STREAM: Self = Self(112);
    pub const VSIR_OP_ENDIF: Self = Self(113);
    pub const VSIR_OP_ENDLOOP: Self = Self(114);
    pub const VSIR_OP_ENDREP: Self = Self(115);
    pub const VSIR_OP_ENDSWITCH: Self = Self(116);
    pub const VSIR_OP_EQO: Self = Self(117);
    pub const VSIR_OP_EQU: Self = Self(118);
    pub const VSIR_OP_EVAL_CENTROID: Self = Self(119);
    pub const VSIR_OP_EVAL_SAMPLE_INDEX: Self = Self(120);
    pub const VSIR_OP_EXP: Self = Self(121);
    pub const VSIR_OP_EXPP: Self = Self(122);
    pub const VSIR_OP_F16TOF32: Self = Self(123);
    pub const VSIR_OP_F32TOF16: Self = Self(124);
    pub const VSIR_OP_FCALL: Self = Self(125);
    pub const VSIR_OP_FIRSTBIT_HI: Self = Self(126);
    pub const VSIR_OP_FIRSTBIT_LO: Self = Self(127);
    pub const VSIR_OP_FIRSTBIT_SHI: Self = Self(128);
    pub const VSIR_OP_FRC: Self = Self(129);
    pub const VSIR_OP_FREM: Self = Self(130);
    pub const VSIR_OP_FTOD: Self = Self(131);
    pub const VSIR_OP_FTOI: Self = Self(132);
    pub const VSIR_OP_FTOU: Self = Self(133);
    pub const VSIR_OP_GATHER4: Self = Self(134);
    pub const VSIR_OP_GATHER4_C: Self = Self(135);
    pub const VSIR_OP_GATHER4_C_S: Self = Self(136);
    pub const VSIR_OP_GATHER4_PO: Self = Self(137);
    pub const VSIR_OP_GATHER4_PO_C: Self = Self(138);
    pub const VSIR_OP_GATHER4_PO_C_S: Self = Self(139);
    pub const VSIR_OP_GATHER4_PO_S: Self = Self(140);
    pub const VSIR_OP_GATHER4_S: Self = Self(141);
    pub const VSIR_OP_GEO: Self = Self(142);
    pub const VSIR_OP_GEU: Self = Self(143);
    pub const VSIR_OP_HCOS: Self = Self(144);
    pub const VSIR_OP_HS_CONTROL_POINT_PHASE: Self = Self(145);
    pub const VSIR_OP_HS_DECLS: Self = Self(146);
    pub const VSIR_OP_HS_FORK_PHASE: Self = Self(147);
    pub const VSIR_OP_HS_JOIN_PHASE: Self = Self(148);
    pub const VSIR_OP_HSIN: Self = Self(149);
    pub const VSIR_OP_HTAN: Self = Self(150);
    pub const VSIR_OP_IADD: Self = Self(151);
    pub const VSIR_OP_IBFE: Self = Self(152);
    pub const VSIR_OP_IDIV: Self = Self(153);
    pub const VSIR_OP_IEQ: Self = Self(154);
    pub const VSIR_OP_IF: Self = Self(155);
    pub const VSIR_OP_IFC: Self = Self(156);
    pub const VSIR_OP_IGE: Self = Self(157);
    pub const VSIR_OP_ILOG2: Self = Self(158);
    pub const VSIR_OP_ILT: Self = Self(159);
    pub const VSIR_OP_IMAD: Self = Self(160);
    pub const VSIR_OP_IMAX: Self = Self(161);
    pub const VSIR_OP_IMIN: Self = Self(162);
    pub const VSIR_OP_IMM_ATOMIC_ALLOC: Self = Self(163);
    pub const VSIR_OP_IMM_ATOMIC_AND: Self = Self(164);
    pub const VSIR_OP_IMM_ATOMIC_CMP_EXCH: Self = Self(165);
    pub const VSIR_OP_IMM_ATOMIC_CONSUME: Self = Self(166);
    pub const VSIR_OP_IMM_ATOMIC_EXCH: Self = Self(167);
    pub const VSIR_OP_IMM_ATOMIC_IADD: Self = Self(168);
    pub const VSIR_OP_IMM_ATOMIC_IMAX: Self = Self(169);
    pub const VSIR_OP_IMM_ATOMIC_IMIN: Self = Self(170);
    pub const VSIR_OP_IMM_ATOMIC_OR: Self = Self(171);
    pub const VSIR_OP_IMM_ATOMIC_UMAX: Self = Self(172);
    pub const VSIR_OP_IMM_ATOMIC_UMIN: Self = Self(173);
    pub const VSIR_OP_IMM_ATOMIC_XOR: Self = Self(174);
    pub const VSIR_OP_IMUL: Self = Self(175);
    pub const VSIR_OP_IMUL_LOW: Self = Self(176);
    pub const VSIR_OP_INE: Self = Self(177);
    pub const VSIR_OP_INEG: Self = Self(178);
    pub const VSIR_OP_IREM: Self = Self(179);
    pub const VSIR_OP_ISFINITE: Self = Self(180);
    pub const VSIR_OP_ISHL: Self = Self(181);
    pub const VSIR_OP_ISHR: Self = Self(182);
    pub const VSIR_OP_ISINF: Self = Self(183);
    pub const VSIR_OP_ISNAN: Self = Self(184);
    pub const VSIR_OP_ITOD: Self = Self(185);
    pub const VSIR_OP_ITOF: Self = Self(186);
    pub const VSIR_OP_ITOI: Self = Self(187);
    pub const VSIR_OP_LABEL: Self = Self(188);
    pub const VSIR_OP_LD: Self = Self(189);
    pub const VSIR_OP_LD2DMS: Self = Self(190);
    pub const VSIR_OP_LD2DMS_S: Self = Self(191);
    pub const VSIR_OP_LD_RAW: Self = Self(192);
    pub const VSIR_OP_LD_RAW_S: Self = Self(193);
    pub const VSIR_OP_LD_S: Self = Self(194);
    pub const VSIR_OP_LD_STRUCTURED: Self = Self(195);
    pub const VSIR_OP_LD_STRUCTURED_S: Self = Self(196);
    pub const VSIR_OP_LD_UAV_TYPED: Self = Self(197);
    pub const VSIR_OP_LD_UAV_TYPED_S: Self = Self(198);
    pub const VSIR_OP_LIT: Self = Self(199);
    pub const VSIR_OP_LOD: Self = Self(200);
    pub const VSIR_OP_LOG: Self = Self(201);
    pub const VSIR_OP_LOGP: Self = Self(202);
    pub const VSIR_OP_LOOP: Self = Self(203);
    pub const VSIR_OP_LRP: Self = Self(204);
    pub const VSIR_OP_LTO: Self = Self(205);
    pub const VSIR_OP_LTU: Self = Self(206);
    pub const VSIR_OP_M3x2: Self = Self(207);
    pub const VSIR_OP_M3x3: Self = Self(208);
    pub const VSIR_OP_M3x4: Self = Self(209);
    pub const VSIR_OP_M4x3: Self = Self(210);
    pub const VSIR_OP_M4x4: Self = Self(211);
    pub const VSIR_OP_MAD: Self = Self(212);
    pub const VSIR_OP_MAX: Self = Self(213);
    pub const VSIR_OP_MIN: Self = Self(214);
    pub const VSIR_OP_MOV: Self = Self(215);
    pub const VSIR_OP_MOVA: Self = Self(216);
    pub const VSIR_OP_MOVC: Self = Self(217);
    pub const VSIR_OP_MSAD: Self = Self(218);
    pub const VSIR_OP_MUL: Self = Self(219);
    pub const VSIR_OP_NEG: Self = Self(220);
    pub const VSIR_OP_NEO: Self = Self(221);
    pub const VSIR_OP_NEU: Self = Self(222);
    pub const VSIR_OP_NOP: Self = Self(223);
    pub const VSIR_OP_NOT: Self = Self(224);
    pub const VSIR_OP_NRM: Self = Self(225);
    pub const VSIR_OP_OR: Self = Self(226);
    pub const VSIR_OP_ORD: Self = Self(227);
    pub const VSIR_OP_PHASE: Self = Self(228);
    pub const VSIR_OP_PHI: Self = Self(229);
    pub const VSIR_OP_POW: Self = Self(230);
    pub const VSIR_OP_QUAD_READ_ACROSS_D: Self = Self(231);
    pub const VSIR_OP_QUAD_READ_ACROSS_X: Self = Self(232);
    pub const VSIR_OP_QUAD_READ_ACROSS_Y: Self = Self(233);
    pub const VSIR_OP_QUAD_READ_LANE_AT: Self = Self(234);
    pub const VSIR_OP_RCP: Self = Self(235);
    pub const VSIR_OP_REP: Self = Self(236);
    pub const VSIR_OP_RESINFO: Self = Self(237);
    pub const VSIR_OP_RET: Self = Self(238);
    pub const VSIR_OP_RETP: Self = Self(239);
    pub const VSIR_OP_ROUND_NE: Self = Self(240);
    pub const VSIR_OP_ROUND_NI: Self = Self(241);
    pub const VSIR_OP_ROUND_PI: Self = Self(242);
    pub const VSIR_OP_ROUND_Z: Self = Self(243);
    pub const VSIR_OP_RSQ: Self = Self(244);
    pub const VSIR_OP_SAMPLE: Self = Self(245);
    pub const VSIR_OP_SAMPLE_B: Self = Self(246);
    pub const VSIR_OP_SAMPLE_B_CL_S: Self = Self(247);
    pub const VSIR_OP_SAMPLE_C: Self = Self(248);
    pub const VSIR_OP_SAMPLE_C_CL_S: Self = Self(249);
    pub const VSIR_OP_SAMPLE_C_LZ: Self = Self(250);
    pub const VSIR_OP_SAMPLE_C_LZ_S: Self = Self(251);
    pub const VSIR_OP_SAMPLE_CL_S: Self = Self(252);
    pub const VSIR_OP_SAMPLE_GRAD: Self = Self(253);
    pub const VSIR_OP_SAMPLE_GRAD_CL_S: Self = Self(254);
    pub const VSIR_OP_SAMPLE_INFO: Self = Self(255);
    pub const VSIR_OP_SAMPLE_LOD: Self = Self(256);
    pub const VSIR_OP_SAMPLE_LOD_S: Self = Self(257);
    pub const VSIR_OP_SAMPLE_POS: Self = Self(258);
    pub const VSIR_OP_SATURATE: Self = Self(259);
    pub const VSIR_OP_SETP: Self = Self(260);
    pub const VSIR_OP_SGE: Self = Self(261);
    pub const VSIR_OP_SGN: Self = Self(262);
    pub const VSIR_OP_SIN: Self = Self(263);
    pub const VSIR_OP_SINCOS: Self = Self(264);
    pub const VSIR_OP_SLT: Self = Self(265);
    pub const VSIR_OP_SQRT: Self = Self(266);
    pub const VSIR_OP_STORE_RAW: Self = Self(267);
    pub const VSIR_OP_STORE_STRUCTURED: Self = Self(268);
    pub const VSIR_OP_STORE_UAV_TYPED: Self = Self(269);
    pub const VSIR_OP_SUB: Self = Self(270);
    pub const VSIR_OP_SWAPC: Self = Self(271);
    pub const VSIR_OP_SWITCH: Self = Self(272);
    pub const VSIR_OP_SWITCH_MONOLITHIC: Self = Self(273);
    pub const VSIR_OP_SYNC: Self = Self(274);
    pub const VSIR_OP_TAN: Self = Self(275);
    pub const VSIR_OP_TEX: Self = Self(276);
    pub const VSIR_OP_TEXBEM: Self = Self(277);
    pub const VSIR_OP_TEXBEML: Self = Self(278);
    pub const VSIR_OP_TEXCOORD: Self = Self(279);
    pub const VSIR_OP_TEXCRD: Self = Self(280);
    pub const VSIR_OP_TEXDEPTH: Self = Self(281);
    pub const VSIR_OP_TEXDP3: Self = Self(282);
    pub const VSIR_OP_TEXDP3TEX: Self = Self(283);
    pub const VSIR_OP_TEXKILL: Self = Self(284);
    pub const VSIR_OP_TEXLD: Self = Self(285);
    pub const VSIR_OP_TEXLDD: Self = Self(286);
    pub const VSIR_OP_TEXLDL: Self = Self(287);
    pub const VSIR_OP_TEXM3x2DEPTH: Self = Self(288);
    pub const VSIR_OP_TEXM3x2PAD: Self = Self(289);
    pub const VSIR_OP_TEXM3x2TEX: Self = Self(290);
    pub const VSIR_OP_TEXM3x3: Self = Self(291);
    pub const VSIR_OP_TEXM3x3DIFF: Self = Self(292);
    pub const VSIR_OP_TEXM3x3PAD: Self = Self(293);
    pub const VSIR_OP_TEXM3x3SPEC: Self = Self(294);
    pub const VSIR_OP_TEXM3x3TEX: Self = Self(295);
    pub const VSIR_OP_TEXM3x3VSPEC: Self = Self(296);
    pub const VSIR_OP_TEXREG2AR: Self = Self(297);
    pub const VSIR_OP_TEXREG2GB: Self = Self(298);
    pub const VSIR_OP_TEXREG2RGB: Self = Self(299);
    pub const VSIR_OP_UBFE: Self = Self(300);
    pub const VSIR_OP_UDIV: Self = Self(301);
    pub const VSIR_OP_UDIV_SIMPLE: Self = Self(302);
    pub const VSIR_OP_UGE: Self = Self(303);
    pub const VSIR_OP_ULOG2: Self = Self(304);
    pub const VSIR_OP_ULT: Self = Self(305);
    pub const VSIR_OP_UMAX: Self = Self(306);
    pub const VSIR_OP_UMIN: Self = Self(307);
    pub const VSIR_OP_UMUL: Self = Self(308);
    pub const VSIR_OP_UNO: Self = Self(309);
    pub const VSIR_OP_UREM: Self = Self(310);
    pub const VSIR_OP_USHR: Self = Self(311);
    pub const VSIR_OP_UTOD: Self = Self(312);
    pub const VSIR_OP_UTOF: Self = Self(313);
    pub const VSIR_OP_UTOU: Self = Self(314);
    pub const VSIR_OP_WAVE_ACTIVE_ALL_EQUAL: Self = Self(315);
    pub const VSIR_OP_WAVE_ACTIVE_BALLOT: Self = Self(316);
    pub const VSIR_OP_WAVE_ACTIVE_BIT_AND: Self = Self(317);
    pub const VSIR_OP_WAVE_ACTIVE_BIT_OR: Self = Self(318);
    pub const VSIR_OP_WAVE_ACTIVE_BIT_XOR: Self = Self(319);
    pub const VSIR_OP_WAVE_ALL_BIT_COUNT: Self = Self(320);
    pub const VSIR_OP_WAVE_ALL_TRUE: Self = Self(321);
    pub const VSIR_OP_WAVE_ANY_TRUE: Self = Self(322);
    pub const VSIR_OP_WAVE_IS_FIRST_LANE: Self = Self(323);
    pub const VSIR_OP_WAVE_OP_ADD: Self = Self(324);
    pub const VSIR_OP_WAVE_OP_IMAX: Self = Self(325);
    pub const VSIR_OP_WAVE_OP_IMIN: Self = Self(326);
    pub const VSIR_OP_WAVE_OP_MAX: Self = Self(327);
    pub const VSIR_OP_WAVE_OP_MIN: Self = Self(328);
    pub const VSIR_OP_WAVE_OP_MUL: Self = Self(329);
    pub const VSIR_OP_WAVE_OP_UMAX: Self = Self(330);
    pub const VSIR_OP_WAVE_OP_UMIN: Self = Self(331);
    pub const VSIR_OP_WAVE_PREFIX_BIT_COUNT: Self = Self(332);
    pub const VSIR_OP_WAVE_READ_LANE_AT: Self = Self(333);
    pub const VSIR_OP_WAVE_READ_LANE_FIRST: Self = Self(334);
    pub const VSIR_OP_XOR: Self = Self(335);
    pub const VSIR_OP_INVALID: Self = Self(336);
    pub const VSIR_OP_COUNT: Self = Self(337);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vsir_register_type(pub ::core::ffi::c_uint);
impl vsir_register_type {
    pub const VSIR_REGISTER_TEMP: Self = Self(0);
    pub const VSIR_REGISTER_INPUT: Self = Self(1);
    pub const VSIR_REGISTER_CONST: Self = Self(2);
    pub const VSIR_REGISTER_ADDR: Self = Self(3);
    pub const VSIR_REGISTER_TEXTURE: Self = Self(4);
    pub const VSIR_REGISTER_RASTOUT: Self = Self(5);
    pub const VSIR_REGISTER_ATTROUT: Self = Self(6);
    pub const VSIR_REGISTER_TEXCRDOUT: Self = Self(7);
    pub const VSIR_REGISTER_OUTPUT: Self = Self(8);
    pub const VSIR_REGISTER_CONSTINT: Self = Self(9);
    pub const VSIR_REGISTER_COLOROUT: Self = Self(10);
    pub const VSIR_REGISTER_DEPTHOUT: Self = Self(11);
    pub const VSIR_REGISTER_COMBINED_SAMPLER: Self = Self(12);
    pub const VSIR_REGISTER_CONSTBOOL: Self = Self(13);
    pub const VSIR_REGISTER_LOOP: Self = Self(14);
    pub const VSIR_REGISTER_TEMPFLOAT16: Self = Self(15);
    pub const VSIR_REGISTER_MISCTYPE: Self = Self(16);
    pub const VSIR_REGISTER_LABEL: Self = Self(17);
    pub const VSIR_REGISTER_PREDICATE: Self = Self(18);
    pub const VSIR_REGISTER_IMMCONST: Self = Self(19);
    pub const VSIR_REGISTER_IMMCONST64: Self = Self(20);
    pub const VSIR_REGISTER_CONSTBUFFER: Self = Self(21);
    pub const VSIR_REGISTER_IMMCONSTBUFFER: Self = Self(22);
    pub const VSIR_REGISTER_PRIMID: Self = Self(23);
    pub const VSIR_REGISTER_NULL: Self = Self(24);
    pub const VSIR_REGISTER_SAMPLER: Self = Self(25);
    pub const VSIR_REGISTER_RESOURCE: Self = Self(26);
    pub const VSIR_REGISTER_UAV: Self = Self(27);
    pub const VSIR_REGISTER_OUTPOINTID: Self = Self(28);
    pub const VSIR_REGISTER_FORKINSTID: Self = Self(29);
    pub const VSIR_REGISTER_JOININSTID: Self = Self(30);
    pub const VSIR_REGISTER_INCONTROLPOINT: Self = Self(31);
    pub const VSIR_REGISTER_OUTCONTROLPOINT: Self = Self(32);
    pub const VSIR_REGISTER_PATCHCONST: Self = Self(33);
    pub const VSIR_REGISTER_TESSCOORD: Self = Self(34);
    pub const VSIR_REGISTER_GROUPSHAREDMEM: Self = Self(35);
    pub const VSIR_REGISTER_THREADID: Self = Self(36);
    pub const VSIR_REGISTER_THREADGROUPID: Self = Self(37);
    pub const VSIR_REGISTER_LOCALTHREADID: Self = Self(38);
    pub const VSIR_REGISTER_LOCALTHREADINDEX: Self = Self(39);
    pub const VSIR_REGISTER_IDXTEMP: Self = Self(40);
    pub const VSIR_REGISTER_STREAM: Self = Self(41);
    pub const VSIR_REGISTER_FUNCTIONBODY: Self = Self(42);
    pub const VSIR_REGISTER_FUNCTIONPOINTER: Self = Self(43);
    pub const VSIR_REGISTER_COVERAGE: Self = Self(44);
    pub const VSIR_REGISTER_SAMPLEMASK: Self = Self(45);
    pub const VSIR_REGISTER_GSINSTID: Self = Self(46);
    pub const VSIR_REGISTER_DEPTHOUTGE: Self = Self(47);
    pub const VSIR_REGISTER_DEPTHOUTLE: Self = Self(48);
    pub const VSIR_REGISTER_RASTERIZER: Self = Self(49);
    pub const VSIR_REGISTER_OUTSTENCILREF: Self = Self(50);
    pub const VSIR_REGISTER_UNDEF: Self = Self(51);
    pub const VSIR_REGISTER_SSA: Self = Self(52);
    pub const VSIR_REGISTER_WAVELANECOUNT: Self = Self(53);
    pub const VSIR_REGISTER_WAVELANEINDEX: Self = Self(54);
    pub const VSIR_REGISTER_PARAMETER: Self = Self(55);
    pub const VSIR_REGISTER_POINT_COORD: Self = Self(56);
    pub const VSIR_REGISTER_OUT_POINT_SIZE: Self = Self(57);
    pub const VSIR_REGISTER_TYPE_COUNT: Self = Self(58);
    pub const VSIR_REGISTER_INVALID: Self = Self(4294967295);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_register_precision(pub ::core::ffi::c_uint);
impl vkd3d_shader_register_precision {
    pub const VKD3D_SHADER_REGISTER_PRECISION_DEFAULT: Self = Self(0);
    pub const VKD3D_SHADER_REGISTER_PRECISION_MIN_FLOAT_16: Self = Self(1);
    pub const VKD3D_SHADER_REGISTER_PRECISION_MIN_FLOAT_10: Self = Self(2);
    pub const VKD3D_SHADER_REGISTER_PRECISION_MIN_INT_16: Self = Self(3);
    pub const VKD3D_SHADER_REGISTER_PRECISION_MIN_UINT_16: Self = Self(4);
    pub const VKD3D_SHADER_REGISTER_PRECISION_COUNT: Self = Self(5);
    pub const VKD3D_SHADER_REGISTER_PRECISION_INVALID: Self = Self(4294967295);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vsir_data_type(pub ::core::ffi::c_uint);
impl vsir_data_type {
    pub const VSIR_DATA_BOOL: Self = Self(0);
    pub const VSIR_DATA_F16: Self = Self(1);
    pub const VSIR_DATA_F32: Self = Self(2);
    pub const VSIR_DATA_F64: Self = Self(3);
    pub const VSIR_DATA_I8: Self = Self(4);
    pub const VSIR_DATA_I16: Self = Self(5);
    pub const VSIR_DATA_I32: Self = Self(6);
    pub const VSIR_DATA_I64: Self = Self(7);
    pub const VSIR_DATA_U8: Self = Self(8);
    pub const VSIR_DATA_U16: Self = Self(9);
    pub const VSIR_DATA_U32: Self = Self(10);
    pub const VSIR_DATA_U64: Self = Self(11);
    pub const VSIR_DATA_SNORM: Self = Self(12);
    pub const VSIR_DATA_UNORM: Self = Self(13);
    pub const VSIR_DATA_OPAQUE: Self = Self(14);
    pub const VSIR_DATA_MIXED: Self = Self(15);
    pub const VSIR_DATA_CONTINUED: Self = Self(16);
    pub const VSIR_DATA_UNUSED: Self = Self(17);
    pub const VSIR_DATA_TYPE_COUNT: Self = Self(18);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vsir_dimension(pub ::core::ffi::c_uint);
impl vsir_dimension {
    pub const VSIR_DIMENSION_NONE: Self = Self(0);
    pub const VSIR_DIMENSION_SCALAR: Self = Self(1);
    pub const VSIR_DIMENSION_VEC4: Self = Self(2);
    pub const VSIR_DIMENSION_COUNT: Self = Self(3);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_src_modifier(pub ::core::ffi::c_uint);
impl vkd3d_shader_src_modifier {
    pub const VKD3DSPSM_NONE: Self = Self(0);
    pub const VKD3DSPSM_NEG: Self = Self(1);
    pub const VKD3DSPSM_BIAS: Self = Self(2);
    pub const VKD3DSPSM_BIASNEG: Self = Self(3);
    pub const VKD3DSPSM_SIGN: Self = Self(4);
    pub const VKD3DSPSM_SIGNNEG: Self = Self(5);
    pub const VKD3DSPSM_COMP: Self = Self(6);
    pub const VKD3DSPSM_X2: Self = Self(7);
    pub const VKD3DSPSM_X2NEG: Self = Self(8);
    pub const VKD3DSPSM_DZ: Self = Self(9);
    pub const VKD3DSPSM_DW: Self = Self(10);
    pub const VKD3DSPSM_ABS: Self = Self(11);
    pub const VKD3DSPSM_ABSNEG: Self = Self(12);
    pub const VKD3DSPSM_NOT: Self = Self(13);
    pub const VKD3DSPSM_COUNT: Self = Self(14);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_dst_modifier(pub ::core::ffi::c_uint);
impl vkd3d_shader_dst_modifier {
    pub const VKD3DSPDM_NONE: Self = Self(0);
    pub const VKD3DSPDM_SATURATE: Self = Self(1);
    pub const VKD3DSPDM_PARTIALPRECISION: Self = Self(2);
    pub const VKD3DSPDM_MSAMPCENTROID: Self = Self(4);
    pub const VKD3DSPDM_MASK: Self = Self(7);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_interpolation_mode(pub ::core::ffi::c_uint);
impl vkd3d_shader_interpolation_mode {
    pub const VKD3DSIM_NONE: Self = Self(0);
    pub const VKD3DSIM_CONSTANT: Self = Self(1);
    pub const VKD3DSIM_LINEAR: Self = Self(2);
    pub const VKD3DSIM_LINEAR_CENTROID: Self = Self(3);
    pub const VKD3DSIM_LINEAR_NOPERSPECTIVE: Self = Self(4);
    pub const VKD3DSIM_LINEAR_NOPERSPECTIVE_CENTROID: Self = Self(5);
    pub const VKD3DSIM_LINEAR_SAMPLE: Self = Self(6);
    pub const VKD3DSIM_LINEAR_NOPERSPECTIVE_SAMPLE: Self = Self(7);
    pub const VKD3DSIM_COUNT: Self = Self(8);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vsir_global_flags(pub ::core::ffi::c_ulong);
impl vsir_global_flags {
    pub const VKD3DSGF_REFACTORING_ALLOWED: Self = Self(1);
    pub const VKD3DSGF_ENABLE_DOUBLE_PRECISION_FLOAT_OPS: Self = Self(2);
    pub const VKD3DSGF_FORCE_EARLY_DEPTH_STENCIL: Self = Self(4);
    pub const VKD3DSGF_ENABLE_RAW_AND_STRUCTURED_BUFFERS: Self = Self(8);
    pub const VKD3DSGF_SKIP_OPTIMIZATION: Self = Self(16);
    pub const VKD3DSGF_ENABLE_MINIMUM_PRECISION: Self = Self(32);
    pub const VKD3DSGF_ENABLE_11_1_DOUBLE_EXTENSIONS: Self = Self(64);
    pub const VKD3DSGF_ENABLE_11_1_SHADER_EXTENSIONS: Self = Self(128);
    pub const VKD3DSGF_BIND_FOR_DURATION: Self = Self(256);
    pub const VKD3DSGF_ENABLE_VP_AND_RT_ARRAY_INDEX: Self = Self(512);
    pub const VKD3DSGF_ENABLE_INNER_COVERAGE: Self = Self(1024);
    pub const VKD3DSGF_ENABLE_STENCIL_REF: Self = Self(2048);
    pub const VKD3DSGF_ENABLE_TILED_RESOURCE_INTRINSICS: Self = Self(4096);
    pub const VKD3DSGF_ENABLE_RELAXED_TYPED_UAV_FORMATS: Self = Self(8192);
    pub const VKD3DSGF_ENABLE_LVL_9_COMPARISON_FILTERING: Self = Self(16384);
    pub const VKD3DSGF_ENABLE_UP_TO_64_UAVS: Self = Self(32768);
    pub const VKD3DSGF_ENABLE_UAVS_AT_EVERY_STAGE: Self = Self(65536);
    pub const VKD3DSGF_ENABLE_CS4_RAW_STRUCTURED_BUFFERS: Self = Self(131072);
    pub const VKD3DSGF_ENABLE_RASTERIZER_ORDERED_VIEWS: Self = Self(262144);
    pub const VKD3DSGF_ENABLE_WAVE_INTRINSICS: Self = Self(524288);
    pub const VKD3DSGF_ENABLE_INT64: Self = Self(1048576);
    pub const VKD3DSGF_ENABLE_VIEWID: Self = Self(2097152);
    pub const VKD3DSGF_ENABLE_BARYCENTRICS: Self = Self(4194304);
    pub const VKD3DSGF_ENABLE_NATIVE_LOW_PRECISION: Self = Self(8388608);
    pub const VKD3DSGF_ENABLE_SHADINGRATE: Self = Self(16777216);
    pub const VKD3DSGF_ENABLE_RAYTRACING_TIER_1_1: Self = Self(33554432);
    pub const VKD3DSGF_ENABLE_SAMPLER_FEEDBACK: Self = Self(67108864);
    pub const VKD3DSGF_ENABLE_ATOMIC_INT64_ON_TYPED_RESOURCE: Self = Self(134217728);
    pub const VKD3DSGF_ENABLE_ATOMIC_INT64_ON_GROUP_SHARED: Self = Self(268435456);
    pub const VKD3DSGF_ENABLE_DERIVATIVES_IN_MESH_AND_AMPLIFICATION_SHADERS: Self = Self(
        536870912,
    );
    pub const VKD3DSGF_ENABLE_RESOURCE_DESCRIPTOR_HEAP_INDEXING: Self = Self(1073741824);
    pub const VKD3DSGF_ENABLE_SAMPLER_DESCRIPTOR_HEAP_INDEXING: Self = Self(2147483648);
    pub const VKD3DSGF_ENABLE_ATOMIC_INT64_ON_DESCRIPTOR_HEAP_RESOURCE: Self = Self(
        4294967296,
    );
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_sync_flags(pub ::core::ffi::c_uint);
impl vkd3d_shader_sync_flags {
    pub const VKD3DSSF_THREAD_GROUP: Self = Self(1);
    pub const VKD3DSSF_GROUP_SHARED_MEMORY: Self = Self(2);
    pub const VKD3DSSF_THREAD_GROUP_UAV: Self = Self(4);
    pub const VKD3DSSF_GLOBAL_UAV: Self = Self(8);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_uav_flags(pub ::core::ffi::c_uint);
impl vkd3d_shader_uav_flags {
    pub const VKD3DSUF_GLOBALLY_COHERENT: Self = Self(2);
    pub const VKD3DSUF_RASTERISER_ORDERED_VIEW: Self = Self(4);
    pub const VKD3DSUF_ORDER_PRESERVING_COUNTER: Self = Self(256);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_atomic_rmw_flags(pub ::core::ffi::c_uint);
impl vkd3d_shader_atomic_rmw_flags {
    pub const VKD3DARF_VOLATILE: Self = Self(1);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_tessellator_domain(pub ::core::ffi::c_uint);
impl vkd3d_tessellator_domain {
    pub const VKD3D_TESSELLATOR_DOMAIN_INVALID: Self = Self(0);
    pub const VKD3D_TESSELLATOR_DOMAIN_LINE: Self = Self(1);
    pub const VKD3D_TESSELLATOR_DOMAIN_TRIANGLE: Self = Self(2);
    pub const VKD3D_TESSELLATOR_DOMAIN_QUAD: Self = Self(3);
    pub const VKD3D_TESSELLATOR_DOMAIN_COUNT: Self = Self(4);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_rel_op(pub ::core::ffi::c_uint);
impl vkd3d_shader_rel_op {
    pub const VKD3D_SHADER_REL_OP_GT: Self = Self(1);
    pub const VKD3D_SHADER_REL_OP_EQ: Self = Self(2);
    pub const VKD3D_SHADER_REL_OP_GE: Self = Self(3);
    pub const VKD3D_SHADER_REL_OP_LT: Self = Self(4);
    pub const VKD3D_SHADER_REL_OP_NE: Self = Self(5);
    pub const VKD3D_SHADER_REL_OP_LE: Self = Self(6);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_conditional_op(pub ::core::ffi::c_uint);
impl vkd3d_shader_conditional_op {
    pub const VKD3D_SHADER_CONDITIONAL_OP_NZ: Self = Self(0);
    pub const VKD3D_SHADER_CONDITIONAL_OP_Z: Self = Self(1);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_type(pub ::core::ffi::c_uint);
impl vkd3d_shader_type {
    pub const VKD3D_SHADER_TYPE_PIXEL: Self = Self(0);
    pub const VKD3D_SHADER_TYPE_VERTEX: Self = Self(1);
    pub const VKD3D_SHADER_TYPE_GEOMETRY: Self = Self(2);
    pub const VKD3D_SHADER_TYPE_HULL: Self = Self(3);
    pub const VKD3D_SHADER_TYPE_DOMAIN: Self = Self(4);
    pub const VKD3D_SHADER_TYPE_GRAPHICS_COUNT: Self = Self(5);
    pub const VKD3D_SHADER_TYPE_COMPUTE: Self = Self(5);
    pub const VKD3D_SHADER_TYPE_EFFECT: Self = Self(6);
    pub const VKD3D_SHADER_TYPE_TEXTURE: Self = Self(7);
    pub const VKD3D_SHADER_TYPE_LIBRARY: Self = Self(8);
    pub const VKD3D_SHADER_TYPE_COUNT: Self = Self(9);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_message_context {
    pub log_level: vkd3d_shader_log_level,
    pub messages: vkd3d_string_buffer,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_string_buffer {
    pub buffer: *mut ::core::ffi::c_char,
    pub buffer_size: size_t,
    pub content_size: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_source_list {
    pub sources: *mut *const ::core::ffi::c_char,
    pub capacity: size_t,
    pub count: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_version {
    pub r#type: vkd3d_shader_type,
    pub major: uint8_t,
    pub minor: uint8_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vsir_normalisation_flags {
    pub has_descriptor_info: bool,
    pub has_no_modifiers: bool,
    pub normalised_clip_cull_arrays: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_immediate_constant_buffer {
    pub register_idx: ::core::ffi::c_uint,
    pub data_type: vsir_data_type,
    pub element_count: ::core::ffi::c_uint,
    pub component_count: ::core::ffi::c_uint,
    pub is_null: bool,
    pub data: [uint32_t; 0],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_indexable_temp {
    pub register_idx: ::core::ffi::c_uint,
    pub register_size: ::core::ffi::c_uint,
    pub alignment: ::core::ffi::c_uint,
    pub data_type: vsir_data_type,
    pub component_count: ::core::ffi::c_uint,
    pub has_function_scope: bool,
    pub initialiser: *const vkd3d_shader_immediate_constant_buffer,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vsir_register_index {
    pub rel_addr: *mut vsir_src_operand,
    pub offset: ::core::ffi::c_uint,
    pub is_in_bounds: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vsir_src_operand {
    pub reg: vsir_operand,
    pub swizzle: uint32_t,
    pub modifiers: vkd3d_shader_src_modifier,
    pub owner_index: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vsir_operand {
    pub r#type: vsir_register_type,
    pub precision: vkd3d_shader_register_precision,
    pub non_uniform: bool,
    pub data_type: vsir_data_type,
    pub idx: [vsir_register_index; 3],
    pub idx_count: ::core::ffi::c_uint,
    pub dimension: vsir_dimension,
    pub alignment: ::core::ffi::c_uint,
    pub u: vsir_immediate_constant,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union vsir_immediate_constant {
    pub immconst_u32: [uint32_t; 4],
    pub immconst_f32: [::core::ffi::c_float; 4],
    pub immconst_u64: [uint64_t; 2],
    pub immconst_f64: [::core::ffi::c_double; 2],
    pub fp_body_idx: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vsir_dst_operand {
    pub reg: vsir_operand,
    pub write_mask: uint32_t,
    pub modifiers: uint32_t,
    pub shift: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_index_range {
    pub dst: vsir_dst_operand,
    pub register_count: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vsir_register_range {
    pub space: ::core::ffi::c_uint,
    pub first: ::core::ffi::c_uint,
    pub last: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_resource {
    pub reg: vsir_dst_operand,
    pub range: vsir_register_range,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_decl_usage(pub ::core::ffi::c_uint);
impl vkd3d_decl_usage {
    pub const VKD3D_DECL_USAGE_POSITION: Self = Self(0);
    pub const VKD3D_DECL_USAGE_BLEND_WEIGHT: Self = Self(1);
    pub const VKD3D_DECL_USAGE_BLEND_INDICES: Self = Self(2);
    pub const VKD3D_DECL_USAGE_NORMAL: Self = Self(3);
    pub const VKD3D_DECL_USAGE_PSIZE: Self = Self(4);
    pub const VKD3D_DECL_USAGE_TEXCOORD: Self = Self(5);
    pub const VKD3D_DECL_USAGE_TANGENT: Self = Self(6);
    pub const VKD3D_DECL_USAGE_BINORMAL: Self = Self(7);
    pub const VKD3D_DECL_USAGE_TESS_FACTOR: Self = Self(8);
    pub const VKD3D_DECL_USAGE_POSITIONT: Self = Self(9);
    pub const VKD3D_DECL_USAGE_COLOR: Self = Self(10);
    pub const VKD3D_DECL_USAGE_FOG: Self = Self(11);
    pub const VKD3D_DECL_USAGE_DEPTH: Self = Self(12);
    pub const VKD3D_DECL_USAGE_SAMPLE: Self = Self(13);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_semantic {
    pub usage: vkd3d_decl_usage,
    pub usage_idx: ::core::ffi::c_uint,
    pub resource_type: vkd3d_shader_resource_type,
    pub sample_count: ::core::ffi::c_uint,
    pub resource_data_type: [vsir_data_type; 4],
    pub resource: vkd3d_shader_resource,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_input_sysval_semantic(pub ::core::ffi::c_uint);
impl vkd3d_shader_input_sysval_semantic {
    pub const VKD3D_SIV_NONE: Self = Self(0);
    pub const VKD3D_SIV_POSITION: Self = Self(1);
    pub const VKD3D_SIV_CLIP_DISTANCE: Self = Self(2);
    pub const VKD3D_SIV_CULL_DISTANCE: Self = Self(3);
    pub const VKD3D_SIV_RENDER_TARGET_ARRAY_INDEX: Self = Self(4);
    pub const VKD3D_SIV_VIEWPORT_ARRAY_INDEX: Self = Self(5);
    pub const VKD3D_SIV_VERTEX_ID: Self = Self(6);
    pub const VKD3D_SIV_PRIMITIVE_ID: Self = Self(7);
    pub const VKD3D_SIV_INSTANCE_ID: Self = Self(8);
    pub const VKD3D_SIV_IS_FRONT_FACE: Self = Self(9);
    pub const VKD3D_SIV_SAMPLE_INDEX: Self = Self(10);
    pub const VKD3D_SIV_QUAD_U0_TESS_FACTOR: Self = Self(11);
    pub const VKD3D_SIV_QUAD_V0_TESS_FACTOR: Self = Self(12);
    pub const VKD3D_SIV_QUAD_U1_TESS_FACTOR: Self = Self(13);
    pub const VKD3D_SIV_QUAD_V1_TESS_FACTOR: Self = Self(14);
    pub const VKD3D_SIV_QUAD_U_INNER_TESS_FACTOR: Self = Self(15);
    pub const VKD3D_SIV_QUAD_V_INNER_TESS_FACTOR: Self = Self(16);
    pub const VKD3D_SIV_TRIANGLE_U_TESS_FACTOR: Self = Self(17);
    pub const VKD3D_SIV_TRIANGLE_V_TESS_FACTOR: Self = Self(18);
    pub const VKD3D_SIV_TRIANGLE_W_TESS_FACTOR: Self = Self(19);
    pub const VKD3D_SIV_TRIANGLE_INNER_TESS_FACTOR: Self = Self(20);
    pub const VKD3D_SIV_LINE_DETAIL_TESS_FACTOR: Self = Self(21);
    pub const VKD3D_SIV_LINE_DENSITY_TESS_FACTOR: Self = Self(22);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vsir_signature_element {
    pub sort_index: ::core::ffi::c_uint,
    pub semantic_name: *const ::core::ffi::c_char,
    pub semantic_index: ::core::ffi::c_uint,
    pub stream_index: ::core::ffi::c_uint,
    pub sysval_semantic: vkd3d_shader_sysval_semantic,
    pub component_type: vkd3d_shader_component_type,
    pub register_index: ::core::ffi::c_uint,
    pub register_count: ::core::ffi::c_uint,
    pub mask: ::core::ffi::c_uint,
    pub used_mask: ::core::ffi::c_uint,
    pub min_precision: vkd3d_shader_minimum_precision,
    pub interpolation_mode: vkd3d_shader_interpolation_mode,
    pub target_location: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vsir_signature {
    pub elements: *mut vsir_signature_element,
    pub elements_capacity: size_t,
    pub element_count: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vsir_features {
    pub rovs: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_register_semantic {
    pub reg: vsir_dst_operand,
    pub sysval_semantic: vkd3d_shader_input_sysval_semantic,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_sampler {
    pub src: vsir_src_operand,
    pub range: vsir_register_range,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_constant_buffer {
    pub src: vsir_src_operand,
    pub size: ::core::ffi::c_uint,
    pub range: vsir_register_range,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_structured_resource {
    pub resource: vkd3d_shader_resource,
    pub byte_stride: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_raw_resource {
    pub resource: vkd3d_shader_resource,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_tgsm_raw {
    pub reg: vsir_dst_operand,
    pub alignment: ::core::ffi::c_uint,
    pub byte_count: ::core::ffi::c_uint,
    pub zero_init: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_tgsm_structured {
    pub reg: vsir_dst_operand,
    pub alignment: ::core::ffi::c_uint,
    pub byte_stride: ::core::ffi::c_uint,
    pub structure_count: ::core::ffi::c_uint,
    pub zero_init: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vsir_thread_group_size {
    pub x: ::core::ffi::c_uint,
    pub y: ::core::ffi::c_uint,
    pub z: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_function_table_pointer {
    pub index: ::core::ffi::c_uint,
    pub array_size: ::core::ffi::c_uint,
    pub body_count: ::core::ffi::c_uint,
    pub table_count: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_texel_offset {
    pub u: ::core::ffi::c_schar,
    pub v: ::core::ffi::c_schar,
    pub w: ::core::ffi::c_schar,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_primitive_type(pub ::core::ffi::c_uint);
impl vkd3d_primitive_type {
    pub const VKD3D_PT_UNDEFINED: Self = Self(0);
    pub const VKD3D_PT_POINTLIST: Self = Self(1);
    pub const VKD3D_PT_LINELIST: Self = Self(2);
    pub const VKD3D_PT_LINESTRIP: Self = Self(3);
    pub const VKD3D_PT_TRIANGLELIST: Self = Self(4);
    pub const VKD3D_PT_TRIANGLESTRIP: Self = Self(5);
    pub const VKD3D_PT_TRIANGLEFAN: Self = Self(6);
    pub const VKD3D_PT_LINELIST_ADJ: Self = Self(10);
    pub const VKD3D_PT_LINESTRIP_ADJ: Self = Self(11);
    pub const VKD3D_PT_TRIANGLELIST_ADJ: Self = Self(12);
    pub const VKD3D_PT_TRIANGLESTRIP_ADJ: Self = Self(13);
    pub const VKD3D_PT_PATCH: Self = Self(14);
    pub const VKD3D_PT_COUNT: Self = Self(15);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_primitive_type {
    pub r#type: vkd3d_primitive_type,
    pub patch_vertex_count: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_location {
    pub source_name: *const ::core::ffi::c_char,
    pub line: ::core::ffi::c_uint,
    pub column: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_instruction {
    pub location: vkd3d_shader_location,
    pub opcode: vkd3d_shader_opcode,
    pub flags: uint32_t,
    pub dst_count: size_t,
    pub src_count: size_t,
    pub dst: *mut vsir_dst_operand,
    pub src: *mut vsir_src_operand,
    pub texel_offset: vkd3d_shader_texel_offset,
    pub resource_type: vkd3d_shader_resource_type,
    pub resource_stride: ::core::ffi::c_uint,
    pub resource_data_type: [vsir_data_type; 4],
    pub coissue: bool,
    pub structured: bool,
    pub raw: bool,
    pub predicate: *const vsir_src_operand,
    pub declaration: C2Rust_Unnamed_1,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2Rust_Unnamed_1 {
    pub global_flags: vsir_global_flags,
    pub semantic: vkd3d_shader_semantic,
    pub register_semantic: vkd3d_shader_register_semantic,
    pub primitive_type: vkd3d_shader_primitive_type,
    pub dst: vsir_dst_operand,
    pub cb: vkd3d_shader_constant_buffer,
    pub sampler: vkd3d_shader_sampler,
    pub count: ::core::ffi::c_uint,
    pub index: ::core::ffi::c_uint,
    pub icb: *const vkd3d_shader_immediate_constant_buffer,
    pub raw_resource: vkd3d_shader_raw_resource,
    pub structured_resource: vkd3d_shader_structured_resource,
    pub tgsm_raw: vkd3d_shader_tgsm_raw,
    pub tgsm_structured: vkd3d_shader_tgsm_structured,
    pub thread_group_size: vsir_thread_group_size,
    pub tessellator_domain: vkd3d_tessellator_domain,
    pub tessellator_output_primitive: vkd3d_shader_tessellator_output_primitive,
    pub tessellator_partitioning: vkd3d_shader_tessellator_partitioning,
    pub max_tessellation_factor: ::core::ffi::c_float,
    pub index_range: vkd3d_shader_index_range,
    pub indexable_temp: vkd3d_shader_indexable_temp,
    pub fp: vkd3d_shader_function_table_pointer,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_param_node {
    pub next: *mut vkd3d_shader_param_node,
    pub param: [uint8_t; 0],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_param_allocator {
    pub head: *mut vkd3d_shader_param_node,
    pub current: *mut vkd3d_shader_param_node,
    pub count: size_t,
    pub stride: size_t,
    pub index: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_instruction_array {
    pub elements: *mut vkd3d_shader_instruction,
    pub capacity: size_t,
    pub count: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vsir_program_iterator {
    pub array: *mut vkd3d_shader_instruction_array,
    pub idx: size_t,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vsir_control_flow_type(pub ::core::ffi::c_uint);
impl vsir_control_flow_type {
    pub const VSIR_CF_STRUCTURED: Self = Self(0);
    pub const VSIR_CF_BLOCKS: Self = Self(1);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vsir_normalisation_level(pub ::core::ffi::c_uint);
impl vsir_normalisation_level {
    pub const VSIR_NORMALISED_SM1: Self = Self(0);
    pub const VSIR_NORMALISED_SM4: Self = Self(1);
    pub const VSIR_NORMALISED_HULL_CONTROL_POINT_IO: Self = Self(2);
    pub const VSIR_NORMALISED_SM6: Self = Self(3);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vsir_descriptor {
    pub r#type: vkd3d_shader_descriptor_type,
    pub register_space: ::core::ffi::c_uint,
    pub register_index: ::core::ffi::c_uint,
    pub register_id: ::core::ffi::c_uint,
    pub resource_type: vkd3d_shader_resource_type,
    pub resource_data_type: vsir_data_type,
    pub flags: ::core::ffi::c_uint,
    pub sample_count: ::core::ffi::c_uint,
    pub buffer_size: ::core::ffi::c_uint,
    pub structure_stride: ::core::ffi::c_uint,
    pub count: ::core::ffi::c_uint,
    pub uav_flags: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vsir_descriptor_info {
    pub descriptors: *mut vsir_descriptor,
    pub capacity: size_t,
    pub count: size_t,
}
#[derive(Copy, Clone, ::c2rust_bitfields::BitfieldStruct)]
#[repr(C)]
pub struct vsir_compile_info {
    pub formatting: vkd3d_shader_compile_option_formatting_flags,
    pub api_version: vkd3d_shader_api_version,
    pub matrix_majority: vkd3d_shader_compile_option_pack_matrix_order,
    pub denormal_mode_f16: vkd3d_shader_denormal_mode,
    pub denormal_mode_f32: vkd3d_shader_denormal_mode,
    pub denormal_mode_f64: vkd3d_shader_denormal_mode,
    #[bitfield(name = "strip_debug", ty = "uint32_t", bits = "0..=0")]
    #[bitfield(name = "ssbo_uavs", ty = "uint32_t", bits = "1..=1")]
    #[bitfield(name = "uav_read_without_format", ty = "uint32_t", bits = "2..=2")]
    #[bitfield(name = "write_tess_geom_point_size", ty = "uint32_t", bits = "3..=3")]
    #[bitfield(name = "map_semantic_names", ty = "uint32_t", bits = "4..=4")]
    #[bitfield(name = "double_as_float_alias", ty = "uint32_t", bits = "5..=5")]
    #[bitfield(name = "const_global_uniforms", ty = "uint32_t", bits = "6..=6")]
    #[bitfield(name = "allow_half_globals", ty = "uint32_t", bits = "7..=7")]
    #[bitfield(name = "fragment_origin_lower_left", ty = "uint32_t", bits = "8..=8")]
    #[bitfield(name = "feature_int64", ty = "uint32_t", bits = "9..=9")]
    #[bitfield(name = "feature_float64", ty = "uint32_t", bits = "10..=10")]
    #[bitfield(name = "feature_wave_ops", ty = "uint32_t", bits = "11..=11")]
    #[bitfield(name = "feature_zero_init_tgsm", ty = "uint32_t", bits = "12..=12")]
    #[bitfield(name = "child_effect", ty = "uint32_t", bits = "13..=13")]
    #[bitfield(name = "warn_implicit_truncation", ty = "uint32_t", bits = "14..=14")]
    #[bitfield(name = "include_empty_buffers", ty = "uint32_t", bits = "15..=15")]
    #[bitfield(name = "denormal_mode_override_f16", ty = "uint32_t", bits = "16..=16")]
    #[bitfield(name = "denormal_mode_override_f32", ty = "uint32_t", bits = "17..=17")]
    #[bitfield(name = "denormal_mode_override_f64", ty = "uint32_t", bits = "18..=18")]
    pub strip_debug_ssbo_uavs_uav_read_without_format_write_tess_geom_point_size_map_semantic_names_double_as_float_alias_const_global_uniforms_allow_half_globals_fragment_origin_lower_left_feature_int64_feature_float64_feature_wave_ops_feature_zero_init_tgsm_child_effect_warn_implicit_truncation_include_empty_buffers_denormal_mode_override_f16_denormal_mode_override_f32_denormal_mode_override_f64: [u8; 3],
    #[bitfield(padding)]
    pub c2rust_padding: [u8; 1],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vsir_tgsm {
    pub id: ::core::ffi::c_uint,
    pub alignment: size_t,
    pub byte_count: size_t,
    pub structure_stride: size_t,
    pub zero_init: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vsir_program {
    pub shader_version: vkd3d_shader_version,
    pub instructions: vkd3d_shader_instruction_array,
    pub input_signature: vsir_signature,
    pub output_signature: vsir_signature,
    pub patch_constant_signature: vsir_signature,
    pub descriptors: vsir_descriptor_info,
    pub tgsms: *mut vsir_tgsm,
    pub tgsm_capacity: size_t,
    pub tgsm_count: size_t,
    pub parameter_count: ::core::ffi::c_uint,
    pub parameters: *const vkd3d_shader_parameter1,
    pub free_parameters: bool,
    pub input_control_point_count: ::core::ffi::c_uint,
    pub output_control_point_count: ::core::ffi::c_uint,
    pub thread_group_size: vsir_thread_group_size,
    pub block_count: ::core::ffi::c_uint,
    pub temp_count: ::core::ffi::c_uint,
    pub ssa_count: ::core::ffi::c_uint,
    pub global_flags: vsir_global_flags,
    pub use_vocp: bool,
    pub has_point_size: bool,
    pub has_point_coord: bool,
    pub has_fog: bool,
    pub diffuse_written_mask: uint8_t,
    pub cf_type: vsir_control_flow_type,
    pub tess_domain: vkd3d_tessellator_domain,
    pub tess_partitioning: vkd3d_shader_tessellator_partitioning,
    pub tess_output_primitive: vkd3d_shader_tessellator_output_primitive,
    pub input_primitive: vkd3d_primitive_type,
    pub output_topology: vkd3d_primitive_type,
    pub vertices_out_count: ::core::ffi::c_uint,
    pub normalisation_level: vsir_normalisation_level,
    pub normalisation_flags: vsir_normalisation_flags,
    pub io_dcls: [uint32_t; 2],
    pub features: vsir_features,
    pub source_files: vkd3d_shader_source_list,
    pub block_names: *mut *const ::core::ffi::c_char,
    pub block_name_count: size_t,
    pub icbs: *mut *mut vkd3d_shader_immediate_constant_buffer,
    pub icb_capacity: size_t,
    pub icb_count: size_t,
    pub src_operands: vkd3d_shader_param_allocator,
    pub dst_operands: vkd3d_shader_param_allocator,
    pub f16_denormal_mode: vkd3d_shader_denormal_mode,
    pub f32_denormal_mode: vkd3d_shader_denormal_mode,
    pub f64_denormal_mode: vkd3d_shader_denormal_mode,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vsir_asm_flags(pub ::core::ffi::c_uint);
impl vsir_asm_flags {
    pub const VSIR_ASM_FLAG_NONE: Self = Self(0);
    pub const VSIR_ASM_FLAG_DUMP_TYPES: Self = Self(1);
    pub const VSIR_ASM_FLAG_DUMP_ALL_INDICES: Self = Self(2);
    pub const VSIR_ASM_FLAG_DUMP_SIGNATURES: Self = Self(4);
    pub const VSIR_ASM_FLAG_DUMP_DESCRIPTORS: Self = Self(8);
    pub const VSIR_ASM_FLAG_DUMP_DENORM_MODES: Self = Self(16);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_d3d_asm_compiler {
    pub buffer: vkd3d_string_buffer,
    pub shader_version: vkd3d_shader_version,
    pub colours: vkd3d_d3d_asm_colours,
    pub flags: vsir_asm_flags,
    pub current: *const vkd3d_shader_instruction,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_d3d_asm_colours {
    pub reset: *const ::core::ffi::c_char,
    pub enumerant: *const ::core::ffi::c_char,
    pub error: *const ::core::ffi::c_char,
    pub label: *const ::core::ffi::c_char,
    pub literal: *const ::core::ffi::c_char,
    pub modifier: *const ::core::ffi::c_char,
    pub opcode: *const ::core::ffi::c_char,
    pub reg: *const ::core::ffi::c_char,
    pub swizzle: *const ::core::ffi::c_char,
    pub r#type: *const ::core::ffi::c_char,
    pub version: *const ::core::ffi::c_char,
    pub write_mask: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2Rust_Unnamed_2 {
    pub u: uint32_t,
    pub f: ::core::ffi::c_float,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_3 {
    pub sysval_semantic: vkd3d_shader_input_sysval_semantic,
    pub sysval_name: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_4 {
    pub flag: vsir_global_flags,
    pub name: *const ::core::ffi::c_char,
}
pub const VKD3D_DEBUG_ENV_NAME: [::core::ffi::c_char; 19] = unsafe {
    ::core::mem::transmute::<
        [u8; 19],
        [::core::ffi::c_char; 19],
    >(*b"VKD3D_SHADER_DEBUG\0")
};
pub const SIZE_MAX: ::core::ffi::c_ulong = 18446744073709551615 as ::core::ffi::c_ulong;
static mut vkd3d_debug_channel__vkd3d: vkd3d_debug_channel = unsafe {
    vkd3d_debug_channel {
        flags: 0xff as uint8_t,
        name: ::core::mem::transmute::<
            [u8; 15],
            [::core::ffi::c_char; 15],
        >(*b"vkd3d\0\0\0\0\0\0\0\0\0\0"),
    }
};
static mut vkd3d_debug_channel_default: *mut vkd3d_debug_channel = &raw const vkd3d_debug_channel__vkd3d
    as *mut vkd3d_debug_channel;
#[inline]
unsafe extern "C" fn bitmap_is_set(
    mut map: *const uint32_t,
    mut idx: ::core::ffi::c_uint,
) -> bool {
    return *map.offset((idx >> 5 as ::core::ffi::c_int) as isize)
        & (1 as uint32_t) << (idx & 0x1f as ::core::ffi::c_uint) != 0;
}
pub const VKD3D_SHADER_SWIZZLE_MASK: ::core::ffi::c_uint = 0xff as ::core::ffi::c_uint;
pub const VKD3D_VEC4_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn data_type_is_64_bit(mut data_type: vsir_data_type) -> bool {
    return data_type.0 == vsir_data_type::VSIR_DATA_F64.0
        || data_type.0 == vsir_data_type::VSIR_DATA_I64.0
        || data_type.0 == vsir_data_type::VSIR_DATA_U64.0;
}
pub const VKD3DSP_WRITEMASK_0: ::core::ffi::c_uint = 0x1 as ::core::ffi::c_uint;
pub const VKD3DSP_WRITEMASK_1: ::core::ffi::c_uint = 0x2 as ::core::ffi::c_uint;
pub const VKD3DSP_WRITEMASK_2: ::core::ffi::c_uint = 0x4 as ::core::ffi::c_uint;
pub const VKD3DSP_WRITEMASK_3: ::core::ffi::c_uint = 0x8 as ::core::ffi::c_uint;
pub const VKD3DSI_NONE: uint32_t = 0 as uint32_t;
pub const VKD3DSI_TEXLD_PROJECT: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const VKD3DSI_TEXLD_BIAS: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const VKD3DSI_INDEXED_DYNAMIC: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const VKD3DSI_RESINFO_RCP_FLOAT: uint32_t = 1 as uint32_t;
pub const VKD3DSI_RESINFO_UINT: uint32_t = 2 as uint32_t;
pub const VKD3DSI_SAMPLE_INFO_UINT: uint32_t = 1 as uint32_t;
pub const VKD3DSI_SAMPLER_COMPARISON_MODE: ::core::ffi::c_int = 0x1
    as ::core::ffi::c_int;
pub const VKD3DSI_SHIFT_UNMASKED: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const VKD3DSI_WAVE_PREFIX: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const VKD3DSI_PRECISE_X: ::core::ffi::c_int = 0x100 as ::core::ffi::c_int;
pub const VKD3DSI_PRECISE_Y: ::core::ffi::c_int = 0x200 as ::core::ffi::c_int;
pub const VKD3DSI_PRECISE_Z: ::core::ffi::c_int = 0x400 as ::core::ffi::c_int;
pub const VKD3DSI_PRECISE_W: ::core::ffi::c_int = 0x800 as ::core::ffi::c_int;
pub const VKD3DSI_PRECISE_XYZW: ::core::ffi::c_int = VKD3DSI_PRECISE_X
    | VKD3DSI_PRECISE_Y | VKD3DSI_PRECISE_Z | VKD3DSI_PRECISE_W;
#[inline]
unsafe extern "C" fn vkd3d_shader_ver_ge(
    mut v: *const vkd3d_shader_version,
    mut major: ::core::ffi::c_uint,
    mut minor: ::core::ffi::c_uint,
) -> bool {
    return (*v).major as ::core::ffi::c_uint > major
        || (*v).major as ::core::ffi::c_uint == major
            && (*v).minor as ::core::ffi::c_uint >= minor;
}
#[inline]
unsafe extern "C" fn vkd3d_shader_instruction_has_texel_offset(
    mut ins: *const vkd3d_shader_instruction,
) -> bool {
    return (*ins).texel_offset.u as ::core::ffi::c_int != 0
        || (*ins).texel_offset.v as ::core::ffi::c_int != 0
        || (*ins).texel_offset.w as ::core::ffi::c_int != 0;
}
#[inline]
unsafe extern "C" fn vsir_program_iterator(
    mut array: *mut vkd3d_shader_instruction_array,
) -> vsir_program_iterator {
    return vsir_program_iterator {
        array: array,
        idx: 0,
    };
}
#[inline]
unsafe extern "C" fn vsir_program_iterator_current(
    mut iterator: *mut vsir_program_iterator,
) -> *mut vkd3d_shader_instruction {
    if (*iterator).idx >= (*(*iterator).array).count {
        return ::core::ptr::null_mut::<vkd3d_shader_instruction>();
    }
    return (*(*iterator).array).elements.offset((*iterator).idx as isize);
}
#[inline]
unsafe extern "C" fn vsir_program_iterator_head(
    mut iterator: *mut vsir_program_iterator,
) -> *mut vkd3d_shader_instruction {
    (*iterator).idx = 0 as size_t;
    return vsir_program_iterator_current(iterator);
}
#[inline]
unsafe extern "C" fn vsir_program_iterator_next(
    mut iterator: *mut vsir_program_iterator,
) -> *mut vkd3d_shader_instruction {
    if (*iterator).idx < (*(*iterator).array).count
        || (*iterator).idx == SIZE_MAX as size_t
    {
        (*iterator).idx = (*iterator).idx.wrapping_add(1);
    }
    return vsir_program_iterator_current(iterator);
}
#[inline]
unsafe extern "C" fn vsir_write_mask_32_from_64(mut write_mask64: uint32_t) -> uint32_t {
    match write_mask64 {
        VKD3DSP_WRITEMASK_0 => {
            return VKD3DSP_WRITEMASK_0 as uint32_t | VKD3DSP_WRITEMASK_1 as uint32_t;
        }
        VKD3DSP_WRITEMASK_1 => {
            return VKD3DSP_WRITEMASK_2 as uint32_t | VKD3DSP_WRITEMASK_3 as uint32_t;
        }
        3 => {
            return VKD3DSP_WRITEMASK_0 as uint32_t | VKD3DSP_WRITEMASK_1 as uint32_t
                | VKD3DSP_WRITEMASK_2 as uint32_t | VKD3DSP_WRITEMASK_3 as uint32_t;
        }
        _ => {
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"vsir_write_mask_32_from_64\0".as_ptr() as *const ::core::ffi::c_char,
                b"Invalid 64 bit writemask: %#x.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (write_mask64) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            return VKD3DSP_WRITEMASK_0 as uint32_t;
        }
    };
}
#[inline]
unsafe extern "C" fn vsir_swizzle_32_from_64(mut swizzle64: uint32_t) -> uint32_t {
    match swizzle64 {
        0 => {
            return ((vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(0 as ::core::ffi::c_uint)
                | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Y.0
                    as ::core::ffi::c_int)
                    << (8 as ::core::ffi::c_uint).wrapping_mul(1 as ::core::ffi::c_uint)
                | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0
                    as ::core::ffi::c_int)
                    << (8 as ::core::ffi::c_uint).wrapping_mul(2 as ::core::ffi::c_uint)
                | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Y.0
                    as ::core::ffi::c_int)
                    << (8 as ::core::ffi::c_uint).wrapping_mul(3 as ::core::ffi::c_uint))
                as uint32_t;
        }
        256 => {
            return ((vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(0 as ::core::ffi::c_uint)
                | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Y.0
                    as ::core::ffi::c_int)
                    << (8 as ::core::ffi::c_uint).wrapping_mul(1 as ::core::ffi::c_uint)
                | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Z.0
                    as ::core::ffi::c_int)
                    << (8 as ::core::ffi::c_uint).wrapping_mul(2 as ::core::ffi::c_uint)
                | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_W.0
                    as ::core::ffi::c_int)
                    << (8 as ::core::ffi::c_uint).wrapping_mul(3 as ::core::ffi::c_uint))
                as uint32_t;
        }
        1 => {
            return ((vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Z.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(0 as ::core::ffi::c_uint)
                | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_W.0
                    as ::core::ffi::c_int)
                    << (8 as ::core::ffi::c_uint).wrapping_mul(1 as ::core::ffi::c_uint)
                | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0
                    as ::core::ffi::c_int)
                    << (8 as ::core::ffi::c_uint).wrapping_mul(2 as ::core::ffi::c_uint)
                | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Y.0
                    as ::core::ffi::c_int)
                    << (8 as ::core::ffi::c_uint).wrapping_mul(3 as ::core::ffi::c_uint))
                as uint32_t;
        }
        257 => {
            return ((vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Z.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(0 as ::core::ffi::c_uint)
                | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_W.0
                    as ::core::ffi::c_int)
                    << (8 as ::core::ffi::c_uint).wrapping_mul(1 as ::core::ffi::c_uint)
                | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Z.0
                    as ::core::ffi::c_int)
                    << (8 as ::core::ffi::c_uint).wrapping_mul(2 as ::core::ffi::c_uint)
                | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_W.0
                    as ::core::ffi::c_int)
                    << (8 as ::core::ffi::c_uint).wrapping_mul(3 as ::core::ffi::c_uint))
                as uint32_t;
        }
        _ => {
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"vsir_swizzle_32_from_64\0".as_ptr() as *const ::core::ffi::c_char,
                b"Invalid 64 bit swizzle: %#x.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (swizzle64) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            return ((vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(0 as ::core::ffi::c_uint)
                | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Y.0
                    as ::core::ffi::c_int)
                    << (8 as ::core::ffi::c_uint).wrapping_mul(1 as ::core::ffi::c_uint)
                | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0
                    as ::core::ffi::c_int)
                    << (8 as ::core::ffi::c_uint).wrapping_mul(2 as ::core::ffi::c_uint)
                | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Y.0
                    as ::core::ffi::c_int)
                    << (8 as ::core::ffi::c_uint).wrapping_mul(3 as ::core::ffi::c_uint))
                as uint32_t;
        }
    };
}
#[inline]
unsafe extern "C" fn vsir_swizzle_get_component(
    mut swizzle: uint32_t,
    mut idx: ::core::ffi::c_uint,
) -> ::core::ffi::c_uint {
    return swizzle as ::core::ffi::c_uint >> (8 as ::core::ffi::c_uint).wrapping_mul(idx)
        & VKD3D_SHADER_SWIZZLE_MASK;
}
pub const CHAR_BIT: ::core::ffi::c_int = __CHAR_BIT__;
pub const r#true: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const r#false: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
unsafe extern "C" fn shader_dump_global_flags(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut global_flags: vsir_global_flags,
) {
    let mut i: ::core::ffi::c_uint = 0;
    static mut global_flag_info: [C2Rust_Unnamed_4; 18] = [
        C2Rust_Unnamed_4 {
            flag: vsir_global_flags::VKD3DSGF_REFACTORING_ALLOWED,
            name: b"refactoringAllowed\0".as_ptr() as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_4 {
            flag: vsir_global_flags::VKD3DSGF_ENABLE_DOUBLE_PRECISION_FLOAT_OPS,
            name: b"enableDoublePrecisionFloatOps\0".as_ptr()
                as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_4 {
            flag: vsir_global_flags::VKD3DSGF_FORCE_EARLY_DEPTH_STENCIL,
            name: b"forceEarlyDepthStencil\0".as_ptr() as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_4 {
            flag: vsir_global_flags::VKD3DSGF_ENABLE_RAW_AND_STRUCTURED_BUFFERS,
            name: b"enableRawAndStructuredBuffers\0".as_ptr()
                as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_4 {
            flag: vsir_global_flags::VKD3DSGF_SKIP_OPTIMIZATION,
            name: b"skipOptimization\0".as_ptr() as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_4 {
            flag: vsir_global_flags::VKD3DSGF_ENABLE_MINIMUM_PRECISION,
            name: b"enableMinimumPrecision\0".as_ptr() as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_4 {
            flag: vsir_global_flags::VKD3DSGF_ENABLE_11_1_DOUBLE_EXTENSIONS,
            name: b"enable11_1DoubleExtensions\0".as_ptr() as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_4 {
            flag: vsir_global_flags::VKD3DSGF_ENABLE_11_1_SHADER_EXTENSIONS,
            name: b"enable11_1ShaderExtensions\0".as_ptr() as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_4 {
            flag: vsir_global_flags::VKD3DSGF_BIND_FOR_DURATION,
            name: b"allResourcesBound\0".as_ptr() as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_4 {
            flag: vsir_global_flags::VKD3DSGF_ENABLE_VP_AND_RT_ARRAY_INDEX,
            name: b"viewportAndRTArrayIndex\0".as_ptr() as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_4 {
            flag: vsir_global_flags::VKD3DSGF_ENABLE_STENCIL_REF,
            name: b"stencilRef\0".as_ptr() as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_4 {
            flag: vsir_global_flags::VKD3DSGF_ENABLE_RELAXED_TYPED_UAV_FORMATS,
            name: b"UAVLoadAdditionalFormats\0".as_ptr() as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_4 {
            flag: vsir_global_flags::VKD3DSGF_ENABLE_UP_TO_64_UAVS,
            name: b"64UAVs\0".as_ptr() as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_4 {
            flag: vsir_global_flags::VKD3DSGF_ENABLE_UAVS_AT_EVERY_STAGE,
            name: b"UAVsAtEveryStage\0".as_ptr() as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_4 {
            flag: vsir_global_flags::VKD3DSGF_ENABLE_RASTERIZER_ORDERED_VIEWS,
            name: b"ROVs\0".as_ptr() as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_4 {
            flag: vsir_global_flags::VKD3DSGF_ENABLE_WAVE_INTRINSICS,
            name: b"waveOps\0".as_ptr() as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_4 {
            flag: vsir_global_flags::VKD3DSGF_ENABLE_INT64,
            name: b"int64Ops\0".as_ptr() as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_4 {
            flag: vsir_global_flags::VKD3DSGF_ENABLE_NATIVE_LOW_PRECISION,
            name: b"nativeLowPrecision\0".as_ptr() as *const ::core::ffi::c_char,
        },
    ];
    i = 0 as ::core::ffi::c_uint;
    while (i as usize)
        < ::core::mem::size_of::<[C2Rust_Unnamed_4; 18]>()
            .wrapping_div(::core::mem::size_of::<C2Rust_Unnamed_4>())
    {
        if global_flags.0 & global_flag_info[i as usize].flag.0 != 0 {
            vkd3d_string_buffer_printf(
                &raw mut (*compiler).buffer,
                b"%s%s%s\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.enumerant)
                            as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (global_flag_info[i as usize].name)
                            as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.reset)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
            global_flags = vsir_global_flags(
                global_flags.0 & !global_flag_info[i as usize].flag.0,
            );
            if global_flags.0 != 0 {
                vkd3d_string_buffer_printf(
                    &raw mut (*compiler).buffer,
                    b" | \0".as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
            }
        }
        i = i.wrapping_add(1);
    }
    if global_flags.0 != 0 {
        vkd3d_string_buffer_printf(
            &raw mut (*compiler).buffer,
            b"%sunknown_flags(%#lx)%s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*compiler).colours.error) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (global_flags.0 as uint64_t) as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*compiler).colours.reset) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
}
unsafe extern "C" fn shader_dump_atomic_op_flags(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut atomic_flags: uint32_t,
) {
    if atomic_flags
        & vkd3d_shader_atomic_rmw_flags::VKD3DARF_VOLATILE.0 as ::core::ffi::c_int
            as uint32_t != 0
    {
        vkd3d_string_buffer_printf(
            &raw mut (*compiler).buffer,
            b"_volatile\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        atomic_flags
            &= !(vkd3d_shader_atomic_rmw_flags::VKD3DARF_VOLATILE.0
                as ::core::ffi::c_int) as uint32_t;
    }
    atomic_flags &= !VKD3DSI_PRECISE_XYZW as uint32_t;
    if atomic_flags != 0 {
        vkd3d_string_buffer_printf(
            &raw mut (*compiler).buffer,
            b"_unknown_flags(%#x)\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (atomic_flags) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    }
}
unsafe extern "C" fn shader_dump_sync_flags(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut sync_flags: uint32_t,
) {
    if sync_flags
        & vkd3d_shader_sync_flags::VKD3DSSF_GLOBAL_UAV.0 as ::core::ffi::c_int
            as uint32_t != 0
    {
        vkd3d_string_buffer_printf(
            &raw mut (*compiler).buffer,
            b"_uglobal\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        sync_flags
            &= !(vkd3d_shader_sync_flags::VKD3DSSF_GLOBAL_UAV.0 as ::core::ffi::c_int)
                as uint32_t;
    }
    if sync_flags
        & vkd3d_shader_sync_flags::VKD3DSSF_THREAD_GROUP_UAV.0 as ::core::ffi::c_int
            as uint32_t != 0
    {
        vkd3d_string_buffer_printf(
            &raw mut (*compiler).buffer,
            b"_ugroup\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        sync_flags
            &= !(vkd3d_shader_sync_flags::VKD3DSSF_THREAD_GROUP_UAV.0
                as ::core::ffi::c_int) as uint32_t;
    }
    if sync_flags
        & vkd3d_shader_sync_flags::VKD3DSSF_GROUP_SHARED_MEMORY.0 as ::core::ffi::c_int
            as uint32_t != 0
    {
        vkd3d_string_buffer_printf(
            &raw mut (*compiler).buffer,
            b"_g\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        sync_flags
            &= !(vkd3d_shader_sync_flags::VKD3DSSF_GROUP_SHARED_MEMORY.0
                as ::core::ffi::c_int) as uint32_t;
    }
    if sync_flags
        & vkd3d_shader_sync_flags::VKD3DSSF_THREAD_GROUP.0 as ::core::ffi::c_int
            as uint32_t != 0
    {
        vkd3d_string_buffer_printf(
            &raw mut (*compiler).buffer,
            b"_t\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        sync_flags
            &= !(vkd3d_shader_sync_flags::VKD3DSSF_THREAD_GROUP.0 as ::core::ffi::c_int)
                as uint32_t;
    }
    sync_flags &= !VKD3DSI_PRECISE_XYZW as uint32_t;
    if sync_flags != 0 {
        vkd3d_string_buffer_printf(
            &raw mut (*compiler).buffer,
            b"_unknown_flags(%#x)\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (sync_flags) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    }
}
unsafe extern "C" fn shader_dump_precise_flags(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut flags: uint32_t,
) {
    if flags & VKD3DSI_PRECISE_XYZW as uint32_t == 0 {
        return;
    }
    vkd3d_string_buffer_printf(
        &raw mut (*compiler).buffer,
        b" [precise\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    if flags != VKD3DSI_PRECISE_XYZW as uint32_t {
        vkd3d_string_buffer_printf(
            &raw mut (*compiler).buffer,
            b"(%s%s%s%s)\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (if flags & VKD3DSI_PRECISE_X as uint32_t != 0 {
                        b"x\0".as_ptr() as *const ::core::ffi::c_char
                    } else {
                        b"\0".as_ptr() as *const ::core::ffi::c_char
                    }) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (if flags & VKD3DSI_PRECISE_Y as uint32_t != 0 {
                        b"y\0".as_ptr() as *const ::core::ffi::c_char
                    } else {
                        b"\0".as_ptr() as *const ::core::ffi::c_char
                    }) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (if flags & VKD3DSI_PRECISE_Z as uint32_t != 0 {
                        b"z\0".as_ptr() as *const ::core::ffi::c_char
                    } else {
                        b"\0".as_ptr() as *const ::core::ffi::c_char
                    }) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (if flags & VKD3DSI_PRECISE_W as uint32_t != 0 {
                        b"w\0".as_ptr() as *const ::core::ffi::c_char
                    } else {
                        b"\0".as_ptr() as *const ::core::ffi::c_char
                    }) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    vkd3d_string_buffer_printf(
        &raw mut (*compiler).buffer,
        b"]\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
}
unsafe extern "C" fn shader_dump_uav_flags(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut uav_flags: uint32_t,
) {
    if uav_flags
        & vkd3d_shader_uav_flags::VKD3DSUF_GLOBALLY_COHERENT.0 as ::core::ffi::c_int
            as uint32_t != 0
    {
        vkd3d_string_buffer_printf(
            &raw mut (*compiler).buffer,
            b"_glc\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        uav_flags
            &= !(vkd3d_shader_uav_flags::VKD3DSUF_GLOBALLY_COHERENT.0
                as ::core::ffi::c_int) as uint32_t;
    }
    if uav_flags
        & vkd3d_shader_uav_flags::VKD3DSUF_ORDER_PRESERVING_COUNTER.0
            as ::core::ffi::c_int as uint32_t != 0
    {
        vkd3d_string_buffer_printf(
            &raw mut (*compiler).buffer,
            b"_opc\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        uav_flags
            &= !(vkd3d_shader_uav_flags::VKD3DSUF_ORDER_PRESERVING_COUNTER.0
                as ::core::ffi::c_int) as uint32_t;
    }
    if uav_flags
        & vkd3d_shader_uav_flags::VKD3DSUF_RASTERISER_ORDERED_VIEW.0
            as ::core::ffi::c_int as uint32_t != 0
    {
        vkd3d_string_buffer_printf(
            &raw mut (*compiler).buffer,
            b"_rov\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        uav_flags
            &= !(vkd3d_shader_uav_flags::VKD3DSUF_RASTERISER_ORDERED_VIEW.0
                as ::core::ffi::c_int) as uint32_t;
    }
    if uav_flags != 0 {
        vkd3d_string_buffer_printf(
            &raw mut (*compiler).buffer,
            b"_unknown_flags(%#x)\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (uav_flags) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    }
}
unsafe extern "C" fn shader_print_tessellator_domain(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut prefix: *const ::core::ffi::c_char,
    mut d: vkd3d_tessellator_domain,
    mut suffix: *const ::core::ffi::c_char,
) {
    let mut buffer: *mut vkd3d_string_buffer = &raw mut (*compiler).buffer;
    let mut domain: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    match d {
        vkd3d_tessellator_domain::VKD3D_TESSELLATOR_DOMAIN_LINE => {
            domain = b"domain_isoline\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_tessellator_domain::VKD3D_TESSELLATOR_DOMAIN_TRIANGLE => {
            domain = b"domain_tri\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_tessellator_domain::VKD3D_TESSELLATOR_DOMAIN_QUAD => {
            domain = b"domain_quad\0".as_ptr() as *const ::core::ffi::c_char;
        }
        _ => {
            vkd3d_string_buffer_printf(
                buffer,
                b"%s%s<unhandled tessellator domain %#x>%s%s\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (prefix) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.error)
                            as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (d.0) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.reset)
                            as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (suffix) as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
            return;
        }
    }
    vkd3d_string_buffer_printf(
        buffer,
        b"%s%s%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (prefix) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (domain) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (suffix) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn shader_print_tessellator_output_primitive(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut prefix: *const ::core::ffi::c_char,
    mut p: vkd3d_shader_tessellator_output_primitive,
    mut suffix: *const ::core::ffi::c_char,
) {
    let mut buffer: *mut vkd3d_string_buffer = &raw mut (*compiler).buffer;
    let mut primitive: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    match p {
        vkd3d_shader_tessellator_output_primitive::VKD3D_SHADER_TESSELLATOR_OUTPUT_POINT => {
            primitive = b"output_point\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_tessellator_output_primitive::VKD3D_SHADER_TESSELLATOR_OUTPUT_LINE => {
            primitive = b"output_line\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_tessellator_output_primitive::VKD3D_SHADER_TESSELLATOR_OUTPUT_TRIANGLE_CW => {
            primitive = b"output_triangle_cw\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_tessellator_output_primitive::VKD3D_SHADER_TESSELLATOR_OUTPUT_TRIANGLE_CCW => {
            primitive = b"output_triangle_ccw\0".as_ptr() as *const ::core::ffi::c_char;
        }
        _ => {
            vkd3d_string_buffer_printf(
                buffer,
                b"%s%s<unhandled tessellator output primitive %#x>%s%s\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (prefix) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.error)
                            as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (p.0) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.reset)
                            as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (suffix) as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
            return;
        }
    }
    vkd3d_string_buffer_printf(
        buffer,
        b"%s%s%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (prefix) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (primitive) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (suffix) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn shader_print_tessellator_partitioning(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut prefix: *const ::core::ffi::c_char,
    mut p: vkd3d_shader_tessellator_partitioning,
    mut suffix: *const ::core::ffi::c_char,
) {
    let mut buffer: *mut vkd3d_string_buffer = &raw mut (*compiler).buffer;
    let mut partitioning: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    match p {
        vkd3d_shader_tessellator_partitioning::VKD3D_SHADER_TESSELLATOR_PARTITIONING_INTEGER => {
            partitioning = b"partitioning_integer\0".as_ptr()
                as *const ::core::ffi::c_char;
        }
        vkd3d_shader_tessellator_partitioning::VKD3D_SHADER_TESSELLATOR_PARTITIONING_POW2 => {
            partitioning = b"partitioning_pow2\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_tessellator_partitioning::VKD3D_SHADER_TESSELLATOR_PARTITIONING_FRACTIONAL_ODD => {
            partitioning = b"partitioning_fractional_odd\0".as_ptr()
                as *const ::core::ffi::c_char;
        }
        vkd3d_shader_tessellator_partitioning::VKD3D_SHADER_TESSELLATOR_PARTITIONING_FRACTIONAL_EVEN => {
            partitioning = b"partitioning_fractional_even\0".as_ptr()
                as *const ::core::ffi::c_char;
        }
        _ => {
            vkd3d_string_buffer_printf(
                buffer,
                b"%s%s<unhandled tessellator partitioning %#x>%s%s\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (prefix) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.error)
                            as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (p.0) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.reset)
                            as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (suffix) as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
            return;
        }
    }
    vkd3d_string_buffer_printf(
        buffer,
        b"%s%s%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (prefix) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (partitioning) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (suffix) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn shader_print_input_sysval_semantic(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut prefix: *const ::core::ffi::c_char,
    mut semantic: vkd3d_shader_input_sysval_semantic,
    mut suffix: *const ::core::ffi::c_char,
) {
    let mut i: ::core::ffi::c_uint = 0;
    static mut shader_input_sysval_semantic_names: [C2Rust_Unnamed_3; 22] = [
        C2Rust_Unnamed_3 {
            sysval_semantic: vkd3d_shader_input_sysval_semantic::VKD3D_SIV_POSITION,
            sysval_name: b"position\0".as_ptr() as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_3 {
            sysval_semantic: vkd3d_shader_input_sysval_semantic::VKD3D_SIV_CLIP_DISTANCE,
            sysval_name: b"clip_distance\0".as_ptr() as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_3 {
            sysval_semantic: vkd3d_shader_input_sysval_semantic::VKD3D_SIV_CULL_DISTANCE,
            sysval_name: b"cull_distance\0".as_ptr() as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_3 {
            sysval_semantic: vkd3d_shader_input_sysval_semantic::VKD3D_SIV_RENDER_TARGET_ARRAY_INDEX,
            sysval_name: b"render_target_array_index\0".as_ptr()
                as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_3 {
            sysval_semantic: vkd3d_shader_input_sysval_semantic::VKD3D_SIV_VIEWPORT_ARRAY_INDEX,
            sysval_name: b"viewport_array_index\0".as_ptr() as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_3 {
            sysval_semantic: vkd3d_shader_input_sysval_semantic::VKD3D_SIV_VERTEX_ID,
            sysval_name: b"vertex_id\0".as_ptr() as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_3 {
            sysval_semantic: vkd3d_shader_input_sysval_semantic::VKD3D_SIV_INSTANCE_ID,
            sysval_name: b"instance_id\0".as_ptr() as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_3 {
            sysval_semantic: vkd3d_shader_input_sysval_semantic::VKD3D_SIV_PRIMITIVE_ID,
            sysval_name: b"primitive_id\0".as_ptr() as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_3 {
            sysval_semantic: vkd3d_shader_input_sysval_semantic::VKD3D_SIV_IS_FRONT_FACE,
            sysval_name: b"is_front_face\0".as_ptr() as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_3 {
            sysval_semantic: vkd3d_shader_input_sysval_semantic::VKD3D_SIV_SAMPLE_INDEX,
            sysval_name: b"sample_index\0".as_ptr() as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_3 {
            sysval_semantic: vkd3d_shader_input_sysval_semantic::VKD3D_SIV_QUAD_U0_TESS_FACTOR,
            sysval_name: b"finalQuadUeq0EdgeTessFactor\0".as_ptr()
                as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_3 {
            sysval_semantic: vkd3d_shader_input_sysval_semantic::VKD3D_SIV_QUAD_V0_TESS_FACTOR,
            sysval_name: b"finalQuadVeq0EdgeTessFactor\0".as_ptr()
                as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_3 {
            sysval_semantic: vkd3d_shader_input_sysval_semantic::VKD3D_SIV_QUAD_U1_TESS_FACTOR,
            sysval_name: b"finalQuadUeq1EdgeTessFactor\0".as_ptr()
                as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_3 {
            sysval_semantic: vkd3d_shader_input_sysval_semantic::VKD3D_SIV_QUAD_V1_TESS_FACTOR,
            sysval_name: b"finalQuadVeq1EdgeTessFactor\0".as_ptr()
                as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_3 {
            sysval_semantic: vkd3d_shader_input_sysval_semantic::VKD3D_SIV_QUAD_U_INNER_TESS_FACTOR,
            sysval_name: b"finalQuadUInsideTessFactor\0".as_ptr()
                as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_3 {
            sysval_semantic: vkd3d_shader_input_sysval_semantic::VKD3D_SIV_QUAD_V_INNER_TESS_FACTOR,
            sysval_name: b"finalQuadVInsideTessFactor\0".as_ptr()
                as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_3 {
            sysval_semantic: vkd3d_shader_input_sysval_semantic::VKD3D_SIV_TRIANGLE_U_TESS_FACTOR,
            sysval_name: b"finalTriUeq0EdgeTessFactor\0".as_ptr()
                as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_3 {
            sysval_semantic: vkd3d_shader_input_sysval_semantic::VKD3D_SIV_TRIANGLE_V_TESS_FACTOR,
            sysval_name: b"finalTriVeq0EdgeTessFactor\0".as_ptr()
                as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_3 {
            sysval_semantic: vkd3d_shader_input_sysval_semantic::VKD3D_SIV_TRIANGLE_W_TESS_FACTOR,
            sysval_name: b"finalTriWeq0EdgeTessFactor\0".as_ptr()
                as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_3 {
            sysval_semantic: vkd3d_shader_input_sysval_semantic::VKD3D_SIV_TRIANGLE_INNER_TESS_FACTOR,
            sysval_name: b"finalTriInsideTessFactor\0".as_ptr()
                as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_3 {
            sysval_semantic: vkd3d_shader_input_sysval_semantic::VKD3D_SIV_LINE_DETAIL_TESS_FACTOR,
            sysval_name: b"finalLineDetailTessFactor\0".as_ptr()
                as *const ::core::ffi::c_char,
        },
        C2Rust_Unnamed_3 {
            sysval_semantic: vkd3d_shader_input_sysval_semantic::VKD3D_SIV_LINE_DENSITY_TESS_FACTOR,
            sysval_name: b"finalLineDensityTessFactor\0".as_ptr()
                as *const ::core::ffi::c_char,
        },
    ];
    i = 0 as ::core::ffi::c_uint;
    while (i as usize)
        < ::core::mem::size_of::<[C2Rust_Unnamed_3; 22]>()
            .wrapping_div(::core::mem::size_of::<C2Rust_Unnamed_3>())
    {
        if shader_input_sysval_semantic_names[i as usize].sysval_semantic.0 != semantic.0
        {
            i = i.wrapping_add(1);
        } else {
            vkd3d_string_buffer_printf(
                &raw mut (*compiler).buffer,
                b"%s%s%s\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (prefix) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (shader_input_sysval_semantic_names[i as usize]
                            .sysval_name) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (suffix) as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
            return;
        }
    }
    vkd3d_string_buffer_printf(
        &raw mut (*compiler).buffer,
        b"%s%s<unhandled input sysval semantic %#x>%s%s\0".as_ptr()
            as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (prefix) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*compiler).colours.error) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: (semantic.0) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*compiler).colours.reset) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (suffix) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn shader_print_resource_type(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut r#type: vkd3d_shader_resource_type,
) {
    static mut resource_type_names: [*const ::core::ffi::c_char; 11] = [
        b"none\0".as_ptr() as *const ::core::ffi::c_char,
        b"buffer\0".as_ptr() as *const ::core::ffi::c_char,
        b"texture1d\0".as_ptr() as *const ::core::ffi::c_char,
        b"texture2d\0".as_ptr() as *const ::core::ffi::c_char,
        b"texture2dms\0".as_ptr() as *const ::core::ffi::c_char,
        b"texture3d\0".as_ptr() as *const ::core::ffi::c_char,
        b"texturecube\0".as_ptr() as *const ::core::ffi::c_char,
        b"texture1darray\0".as_ptr() as *const ::core::ffi::c_char,
        b"texture2darray\0".as_ptr() as *const ::core::ffi::c_char,
        b"texture2dmsarray\0".as_ptr() as *const ::core::ffi::c_char,
        b"texturecubearray\0".as_ptr() as *const ::core::ffi::c_char,
    ];
    if (r#type.0 as usize)
        < ::core::mem::size_of::<[*const ::core::ffi::c_char; 11]>()
            .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>())
    {
        vkd3d_string_buffer_printf(
            &raw mut (*compiler).buffer,
            b"%s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (resource_type_names[r#type.0 as usize])
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    } else {
        vkd3d_string_buffer_printf(
            &raw mut (*compiler).buffer,
            b"%s<unhandled resource type %#x>%s\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*compiler).colours.error) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (r#type.0) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*compiler).colours.reset) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    };
}
unsafe extern "C" fn shader_print_data_type(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut r#type: vsir_data_type,
) {
    let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    name = vsir_data_type_get_name(r#type, ::core::ptr::null::<::core::ffi::c_char>());
    if !name.is_null() {
        vkd3d_string_buffer_printf(
            &raw mut (*compiler).buffer,
            b"%s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (name) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    } else {
        vkd3d_string_buffer_printf(
            &raw mut (*compiler).buffer,
            b"%s<unhandled data type %#x>%s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*compiler).colours.error) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (r#type.0) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*compiler).colours.reset) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    };
}
unsafe extern "C" fn shader_dump_resource_data_type(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut r#type: *const vsir_data_type,
) {
    let mut i: ::core::ffi::c_int = 0;
    static mut names: [*const ::core::ffi::c_char; 18] = [
        b"bool\0".as_ptr() as *const ::core::ffi::c_char,
        b"half\0".as_ptr() as *const ::core::ffi::c_char,
        b"float\0".as_ptr() as *const ::core::ffi::c_char,
        b"double\0".as_ptr() as *const ::core::ffi::c_char,
        b"int8\0".as_ptr() as *const ::core::ffi::c_char,
        b"int16\0".as_ptr() as *const ::core::ffi::c_char,
        b"int\0".as_ptr() as *const ::core::ffi::c_char,
        b"int64\0".as_ptr() as *const ::core::ffi::c_char,
        b"uint8\0".as_ptr() as *const ::core::ffi::c_char,
        b"uint16\0".as_ptr() as *const ::core::ffi::c_char,
        b"uint\0".as_ptr() as *const ::core::ffi::c_char,
        b"uint64\0".as_ptr() as *const ::core::ffi::c_char,
        b"snorm\0".as_ptr() as *const ::core::ffi::c_char,
        b"unorm\0".as_ptr() as *const ::core::ffi::c_char,
        b"opaque\0".as_ptr() as *const ::core::ffi::c_char,
        b"mixed\0".as_ptr() as *const ::core::ffi::c_char,
        b"<continued>\0".as_ptr() as *const ::core::ffi::c_char,
        b"<unused>\0".as_ptr() as *const ::core::ffi::c_char,
    ];
    vkd3d_string_buffer_printf(
        &raw mut (*compiler).buffer,
        b"(\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    i = 0 as ::core::ffi::c_int;
    while i < 4 as ::core::ffi::c_int {
        let mut t: size_t = (*r#type.offset(i as isize)).0 as size_t;
        vkd3d_string_buffer_printf(
            &raw mut (*compiler).buffer,
            b"%s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (if i == 0 as ::core::ffi::c_int {
                        b"\0".as_ptr() as *const ::core::ffi::c_char
                    } else {
                        b",\0".as_ptr() as *const ::core::ffi::c_char
                    }) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        if t
            < ::core::mem::size_of::<[*const ::core::ffi::c_char; 18]>()
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>())
            && !names[t].is_null()
        {
            vkd3d_string_buffer_printf(
                &raw mut (*compiler).buffer,
                b"%s%s%s\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.r#type)
                            as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (names[t]) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.reset)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        } else {
            vkd3d_string_buffer_printf(
                &raw mut (*compiler).buffer,
                b"%s<unhandled data type %#zx>%s\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.error)
                            as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (t) as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.reset)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
        i += 1;
    }
    vkd3d_string_buffer_printf(
        &raw mut (*compiler).buffer,
        b")\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
}
unsafe extern "C" fn shader_print_dcl_usage(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut prefix: *const ::core::ffi::c_char,
    mut semantic: *const vkd3d_shader_semantic,
    mut flags: uint32_t,
    mut suffix: *const ::core::ffi::c_char,
) {
    let mut buffer: *mut vkd3d_string_buffer = &raw mut (*compiler).buffer;
    let mut usage_idx: ::core::ffi::c_uint = 0;
    let mut usage: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut indexed: bool = false;
    if (*semantic).resource.reg.reg.r#type.0
        == vsir_register_type::VSIR_REGISTER_COMBINED_SAMPLER.0
    {
        match (*semantic).resource_type {
            vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_2D => {
                usage = b"2d\0".as_ptr() as *const ::core::ffi::c_char;
            }
            vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_3D => {
                usage = b"volume\0".as_ptr() as *const ::core::ffi::c_char;
            }
            vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_CUBE => {
                usage = b"cube\0".as_ptr() as *const ::core::ffi::c_char;
            }
            _ => {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"%s%s<unhandled resource type %#x>%s%s\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (prefix) as *const ::core::ffi::c_void,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            pointer: ((*compiler).colours.error)
                                as *const ::core::ffi::c_void,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*semantic).resource_type.0) as u32 as u64,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            pointer: ((*compiler).colours.reset)
                                as *const ::core::ffi::c_void,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (suffix) as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                return;
            }
        }
        vkd3d_string_buffer_printf(
            buffer,
            b"%s%s%s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (prefix) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (usage) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (suffix) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        return;
    }
    if (*semantic).resource.reg.reg.r#type.0
        == vsir_register_type::VSIR_REGISTER_RESOURCE.0
        || (*semantic).resource.reg.reg.r#type.0
            == vsir_register_type::VSIR_REGISTER_UAV.0
    {
        vkd3d_string_buffer_printf(
            buffer,
            b"%s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (prefix) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        if (*semantic).resource.reg.reg.r#type.0
            == vsir_register_type::VSIR_REGISTER_RESOURCE.0
        {
            vkd3d_string_buffer_printf(
                buffer,
                b"resource_\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        shader_print_resource_type(compiler, (*semantic).resource_type);
        if (*semantic).resource_type.0
            == vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_2DMS.0
            || (*semantic).resource_type.0
                == vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_2DMSARRAY.0
        {
            vkd3d_string_buffer_printf(
                buffer,
                b"(%u)\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*semantic).sample_count) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
        if (*semantic).resource.reg.reg.r#type.0
            == vsir_register_type::VSIR_REGISTER_UAV.0
        {
            shader_dump_uav_flags(compiler, flags);
        }
        vkd3d_string_buffer_printf(
            buffer,
            b"%s \0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*compiler).colours.reset) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        shader_dump_resource_data_type(
            compiler,
            &raw const (*semantic).resource_data_type as *const vsir_data_type,
        );
        vkd3d_string_buffer_printf(
            buffer,
            b"%s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (suffix) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        return;
    }
    if !vkd3d_shader_ver_ge(
        &raw mut (*compiler).shader_version,
        3 as ::core::ffi::c_uint,
        0 as ::core::ffi::c_uint,
    )
        && (*compiler).shader_version.r#type.0
            == vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL.0
    {
        return;
    }
    indexed = r#false != 0;
    usage_idx = (*semantic).usage_idx;
    match (*semantic).usage {
        vkd3d_decl_usage::VKD3D_DECL_USAGE_POSITION => {
            usage = b"position\0".as_ptr() as *const ::core::ffi::c_char;
            indexed = r#true != 0;
        }
        vkd3d_decl_usage::VKD3D_DECL_USAGE_BLEND_INDICES => {
            usage = b"blend\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_decl_usage::VKD3D_DECL_USAGE_BLEND_WEIGHT => {
            usage = b"weight\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_decl_usage::VKD3D_DECL_USAGE_NORMAL => {
            usage = b"normal\0".as_ptr() as *const ::core::ffi::c_char;
            indexed = r#true != 0;
        }
        vkd3d_decl_usage::VKD3D_DECL_USAGE_PSIZE => {
            usage = b"psize\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_decl_usage::VKD3D_DECL_USAGE_COLOR => {
            if (*semantic).usage_idx != 0 {
                usage = b"specular\0".as_ptr() as *const ::core::ffi::c_char;
                indexed = r#true != 0;
                usage_idx = usage_idx.wrapping_sub(1);
            } else {
                usage = b"color\0".as_ptr() as *const ::core::ffi::c_char;
            }
        }
        vkd3d_decl_usage::VKD3D_DECL_USAGE_TEXCOORD => {
            usage = b"texcoord\0".as_ptr() as *const ::core::ffi::c_char;
            indexed = r#true != 0;
        }
        vkd3d_decl_usage::VKD3D_DECL_USAGE_TANGENT => {
            usage = b"tangent\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_decl_usage::VKD3D_DECL_USAGE_BINORMAL => {
            usage = b"binormal\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_decl_usage::VKD3D_DECL_USAGE_TESS_FACTOR => {
            usage = b"tessfactor\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_decl_usage::VKD3D_DECL_USAGE_POSITIONT => {
            usage = b"positiont\0".as_ptr() as *const ::core::ffi::c_char;
            indexed = r#true != 0;
        }
        vkd3d_decl_usage::VKD3D_DECL_USAGE_FOG => {
            usage = b"fog\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_decl_usage::VKD3D_DECL_USAGE_DEPTH => {
            usage = b"depth\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_decl_usage::VKD3D_DECL_USAGE_SAMPLE => {
            usage = b"sample\0".as_ptr() as *const ::core::ffi::c_char;
        }
        _ => {
            vkd3d_string_buffer_printf(
                buffer,
                b"%s%s<unhandled usage %#x, index %u>%s%s\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (prefix) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.error)
                            as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*semantic).usage.0) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (usage_idx) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.reset)
                            as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (suffix) as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
            return;
        }
    }
    if indexed {
        vkd3d_string_buffer_printf(
            buffer,
            b"%s%s%u%s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (prefix) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (usage) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (usage_idx) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (suffix) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    } else {
        vkd3d_string_buffer_printf(
            buffer,
            b"%s%s%s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (prefix) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (usage) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (suffix) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    };
}
unsafe extern "C" fn f16_isfinite(mut f: uint16_t) -> bool {
    return f as ::core::ffi::c_int & 0x7c00 as ::core::ffi::c_int
        != 0x7c00 as ::core::ffi::c_int;
}
unsafe extern "C" fn f16_signbit(mut f: uint16_t) -> bool {
    return f as ::core::ffi::c_int & 0x8000 as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn f16_negate(mut f: uint16_t) -> uint16_t {
    return (f as ::core::ffi::c_int ^ 0x8000 as ::core::ffi::c_int) as uint16_t;
}
unsafe extern "C" fn shader_print_f16_literal(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut prefix: *const ::core::ffi::c_char,
    mut f: uint16_t,
    mut suffix: *const ::core::ffi::c_char,
) {
    let mut sign: *const ::core::ffi::c_char = b"\0".as_ptr()
        as *const ::core::ffi::c_char;
    if f16_isfinite(f) as ::core::ffi::c_int != 0
        && f16_signbit(f) as ::core::ffi::c_int != 0
    {
        sign = b"-\0".as_ptr() as *const ::core::ffi::c_char;
        f = f16_negate(f);
    }
    vkd3d_string_buffer_printf(
        &raw mut (*compiler).buffer,
        b"%s%s%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (prefix) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (sign) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*compiler).colours.literal) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    vkd3d_string_buffer_print_f16(&raw mut (*compiler).buffer, f);
    vkd3d_string_buffer_printf(
        &raw mut (*compiler).buffer,
        b"%s%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*compiler).colours.reset) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (suffix) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn shader_print_float_literal(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut prefix: *const ::core::ffi::c_char,
    mut f: ::core::ffi::c_float,
    mut suffix: *const ::core::ffi::c_char,
) {
    let mut sign: *const ::core::ffi::c_char = b"\0".as_ptr()
        as *const ::core::ffi::c_char;
    if f.is_finite() as i32 != 0 && f.is_sign_negative() as ::core::ffi::c_int != 0 {
        sign = b"-\0".as_ptr() as *const ::core::ffi::c_char;
        f = -f;
    }
    vkd3d_string_buffer_printf(
        &raw mut (*compiler).buffer,
        b"%s%s%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (prefix) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (sign) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*compiler).colours.literal) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    vkd3d_string_buffer_print_f32(&raw mut (*compiler).buffer, f);
    vkd3d_string_buffer_printf(
        &raw mut (*compiler).buffer,
        b"%s%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*compiler).colours.reset) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (suffix) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn shader_print_double_literal(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut prefix: *const ::core::ffi::c_char,
    mut d: ::core::ffi::c_double,
    mut suffix: *const ::core::ffi::c_char,
) {
    let mut sign: *const ::core::ffi::c_char = b"\0".as_ptr()
        as *const ::core::ffi::c_char;
    if d.is_finite() as i32 != 0 && d.is_sign_negative() as ::core::ffi::c_int != 0 {
        sign = b"-\0".as_ptr() as *const ::core::ffi::c_char;
        d = -d;
    }
    vkd3d_string_buffer_printf(
        &raw mut (*compiler).buffer,
        b"%s%s%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (prefix) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (sign) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*compiler).colours.literal) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    vkd3d_string_buffer_print_f64(&raw mut (*compiler).buffer, d);
    vkd3d_string_buffer_printf(
        &raw mut (*compiler).buffer,
        b"l%s%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*compiler).colours.reset) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (suffix) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn shader_print_i16_literal(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut prefix: *const ::core::ffi::c_char,
    mut i: int16_t,
    mut suffix: *const ::core::ffi::c_char,
) {
    if (i as ::core::ffi::c_int) < 0 as ::core::ffi::c_int {
        vkd3d_string_buffer_printf(
            &raw mut (*compiler).buffer,
            b"%s-%s%hu%s%s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (prefix) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*compiler).colours.literal) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (-(i as uint16_t as ::core::ffi::c_int)) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*compiler).colours.reset) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (suffix) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    } else {
        vkd3d_string_buffer_printf(
            &raw mut (*compiler).buffer,
            b"%s%s%hd%s%s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (prefix) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*compiler).colours.literal) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (i as ::core::ffi::c_int) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*compiler).colours.reset) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (suffix) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    };
}
unsafe extern "C" fn shader_print_u16_literal(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut prefix: *const ::core::ffi::c_char,
    mut i: uint16_t,
    mut suffix: *const ::core::ffi::c_char,
) {
    vkd3d_string_buffer_printf(
        &raw mut (*compiler).buffer,
        b"%s%s%hu%s%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (prefix) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*compiler).colours.literal) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: (i as ::core::ffi::c_int) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*compiler).colours.reset) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (suffix) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn shader_print_int_literal(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut prefix: *const ::core::ffi::c_char,
    mut i: ::core::ffi::c_int,
    mut suffix: *const ::core::ffi::c_char,
) {
    if i < 0 as ::core::ffi::c_int {
        vkd3d_string_buffer_printf(
            &raw mut (*compiler).buffer,
            b"%s-%s%u%s%s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (prefix) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*compiler).colours.literal) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((i as ::core::ffi::c_uint).wrapping_neg()) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*compiler).colours.reset) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (suffix) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    } else {
        vkd3d_string_buffer_printf(
            &raw mut (*compiler).buffer,
            b"%s%s%d%s%s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (prefix) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*compiler).colours.literal) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (i) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*compiler).colours.reset) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (suffix) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    };
}
unsafe extern "C" fn shader_print_uint_literal(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut prefix: *const ::core::ffi::c_char,
    mut i: ::core::ffi::c_uint,
    mut suffix: *const ::core::ffi::c_char,
) {
    vkd3d_string_buffer_printf(
        &raw mut (*compiler).buffer,
        b"%s%s%u%s%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (prefix) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*compiler).colours.literal) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: (i) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*compiler).colours.reset) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (suffix) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn shader_print_int64_literal(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut prefix: *const ::core::ffi::c_char,
    mut i: int64_t,
    mut suffix: *const ::core::ffi::c_char,
) {
    if i < 0 as int64_t {
        vkd3d_string_buffer_printf(
            &raw mut (*compiler).buffer,
            b"%s-%s%lu%s%s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (prefix) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*compiler).colours.literal) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((i as uint64_t).wrapping_neg()) as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*compiler).colours.reset) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (suffix) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    } else {
        vkd3d_string_buffer_printf(
            &raw mut (*compiler).buffer,
            b"%s%s%ld%s%s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (prefix) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*compiler).colours.literal) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (i) as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*compiler).colours.reset) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (suffix) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    };
}
unsafe extern "C" fn shader_print_uint64_literal(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut prefix: *const ::core::ffi::c_char,
    mut i: uint64_t,
    mut suffix: *const ::core::ffi::c_char,
) {
    vkd3d_string_buffer_printf(
        &raw mut (*compiler).buffer,
        b"%s%s%lu%s%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (prefix) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*compiler).colours.literal) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: (i) as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*compiler).colours.reset) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (suffix) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn shader_print_hex_literal(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut prefix: *const ::core::ffi::c_char,
    mut i: ::core::ffi::c_uint,
    mut suffix: *const ::core::ffi::c_char,
) {
    vkd3d_string_buffer_printf(
        &raw mut (*compiler).buffer,
        b"%s%s0x%08x%s%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (prefix) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*compiler).colours.literal) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: (i) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*compiler).colours.reset) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (suffix) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn shader_print_bool_literal(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut prefix: *const ::core::ffi::c_char,
    mut b: ::core::ffi::c_uint,
    mut suffix: *const ::core::ffi::c_char,
) {
    vkd3d_string_buffer_printf(
        &raw mut (*compiler).buffer,
        b"%s%s%s%s%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (prefix) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*compiler).colours.literal) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (if b != 0 {
                    b"true\0".as_ptr() as *const ::core::ffi::c_char
                } else {
                    b"false\0".as_ptr() as *const ::core::ffi::c_char
                }) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*compiler).colours.reset) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (suffix) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn shader_print_untyped_literal(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut prefix: *const ::core::ffi::c_char,
    mut u: uint32_t,
    mut suffix: *const ::core::ffi::c_char,
) {
    let mut value: C2Rust_Unnamed_2 = C2Rust_Unnamed_2 { u: 0 };
    let mut exponent: ::core::ffi::c_uint = u as ::core::ffi::c_uint
        >> 23 as ::core::ffi::c_int & 0xff as ::core::ffi::c_uint;
    value.u = u;
    if exponent != 0 as ::core::ffi::c_uint && exponent != 0xff as ::core::ffi::c_uint {
        return shader_print_float_literal(compiler, prefix, value.f, suffix);
    }
    if u <= 10000 as uint32_t {
        return shader_print_uint_literal(
            compiler,
            prefix,
            value.u as ::core::ffi::c_uint,
            suffix,
        );
    }
    return shader_print_hex_literal(
        compiler,
        prefix,
        value.u as ::core::ffi::c_uint,
        suffix,
    );
}
unsafe extern "C" fn shader_print_subscript(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut offset: ::core::ffi::c_uint,
    mut rel_addr: *const vsir_src_operand,
) {
    if !rel_addr.is_null() {
        shader_print_src_operand(
            compiler,
            b"[\0".as_ptr() as *const ::core::ffi::c_char,
            rel_addr,
            b" + \0".as_ptr() as *const ::core::ffi::c_char,
        );
    }
    shader_print_uint_literal(
        compiler,
        if !rel_addr.is_null() {
            b"\0".as_ptr() as *const ::core::ffi::c_char
        } else {
            b"[\0".as_ptr() as *const ::core::ffi::c_char
        },
        offset,
        b"]\0".as_ptr() as *const ::core::ffi::c_char,
    );
}
unsafe extern "C" fn shader_print_subscript_range(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut offset_first: ::core::ffi::c_uint,
    mut offset_last: ::core::ffi::c_uint,
) {
    shader_print_uint_literal(
        compiler,
        b"[\0".as_ptr() as *const ::core::ffi::c_char,
        offset_first,
        b":\0".as_ptr() as *const ::core::ffi::c_char,
    );
    if offset_last != !(0 as ::core::ffi::c_uint) {
        shader_print_uint_literal(
            compiler,
            b"\0".as_ptr() as *const ::core::ffi::c_char,
            offset_last,
            b"]\0".as_ptr() as *const ::core::ffi::c_char,
        );
    } else {
        vkd3d_string_buffer_printf(
            &raw mut (*compiler).buffer,
            b"*]\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    };
}
unsafe extern "C" fn shader_print_operand(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut prefix: *const ::core::ffi::c_char,
    mut reg: *const vsir_operand,
    mut is_declaration: bool,
    mut suffix: *const ::core::ffi::c_char,
) {
    let mut buffer: *mut vkd3d_string_buffer = &raw mut (*compiler).buffer;
    let mut offset: ::core::ffi::c_uint = (*reg).idx[0usize].offset;
    let mut is_descriptor: bool = r#false != 0;
    let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    static mut rastout_reg_names: [*const ::core::ffi::c_char; 3] = [
        b"oPos\0".as_ptr() as *const ::core::ffi::c_char,
        b"oFog\0".as_ptr() as *const ::core::ffi::c_char,
        b"oPts\0".as_ptr() as *const ::core::ffi::c_char,
    ];
    static mut misctype_reg_names: [*const ::core::ffi::c_char; 2] = [
        b"vPos\0".as_ptr() as *const ::core::ffi::c_char,
        b"vFace\0".as_ptr() as *const ::core::ffi::c_char,
    ];
    vkd3d_string_buffer_printf(
        buffer,
        b"%s%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (prefix) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (if (*reg).r#type.0 == vsir_register_type::VSIR_REGISTER_LABEL.0
                {
                    (*compiler).colours.label
                } else {
                    (*compiler).colours.reg
                }) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    's_71: {
        match (*reg).r#type {
            vsir_register_type::VSIR_REGISTER_RASTOUT => {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"%s\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (rastout_reg_names[offset as usize])
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                break 's_71;
            }
            vsir_register_type::VSIR_REGISTER_MISCTYPE => {
                if offset > 1 as ::core::ffi::c_uint {
                    vkd3d_string_buffer_printf(
                        buffer,
                        b"%s<unhandled misctype %#x>%s\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                pointer: ((*compiler).colours.error)
                                    as *const ::core::ffi::c_void,
                            },
                            crate::c2rust_stable_varargs::Slot {
                                integer: (offset) as u32 as u64,
                            },
                            crate::c2rust_stable_varargs::Slot {
                                pointer: ((*compiler).colours.reset)
                                    as *const ::core::ffi::c_void,
                            },
                        ]
                            .as_ptr(),
                    );
                } else {
                    vkd3d_string_buffer_printf(
                        buffer,
                        b"%s\0".as_ptr() as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                pointer: (misctype_reg_names[offset as usize])
                                    as *const ::core::ffi::c_void,
                            },
                        ]
                            .as_ptr(),
                    );
                }
                break 's_71;
            }
            vsir_register_type::VSIR_REGISTER_COMBINED_SAMPLER
            | vsir_register_type::VSIR_REGISTER_SAMPLER
            | vsir_register_type::VSIR_REGISTER_CONSTBUFFER
            | vsir_register_type::VSIR_REGISTER_RESOURCE
            | vsir_register_type::VSIR_REGISTER_UAV => {
                is_descriptor = r#true != 0;
            }
            _ => {}
        }
        name = vsir_register_type_get_name(
            (*reg).r#type,
            ::core::ptr::null::<::core::ffi::c_char>(),
        );
        if !name.is_null() {
            vkd3d_string_buffer_printf(
                buffer,
                b"%s\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (name) as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        } else {
            vkd3d_string_buffer_printf(
                buffer,
                b"%s<unhandled register type %#x>%s\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.error)
                            as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*reg).r#type.0) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.reset)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
    }
    if (*reg).r#type.0 == vsir_register_type::VSIR_REGISTER_IMMCONST.0 {
        let mut untyped: bool = r#false != 0;
        match (*(*compiler).current).opcode {
            vkd3d_shader_opcode::VSIR_OP_MOV | vkd3d_shader_opcode::VSIR_OP_MOVC => {
                untyped = r#true != 0;
            }
            _ => {}
        }
        vkd3d_string_buffer_printf(
            buffer,
            b"%s(\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*compiler).colours.reset) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        match (*reg).dimension {
            vsir_dimension::VSIR_DIMENSION_SCALAR => {
                match (*reg).data_type {
                    vsir_data_type::VSIR_DATA_BOOL => {
                        shader_print_bool_literal(
                            compiler,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                            (*reg).u.immconst_u32[0usize] as ::core::ffi::c_uint,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                        );
                    }
                    vsir_data_type::VSIR_DATA_F16 => {
                        shader_print_f16_literal(
                            compiler,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                            (*reg).u.immconst_u32[0usize] as uint16_t,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                        );
                    }
                    vsir_data_type::VSIR_DATA_F32 => {
                        if untyped {
                            shader_print_untyped_literal(
                                compiler,
                                b"\0".as_ptr() as *const ::core::ffi::c_char,
                                (*reg).u.immconst_u32[0usize],
                                b"\0".as_ptr() as *const ::core::ffi::c_char,
                            );
                        } else {
                            shader_print_float_literal(
                                compiler,
                                b"\0".as_ptr() as *const ::core::ffi::c_char,
                                (*reg).u.immconst_f32[0usize],
                                b"\0".as_ptr() as *const ::core::ffi::c_char,
                            );
                        }
                    }
                    vsir_data_type::VSIR_DATA_I16 => {
                        shader_print_i16_literal(
                            compiler,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                            (*reg).u.immconst_u32[0usize] as int16_t,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                        );
                    }
                    vsir_data_type::VSIR_DATA_I32 => {
                        shader_print_int_literal(
                            compiler,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                            (*reg).u.immconst_u32[0usize] as ::core::ffi::c_int,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                        );
                    }
                    vsir_data_type::VSIR_DATA_U16 => {
                        shader_print_u16_literal(
                            compiler,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                            (*reg).u.immconst_u32[0usize] as uint16_t,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                        );
                    }
                    vsir_data_type::VSIR_DATA_U32 => {
                        shader_print_uint_literal(
                            compiler,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                            (*reg).u.immconst_u32[0usize] as ::core::ffi::c_uint,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                        );
                    }
                    _ => {
                        vkd3d_string_buffer_printf(
                            buffer,
                            b"%s<unhandled data type %#x>%s\0".as_ptr()
                                as *const ::core::ffi::c_char,
                            [
                                crate::c2rust_stable_varargs::Slot {
                                    pointer: ((*compiler).colours.error)
                                        as *const ::core::ffi::c_void,
                                },
                                crate::c2rust_stable_varargs::Slot {
                                    integer: ((*reg).data_type.0) as u32 as u64,
                                },
                                crate::c2rust_stable_varargs::Slot {
                                    pointer: ((*compiler).colours.reset)
                                        as *const ::core::ffi::c_void,
                                },
                            ]
                                .as_ptr(),
                        );
                    }
                }
            }
            vsir_dimension::VSIR_DIMENSION_VEC4 => {
                match (*reg).data_type {
                    vsir_data_type::VSIR_DATA_BOOL => {
                        shader_print_bool_literal(
                            compiler,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                            (*reg).u.immconst_u32[0usize] as ::core::ffi::c_uint,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                        );
                        shader_print_bool_literal(
                            compiler,
                            b", \0".as_ptr() as *const ::core::ffi::c_char,
                            (*reg).u.immconst_u32[1usize] as ::core::ffi::c_uint,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                        );
                        shader_print_bool_literal(
                            compiler,
                            b", \0".as_ptr() as *const ::core::ffi::c_char,
                            (*reg).u.immconst_u32[2usize] as ::core::ffi::c_uint,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                        );
                        shader_print_bool_literal(
                            compiler,
                            b", \0".as_ptr() as *const ::core::ffi::c_char,
                            (*reg).u.immconst_u32[3usize] as ::core::ffi::c_uint,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                        );
                    }
                    vsir_data_type::VSIR_DATA_F16 => {
                        shader_print_f16_literal(
                            compiler,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                            (*reg).u.immconst_u32[0usize] as uint16_t,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                        );
                        shader_print_f16_literal(
                            compiler,
                            b", \0".as_ptr() as *const ::core::ffi::c_char,
                            (*reg).u.immconst_u32[1usize] as uint16_t,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                        );
                        shader_print_f16_literal(
                            compiler,
                            b", \0".as_ptr() as *const ::core::ffi::c_char,
                            (*reg).u.immconst_u32[2usize] as uint16_t,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                        );
                        shader_print_f16_literal(
                            compiler,
                            b", \0".as_ptr() as *const ::core::ffi::c_char,
                            (*reg).u.immconst_u32[3usize] as uint16_t,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                        );
                    }
                    vsir_data_type::VSIR_DATA_F32 => {
                        if untyped {
                            shader_print_untyped_literal(
                                compiler,
                                b"\0".as_ptr() as *const ::core::ffi::c_char,
                                (*reg).u.immconst_u32[0usize],
                                b"\0".as_ptr() as *const ::core::ffi::c_char,
                            );
                            shader_print_untyped_literal(
                                compiler,
                                b", \0".as_ptr() as *const ::core::ffi::c_char,
                                (*reg).u.immconst_u32[1usize],
                                b"\0".as_ptr() as *const ::core::ffi::c_char,
                            );
                            shader_print_untyped_literal(
                                compiler,
                                b", \0".as_ptr() as *const ::core::ffi::c_char,
                                (*reg).u.immconst_u32[2usize],
                                b"\0".as_ptr() as *const ::core::ffi::c_char,
                            );
                            shader_print_untyped_literal(
                                compiler,
                                b", \0".as_ptr() as *const ::core::ffi::c_char,
                                (*reg).u.immconst_u32[3usize],
                                b"\0".as_ptr() as *const ::core::ffi::c_char,
                            );
                        } else {
                            shader_print_float_literal(
                                compiler,
                                b"\0".as_ptr() as *const ::core::ffi::c_char,
                                (*reg).u.immconst_f32[0usize],
                                b"\0".as_ptr() as *const ::core::ffi::c_char,
                            );
                            shader_print_float_literal(
                                compiler,
                                b", \0".as_ptr() as *const ::core::ffi::c_char,
                                (*reg).u.immconst_f32[1usize],
                                b"\0".as_ptr() as *const ::core::ffi::c_char,
                            );
                            shader_print_float_literal(
                                compiler,
                                b", \0".as_ptr() as *const ::core::ffi::c_char,
                                (*reg).u.immconst_f32[2usize],
                                b"\0".as_ptr() as *const ::core::ffi::c_char,
                            );
                            shader_print_float_literal(
                                compiler,
                                b", \0".as_ptr() as *const ::core::ffi::c_char,
                                (*reg).u.immconst_f32[3usize],
                                b"\0".as_ptr() as *const ::core::ffi::c_char,
                            );
                        }
                    }
                    vsir_data_type::VSIR_DATA_I16 => {
                        shader_print_i16_literal(
                            compiler,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                            (*reg).u.immconst_u32[0usize] as int16_t,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                        );
                        shader_print_i16_literal(
                            compiler,
                            b", \0".as_ptr() as *const ::core::ffi::c_char,
                            (*reg).u.immconst_u32[1usize] as int16_t,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                        );
                        shader_print_i16_literal(
                            compiler,
                            b", \0".as_ptr() as *const ::core::ffi::c_char,
                            (*reg).u.immconst_u32[2usize] as int16_t,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                        );
                        shader_print_i16_literal(
                            compiler,
                            b", \0".as_ptr() as *const ::core::ffi::c_char,
                            (*reg).u.immconst_u32[3usize] as int16_t,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                        );
                    }
                    vsir_data_type::VSIR_DATA_I32 => {
                        shader_print_int_literal(
                            compiler,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                            (*reg).u.immconst_u32[0usize] as ::core::ffi::c_int,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                        );
                        shader_print_int_literal(
                            compiler,
                            b", \0".as_ptr() as *const ::core::ffi::c_char,
                            (*reg).u.immconst_u32[1usize] as ::core::ffi::c_int,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                        );
                        shader_print_int_literal(
                            compiler,
                            b", \0".as_ptr() as *const ::core::ffi::c_char,
                            (*reg).u.immconst_u32[2usize] as ::core::ffi::c_int,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                        );
                        shader_print_int_literal(
                            compiler,
                            b", \0".as_ptr() as *const ::core::ffi::c_char,
                            (*reg).u.immconst_u32[3usize] as ::core::ffi::c_int,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                        );
                    }
                    vsir_data_type::VSIR_DATA_U16 => {
                        shader_print_u16_literal(
                            compiler,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                            (*reg).u.immconst_u32[0usize] as uint16_t,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                        );
                        shader_print_u16_literal(
                            compiler,
                            b", \0".as_ptr() as *const ::core::ffi::c_char,
                            (*reg).u.immconst_u32[1usize] as uint16_t,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                        );
                        shader_print_u16_literal(
                            compiler,
                            b", \0".as_ptr() as *const ::core::ffi::c_char,
                            (*reg).u.immconst_u32[2usize] as uint16_t,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                        );
                        shader_print_u16_literal(
                            compiler,
                            b", \0".as_ptr() as *const ::core::ffi::c_char,
                            (*reg).u.immconst_u32[3usize] as uint16_t,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                        );
                    }
                    vsir_data_type::VSIR_DATA_U32 => {
                        shader_print_uint_literal(
                            compiler,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                            (*reg).u.immconst_u32[0usize] as ::core::ffi::c_uint,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                        );
                        shader_print_uint_literal(
                            compiler,
                            b", \0".as_ptr() as *const ::core::ffi::c_char,
                            (*reg).u.immconst_u32[1usize] as ::core::ffi::c_uint,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                        );
                        shader_print_uint_literal(
                            compiler,
                            b", \0".as_ptr() as *const ::core::ffi::c_char,
                            (*reg).u.immconst_u32[2usize] as ::core::ffi::c_uint,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                        );
                        shader_print_uint_literal(
                            compiler,
                            b", \0".as_ptr() as *const ::core::ffi::c_char,
                            (*reg).u.immconst_u32[3usize] as ::core::ffi::c_uint,
                            b"\0".as_ptr() as *const ::core::ffi::c_char,
                        );
                    }
                    _ => {
                        vkd3d_string_buffer_printf(
                            buffer,
                            b"%s<unhandled data type %#x>%s\0".as_ptr()
                                as *const ::core::ffi::c_char,
                            [
                                crate::c2rust_stable_varargs::Slot {
                                    pointer: ((*compiler).colours.error)
                                        as *const ::core::ffi::c_void,
                                },
                                crate::c2rust_stable_varargs::Slot {
                                    integer: ((*reg).data_type.0) as u32 as u64,
                                },
                                crate::c2rust_stable_varargs::Slot {
                                    pointer: ((*compiler).colours.reset)
                                        as *const ::core::ffi::c_void,
                                },
                            ]
                                .as_ptr(),
                        );
                    }
                }
            }
            _ => {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"%s<unhandled immconst dimension %#x>%s\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: ((*compiler).colours.error)
                                as *const ::core::ffi::c_void,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*reg).dimension.0) as u32 as u64,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            pointer: ((*compiler).colours.reset)
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
            }
        }
        vkd3d_string_buffer_printf(
            buffer,
            b")\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    } else if (*reg).r#type.0 == vsir_register_type::VSIR_REGISTER_IMMCONST64.0 {
        vkd3d_string_buffer_printf(
            buffer,
            b"%s(\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*compiler).colours.reset) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        if (*reg).dimension.0 == vsir_dimension::VSIR_DIMENSION_SCALAR.0
            || (*reg).dimension.0 == vsir_dimension::VSIR_DIMENSION_VEC4.0
        {
            if (*reg).data_type.0 == vsir_data_type::VSIR_DATA_F64.0 {
                shader_print_double_literal(
                    compiler,
                    b"\0".as_ptr() as *const ::core::ffi::c_char,
                    (*reg).u.immconst_f64[0usize],
                    b"\0".as_ptr() as *const ::core::ffi::c_char,
                );
                if (*reg).dimension.0 == vsir_dimension::VSIR_DIMENSION_VEC4.0 {
                    shader_print_double_literal(
                        compiler,
                        b", \0".as_ptr() as *const ::core::ffi::c_char,
                        (*reg).u.immconst_f64[1usize],
                        b"\0".as_ptr() as *const ::core::ffi::c_char,
                    );
                }
            } else if (*reg).data_type.0 == vsir_data_type::VSIR_DATA_I64.0 {
                shader_print_int64_literal(
                    compiler,
                    b"\0".as_ptr() as *const ::core::ffi::c_char,
                    (*reg).u.immconst_u64[0usize] as int64_t,
                    b"\0".as_ptr() as *const ::core::ffi::c_char,
                );
                if (*reg).dimension.0 == vsir_dimension::VSIR_DIMENSION_VEC4.0 {
                    shader_print_int64_literal(
                        compiler,
                        b"\0".as_ptr() as *const ::core::ffi::c_char,
                        (*reg).u.immconst_u64[1usize] as int64_t,
                        b"\0".as_ptr() as *const ::core::ffi::c_char,
                    );
                }
            } else if (*reg).data_type.0 == vsir_data_type::VSIR_DATA_U64.0 {
                shader_print_uint64_literal(
                    compiler,
                    b"\0".as_ptr() as *const ::core::ffi::c_char,
                    (*reg).u.immconst_u64[0usize],
                    b"\0".as_ptr() as *const ::core::ffi::c_char,
                );
                if (*reg).dimension.0 == vsir_dimension::VSIR_DIMENSION_VEC4.0 {
                    shader_print_uint64_literal(
                        compiler,
                        b"\0".as_ptr() as *const ::core::ffi::c_char,
                        (*reg).u.immconst_u64[1usize],
                        b"\0".as_ptr() as *const ::core::ffi::c_char,
                    );
                }
            } else {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"%s<unhandled data type %#x>%s\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: ((*compiler).colours.error)
                                as *const ::core::ffi::c_void,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*reg).data_type.0) as u32 as u64,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            pointer: ((*compiler).colours.reset)
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
            }
        } else {
            vkd3d_string_buffer_printf(
                buffer,
                b"%s<unhandled immconst64 dimension %#x>%s\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.error)
                            as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*reg).dimension.0) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.reset)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
        vkd3d_string_buffer_printf(
            buffer,
            b")\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    } else if (*compiler).flags.0 & vsir_asm_flags::VSIR_ASM_FLAG_DUMP_ALL_INDICES.0 != 0
    {
        let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
        if (*reg).idx_count == 0 as ::core::ffi::c_uint
            || !(*reg).idx[0usize].rel_addr.is_null()
        {
            vkd3d_string_buffer_printf(
                buffer,
                b"%s\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.reset)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        } else {
            vkd3d_string_buffer_printf(
                buffer,
                b"%u%s\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (offset) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.reset)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
            i = 1 as ::core::ffi::c_uint;
        }
        while i < (*reg).idx_count {
            shader_print_subscript(
                compiler,
                (*reg).idx[i as usize].offset,
                (*reg).idx[i as usize].rel_addr,
            );
            i = i.wrapping_add(1);
        }
    } else if (*reg).r#type.0 != vsir_register_type::VSIR_REGISTER_RASTOUT.0
        && (*reg).r#type.0 != vsir_register_type::VSIR_REGISTER_MISCTYPE.0
        && (*reg).r#type.0 != vsir_register_type::VSIR_REGISTER_NULL.0
        && (*reg).r#type.0 != vsir_register_type::VSIR_REGISTER_DEPTHOUT.0
    {
        if (*reg).idx_count != 0 {
            let mut is_sm_5_1: bool = vkd3d_shader_ver_ge(
                &raw mut (*compiler).shader_version,
                5 as ::core::ffi::c_uint,
                1 as ::core::ffi::c_uint,
            );
            if !(*reg).idx[0usize].rel_addr.is_null()
                || (*reg).r#type.0 == vsir_register_type::VSIR_REGISTER_IMMCONSTBUFFER.0
                || (*reg).r#type.0 == vsir_register_type::VSIR_REGISTER_INCONTROLPOINT.0
                || (*reg).r#type.0 == vsir_register_type::VSIR_REGISTER_OUTCONTROLPOINT.0
                || (*reg).r#type.0 == vsir_register_type::VSIR_REGISTER_INPUT.0
                    && ((*compiler).shader_version.r#type.0
                        == vkd3d_shader_type::VKD3D_SHADER_TYPE_GEOMETRY.0
                        || (*compiler).shader_version.r#type.0
                            == vkd3d_shader_type::VKD3D_SHADER_TYPE_HULL.0)
            {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"%s\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: ((*compiler).colours.reset)
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                shader_print_subscript(compiler, offset, (*reg).idx[0usize].rel_addr);
            } else {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"%u%s\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: (offset) as u32 as u64,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            pointer: ((*compiler).colours.reset)
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
            }
            if is_descriptor as ::core::ffi::c_int != 0
                && is_declaration as ::core::ffi::c_int != 0
                && is_sm_5_1 as ::core::ffi::c_int != 0
            {
                shader_print_subscript_range(
                    compiler,
                    (*reg).idx[1usize].offset,
                    (*reg).idx[2usize].offset,
                );
            } else if (*reg).r#type.0 != vsir_register_type::VSIR_REGISTER_SSA.0 {
                if (*reg).idx_count > 1 as ::core::ffi::c_uint
                    && (!is_descriptor || is_sm_5_1 as ::core::ffi::c_int != 0)
                {
                    shader_print_subscript(
                        compiler,
                        (*reg).idx[1usize].offset,
                        (*reg).idx[1usize].rel_addr,
                    );
                }
                if (*reg).idx_count > 2 as ::core::ffi::c_uint {
                    shader_print_subscript(
                        compiler,
                        (*reg).idx[2usize].offset,
                        (*reg).idx[2usize].rel_addr,
                    );
                }
            }
        } else {
            vkd3d_string_buffer_printf(
                buffer,
                b"%s\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.reset)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
        if (*reg).r#type.0 == vsir_register_type::VSIR_REGISTER_FUNCTIONPOINTER.0 {
            shader_print_subscript(
                compiler,
                (*reg).u.fp_body_idx,
                ::core::ptr::null::<vsir_src_operand>(),
            );
        }
    } else {
        vkd3d_string_buffer_printf(
            buffer,
            b"%s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*compiler).colours.reset) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    vkd3d_string_buffer_printf(
        buffer,
        b"%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (suffix) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn shader_print_precision(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut reg: *const vsir_operand,
) {
    let mut buffer: *mut vkd3d_string_buffer = &raw mut (*compiler).buffer;
    let mut precision: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    if (*reg).precision.0
        == vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT.0
    {
        return;
    }
    match (*reg).precision {
        vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_MIN_FLOAT_16 => {
            precision = b"min16f\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_MIN_FLOAT_10 => {
            precision = b"min2_8f\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_MIN_INT_16 => {
            precision = b"min16i\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_MIN_UINT_16 => {
            precision = b"min16u\0".as_ptr() as *const ::core::ffi::c_char;
        }
        _ => {
            vkd3d_string_buffer_printf(
                buffer,
                b" {%s<unhandled precision %#x>%s}\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.error)
                            as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*reg).precision.0) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.reset)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
            return;
        }
    }
    vkd3d_string_buffer_printf(
        buffer,
        b" {%s%s%s}\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*compiler).colours.modifier) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (precision) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*compiler).colours.reset) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn shader_print_non_uniform(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut reg: *const vsir_operand,
) {
    if (*reg).non_uniform {
        vkd3d_string_buffer_printf(
            &raw mut (*compiler).buffer,
            b" {%snonuniform%s}\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*compiler).colours.modifier) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*compiler).colours.reset) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
}
unsafe extern "C" fn shader_print_reg_type(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut prefix: *const ::core::ffi::c_char,
    mut reg: *const vsir_operand,
    mut suffix: *const ::core::ffi::c_char,
) {
    static mut dimensions: [*const ::core::ffi::c_char; 3] = [
        b"\0".as_ptr() as *const ::core::ffi::c_char,
        b"s:\0".as_ptr() as *const ::core::ffi::c_char,
        b"v4:\0".as_ptr() as *const ::core::ffi::c_char,
    ];
    let mut buffer: *mut vkd3d_string_buffer = &raw mut (*compiler).buffer;
    let mut dimension: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    if (*compiler).flags.0 & vsir_asm_flags::VSIR_ASM_FLAG_DUMP_TYPES.0 == 0 {
        vkd3d_string_buffer_printf(
            buffer,
            b"%s%s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (prefix) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (suffix) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        return;
    }
    if (*reg).data_type.0 == vsir_data_type::VSIR_DATA_UNUSED.0 {
        return;
    }
    if ((*reg).dimension.0 as usize)
        < ::core::mem::size_of::<[*const ::core::ffi::c_char; 3]>()
            .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>())
    {
        dimension = dimensions[(*reg).dimension.0 as usize];
    } else {
        dimension = b"??\0".as_ptr() as *const ::core::ffi::c_char;
    }
    vkd3d_string_buffer_printf(
        buffer,
        b" %s<%s%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (prefix) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*compiler).colours.r#type) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (dimension) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    shader_print_data_type(compiler, (*reg).data_type);
    vkd3d_string_buffer_printf(
        buffer,
        b"%s>%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*compiler).colours.reset) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (suffix) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn shader_print_indexable_temp_data_type(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut t: *const vkd3d_shader_indexable_temp,
) {
    let mut buffer: *mut vkd3d_string_buffer = &raw mut (*compiler).buffer;
    if (*compiler).flags.0 & vsir_asm_flags::VSIR_ASM_FLAG_DUMP_TYPES.0 == 0 {
        return;
    }
    if (*t).component_count > 1 as ::core::ffi::c_uint {
        vkd3d_string_buffer_printf(
            buffer,
            b" <v%u:\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*t).component_count) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    } else {
        vkd3d_string_buffer_printf(
            buffer,
            b" <s:\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    shader_print_data_type(compiler, (*t).data_type);
    vkd3d_string_buffer_printf(
        buffer,
        b">\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
}
unsafe extern "C" fn shader_print_write_mask(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut prefix: *const ::core::ffi::c_char,
    mut mask: uint32_t,
    mut suffix: *const ::core::ffi::c_char,
) {
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut buffer: [::core::ffi::c_char; 5] = [0; 5];
    if mask == 0 as uint32_t {
        vkd3d_string_buffer_printf(
            &raw mut (*compiler).buffer,
            b"%s%s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (prefix) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (suffix) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        return;
    }
    if mask & VKD3DSP_WRITEMASK_0 as uint32_t != 0 {
        let c2rust_fresh0 = i;
        i = i.wrapping_add(1);
        buffer[c2rust_fresh0 as usize] = 'x' as ::core::ffi::c_char;
    }
    if mask & VKD3DSP_WRITEMASK_1 as uint32_t != 0 {
        let c2rust_fresh1 = i;
        i = i.wrapping_add(1);
        buffer[c2rust_fresh1 as usize] = 'y' as ::core::ffi::c_char;
    }
    if mask & VKD3DSP_WRITEMASK_2 as uint32_t != 0 {
        let c2rust_fresh2 = i;
        i = i.wrapping_add(1);
        buffer[c2rust_fresh2 as usize] = 'z' as ::core::ffi::c_char;
    }
    if mask & VKD3DSP_WRITEMASK_3 as uint32_t != 0 {
        let c2rust_fresh3 = i;
        i = i.wrapping_add(1);
        buffer[c2rust_fresh3 as usize] = 'w' as ::core::ffi::c_char;
    }
    let c2rust_fresh4 = i;
    i = i.wrapping_add(1);
    buffer[c2rust_fresh4 as usize] = '\0' as ::core::ffi::c_char;
    vkd3d_string_buffer_printf(
        &raw mut (*compiler).buffer,
        b"%s.%s%s%s%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (prefix) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*compiler).colours.write_mask) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (&raw mut buffer as *mut ::core::ffi::c_char)
                    as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*compiler).colours.reset) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (suffix) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn shader_print_dst_operand(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut prefix: *const ::core::ffi::c_char,
    mut dst: *const vsir_dst_operand,
    mut is_declaration: bool,
    mut suffix: *const ::core::ffi::c_char,
) {
    let mut write_mask: uint32_t = (*dst).write_mask;
    shader_print_operand(
        compiler,
        prefix,
        &raw const (*dst).reg,
        is_declaration,
        b"\0".as_ptr() as *const ::core::ffi::c_char,
    );
    if write_mask != 0 && (*dst).reg.dimension.0 == vsir_dimension::VSIR_DIMENSION_VEC4.0
    {
        if data_type_is_64_bit((*dst).reg.data_type) {
            write_mask = vsir_write_mask_32_from_64(write_mask);
        }
        shader_print_write_mask(
            compiler,
            b"\0".as_ptr() as *const ::core::ffi::c_char,
            write_mask,
            b"\0".as_ptr() as *const ::core::ffi::c_char,
        );
    }
    shader_print_precision(compiler, &raw const (*dst).reg);
    shader_print_non_uniform(compiler, &raw const (*dst).reg);
    shader_print_reg_type(
        compiler,
        b"\0".as_ptr() as *const ::core::ffi::c_char,
        &raw const (*dst).reg,
        suffix,
    );
}
unsafe extern "C" fn shader_print_src_operand(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut prefix: *const ::core::ffi::c_char,
    mut src: *const vsir_src_operand,
    mut suffix: *const ::core::ffi::c_char,
) {
    let mut src_modifier: vkd3d_shader_src_modifier = (*crate::required(src)).modifiers;
    let mut buffer: *mut vkd3d_string_buffer = &raw mut (*compiler).buffer;
    let mut swizzle: uint32_t = (*crate::required(src)).swizzle;
    let mut modifier: *const ::core::ffi::c_char = b"\0".as_ptr()
        as *const ::core::ffi::c_char;
    let mut is_abs: bool = r#false != 0;
    if src_modifier.0 == vkd3d_shader_src_modifier::VKD3DSPSM_NEG.0
        || src_modifier.0 == vkd3d_shader_src_modifier::VKD3DSPSM_BIASNEG.0
        || src_modifier.0 == vkd3d_shader_src_modifier::VKD3DSPSM_SIGNNEG.0
        || src_modifier.0 == vkd3d_shader_src_modifier::VKD3DSPSM_X2NEG.0
        || src_modifier.0 == vkd3d_shader_src_modifier::VKD3DSPSM_ABSNEG.0
    {
        modifier = b"-\0".as_ptr() as *const ::core::ffi::c_char;
    } else if src_modifier.0 == vkd3d_shader_src_modifier::VKD3DSPSM_COMP.0 {
        modifier = b"1-\0".as_ptr() as *const ::core::ffi::c_char;
    } else if src_modifier.0 == vkd3d_shader_src_modifier::VKD3DSPSM_NOT.0 {
        modifier = b"!\0".as_ptr() as *const ::core::ffi::c_char;
    }
    vkd3d_string_buffer_printf(
        buffer,
        b"%s%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (prefix) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (modifier) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    if src_modifier.0 == vkd3d_shader_src_modifier::VKD3DSPSM_ABS.0
        || src_modifier.0 == vkd3d_shader_src_modifier::VKD3DSPSM_ABSNEG.0
    {
        is_abs = r#true != 0;
    }
    shader_print_operand(
        compiler,
        if is_abs as ::core::ffi::c_int != 0 {
            b"|\0".as_ptr() as *const ::core::ffi::c_char
        } else {
            b"\0".as_ptr() as *const ::core::ffi::c_char
        },
        &raw const (*crate::required(src)).reg,
        r#false != 0,
        b"\0".as_ptr() as *const ::core::ffi::c_char,
    );
    match src_modifier {
        vkd3d_shader_src_modifier::VKD3DSPSM_NONE
        | vkd3d_shader_src_modifier::VKD3DSPSM_NEG
        | vkd3d_shader_src_modifier::VKD3DSPSM_COMP
        | vkd3d_shader_src_modifier::VKD3DSPSM_ABS
        | vkd3d_shader_src_modifier::VKD3DSPSM_ABSNEG
        | vkd3d_shader_src_modifier::VKD3DSPSM_NOT => {}
        vkd3d_shader_src_modifier::VKD3DSPSM_BIAS
        | vkd3d_shader_src_modifier::VKD3DSPSM_BIASNEG => {
            vkd3d_string_buffer_printf(
                buffer,
                b"_bias\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        vkd3d_shader_src_modifier::VKD3DSPSM_SIGN
        | vkd3d_shader_src_modifier::VKD3DSPSM_SIGNNEG => {
            vkd3d_string_buffer_printf(
                buffer,
                b"_bx2\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        vkd3d_shader_src_modifier::VKD3DSPSM_X2
        | vkd3d_shader_src_modifier::VKD3DSPSM_X2NEG => {
            vkd3d_string_buffer_printf(
                buffer,
                b"_x2\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        vkd3d_shader_src_modifier::VKD3DSPSM_DZ => {
            vkd3d_string_buffer_printf(
                buffer,
                b"_dz\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        vkd3d_shader_src_modifier::VKD3DSPSM_DW => {
            vkd3d_string_buffer_printf(
                buffer,
                b"_dw\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        _ => {
            vkd3d_string_buffer_printf(
                buffer,
                b"_%s<unhandled modifier %#x>%s\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.error)
                            as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (src_modifier.0) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.reset)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
    }
    if (*crate::required(src)).reg.r#type.0 != vsir_register_type::VSIR_REGISTER_IMMCONST.0
        && (*crate::required(src)).reg.r#type.0 != vsir_register_type::VSIR_REGISTER_IMMCONST64.0
        && (*crate::required(src)).reg.dimension.0 == vsir_dimension::VSIR_DIMENSION_VEC4.0
    {
        static mut swizzle_chars: [::core::ffi::c_char; 5] = unsafe {
            ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"xyzw\0")
        };
        let mut swizzle_x: ::core::ffi::c_uint = 0;
        let mut swizzle_y: ::core::ffi::c_uint = 0;
        let mut swizzle_z: ::core::ffi::c_uint = 0;
        let mut swizzle_w: ::core::ffi::c_uint = 0;
        if data_type_is_64_bit((*crate::required(src)).reg.data_type) {
            swizzle = vsir_swizzle_32_from_64(swizzle);
        }
        swizzle_x = vsir_swizzle_get_component(swizzle, 0 as ::core::ffi::c_uint);
        swizzle_y = vsir_swizzle_get_component(swizzle, 1 as ::core::ffi::c_uint);
        swizzle_z = vsir_swizzle_get_component(swizzle, 2 as ::core::ffi::c_uint);
        swizzle_w = vsir_swizzle_get_component(swizzle, 3 as ::core::ffi::c_uint);
        if swizzle_x == swizzle_y && swizzle_x == swizzle_z && swizzle_x == swizzle_w {
            vkd3d_string_buffer_printf(
                buffer,
                b".%s%c%s\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.swizzle)
                            as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (swizzle_chars[swizzle_x as usize]
                            as ::core::ffi::c_int) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.reset)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        } else {
            vkd3d_string_buffer_printf(
                buffer,
                b".%s%c%c%c%c%s\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.swizzle)
                            as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (swizzle_chars[swizzle_x as usize]
                            as ::core::ffi::c_int) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (swizzle_chars[swizzle_y as usize]
                            as ::core::ffi::c_int) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (swizzle_chars[swizzle_z as usize]
                            as ::core::ffi::c_int) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (swizzle_chars[swizzle_w as usize]
                            as ::core::ffi::c_int) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.reset)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
    }
    if is_abs {
        vkd3d_string_buffer_printf(
            buffer,
            b"|\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    shader_print_precision(compiler, &raw const (*crate::required(src)).reg);
    shader_print_non_uniform(compiler, &raw const (*crate::required(src)).reg);
    shader_print_reg_type(
        compiler,
        b"\0".as_ptr() as *const ::core::ffi::c_char,
        &raw const (*crate::required(src)).reg,
        suffix,
    );
}
unsafe extern "C" fn shader_dump_ins_modifiers(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut dst: *const vsir_dst_operand,
) {
    let mut buffer: *mut vkd3d_string_buffer = &raw mut (*compiler).buffer;
    let mut mmask: uint32_t = (*dst).modifiers;
    match (*dst).shift {
        0 => {}
        13 => {
            vkd3d_string_buffer_printf(
                buffer,
                b"_d8\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        14 => {
            vkd3d_string_buffer_printf(
                buffer,
                b"_d4\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        15 => {
            vkd3d_string_buffer_printf(
                buffer,
                b"_d2\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        1 => {
            vkd3d_string_buffer_printf(
                buffer,
                b"_x2\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        2 => {
            vkd3d_string_buffer_printf(
                buffer,
                b"_x4\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        3 => {
            vkd3d_string_buffer_printf(
                buffer,
                b"_x8\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        _ => {
            vkd3d_string_buffer_printf(
                buffer,
                b"_unhandled_shift(%d)\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*dst).shift) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
    }
    if mmask
        & vkd3d_shader_dst_modifier::VKD3DSPDM_SATURATE.0 as ::core::ffi::c_int
            as uint32_t != 0
    {
        vkd3d_string_buffer_printf(
            buffer,
            b"_sat\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    if mmask
        & vkd3d_shader_dst_modifier::VKD3DSPDM_PARTIALPRECISION.0 as ::core::ffi::c_int
            as uint32_t != 0
    {
        vkd3d_string_buffer_printf(
            buffer,
            b"_pp\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    if mmask
        & vkd3d_shader_dst_modifier::VKD3DSPDM_MSAMPCENTROID.0 as ::core::ffi::c_int
            as uint32_t != 0
    {
        vkd3d_string_buffer_printf(
            buffer,
            b"_centroid\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    mmask
        &= !(vkd3d_shader_dst_modifier::VKD3DSPDM_MASK.0 as ::core::ffi::c_int)
            as uint32_t;
    if mmask != 0 {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"shader_dump_ins_modifiers\0".as_ptr() as *const ::core::ffi::c_char,
            b"Unrecognised modifier %#x.\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (mmask) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    }
}
unsafe extern "C" fn shader_print_primitive_type(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut prefix: *const ::core::ffi::c_char,
    mut p: *const vkd3d_shader_primitive_type,
    mut suffix: *const ::core::ffi::c_char,
) {
    let mut buffer: *mut vkd3d_string_buffer = &raw mut (*compiler).buffer;
    let mut primitive_type: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    match (*p).r#type {
        vkd3d_primitive_type::VKD3D_PT_UNDEFINED => {
            primitive_type = b"undefined\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_primitive_type::VKD3D_PT_POINTLIST => {
            primitive_type = b"pointlist\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_primitive_type::VKD3D_PT_LINELIST => {
            primitive_type = b"linelist\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_primitive_type::VKD3D_PT_LINESTRIP => {
            primitive_type = b"linestrip\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_primitive_type::VKD3D_PT_TRIANGLELIST => {
            primitive_type = b"trianglelist\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_primitive_type::VKD3D_PT_TRIANGLESTRIP => {
            primitive_type = b"trianglestrip\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_primitive_type::VKD3D_PT_TRIANGLEFAN => {
            primitive_type = b"trianglefan\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_primitive_type::VKD3D_PT_LINELIST_ADJ => {
            primitive_type = b"linelist_adj\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_primitive_type::VKD3D_PT_LINESTRIP_ADJ => {
            primitive_type = b"linestrip_adj\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_primitive_type::VKD3D_PT_TRIANGLELIST_ADJ => {
            primitive_type = b"trianglelist_adj\0".as_ptr()
                as *const ::core::ffi::c_char;
        }
        vkd3d_primitive_type::VKD3D_PT_TRIANGLESTRIP_ADJ => {
            primitive_type = b"trianglestrip_adj\0".as_ptr()
                as *const ::core::ffi::c_char;
        }
        vkd3d_primitive_type::VKD3D_PT_PATCH => {
            vkd3d_string_buffer_printf(
                buffer,
                b"%spatch%u%s\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (prefix) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*p).patch_vertex_count) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (suffix) as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
            return;
        }
        _ => {
            vkd3d_string_buffer_printf(
                buffer,
                b"%s%s<unhandled primitive type %#x>%s%s\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (prefix) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.error)
                            as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*p).r#type.0) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.reset)
                            as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (suffix) as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
            return;
        }
    }
    vkd3d_string_buffer_printf(
        buffer,
        b"%s%s%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (prefix) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (primitive_type) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (suffix) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn shader_print_interpolation_mode(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut prefix: *const ::core::ffi::c_char,
    mut m: vkd3d_shader_interpolation_mode,
    mut suffix: *const ::core::ffi::c_char,
) {
    let mut buffer: *mut vkd3d_string_buffer = &raw mut (*compiler).buffer;
    let mut mode: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    match m {
        vkd3d_shader_interpolation_mode::VKD3DSIM_CONSTANT => {
            mode = b"constant\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_interpolation_mode::VKD3DSIM_LINEAR => {
            mode = b"linear\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_interpolation_mode::VKD3DSIM_LINEAR_CENTROID => {
            mode = b"linear centroid\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_interpolation_mode::VKD3DSIM_LINEAR_NOPERSPECTIVE => {
            mode = b"linear noperspective\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_interpolation_mode::VKD3DSIM_LINEAR_SAMPLE => {
            mode = b"linear sample\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_interpolation_mode::VKD3DSIM_LINEAR_NOPERSPECTIVE_CENTROID => {
            mode = b"linear noperspective centroid\0".as_ptr()
                as *const ::core::ffi::c_char;
        }
        vkd3d_shader_interpolation_mode::VKD3DSIM_LINEAR_NOPERSPECTIVE_SAMPLE => {
            mode = b"linear noperspective sample\0".as_ptr()
                as *const ::core::ffi::c_char;
        }
        _ => {
            vkd3d_string_buffer_printf(
                buffer,
                b"%s%s<unhandled interpolation mode %#x>%s%s\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (prefix) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.error)
                            as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (m.0) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.reset)
                            as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (suffix) as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
            return;
        }
    }
    vkd3d_string_buffer_printf(
        buffer,
        b"%s%s%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (prefix) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (mode) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (suffix) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn shader_get_type_prefix(
    mut r#type: vkd3d_shader_type,
) -> *const ::core::ffi::c_char {
    match r#type {
        vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX => {
            return b"vs\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_type::VKD3D_SHADER_TYPE_HULL => {
            return b"hs\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_type::VKD3D_SHADER_TYPE_DOMAIN => {
            return b"ds\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_type::VKD3D_SHADER_TYPE_GEOMETRY => {
            return b"gs\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL => {
            return b"ps\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_type::VKD3D_SHADER_TYPE_COMPUTE => {
            return b"cs\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_type::VKD3D_SHADER_TYPE_EFFECT => {
            return b"fx\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_type::VKD3D_SHADER_TYPE_TEXTURE => {
            return b"tx\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_type::VKD3D_SHADER_TYPE_LIBRARY => {
            return b"lib\0".as_ptr() as *const ::core::ffi::c_char;
        }
        _ => {
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"shader_get_type_prefix\0".as_ptr() as *const ::core::ffi::c_char,
                b"Unhandled shader type %#x.\n\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (r#type.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            return b"unknown\0".as_ptr() as *const ::core::ffi::c_char;
        }
    };
}
unsafe extern "C" fn shader_dump_instruction_flags(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut ins: *const vkd3d_shader_instruction,
) {
    let mut buffer: *mut vkd3d_string_buffer = &raw mut (*compiler).buffer;
    match (*ins).opcode {
        vkd3d_shader_opcode::VSIR_OP_BREAKP
        | vkd3d_shader_opcode::VSIR_OP_CONTINUEP
        | vkd3d_shader_opcode::VSIR_OP_DISCARD
        | vkd3d_shader_opcode::VSIR_OP_IF
        | vkd3d_shader_opcode::VSIR_OP_RETP => {
            match (*ins).flags {
                0 => {
                    vkd3d_string_buffer_printf(
                        buffer,
                        b"_nz\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
                1 => {
                    vkd3d_string_buffer_printf(
                        buffer,
                        b"_z\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
                _ => {
                    vkd3d_string_buffer_printf(
                        buffer,
                        b"_unrecognized(%#x)\0".as_ptr() as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                integer: ((*ins).flags) as u32 as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                }
            }
        }
        vkd3d_shader_opcode::VSIR_OP_IFC | vkd3d_shader_opcode::VSIR_OP_BREAKC => {
            match (*ins).flags {
                1 => {
                    vkd3d_string_buffer_printf(
                        buffer,
                        b"_gt\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
                2 => {
                    vkd3d_string_buffer_printf(
                        buffer,
                        b"_eq\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
                3 => {
                    vkd3d_string_buffer_printf(
                        buffer,
                        b"_ge\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
                4 => {
                    vkd3d_string_buffer_printf(
                        buffer,
                        b"_lt\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
                5 => {
                    vkd3d_string_buffer_printf(
                        buffer,
                        b"_ne\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
                6 => {
                    vkd3d_string_buffer_printf(
                        buffer,
                        b"_le\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
                _ => {
                    vkd3d_string_buffer_printf(
                        buffer,
                        b"_(%u)\0".as_ptr() as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                integer: ((*ins).flags) as u32 as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                }
            }
        }
        vkd3d_shader_opcode::VSIR_OP_RESINFO => {
            match (*ins).flags & !VKD3DSI_PRECISE_XYZW as uint32_t {
                VKD3DSI_NONE => {}
                VKD3DSI_RESINFO_RCP_FLOAT => {
                    vkd3d_string_buffer_printf(
                        buffer,
                        b"_rcpFloat\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
                VKD3DSI_RESINFO_UINT => {
                    vkd3d_string_buffer_printf(
                        buffer,
                        b"_uint\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
                _ => {
                    vkd3d_string_buffer_printf(
                        buffer,
                        b"_unrecognized(%#x)\0".as_ptr() as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                integer: ((*ins).flags) as u32 as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                }
            }
        }
        vkd3d_shader_opcode::VSIR_OP_SAMPLE_INFO => {
            match (*ins).flags & !VKD3DSI_PRECISE_XYZW as uint32_t {
                VKD3DSI_NONE => {}
                VKD3DSI_SAMPLE_INFO_UINT => {
                    vkd3d_string_buffer_printf(
                        buffer,
                        b"_uint\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
                _ => {
                    vkd3d_string_buffer_printf(
                        buffer,
                        b"_unrecognized(%#x)\0".as_ptr() as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                integer: ((*ins).flags) as u32 as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                }
            }
        }
        vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_CMP_EXCH
        | vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_IADD
        | vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_AND
        | vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_IMAX
        | vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_IMIN
        | vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_OR
        | vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_UMAX
        | vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_UMIN
        | vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_EXCH
        | vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_XOR => {
            shader_dump_atomic_op_flags(compiler, (*ins).flags);
        }
        vkd3d_shader_opcode::VSIR_OP_SYNC => {
            shader_dump_sync_flags(compiler, (*ins).flags);
        }
        vkd3d_shader_opcode::VSIR_OP_TEXLD => {
            if vkd3d_shader_ver_ge(
                &raw mut (*compiler).shader_version,
                2 as ::core::ffi::c_uint,
                0 as ::core::ffi::c_uint,
            ) {
                if (*ins).flags & VKD3DSI_TEXLD_PROJECT as uint32_t != 0 {
                    vkd3d_string_buffer_printf(
                        buffer,
                        b"p\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                } else if (*ins).flags & VKD3DSI_TEXLD_BIAS as uint32_t != 0 {
                    vkd3d_string_buffer_printf(
                        buffer,
                        b"b\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
            }
        }
        vkd3d_shader_opcode::VSIR_OP_WAVE_OP_ADD
        | vkd3d_shader_opcode::VSIR_OP_WAVE_OP_IMAX
        | vkd3d_shader_opcode::VSIR_OP_WAVE_OP_IMIN
        | vkd3d_shader_opcode::VSIR_OP_WAVE_OP_MAX
        | vkd3d_shader_opcode::VSIR_OP_WAVE_OP_MIN
        | vkd3d_shader_opcode::VSIR_OP_WAVE_OP_MUL
        | vkd3d_shader_opcode::VSIR_OP_WAVE_OP_UMAX
        | vkd3d_shader_opcode::VSIR_OP_WAVE_OP_UMIN => {
            vkd3d_string_buffer_printf(
                &raw mut (*compiler).buffer,
                if (*ins).flags & VKD3DSI_WAVE_PREFIX as uint32_t != 0 {
                    b"_prefix\0".as_ptr() as *const ::core::ffi::c_char
                } else {
                    b"_active\0".as_ptr() as *const ::core::ffi::c_char
                },
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        vkd3d_shader_opcode::VSIR_OP_ISHL
        | vkd3d_shader_opcode::VSIR_OP_ISHR
        | vkd3d_shader_opcode::VSIR_OP_USHR => {
            if (*ins).flags & VKD3DSI_SHIFT_UNMASKED as uint32_t != 0 {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"_unmasked\0".as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
            }
        }
        _ => {}
    };
}
unsafe extern "C" fn shader_dump_register_space(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut register_space: ::core::ffi::c_uint,
) {
    if vkd3d_shader_ver_ge(
        &raw mut (*compiler).shader_version,
        5 as ::core::ffi::c_uint,
        1 as ::core::ffi::c_uint,
    ) {
        shader_print_uint_literal(
            compiler,
            b", space=\0".as_ptr() as *const ::core::ffi::c_char,
            register_space,
            b"\0".as_ptr() as *const ::core::ffi::c_char,
        );
    }
}
unsafe extern "C" fn shader_print_opcode(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut opcode: vkd3d_shader_opcode,
) {
    vkd3d_string_buffer_printf(
        &raw mut (*compiler).buffer,
        b"%s%s%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*compiler).colours.opcode) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (vsir_opcode_get_name(
                    opcode,
                    b"<unknown>\0".as_ptr() as *const ::core::ffi::c_char,
                )) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*compiler).colours.reset) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn shader_dump_icb(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut icb: *const vkd3d_shader_immediate_constant_buffer,
) {
    let mut buffer: *mut vkd3d_string_buffer = &raw mut (*compiler).buffer;
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    vkd3d_string_buffer_printf(
        buffer,
        b" {\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    if (*icb).component_count == 1 as ::core::ffi::c_uint {
        i = 0 as ::core::ffi::c_uint;
        while i < (*icb).element_count {
            j = 0 as ::core::ffi::c_uint;
            while i < (*icb).element_count && j < 4 as ::core::ffi::c_uint {
                shader_print_hex_literal(
                    compiler,
                    if j == 0 {
                        b"    \0".as_ptr() as *const ::core::ffi::c_char
                    } else {
                        b", \0".as_ptr() as *const ::core::ffi::c_char
                    },
                    *(&raw const (*icb).data as *const uint32_t).offset(i as isize)
                        as ::core::ffi::c_uint,
                    b"\0".as_ptr() as *const ::core::ffi::c_char,
                );
                i = i.wrapping_add(1);
                j = j.wrapping_add(1);
            }
            vkd3d_string_buffer_printf(
                buffer,
                b"\n\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
    } else {
        if !((*icb).component_count == 4 as ::core::ffi::c_uint) {
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"shader_dump_icb\0".as_ptr() as *const ::core::ffi::c_char,
                b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (b"icb->component_count == VKD3D_VEC4_SIZE\0".as_ptr()
                            as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
        i = 0 as ::core::ffi::c_uint;
        while i < (*icb).element_count {
            shader_print_hex_literal(
                compiler,
                b"    {\0".as_ptr() as *const ::core::ffi::c_char,
                *(&raw const (*icb).data as *const uint32_t)
                    .offset(
                        (4 as ::core::ffi::c_uint)
                            .wrapping_mul(i)
                            .wrapping_add(0 as ::core::ffi::c_uint) as isize,
                    ) as ::core::ffi::c_uint,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
            shader_print_hex_literal(
                compiler,
                b", \0".as_ptr() as *const ::core::ffi::c_char,
                *(&raw const (*icb).data as *const uint32_t)
                    .offset(
                        (4 as ::core::ffi::c_uint)
                            .wrapping_mul(i)
                            .wrapping_add(1 as ::core::ffi::c_uint) as isize,
                    ) as ::core::ffi::c_uint,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
            shader_print_hex_literal(
                compiler,
                b", \0".as_ptr() as *const ::core::ffi::c_char,
                *(&raw const (*icb).data as *const uint32_t)
                    .offset(
                        (4 as ::core::ffi::c_uint)
                            .wrapping_mul(i)
                            .wrapping_add(2 as ::core::ffi::c_uint) as isize,
                    ) as ::core::ffi::c_uint,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
            shader_print_hex_literal(
                compiler,
                b", \0".as_ptr() as *const ::core::ffi::c_char,
                *(&raw const (*icb).data as *const uint32_t)
                    .offset(
                        (4 as ::core::ffi::c_uint)
                            .wrapping_mul(i)
                            .wrapping_add(3 as ::core::ffi::c_uint) as isize,
                    ) as ::core::ffi::c_uint,
                b"},\n\0".as_ptr() as *const ::core::ffi::c_char,
            );
            i = i.wrapping_add(1);
        }
    }
    vkd3d_string_buffer_printf(
        buffer,
        b"}\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
}
unsafe extern "C" fn shader_dump_instruction(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut ins: *const vkd3d_shader_instruction,
) {
    let mut buffer: *mut vkd3d_string_buffer = &raw mut (*compiler).buffer;
    let mut i: ::core::ffi::c_uint = 0;
    (*compiler).current = ins;
    if !(*crate::required(ins)).predicate.is_null() {
        shader_print_src_operand(
            compiler,
            b"(\0".as_ptr() as *const ::core::ffi::c_char,
            (*crate::required(ins)).predicate,
            b") \0".as_ptr() as *const ::core::ffi::c_char,
        );
    }
    if (*crate::required(ins)).coissue {
        vkd3d_string_buffer_printf(
            buffer,
            b"+\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    shader_print_opcode(compiler, (*crate::required(ins)).opcode);
    match (*crate::required(ins)).opcode {
        vkd3d_shader_opcode::VSIR_OP_DCL
        | vkd3d_shader_opcode::VSIR_OP_DCL_UAV_TYPED => {
            vkd3d_string_buffer_printf(
                buffer,
                b"%s\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.opcode)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
            shader_print_dcl_usage(
                compiler,
                b"_\0".as_ptr() as *const ::core::ffi::c_char,
                &raw const (*crate::required(ins)).declaration.semantic,
                (*crate::required(ins)).flags,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
            shader_dump_ins_modifiers(
                compiler,
                &raw const (*crate::required(ins)).declaration.semantic.resource.reg,
            );
            vkd3d_string_buffer_printf(
                buffer,
                b"%s\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.reset)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
            shader_print_operand(
                compiler,
                b" \0".as_ptr() as *const ::core::ffi::c_char,
                &raw const (*crate::required(ins)).declaration.semantic.resource.reg.reg,
                r#true != 0,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
            shader_dump_register_space(
                compiler,
                (*crate::required(ins)).declaration.semantic.resource.range.space,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_CONSTANT_BUFFER => {
            shader_print_operand(
                compiler,
                b" \0".as_ptr() as *const ::core::ffi::c_char,
                &raw const (*crate::required(ins)).declaration.cb.src.reg,
                r#true != 0,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
            if vkd3d_shader_ver_ge(
                &raw mut (*compiler).shader_version,
                6 as ::core::ffi::c_uint,
                0 as ::core::ffi::c_uint,
            ) {
                shader_print_subscript(
                    compiler,
                    (*crate::required(ins)).declaration.cb.size,
                    ::core::ptr::null::<vsir_src_operand>(),
                );
            } else if vkd3d_shader_ver_ge(
                &raw mut (*compiler).shader_version,
                5 as ::core::ffi::c_uint,
                1 as ::core::ffi::c_uint,
            ) {
                shader_print_subscript(
                    compiler,
                    ((*crate::required(ins))
                        .declaration
                        .cb
                        .size
                        .wrapping_div(VKD3D_VEC4_SIZE as ::core::ffi::c_uint) as usize)
                        .wrapping_div(::core::mem::size_of::<::core::ffi::c_float>())
                        as ::core::ffi::c_uint,
                    ::core::ptr::null::<vsir_src_operand>(),
                );
            }
            vkd3d_string_buffer_printf(
                buffer,
                b", %s\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (if (*crate::required(ins)).flags & VKD3DSI_INDEXED_DYNAMIC as uint32_t
                            != 0
                        {
                            b"dynamicIndexed\0".as_ptr() as *const ::core::ffi::c_char
                        } else {
                            b"immediateIndexed\0".as_ptr() as *const ::core::ffi::c_char
                        }) as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
            shader_dump_register_space(compiler, (*crate::required(ins)).declaration.cb.range.space);
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_FUNCTION_BODY => {
            vkd3d_string_buffer_printf(
                buffer,
                b" fb%u\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*crate::required(ins)).declaration.index) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_FUNCTION_TABLE => {
            vkd3d_string_buffer_printf(
                buffer,
                b" ft%u = {...}\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*crate::required(ins)).declaration.index) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_GLOBAL_FLAGS => {
            vkd3d_string_buffer_printf(
                buffer,
                b" \0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            shader_dump_global_flags(compiler, (*crate::required(ins)).declaration.global_flags);
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_HS_MAX_TESSFACTOR => {
            shader_print_float_literal(
                compiler,
                b" \0".as_ptr() as *const ::core::ffi::c_char,
                (*crate::required(ins)).declaration.max_tessellation_factor,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_IMMEDIATE_CONSTANT_BUFFER => {
            shader_dump_icb(compiler, (*crate::required(ins)).declaration.icb);
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_INDEX_RANGE => {
            shader_print_dst_operand(
                compiler,
                b" \0".as_ptr() as *const ::core::ffi::c_char,
                &raw const (*crate::required(ins)).declaration.index_range.dst,
                r#true != 0,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
            shader_print_uint_literal(
                compiler,
                b" \0".as_ptr() as *const ::core::ffi::c_char,
                (*crate::required(ins)).declaration.index_range.register_count,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_INDEXABLE_TEMP => {
            vkd3d_string_buffer_printf(
                buffer,
                b" %sx%u%s\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.reg) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*crate::required(ins)).declaration.indexable_temp.register_idx) as u32
                            as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.reset)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
            shader_print_subscript(
                compiler,
                (*crate::required(ins)).declaration.indexable_temp.register_size,
                ::core::ptr::null::<vsir_src_operand>(),
            );
            shader_print_indexable_temp_data_type(
                compiler,
                &raw const (*crate::required(ins)).declaration.indexable_temp,
            );
            shader_print_uint_literal(
                compiler,
                b", \0".as_ptr() as *const ::core::ffi::c_char,
                (*crate::required(ins)).declaration.indexable_temp.component_count,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
            if (*crate::required(ins)).declaration.indexable_temp.alignment != 0 {
                shader_print_uint_literal(
                    compiler,
                    b", align \0".as_ptr() as *const ::core::ffi::c_char,
                    (*crate::required(ins)).declaration.indexable_temp.alignment,
                    b"\0".as_ptr() as *const ::core::ffi::c_char,
                );
            }
            if !(*crate::required(ins)).declaration.indexable_temp.initialiser.is_null() {
                shader_dump_icb(compiler, (*crate::required(ins)).declaration.indexable_temp.initialiser);
            }
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_INPUT_PS => {
            shader_print_interpolation_mode(
                compiler,
                b" \0".as_ptr() as *const ::core::ffi::c_char,
                vkd3d_shader_interpolation_mode((*crate::required(ins)).flags as ::core::ffi::c_uint),
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
            shader_print_dst_operand(
                compiler,
                b" \0".as_ptr() as *const ::core::ffi::c_char,
                &raw const (*crate::required(ins)).declaration.dst,
                r#true != 0,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_INPUT_PS_SGV
        | vkd3d_shader_opcode::VSIR_OP_DCL_INPUT_SGV
        | vkd3d_shader_opcode::VSIR_OP_DCL_INPUT_SIV
        | vkd3d_shader_opcode::VSIR_OP_DCL_OUTPUT_SGV
        | vkd3d_shader_opcode::VSIR_OP_DCL_OUTPUT_SIV => {
            shader_print_dst_operand(
                compiler,
                b" \0".as_ptr() as *const ::core::ffi::c_char,
                &raw const (*crate::required(ins)).declaration.register_semantic.reg,
                r#true != 0,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
            shader_print_input_sysval_semantic(
                compiler,
                b", \0".as_ptr() as *const ::core::ffi::c_char,
                (*crate::required(ins)).declaration.register_semantic.sysval_semantic,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_INPUT_PS_SIV => {
            shader_print_interpolation_mode(
                compiler,
                b" \0".as_ptr() as *const ::core::ffi::c_char,
                vkd3d_shader_interpolation_mode((*crate::required(ins)).flags as ::core::ffi::c_uint),
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
            shader_print_dst_operand(
                compiler,
                b" \0".as_ptr() as *const ::core::ffi::c_char,
                &raw const (*crate::required(ins)).declaration.register_semantic.reg,
                r#true != 0,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
            shader_print_input_sysval_semantic(
                compiler,
                b", \0".as_ptr() as *const ::core::ffi::c_char,
                (*crate::required(ins)).declaration.register_semantic.sysval_semantic,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_INPUT
        | vkd3d_shader_opcode::VSIR_OP_DCL_OUTPUT => {
            shader_print_dst_operand(
                compiler,
                b" \0".as_ptr() as *const ::core::ffi::c_char,
                &raw const (*crate::required(ins)).declaration.dst,
                r#true != 0,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_INPUT_PRIMITIVE
        | vkd3d_shader_opcode::VSIR_OP_DCL_OUTPUT_TOPOLOGY => {
            shader_print_primitive_type(
                compiler,
                b" \0".as_ptr() as *const ::core::ffi::c_char,
                &raw const (*crate::required(ins)).declaration.primitive_type,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_INTERFACE => {
            vkd3d_string_buffer_printf(
                buffer,
                b" fp%u\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*crate::required(ins)).declaration.fp.index) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            shader_print_subscript(
                compiler,
                (*crate::required(ins)).declaration.fp.array_size,
                ::core::ptr::null::<vsir_src_operand>(),
            );
            shader_print_subscript(
                compiler,
                (*crate::required(ins)).declaration.fp.body_count,
                ::core::ptr::null::<vsir_src_operand>(),
            );
            vkd3d_string_buffer_printf(
                buffer,
                b" = {...}\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_RESOURCE_RAW => {
            shader_print_dst_operand(
                compiler,
                b" \0".as_ptr() as *const ::core::ffi::c_char,
                &raw const (*crate::required(ins)).declaration.raw_resource.resource.reg,
                r#true != 0,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
            shader_dump_register_space(
                compiler,
                (*crate::required(ins)).declaration.raw_resource.resource.range.space,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_RESOURCE_STRUCTURED => {
            shader_print_dst_operand(
                compiler,
                b" \0".as_ptr() as *const ::core::ffi::c_char,
                &raw const (*crate::required(ins)).declaration.structured_resource.resource.reg,
                r#true != 0,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
            shader_print_uint_literal(
                compiler,
                b", \0".as_ptr() as *const ::core::ffi::c_char,
                (*crate::required(ins)).declaration.structured_resource.byte_stride,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
            shader_dump_register_space(
                compiler,
                (*crate::required(ins)).declaration.structured_resource.resource.range.space,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_SAMPLER => {
            shader_print_operand(
                compiler,
                b" \0".as_ptr() as *const ::core::ffi::c_char,
                &raw const (*crate::required(ins)).declaration.sampler.src.reg,
                r#true != 0,
                if (*crate::required(ins)).flags == VKD3DSI_SAMPLER_COMPARISON_MODE as uint32_t {
                    b", comparisonMode\0".as_ptr() as *const ::core::ffi::c_char
                } else {
                    b"\0".as_ptr() as *const ::core::ffi::c_char
                },
            );
            shader_dump_register_space(compiler, (*crate::required(ins)).declaration.sampler.range.space);
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_TEMPS
        | vkd3d_shader_opcode::VSIR_OP_DCL_GS_INSTANCES
        | vkd3d_shader_opcode::VSIR_OP_DCL_HS_FORK_PHASE_INSTANCE_COUNT
        | vkd3d_shader_opcode::VSIR_OP_DCL_HS_JOIN_PHASE_INSTANCE_COUNT
        | vkd3d_shader_opcode::VSIR_OP_DCL_INPUT_CONTROL_POINT_COUNT
        | vkd3d_shader_opcode::VSIR_OP_DCL_OUTPUT_CONTROL_POINT_COUNT
        | vkd3d_shader_opcode::VSIR_OP_DCL_VERTICES_OUT => {
            shader_print_uint_literal(
                compiler,
                b" \0".as_ptr() as *const ::core::ffi::c_char,
                (*crate::required(ins)).declaration.count,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_TESSELLATOR_DOMAIN => {
            shader_print_tessellator_domain(
                compiler,
                b" \0".as_ptr() as *const ::core::ffi::c_char,
                (*crate::required(ins)).declaration.tessellator_domain,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_TESSELLATOR_OUTPUT_PRIMITIVE => {
            shader_print_tessellator_output_primitive(
                compiler,
                b" \0".as_ptr() as *const ::core::ffi::c_char,
                (*crate::required(ins)).declaration.tessellator_output_primitive,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_TESSELLATOR_PARTITIONING => {
            shader_print_tessellator_partitioning(
                compiler,
                b" \0".as_ptr() as *const ::core::ffi::c_char,
                (*crate::required(ins)).declaration.tessellator_partitioning,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_TGSM_RAW => {
            shader_print_dst_operand(
                compiler,
                b" \0".as_ptr() as *const ::core::ffi::c_char,
                &raw const (*crate::required(ins)).declaration.tgsm_raw.reg,
                r#true != 0,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
            shader_print_uint_literal(
                compiler,
                b", \0".as_ptr() as *const ::core::ffi::c_char,
                (*crate::required(ins)).declaration.tgsm_raw.byte_count,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_TGSM_STRUCTURED => {
            shader_print_dst_operand(
                compiler,
                b" \0".as_ptr() as *const ::core::ffi::c_char,
                &raw const (*crate::required(ins)).declaration.tgsm_structured.reg,
                r#true != 0,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
            shader_print_uint_literal(
                compiler,
                b", \0".as_ptr() as *const ::core::ffi::c_char,
                (*crate::required(ins)).declaration.tgsm_structured.byte_stride,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
            shader_print_uint_literal(
                compiler,
                b", \0".as_ptr() as *const ::core::ffi::c_char,
                (*crate::required(ins)).declaration.tgsm_structured.structure_count,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_THREAD_GROUP => {
            shader_print_uint_literal(
                compiler,
                b" \0".as_ptr() as *const ::core::ffi::c_char,
                (*crate::required(ins)).declaration.thread_group_size.x,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
            shader_print_uint_literal(
                compiler,
                b", \0".as_ptr() as *const ::core::ffi::c_char,
                (*crate::required(ins)).declaration.thread_group_size.y,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
            shader_print_uint_literal(
                compiler,
                b", \0".as_ptr() as *const ::core::ffi::c_char,
                (*crate::required(ins)).declaration.thread_group_size.z,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_UAV_RAW => {
            shader_dump_uav_flags(compiler, (*crate::required(ins)).flags);
            shader_print_dst_operand(
                compiler,
                b" \0".as_ptr() as *const ::core::ffi::c_char,
                &raw const (*crate::required(ins)).declaration.raw_resource.resource.reg,
                r#true != 0,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
            shader_dump_register_space(
                compiler,
                (*crate::required(ins)).declaration.raw_resource.resource.range.space,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_UAV_STRUCTURED => {
            shader_dump_uav_flags(compiler, (*crate::required(ins)).flags);
            shader_print_dst_operand(
                compiler,
                b" \0".as_ptr() as *const ::core::ffi::c_char,
                &raw const (*crate::required(ins)).declaration.structured_resource.resource.reg,
                r#true != 0,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
            shader_print_uint_literal(
                compiler,
                b", \0".as_ptr() as *const ::core::ffi::c_char,
                (*crate::required(ins)).declaration.structured_resource.byte_stride,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
            shader_dump_register_space(
                compiler,
                (*crate::required(ins)).declaration.structured_resource.resource.range.space,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DEF => {
            vkd3d_string_buffer_printf(
                buffer,
                b" %sc%u%s\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.reg) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*(*crate::required(ins)).dst.offset(0isize)).reg.idx[0usize].offset)
                            as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.reset)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
            shader_print_float_literal(
                compiler,
                b" = \0".as_ptr() as *const ::core::ffi::c_char,
                (*(*crate::required(ins)).src.offset(0isize)).reg.u.immconst_f32[0usize],
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
            shader_print_float_literal(
                compiler,
                b", \0".as_ptr() as *const ::core::ffi::c_char,
                (*(*crate::required(ins)).src.offset(0isize)).reg.u.immconst_f32[1usize],
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
            shader_print_float_literal(
                compiler,
                b", \0".as_ptr() as *const ::core::ffi::c_char,
                (*(*crate::required(ins)).src.offset(0isize)).reg.u.immconst_f32[2usize],
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
            shader_print_float_literal(
                compiler,
                b", \0".as_ptr() as *const ::core::ffi::c_char,
                (*(*crate::required(ins)).src.offset(0isize)).reg.u.immconst_f32[3usize],
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DEFI => {
            vkd3d_string_buffer_printf(
                buffer,
                b" %si%u%s\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.reg) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*(*crate::required(ins)).dst.offset(0isize)).reg.idx[0usize].offset)
                            as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.reset)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
            shader_print_int_literal(
                compiler,
                b" = \0".as_ptr() as *const ::core::ffi::c_char,
                (*(*crate::required(ins)).src.offset(0isize)).reg.u.immconst_u32[0usize]
                    as ::core::ffi::c_int,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
            shader_print_int_literal(
                compiler,
                b", \0".as_ptr() as *const ::core::ffi::c_char,
                (*(*crate::required(ins)).src.offset(0isize)).reg.u.immconst_u32[1usize]
                    as ::core::ffi::c_int,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
            shader_print_int_literal(
                compiler,
                b", \0".as_ptr() as *const ::core::ffi::c_char,
                (*(*crate::required(ins)).src.offset(0isize)).reg.u.immconst_u32[2usize]
                    as ::core::ffi::c_int,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
            shader_print_int_literal(
                compiler,
                b", \0".as_ptr() as *const ::core::ffi::c_char,
                (*(*crate::required(ins)).src.offset(0isize)).reg.u.immconst_u32[3usize]
                    as ::core::ffi::c_int,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DEFB => {
            vkd3d_string_buffer_printf(
                buffer,
                b" %sb%u%s\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.reg) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*(*crate::required(ins)).dst.offset(0isize)).reg.idx[0usize].offset)
                            as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.reset)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
            shader_print_bool_literal(
                compiler,
                b" = \0".as_ptr() as *const ::core::ffi::c_char,
                (*(*crate::required(ins)).src.offset(0isize)).reg.u.immconst_u32[0usize]
                    as ::core::ffi::c_uint,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        _ => {
            shader_dump_instruction_flags(compiler, ins);
            if (*crate::required(ins)).resource_type.0
                != vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_NONE.0
            {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"_indexable\0".as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
            }
            shader_dump_precise_flags(compiler, (*crate::required(ins)).flags);
            if (*crate::required(ins)).resource_type.0
                != vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_NONE.0
            {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"(\0".as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
                if (*crate::required(ins)).raw {
                    vkd3d_string_buffer_printf(
                        buffer,
                        b"raw_\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
                if (*crate::required(ins)).structured {
                    vkd3d_string_buffer_printf(
                        buffer,
                        b"structured_\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
                shader_print_resource_type(compiler, (*crate::required(ins)).resource_type);
                if (*crate::required(ins)).resource_stride != 0 {
                    shader_print_uint_literal(
                        compiler,
                        b", stride=\0".as_ptr() as *const ::core::ffi::c_char,
                        (*crate::required(ins)).resource_stride,
                        b"\0".as_ptr() as *const ::core::ffi::c_char,
                    );
                }
                vkd3d_string_buffer_printf(
                    buffer,
                    b")\0".as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
            }
            if vkd3d_shader_instruction_has_texel_offset(ins) {
                shader_print_int_literal(
                    compiler,
                    b"(\0".as_ptr() as *const ::core::ffi::c_char,
                    (*crate::required(ins)).texel_offset.u as ::core::ffi::c_int,
                    b"\0".as_ptr() as *const ::core::ffi::c_char,
                );
                shader_print_int_literal(
                    compiler,
                    b",\0".as_ptr() as *const ::core::ffi::c_char,
                    (*crate::required(ins)).texel_offset.v as ::core::ffi::c_int,
                    b"\0".as_ptr() as *const ::core::ffi::c_char,
                );
                shader_print_int_literal(
                    compiler,
                    b",\0".as_ptr() as *const ::core::ffi::c_char,
                    (*crate::required(ins)).texel_offset.w as ::core::ffi::c_int,
                    b")\0".as_ptr() as *const ::core::ffi::c_char,
                );
            }
            if (*crate::required(ins)).resource_data_type[0usize].0 != vsir_data_type::VSIR_DATA_F32.0
                || (*crate::required(ins)).resource_data_type[1usize].0 != vsir_data_type::VSIR_DATA_F32.0
                || (*crate::required(ins)).resource_data_type[2usize].0 != vsir_data_type::VSIR_DATA_F32.0
                || (*crate::required(ins)).resource_data_type[3usize].0 != vsir_data_type::VSIR_DATA_F32.0
            {
                shader_dump_resource_data_type(
                    compiler,
                    &raw const (*crate::required(ins)).resource_data_type as *const vsir_data_type,
                );
            }
            i = 0 as ::core::ffi::c_uint;
            while (i as size_t) < (*crate::required(ins)).dst_count {
                shader_dump_ins_modifiers(compiler, (*crate::required(ins)).dst.offset(i as isize));
                shader_print_dst_operand(
                    compiler,
                    if i == 0 {
                        b" \0".as_ptr() as *const ::core::ffi::c_char
                    } else {
                        b", \0".as_ptr() as *const ::core::ffi::c_char
                    },
                    (*crate::required(ins)).dst.offset(i as isize),
                    r#false != 0,
                    b"\0".as_ptr() as *const ::core::ffi::c_char,
                );
                i = i.wrapping_add(1);
            }
            i = (*crate::required(ins)).dst_count as ::core::ffi::c_uint;
            while (i as size_t) < (*crate::required(ins)).dst_count.wrapping_add((*crate::required(ins)).src_count) {
                shader_print_src_operand(
                    compiler,
                    if i == 0 {
                        b" \0".as_ptr() as *const ::core::ffi::c_char
                    } else {
                        b", \0".as_ptr() as *const ::core::ffi::c_char
                    },
                    (*crate::required(ins))
                        .src
                        .offset((i as size_t).wrapping_sub((*crate::required(ins)).dst_count) as isize),
                    b"\0".as_ptr() as *const ::core::ffi::c_char,
                );
                i = i.wrapping_add(1);
            }
        }
    }
    vkd3d_string_buffer_printf(
        buffer,
        b"\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
}
unsafe extern "C" fn get_sysval_semantic_name(
    mut semantic: vkd3d_shader_sysval_semantic,
) -> *const ::core::ffi::c_char {
    match semantic {
        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_NONE => {
            return b"NONE\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_POSITION => {
            return b"POS\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_CLIP_DISTANCE => {
            return b"CLIPDST\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_CULL_DISTANCE => {
            return b"CULLDST\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_RENDER_TARGET_ARRAY_INDEX => {
            return b"RTINDEX\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_VIEWPORT_ARRAY_INDEX => {
            return b"VPINDEX\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_VERTEX_ID => {
            return b"VERTID\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_PRIMITIVE_ID => {
            return b"PRIMID\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_INSTANCE_ID => {
            return b"INSTID\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_IS_FRONT_FACE => {
            return b"FFACE\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_SAMPLE_INDEX => {
            return b"SAMPLE\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_TESS_FACTOR_QUADEDGE => {
            return b"QUADEDGE\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_TESS_FACTOR_QUADINT => {
            return b"QUADINT\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_TESS_FACTOR_TRIEDGE => {
            return b"TRIEDGE\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_TESS_FACTOR_TRIINT => {
            return b"TRIINT\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_TESS_FACTOR_LINEDET => {
            return b"LINEDET\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_TESS_FACTOR_LINEDEN => {
            return b"LINEDEN\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_TARGET => {
            return b"TARGET\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_DEPTH => {
            return b"DEPTH\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_COVERAGE => {
            return b"COVERAGE\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_DEPTH_GREATER_EQUAL => {
            return b"DEPTHGE\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_DEPTH_LESS_EQUAL => {
            return b"DEPTHLE\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_STENCIL_REF => {
            return b"STENCILREF\0".as_ptr() as *const ::core::ffi::c_char;
        }
        _ => return b"??\0".as_ptr() as *const ::core::ffi::c_char,
    };
}
unsafe extern "C" fn get_component_type_name(
    mut r#type: vkd3d_shader_component_type,
) -> *const ::core::ffi::c_char {
    match r#type {
        vkd3d_shader_component_type::VKD3D_SHADER_COMPONENT_VOID => {
            return b"void\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_component_type::VKD3D_SHADER_COMPONENT_UINT => {
            return b"uint\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_component_type::VKD3D_SHADER_COMPONENT_INT => {
            return b"int\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_component_type::VKD3D_SHADER_COMPONENT_FLOAT => {
            return b"float\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_component_type::VKD3D_SHADER_COMPONENT_BOOL => {
            return b"bool\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_component_type::VKD3D_SHADER_COMPONENT_DOUBLE => {
            return b"double\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_component_type::VKD3D_SHADER_COMPONENT_UINT64 => {
            return b"uint64\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_component_type::VKD3D_SHADER_COMPONENT_INT64 => {
            return b"int64\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_component_type::VKD3D_SHADER_COMPONENT_FLOAT16 => {
            return b"float16\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_component_type::VKD3D_SHADER_COMPONENT_UINT16 => {
            return b"uint16\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_component_type::VKD3D_SHADER_COMPONENT_INT16 => {
            return b"int16\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_component_type::VKD3D_SHADER_COMPONENT_TYPE_FORCE_32BIT | _ => {}
    }
    return b"??\0".as_ptr() as *const ::core::ffi::c_char;
}
unsafe extern "C" fn get_minimum_precision_name(
    mut prec: vkd3d_shader_minimum_precision,
) -> *const ::core::ffi::c_char {
    match prec {
        vkd3d_shader_minimum_precision::VKD3D_SHADER_MINIMUM_PRECISION_NONE => {
            return b"NONE\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_minimum_precision::VKD3D_SHADER_MINIMUM_PRECISION_FLOAT_16 => {
            return b"FLOAT_16\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_minimum_precision::VKD3D_SHADER_MINIMUM_PRECISION_FIXED_8_2 => {
            return b"FIXED_8_2\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_minimum_precision::VKD3D_SHADER_MINIMUM_PRECISION_INT_16 => {
            return b"INT_16\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_minimum_precision::VKD3D_SHADER_MINIMUM_PRECISION_UINT_16 => {
            return b"UINT_16\0".as_ptr() as *const ::core::ffi::c_char;
        }
        _ => return b"??\0".as_ptr() as *const ::core::ffi::c_char,
    };
}
unsafe extern "C" fn get_semantic_register_name(
    mut semantic: vkd3d_shader_sysval_semantic,
) -> *const ::core::ffi::c_char {
    match semantic {
        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_PRIMITIVE_ID => {
            return b"primID\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_DEPTH => {
            return b"oDepth\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_DEPTH_GREATER_EQUAL => {
            return b"oDepthGE\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_DEPTH_LESS_EQUAL => {
            return b"oDepthLE\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_COVERAGE => {
            return b"oMask\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_STENCIL_REF => {
            return b"oStencilRef\0".as_ptr() as *const ::core::ffi::c_char;
        }
        _ => return b"??\0".as_ptr() as *const ::core::ffi::c_char,
    };
}
unsafe extern "C" fn dump_dxbc_signature(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut name: *const ::core::ffi::c_char,
    mut register_name: *const ::core::ffi::c_char,
    mut signature: *const vsir_signature,
) -> vkd3d_result {
    let mut buffer: *mut vkd3d_string_buffer = &raw mut (*compiler).buffer;
    let mut i: ::core::ffi::c_uint = 0;
    if (*signature).element_count == 0 as ::core::ffi::c_uint {
        return vkd3d_result::VKD3D_OK;
    }
    vkd3d_string_buffer_printf(
        buffer,
        b"%s%s%s\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*compiler).colours.opcode) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (name) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*compiler).colours.reset) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    i = 0 as ::core::ffi::c_uint;
    while i < (*signature).element_count {
        let mut element: *mut vsir_signature_element = (*signature)
            .elements
            .offset(i as isize);
        vkd3d_string_buffer_printf(
            buffer,
            b"%s.param%s %s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*compiler).colours.opcode) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*compiler).colours.reset) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*element).semantic_name) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        if (*element).semantic_index != 0 as ::core::ffi::c_uint {
            vkd3d_string_buffer_printf(
                buffer,
                b"%u\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*element).semantic_index) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
        if (*element).register_index != -1 as ::core::ffi::c_int as ::core::ffi::c_uint {
            shader_print_write_mask(
                compiler,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
                (*element).mask as uint32_t,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
            vkd3d_string_buffer_printf(
                buffer,
                b", %s%s%d%s\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.reg) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (register_name) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*element).register_index) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.reset)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
            shader_print_write_mask(
                compiler,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
                (*element).used_mask as uint32_t,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
        } else {
            vkd3d_string_buffer_printf(
                buffer,
                b", %s%s%s\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.reg) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (get_semantic_register_name((*element).sysval_semantic))
                            as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.reset)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
        if !((*element).component_type.0 == 0 && (*element).sysval_semantic.0 == 0
            && (*element).min_precision.0 == 0 && (*element).stream_index == 0)
        {
            vkd3d_string_buffer_printf(
                buffer,
                b", %s\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (get_component_type_name((*element).component_type))
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
            if !((*element).sysval_semantic.0 == 0 && (*element).min_precision.0 == 0
                && (*element).stream_index == 0)
            {
                vkd3d_string_buffer_printf(
                    buffer,
                    b", %s\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (get_sysval_semantic_name(
                                (*element).sysval_semantic,
                            )) as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                if !((*element).min_precision.0 == 0 && (*element).stream_index == 0) {
                    vkd3d_string_buffer_printf(
                        buffer,
                        b", %s\0".as_ptr() as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                pointer: (get_minimum_precision_name(
                                    (*element).min_precision,
                                )) as *const ::core::ffi::c_void,
                            },
                        ]
                            .as_ptr(),
                    );
                    if (*element).stream_index != 0 {
                        vkd3d_string_buffer_printf(
                            buffer,
                            b", m%u\0".as_ptr() as *const ::core::ffi::c_char,
                            [
                                crate::c2rust_stable_varargs::Slot {
                                    integer: ((*element).stream_index) as u32 as u64,
                                },
                            ]
                                .as_ptr(),
                        );
                    }
                }
            }
        }
        vkd3d_string_buffer_printf(
            buffer,
            b"\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        i = i.wrapping_add(1);
    }
    return vkd3d_result::VKD3D_OK;
}
unsafe extern "C" fn dump_dxbc_signatures(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut program: *const vsir_program,
) -> vkd3d_result {
    let mut ret: vkd3d_result = vkd3d_result::VKD3D_OK;
    ret = dump_dxbc_signature(
        compiler,
        b".input\0".as_ptr() as *const ::core::ffi::c_char,
        if (*program).shader_version.r#type.0
            == vkd3d_shader_type::VKD3D_SHADER_TYPE_DOMAIN.0
        {
            b"vicp\0".as_ptr() as *const ::core::ffi::c_char
        } else {
            b"v\0".as_ptr() as *const ::core::ffi::c_char
        },
        &raw const (*program).input_signature,
    );
    if ret.0 < 0 as ::core::ffi::c_int {
        return ret;
    }
    ret = dump_dxbc_signature(
        compiler,
        b".output\0".as_ptr() as *const ::core::ffi::c_char,
        b"o\0".as_ptr() as *const ::core::ffi::c_char,
        &raw const (*program).output_signature,
    );
    if ret.0 < 0 as ::core::ffi::c_int {
        return ret;
    }
    ret = dump_dxbc_signature(
        compiler,
        b".patch_constant\0".as_ptr() as *const ::core::ffi::c_char,
        if (*program).shader_version.r#type.0
            == vkd3d_shader_type::VKD3D_SHADER_TYPE_DOMAIN.0
        {
            b"vpc\0".as_ptr() as *const ::core::ffi::c_char
        } else {
            b"o\0".as_ptr() as *const ::core::ffi::c_char
        },
        &raw const (*program).patch_constant_signature,
    );
    if ret.0 < 0 as ::core::ffi::c_int {
        return ret;
    }
    return vkd3d_result::VKD3D_OK;
}
unsafe extern "C" fn shader_print_descriptor_name(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut t: vkd3d_shader_descriptor_type,
    mut id: ::core::ffi::c_uint,
) {
    let mut r#type: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    match t {
        vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_SRV => {
            r#type = vsir_register_type_get_name(
                vsir_register_type::VSIR_REGISTER_RESOURCE,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
        }
        vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_UAV => {
            r#type = vsir_register_type_get_name(
                vsir_register_type::VSIR_REGISTER_UAV,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
        }
        vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_CBV => {
            r#type = vsir_register_type_get_name(
                vsir_register_type::VSIR_REGISTER_CONSTBUFFER,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
        }
        vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_SAMPLER => {
            r#type = vsir_register_type_get_name(
                vsir_register_type::VSIR_REGISTER_SAMPLER,
                ::core::ptr::null::<::core::ffi::c_char>(),
            );
        }
        vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_FORCE_32BIT | _ => {}
    }
    if !r#type.is_null() {
        vkd3d_string_buffer_printf(
            &raw mut (*compiler).buffer,
            b"%s%s%u%s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*compiler).colours.reg) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (r#type) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (id) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*compiler).colours.reset) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    } else {
        vkd3d_string_buffer_printf(
            &raw mut (*compiler).buffer,
            b"%s<unhandled descriptor type %#x>%u%s\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*compiler).colours.error) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (t.0) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (id) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*compiler).colours.reset) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    };
}
unsafe extern "C" fn shader_print_descriptors(
    mut compiler: *mut vkd3d_d3d_asm_compiler,
    mut program: *const vsir_program,
) {
    let mut descriptors: *const vsir_descriptor_info = &raw const (*program).descriptors;
    let mut buffer: *mut vkd3d_string_buffer = &raw mut (*compiler).buffer;
    let mut tgsm_name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut i: ::core::ffi::c_uint = 0;
    vkd3d_string_buffer_printf(
        buffer,
        b"%s.descriptors%s\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*compiler).colours.opcode) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*compiler).colours.reset) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    i = 0 as ::core::ffi::c_uint;
    while (i as size_t) < (*descriptors).count {
        let mut d: *const vsir_descriptor = (*descriptors)
            .descriptors
            .offset(i as isize);
        vkd3d_string_buffer_printf(
            buffer,
            b"%s.descriptor%s \0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*compiler).colours.opcode) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*compiler).colours.reset) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        shader_print_descriptor_name(compiler, (*d).r#type, (*d).register_id);
        shader_print_subscript_range(
            compiler,
            (*d).register_index,
            if (*d).count == !(0 as ::core::ffi::c_uint) {
                !(0 as ::core::ffi::c_uint)
            } else {
                (*d)
                    .register_index
                    .wrapping_add((*d).count)
                    .wrapping_sub(1 as ::core::ffi::c_uint)
            },
        );
        shader_dump_register_space(compiler, (*d).register_space);
        if (*d).r#type.0
            == vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_SRV.0
            || (*d).r#type.0
                == vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_UAV.0
        {
            vkd3d_string_buffer_printf(
                buffer,
                b", \0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            shader_print_resource_type(compiler, (*d).resource_type);
            vkd3d_string_buffer_printf(
                buffer,
                b" <v4:\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            shader_print_data_type(compiler, (*d).resource_data_type);
            if (*d).resource_type.0
                == vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_2DMS.0
                || (*d).resource_type.0
                    == vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_2DMSARRAY
                        .0
            {
                shader_print_uint_literal(
                    compiler,
                    b", \0".as_ptr() as *const ::core::ffi::c_char,
                    (*d).sample_count,
                    b"\0".as_ptr() as *const ::core::ffi::c_char,
                );
            }
            vkd3d_string_buffer_printf(
                buffer,
                b">\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        if (*d).buffer_size != 0 {
            shader_print_hex_literal(
                compiler,
                b", size=\0".as_ptr() as *const ::core::ffi::c_char,
                (*d).buffer_size,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        if (*d).structure_stride != 0 {
            shader_print_hex_literal(
                compiler,
                b", stride=\0".as_ptr() as *const ::core::ffi::c_char,
                (*d).structure_stride,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        if (*d).flags != 0 {
            shader_print_hex_literal(
                compiler,
                b", flags=\0".as_ptr() as *const ::core::ffi::c_char,
                (*d).flags,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        if (*d).uav_flags != 0 {
            shader_print_hex_literal(
                compiler,
                b", uav_flags=\0".as_ptr() as *const ::core::ffi::c_char,
                (*d).uav_flags as ::core::ffi::c_uint,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_string_buffer_printf(
            buffer,
            b"\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        i = i.wrapping_add(1);
    }
    tgsm_name = vsir_register_type_get_name(
        vsir_register_type::VSIR_REGISTER_GROUPSHAREDMEM,
        ::core::ptr::null::<::core::ffi::c_char>(),
    );
    i = 0 as ::core::ffi::c_uint;
    while (i as size_t) < (*program).tgsm_count {
        let mut t: *const vsir_tgsm = (*program).tgsms.offset(i as isize);
        vkd3d_string_buffer_printf(
            buffer,
            b"%s.descriptor%s \0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*compiler).colours.opcode) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*compiler).colours.reset) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        vkd3d_string_buffer_printf(
            buffer,
            b"%s%s%u%s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*compiler).colours.reg) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (tgsm_name) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*t).id) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*compiler).colours.reset) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        if (*t).alignment != 0 {
            shader_print_hex_literal(
                compiler,
                b", alignment=\0".as_ptr() as *const ::core::ffi::c_char,
                (*t).alignment as ::core::ffi::c_uint,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        shader_print_hex_literal(
            compiler,
            b", size=\0".as_ptr() as *const ::core::ffi::c_char,
            (*t).byte_count as ::core::ffi::c_uint,
            b"\0".as_ptr() as *const ::core::ffi::c_char,
        );
        if (*t).structure_stride != 0 {
            shader_print_hex_literal(
                compiler,
                b", stride=\0".as_ptr() as *const ::core::ffi::c_char,
                (*t).structure_stride as ::core::ffi::c_uint,
                b"\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        if (*t).zero_init {
            vkd3d_string_buffer_printf(
                buffer,
                b", %szero-init%s\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.enumerant)
                            as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*compiler).colours.reset)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
        vkd3d_string_buffer_printf(
            buffer,
            b"\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        i = i.wrapping_add(1);
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d3d_asm_compile(
    mut program: *mut vsir_program,
    mut compile_info: *const vsir_compile_info,
    mut out: *mut vkd3d_shader_code,
    mut flags: vsir_asm_flags,
    mut message_context: *mut vkd3d_shader_message_context,
) -> vkd3d_result {
    let mut shader_version: *const vkd3d_shader_version = &raw mut (*program)
        .shader_version;
    let mut compiler: vkd3d_d3d_asm_compiler = vkd3d_d3d_asm_compiler {
        buffer: vkd3d_string_buffer {
            buffer: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            buffer_size: 0,
            content_size: 0,
        },
        shader_version: vkd3d_shader_version {
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major: 0,
            minor: 0,
        },
        colours: vkd3d_d3d_asm_colours {
            reset: ::core::ptr::null::<::core::ffi::c_char>(),
            enumerant: ::core::ptr::null::<::core::ffi::c_char>(),
            error: ::core::ptr::null::<::core::ffi::c_char>(),
            label: ::core::ptr::null::<::core::ffi::c_char>(),
            literal: ::core::ptr::null::<::core::ffi::c_char>(),
            modifier: ::core::ptr::null::<::core::ffi::c_char>(),
            opcode: ::core::ptr::null::<::core::ffi::c_char>(),
            reg: ::core::ptr::null::<::core::ffi::c_char>(),
            swizzle: ::core::ptr::null::<::core::ffi::c_char>(),
            r#type: ::core::ptr::null::<::core::ffi::c_char>(),
            version: ::core::ptr::null::<::core::ffi::c_char>(),
            write_mask: ::core::ptr::null::<::core::ffi::c_char>(),
        },
        flags: flags,
        current: ::core::ptr::null::<vkd3d_shader_instruction>(),
    };
    let mut ins: *mut vkd3d_shader_instruction = ::core::ptr::null_mut::<
        vkd3d_shader_instruction,
    >();
    let mut result: vkd3d_result = vkd3d_result::VKD3D_OK;
    let mut buffer: *mut vkd3d_string_buffer = ::core::ptr::null_mut::<
        vkd3d_string_buffer,
    >();
    let mut it: vsir_program_iterator = vsir_program_iterator {
        array: ::core::ptr::null_mut::<vkd3d_shader_instruction_array>(),
        idx: 0,
    };
    let mut indent: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut indent_str: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    static mut no_colours: vkd3d_d3d_asm_colours = vkd3d_d3d_asm_colours {
        reset: b"\0".as_ptr() as *const ::core::ffi::c_char,
        enumerant: b"\0".as_ptr() as *const ::core::ffi::c_char,
        error: b"\0".as_ptr() as *const ::core::ffi::c_char,
        label: b"\0".as_ptr() as *const ::core::ffi::c_char,
        literal: b"\0".as_ptr() as *const ::core::ffi::c_char,
        modifier: b"\0".as_ptr() as *const ::core::ffi::c_char,
        opcode: b"\0".as_ptr() as *const ::core::ffi::c_char,
        reg: b"\0".as_ptr() as *const ::core::ffi::c_char,
        swizzle: b"\0".as_ptr() as *const ::core::ffi::c_char,
        r#type: b"\0".as_ptr() as *const ::core::ffi::c_char,
        version: b"\0".as_ptr() as *const ::core::ffi::c_char,
        write_mask: b"\0".as_ptr() as *const ::core::ffi::c_char,
    };
    static mut colours: vkd3d_d3d_asm_colours = vkd3d_d3d_asm_colours {
        reset: b"\x1B[m\0".as_ptr() as *const ::core::ffi::c_char,
        enumerant: b"\x1B[93m\0".as_ptr() as *const ::core::ffi::c_char,
        error: b"\x1B[97;41m\0".as_ptr() as *const ::core::ffi::c_char,
        label: b"\x1B[91m\0".as_ptr() as *const ::core::ffi::c_char,
        literal: b"\x1B[95m\0".as_ptr() as *const ::core::ffi::c_char,
        modifier: b"\x1B[36m\0".as_ptr() as *const ::core::ffi::c_char,
        opcode: b"\x1B[96;1m\0".as_ptr() as *const ::core::ffi::c_char,
        reg: b"\x1B[96m\0".as_ptr() as *const ::core::ffi::c_char,
        swizzle: b"\x1B[93m\0".as_ptr() as *const ::core::ffi::c_char,
        r#type: b"\x1B[92m\0".as_ptr() as *const ::core::ffi::c_char,
        version: b"\x1B[36m\0".as_ptr() as *const ::core::ffi::c_char,
        write_mask: b"\x1B[93m\0".as_ptr() as *const ::core::ffi::c_char,
    };
    if (*compile_info).formatting.0
        & vkd3d_shader_compile_option_formatting_flags::VKD3D_SHADER_COMPILE_OPTION_FORMATTING_COLOUR
            .0 != 0
    {
        compiler.colours = colours;
    } else {
        compiler.colours = no_colours;
    }
    if (*compile_info).formatting.0
        & vkd3d_shader_compile_option_formatting_flags::VKD3D_SHADER_COMPILE_OPTION_FORMATTING_INDENT
            .0 != 0
    {
        indent_str = b"    \0".as_ptr() as *const ::core::ffi::c_char;
    } else {
        indent_str = b"\0".as_ptr() as *const ::core::ffi::c_char;
    }
    if (*compile_info).formatting.0
        & vkd3d_shader_compile_option_formatting_flags::VKD3D_SHADER_COMPILE_OPTION_FORMATTING_IO_SIGNATURES
            .0 != 0
        && (*shader_version).major as ::core::ffi::c_int >= 4 as ::core::ffi::c_int
    {
        compiler.flags = vsir_asm_flags(
            compiler.flags.0 | vsir_asm_flags::VSIR_ASM_FLAG_DUMP_SIGNATURES.0,
        );
    }
    buffer = &raw mut compiler.buffer;
    vkd3d_string_buffer_init(buffer);
    compiler.shader_version = *shader_version;
    shader_version = &raw mut compiler.shader_version;
    vkd3d_string_buffer_printf(
        buffer,
        b"%s%s_%u_%u%s\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (compiler.colours.version) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (shader_get_type_prefix((*shader_version).r#type))
                    as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: ((*shader_version).major as ::core::ffi::c_int) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: ((*shader_version).minor as ::core::ffi::c_int) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (compiler.colours.reset) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    if compiler.flags.0 & vsir_asm_flags::VSIR_ASM_FLAG_DUMP_DENORM_MODES.0 != 0 {
        vkd3d_string_buffer_printf(
            buffer,
            b".denorm %s, %s, %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (vsir_denorm_mode_get_name(
                        (*program).f16_denormal_mode,
                        b"??\0".as_ptr() as *const ::core::ffi::c_char,
                    )) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (vsir_denorm_mode_get_name(
                        (*program).f32_denormal_mode,
                        b"??\0".as_ptr() as *const ::core::ffi::c_char,
                    )) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (vsir_denorm_mode_get_name(
                        (*program).f64_denormal_mode,
                        b"??\0".as_ptr() as *const ::core::ffi::c_char,
                    )) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if compiler.flags.0 & vsir_asm_flags::VSIR_ASM_FLAG_DUMP_SIGNATURES.0 != 0
        && {
            result = dump_dxbc_signatures(&raw mut compiler, program);
            result.0 < 0 as ::core::ffi::c_int
        }
    {
        vkd3d_string_buffer_cleanup(buffer);
        return result;
    }
    if compiler.flags.0 & vsir_asm_flags::VSIR_ASM_FLAG_DUMP_DESCRIPTORS.0 != 0 {
        shader_print_descriptors(&raw mut compiler, program);
    }
    if compiler.flags.0
        & (vsir_asm_flags::VSIR_ASM_FLAG_DUMP_SIGNATURES.0 as ::core::ffi::c_int
            | vsir_asm_flags::VSIR_ASM_FLAG_DUMP_DESCRIPTORS.0 as ::core::ffi::c_int
            | vsir_asm_flags::VSIR_ASM_FLAG_DUMP_DENORM_MODES.0 as ::core::ffi::c_int)
            as ::core::ffi::c_uint != 0
    {
        vkd3d_string_buffer_printf(
            buffer,
            b"%s.text%s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (compiler.colours.opcode) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (compiler.colours.reset) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    indent = 0 as ::core::ffi::c_uint;
    it = vsir_program_iterator(&raw mut (*program).instructions);
    ins = vsir_program_iterator_head(&raw mut it);
    while let Some(current_instruction) = crate::RequiredPointer::checked(ins) {
        match (*current_instruction).opcode {
            vkd3d_shader_opcode::VSIR_OP_ELSE
            | vkd3d_shader_opcode::VSIR_OP_ENDIF
            | vkd3d_shader_opcode::VSIR_OP_ENDLOOP
            | vkd3d_shader_opcode::VSIR_OP_ENDREP
            | vkd3d_shader_opcode::VSIR_OP_ENDSWITCH => {
                if indent != 0 {
                    indent = indent.wrapping_sub(1);
                }
            }
            vkd3d_shader_opcode::VSIR_OP_LABEL
            | vkd3d_shader_opcode::VSIR_OP_HS_DECLS
            | vkd3d_shader_opcode::VSIR_OP_HS_CONTROL_POINT_PHASE
            | vkd3d_shader_opcode::VSIR_OP_HS_FORK_PHASE
            | vkd3d_shader_opcode::VSIR_OP_HS_JOIN_PHASE => {
                indent = 0 as ::core::ffi::c_uint;
            }
            _ => {}
        }
        i = 0 as ::core::ffi::c_uint;
        while i < indent {
            vkd3d_string_buffer_printf(
                buffer,
                b"%s\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (indent_str) as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
            i = i.wrapping_add(1);
        }
        shader_dump_instruction(&raw mut compiler, current_instruction);
        match (*current_instruction).opcode {
            vkd3d_shader_opcode::VSIR_OP_ELSE
            | vkd3d_shader_opcode::VSIR_OP_IF
            | vkd3d_shader_opcode::VSIR_OP_IFC
            | vkd3d_shader_opcode::VSIR_OP_LOOP
            | vkd3d_shader_opcode::VSIR_OP_REP
            | vkd3d_shader_opcode::VSIR_OP_SWITCH
            | vkd3d_shader_opcode::VSIR_OP_LABEL => {
                indent = indent.wrapping_add(1);
            }
            _ => {}
        }
        ins = vsir_program_iterator_next(&raw mut it);
    }
    vkd3d_shader_code_from_string_buffer(out, buffer);
    return result;
}
unsafe extern "C" fn trace_signature(
    mut signature: *const vsir_signature,
    mut signature_type: *const ::core::ffi::c_char,
) {
    let mut buffer: vkd3d_string_buffer = vkd3d_string_buffer {
        buffer: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        buffer_size: 0,
        content_size: 0,
    };
    let mut i: ::core::ffi::c_uint = 0;
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"trace_signature\0".as_ptr() as *const ::core::ffi::c_char,
        b"%s signature:%s\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (signature_type) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (if (*signature).element_count == 0 as ::core::ffi::c_uint {
                    b" empty\0".as_ptr() as *const ::core::ffi::c_char
                } else {
                    b"\0".as_ptr() as *const ::core::ffi::c_char
                }) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    vkd3d_string_buffer_init(&raw mut buffer);
    i = 0 as ::core::ffi::c_uint;
    while i < (*signature).element_count {
        let mut element: *const vsir_signature_element = (*signature)
            .elements
            .offset(i as isize);
        vkd3d_string_buffer_clear(&raw mut buffer);
        vkd3d_string_buffer_printf(
            &raw mut buffer,
            b"Element %u: %s %u-%u %s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (i) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (get_component_type_name((*element).component_type))
                        as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*element).register_index) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*element)
                        .register_index
                        .wrapping_add((*element).register_count)) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*element).semantic_name) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        if (*element).semantic_index != -1 as ::core::ffi::c_int as ::core::ffi::c_uint {
            vkd3d_string_buffer_printf(
                &raw mut buffer,
                b"%u\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*element).semantic_index) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
        vkd3d_string_buffer_printf(
            &raw mut buffer,
            b" mask %#x used_mask %#x sysval %s min_precision %s interpolation %u stream %u\0"
                .as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*element).mask) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*element).used_mask) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (get_sysval_semantic_name((*element).sysval_semantic))
                        as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (get_minimum_precision_name((*element).min_precision))
                        as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*element).interpolation_mode.0) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*element).stream_index) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        if (*element).target_location != -1 as ::core::ffi::c_int as ::core::ffi::c_uint
        {
            vkd3d_string_buffer_printf(
                &raw mut buffer,
                b" target %u\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*element).target_location) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        } else {
            vkd3d_string_buffer_printf(
                &raw mut buffer,
                b" unused\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"trace_signature\0".as_ptr() as *const ::core::ffi::c_char,
            b"%s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (buffer.buffer) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        i = i.wrapping_add(1);
    }
    vkd3d_string_buffer_cleanup(&raw mut buffer);
}
unsafe extern "C" fn shader_print_io_declaration(
    mut buffer: *mut vkd3d_string_buffer,
    mut r#type: vsir_register_type,
) {
    match r#type {
        vsir_register_type::VSIR_REGISTER_TEMP => {
            vkd3d_string_buffer_printf(
                buffer,
                b"TEMP\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_INPUT => {
            vkd3d_string_buffer_printf(
                buffer,
                b"INPUT\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_CONST => {
            vkd3d_string_buffer_printf(
                buffer,
                b"CONST\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_ADDR => {
            vkd3d_string_buffer_printf(
                buffer,
                b"ADDR\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_TEXTURE => {
            vkd3d_string_buffer_printf(
                buffer,
                b"TEXTURE\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_RASTOUT => {
            vkd3d_string_buffer_printf(
                buffer,
                b"RASTOUT\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_ATTROUT => {
            vkd3d_string_buffer_printf(
                buffer,
                b"ATTROUT\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_TEXCRDOUT => {
            vkd3d_string_buffer_printf(
                buffer,
                b"TEXCRDOUT\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_OUTPUT => {
            vkd3d_string_buffer_printf(
                buffer,
                b"OUTPUT\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_CONSTINT => {
            vkd3d_string_buffer_printf(
                buffer,
                b"CONSTINT\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_COLOROUT => {
            vkd3d_string_buffer_printf(
                buffer,
                b"COLOROUT\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_DEPTHOUT => {
            vkd3d_string_buffer_printf(
                buffer,
                b"DEPTHOUT\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_COMBINED_SAMPLER => {
            vkd3d_string_buffer_printf(
                buffer,
                b"COMBINED_SAMPLER\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_CONSTBOOL => {
            vkd3d_string_buffer_printf(
                buffer,
                b"CONSTBOOL\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_LOOP => {
            vkd3d_string_buffer_printf(
                buffer,
                b"LOOP\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_TEMPFLOAT16 => {
            vkd3d_string_buffer_printf(
                buffer,
                b"TEMPFLOAT16\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_MISCTYPE => {
            vkd3d_string_buffer_printf(
                buffer,
                b"MISCTYPE\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_LABEL => {
            vkd3d_string_buffer_printf(
                buffer,
                b"LABEL\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_PREDICATE => {
            vkd3d_string_buffer_printf(
                buffer,
                b"PREDICATE\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_IMMCONST => {
            vkd3d_string_buffer_printf(
                buffer,
                b"IMMCONST\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_IMMCONST64 => {
            vkd3d_string_buffer_printf(
                buffer,
                b"IMMCONST64\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_CONSTBUFFER => {
            vkd3d_string_buffer_printf(
                buffer,
                b"CONSTBUFFER\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_IMMCONSTBUFFER => {
            vkd3d_string_buffer_printf(
                buffer,
                b"IMMCONSTBUFFER\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_PRIMID => {
            vkd3d_string_buffer_printf(
                buffer,
                b"PRIMID\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_NULL => {
            vkd3d_string_buffer_printf(
                buffer,
                b"NULL\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_SAMPLER => {
            vkd3d_string_buffer_printf(
                buffer,
                b"SAMPLER\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_RESOURCE => {
            vkd3d_string_buffer_printf(
                buffer,
                b"RESOURCE\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_UAV => {
            vkd3d_string_buffer_printf(
                buffer,
                b"UAV\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_OUTPOINTID => {
            vkd3d_string_buffer_printf(
                buffer,
                b"OUTPOINTID\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_FORKINSTID => {
            vkd3d_string_buffer_printf(
                buffer,
                b"FORKINSTID\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_JOININSTID => {
            vkd3d_string_buffer_printf(
                buffer,
                b"JOININSTID\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_INCONTROLPOINT => {
            vkd3d_string_buffer_printf(
                buffer,
                b"INCONTROLPOINT\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_OUTCONTROLPOINT => {
            vkd3d_string_buffer_printf(
                buffer,
                b"OUTCONTROLPOINT\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_PATCHCONST => {
            vkd3d_string_buffer_printf(
                buffer,
                b"PATCHCONST\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_TESSCOORD => {
            vkd3d_string_buffer_printf(
                buffer,
                b"TESSCOORD\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_GROUPSHAREDMEM => {
            vkd3d_string_buffer_printf(
                buffer,
                b"GROUPSHAREDMEM\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_THREADID => {
            vkd3d_string_buffer_printf(
                buffer,
                b"THREADID\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_THREADGROUPID => {
            vkd3d_string_buffer_printf(
                buffer,
                b"THREADGROUPID\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_LOCALTHREADID => {
            vkd3d_string_buffer_printf(
                buffer,
                b"LOCALTHREADID\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_LOCALTHREADINDEX => {
            vkd3d_string_buffer_printf(
                buffer,
                b"LOCALTHREADINDEX\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_IDXTEMP => {
            vkd3d_string_buffer_printf(
                buffer,
                b"IDXTEMP\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_STREAM => {
            vkd3d_string_buffer_printf(
                buffer,
                b"STREAM\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_FUNCTIONBODY => {
            vkd3d_string_buffer_printf(
                buffer,
                b"FUNCTIONBODY\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_FUNCTIONPOINTER => {
            vkd3d_string_buffer_printf(
                buffer,
                b"FUNCTIONPOINTER\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_COVERAGE => {
            vkd3d_string_buffer_printf(
                buffer,
                b"COVERAGE\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_SAMPLEMASK => {
            vkd3d_string_buffer_printf(
                buffer,
                b"SAMPLEMASK\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_GSINSTID => {
            vkd3d_string_buffer_printf(
                buffer,
                b"GSINSTID\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_DEPTHOUTGE => {
            vkd3d_string_buffer_printf(
                buffer,
                b"DEPTHOUTGE\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_DEPTHOUTLE => {
            vkd3d_string_buffer_printf(
                buffer,
                b"DEPTHOUTLE\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_RASTERIZER => {
            vkd3d_string_buffer_printf(
                buffer,
                b"RASTERIZER\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_OUTSTENCILREF => {
            vkd3d_string_buffer_printf(
                buffer,
                b"OUTSTENCILREF\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_UNDEF => {
            vkd3d_string_buffer_printf(
                buffer,
                b"UNDEF\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_SSA => {
            vkd3d_string_buffer_printf(
                buffer,
                b"SSA\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_WAVELANECOUNT => {
            vkd3d_string_buffer_printf(
                buffer,
                b"WAVELANECOUNT\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_WAVELANEINDEX => {
            vkd3d_string_buffer_printf(
                buffer,
                b"WAVELANEINDEX\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_PARAMETER => {
            vkd3d_string_buffer_printf(
                buffer,
                b"PARAMETER\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_POINT_COORD => {
            vkd3d_string_buffer_printf(
                buffer,
                b"POINT_COORD\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_OUT_POINT_SIZE => {
            vkd3d_string_buffer_printf(
                buffer,
                b"OUT_POINT_SIZE\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        vsir_register_type::VSIR_REGISTER_INVALID
        | vsir_register_type::VSIR_REGISTER_TYPE_COUNT
        | _ => {}
    }
    vkd3d_string_buffer_printf(
        buffer,
        b"<invalid register type %#x>\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: (r#type.0) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn trace_io_declarations(mut program: *const vsir_program) {
    let mut buffer: vkd3d_string_buffer = vkd3d_string_buffer {
        buffer: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        buffer_size: 0,
        content_size: 0,
    };
    let mut empty: bool = r#true != 0;
    let mut i: ::core::ffi::c_uint = 0;
    vkd3d_string_buffer_init(&raw mut buffer);
    vkd3d_string_buffer_printf(
        &raw mut buffer,
        b"Input/output declarations:\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    i = 0 as ::core::ffi::c_uint;
    while (i as usize)
        < ::core::mem::size_of::<[uint32_t; 2]>().wrapping_mul(CHAR_BIT as usize)
    {
        if bitmap_is_set(&raw const (*program).io_dcls as *const uint32_t, i) {
            vkd3d_string_buffer_printf(
                &raw mut buffer,
                if empty as ::core::ffi::c_int != 0 {
                    b" \0".as_ptr() as *const ::core::ffi::c_char
                } else {
                    b" | \0".as_ptr() as *const ::core::ffi::c_char
                },
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            shader_print_io_declaration(&raw mut buffer, vsir_register_type(i));
            empty = r#false != 0;
        }
        i = i.wrapping_add(1);
    }
    if empty {
        vkd3d_string_buffer_printf(
            &raw mut buffer,
            b" empty\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"trace_io_declarations\0".as_ptr() as *const ::core::ffi::c_char,
        b"%s\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (buffer.buffer) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    vkd3d_string_buffer_cleanup(&raw mut buffer);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vsir_program_trace(mut program: *mut vsir_program) {
    let flags: ::core::ffi::c_uint = (vsir_asm_flags::VSIR_ASM_FLAG_DUMP_TYPES.0
        as ::core::ffi::c_int
        | vsir_asm_flags::VSIR_ASM_FLAG_DUMP_ALL_INDICES.0 as ::core::ffi::c_int
        | vsir_asm_flags::VSIR_ASM_FLAG_DUMP_SIGNATURES.0 as ::core::ffi::c_int
        | vsir_asm_flags::VSIR_ASM_FLAG_DUMP_DESCRIPTORS.0 as ::core::ffi::c_int
        | vsir_asm_flags::VSIR_ASM_FLAG_DUMP_DENORM_MODES.0 as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
    let mut message_context: vkd3d_shader_message_context = vkd3d_shader_message_context {
        log_level: vkd3d_shader_log_level::VKD3D_SHADER_LOG_NONE,
        messages: vkd3d_string_buffer {
            buffer: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            buffer_size: 0,
            content_size: 0,
        },
    };
    let mut compile_info: vsir_compile_info = vsir_compile_info {
        formatting: vkd3d_shader_compile_option_formatting_flags::VKD3D_SHADER_COMPILE_OPTION_FORMATTING_NONE,
        api_version: vkd3d_shader_api_version::VKD3D_SHADER_API_VERSION_1_0,
        matrix_majority: vkd3d_shader_compile_option_pack_matrix_order(0),
        denormal_mode_f16: vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_ANY,
        denormal_mode_f32: vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_ANY,
        denormal_mode_f64: vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_ANY,
        strip_debug_ssbo_uavs_uav_read_without_format_write_tess_geom_point_size_map_semantic_names_double_as_float_alias_const_global_uniforms_allow_half_globals_fragment_origin_lower_left_feature_int64_feature_float64_feature_wave_ops_feature_zero_init_tgsm_child_effect_warn_implicit_truncation_include_empty_buffers_denormal_mode_override_f16_denormal_mode_override_f32_denormal_mode_override_f64: [0; 3],
        c2rust_padding: [0; 1],
    };
    let mut code: vkd3d_shader_code = vkd3d_shader_code {
        code: ::core::ptr::null::<::core::ffi::c_void>(),
        size: 0,
    };
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut q: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut end: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    vkd3d_shader_message_context_init(
        &raw mut message_context,
        vkd3d_shader_log_level::VKD3D_SHADER_LOG_NONE,
    );
    trace_signature(
        &raw mut (*program).input_signature,
        b"Input\0".as_ptr() as *const ::core::ffi::c_char,
    );
    trace_signature(
        &raw mut (*program).output_signature,
        b"Output\0".as_ptr() as *const ::core::ffi::c_char,
    );
    trace_signature(
        &raw mut (*program).patch_constant_signature,
        b"Patch-constant\0".as_ptr() as *const ::core::ffi::c_char,
    );
    trace_io_declarations(program);
    vsir_compile_info_init(
        &raw mut compile_info,
        ::core::ptr::null::<vkd3d_shader_compile_info>(),
    );
    if d3d_asm_compile(
            program,
            &raw mut compile_info,
            &raw mut code,
            vsir_asm_flags(flags),
            &raw mut message_context,
        )
        .0 != vkd3d_result::VKD3D_OK.0
    {
        return;
    }
    vkd3d_shader_message_context_cleanup(&raw mut message_context);
    end = (code.code as *const ::core::ffi::c_char).offset(code.size as isize);
    p = code.code as *const ::core::ffi::c_char;
    while p < end {
        q = memchr(
            p as *const ::core::ffi::c_void,
            '\n' as ::core::ffi::c_int,
            end.offset_from(p) as size_t,
        ) as *const ::core::ffi::c_char;
        if q.is_null() {
            q = end;
        } else {
            q = q.offset(1);
        }
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"vsir_program_trace\0".as_ptr() as *const ::core::ffi::c_char,
            b"    %.*s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (q.offset_from(p) as ::core::ffi::c_int) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (p) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        p = q;
    }
    vkd3d_shader_free_shader_code(&raw mut code);
}
pub const __CHAR_BIT__: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
