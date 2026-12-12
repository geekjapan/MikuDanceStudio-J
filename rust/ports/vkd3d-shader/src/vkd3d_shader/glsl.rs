unsafe extern "C" {
    unsafe fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    unsafe fn vkd3d_debug_channel_get_flags(
        channel: *mut vkd3d_debug_channel,
        vkd3d_dbg_env_name: *const ::core::ffi::c_char,
    ) -> uint8_t;
    #[link_name = "c2rust_internal_varargs_vkd3d_debug_channel_printf"]
    unsafe fn vkd3d_debug_channel_printf(
        channel: *mut vkd3d_debug_channel,
        vkd3d_dbg_env_name: *const ::core::ffi::c_char,
        cls: vkd3d_debug_class,
        function: *const ::core::ffi::c_char,
        fmt: *const ::core::ffi::c_char,
        _: *const crate::c2rust_stable_varargs::Slot,
    );
    unsafe fn vkd3d_shader_get_version(
        major: *mut ::core::ffi::c_uint,
        minor: *mut ::core::ffi::c_uint,
    ) -> *const ::core::ffi::c_char;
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
    unsafe fn vsir_dimension_get_name(
        d: vsir_dimension,
        error: *const ::core::ffi::c_char,
    ) -> *const ::core::ffi::c_char;
    unsafe fn vkd3d_shader_find_descriptor(
        info: *const vsir_descriptor_info,
        r#type: vkd3d_shader_descriptor_type,
        register_id: ::core::ffi::c_uint,
    ) -> *const vsir_descriptor;
    unsafe fn vsir_program_allocate_temp_registers(
        program: *mut vsir_program,
        config_flags: uint64_t,
        compile_info: *const vkd3d_shader_compile_info,
        message_context: *mut vkd3d_shader_message_context,
    ) -> vkd3d_result;
    unsafe fn vsir_program_find_tgsm(
        program: *mut vsir_program,
        register_id: ::core::ffi::c_uint,
    ) -> *mut vsir_tgsm;
    unsafe fn vsir_program_transform(
        program: *mut vsir_program,
        config_flags: uint64_t,
        compile_info: *const vkd3d_shader_compile_info,
        message_context: *mut vkd3d_shader_message_context,
    ) -> vkd3d_result;
    unsafe fn vkd3d_string_buffer_get(
        list: *mut vkd3d_string_buffer_cache,
    ) -> *mut vkd3d_string_buffer;
    unsafe fn vkd3d_string_buffer_cache_cleanup(list: *mut vkd3d_string_buffer_cache);
    unsafe fn vkd3d_string_buffer_cache_init(list: *mut vkd3d_string_buffer_cache);
    #[link_name = "c2rust_internal_varargs_vkd3d_string_buffer_printf"]
    unsafe fn vkd3d_string_buffer_printf(
        buffer: *mut vkd3d_string_buffer,
        format: *const ::core::ffi::c_char,
        _: *const crate::c2rust_stable_varargs::Slot,
    ) -> ::core::ffi::c_int;
    unsafe fn vkd3d_string_buffer_release(
        list: *mut vkd3d_string_buffer_cache,
        buffer: *mut vkd3d_string_buffer,
    );
    unsafe fn vkd3d_string_buffer_trace_(
        buffer: *const vkd3d_string_buffer,
        function: *const ::core::ffi::c_char,
    );
    unsafe fn vkd3d_string_buffer_vprintf(
        buffer: *mut vkd3d_string_buffer,
        format: *const ::core::ffi::c_char,
        args: crate::c2rust_stable_varargs::Arg,
    ) -> ::core::ffi::c_int;
    unsafe fn vkd3d_shader_code_from_string_buffer(
        code: *mut vkd3d_shader_code,
        buffer: *mut vkd3d_string_buffer,
    );
    unsafe fn vkd3d_shader_verror(
        context: *mut vkd3d_shader_message_context,
        location: *const vkd3d_shader_location,
        error: vkd3d_shader_error,
        function: *const ::core::ffi::c_char,
        format: *const ::core::ffi::c_char,
        args: crate::c2rust_stable_varargs::Arg,
    );
}
pub type __builtin_va_list = __va_list;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __va_list {
    pub __stack: *mut ::core::ffi::c_void,
    pub __gr_top: *mut ::core::ffi::c_void,
    pub __vr_top: *mut ::core::ffi::c_void,
    pub __gr_offs: ::core::ffi::c_int,
    pub __vr_offs: ::core::ffi::c_int,
}
pub type size_t = usize;
pub type __gnuc_va_list = __builtin_va_list;
pub type va_list = __gnuc_va_list;
pub type uint8_t = u8;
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
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_visibility(pub ::core::ffi::c_uint);
impl vkd3d_shader_visibility {
    pub const VKD3D_SHADER_VISIBILITY_ALL: Self = Self(0);
    pub const VKD3D_SHADER_VISIBILITY_VERTEX: Self = Self(1);
    pub const VKD3D_SHADER_VISIBILITY_HULL: Self = Self(2);
    pub const VKD3D_SHADER_VISIBILITY_DOMAIN: Self = Self(3);
    pub const VKD3D_SHADER_VISIBILITY_GEOMETRY: Self = Self(4);
    pub const VKD3D_SHADER_VISIBILITY_PIXEL: Self = Self(5);
    pub const VKD3D_SHADER_VISIBILITY_COMPUTE: Self = Self(1000000000);
    pub const VKD3D_SHADER_VISIBILITY_FORCE_32BIT: Self = Self(2147483647);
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_descriptor_binding {
    pub set: ::core::ffi::c_uint,
    pub binding: ::core::ffi::c_uint,
    pub count: ::core::ffi::c_uint,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_binding_flag(pub ::core::ffi::c_uint);
impl vkd3d_shader_binding_flag {
    pub const VKD3D_SHADER_BINDING_FLAG_BUFFER: Self = Self(1);
    pub const VKD3D_SHADER_BINDING_FLAG_IMAGE: Self = Self(2);
    pub const VKD3D_SHADER_BINDING_FLAG_FORCE_32BIT: Self = Self(2147483647);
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_resource_binding {
    pub r#type: vkd3d_shader_descriptor_type,
    pub register_space: ::core::ffi::c_uint,
    pub register_index: ::core::ffi::c_uint,
    pub shader_visibility: vkd3d_shader_visibility,
    pub flags: ::core::ffi::c_uint,
    pub binding: vkd3d_shader_descriptor_binding,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_combined_resource_sampler {
    pub resource_space: ::core::ffi::c_uint,
    pub resource_index: ::core::ffi::c_uint,
    pub sampler_space: ::core::ffi::c_uint,
    pub sampler_index: ::core::ffi::c_uint,
    pub shader_visibility: vkd3d_shader_visibility,
    pub flags: ::core::ffi::c_uint,
    pub binding: vkd3d_shader_descriptor_binding,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_uav_counter_binding {
    pub register_space: ::core::ffi::c_uint,
    pub register_index: ::core::ffi::c_uint,
    pub shader_visibility: vkd3d_shader_visibility,
    pub binding: vkd3d_shader_descriptor_binding,
    pub offset: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_push_constant_buffer {
    pub register_space: ::core::ffi::c_uint,
    pub register_index: ::core::ffi::c_uint,
    pub shader_visibility: vkd3d_shader_visibility,
    pub offset: ::core::ffi::c_uint,
    pub size: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_interface_info {
    pub r#type: vkd3d_shader_structure_type,
    pub next: *const ::core::ffi::c_void,
    pub bindings: *const vkd3d_shader_resource_binding,
    pub binding_count: ::core::ffi::c_uint,
    pub push_constant_buffers: *const vkd3d_shader_push_constant_buffer,
    pub push_constant_buffer_count: ::core::ffi::c_uint,
    pub combined_samplers: *const vkd3d_shader_combined_resource_sampler,
    pub combined_sampler_count: ::core::ffi::c_uint,
    pub uav_counters: *const vkd3d_shader_uav_counter_binding,
    pub uav_counter_count: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_descriptor_offset {
    pub static_offset: ::core::ffi::c_uint,
    pub dynamic_offset_index: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_descriptor_offset_info {
    pub r#type: vkd3d_shader_structure_type,
    pub next: *const ::core::ffi::c_void,
    pub descriptor_table_offset: ::core::ffi::c_uint,
    pub descriptor_table_count: ::core::ffi::c_uint,
    pub binding_offsets: *const vkd3d_shader_descriptor_offset,
    pub uav_counter_offsets: *const vkd3d_shader_descriptor_offset,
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
pub struct vkd3d_shader_descriptor_info_flag(pub ::core::ffi::c_uint);
impl vkd3d_shader_descriptor_info_flag {
    pub const VKD3D_SHADER_DESCRIPTOR_INFO_FLAG_UAV_COUNTER: Self = Self(1);
    pub const VKD3D_SHADER_DESCRIPTOR_INFO_FLAG_UAV_READ: Self = Self(2);
    pub const VKD3D_SHADER_DESCRIPTOR_INFO_FLAG_SAMPLER_COMPARISON_MODE: Self = Self(4);
    pub const VKD3D_SHADER_DESCRIPTOR_INFO_FLAG_UAV_ATOMICS: Self = Self(8);
    pub const VKD3D_SHADER_DESCRIPTOR_INFO_FLAG_RAW_BUFFER: Self = Self(16);
    pub const VKD3D_SHADER_DESCRIPTOR_INFO_FLAG_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_combined_resource_sampler_info {
    pub resource_space: ::core::ffi::c_uint,
    pub resource_index: ::core::ffi::c_uint,
    pub sampler_space: ::core::ffi::c_uint,
    pub sampler_index: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_scan_combined_resource_sampler_info {
    pub r#type: vkd3d_shader_structure_type,
    pub next: *const ::core::ffi::c_void,
    pub combined_samplers: *mut vkd3d_shader_combined_resource_sampler_info,
    pub combined_sampler_count: ::core::ffi::c_uint,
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
pub struct vkd3d_shader_error(pub ::core::ffi::c_uint);
impl vkd3d_shader_error {
    pub const VKD3D_SHADER_ERROR_DXBC_INVALID_SIZE: Self = Self(1);
    pub const VKD3D_SHADER_ERROR_DXBC_INVALID_MAGIC: Self = Self(2);
    pub const VKD3D_SHADER_ERROR_DXBC_INVALID_CHECKSUM: Self = Self(3);
    pub const VKD3D_SHADER_ERROR_DXBC_INVALID_VERSION: Self = Self(4);
    pub const VKD3D_SHADER_ERROR_DXBC_INVALID_CHUNK_OFFSET: Self = Self(5);
    pub const VKD3D_SHADER_ERROR_DXBC_INVALID_CHUNK_SIZE: Self = Self(6);
    pub const VKD3D_SHADER_ERROR_DXBC_OUT_OF_MEMORY: Self = Self(7);
    pub const VKD3D_SHADER_ERROR_DXBC_INVALID_SIGNATURE: Self = Self(8);
    pub const VKD3D_SHADER_ERROR_DXBC_INVALID_STRING_REFERENCE: Self = Self(9);
    pub const VKD3D_SHADER_ERROR_DXBC_INVALID_COMPONENT_TYPE: Self = Self(10);
    pub const VKD3D_SHADER_ERROR_TPF_MISMATCHED_CF: Self = Self(1000);
    pub const VKD3D_SHADER_ERROR_TPF_INVALID_REGISTER_RANGE: Self = Self(1001);
    pub const VKD3D_SHADER_ERROR_TPF_OUT_OF_MEMORY: Self = Self(1002);
    pub const VKD3D_SHADER_ERROR_TPF_INVALID_REGISTER_INDEX_COUNT: Self = Self(1003);
    pub const VKD3D_SHADER_ERROR_TPF_TOO_MANY_REGISTERS: Self = Self(1004);
    pub const VKD3D_SHADER_ERROR_TPF_INVALID_IO_REGISTER: Self = Self(1005);
    pub const VKD3D_SHADER_ERROR_TPF_INVALID_INDEX_RANGE_DCL: Self = Self(1006);
    pub const VKD3D_SHADER_ERROR_TPF_INVALID_CASE_VALUE: Self = Self(1007);
    pub const VKD3D_SHADER_ERROR_TPF_INVALID_REGISTER_DIMENSION: Self = Self(1008);
    pub const VKD3D_SHADER_ERROR_TPF_INVALID_REGISTER_SWIZZLE: Self = Self(1009);
    pub const VKD3D_SHADER_ERROR_TPF_INVALID_REGISTER_DCL: Self = Self(1010);
    pub const VKD3D_SHADER_ERROR_TPF_INTERNAL: Self = Self(1011);
    pub const VKD3D_SHADER_ERROR_TPF_NOT_IMPLEMENTED: Self = Self(1012);
    pub const VKD3D_SHADER_WARNING_TPF_MASK_NOT_CONTIGUOUS: Self = Self(1300);
    pub const VKD3D_SHADER_WARNING_TPF_UNHANDLED_INDEX_RANGE_MASK: Self = Self(1301);
    pub const VKD3D_SHADER_WARNING_TPF_UNHANDLED_REGISTER_MASK: Self = Self(1302);
    pub const VKD3D_SHADER_WARNING_TPF_UNHANDLED_REGISTER_SWIZZLE: Self = Self(1303);
    pub const VKD3D_SHADER_ERROR_SPV_DESCRIPTOR_BINDING_NOT_FOUND: Self = Self(2000);
    pub const VKD3D_SHADER_ERROR_SPV_INVALID_REGISTER_TYPE: Self = Self(2001);
    pub const VKD3D_SHADER_ERROR_SPV_INVALID_DESCRIPTOR_BINDING: Self = Self(2002);
    pub const VKD3D_SHADER_ERROR_SPV_DESCRIPTOR_IDX_UNSUPPORTED: Self = Self(2003);
    pub const VKD3D_SHADER_ERROR_SPV_UNSUPPORTED_FEATURE: Self = Self(2004);
    pub const VKD3D_SHADER_ERROR_SPV_OUT_OF_MEMORY: Self = Self(2005);
    pub const VKD3D_SHADER_ERROR_SPV_INVALID_TYPE: Self = Self(2006);
    pub const VKD3D_SHADER_ERROR_SPV_INVALID_HANDLER: Self = Self(2007);
    pub const VKD3D_SHADER_ERROR_SPV_NOT_IMPLEMENTED: Self = Self(2008);
    pub const VKD3D_SHADER_ERROR_SPV_INVALID_SHADER: Self = Self(2009);
    pub const VKD3D_SHADER_WARNING_SPV_INVALID_SWIZZLE: Self = Self(2300);
    pub const VKD3D_SHADER_WARNING_SPV_INVALID_UAV_FLAGS: Self = Self(2301);
    pub const VKD3D_SHADER_WARNING_SPV_IGNORING_FLAG: Self = Self(2302);
    pub const VKD3D_SHADER_WARNING_SPV_INVALID_SIZE: Self = Self(2303);
    pub const VKD3D_SHADER_ERROR_RS_OUT_OF_MEMORY: Self = Self(3000);
    pub const VKD3D_SHADER_ERROR_RS_INVALID_VERSION: Self = Self(3001);
    pub const VKD3D_SHADER_ERROR_RS_INVALID_ROOT_PARAMETER_TYPE: Self = Self(3002);
    pub const VKD3D_SHADER_ERROR_RS_INVALID_DESCRIPTOR_RANGE_TYPE: Self = Self(3003);
    pub const VKD3D_SHADER_ERROR_RS_MIXED_DESCRIPTOR_RANGE_TYPES: Self = Self(3004);
    pub const VKD3D_SHADER_ERROR_PP_INVALID_SYNTAX: Self = Self(4000);
    pub const VKD3D_SHADER_ERROR_PP_ERROR_DIRECTIVE: Self = Self(4001);
    pub const VKD3D_SHADER_ERROR_PP_INCLUDE_FAILED: Self = Self(4002);
    pub const VKD3D_SHADER_WARNING_PP_ALREADY_DEFINED: Self = Self(4300);
    pub const VKD3D_SHADER_WARNING_PP_INVALID_DIRECTIVE: Self = Self(4301);
    pub const VKD3D_SHADER_WARNING_PP_ARGUMENT_COUNT_MISMATCH: Self = Self(4302);
    pub const VKD3D_SHADER_WARNING_PP_UNKNOWN_DIRECTIVE: Self = Self(4303);
    pub const VKD3D_SHADER_WARNING_PP_UNTERMINATED_MACRO: Self = Self(4304);
    pub const VKD3D_SHADER_WARNING_PP_UNTERMINATED_IF: Self = Self(4305);
    pub const VKD3D_SHADER_WARNING_PP_DIV_BY_ZERO: Self = Self(4306);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_SYNTAX: Self = Self(5000);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_MODIFIER: Self = Self(5001);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_TYPE: Self = Self(5002);
    pub const VKD3D_SHADER_ERROR_HLSL_MODIFIES_CONST: Self = Self(5003);
    pub const VKD3D_SHADER_ERROR_HLSL_MISSING_SEMANTIC: Self = Self(5004);
    pub const VKD3D_SHADER_ERROR_HLSL_NOT_DEFINED: Self = Self(5005);
    pub const VKD3D_SHADER_ERROR_HLSL_REDEFINED: Self = Self(5006);
    pub const VKD3D_SHADER_ERROR_HLSL_WRONG_PARAMETER_COUNT: Self = Self(5007);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_SIZE: Self = Self(5008);
    pub const VKD3D_SHADER_ERROR_HLSL_MISSING_INITIALIZER: Self = Self(5009);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_LVALUE: Self = Self(5010);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_WRITEMASK: Self = Self(5011);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_INDEX: Self = Self(5012);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_SEMANTIC: Self = Self(5013);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_RETURN: Self = Self(5014);
    pub const VKD3D_SHADER_ERROR_HLSL_OVERLAPPING_RESERVATIONS: Self = Self(5015);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_RESERVATION: Self = Self(5016);
    pub const VKD3D_SHADER_ERROR_HLSL_NOT_IMPLEMENTED: Self = Self(5017);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_TEXEL_OFFSET: Self = Self(5018);
    pub const VKD3D_SHADER_ERROR_HLSL_OFFSET_OUT_OF_BOUNDS: Self = Self(5019);
    pub const VKD3D_SHADER_ERROR_HLSL_INCOMPATIBLE_PROFILE: Self = Self(5020);
    pub const VKD3D_SHADER_ERROR_HLSL_DIVISION_BY_ZERO: Self = Self(5021);
    pub const VKD3D_SHADER_ERROR_HLSL_NON_STATIC_OBJECT_REF: Self = Self(5022);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_THREAD_COUNT: Self = Self(5023);
    pub const VKD3D_SHADER_ERROR_HLSL_MISSING_ATTRIBUTE: Self = Self(5024);
    pub const VKD3D_SHADER_ERROR_HLSL_RECURSIVE_CALL: Self = Self(5025);
    pub const VKD3D_SHADER_ERROR_HLSL_INCONSISTENT_SAMPLER: Self = Self(5026);
    pub const VKD3D_SHADER_ERROR_HLSL_NON_FINITE_RESULT: Self = Self(5027);
    pub const VKD3D_SHADER_ERROR_HLSL_DUPLICATE_SWITCH_CASE: Self = Self(5028);
    pub const VKD3D_SHADER_ERROR_HLSL_MISSING_TECHNIQUE: Self = Self(5029);
    pub const VKD3D_SHADER_ERROR_HLSL_UNKNOWN_MODIFIER: Self = Self(5030);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_STATE_BLOCK_ENTRY: Self = Self(5031);
    pub const VKD3D_SHADER_ERROR_HLSL_FAILED_FORCED_UNROLL: Self = Self(5032);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_PROFILE: Self = Self(5033);
    pub const VKD3D_SHADER_ERROR_HLSL_MISPLACED_COMPILE: Self = Self(5034);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_DOMAIN: Self = Self(5035);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_CONTROL_POINT_COUNT: Self = Self(5036);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_OUTPUT_PRIMITIVE: Self = Self(5037);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_PARTITIONING: Self = Self(5038);
    pub const VKD3D_SHADER_ERROR_HLSL_MISPLACED_SAMPLER_STATE: Self = Self(5039);
    pub const VKD3D_SHADER_ERROR_HLSL_AMBIGUOUS_CALL: Self = Self(5040);
    pub const VKD3D_SHADER_ERROR_HLSL_DUPLICATE_PATCH: Self = Self(5041);
    pub const VKD3D_SHADER_ERROR_HLSL_INVALID_MAX_VERTEX_COUNT: Self = Self(5042);
    pub const VKD3D_SHADER_ERROR_HLSL_MISSING_PRIMITIVE_TYPE: Self = Self(5043);
    pub const VKD3D_SHADER_ERROR_HLSL_MISPLACED_STREAM_OUTPUT: Self = Self(5044);
    pub const VKD3D_SHADER_ERROR_HLSL_MISSING_INPUT_PATCH: Self = Self(5045);
    pub const VKD3D_SHADER_ERROR_HLSL_CANNOT_FLATTEN: Self = Self(5046);
    pub const VKD3D_SHADER_ERROR_HLSL_FUNCTION_MISSING_SEMANTIC: Self = Self(5047);
    pub const VKD3D_SHADER_WARNING_HLSL_IMPLICIT_TRUNCATION: Self = Self(5300);
    pub const VKD3D_SHADER_WARNING_HLSL_DIVISION_BY_ZERO: Self = Self(5301);
    pub const VKD3D_SHADER_WARNING_HLSL_UNKNOWN_ATTRIBUTE: Self = Self(5302);
    pub const VKD3D_SHADER_WARNING_HLSL_IMAGINARY_NUMERIC_RESULT: Self = Self(5303);
    pub const VKD3D_SHADER_WARNING_HLSL_NON_FINITE_RESULT: Self = Self(5304);
    pub const VKD3D_SHADER_WARNING_HLSL_IGNORED_ATTRIBUTE: Self = Self(5305);
    pub const VKD3D_SHADER_WARNING_HLSL_IGNORED_DEFAULT_VALUE: Self = Self(5306);
    pub const VKD3D_SHADER_WARNING_HLSL_IGNORED_MODIFIER: Self = Self(5307);
    pub const VKD3D_SHADER_WARNING_HLSL_OVERRIDDEN_SEMANTIC: Self = Self(5308);
    pub const VKD3D_SHADER_WARNING_HLSL_REDEFINED: Self = Self(5309);
    pub const VKD3D_SHADER_ERROR_GLSL_INTERNAL: Self = Self(6000);
    pub const VKD3D_SHADER_ERROR_GLSL_BINDING_NOT_FOUND: Self = Self(6001);
    pub const VKD3D_SHADER_ERROR_GLSL_UNSUPPORTED: Self = Self(6002);
    pub const VKD3D_SHADER_ERROR_D3DBC_UNEXPECTED_EOF: Self = Self(7000);
    pub const VKD3D_SHADER_ERROR_D3DBC_INVALID_VERSION_TOKEN: Self = Self(7001);
    pub const VKD3D_SHADER_ERROR_D3DBC_INVALID_OPCODE: Self = Self(7002);
    pub const VKD3D_SHADER_ERROR_D3DBC_INVALID_RESOURCE_TYPE: Self = Self(7003);
    pub const VKD3D_SHADER_ERROR_D3DBC_OUT_OF_MEMORY: Self = Self(7004);
    pub const VKD3D_SHADER_ERROR_D3DBC_INVALID_REGISTER_INDEX: Self = Self(7005);
    pub const VKD3D_SHADER_ERROR_D3DBC_UNDECLARED_SEMANTIC: Self = Self(7006);
    pub const VKD3D_SHADER_ERROR_D3DBC_INVALID_REGISTER_TYPE: Self = Self(7007);
    pub const VKD3D_SHADER_ERROR_D3DBC_INVALID_REGISTER_COUNT: Self = Self(7008);
    pub const VKD3D_SHADER_ERROR_D3DBC_NOT_IMPLEMENTED: Self = Self(7009);
    pub const VKD3D_SHADER_ERROR_D3DBC_INVALID_PROFILE: Self = Self(7010);
    pub const VKD3D_SHADER_ERROR_D3DBC_INVALID_WRITEMASK: Self = Self(7011);
    pub const VKD3D_SHADER_ERROR_D3DBC_INVALID_INDIRECT_ADDRESS: Self = Self(7012);
    pub const VKD3D_SHADER_WARNING_D3DBC_IGNORED_INSTRUCTION_FLAGS: Self = Self(7300);
    pub const VKD3D_SHADER_ERROR_DXIL_OUT_OF_MEMORY: Self = Self(8000);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_SIZE: Self = Self(8001);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_CHUNK_OFFSET: Self = Self(8002);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_CHUNK_SIZE: Self = Self(8003);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_BITCODE: Self = Self(8004);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_OPERAND_COUNT: Self = Self(8005);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_TYPE_TABLE: Self = Self(8006);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_VALUE_SYMTAB: Self = Self(8007);
    pub const VKD3D_SHADER_ERROR_DXIL_UNSUPPORTED: Self = Self(8008);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_FUNCTION_DCL: Self = Self(8009);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_TYPE_ID: Self = Self(8010);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_MODULE: Self = Self(8011);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_OPERAND: Self = Self(8012);
    pub const VKD3D_SHADER_ERROR_DXIL_UNHANDLED_INTRINSIC: Self = Self(8013);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_METADATA: Self = Self(8014);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_ENTRY_POINT: Self = Self(8015);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_SIGNATURE: Self = Self(8016);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_PROPERTIES: Self = Self(8017);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_RESOURCES: Self = Self(8018);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_RESOURCE_HANDLE: Self = Self(8019);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_CONSTANT: Self = Self(8020);
    pub const VKD3D_SHADER_ERROR_DXIL_NOT_IMPLEMENTED: Self = Self(8021);
    pub const VKD3D_SHADER_ERROR_DXIL_DUPLICATED_BLOCK: Self = Self(8022);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_STRING: Self = Self(8023);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_ATTRIBUTE_KIND: Self = Self(8024);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_ATTRIBUTE: Self = Self(8025);
    pub const VKD3D_SHADER_ERROR_DXIL_INVALID_TYPE: Self = Self(8026);
    pub const VKD3D_SHADER_WARNING_DXIL_UNKNOWN_MAGIC_NUMBER: Self = Self(8300);
    pub const VKD3D_SHADER_WARNING_DXIL_UNKNOWN_SHADER_TYPE: Self = Self(8301);
    pub const VKD3D_SHADER_WARNING_DXIL_INVALID_BLOCK_LENGTH: Self = Self(8302);
    pub const VKD3D_SHADER_WARNING_DXIL_INVALID_MODULE_LENGTH: Self = Self(8303);
    pub const VKD3D_SHADER_WARNING_DXIL_IGNORING_OPERANDS: Self = Self(8304);
    pub const VKD3D_SHADER_WARNING_DXIL_TYPE_MISMATCH: Self = Self(8305);
    pub const VKD3D_SHADER_WARNING_DXIL_ENTRY_POINT_MISMATCH: Self = Self(8306);
    pub const VKD3D_SHADER_WARNING_DXIL_INVALID_MASK: Self = Self(8307);
    pub const VKD3D_SHADER_WARNING_DXIL_INVALID_OPERATION: Self = Self(8308);
    pub const VKD3D_SHADER_WARNING_DXIL_IGNORING_ATTACHMENT: Self = Self(8309);
    pub const VKD3D_SHADER_WARNING_DXIL_UNDEFINED_OPERAND: Self = Self(8310);
    pub const VKD3D_SHADER_WARNING_DXIL_IGNORING_RECORD: Self = Self(8311);
    pub const VKD3D_SHADER_WARNING_DXIL_UNKNOWN_TYPE: Self = Self(8312);
    pub const VKD3D_SHADER_ERROR_VSIR_NOT_IMPLEMENTED: Self = Self(9000);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_OPCODE: Self = Self(9001);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_REGISTER_TYPE: Self = Self(9002);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_WRITE_MASK: Self = Self(9003);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_MODIFIERS: Self = Self(9004);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_SHIFT: Self = Self(9005);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_SWIZZLE: Self = Self(9006);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_PRECISION: Self = Self(9007);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_DATA_TYPE: Self = Self(9008);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_DIMENSION: Self = Self(9009);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_INDEX_COUNT: Self = Self(9010);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_DEST_COUNT: Self = Self(9011);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_SOURCE_COUNT: Self = Self(9012);
    pub const VKD3D_SHADER_ERROR_VSIR_DUPLICATE_DCL_TEMPS: Self = Self(9013);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_DCL_TEMPS: Self = Self(9014);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_INDEX: Self = Self(9015);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_CONTROL_FLOW: Self = Self(9016);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_SSA_USAGE: Self = Self(9017);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_TESSELLATION: Self = Self(9018);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_GS: Self = Self(9019);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_PARAMETER: Self = Self(9020);
    pub const VKD3D_SHADER_ERROR_VSIR_MISSING_SEMANTIC: Self = Self(9021);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_SIGNATURE: Self = Self(9022);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_RANGE: Self = Self(9023);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_DESCRIPTOR_TYPE: Self = Self(9024);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_RESOURCE_TYPE: Self = Self(9025);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_DESCRIPTOR_COUNT: Self = Self(9026);
    pub const VKD3D_SHADER_ERROR_VSIR_INVALID_FLAGS: Self = Self(9027);
    pub const VKD3D_SHADER_ERROR_VSIR_MULTIPLE_SRC_OPERAND_OWNERS: Self = Self(9028);
    pub const VKD3D_SHADER_WARNING_VSIR_DYNAMIC_DESCRIPTOR_ARRAY: Self = Self(9300);
    pub const VKD3D_SHADER_ERROR_MSL_INTERNAL: Self = Self(10000);
    pub const VKD3D_SHADER_ERROR_MSL_BINDING_NOT_FOUND: Self = Self(10001);
    pub const VKD3D_SHADER_ERROR_MSL_UNSUPPORTED: Self = Self(10002);
    pub const VKD3D_SHADER_ERROR_FX_NOT_IMPLEMENTED: Self = Self(11000);
    pub const VKD3D_SHADER_ERROR_FX_INVALID_VERSION: Self = Self(11001);
    pub const VKD3D_SHADER_ERROR_FX_INVALID_DATA: Self = Self(11002);
    pub const VKD3D_SHADER_ERROR_FX_INVALID_SIZE: Self = Self(11003);
    pub const VKD3D_SHADER_ERROR_FX_OUT_OF_MEMORY: Self = Self(11004);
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_string_buffer_cache {
    pub buffers: *mut *mut vkd3d_string_buffer,
    pub count: size_t,
    pub max_count: size_t,
    pub capacity: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_glsl_generator {
    pub program: *mut vsir_program,
    pub string_buffers: vkd3d_string_buffer_cache,
    pub buffer: *mut vkd3d_string_buffer,
    pub location: vkd3d_shader_location,
    pub message_context: *mut vkd3d_shader_message_context,
    pub indent: ::core::ffi::c_uint,
    pub prefix: *const ::core::ffi::c_char,
    pub failed: bool,
    pub limits: shader_limits,
    pub interstage_input: bool,
    pub interstage_output: bool,
    pub interface_info: *const vkd3d_shader_interface_info,
    pub offset_info: *const vkd3d_shader_descriptor_offset_info,
    pub combined_sampler_info: *const vkd3d_shader_scan_combined_resource_sampler_info,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct shader_limits {
    pub input_count: ::core::ffi::c_uint,
    pub output_count: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct glsl_dst {
    pub vsir: *const vsir_dst_operand,
    pub register_name: *mut vkd3d_string_buffer,
    pub mask: *mut vkd3d_string_buffer,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct glsl_src {
    pub str: *mut vkd3d_string_buffer,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct glsl_resource_type_info {
    pub coord_size: size_t,
    pub array: bool,
    pub shadow: bool,
    pub type_suffix: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_struct {
    pub r#type: vkd3d_shader_structure_type,
    pub next: *const ::core::ffi::c_void,
}
pub const VKD3D_DEBUG_ENV_NAME: [::core::ffi::c_char; 19] = unsafe {
    ::core::mem::transmute::<
        [u8; 19],
        [::core::ffi::c_char; 19],
    >(*b"VKD3D_SHADER_DEBUG\0")
};
pub const SIZE_MAX: ::core::ffi::c_ulong = 18446744073709551615 as ::core::ffi::c_ulong;
pub const r#true: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const r#false: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
#[inline]
unsafe extern "C" fn align(mut addr: uint64_t, mut alignment: size_t) -> uint64_t {
    return addr.wrapping_add((alignment as uint64_t).wrapping_sub(1 as uint64_t))
        & !(alignment as uint64_t).wrapping_sub(1 as uint64_t);
}
static mut vkd3d_debug_channel_default: *mut vkd3d_debug_channel = &raw const vkd3d_debug_channel__vkd3d
    as *mut vkd3d_debug_channel;
static mut vkd3d_debug_channel__vkd3d: vkd3d_debug_channel = unsafe {
    vkd3d_debug_channel {
        flags: 0xff as uint8_t,
        name: ::core::mem::transmute::<
            [u8; 15],
            [::core::ffi::c_char; 15],
        >(*b"vkd3d\0\0\0\0\0\0\0\0\0\0"),
    }
};
#[inline]
unsafe extern "C" fn vkd3d_popcount(mut v: ::core::ffi::c_uint) -> ::core::ffi::c_uint {
    return v.count_ones() as i32 as ::core::ffi::c_uint;
}
#[inline]
unsafe extern "C" fn vkd3d_ctz(mut v: uint32_t) -> ::core::ffi::c_uint {
    return v.trailing_zeros() as i32 as ::core::ffi::c_uint;
}
#[inline]
unsafe extern "C" fn vkd3d_bound_range(
    mut start: size_t,
    mut count: size_t,
    mut limit: size_t,
) -> bool {
    let mut sum: size_t = 0;
    let (c2rust_result, c2rust_overflowed) = start.overflowing_add(count);
    *&raw mut sum = c2rust_result;
    return !c2rust_overflowed && sum <= limit;
}
#[inline]
unsafe extern "C" fn bitmap_is_set(
    mut map: *const uint32_t,
    mut idx: ::core::ffi::c_uint,
) -> bool {
    return *map.offset((idx >> 5 as ::core::ffi::c_int) as isize)
        & (1 as uint32_t) << (idx & 0x1f as ::core::ffi::c_uint) != 0;
}
pub const VKD3D_SHADER_DUMMY_SAMPLER_INDEX: ::core::ffi::c_uint = !(0
    as ::core::ffi::c_uint);
pub const VKD3D_SHADER_SWIZZLE_MASK: ::core::ffi::c_uint = 0xff as ::core::ffi::c_uint;
pub const VKD3D_VEC4_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn vsir_opcode_is_imm_atomic(mut op: vkd3d_shader_opcode) -> bool {
    return vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_ALLOC.0 <= op.0
        && op.0 <= vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_XOR.0;
}
pub const VKD3DSP_WRITEMASK_0: ::core::ffi::c_uint = 0x1 as ::core::ffi::c_uint;
pub const VKD3DSP_WRITEMASK_1: ::core::ffi::c_uint = 0x2 as ::core::ffi::c_uint;
pub const VKD3DSP_WRITEMASK_2: ::core::ffi::c_uint = 0x4 as ::core::ffi::c_uint;
pub const VKD3DSP_WRITEMASK_3: ::core::ffi::c_uint = 0x8 as ::core::ffi::c_uint;
pub const VKD3DSP_WRITEMASK_ALL: ::core::ffi::c_uint = 0xf as ::core::ffi::c_uint;
pub const VKD3DSI_PRECISE_X: ::core::ffi::c_int = 0x100 as ::core::ffi::c_int;
pub const VKD3DSI_PRECISE_Y: ::core::ffi::c_int = 0x200 as ::core::ffi::c_int;
pub const VKD3DSI_PRECISE_Z: ::core::ffi::c_int = 0x400 as ::core::ffi::c_int;
pub const VKD3DSI_PRECISE_W: ::core::ffi::c_int = 0x800 as ::core::ffi::c_int;
pub const VKD3DSI_PRECISE_XYZW: ::core::ffi::c_int = VKD3DSI_PRECISE_X
    | VKD3DSI_PRECISE_Y | VKD3DSI_PRECISE_Z | VKD3DSI_PRECISE_W;
pub const SIGNATURE_TARGET_LOCATION_UNUSED: ::core::ffi::c_uint = !(0
    as ::core::ffi::c_uint);
#[inline]
unsafe extern "C" fn vsir_sysval_semantic_is_tess_factor(
    mut sysval_semantic: vkd3d_shader_sysval_semantic,
) -> bool {
    return sysval_semantic.0
        >= vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_TESS_FACTOR_QUADEDGE.0
        && sysval_semantic.0
            <= vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_TESS_FACTOR_LINEDEN.0;
}
#[inline]
unsafe extern "C" fn vsir_sysval_semantic_is_clip_cull(
    mut sysval_semantic: vkd3d_shader_sysval_semantic,
) -> bool {
    return sysval_semantic.0
        == vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_CLIP_DISTANCE.0
        || sysval_semantic.0
            == vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_CULL_DISTANCE.0;
}
#[inline]
unsafe extern "C" fn vsir_signature_element_is_array(
    mut element: *const vsir_signature_element,
    mut flags: *const vsir_normalisation_flags,
) -> bool {
    let mut semantic: vkd3d_shader_sysval_semantic = (*element).sysval_semantic;
    if (*element).register_count > 1 as ::core::ffi::c_uint {
        return r#true != 0;
    }
    if vsir_sysval_semantic_is_tess_factor(semantic) {
        return r#true != 0;
    }
    if (*flags).normalised_clip_cull_arrays as ::core::ffi::c_int != 0
        && vsir_sysval_semantic_is_clip_cull(semantic) as ::core::ffi::c_int != 0
    {
        return r#true != 0;
    }
    return r#false != 0;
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
unsafe extern "C" fn vsir_write_mask_component_count(
    mut write_mask: uint32_t,
) -> ::core::ffi::c_uint {
    let mut count: ::core::ffi::c_uint = vkd3d_popcount(
        write_mask as ::core::ffi::c_uint & VKD3DSP_WRITEMASK_ALL,
    );
    if !(1 as ::core::ffi::c_uint <= count && count <= 4 as ::core::ffi::c_uint) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"vsir_write_mask_component_count\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"1 <= count && count <= VKD3D_VEC4_SIZE\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    return count;
}
#[inline]
unsafe extern "C" fn vkd3d_write_mask_from_component_count(
    mut component_count: ::core::ffi::c_uint,
) -> ::core::ffi::c_uint {
    if !(component_count <= 4 as ::core::ffi::c_uint) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"vkd3d_write_mask_from_component_count\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"component_count <= VKD3D_VEC4_SIZE\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    return (VKD3DSP_WRITEMASK_0 << component_count)
        .wrapping_sub(1 as ::core::ffi::c_uint);
}
#[inline]
unsafe extern "C" fn vsir_swizzle_get_component(
    mut swizzle: uint32_t,
    mut idx: ::core::ffi::c_uint,
) -> ::core::ffi::c_uint {
    return swizzle as ::core::ffi::c_uint >> (8 as ::core::ffi::c_uint).wrapping_mul(idx)
        & VKD3D_SHADER_SWIZZLE_MASK;
}
#[inline]
unsafe extern "C" fn vkd3d_find_struct_(
    mut chain: *const vkd3d_struct,
    mut r#type: vkd3d_shader_structure_type,
) -> *mut ::core::ffi::c_void {
    while !chain.is_null() {
        if (*chain).r#type.0 == r#type.0 {
            return chain as *mut ::core::ffi::c_void;
        }
        chain = (*chain).next as *const vkd3d_struct;
    }
    return NULL;
}
unsafe extern "C" fn vkd3d_glsl_compiler_error_(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut error: vkd3d_shader_error,
    mut function: *const ::core::ffi::c_char,
    mut fmt: *const ::core::ffi::c_char,
    c2rust_args: *const crate::c2rust_stable_varargs::Slot,
) {
    let mut args: crate::c2rust_stable_varargs::Cursor;
    args = crate::c2rust_stable_varargs::Cursor::start(c2rust_args);
    let args = args.as_arg();
    vkd3d_shader_verror(
        (*r#gen).message_context,
        &raw mut (*r#gen).location,
        error,
        function,
        fmt,
        args,
    );
    (*r#gen).failed = r#true != 0;
}
unsafe extern "C" fn shader_glsl_get_prefix(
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
        _ => return ::core::ptr::null::<::core::ffi::c_char>(),
    };
}
unsafe extern "C" fn shader_glsl_get_resource_type_info(
    mut t: vkd3d_shader_resource_type,
) -> *const glsl_resource_type_info {
    static mut info: [glsl_resource_type_info; 11] = [
        glsl_resource_type_info {
            coord_size: 0 as size_t,
            array: false,
            shadow: false,
            type_suffix: b"None\0".as_ptr() as *const ::core::ffi::c_char,
        },
        glsl_resource_type_info {
            coord_size: 1 as size_t,
            array: false,
            shadow: false,
            type_suffix: b"Buffer\0".as_ptr() as *const ::core::ffi::c_char,
        },
        glsl_resource_type_info {
            coord_size: 1 as size_t,
            array: false,
            shadow: true,
            type_suffix: b"1D\0".as_ptr() as *const ::core::ffi::c_char,
        },
        glsl_resource_type_info {
            coord_size: 2 as size_t,
            array: false,
            shadow: true,
            type_suffix: b"2D\0".as_ptr() as *const ::core::ffi::c_char,
        },
        glsl_resource_type_info {
            coord_size: 2 as size_t,
            array: false,
            shadow: false,
            type_suffix: b"2DMS\0".as_ptr() as *const ::core::ffi::c_char,
        },
        glsl_resource_type_info {
            coord_size: 3 as size_t,
            array: false,
            shadow: false,
            type_suffix: b"3D\0".as_ptr() as *const ::core::ffi::c_char,
        },
        glsl_resource_type_info {
            coord_size: 3 as size_t,
            array: false,
            shadow: true,
            type_suffix: b"Cube\0".as_ptr() as *const ::core::ffi::c_char,
        },
        glsl_resource_type_info {
            coord_size: 2 as size_t,
            array: true,
            shadow: true,
            type_suffix: b"1DArray\0".as_ptr() as *const ::core::ffi::c_char,
        },
        glsl_resource_type_info {
            coord_size: 3 as size_t,
            array: true,
            shadow: true,
            type_suffix: b"2DArray\0".as_ptr() as *const ::core::ffi::c_char,
        },
        glsl_resource_type_info {
            coord_size: 3 as size_t,
            array: true,
            shadow: false,
            type_suffix: b"2DMSArray\0".as_ptr() as *const ::core::ffi::c_char,
        },
        glsl_resource_type_info {
            coord_size: 4 as size_t,
            array: true,
            shadow: true,
            type_suffix: b"CubeArray\0".as_ptr() as *const ::core::ffi::c_char,
        },
    ];
    if t.0 == 0
        || t.0 as usize
            >= ::core::mem::size_of::<[glsl_resource_type_info; 11]>()
                .wrapping_div(::core::mem::size_of::<glsl_resource_type_info>())
    {
        return ::core::ptr::null::<glsl_resource_type_info>();
    }
    return (&raw const info as *const glsl_resource_type_info).offset(t.0 as isize);
}
unsafe extern "C" fn shader_glsl_get_descriptor(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut r#type: vkd3d_shader_descriptor_type,
    mut idx: ::core::ffi::c_uint,
    mut space: ::core::ffi::c_uint,
) -> *const vsir_descriptor {
    let mut info: *const vsir_descriptor_info = &raw mut (*(*r#gen).program).descriptors;
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while (i as size_t) < (*info).count {
        let mut d: *const vsir_descriptor = (*info).descriptors.offset(i as isize);
        if (*d).r#type.0 == r#type.0 && (*d).register_space == space
            && (*d).register_index == idx
        {
            return d;
        }
        i = i.wrapping_add(1);
    }
    return ::core::ptr::null::<vsir_descriptor>();
}
unsafe extern "C" fn shader_glsl_print_indent(
    mut buffer: *mut vkd3d_string_buffer,
    mut indent: ::core::ffi::c_uint,
) {
    vkd3d_string_buffer_printf(
        buffer,
        b"%*s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: ((4 as ::core::ffi::c_uint).wrapping_mul(indent)) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (b"\0".as_ptr() as *const ::core::ffi::c_char)
                    as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn shader_glsl_print_combined_sampler_name(
    mut buffer: *mut vkd3d_string_buffer,
    mut r#gen: *mut vkd3d_glsl_generator,
    mut resource_index: ::core::ffi::c_uint,
    mut resource_space: ::core::ffi::c_uint,
    mut sampler_index: ::core::ffi::c_uint,
    mut sampler_space: ::core::ffi::c_uint,
) {
    vkd3d_string_buffer_printf(
        buffer,
        b"%s_t_%u\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*r#gen).prefix) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: (resource_index) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    if resource_space != 0 {
        vkd3d_string_buffer_printf(
            buffer,
            b"_%u\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (resource_space) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    }
    if sampler_index != VKD3D_SHADER_DUMMY_SAMPLER_INDEX {
        vkd3d_string_buffer_printf(
            buffer,
            b"_s_%u\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (sampler_index) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        if sampler_space != 0 {
            vkd3d_string_buffer_printf(
                buffer,
                b"_%u\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (sampler_space) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
    }
}
unsafe extern "C" fn shader_glsl_print_image_name(
    mut buffer: *mut vkd3d_string_buffer,
    mut r#gen: *mut vkd3d_glsl_generator,
    mut idx: ::core::ffi::c_uint,
    mut space: ::core::ffi::c_uint,
) {
    vkd3d_string_buffer_printf(
        buffer,
        b"%s_image_%u\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*r#gen).prefix) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: (idx) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    if space != 0 {
        vkd3d_string_buffer_printf(
            buffer,
            b"_%u\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (space) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    }
}
unsafe extern "C" fn shader_glsl_print_tgsm_name(
    mut buffer: *mut vkd3d_string_buffer,
    mut r#gen: *mut vkd3d_glsl_generator,
    mut idx: ::core::ffi::c_uint,
) {
    vkd3d_string_buffer_printf(
        buffer,
        b"%s_tgsm_%u\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*r#gen).prefix) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: (idx) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn shader_glsl_print_operand_name(
    mut buffer: *mut vkd3d_string_buffer,
    mut r#gen: *mut vkd3d_glsl_generator,
    mut reg: *const vsir_operand,
) {
    let mut element_idx: ::core::ffi::c_uint = 0;
    let mut is_array: bool = false;
    match (*reg).r#type {
        vsir_register_type::VSIR_REGISTER_TEMP => {
            vkd3d_string_buffer_printf(
                buffer,
                b"r[%u]\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*reg).idx[0usize].offset) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
        vsir_register_type::VSIR_REGISTER_INPUT => {
            element_idx = (*reg)
                .idx[(*reg).idx_count.wrapping_sub(1 as ::core::ffi::c_uint) as usize]
                .offset;
            is_array = vsir_signature_element_is_array(
                (*(*r#gen).program)
                    .input_signature
                    .elements
                    .offset(element_idx as isize),
                &raw mut (*(*r#gen).program).normalisation_flags,
            );
            if (*reg).idx_count
                != (1 as ::core::ffi::c_int + is_array as ::core::ffi::c_int)
                    as ::core::ffi::c_uint
            {
                vkd3d_glsl_compiler_error_(
                    r#gen,
                    vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                    b"shader_glsl_print_operand_name\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Internal compiler error: Unhandled input register index count %u.\0"
                        .as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*reg).idx_count) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
                vkd3d_string_buffer_printf(
                    buffer,
                    b"<unhandled register \"%s\" (%#x)>\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (vsir_register_type_get_name(
                                (*reg).r#type,
                                b"<unknown>\0".as_ptr() as *const ::core::ffi::c_char,
                            )) as *const ::core::ffi::c_void,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*reg).r#type.0) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
            } else {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"%s_in_%u\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: ((*r#gen).prefix) as *const ::core::ffi::c_void,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            integer: (element_idx) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
                if is_array {
                    shader_glsl_print_subscript(
                        buffer,
                        r#gen,
                        (*reg).idx[0usize].rel_addr,
                        (*reg).idx[0usize].offset,
                    );
                } else {
                    shader_glsl_print_subscript(
                        buffer,
                        r#gen,
                        ::core::ptr::null::<vsir_src_operand>(),
                        0 as ::core::ffi::c_uint,
                    );
                }
            }
        }
        vsir_register_type::VSIR_REGISTER_OUTPUT => {
            if (*reg).idx_count != 1 as ::core::ffi::c_uint {
                vkd3d_glsl_compiler_error_(
                    r#gen,
                    vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                    b"shader_glsl_print_operand_name\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Internal compiler error: Unhandled output register index count %u.\0"
                        .as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*reg).idx_count) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
                vkd3d_string_buffer_printf(
                    buffer,
                    b"<unhandled register \"%s\" (%#x)>\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (vsir_register_type_get_name(
                                (*reg).r#type,
                                b"<unknown>\0".as_ptr() as *const ::core::ffi::c_char,
                            )) as *const ::core::ffi::c_void,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*reg).r#type.0) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
            } else if !(*reg).idx[0usize].rel_addr.is_null() {
                vkd3d_glsl_compiler_error_(
                    r#gen,
                    vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                    b"shader_glsl_print_operand_name\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Internal compiler error: Unhandled output register indirect addressing.\0"
                        .as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
                vkd3d_string_buffer_printf(
                    buffer,
                    b"<unhandled register \"%s\" (%#x)>\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (vsir_register_type_get_name(
                                (*reg).r#type,
                                b"<unknown>\0".as_ptr() as *const ::core::ffi::c_char,
                            )) as *const ::core::ffi::c_void,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*reg).r#type.0) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
            } else {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"%s_out[%u]\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: ((*r#gen).prefix) as *const ::core::ffi::c_void,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*reg).idx[0usize].offset) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
            }
        }
        vsir_register_type::VSIR_REGISTER_DEPTHOUT => {
            if (*(*r#gen).program).shader_version.r#type.0
                != vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL.0
            {
                vkd3d_glsl_compiler_error_(
                    r#gen,
                    vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                    b"shader_glsl_print_operand_name\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Internal compiler error: Unhandled depth output in shader type #%x.\0"
                        .as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*(*r#gen).program).shader_version.r#type.0) as u32
                                as u64,
                        },
                    ]
                        .as_ptr(),
                );
            }
            vkd3d_string_buffer_printf(
                buffer,
                b"gl_FragDepth\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        vsir_register_type::VSIR_REGISTER_IMMCONST => {
            match (*reg).dimension {
                vsir_dimension::VSIR_DIMENSION_SCALAR => {
                    vkd3d_string_buffer_printf(
                        buffer,
                        b"%#xu\0".as_ptr() as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                integer: ((*reg).u.immconst_u32[0usize]) as u32 as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                }
                vsir_dimension::VSIR_DIMENSION_VEC4 => {
                    vkd3d_string_buffer_printf(
                        buffer,
                        b"uvec4(%#xu, %#xu, %#xu, %#xu)\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                integer: ((*reg).u.immconst_u32[0usize]) as u32 as u64,
                            },
                            crate::c2rust_stable_varargs::Slot {
                                integer: ((*reg).u.immconst_u32[1usize]) as u32 as u64,
                            },
                            crate::c2rust_stable_varargs::Slot {
                                integer: ((*reg).u.immconst_u32[2usize]) as u32 as u64,
                            },
                            crate::c2rust_stable_varargs::Slot {
                                integer: ((*reg).u.immconst_u32[3usize]) as u32 as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                }
                _ => {
                    vkd3d_string_buffer_printf(
                        buffer,
                        b"<unhandled_dimension \"%s\" (%#x)>\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                pointer: (vsir_dimension_get_name(
                                    (*reg).dimension,
                                    b"<unknown>\0".as_ptr() as *const ::core::ffi::c_char,
                                )) as *const ::core::ffi::c_void,
                            },
                            crate::c2rust_stable_varargs::Slot {
                                integer: ((*reg).dimension.0) as u32 as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                    vkd3d_glsl_compiler_error_(
                        r#gen,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                        b"shader_glsl_print_operand_name\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Internal compiler error: Unhandled dimension \"%s\" (%#x).\0"
                            .as_ptr() as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                pointer: (vsir_dimension_get_name(
                                    (*reg).dimension,
                                    b"<unknown>\0".as_ptr() as *const ::core::ffi::c_char,
                                )) as *const ::core::ffi::c_void,
                            },
                            crate::c2rust_stable_varargs::Slot {
                                integer: ((*reg).dimension.0) as u32 as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                }
            }
        }
        vsir_register_type::VSIR_REGISTER_CONSTBUFFER => {
            if (*reg).idx_count != 3 as ::core::ffi::c_uint {
                vkd3d_glsl_compiler_error_(
                    r#gen,
                    vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                    b"shader_glsl_print_operand_name\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Internal compiler error: Unhandled constant buffer register index count %u.\0"
                        .as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*reg).idx_count) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
                vkd3d_string_buffer_printf(
                    buffer,
                    b"<unhandled register \"%s\" (%#x)>\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (vsir_register_type_get_name(
                                (*reg).r#type,
                                b"<unknown>\0".as_ptr() as *const ::core::ffi::c_char,
                            )) as *const ::core::ffi::c_void,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*reg).r#type.0) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
            } else if !(*reg).idx[0usize].rel_addr.is_null() {
                vkd3d_glsl_compiler_error_(
                    r#gen,
                    vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                    b"shader_glsl_print_operand_name\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Internal compiler error: Unhandled constant buffer register indirect addressing.\0"
                        .as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
                vkd3d_string_buffer_printf(
                    buffer,
                    b"<unhandled register \"%s\" (%#x)>\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (vsir_register_type_get_name(
                                (*reg).r#type,
                                b"<unknown>\0".as_ptr() as *const ::core::ffi::c_char,
                            )) as *const ::core::ffi::c_void,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*reg).r#type.0) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
            } else {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"%s_cb_%u\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: ((*r#gen).prefix) as *const ::core::ffi::c_void,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*reg).idx[0usize].offset) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
                shader_glsl_print_subscript(
                    buffer,
                    r#gen,
                    (*reg).idx[2usize].rel_addr,
                    (*reg).idx[2usize].offset,
                );
            }
        }
        vsir_register_type::VSIR_REGISTER_THREADID => {
            vkd3d_string_buffer_printf(
                buffer,
                b"uvec4(gl_GlobalInvocationID, 0)\0".as_ptr()
                    as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        vsir_register_type::VSIR_REGISTER_THREADGROUPID => {
            vkd3d_string_buffer_printf(
                buffer,
                b"uvec4(gl_WorkGroupID, 0)\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        vsir_register_type::VSIR_REGISTER_LOCALTHREADID => {
            vkd3d_string_buffer_printf(
                buffer,
                b"uvec4(gl_LocalInvocationID, 0)\0".as_ptr()
                    as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        vsir_register_type::VSIR_REGISTER_LOCALTHREADINDEX => {
            vkd3d_string_buffer_printf(
                buffer,
                b"uvec4(gl_LocalInvocationIndex, 0, 0, 0)\0".as_ptr()
                    as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        vsir_register_type::VSIR_REGISTER_IDXTEMP => {
            vkd3d_string_buffer_printf(
                buffer,
                b"x%u\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*reg).idx[0usize].offset) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            shader_glsl_print_subscript(
                buffer,
                r#gen,
                (*reg).idx[1usize].rel_addr,
                (*reg).idx[1usize].offset,
            );
        }
        vsir_register_type::VSIR_REGISTER_SAMPLEMASK => {
            if (*(*r#gen).program).shader_version.r#type.0
                != vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL.0
            {
                vkd3d_glsl_compiler_error_(
                    r#gen,
                    vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                    b"shader_glsl_print_operand_name\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Internal compiler error: Unhandled sample coverage mask in shader type #%x.\0"
                        .as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*(*r#gen).program).shader_version.r#type.0) as u32
                                as u64,
                        },
                    ]
                        .as_ptr(),
                );
            }
            vkd3d_string_buffer_printf(
                buffer,
                b"o_mask\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        _ => {
            vkd3d_glsl_compiler_error_(
                r#gen,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                b"shader_glsl_print_operand_name\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Internal compiler error: Unhandled register type \"%s\" (%#x).\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (vsir_register_type_get_name(
                            (*reg).r#type,
                            b"<unknown>\0".as_ptr() as *const ::core::ffi::c_char,
                        )) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*reg).r#type.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            vkd3d_string_buffer_printf(
                buffer,
                b"<unhandled register \"%s\" (%#x)>\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (vsir_register_type_get_name(
                            (*reg).r#type,
                            b"<unknown>\0".as_ptr() as *const ::core::ffi::c_char,
                        )) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*reg).r#type.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
    };
}
unsafe extern "C" fn shader_glsl_print_swizzle(
    mut buffer: *mut vkd3d_string_buffer,
    mut swizzle: uint32_t,
    mut mask: uint32_t,
) {
    let swizzle_chars: [::core::ffi::c_char; 5] = ::core::mem::transmute::<
        [u8; 5],
        [::core::ffi::c_char; 5],
    >(*b"xyzw\0");
    let mut i: ::core::ffi::c_uint = 0;
    vkd3d_string_buffer_printf(
        buffer,
        b".\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    i = 0 as ::core::ffi::c_uint;
    while i < VKD3D_VEC4_SIZE as ::core::ffi::c_uint {
        if mask & (VKD3DSP_WRITEMASK_0 as uint32_t) << i != 0 {
            vkd3d_string_buffer_printf(
                buffer,
                b"%c\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (swizzle_chars[vsir_swizzle_get_component(swizzle, i)
                            as usize] as ::core::ffi::c_int) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn shader_glsl_print_write_mask(
    mut buffer: *mut vkd3d_string_buffer,
    mut write_mask: uint32_t,
) {
    vkd3d_string_buffer_printf(
        buffer,
        b".\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    if write_mask & VKD3DSP_WRITEMASK_0 as uint32_t != 0 {
        vkd3d_string_buffer_printf(
            buffer,
            b"x\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    if write_mask & VKD3DSP_WRITEMASK_1 as uint32_t != 0 {
        vkd3d_string_buffer_printf(
            buffer,
            b"y\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    if write_mask & VKD3DSP_WRITEMASK_2 as uint32_t != 0 {
        vkd3d_string_buffer_printf(
            buffer,
            b"z\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    if write_mask & VKD3DSP_WRITEMASK_3 as uint32_t != 0 {
        vkd3d_string_buffer_printf(
            buffer,
            b"w\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
}
unsafe extern "C" fn glsl_src_cleanup(
    mut src: *mut glsl_src,
    mut cache: *mut vkd3d_string_buffer_cache,
) {
    vkd3d_string_buffer_release(cache, (*src).str);
}
unsafe extern "C" fn shader_glsl_print_bitcast(
    mut dst: *mut vkd3d_string_buffer,
    mut r#gen: *mut vkd3d_glsl_generator,
    mut src: *const ::core::ffi::c_char,
    mut dst_data_type: vsir_data_type,
    mut src_data_type: vsir_data_type,
    mut size: ::core::ffi::c_uint,
) {
    if dst_data_type.0 == vsir_data_type::VSIR_DATA_UNORM.0
        || dst_data_type.0 == vsir_data_type::VSIR_DATA_SNORM.0
    {
        dst_data_type = vsir_data_type::VSIR_DATA_F32;
    }
    if src_data_type.0 == vsir_data_type::VSIR_DATA_UNORM.0
        || src_data_type.0 == vsir_data_type::VSIR_DATA_SNORM.0
    {
        src_data_type = vsir_data_type::VSIR_DATA_F32;
    }
    if dst_data_type.0 == src_data_type.0 {
        vkd3d_string_buffer_printf(
            dst,
            b"%s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (src) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        return;
    }
    if src_data_type.0 == vsir_data_type::VSIR_DATA_F32.0 {
        match dst_data_type {
            vsir_data_type::VSIR_DATA_I32 => {
                vkd3d_string_buffer_printf(
                    dst,
                    b"floatBitsToInt(%s)\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (src) as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                return;
            }
            vsir_data_type::VSIR_DATA_U32 => {
                vkd3d_string_buffer_printf(
                    dst,
                    b"floatBitsToUint(%s)\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (src) as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                return;
            }
            _ => {}
        }
    }
    if src_data_type.0 == vsir_data_type::VSIR_DATA_U32.0 {
        match dst_data_type {
            vsir_data_type::VSIR_DATA_F32 => {
                vkd3d_string_buffer_printf(
                    dst,
                    b"uintBitsToFloat(%s)\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (src) as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                return;
            }
            vsir_data_type::VSIR_DATA_I32 => {
                if size == 1 as ::core::ffi::c_uint {
                    vkd3d_string_buffer_printf(
                        dst,
                        b"int(%s)\0".as_ptr() as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                pointer: (src) as *const ::core::ffi::c_void,
                            },
                        ]
                            .as_ptr(),
                    );
                } else {
                    vkd3d_string_buffer_printf(
                        dst,
                        b"ivec%u(%s)\0".as_ptr() as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                integer: (size) as u32 as u64,
                            },
                            crate::c2rust_stable_varargs::Slot {
                                pointer: (src) as *const ::core::ffi::c_void,
                            },
                        ]
                            .as_ptr(),
                    );
                }
                return;
            }
            _ => {}
        }
    }
    vkd3d_glsl_compiler_error_(
        r#gen,
        vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
        b"shader_glsl_print_bitcast\0".as_ptr() as *const ::core::ffi::c_char,
        b"Internal compiler error: Unhandled bitcast from \"%s\" (%#x) to \"%s\" (%#x).\0"
            .as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (vsir_data_type_get_name(
                    src_data_type,
                    b"<unknown>\0".as_ptr() as *const ::core::ffi::c_char,
                )) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: (src_data_type.0) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (vsir_data_type_get_name(
                    dst_data_type,
                    b"<unknown>\0".as_ptr() as *const ::core::ffi::c_char,
                )) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: (dst_data_type.0) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    vkd3d_string_buffer_printf(
        dst,
        b"%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (src) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn shader_glsl_print_src(
    mut buffer: *mut vkd3d_string_buffer,
    mut r#gen: *mut vkd3d_glsl_generator,
    mut vsir_src: *const vsir_src_operand,
    mut mask: uint32_t,
    mut data_type: vsir_data_type,
) {
    let mut reg: *const vsir_operand = &raw const (*crate::required(vsir_src)).reg;
    let mut register_name: *mut vkd3d_string_buffer = ::core::ptr::null_mut::<
        vkd3d_string_buffer,
    >();
    let mut src_data_type: vsir_data_type = vsir_data_type::VSIR_DATA_BOOL;
    let mut size: ::core::ffi::c_uint = 0;
    let mut scalar: bool = false;
    register_name = vkd3d_string_buffer_get(&raw mut (*r#gen).string_buffers);
    if (*reg).non_uniform {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
            b"shader_glsl_print_src\0".as_ptr() as *const ::core::ffi::c_char,
            b"Internal compiler error: Unhandled 'non-uniform' modifier.\0".as_ptr()
                as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    match (*reg).r#type {
        vsir_register_type::VSIR_REGISTER_IMMCONST
        | vsir_register_type::VSIR_REGISTER_THREADID
        | vsir_register_type::VSIR_REGISTER_THREADGROUPID
        | vsir_register_type::VSIR_REGISTER_LOCALTHREADID
        | vsir_register_type::VSIR_REGISTER_LOCALTHREADINDEX => {
            src_data_type = vsir_data_type::VSIR_DATA_U32;
        }
        _ => {
            src_data_type = vsir_data_type::VSIR_DATA_F32;
        }
    }
    scalar = (*reg).dimension.0 == vsir_dimension::VSIR_DIMENSION_SCALAR.0
        && vsir_write_mask_component_count(mask) == 1 as ::core::ffi::c_uint;
    shader_glsl_print_operand_name(register_name, r#gen, reg);
    size = (if scalar as ::core::ffi::c_int != 0 {
        1 as ::core::ffi::c_int
    } else {
        4 as ::core::ffi::c_int
    }) as ::core::ffi::c_uint;
    shader_glsl_print_bitcast(
        buffer,
        r#gen,
        (*register_name).buffer,
        data_type,
        src_data_type,
        size,
    );
    if !scalar {
        shader_glsl_print_swizzle(buffer, (*crate::required(vsir_src)).swizzle, mask);
    }
    vkd3d_string_buffer_release(&raw mut (*r#gen).string_buffers, register_name);
}
unsafe extern "C" fn glsl_src_init(
    mut glsl_src: *mut glsl_src,
    mut r#gen: *mut vkd3d_glsl_generator,
    mut vsir_src: *const vsir_src_operand,
    mut mask: uint32_t,
) {
    (*glsl_src).str = vkd3d_string_buffer_get(&raw mut (*r#gen).string_buffers);
    shader_glsl_print_src(
        (*glsl_src).str,
        r#gen,
        vsir_src,
        mask,
        (*crate::required(vsir_src)).reg.data_type,
    );
}
unsafe extern "C" fn glsl_dst_cleanup(
    mut dst: *mut glsl_dst,
    mut cache: *mut vkd3d_string_buffer_cache,
) {
    vkd3d_string_buffer_release(cache, (*dst).mask);
    vkd3d_string_buffer_release(cache, (*dst).register_name);
}
unsafe extern "C" fn glsl_dst_init(
    mut glsl_dst: *mut glsl_dst,
    mut r#gen: *mut vkd3d_glsl_generator,
    mut ins: *const vkd3d_shader_instruction,
    mut vsir_dst: *const vsir_dst_operand,
) -> uint32_t {
    let mut write_mask: uint32_t = (*vsir_dst).write_mask;
    if (*ins).flags & VKD3DSI_PRECISE_XYZW as uint32_t != 0 {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
            b"glsl_dst_init\0".as_ptr() as *const ::core::ffi::c_char,
            b"Internal compiler error: Unhandled 'precise' modifier.\0".as_ptr()
                as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    if (*vsir_dst).reg.non_uniform {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
            b"glsl_dst_init\0".as_ptr() as *const ::core::ffi::c_char,
            b"Internal compiler error: Unhandled 'non-uniform' modifier.\0".as_ptr()
                as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    (*glsl_dst).vsir = vsir_dst;
    (*glsl_dst).register_name = vkd3d_string_buffer_get(
        &raw mut (*r#gen).string_buffers,
    );
    (*glsl_dst).mask = vkd3d_string_buffer_get(&raw mut (*r#gen).string_buffers);
    shader_glsl_print_operand_name(
        (*glsl_dst).register_name,
        r#gen,
        &raw const (*vsir_dst).reg,
    );
    shader_glsl_print_write_mask((*glsl_dst).mask, write_mask);
    return write_mask;
}
unsafe extern "C" fn shader_glsl_print_subscript(
    mut buffer: *mut vkd3d_string_buffer,
    mut r#gen: *mut vkd3d_glsl_generator,
    mut rel_addr: *const vsir_src_operand,
    mut offset: ::core::ffi::c_uint,
) {
    let mut r: glsl_src = glsl_src {
        str: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
    };
    if rel_addr.is_null() {
        vkd3d_string_buffer_printf(
            buffer,
            b"[%u]\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (offset) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return;
    }
    glsl_src_init(&raw mut r, r#gen, rel_addr, VKD3DSP_WRITEMASK_0 as uint32_t);
    vkd3d_string_buffer_printf(
        buffer,
        b"[%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*crate::required(r.str)).buffer) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    if offset != 0 {
        vkd3d_string_buffer_printf(
            buffer,
            b" + %u\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (offset) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    }
    vkd3d_string_buffer_printf(
        buffer,
        b"]\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    glsl_src_cleanup(&raw mut r, &raw mut (*r#gen).string_buffers);
}
unsafe extern "C" fn shader_glsl_print_raw_structured_address(
    mut buffer: *mut vkd3d_string_buffer,
    mut r#gen: *mut vkd3d_glsl_generator,
    mut stride: size_t,
    mut index: *const vsir_src_operand,
    mut index_mask: uint32_t,
    mut offset: *const vsir_src_operand,
    mut offset_mask: uint32_t,
) {
    let mut const_index: bool = r#false != 0;
    let mut const_offset: bool = r#false != 0;
    let mut v_index: ::core::ffi::c_int = 0;
    let mut v_offset: ::core::ffi::c_int = 0;
    let mut swizzle: ::core::ffi::c_uint = 0;
    if stride == 0 {
        const_index = r#true != 0;
        v_index = 0 as ::core::ffi::c_int;
    } else if (*crate::required(index)).reg.r#type.0 == vsir_register_type::VSIR_REGISTER_IMMCONST.0 {
        const_index = r#true != 0;
        swizzle = vsir_swizzle_get_component((*crate::required(index)).swizzle, vkd3d_ctz(index_mask));
        v_index = ((*crate::required(index)).reg.u.immconst_u32[swizzle as usize] as size_t)
            .wrapping_mul(stride) as ::core::ffi::c_int;
    }
    if (*offset).reg.r#type.0 == vsir_register_type::VSIR_REGISTER_IMMCONST.0 {
        const_offset = r#true != 0;
        swizzle = vsir_swizzle_get_component((*offset).swizzle, vkd3d_ctz(offset_mask));
        v_offset = (*offset)
            .reg
            .u
            .immconst_u32[swizzle as usize]
            .wrapping_div(4 as uint32_t) as ::core::ffi::c_int;
    }
    if const_index as ::core::ffi::c_int != 0 && const_offset as ::core::ffi::c_int != 0
    {
        vkd3d_string_buffer_printf(
            buffer,
            b"%d\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (v_index + v_offset) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return;
    }
    if !const_index {
        shader_glsl_print_src(
            buffer,
            r#gen,
            index,
            index_mask,
            vsir_data_type::VSIR_DATA_I32,
        );
        vkd3d_string_buffer_printf(
            buffer,
            b" * %zu\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (stride) as u64,
                },
            ]
                .as_ptr(),
        );
        if !const_offset || v_offset != 0 {
            vkd3d_string_buffer_printf(
                buffer,
                b" + \0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
    } else if v_index != 0 {
        vkd3d_string_buffer_printf(
            buffer,
            b"%d + \0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (v_index) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    }
    if !const_offset {
        shader_glsl_print_src(
            buffer,
            r#gen,
            offset,
            offset_mask,
            vsir_data_type::VSIR_DATA_I32,
        );
        vkd3d_string_buffer_printf(
            buffer,
            b" / 4\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    } else if v_offset != 0 {
        vkd3d_string_buffer_printf(
            buffer,
            b"%d\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (v_offset) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    }
}
unsafe extern "C" fn shader_glsl_vprint_assignment(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut dst: *mut glsl_dst,
    mut data_type: vsir_data_type,
    mut format: *const ::core::ffi::c_char,
    mut args: crate::c2rust_stable_varargs::Arg,
) {
    let mut buffer: *mut vkd3d_string_buffer = (*r#gen).buffer;
    let mut close: bool = r#true != 0;
    if (*(*dst).vsir).shift != 0 {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
            b"shader_glsl_vprint_assignment\0".as_ptr() as *const ::core::ffi::c_char,
            b"Internal compiler error: Unhandled destination shift %#x.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*(*dst).vsir).shift) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    }
    shader_glsl_print_indent(buffer, (*r#gen).indent);
    vkd3d_string_buffer_printf(
        buffer,
        b"%s%s = \0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*(*dst).register_name).buffer) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*(*dst).mask).buffer) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    's_52: {
        match data_type {
            vsir_data_type::VSIR_DATA_F32
            | vsir_data_type::VSIR_DATA_SNORM
            | vsir_data_type::VSIR_DATA_UNORM => {}
            vsir_data_type::VSIR_DATA_I32 => {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"intBitsToFloat(\0".as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
                break 's_52;
            }
            vsir_data_type::VSIR_DATA_U32 => {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"uintBitsToFloat(\0".as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
                break 's_52;
            }
            _ => {
                vkd3d_glsl_compiler_error_(
                    r#gen,
                    vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                    b"shader_glsl_vprint_assignment\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Internal compiler error: Unhandled destination register data type \"%s\" (%#x).\0"
                        .as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (vsir_data_type_get_name(
                                data_type,
                                b"<unknown>\0".as_ptr() as *const ::core::ffi::c_char,
                            )) as *const ::core::ffi::c_void,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            integer: (data_type.0) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
            }
        }
        close = r#false != 0;
    }
    vkd3d_string_buffer_vprintf(buffer, format, args);
    if close {
        vkd3d_string_buffer_printf(
            buffer,
            b")\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    vkd3d_string_buffer_printf(
        buffer,
        b";\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
}
unsafe extern "C" fn shader_glsl_print_assignment(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut dst: *mut glsl_dst,
    mut format: *const ::core::ffi::c_char,
    c2rust_args: *const crate::c2rust_stable_varargs::Slot,
) {
    let mut args: crate::c2rust_stable_varargs::Cursor;
    args = crate::c2rust_stable_varargs::Cursor::start(c2rust_args);
    let args = args.as_arg();
    shader_glsl_vprint_assignment(
        r#gen,
        dst,
        (*(*dst).vsir).reg.data_type,
        format,
        args,
    );
}
unsafe extern "C" fn shader_glsl_print_assignment_ext(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut dst: *mut glsl_dst,
    mut data_type: vsir_data_type,
    mut format: *const ::core::ffi::c_char,
    c2rust_args: *const crate::c2rust_stable_varargs::Slot,
) {
    let mut args: crate::c2rust_stable_varargs::Cursor;
    args = crate::c2rust_stable_varargs::Cursor::start(c2rust_args);
    let args = args.as_arg();
    shader_glsl_vprint_assignment(r#gen, dst, data_type, format, args);
}
unsafe extern "C" fn shader_glsl_unhandled(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut ins: *const vkd3d_shader_instruction,
) {
    let mut name: *const ::core::ffi::c_char = vsir_opcode_get_name(
        (*ins).opcode,
        b"<unknown>\0".as_ptr() as *const ::core::ffi::c_char,
    );
    shader_glsl_print_indent((*r#gen).buffer, (*r#gen).indent);
    vkd3d_string_buffer_printf(
        (*r#gen).buffer,
        b"/* <unhandled instruction \"%s\" (%#x)> */\n\0".as_ptr()
            as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (name) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: ((*ins).opcode.0) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    vkd3d_glsl_compiler_error_(
        r#gen,
        vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
        b"shader_glsl_unhandled\0".as_ptr() as *const ::core::ffi::c_char,
        b"Internal compiler error: Unhandled instruction \"%s\" (%#x).\0".as_ptr()
            as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (name) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: ((*ins).opcode.0) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn shader_glsl_atomic(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut ins: *const vkd3d_shader_instruction,
    mut tgsm_op: *const ::core::ffi::c_char,
    mut image_op: *const ::core::ffi::c_char,
) {
    let mut descriptor_id: ::core::ffi::c_uint = 0;
    let mut resource_idx: ::core::ffi::c_uint = 0;
    let mut resource_space: ::core::ffi::c_uint = 0;
    let mut stride: ::core::ffi::c_uint = 0;
    let mut is_imm: bool = vsir_opcode_is_imm_atomic((*ins).opcode);
    let mut buffer: *mut vkd3d_string_buffer = (*r#gen).buffer;
    let mut resource_dst: *const vsir_dst_operand = ::core::ptr::null::<
        vsir_dst_operand,
    >();
    let mut d: *const vsir_descriptor = ::core::ptr::null::<vsir_descriptor>();
    let mut data_type: vsir_data_type = vsir_data_type::VSIR_DATA_BOOL;
    let mut r#type: vsir_register_type = vsir_register_type::VSIR_REGISTER_TEMP;
    let mut is_tgsm: bool = r#false != 0;
    let mut t: *mut vsir_tgsm = ::core::ptr::null_mut::<vsir_tgsm>();
    let mut dst: glsl_dst = glsl_dst {
        vsir: ::core::ptr::null::<vsir_dst_operand>(),
        register_name: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
        mask: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
    };
    let mut op: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    resource_dst = (*ins).dst.offset(is_imm as isize);
    if !(*resource_dst).reg.idx[0usize].rel_addr.is_null()
        || !(*resource_dst).reg.idx[1usize].rel_addr.is_null()
    {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_UNSUPPORTED,
            b"shader_glsl_atomic\0".as_ptr() as *const ::core::ffi::c_char,
            b"Descriptor indexing is not supported.\0".as_ptr()
                as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    descriptor_id = (*resource_dst).reg.idx[0usize].offset;
    r#type = (*resource_dst).reg.r#type;
    if r#type.0 == vsir_register_type::VSIR_REGISTER_GROUPSHAREDMEM.0 {
        data_type = vsir_data_type::VSIR_DATA_U32;
        t = vsir_program_find_tgsm((*r#gen).program, descriptor_id);
        if !t.is_null() {
            stride = (*t).structure_stride.wrapping_div(4 as size_t)
                as ::core::ffi::c_uint;
        } else {
            vkd3d_glsl_compiler_error_(
                r#gen,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                b"shader_glsl_atomic\0".as_ptr() as *const ::core::ffi::c_char,
                b"Internal compiler error: Undeclared TGSM descriptor %u.\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (descriptor_id) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            stride = 0 as ::core::ffi::c_uint;
        }
        is_tgsm = r#true != 0;
        op = tgsm_op;
    } else {
        if r#type.0 != vsir_register_type::VSIR_REGISTER_UAV.0 {
            vkd3d_glsl_compiler_error_(
                r#gen,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                b"shader_glsl_atomic\0".as_ptr() as *const ::core::ffi::c_char,
                b"Internal compiler error: Unhandled register type \"%s\" (%#x).\n.\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (vsir_register_type_get_name(
                            r#type,
                            b"<unknown>\0".as_ptr() as *const ::core::ffi::c_char,
                        )) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (r#type.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            return;
        }
        resource_idx = (*resource_dst).reg.idx[1usize].offset;
        d = vkd3d_shader_find_descriptor(
            &raw mut (*(*r#gen).program).descriptors,
            vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_UAV,
            descriptor_id,
        );
        if !d.is_null() {
            resource_space = (*d).register_space;
            data_type = (*d).resource_data_type;
            stride = (*d).structure_stride.wrapping_div(4 as ::core::ffi::c_uint);
        } else {
            vkd3d_glsl_compiler_error_(
                r#gen,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                b"shader_glsl_atomic\0".as_ptr() as *const ::core::ffi::c_char,
                b"Internal compiler error: Undeclared descriptor %u.\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (descriptor_id) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            resource_space = 0 as ::core::ffi::c_uint;
            data_type = vsir_data_type::VSIR_DATA_F32;
            stride = 0 as ::core::ffi::c_uint;
        }
        op = image_op;
    }
    if is_imm {
        buffer = vkd3d_string_buffer_get(&raw mut (*r#gen).string_buffers);
    } else {
        shader_glsl_print_indent(buffer, (*r#gen).indent);
    }
    vkd3d_string_buffer_printf(
        buffer,
        b"%s(\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (op) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    if is_tgsm {
        shader_glsl_print_tgsm_name(buffer, r#gen, descriptor_id);
        vkd3d_string_buffer_printf(
            buffer,
            b"[\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    } else {
        shader_glsl_print_image_name(buffer, r#gen, resource_idx, resource_space);
        vkd3d_string_buffer_printf(
            buffer,
            b", \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    shader_glsl_print_raw_structured_address(
        buffer,
        r#gen,
        stride as size_t,
        (*ins).src.offset(0isize),
        VKD3DSP_WRITEMASK_0 as uint32_t,
        (*ins).src.offset(0isize),
        VKD3DSP_WRITEMASK_1 as uint32_t,
    );
    vkd3d_string_buffer_printf(
        buffer,
        b"%s, \0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (if is_tgsm as ::core::ffi::c_int != 0 {
                    b"]\0".as_ptr() as *const ::core::ffi::c_char
                } else {
                    b"\0".as_ptr() as *const ::core::ffi::c_char
                }) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    shader_glsl_print_src(
        buffer,
        r#gen,
        (*ins).src.offset(1isize),
        VKD3DSP_WRITEMASK_0 as uint32_t,
        data_type,
    );
    if (*ins).src_count >= 3 as size_t {
        vkd3d_string_buffer_printf(
            buffer,
            b", \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        shader_glsl_print_src(
            buffer,
            r#gen,
            (*ins).src.offset(2isize),
            VKD3DSP_WRITEMASK_0 as uint32_t,
            data_type,
        );
    }
    vkd3d_string_buffer_printf(
        buffer,
        b")\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    if is_imm {
        glsl_dst_init(&raw mut dst, r#gen, ins, (*ins).dst.offset(0isize));
        shader_glsl_print_assignment_ext(
            r#gen,
            &raw mut dst,
            data_type,
            b"%s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*buffer).buffer) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        glsl_dst_cleanup(&raw mut dst, &raw mut (*r#gen).string_buffers);
    } else {
        vkd3d_string_buffer_printf(
            buffer,
            b";\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    if buffer != (*r#gen).buffer {
        vkd3d_string_buffer_release(&raw mut (*r#gen).string_buffers, buffer);
    }
}
unsafe extern "C" fn shader_glsl_binop(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut ins: *const vkd3d_shader_instruction,
    mut op: *const ::core::ffi::c_char,
) {
    let mut src: [glsl_src; 2] = [glsl_src {
        str: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
    }; 2];
    let mut dst: glsl_dst = glsl_dst {
        vsir: ::core::ptr::null::<vsir_dst_operand>(),
        register_name: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
        mask: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
    };
    let mut mask: uint32_t = 0;
    mask = glsl_dst_init(&raw mut dst, r#gen, ins, (*ins).dst.offset(0isize));
    glsl_src_init(
        (&raw mut src as *mut glsl_src).offset(0isize),
        r#gen,
        (*ins).src.offset(0isize),
        mask,
    );
    glsl_src_init(
        (&raw mut src as *mut glsl_src).offset(1isize),
        r#gen,
        (*ins).src.offset(1isize),
        mask,
    );
    shader_glsl_print_assignment(
        r#gen,
        &raw mut dst,
        b"%s %s %s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*crate::required(src[0usize].str)).buffer) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (op) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*crate::required(src[1usize].str)).buffer) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    glsl_src_cleanup(
        (&raw mut src as *mut glsl_src).offset(1isize),
        &raw mut (*r#gen).string_buffers,
    );
    glsl_src_cleanup(
        (&raw mut src as *mut glsl_src).offset(0isize),
        &raw mut (*r#gen).string_buffers,
    );
    glsl_dst_cleanup(&raw mut dst, &raw mut (*r#gen).string_buffers);
}
unsafe extern "C" fn shader_glsl_dot(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut ins: *const vkd3d_shader_instruction,
    mut src_mask: uint32_t,
) {
    let mut component_count: ::core::ffi::c_uint = 0;
    let mut src: [glsl_src; 2] = [glsl_src {
        str: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
    }; 2];
    let mut dst: glsl_dst = glsl_dst {
        vsir: ::core::ptr::null::<vsir_dst_operand>(),
        register_name: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
        mask: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
    };
    let mut dst_mask: uint32_t = 0;
    dst_mask = glsl_dst_init(&raw mut dst, r#gen, ins, (*ins).dst.offset(0isize));
    glsl_src_init(
        (&raw mut src as *mut glsl_src).offset(0isize),
        r#gen,
        (*ins).src.offset(0isize),
        src_mask,
    );
    glsl_src_init(
        (&raw mut src as *mut glsl_src).offset(1isize),
        r#gen,
        (*ins).src.offset(1isize),
        src_mask,
    );
    component_count = vsir_write_mask_component_count(dst_mask);
    if component_count > 1 as ::core::ffi::c_uint {
        shader_glsl_print_assignment(
            r#gen,
            &raw mut dst,
            b"vec%d(dot(%s, %s))\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (component_count) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*crate::required(src[0usize].str)).buffer) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*crate::required(src[1usize].str)).buffer) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    } else {
        shader_glsl_print_assignment(
            r#gen,
            &raw mut dst,
            b"dot(%s, %s)\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*crate::required(src[0usize].str)).buffer) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*crate::required(src[1usize].str)).buffer) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    glsl_src_cleanup(
        (&raw mut src as *mut glsl_src).offset(1isize),
        &raw mut (*r#gen).string_buffers,
    );
    glsl_src_cleanup(
        (&raw mut src as *mut glsl_src).offset(0isize),
        &raw mut (*r#gen).string_buffers,
    );
    glsl_dst_cleanup(&raw mut dst, &raw mut (*r#gen).string_buffers);
}
unsafe extern "C" fn shader_glsl_saturate(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut ins: *const vkd3d_shader_instruction,
) {
    let mut src: glsl_src = glsl_src {
        str: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
    };
    let mut dst: glsl_dst = glsl_dst {
        vsir: ::core::ptr::null::<vsir_dst_operand>(),
        register_name: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
        mask: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
    };
    let mut mask: uint32_t = 0;
    mask = glsl_dst_init(&raw mut dst, r#gen, ins, (*ins).dst.offset(0isize));
    glsl_src_init(&raw mut src, r#gen, (*ins).src.offset(0isize), mask);
    shader_glsl_print_assignment(
        r#gen,
        &raw mut dst,
        b"clamp(%s, 0.0, 1.0)\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*crate::required(src.str)).buffer) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    glsl_src_cleanup(&raw mut src, &raw mut (*r#gen).string_buffers);
    glsl_dst_cleanup(&raw mut dst, &raw mut (*r#gen).string_buffers);
}
unsafe extern "C" fn shader_glsl_intrinsic(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut ins: *const vkd3d_shader_instruction,
    mut op: *const ::core::ffi::c_char,
) {
    let mut args: *mut vkd3d_string_buffer = ::core::ptr::null_mut::<
        vkd3d_string_buffer,
    >();
    let mut src: glsl_src = glsl_src {
        str: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
    };
    let mut dst: glsl_dst = glsl_dst {
        vsir: ::core::ptr::null::<vsir_dst_operand>(),
        register_name: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
        mask: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
    };
    let mut i: ::core::ffi::c_uint = 0;
    let mut mask: uint32_t = 0;
    mask = glsl_dst_init(&raw mut dst, r#gen, ins, (*ins).dst.offset(0isize));
    args = vkd3d_string_buffer_get(&raw mut (*r#gen).string_buffers);
    i = 0 as ::core::ffi::c_uint;
    while (i as size_t) < (*ins).src_count {
        glsl_src_init(&raw mut src, r#gen, (*ins).src.offset(i as isize), mask);
        vkd3d_string_buffer_printf(
            args,
            b"%s%s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (if i != 0 {
                        b", \0".as_ptr() as *const ::core::ffi::c_char
                    } else {
                        b"\0".as_ptr() as *const ::core::ffi::c_char
                    }) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*crate::required(src.str)).buffer) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        glsl_src_cleanup(&raw mut src, &raw mut (*r#gen).string_buffers);
        i = i.wrapping_add(1);
    }
    shader_glsl_print_assignment(
        r#gen,
        &raw mut dst,
        b"%s(%s)\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (op) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*args).buffer) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    vkd3d_string_buffer_release(&raw mut (*r#gen).string_buffers, args);
    glsl_dst_cleanup(&raw mut dst, &raw mut (*r#gen).string_buffers);
}
unsafe extern "C" fn shader_glsl_relop(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut ins: *const vkd3d_shader_instruction,
    mut scalar_op: *const ::core::ffi::c_char,
    mut vector_op: *const ::core::ffi::c_char,
) {
    let mut mask_size: ::core::ffi::c_uint = 0;
    let mut src: [glsl_src; 2] = [glsl_src {
        str: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
    }; 2];
    let mut dst: glsl_dst = glsl_dst {
        vsir: ::core::ptr::null::<vsir_dst_operand>(),
        register_name: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
        mask: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
    };
    let mut mask: uint32_t = 0;
    mask = glsl_dst_init(&raw mut dst, r#gen, ins, (*ins).dst.offset(0isize));
    glsl_src_init(
        (&raw mut src as *mut glsl_src).offset(0isize),
        r#gen,
        (*ins).src.offset(0isize),
        mask,
    );
    glsl_src_init(
        (&raw mut src as *mut glsl_src).offset(1isize),
        r#gen,
        (*ins).src.offset(1isize),
        mask,
    );
    mask_size = vsir_write_mask_component_count(mask);
    if mask_size > 1 as ::core::ffi::c_uint {
        shader_glsl_print_assignment(
            r#gen,
            &raw mut dst,
            b"uvec%u(%s(%s, %s)) * 0xffffffffu\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (mask_size) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (vector_op) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*crate::required(src[0usize].str)).buffer) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*crate::required(src[1usize].str)).buffer) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    } else {
        shader_glsl_print_assignment(
            r#gen,
            &raw mut dst,
            b"%s %s %s ? 0xffffffffu : 0u\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*crate::required(src[0usize].str)).buffer) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (scalar_op) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*crate::required(src[1usize].str)).buffer) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    glsl_src_cleanup(
        (&raw mut src as *mut glsl_src).offset(1isize),
        &raw mut (*r#gen).string_buffers,
    );
    glsl_src_cleanup(
        (&raw mut src as *mut glsl_src).offset(0isize),
        &raw mut (*r#gen).string_buffers,
    );
    glsl_dst_cleanup(&raw mut dst, &raw mut (*r#gen).string_buffers);
}
unsafe extern "C" fn shader_glsl_cast(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut ins: *const vkd3d_shader_instruction,
    mut scalar_constructor: *const ::core::ffi::c_char,
    mut vector_constructor: *const ::core::ffi::c_char,
) {
    let mut component_count: ::core::ffi::c_uint = 0;
    let mut src: glsl_src = glsl_src {
        str: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
    };
    let mut dst: glsl_dst = glsl_dst {
        vsir: ::core::ptr::null::<vsir_dst_operand>(),
        register_name: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
        mask: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
    };
    let mut mask: uint32_t = 0;
    mask = glsl_dst_init(&raw mut dst, r#gen, ins, (*ins).dst.offset(0isize));
    glsl_src_init(&raw mut src, r#gen, (*ins).src.offset(0isize), mask);
    component_count = vsir_write_mask_component_count(mask);
    if component_count > 1 as ::core::ffi::c_uint {
        shader_glsl_print_assignment(
            r#gen,
            &raw mut dst,
            b"%s%u(%s)\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (vector_constructor) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (component_count) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*crate::required(src.str)).buffer) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    } else {
        shader_glsl_print_assignment(
            r#gen,
            &raw mut dst,
            b"%s(%s)\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (scalar_constructor) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*crate::required(src.str)).buffer) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    glsl_src_cleanup(&raw mut src, &raw mut (*r#gen).string_buffers);
    glsl_dst_cleanup(&raw mut dst, &raw mut (*r#gen).string_buffers);
}
unsafe extern "C" fn shader_glsl_end_block(mut r#gen: *mut vkd3d_glsl_generator) {
    (*r#gen).indent = (*r#gen).indent.wrapping_sub(1);
    shader_glsl_print_indent((*r#gen).buffer, (*r#gen).indent);
    vkd3d_string_buffer_printf(
        (*r#gen).buffer,
        b"}\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
}
unsafe extern "C" fn shader_glsl_begin_block(mut r#gen: *mut vkd3d_glsl_generator) {
    shader_glsl_print_indent((*r#gen).buffer, (*r#gen).indent);
    vkd3d_string_buffer_printf(
        (*r#gen).buffer,
        b"{\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    (*r#gen).indent = (*r#gen).indent.wrapping_add(1);
}
unsafe extern "C" fn shader_glsl_if(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut ins: *const vkd3d_shader_instruction,
) {
    let mut condition: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut src: glsl_src = glsl_src {
        str: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
    };
    glsl_src_init(
        &raw mut src,
        r#gen,
        (*ins).src.offset(0isize),
        VKD3DSP_WRITEMASK_0 as uint32_t,
    );
    shader_glsl_print_indent((*r#gen).buffer, (*r#gen).indent);
    condition = if (*ins).flags
        == vkd3d_shader_conditional_op::VKD3D_SHADER_CONDITIONAL_OP_NZ.0
            as ::core::ffi::c_int as uint32_t
    {
        b"bool\0".as_ptr() as *const ::core::ffi::c_char
    } else {
        b"!bool\0".as_ptr() as *const ::core::ffi::c_char
    };
    vkd3d_string_buffer_printf(
        (*r#gen).buffer,
        b"if (%s(%s))\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (condition) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*crate::required(src.str)).buffer) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    glsl_src_cleanup(&raw mut src, &raw mut (*r#gen).string_buffers);
    shader_glsl_begin_block(r#gen);
}
unsafe extern "C" fn shader_glsl_else(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut ins: *const vkd3d_shader_instruction,
) {
    shader_glsl_end_block(r#gen);
    shader_glsl_print_indent((*r#gen).buffer, (*r#gen).indent);
    vkd3d_string_buffer_printf(
        (*r#gen).buffer,
        b"else\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    shader_glsl_begin_block(r#gen);
}
unsafe extern "C" fn shader_glsl_loop(mut r#gen: *mut vkd3d_glsl_generator) {
    shader_glsl_print_indent((*r#gen).buffer, (*r#gen).indent);
    vkd3d_string_buffer_printf(
        (*r#gen).buffer,
        b"for (;;)\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    shader_glsl_begin_block(r#gen);
}
unsafe extern "C" fn shader_glsl_break(mut r#gen: *mut vkd3d_glsl_generator) {
    shader_glsl_print_indent((*r#gen).buffer, (*r#gen).indent);
    vkd3d_string_buffer_printf(
        (*r#gen).buffer,
        b"break;\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
}
unsafe extern "C" fn shader_glsl_continue(mut r#gen: *mut vkd3d_glsl_generator) {
    shader_glsl_print_indent((*r#gen).buffer, (*r#gen).indent);
    vkd3d_string_buffer_printf(
        (*r#gen).buffer,
        b"continue;\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
}
unsafe extern "C" fn shader_glsl_switch(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut ins: *const vkd3d_shader_instruction,
) {
    let mut src: glsl_src = glsl_src {
        str: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
    };
    glsl_src_init(
        &raw mut src,
        r#gen,
        (*ins).src.offset(0isize),
        VKD3DSP_WRITEMASK_0 as uint32_t,
    );
    shader_glsl_print_indent((*r#gen).buffer, (*r#gen).indent);
    vkd3d_string_buffer_printf(
        (*r#gen).buffer,
        b"switch (%s)\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*crate::required(src.str)).buffer) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    shader_glsl_begin_block(r#gen);
    glsl_src_cleanup(&raw mut src, &raw mut (*r#gen).string_buffers);
}
unsafe extern "C" fn shader_glsl_case(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut ins: *const vkd3d_shader_instruction,
) {
    let mut src: glsl_src = glsl_src {
        str: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
    };
    glsl_src_init(
        &raw mut src,
        r#gen,
        (*ins).src.offset(0isize),
        VKD3DSP_WRITEMASK_0 as uint32_t,
    );
    shader_glsl_print_indent((*r#gen).buffer, (*r#gen).indent);
    vkd3d_string_buffer_printf(
        (*r#gen).buffer,
        b"case %s:\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*crate::required(src.str)).buffer) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    glsl_src_cleanup(&raw mut src, &raw mut (*r#gen).string_buffers);
}
unsafe extern "C" fn shader_glsl_default(mut r#gen: *mut vkd3d_glsl_generator) {
    shader_glsl_print_indent((*r#gen).buffer, (*r#gen).indent);
    vkd3d_string_buffer_printf(
        (*r#gen).buffer,
        b"default:\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
}
unsafe extern "C" fn shader_glsl_print_texel_offset(
    mut buffer: *mut vkd3d_string_buffer,
    mut r#gen: *mut vkd3d_glsl_generator,
    mut offset_size: ::core::ffi::c_uint,
    mut offset: *const vkd3d_shader_texel_offset,
) {
    's_30: {
        match offset_size {
            1 => {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"%d\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*offset).u as ::core::ffi::c_int) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
                break 's_30;
            }
            2 => {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"ivec2(%d, %d)\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*offset).u as ::core::ffi::c_int) as u32 as u64,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*offset).v as ::core::ffi::c_int) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
                break 's_30;
            }
            3 => {}
            _ => {
                vkd3d_glsl_compiler_error_(
                    r#gen,
                    vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                    b"shader_glsl_print_texel_offset\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Internal compiler error: Invalid texel offset size %u.\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: (offset_size) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
            }
        }
        vkd3d_string_buffer_printf(
            buffer,
            b"ivec3(%d, %d, %d)\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*offset).u as ::core::ffi::c_int) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*offset).v as ::core::ffi::c_int) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*offset).w as ::core::ffi::c_int) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    };
}
unsafe extern "C" fn shader_glsl_ld(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut ins: *const vkd3d_shader_instruction,
) {
    let mut coord_size: ::core::ffi::c_uint = 0;
    let mut resource_id: ::core::ffi::c_uint = 0;
    let mut resource_idx: ::core::ffi::c_uint = 0;
    let mut resource_space: ::core::ffi::c_uint = 0;
    let mut sample_count: ::core::ffi::c_uint = 0;
    let mut resource_type_info: *const glsl_resource_type_info = ::core::ptr::null::<
        glsl_resource_type_info,
    >();
    let mut resource_type: vkd3d_shader_resource_type = vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_NONE;
    let mut fetch: *mut vkd3d_string_buffer = ::core::ptr::null_mut::<
        vkd3d_string_buffer,
    >();
    let mut d: *const vsir_descriptor = ::core::ptr::null::<vsir_descriptor>();
    let mut data_type: vsir_data_type = vsir_data_type::VSIR_DATA_BOOL;
    let mut coord: glsl_src = glsl_src {
        str: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
    };
    let mut dst: glsl_dst = glsl_dst {
        vsir: ::core::ptr::null::<vsir_dst_operand>(),
        register_name: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
        mask: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
    };
    let mut array: bool = false;
    let mut offset: bool = false;
    offset = vkd3d_shader_instruction_has_texel_offset(ins);
    if !(*(*ins).src.offset(1isize)).reg.idx[0usize].rel_addr.is_null()
        || !(*(*ins).src.offset(1isize)).reg.idx[1usize].rel_addr.is_null()
    {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_UNSUPPORTED,
            b"shader_glsl_ld\0".as_ptr() as *const ::core::ffi::c_char,
            b"Descriptor indexing is not supported.\0".as_ptr()
                as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    resource_id = (*(*ins).src.offset(1isize)).reg.idx[0usize].offset;
    resource_idx = (*(*ins).src.offset(1isize)).reg.idx[1usize].offset;
    d = vkd3d_shader_find_descriptor(
        &raw mut (*(*r#gen).program).descriptors,
        vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_SRV,
        resource_id,
    );
    if !d.is_null() {
        resource_type = (*d).resource_type;
        resource_space = (*d).register_space;
        sample_count = (*d).sample_count;
        data_type = (*d).resource_data_type;
    } else {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
            b"shader_glsl_ld\0".as_ptr() as *const ::core::ffi::c_char,
            b"Internal compiler error: Undeclared resource descriptor %u.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (resource_id) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        resource_space = 0 as ::core::ffi::c_uint;
        resource_type = vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_2D;
        sample_count = 1 as ::core::ffi::c_uint;
        data_type = vsir_data_type::VSIR_DATA_F32;
    }
    resource_type_info = shader_glsl_get_resource_type_info(resource_type);
    if !resource_type_info.is_null() {
        coord_size = (*crate::required(resource_type_info)).coord_size as ::core::ffi::c_uint;
        array = (*crate::required(resource_type_info)).array;
    } else {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
            b"shader_glsl_ld\0".as_ptr() as *const ::core::ffi::c_char,
            b"Internal compiler error: Unhandled resource type %#x.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (resource_type.0) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        coord_size = 2 as ::core::ffi::c_uint;
        array = r#false != 0;
    }
    glsl_dst_init(&raw mut dst, r#gen, ins, (*ins).dst.offset(0isize));
    glsl_src_init(
        &raw mut coord,
        r#gen,
        (*ins).src.offset(0isize),
        vkd3d_write_mask_from_component_count(coord_size) as uint32_t,
    );
    fetch = vkd3d_string_buffer_get(&raw mut (*r#gen).string_buffers);
    vkd3d_string_buffer_printf(
        fetch,
        b"texelFetch%s(\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (if offset as ::core::ffi::c_int != 0 {
                    b"Offset\0".as_ptr() as *const ::core::ffi::c_char
                } else {
                    b"\0".as_ptr() as *const ::core::ffi::c_char
                }) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    shader_glsl_print_combined_sampler_name(
        fetch,
        r#gen,
        resource_idx,
        resource_space,
        VKD3D_SHADER_DUMMY_SAMPLER_INDEX,
        0 as ::core::ffi::c_uint,
    );
    vkd3d_string_buffer_printf(
        fetch,
        b", %s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*crate::required(coord.str)).buffer) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    if resource_type.0 != vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_BUFFER.0 {
        vkd3d_string_buffer_printf(
            fetch,
            b", \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        if (*ins).opcode.0 != vkd3d_shader_opcode::VSIR_OP_LD2DMS.0 {
            shader_glsl_print_src(
                fetch,
                r#gen,
                (*ins).src.offset(0isize),
                VKD3DSP_WRITEMASK_3 as uint32_t,
                (*(*ins).src.offset(0isize)).reg.data_type,
            );
        } else if sample_count == 1 as ::core::ffi::c_uint {
            vkd3d_string_buffer_printf(
                fetch,
                b"0\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        } else {
            shader_glsl_print_src(
                fetch,
                r#gen,
                (*ins).src.offset(2isize),
                VKD3DSP_WRITEMASK_0 as uint32_t,
                (*(*ins).src.offset(2isize)).reg.data_type,
            );
        }
    }
    if offset {
        vkd3d_string_buffer_printf(
            fetch,
            b", \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        shader_glsl_print_texel_offset(
            fetch,
            r#gen,
            coord_size.wrapping_sub(array as ::core::ffi::c_uint),
            &raw const (*ins).texel_offset,
        );
    }
    vkd3d_string_buffer_printf(
        fetch,
        b")\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    shader_glsl_print_swizzle(
        fetch,
        (*(*ins).src.offset(1isize)).swizzle,
        (*(*ins).dst.offset(0isize)).write_mask,
    );
    shader_glsl_print_assignment_ext(
        r#gen,
        &raw mut dst,
        data_type,
        b"%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*fetch).buffer) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    vkd3d_string_buffer_release(&raw mut (*r#gen).string_buffers, fetch);
    glsl_src_cleanup(&raw mut coord, &raw mut (*r#gen).string_buffers);
    glsl_dst_cleanup(&raw mut dst, &raw mut (*r#gen).string_buffers);
}
unsafe extern "C" fn shader_glsl_print_shadow_coord(
    mut buffer: *mut vkd3d_string_buffer,
    mut r#gen: *mut vkd3d_glsl_generator,
    mut coord: *const vsir_src_operand,
    mut r#ref: *const vsir_src_operand,
    mut coord_size: ::core::ffi::c_uint,
) {
    let mut coord_mask: uint32_t = vkd3d_write_mask_from_component_count(coord_size)
        as uint32_t;
    match coord_size {
        1 => {
            vkd3d_string_buffer_printf(
                buffer,
                b"vec3(\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            shader_glsl_print_src(
                buffer,
                r#gen,
                coord,
                coord_mask,
                (*coord).reg.data_type,
            );
            vkd3d_string_buffer_printf(
                buffer,
                b", 0.0, \0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            shader_glsl_print_src(
                buffer,
                r#gen,
                r#ref,
                VKD3DSP_WRITEMASK_0 as uint32_t,
                (*r#ref).reg.data_type,
            );
            vkd3d_string_buffer_printf(
                buffer,
                b")\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        4 => {
            shader_glsl_print_src(
                buffer,
                r#gen,
                coord,
                coord_mask,
                (*coord).reg.data_type,
            );
            vkd3d_string_buffer_printf(
                buffer,
                b", \0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            shader_glsl_print_src(
                buffer,
                r#gen,
                r#ref,
                VKD3DSP_WRITEMASK_0 as uint32_t,
                (*r#ref).reg.data_type,
            );
        }
        _ => {
            vkd3d_string_buffer_printf(
                buffer,
                b"vec%u(\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (coord_size.wrapping_add(1 as ::core::ffi::c_uint))
                            as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            shader_glsl_print_src(
                buffer,
                r#gen,
                coord,
                coord_mask,
                (*coord).reg.data_type,
            );
            vkd3d_string_buffer_printf(
                buffer,
                b", \0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            shader_glsl_print_src(
                buffer,
                r#gen,
                r#ref,
                VKD3DSP_WRITEMASK_0 as uint32_t,
                (*r#ref).reg.data_type,
            );
            vkd3d_string_buffer_printf(
                buffer,
                b")\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
    };
}
unsafe extern "C" fn shader_glsl_sample(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut ins: *const vkd3d_shader_instruction,
) {
    let mut shadow_sampler: bool = false;
    let mut array: bool = false;
    let mut bias: bool = false;
    let mut dynamic_offset: bool = false;
    let mut gather: bool = false;
    let mut grad: bool = false;
    let mut lod: bool = false;
    let mut lod_zero: bool = false;
    let mut offset: bool = false;
    let mut shadow: bool = false;
    let mut resource_type_info: *const glsl_resource_type_info = ::core::ptr::null::<
        glsl_resource_type_info,
    >();
    let mut resource_id: ::core::ffi::c_uint = 0;
    let mut resource_idx: ::core::ffi::c_uint = 0;
    let mut resource_space: ::core::ffi::c_uint = 0;
    let mut sampler_id: ::core::ffi::c_uint = 0;
    let mut sampler_idx: ::core::ffi::c_uint = 0;
    let mut sampler_space: ::core::ffi::c_uint = 0;
    let mut resource: *const vsir_src_operand = ::core::ptr::null::<vsir_src_operand>();
    let mut sampler: *const vsir_src_operand = ::core::ptr::null::<vsir_src_operand>();
    let mut resource_type: vkd3d_shader_resource_type = vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_NONE;
    let mut component_idx: ::core::ffi::c_uint = 0;
    let mut coord_size: ::core::ffi::c_uint = 0;
    let mut sample: *mut vkd3d_string_buffer = ::core::ptr::null_mut::<
        vkd3d_string_buffer,
    >();
    let mut d: *const vsir_descriptor = ::core::ptr::null::<vsir_descriptor>();
    let mut data_type: vsir_data_type = vsir_data_type::VSIR_DATA_BOOL;
    let mut dst: glsl_dst = glsl_dst {
        vsir: ::core::ptr::null::<vsir_dst_operand>(),
        register_name: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
        mask: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
    };
    bias = (*ins).opcode.0 == vkd3d_shader_opcode::VSIR_OP_SAMPLE_B.0;
    dynamic_offset = (*ins).opcode.0 == vkd3d_shader_opcode::VSIR_OP_GATHER4_PO.0;
    gather = (*ins).opcode.0 == vkd3d_shader_opcode::VSIR_OP_GATHER4.0
        || (*ins).opcode.0 == vkd3d_shader_opcode::VSIR_OP_GATHER4_PO.0;
    grad = (*ins).opcode.0 == vkd3d_shader_opcode::VSIR_OP_SAMPLE_GRAD.0;
    lod = (*ins).opcode.0 == vkd3d_shader_opcode::VSIR_OP_SAMPLE_LOD.0
        || (*ins).opcode.0 == vkd3d_shader_opcode::VSIR_OP_SAMPLE_C_LZ.0;
    lod_zero = (*ins).opcode.0 == vkd3d_shader_opcode::VSIR_OP_SAMPLE_C_LZ.0;
    offset = dynamic_offset as ::core::ffi::c_int != 0
        || vkd3d_shader_instruction_has_texel_offset(ins) as ::core::ffi::c_int != 0;
    shadow = (*ins).opcode.0 == vkd3d_shader_opcode::VSIR_OP_SAMPLE_C.0
        || (*ins).opcode.0 == vkd3d_shader_opcode::VSIR_OP_SAMPLE_C_LZ.0;
    resource = (*ins)
        .src
        .offset(
            (1 as ::core::ffi::c_int + dynamic_offset as ::core::ffi::c_int) as isize,
        );
    sampler = (*ins)
        .src
        .offset(
            (2 as ::core::ffi::c_int + dynamic_offset as ::core::ffi::c_int) as isize,
        );
    if !(*resource).reg.idx[0usize].rel_addr.is_null()
        || !(*resource).reg.idx[1usize].rel_addr.is_null()
        || !(*sampler).reg.idx[0usize].rel_addr.is_null()
        || !(*sampler).reg.idx[1usize].rel_addr.is_null()
    {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_UNSUPPORTED,
            b"shader_glsl_sample\0".as_ptr() as *const ::core::ffi::c_char,
            b"Descriptor indexing is not supported.\0".as_ptr()
                as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    resource_id = (*resource).reg.idx[0usize].offset;
    resource_idx = (*resource).reg.idx[1usize].offset;
    d = vkd3d_shader_find_descriptor(
        &raw mut (*(*r#gen).program).descriptors,
        vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_SRV,
        resource_id,
    );
    if !d.is_null() {
        resource_type = (*d).resource_type;
        resource_space = (*d).register_space;
        data_type = (*d).resource_data_type;
    } else {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
            b"shader_glsl_sample\0".as_ptr() as *const ::core::ffi::c_char,
            b"Internal compiler error: Undeclared resource descriptor %u.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (resource_id) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        resource_space = 0 as ::core::ffi::c_uint;
        resource_type = vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_2D;
        data_type = vsir_data_type::VSIR_DATA_F32;
    }
    resource_type_info = shader_glsl_get_resource_type_info(resource_type);
    if !resource_type_info.is_null() {
        coord_size = (*crate::required(resource_type_info)).coord_size as ::core::ffi::c_uint;
        array = (*crate::required(resource_type_info)).array;
    } else {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
            b"shader_glsl_sample\0".as_ptr() as *const ::core::ffi::c_char,
            b"Internal compiler error: Unhandled resource type %#x.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (resource_type.0) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        coord_size = 2 as ::core::ffi::c_uint;
        array = r#false != 0;
    }
    sampler_id = (*sampler).reg.idx[0usize].offset;
    sampler_idx = (*sampler).reg.idx[1usize].offset;
    d = vkd3d_shader_find_descriptor(
        &raw mut (*(*r#gen).program).descriptors,
        vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_SAMPLER,
        sampler_id,
    );
    if !d.is_null() {
        sampler_space = (*d).register_space;
        shadow_sampler = (*d).flags
            & vkd3d_shader_descriptor_info_flag::VKD3D_SHADER_DESCRIPTOR_INFO_FLAG_SAMPLER_COMPARISON_MODE
                .0 != 0;
        if shadow {
            if !shadow_sampler {
                vkd3d_glsl_compiler_error_(
                    r#gen,
                    vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                    b"shader_glsl_sample\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Internal compiler error: Sampler %u is not a comparison sampler.\0"
                        .as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: (sampler_id) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
            }
        } else if shadow_sampler {
            vkd3d_glsl_compiler_error_(
                r#gen,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                b"shader_glsl_sample\0".as_ptr() as *const ::core::ffi::c_char,
                b"Internal compiler error: Sampler %u is a comparison sampler.\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (sampler_id) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
    } else {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
            b"shader_glsl_sample\0".as_ptr() as *const ::core::ffi::c_char,
            b"Internal compiler error: Undeclared sampler descriptor %u.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (sampler_id) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        sampler_space = 0 as ::core::ffi::c_uint;
    }
    glsl_dst_init(&raw mut dst, r#gen, ins, (*ins).dst.offset(0isize));
    sample = vkd3d_string_buffer_get(&raw mut (*r#gen).string_buffers);
    if gather {
        vkd3d_string_buffer_printf(
            sample,
            b"textureGather\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    } else if grad {
        vkd3d_string_buffer_printf(
            sample,
            b"textureGrad\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    } else if lod {
        vkd3d_string_buffer_printf(
            sample,
            b"textureLod\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    } else {
        vkd3d_string_buffer_printf(
            sample,
            b"texture\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    vkd3d_string_buffer_printf(
        sample,
        b"%s(\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (if offset as ::core::ffi::c_int != 0 {
                    b"Offset\0".as_ptr() as *const ::core::ffi::c_char
                } else {
                    b"\0".as_ptr() as *const ::core::ffi::c_char
                }) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    shader_glsl_print_combined_sampler_name(
        sample,
        r#gen,
        resource_idx,
        resource_space,
        sampler_idx,
        sampler_space,
    );
    vkd3d_string_buffer_printf(
        sample,
        b", \0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    if shadow {
        shader_glsl_print_shadow_coord(
            sample,
            r#gen,
            (*ins).src.offset(0isize),
            (*ins).src.offset(3isize),
            coord_size,
        );
    } else {
        shader_glsl_print_src(
            sample,
            r#gen,
            (*ins).src.offset(0isize),
            vkd3d_write_mask_from_component_count(coord_size) as uint32_t,
            (*(*ins).src.offset(0isize)).reg.data_type,
        );
    }
    if grad {
        vkd3d_string_buffer_printf(
            sample,
            b", \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        shader_glsl_print_src(
            sample,
            r#gen,
            (*ins).src.offset(3isize),
            vkd3d_write_mask_from_component_count(
                coord_size.wrapping_sub(array as ::core::ffi::c_uint),
            ) as uint32_t,
            (*(*ins).src.offset(3isize)).reg.data_type,
        );
        vkd3d_string_buffer_printf(
            sample,
            b", \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        shader_glsl_print_src(
            sample,
            r#gen,
            (*ins).src.offset(4isize),
            vkd3d_write_mask_from_component_count(
                coord_size.wrapping_sub(array as ::core::ffi::c_uint),
            ) as uint32_t,
            (*(*ins).src.offset(4isize)).reg.data_type,
        );
    } else if lod_zero {
        vkd3d_string_buffer_printf(
            sample,
            b", 0.0\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    } else if lod {
        vkd3d_string_buffer_printf(
            sample,
            b", \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        shader_glsl_print_src(
            sample,
            r#gen,
            (*ins).src.offset(3isize),
            VKD3DSP_WRITEMASK_0 as uint32_t,
            (*(*ins).src.offset(3isize)).reg.data_type,
        );
    }
    if offset {
        vkd3d_string_buffer_printf(
            sample,
            b", \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        if dynamic_offset {
            shader_glsl_print_src(
                sample,
                r#gen,
                (*ins).src.offset(1isize),
                vkd3d_write_mask_from_component_count(
                    coord_size.wrapping_sub(array as ::core::ffi::c_uint),
                ) as uint32_t,
                (*(*ins).src.offset(1isize)).reg.data_type,
            );
        } else {
            shader_glsl_print_texel_offset(
                sample,
                r#gen,
                coord_size.wrapping_sub(array as ::core::ffi::c_uint),
                &raw const (*ins).texel_offset,
            );
        }
    }
    if bias {
        vkd3d_string_buffer_printf(
            sample,
            b", \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        shader_glsl_print_src(
            sample,
            r#gen,
            (*ins).src.offset(3isize),
            VKD3DSP_WRITEMASK_0 as uint32_t,
            (*(*ins).src.offset(3isize)).reg.data_type,
        );
    } else if gather {
        component_idx = vsir_swizzle_get_component(
            (*sampler).swizzle,
            0 as ::core::ffi::c_uint,
        );
        if component_idx != 0 {
            vkd3d_string_buffer_printf(
                sample,
                b", %d\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (component_idx) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
    }
    vkd3d_string_buffer_printf(
        sample,
        b")\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    shader_glsl_print_swizzle(
        sample,
        (*resource).swizzle,
        (*(*ins).dst.offset(0isize)).write_mask,
    );
    shader_glsl_print_assignment_ext(
        r#gen,
        &raw mut dst,
        data_type,
        b"%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*sample).buffer) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    vkd3d_string_buffer_release(&raw mut (*r#gen).string_buffers, sample);
    glsl_dst_cleanup(&raw mut dst, &raw mut (*r#gen).string_buffers);
}
unsafe extern "C" fn shader_glsl_load_raw_structured(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut ins: *const vkd3d_shader_instruction,
) {
    let mut resource_src: *const vsir_src_operand = (*ins)
        .src
        .offset((*ins).src_count.wrapping_sub(1 as size_t) as isize);
    let mut count: ::core::ffi::c_uint = 0;
    let mut descriptor_id: ::core::ffi::c_uint = 0;
    let mut resource_idx: ::core::ffi::c_uint = 0;
    let mut resource_space: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut stride: ::core::ffi::c_uint = 0;
    let mut coord: *mut vkd3d_string_buffer = ::core::ptr::null_mut::<
        vkd3d_string_buffer,
    >();
    let mut load: *mut vkd3d_string_buffer = ::core::ptr::null_mut::<
        vkd3d_string_buffer,
    >();
    let mut dst_mask: uint32_t = 0;
    let mut mask: uint32_t = 0;
    let mut swizzle: uint32_t = 0;
    let mut d: *const vsir_descriptor = ::core::ptr::null::<vsir_descriptor>();
    let mut r#type: vsir_register_type = vsir_register_type::VSIR_REGISTER_TEMP;
    let mut is_tgsm: bool = r#false != 0;
    let mut t: *mut vsir_tgsm = ::core::ptr::null_mut::<vsir_tgsm>();
    let mut dst: glsl_dst = glsl_dst {
        vsir: ::core::ptr::null::<vsir_dst_operand>(),
        register_name: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
        mask: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
    };
    if !(*resource_src).reg.idx[0usize].rel_addr.is_null()
        || !(*resource_src).reg.idx[1usize].rel_addr.is_null()
    {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_UNSUPPORTED,
            b"shader_glsl_load_raw_structured\0".as_ptr() as *const ::core::ffi::c_char,
            b"Descriptor indexing is not supported.\0".as_ptr()
                as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    descriptor_id = (*resource_src).reg.idx[0usize].offset;
    r#type = (*resource_src).reg.r#type;
    if r#type.0 == vsir_register_type::VSIR_REGISTER_GROUPSHAREDMEM.0 {
        t = vsir_program_find_tgsm((*r#gen).program, descriptor_id);
        if !t.is_null() {
            stride = (*t).structure_stride.wrapping_div(4 as size_t)
                as ::core::ffi::c_uint;
        } else {
            vkd3d_glsl_compiler_error_(
                r#gen,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                b"shader_glsl_load_raw_structured\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Internal compiler error: Undeclared TGSM descriptor %u.\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (descriptor_id) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            stride = 0 as ::core::ffi::c_uint;
        }
        is_tgsm = r#true != 0;
    } else {
        if r#type.0 != vsir_register_type::VSIR_REGISTER_RESOURCE.0 {
            vkd3d_glsl_compiler_error_(
                r#gen,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                b"shader_glsl_load_raw_structured\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Internal compiler error: Unhandled register type \"%s\" (%#x).\n.\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (vsir_register_type_get_name(
                            r#type,
                            b"<unknown>\0".as_ptr() as *const ::core::ffi::c_char,
                        )) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (r#type.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            return;
        }
        resource_idx = (*resource_src).reg.idx[1usize].offset;
        d = vkd3d_shader_find_descriptor(
            &raw mut (*(*r#gen).program).descriptors,
            vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_SRV,
            descriptor_id,
        );
        if !d.is_null() {
            resource_space = (*d).register_space;
            stride = (*d).structure_stride.wrapping_div(4 as ::core::ffi::c_uint);
        } else {
            vkd3d_glsl_compiler_error_(
                r#gen,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                b"shader_glsl_load_raw_structured\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Internal compiler error: Undeclared UAV descriptor %u.\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (descriptor_id) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            resource_space = 0 as ::core::ffi::c_uint;
            stride = 0 as ::core::ffi::c_uint;
        }
    }
    glsl_dst_init(&raw mut dst, r#gen, ins, (*ins).dst.offset(0isize));
    coord = vkd3d_string_buffer_get(&raw mut (*r#gen).string_buffers);
    load = vkd3d_string_buffer_get(&raw mut (*r#gen).string_buffers);
    if (*ins).opcode.0 == vkd3d_shader_opcode::VSIR_OP_LD_STRUCTURED.0 {
        shader_glsl_print_raw_structured_address(
            coord,
            r#gen,
            stride as size_t,
            (*ins).src.offset(0isize),
            VKD3DSP_WRITEMASK_0 as uint32_t,
            (*ins).src.offset(1isize),
            VKD3DSP_WRITEMASK_0 as uint32_t,
        );
    } else {
        shader_glsl_print_raw_structured_address(
            coord,
            r#gen,
            0 as size_t,
            ::core::ptr::null::<vsir_src_operand>(),
            0 as uint32_t,
            (*ins).src.offset(0isize),
            VKD3DSP_WRITEMASK_0 as uint32_t,
        );
    }
    dst_mask = (*(*ins).dst.offset(0isize)).write_mask;
    count = vsir_write_mask_component_count(dst_mask);
    i = 0 as ::core::ffi::c_uint;
    while i < VKD3D_VEC4_SIZE as ::core::ffi::c_uint {
        mask = dst_mask & (VKD3DSP_WRITEMASK_0 as uint32_t) << i;
        if mask != 0 {
            if count > 1 as ::core::ffi::c_uint {
                shader_glsl_print_indent(
                    load,
                    (*r#gen).indent.wrapping_add(2 as ::core::ffi::c_uint),
                );
            }
            if is_tgsm {
                shader_glsl_print_tgsm_name(load, r#gen, descriptor_id);
                vkd3d_string_buffer_printf(
                    load,
                    b"[%s\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: ((*coord).buffer) as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
            } else {
                vkd3d_string_buffer_printf(
                    load,
                    b"texelFetch(\0".as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
                shader_glsl_print_combined_sampler_name(
                    load,
                    r#gen,
                    resource_idx,
                    resource_space,
                    VKD3D_SHADER_DUMMY_SAMPLER_INDEX,
                    0 as ::core::ffi::c_uint,
                );
                vkd3d_string_buffer_printf(
                    load,
                    b", %s\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: ((*coord).buffer) as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
            }
            swizzle = vsir_swizzle_get_component((*resource_src).swizzle, i) as uint32_t;
            if swizzle != 0 {
                vkd3d_string_buffer_printf(
                    load,
                    b" + %u\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: (swizzle) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
            }
            vkd3d_string_buffer_printf(
                load,
                b"%s%s\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (if is_tgsm as ::core::ffi::c_int != 0 {
                            b"]\0".as_ptr() as *const ::core::ffi::c_char
                        } else {
                            b").x\0".as_ptr() as *const ::core::ffi::c_char
                        }) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (if dst_mask
                            & !(mask | mask.wrapping_sub(1 as uint32_t)) != 0
                        {
                            b",\n\0".as_ptr() as *const ::core::ffi::c_char
                        } else {
                            b"\0".as_ptr() as *const ::core::ffi::c_char
                        }) as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
        i = i.wrapping_add(1);
    }
    if count > 1 as ::core::ffi::c_uint {
        shader_glsl_print_assignment(
            r#gen,
            &raw mut dst,
            b"uvec%u(\n%s)\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (count) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*load).buffer) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    } else {
        shader_glsl_print_assignment(
            r#gen,
            &raw mut dst,
            b"%s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*load).buffer) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    vkd3d_string_buffer_release(&raw mut (*r#gen).string_buffers, load);
    vkd3d_string_buffer_release(&raw mut (*r#gen).string_buffers, coord);
    glsl_dst_cleanup(&raw mut dst, &raw mut (*r#gen).string_buffers);
}
unsafe extern "C" fn shader_glsl_load_uav_typed(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut ins: *const vkd3d_shader_instruction,
) {
    let mut resource_type_info: *const glsl_resource_type_info = ::core::ptr::null::<
        glsl_resource_type_info,
    >();
    let mut resource_type: vkd3d_shader_resource_type = vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_NONE;
    let mut uav_id: ::core::ffi::c_uint = 0;
    let mut uav_idx: ::core::ffi::c_uint = 0;
    let mut uav_space: ::core::ffi::c_uint = 0;
    let mut load: *mut vkd3d_string_buffer = ::core::ptr::null_mut::<
        vkd3d_string_buffer,
    >();
    let mut d: *const vsir_descriptor = ::core::ptr::null::<vsir_descriptor>();
    let mut data_type: vsir_data_type = vsir_data_type::VSIR_DATA_BOOL;
    let mut coord: glsl_src = glsl_src {
        str: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
    };
    let mut dst: glsl_dst = glsl_dst {
        vsir: ::core::ptr::null::<vsir_dst_operand>(),
        register_name: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
        mask: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
    };
    let mut coord_mask: uint32_t = 0;
    if !(*(*ins).src.offset(1isize)).reg.idx[0usize].rel_addr.is_null()
        || !(*(*ins).src.offset(1isize)).reg.idx[1usize].rel_addr.is_null()
    {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_UNSUPPORTED,
            b"shader_glsl_load_uav_typed\0".as_ptr() as *const ::core::ffi::c_char,
            b"Descriptor indexing is not supported.\0".as_ptr()
                as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    uav_id = (*(*ins).src.offset(1isize)).reg.idx[0usize].offset;
    uav_idx = (*(*ins).src.offset(1isize)).reg.idx[1usize].offset;
    d = vkd3d_shader_find_descriptor(
        &raw mut (*(*r#gen).program).descriptors,
        vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_UAV,
        uav_id,
    );
    if !d.is_null() {
        resource_type = (*d).resource_type;
        uav_space = (*d).register_space;
        data_type = (*d).resource_data_type;
    } else {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
            b"shader_glsl_load_uav_typed\0".as_ptr() as *const ::core::ffi::c_char,
            b"Internal compiler error: Undeclared UAV descriptor %u.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (uav_id) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        uav_space = 0 as ::core::ffi::c_uint;
        resource_type = vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_2D;
        data_type = vsir_data_type::VSIR_DATA_F32;
    }
    resource_type_info = shader_glsl_get_resource_type_info(resource_type);
    if !resource_type_info.is_null() {
        coord_mask = vkd3d_write_mask_from_component_count(
            (*crate::required(resource_type_info)).coord_size as ::core::ffi::c_uint,
        ) as uint32_t;
    } else {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
            b"shader_glsl_load_uav_typed\0".as_ptr() as *const ::core::ffi::c_char,
            b"Internal compiler error: Unhandled UAV type %#x.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (resource_type.0) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        coord_mask = vkd3d_write_mask_from_component_count(2 as ::core::ffi::c_uint)
            as uint32_t;
    }
    glsl_dst_init(&raw mut dst, r#gen, ins, (*ins).dst.offset(0isize));
    glsl_src_init(&raw mut coord, r#gen, (*ins).src.offset(0isize), coord_mask);
    load = vkd3d_string_buffer_get(&raw mut (*r#gen).string_buffers);
    vkd3d_string_buffer_printf(
        load,
        b"imageLoad(\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    shader_glsl_print_image_name(load, r#gen, uav_idx, uav_space);
    vkd3d_string_buffer_printf(
        load,
        b", %s)\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*crate::required(coord.str)).buffer) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    shader_glsl_print_swizzle(
        load,
        (*(*ins).src.offset(1isize)).swizzle,
        (*(*ins).dst.offset(0isize)).write_mask,
    );
    shader_glsl_print_assignment_ext(
        r#gen,
        &raw mut dst,
        data_type,
        b"%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*load).buffer) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    vkd3d_string_buffer_release(&raw mut (*r#gen).string_buffers, load);
    glsl_src_cleanup(&raw mut coord, &raw mut (*r#gen).string_buffers);
    glsl_dst_cleanup(&raw mut dst, &raw mut (*r#gen).string_buffers);
}
unsafe extern "C" fn shader_glsl_store_raw_structured(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut ins: *const vkd3d_shader_instruction,
) {
    let mut descriptor_id: ::core::ffi::c_uint = 0;
    let mut resource_idx: ::core::ffi::c_uint = 0;
    let mut resource_space: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut stride: ::core::ffi::c_uint = 0;
    let mut src_idx: ::core::ffi::c_uint = 0;
    let mut buffer: *mut vkd3d_string_buffer = (*r#gen).buffer;
    let mut coord: *mut vkd3d_string_buffer = ::core::ptr::null_mut::<
        vkd3d_string_buffer,
    >();
    let mut d: *const vsir_descriptor = ::core::ptr::null::<vsir_descriptor>();
    let mut r#type: vsir_register_type = vsir_register_type::VSIR_REGISTER_TEMP;
    let mut is_tgsm: bool = r#false != 0;
    let mut t: *mut vsir_tgsm = ::core::ptr::null_mut::<vsir_tgsm>();
    let mut mask: uint32_t = 0;
    if !(*(*ins).dst.offset(0isize)).reg.idx[0usize].rel_addr.is_null()
        || !(*(*ins).dst.offset(0isize)).reg.idx[1usize].rel_addr.is_null()
    {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_UNSUPPORTED,
            b"shader_glsl_store_raw_structured\0".as_ptr() as *const ::core::ffi::c_char,
            b"Descriptor indexing is not supported.\0".as_ptr()
                as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    descriptor_id = (*(*ins).dst.offset(0isize)).reg.idx[0usize].offset;
    r#type = (*(*ins).dst.offset(0isize)).reg.r#type;
    if r#type.0 == vsir_register_type::VSIR_REGISTER_GROUPSHAREDMEM.0 {
        t = vsir_program_find_tgsm((*r#gen).program, descriptor_id);
        if !t.is_null() {
            stride = (*t).structure_stride.wrapping_div(4 as size_t)
                as ::core::ffi::c_uint;
        } else {
            vkd3d_glsl_compiler_error_(
                r#gen,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                b"shader_glsl_store_raw_structured\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Internal compiler error: Undeclared TGSM descriptor %u.\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (descriptor_id) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            stride = 0 as ::core::ffi::c_uint;
        }
        is_tgsm = r#true != 0;
    } else {
        if r#type.0 != vsir_register_type::VSIR_REGISTER_UAV.0 {
            vkd3d_glsl_compiler_error_(
                r#gen,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                b"shader_glsl_store_raw_structured\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Internal compiler error: Unhandled register type \"%s\" (%#x).\n.\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (vsir_register_type_get_name(
                            r#type,
                            b"<unknown>\0".as_ptr() as *const ::core::ffi::c_char,
                        )) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (r#type.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            return;
        }
        resource_idx = (*(*ins).dst.offset(0isize)).reg.idx[1usize].offset;
        d = vkd3d_shader_find_descriptor(
            &raw mut (*(*r#gen).program).descriptors,
            vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_UAV,
            descriptor_id,
        );
        if !d.is_null() {
            resource_space = (*d).register_space;
            stride = (*d).structure_stride.wrapping_div(4 as ::core::ffi::c_uint);
        } else {
            vkd3d_glsl_compiler_error_(
                r#gen,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                b"shader_glsl_store_raw_structured\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Internal compiler error: Undeclared descriptor %u.\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (descriptor_id) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            resource_space = 0 as ::core::ffi::c_uint;
            stride = 0 as ::core::ffi::c_uint;
        }
    }
    coord = vkd3d_string_buffer_get(&raw mut (*r#gen).string_buffers);
    if (*ins).opcode.0 == vkd3d_shader_opcode::VSIR_OP_STORE_STRUCTURED.0 {
        shader_glsl_print_raw_structured_address(
            coord,
            r#gen,
            stride as size_t,
            (*ins).src.offset(0isize),
            VKD3DSP_WRITEMASK_0 as uint32_t,
            (*ins).src.offset(1isize),
            VKD3DSP_WRITEMASK_0 as uint32_t,
        );
        src_idx = 2 as ::core::ffi::c_uint;
    } else {
        shader_glsl_print_raw_structured_address(
            coord,
            r#gen,
            0 as size_t,
            ::core::ptr::null::<vsir_src_operand>(),
            0 as uint32_t,
            (*ins).src.offset(0isize),
            VKD3DSP_WRITEMASK_0 as uint32_t,
        );
        src_idx = 1 as ::core::ffi::c_uint;
    }
    i = 0 as ::core::ffi::c_uint;
    while i < VKD3D_VEC4_SIZE as ::core::ffi::c_uint {
        mask = (*(*ins).dst.offset(0isize)).write_mask
            & (VKD3DSP_WRITEMASK_0 as uint32_t) << i;
        if mask != 0 {
            shader_glsl_print_indent(buffer, (*r#gen).indent);
            if is_tgsm {
                shader_glsl_print_tgsm_name(buffer, r#gen, descriptor_id);
                vkd3d_string_buffer_printf(
                    buffer,
                    b"[%s\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: ((*coord).buffer) as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                if i != 0 {
                    vkd3d_string_buffer_printf(
                        buffer,
                        b" + %u\0".as_ptr() as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                integer: (i) as u32 as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                }
                vkd3d_string_buffer_printf(
                    buffer,
                    b"] = \0".as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
                shader_glsl_print_src(
                    buffer,
                    r#gen,
                    (*ins).src.offset(src_idx as isize),
                    mask,
                    vsir_data_type::VSIR_DATA_U32,
                );
                vkd3d_string_buffer_printf(
                    buffer,
                    b";\n\0".as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
            } else {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"imageStore(\0".as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
                shader_glsl_print_image_name(
                    buffer,
                    r#gen,
                    resource_idx,
                    resource_space,
                );
                vkd3d_string_buffer_printf(
                    buffer,
                    b", %s\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: ((*coord).buffer) as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                if i != 0 {
                    vkd3d_string_buffer_printf(
                        buffer,
                        b" + %u\0".as_ptr() as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                integer: (i) as u32 as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                }
                vkd3d_string_buffer_printf(
                    buffer,
                    b", uvec4(\0".as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
                shader_glsl_print_src(
                    buffer,
                    r#gen,
                    (*ins).src.offset(src_idx as isize),
                    mask,
                    vsir_data_type::VSIR_DATA_U32,
                );
                vkd3d_string_buffer_printf(
                    buffer,
                    b", 0, 0, 0));\n\0".as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
            }
        }
        i = i.wrapping_add(1);
    }
    vkd3d_string_buffer_release(&raw mut (*r#gen).string_buffers, coord);
}
unsafe extern "C" fn shader_glsl_store_uav_typed(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut ins: *const vkd3d_shader_instruction,
) {
    let mut resource_type_info: *const glsl_resource_type_info = ::core::ptr::null::<
        glsl_resource_type_info,
    >();
    let mut resource_type: vkd3d_shader_resource_type = vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_NONE;
    let mut uav_id: ::core::ffi::c_uint = 0;
    let mut uav_idx: ::core::ffi::c_uint = 0;
    let mut uav_space: ::core::ffi::c_uint = 0;
    let mut image_data: *mut vkd3d_string_buffer = ::core::ptr::null_mut::<
        vkd3d_string_buffer,
    >();
    let mut d: *const vsir_descriptor = ::core::ptr::null::<vsir_descriptor>();
    let mut data_type: vsir_data_type = vsir_data_type::VSIR_DATA_BOOL;
    let mut image_coord: glsl_src = glsl_src {
        str: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
    };
    let mut coord_mask: uint32_t = 0;
    if !(*(*ins).dst.offset(0isize)).reg.idx[0usize].rel_addr.is_null()
        || !(*(*ins).dst.offset(0isize)).reg.idx[1usize].rel_addr.is_null()
    {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_UNSUPPORTED,
            b"shader_glsl_store_uav_typed\0".as_ptr() as *const ::core::ffi::c_char,
            b"Descriptor indexing is not supported.\0".as_ptr()
                as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    uav_id = (*(*ins).dst.offset(0isize)).reg.idx[0usize].offset;
    uav_idx = (*(*ins).dst.offset(0isize)).reg.idx[1usize].offset;
    d = vkd3d_shader_find_descriptor(
        &raw mut (*(*r#gen).program).descriptors,
        vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_UAV,
        uav_id,
    );
    if !d.is_null() {
        resource_type = (*d).resource_type;
        uav_space = (*d).register_space;
        data_type = (*d).resource_data_type;
    } else {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
            b"shader_glsl_store_uav_typed\0".as_ptr() as *const ::core::ffi::c_char,
            b"Internal compiler error: Undeclared UAV descriptor %u.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (uav_id) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        uav_space = 0 as ::core::ffi::c_uint;
        resource_type = vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_2D;
        data_type = vsir_data_type::VSIR_DATA_F32;
    }
    resource_type_info = shader_glsl_get_resource_type_info(resource_type);
    if !resource_type_info.is_null() {
        coord_mask = vkd3d_write_mask_from_component_count(
            (*crate::required(resource_type_info)).coord_size as ::core::ffi::c_uint,
        ) as uint32_t;
    } else {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
            b"shader_glsl_store_uav_typed\0".as_ptr() as *const ::core::ffi::c_char,
            b"Internal compiler error: Unhandled UAV type %#x.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (resource_type.0) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        coord_mask = vkd3d_write_mask_from_component_count(2 as ::core::ffi::c_uint)
            as uint32_t;
    }
    glsl_src_init(&raw mut image_coord, r#gen, (*ins).src.offset(0isize), coord_mask);
    image_data = vkd3d_string_buffer_get(&raw mut (*r#gen).string_buffers);
    shader_glsl_print_src(
        image_data,
        r#gen,
        (*ins).src.offset(1isize),
        VKD3DSP_WRITEMASK_ALL as uint32_t,
        data_type,
    );
    shader_glsl_print_indent((*r#gen).buffer, (*r#gen).indent);
    vkd3d_string_buffer_printf(
        (*r#gen).buffer,
        b"imageStore(\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    shader_glsl_print_image_name((*r#gen).buffer, r#gen, uav_idx, uav_space);
    vkd3d_string_buffer_printf(
        (*r#gen).buffer,
        b", %s, %s);\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*crate::required(image_coord.str)).buffer) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*image_data).buffer) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    vkd3d_string_buffer_release(&raw mut (*r#gen).string_buffers, image_data);
    glsl_src_cleanup(&raw mut image_coord, &raw mut (*r#gen).string_buffers);
}
unsafe extern "C" fn shader_glsl_unary_op(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut ins: *const vkd3d_shader_instruction,
    mut op: *const ::core::ffi::c_char,
) {
    let mut src: glsl_src = glsl_src {
        str: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
    };
    let mut dst: glsl_dst = glsl_dst {
        vsir: ::core::ptr::null::<vsir_dst_operand>(),
        register_name: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
        mask: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
    };
    let mut mask: uint32_t = 0;
    mask = glsl_dst_init(&raw mut dst, r#gen, ins, (*ins).dst.offset(0isize));
    glsl_src_init(&raw mut src, r#gen, (*ins).src.offset(0isize), mask);
    shader_glsl_print_assignment(
        r#gen,
        &raw mut dst,
        b"%s%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (op) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*crate::required(src.str)).buffer) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    glsl_src_cleanup(&raw mut src, &raw mut (*r#gen).string_buffers);
    glsl_dst_cleanup(&raw mut dst, &raw mut (*r#gen).string_buffers);
}
unsafe extern "C" fn shader_glsl_mov(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut ins: *const vkd3d_shader_instruction,
) {
    let mut src: glsl_src = glsl_src {
        str: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
    };
    let mut dst: glsl_dst = glsl_dst {
        vsir: ::core::ptr::null::<vsir_dst_operand>(),
        register_name: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
        mask: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
    };
    let mut mask: uint32_t = 0;
    mask = glsl_dst_init(&raw mut dst, r#gen, ins, (*ins).dst.offset(0isize));
    glsl_src_init(&raw mut src, r#gen, (*ins).src.offset(0isize), mask);
    shader_glsl_print_assignment(
        r#gen,
        &raw mut dst,
        b"%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*crate::required(src.str)).buffer) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    glsl_src_cleanup(&raw mut src, &raw mut (*r#gen).string_buffers);
    glsl_dst_cleanup(&raw mut dst, &raw mut (*r#gen).string_buffers);
}
unsafe extern "C" fn shader_glsl_movc(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut ins: *const vkd3d_shader_instruction,
) {
    let mut src1: *mut vkd3d_string_buffer = ::core::ptr::null_mut::<
        vkd3d_string_buffer,
    >();
    let mut src2: *mut vkd3d_string_buffer = ::core::ptr::null_mut::<
        vkd3d_string_buffer,
    >();
    let mut component_count: ::core::ffi::c_uint = 0;
    let mut src: [glsl_src; 1] = [glsl_src {
        str: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
    }; 1];
    let mut dst: glsl_dst = glsl_dst {
        vsir: ::core::ptr::null::<vsir_dst_operand>(),
        register_name: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
        mask: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
    };
    let mut mask: uint32_t = 0;
    mask = glsl_dst_init(&raw mut dst, r#gen, ins, (*ins).dst.offset(0isize));
    glsl_src_init(
        (&raw mut src as *mut glsl_src).offset(0isize),
        r#gen,
        (*ins).src.offset(0isize),
        mask,
    );
    src1 = vkd3d_string_buffer_get(&raw mut (*r#gen).string_buffers);
    src2 = vkd3d_string_buffer_get(&raw mut (*r#gen).string_buffers);
    shader_glsl_print_src(
        src1,
        r#gen,
        (*ins).src.offset(1isize),
        mask,
        vsir_data_type::VSIR_DATA_F32,
    );
    shader_glsl_print_src(
        src2,
        r#gen,
        (*ins).src.offset(2isize),
        mask,
        vsir_data_type::VSIR_DATA_F32,
    );
    component_count = vsir_write_mask_component_count(mask);
    if component_count > 1 as ::core::ffi::c_uint {
        shader_glsl_print_assignment_ext(
            r#gen,
            &raw mut dst,
            vsir_data_type::VSIR_DATA_F32,
            b"mix(%s, %s, bvec%u(%s))\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*src2).buffer) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*src1).buffer) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (component_count) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*crate::required(src[0usize].str)).buffer) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    } else {
        shader_glsl_print_assignment_ext(
            r#gen,
            &raw mut dst,
            vsir_data_type::VSIR_DATA_F32,
            b"mix(%s, %s, bool(%s))\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*src2).buffer) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*src1).buffer) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*crate::required(src[0usize].str)).buffer) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    vkd3d_string_buffer_release(&raw mut (*r#gen).string_buffers, src2);
    vkd3d_string_buffer_release(&raw mut (*r#gen).string_buffers, src1);
    glsl_src_cleanup(
        (&raw mut src as *mut glsl_src).offset(0isize),
        &raw mut (*r#gen).string_buffers,
    );
    glsl_dst_cleanup(&raw mut dst, &raw mut (*r#gen).string_buffers);
}
unsafe extern "C" fn shader_glsl_print_sysval_name(
    mut buffer: *mut vkd3d_string_buffer,
    mut r#gen: *mut vkd3d_glsl_generator,
    mut sysval: vkd3d_shader_sysval_semantic,
    mut idx: ::core::ffi::c_uint,
) {
    let mut version: *const vkd3d_shader_version = &raw mut (*(*r#gen).program)
        .shader_version;
    match sysval {
        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_POSITION => {
            if (*version).r#type.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_COMPUTE.0 {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"<unhandled sysval %#x>\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: (sysval.0) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
                vkd3d_glsl_compiler_error_(
                    r#gen,
                    vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                    b"shader_glsl_print_sysval_name\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Internal compiler error: Unhandled SV_POSITION in shader type #%x.\0"
                        .as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*version).r#type.0) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
            } else {
                if idx != 0 {
                    vkd3d_glsl_compiler_error_(
                        r#gen,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                        b"shader_glsl_print_sysval_name\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Internal compiler error: Unhandled SV_POSITION index %u.\0"
                            .as_ptr() as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                integer: (idx) as u32 as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                }
                if (*version).r#type.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL.0 {
                    vkd3d_string_buffer_printf(
                        buffer,
                        b"vec4(gl_FragCoord.xyz, 1.0 / gl_FragCoord.w)\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                } else {
                    vkd3d_string_buffer_printf(
                        buffer,
                        b"gl_Position\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
            }
        }
        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_VERTEX_ID => {
            if (*version).r#type.0 != vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX.0 {
                vkd3d_glsl_compiler_error_(
                    r#gen,
                    vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                    b"shader_glsl_print_sysval_name\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Internal compiler error: Unhandled SV_VERTEX_ID in shader type #%x.\0"
                        .as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*version).r#type.0) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
            }
            vkd3d_string_buffer_printf(
                buffer,
                b"intBitsToFloat(ivec4(gl_VertexID, 0, 0, 0))\0".as_ptr()
                    as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_INSTANCE_ID => {
            if (*version).r#type.0 != vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX.0 {
                vkd3d_glsl_compiler_error_(
                    r#gen,
                    vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                    b"shader_glsl_print_sysval_name\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Internal compiler error: Unhandled SV_INSTANCE_ID in shader type #%x.\0"
                        .as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*version).r#type.0) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
            }
            vkd3d_string_buffer_printf(
                buffer,
                b"intBitsToFloat(ivec4(gl_InstanceID, 0, 0, 0))\0".as_ptr()
                    as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_IS_FRONT_FACE => {
            if (*version).r#type.0 != vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL.0 {
                vkd3d_glsl_compiler_error_(
                    r#gen,
                    vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                    b"shader_glsl_print_sysval_name\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Internal compiler error: Unhandled SV_IS_FRONT_FACE in shader type #%x.\0"
                        .as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*version).r#type.0) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
            }
            vkd3d_string_buffer_printf(
                buffer,
                b"uintBitsToFloat(uvec4(gl_FrontFacing ? 0xffffffffu : 0u, 0u, 0u, 0u))\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_SAMPLE_INDEX => {
            if (*version).r#type.0 != vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL.0 {
                vkd3d_glsl_compiler_error_(
                    r#gen,
                    vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                    b"shader_glsl_print_sysval_name\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Internal compiler error: Unhandled SV_SAMPLE_INDEX in shader type #%x.\0"
                        .as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*version).r#type.0) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
            }
            vkd3d_string_buffer_printf(
                buffer,
                b"intBitsToFloat(ivec4(gl_SampleID, 0, 0, 0))\0".as_ptr()
                    as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_TARGET => {
            if (*version).r#type.0 != vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL.0 {
                vkd3d_glsl_compiler_error_(
                    r#gen,
                    vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                    b"shader_glsl_print_sysval_name\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Internal compiler error: Unhandled SV_TARGET in shader type #%x.\0"
                        .as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*version).r#type.0) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
            }
            vkd3d_string_buffer_printf(
                buffer,
                b"shader_out_%u\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (idx) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
        _ => {
            vkd3d_string_buffer_printf(
                buffer,
                b"<unhandled sysval %#x>\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (sysval.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            vkd3d_glsl_compiler_error_(
                r#gen,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                b"shader_glsl_print_sysval_name\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Internal compiler error: Unhandled system value %#x.\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (sysval.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
    };
}
unsafe extern "C" fn shader_glsl_shader_prologue(mut r#gen: *mut vkd3d_glsl_generator) {
    let mut signature: *const vsir_signature = &raw mut (*(*r#gen).program)
        .input_signature;
    let mut buffer: *mut vkd3d_string_buffer = (*r#gen).buffer;
    let mut e: *const vsir_signature_element = ::core::ptr::null::<
        vsir_signature_element,
    >();
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < (*signature).element_count {
        e = (*signature).elements.offset(i as isize);
        let mut j: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
        while j < (*e).register_count {
            shader_glsl_print_indent(buffer, (*r#gen).indent);
            vkd3d_string_buffer_printf(
                buffer,
                b"%s_in_%u[%u]\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*r#gen).prefix) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (i) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (j) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            shader_glsl_print_write_mask(buffer, (*e).mask as uint32_t);
            if (*e).sysval_semantic.0
                == vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_NONE.0
            {
                if (*e).target_location == SIGNATURE_TARGET_LOCATION_UNUSED {
                    break;
                }
                if (*r#gen).interstage_input {
                    vkd3d_string_buffer_printf(
                        buffer,
                        b" = shader_in.reg_%u\0".as_ptr() as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                integer: ((*e).target_location.wrapping_add(j)) as u32
                                    as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                    if !vkd3d_bound_range(
                        (*e).target_location as size_t,
                        (*e).register_count as size_t,
                        (*r#gen).limits.input_count as size_t,
                    ) {
                        vkd3d_glsl_compiler_error_(
                            r#gen,
                            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                            b"shader_glsl_shader_prologue\0".as_ptr()
                                as *const ::core::ffi::c_char,
                            b"Internal compiler error: Input element %u specifies %u inputs starting at target location %u, but only %u inputs are supported.\0"
                                .as_ptr() as *const ::core::ffi::c_char,
                            [
                                crate::c2rust_stable_varargs::Slot {
                                    integer: (i) as u32 as u64,
                                },
                                crate::c2rust_stable_varargs::Slot {
                                    integer: ((*e).register_count) as u32 as u64,
                                },
                                crate::c2rust_stable_varargs::Slot {
                                    integer: ((*e).target_location) as u32 as u64,
                                },
                                crate::c2rust_stable_varargs::Slot {
                                    integer: ((*r#gen).limits.input_count) as u32 as u64,
                                },
                            ]
                                .as_ptr(),
                        );
                    }
                } else {
                    's_95: {
                        match (*e).component_type {
                            vkd3d_shader_component_type::VKD3D_SHADER_COMPONENT_UINT => {
                                vkd3d_string_buffer_printf(
                                    buffer,
                                    b" = uintBitsToFloat(shader_in_%u[%u])\0".as_ptr()
                                        as *const ::core::ffi::c_char,
                                    [
                                        crate::c2rust_stable_varargs::Slot {
                                            integer: (i) as u32 as u64,
                                        },
                                        crate::c2rust_stable_varargs::Slot {
                                            integer: (j) as u32 as u64,
                                        },
                                    ]
                                        .as_ptr(),
                                );
                                break 's_95;
                            }
                            vkd3d_shader_component_type::VKD3D_SHADER_COMPONENT_INT => {
                                vkd3d_string_buffer_printf(
                                    buffer,
                                    b" = intBitsToFloat(shader_in_%u[%u])\0".as_ptr()
                                        as *const ::core::ffi::c_char,
                                    [
                                        crate::c2rust_stable_varargs::Slot {
                                            integer: (i) as u32 as u64,
                                        },
                                        crate::c2rust_stable_varargs::Slot {
                                            integer: (j) as u32 as u64,
                                        },
                                    ]
                                        .as_ptr(),
                                );
                                break 's_95;
                            }
                            vkd3d_shader_component_type::VKD3D_SHADER_COMPONENT_FLOAT => {}
                            _ => {
                                vkd3d_glsl_compiler_error_(
                                    r#gen,
                                    vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                                    b"shader_glsl_shader_prologue\0".as_ptr()
                                        as *const ::core::ffi::c_char,
                                    b"Internal compiler error: Unhandled input component type %#x.\0"
                                        .as_ptr() as *const ::core::ffi::c_char,
                                    [
                                        crate::c2rust_stable_varargs::Slot {
                                            integer: ((*e).component_type.0) as u32 as u64,
                                        },
                                    ]
                                        .as_ptr(),
                                );
                            }
                        }
                        vkd3d_string_buffer_printf(
                            buffer,
                            b" = shader_in_%u[%u]\0".as_ptr()
                                as *const ::core::ffi::c_char,
                            [
                                crate::c2rust_stable_varargs::Slot {
                                    integer: (i) as u32 as u64,
                                },
                                crate::c2rust_stable_varargs::Slot {
                                    integer: (j) as u32 as u64,
                                },
                            ]
                                .as_ptr(),
                        );
                    }
                }
            } else {
                vkd3d_string_buffer_printf(
                    buffer,
                    b" = \0".as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
                shader_glsl_print_sysval_name(
                    buffer,
                    r#gen,
                    (*e).sysval_semantic,
                    (*e).semantic_index,
                );
            }
            shader_glsl_print_write_mask(buffer, (*e).mask as uint32_t);
            vkd3d_string_buffer_printf(
                buffer,
                b";\n\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            j = j.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn shader_glsl_shader_epilogue(mut r#gen: *mut vkd3d_glsl_generator) {
    let mut signature: *const vsir_signature = &raw mut (*(*r#gen).program)
        .output_signature;
    let mut buffer: *mut vkd3d_string_buffer = (*r#gen).buffer;
    let mut e: *const vsir_signature_element = ::core::ptr::null::<
        vsir_signature_element,
    >();
    let mut r#type: vkd3d_shader_component_type = vkd3d_shader_component_type::VKD3D_SHADER_COMPONENT_VOID;
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < (*signature).element_count {
        e = (*signature).elements.offset(i as isize);
        's_14: {
            if !(!(*r#gen).interstage_output
                && (*e).sysval_semantic.0
                    != vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_TARGET.0)
            {
                r#type = (*e).component_type;
                shader_glsl_print_indent(buffer, (*r#gen).indent);
                if (*e).sysval_semantic.0
                    == vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_NONE.0
                {
                    if (*e).target_location == SIGNATURE_TARGET_LOCATION_UNUSED {
                        break 's_14;
                    } else if (*r#gen).interstage_output {
                        r#type = vkd3d_shader_component_type::VKD3D_SHADER_COMPONENT_FLOAT;
                        vkd3d_string_buffer_printf(
                            buffer,
                            b"shader_out.reg_%u\0".as_ptr()
                                as *const ::core::ffi::c_char,
                            [
                                crate::c2rust_stable_varargs::Slot {
                                    integer: ((*e).target_location) as u32 as u64,
                                },
                            ]
                                .as_ptr(),
                        );
                        if (*e).target_location >= (*r#gen).limits.output_count {
                            vkd3d_glsl_compiler_error_(
                                r#gen,
                                vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                                b"shader_glsl_shader_epilogue\0".as_ptr()
                                    as *const ::core::ffi::c_char,
                                b"Internal compiler error: Output element %u specifies target location %u, but only %u outputs are supported.\0"
                                    .as_ptr() as *const ::core::ffi::c_char,
                                [
                                    crate::c2rust_stable_varargs::Slot {
                                        integer: (i) as u32 as u64,
                                    },
                                    crate::c2rust_stable_varargs::Slot {
                                        integer: ((*e).target_location) as u32 as u64,
                                    },
                                    crate::c2rust_stable_varargs::Slot {
                                        integer: ((*r#gen).limits.output_count) as u32 as u64,
                                    },
                                ]
                                    .as_ptr(),
                            );
                        }
                    } else {
                        vkd3d_string_buffer_printf(
                            buffer,
                            b"<unhandled output %u>\0".as_ptr()
                                as *const ::core::ffi::c_char,
                            [
                                crate::c2rust_stable_varargs::Slot {
                                    integer: ((*e).target_location) as u32 as u64,
                                },
                            ]
                                .as_ptr(),
                        );
                        vkd3d_glsl_compiler_error_(
                            r#gen,
                            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                            b"shader_glsl_shader_epilogue\0".as_ptr()
                                as *const ::core::ffi::c_char,
                            b"Internal compiler error: Unhandled output.\0".as_ptr()
                                as *const ::core::ffi::c_char,
                            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                        );
                    }
                } else {
                    shader_glsl_print_sysval_name(
                        buffer,
                        r#gen,
                        (*e).sysval_semantic,
                        (*e).semantic_index,
                    );
                }
                shader_glsl_print_write_mask(buffer, (*e).mask as uint32_t);
                's_120: {
                    match r#type {
                        vkd3d_shader_component_type::VKD3D_SHADER_COMPONENT_UINT => {
                            vkd3d_string_buffer_printf(
                                buffer,
                                b" = floatBitsToUint(%s_out[%u])\0".as_ptr()
                                    as *const ::core::ffi::c_char,
                                [
                                    crate::c2rust_stable_varargs::Slot {
                                        pointer: ((*r#gen).prefix) as *const ::core::ffi::c_void,
                                    },
                                    crate::c2rust_stable_varargs::Slot {
                                        integer: (i) as u32 as u64,
                                    },
                                ]
                                    .as_ptr(),
                            );
                            break 's_120;
                        }
                        vkd3d_shader_component_type::VKD3D_SHADER_COMPONENT_INT => {
                            vkd3d_string_buffer_printf(
                                buffer,
                                b" = floatBitsToInt(%s_out[%u])\0".as_ptr()
                                    as *const ::core::ffi::c_char,
                                [
                                    crate::c2rust_stable_varargs::Slot {
                                        pointer: ((*r#gen).prefix) as *const ::core::ffi::c_void,
                                    },
                                    crate::c2rust_stable_varargs::Slot {
                                        integer: (i) as u32 as u64,
                                    },
                                ]
                                    .as_ptr(),
                            );
                            break 's_120;
                        }
                        vkd3d_shader_component_type::VKD3D_SHADER_COMPONENT_FLOAT => {}
                        _ => {
                            vkd3d_glsl_compiler_error_(
                                r#gen,
                                vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                                b"shader_glsl_shader_epilogue\0".as_ptr()
                                    as *const ::core::ffi::c_char,
                                b"Internal compiler error: Unhandled output component type %#x.\0"
                                    .as_ptr() as *const ::core::ffi::c_char,
                                [
                                    crate::c2rust_stable_varargs::Slot {
                                        integer: ((*e).component_type.0) as u32 as u64,
                                    },
                                ]
                                    .as_ptr(),
                            );
                        }
                    }
                    vkd3d_string_buffer_printf(
                        buffer,
                        b" = %s_out[%u]\0".as_ptr() as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                pointer: ((*r#gen).prefix) as *const ::core::ffi::c_void,
                            },
                            crate::c2rust_stable_varargs::Slot {
                                integer: (i) as u32 as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                }
                shader_glsl_print_write_mask(buffer, (*e).mask as uint32_t);
                vkd3d_string_buffer_printf(
                    buffer,
                    b";\n\0".as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
            }
        }
        i = i.wrapping_add(1);
    }
    if bitmap_is_set(
        &raw mut (*(*r#gen).program).io_dcls as *mut uint32_t,
        vsir_register_type::VSIR_REGISTER_SAMPLEMASK.0,
    ) {
        shader_glsl_print_indent(buffer, (*r#gen).indent);
        vkd3d_string_buffer_printf(
            (*r#gen).buffer,
            b"gl_SampleMask[0] = floatBitsToInt(o_mask);\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
}
unsafe extern "C" fn shader_glsl_ret(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut ins: *const vkd3d_shader_instruction,
) {
    shader_glsl_shader_epilogue(r#gen);
    shader_glsl_print_indent((*r#gen).buffer, (*r#gen).indent);
    vkd3d_string_buffer_printf(
        (*r#gen).buffer,
        b"return;\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
}
unsafe extern "C" fn shader_glsl_dcl_indexable_temp(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut ins: *const vkd3d_shader_instruction,
) {
    shader_glsl_print_indent((*r#gen).buffer, (*r#gen).indent);
    vkd3d_string_buffer_printf(
        (*r#gen).buffer,
        b"vec4 x%u[%u];\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: ((*ins).declaration.indexable_temp.register_idx) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: ((*ins).declaration.indexable_temp.register_size) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn shader_glsl_barrier(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut ins: *const vkd3d_shader_instruction,
) {
    let mut flags: uint32_t = (*ins).flags;
    if flags
        & vkd3d_shader_sync_flags::VKD3DSSF_GLOBAL_UAV.0 as ::core::ffi::c_int
            as uint32_t != 0
    {
        shader_glsl_print_indent((*r#gen).buffer, (*r#gen).indent);
        vkd3d_string_buffer_printf(
            (*r#gen).buffer,
            b"memoryBarrier();\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        flags
            &= !(vkd3d_shader_sync_flags::VKD3DSSF_GLOBAL_UAV.0 as ::core::ffi::c_int
                | vkd3d_shader_sync_flags::VKD3DSSF_THREAD_GROUP_UAV.0
                    as ::core::ffi::c_int
                | vkd3d_shader_sync_flags::VKD3DSSF_GROUP_SHARED_MEMORY.0
                    as ::core::ffi::c_int) as uint32_t;
    }
    if flags
        & vkd3d_shader_sync_flags::VKD3DSSF_THREAD_GROUP_UAV.0 as ::core::ffi::c_int
            as uint32_t != 0
    {
        shader_glsl_print_indent((*r#gen).buffer, (*r#gen).indent);
        vkd3d_string_buffer_printf(
            (*r#gen).buffer,
            b"groupMemoryBarrier();\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        flags
            &= !(vkd3d_shader_sync_flags::VKD3DSSF_THREAD_GROUP_UAV.0
                as ::core::ffi::c_int) as uint32_t;
    }
    if flags
        & vkd3d_shader_sync_flags::VKD3DSSF_GROUP_SHARED_MEMORY.0 as ::core::ffi::c_int
            as uint32_t != 0
    {
        shader_glsl_print_indent((*r#gen).buffer, (*r#gen).indent);
        vkd3d_string_buffer_printf(
            (*r#gen).buffer,
            b"memoryBarrierShared();\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        flags
            &= !(vkd3d_shader_sync_flags::VKD3DSSF_GROUP_SHARED_MEMORY.0
                as ::core::ffi::c_int) as uint32_t;
    }
    if flags
        & vkd3d_shader_sync_flags::VKD3DSSF_THREAD_GROUP.0 as ::core::ffi::c_int
            as uint32_t != 0
    {
        shader_glsl_print_indent((*r#gen).buffer, (*r#gen).indent);
        vkd3d_string_buffer_printf(
            (*r#gen).buffer,
            b"barrier();\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        flags
            &= !(vkd3d_shader_sync_flags::VKD3DSSF_THREAD_GROUP.0 as ::core::ffi::c_int)
                as uint32_t;
    }
    if flags != 0 {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
            b"shader_glsl_barrier\0".as_ptr() as *const ::core::ffi::c_char,
            b"Internal compiler error: Unhandled synchronisation flags %#x.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (flags) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    }
}
unsafe extern "C" fn vkd3d_glsl_handle_instruction(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut ins: *const vkd3d_shader_instruction,
) {
    (*r#gen).location = (*crate::required(ins)).location;
    match (*crate::required(ins)).opcode {
        vkd3d_shader_opcode::VSIR_OP_ABS => {
            shader_glsl_intrinsic(
                r#gen,
                ins,
                b"abs\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_ADD | vkd3d_shader_opcode::VSIR_OP_IADD => {
            shader_glsl_binop(r#gen, ins, b"+\0".as_ptr() as *const ::core::ffi::c_char);
        }
        vkd3d_shader_opcode::VSIR_OP_AND => {
            shader_glsl_binop(r#gen, ins, b"&\0".as_ptr() as *const ::core::ffi::c_char);
        }
        vkd3d_shader_opcode::VSIR_OP_ATOMIC_IADD => {
            shader_glsl_atomic(
                r#gen,
                ins,
                b"atomicAdd\0".as_ptr() as *const ::core::ffi::c_char,
                b"imageAtomicAdd\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_BREAK => {
            shader_glsl_break(r#gen);
        }
        vkd3d_shader_opcode::VSIR_OP_CASE => {
            shader_glsl_case(r#gen, ins);
        }
        vkd3d_shader_opcode::VSIR_OP_CONTINUE => {
            shader_glsl_continue(r#gen);
        }
        vkd3d_shader_opcode::VSIR_OP_COS => {
            shader_glsl_intrinsic(
                r#gen,
                ins,
                b"cos\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_COUNTBITS => {
            shader_glsl_intrinsic(
                r#gen,
                ins,
                b"bitCount\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_INDEXABLE_TEMP => {
            shader_glsl_dcl_indexable_temp(r#gen, ins);
        }
        vkd3d_shader_opcode::VSIR_OP_NOP => {}
        vkd3d_shader_opcode::VSIR_OP_DEFAULT => {
            shader_glsl_default(r#gen);
        }
        vkd3d_shader_opcode::VSIR_OP_DIV => {
            shader_glsl_binop(r#gen, ins, b"/\0".as_ptr() as *const ::core::ffi::c_char);
        }
        vkd3d_shader_opcode::VSIR_OP_DP2 => {
            shader_glsl_dot(
                r#gen,
                ins,
                vkd3d_write_mask_from_component_count(2 as ::core::ffi::c_uint)
                    as uint32_t,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DP3 => {
            shader_glsl_dot(
                r#gen,
                ins,
                vkd3d_write_mask_from_component_count(3 as ::core::ffi::c_uint)
                    as uint32_t,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DP4 => {
            shader_glsl_dot(r#gen, ins, VKD3DSP_WRITEMASK_ALL as uint32_t);
        }
        vkd3d_shader_opcode::VSIR_OP_DSX => {
            shader_glsl_intrinsic(
                r#gen,
                ins,
                b"dFdx\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DSY => {
            shader_glsl_intrinsic(
                r#gen,
                ins,
                b"dFdy\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_ELSE => {
            shader_glsl_else(r#gen, ins);
        }
        vkd3d_shader_opcode::VSIR_OP_ENDIF
        | vkd3d_shader_opcode::VSIR_OP_ENDLOOP
        | vkd3d_shader_opcode::VSIR_OP_ENDSWITCH => {
            shader_glsl_end_block(r#gen);
        }
        vkd3d_shader_opcode::VSIR_OP_EQO | vkd3d_shader_opcode::VSIR_OP_IEQ => {
            shader_glsl_relop(
                r#gen,
                ins,
                b"==\0".as_ptr() as *const ::core::ffi::c_char,
                b"equal\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_EXP => {
            shader_glsl_intrinsic(
                r#gen,
                ins,
                b"exp2\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_FIRSTBIT_LO => {
            shader_glsl_intrinsic(
                r#gen,
                ins,
                b"findLSB\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_FRC => {
            shader_glsl_intrinsic(
                r#gen,
                ins,
                b"fract\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_FTOI => {
            shader_glsl_cast(
                r#gen,
                ins,
                b"int\0".as_ptr() as *const ::core::ffi::c_char,
                b"ivec\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_FTOU => {
            shader_glsl_cast(
                r#gen,
                ins,
                b"uint\0".as_ptr() as *const ::core::ffi::c_char,
                b"uvec\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_GATHER4
        | vkd3d_shader_opcode::VSIR_OP_GATHER4_PO
        | vkd3d_shader_opcode::VSIR_OP_SAMPLE
        | vkd3d_shader_opcode::VSIR_OP_SAMPLE_B
        | vkd3d_shader_opcode::VSIR_OP_SAMPLE_C
        | vkd3d_shader_opcode::VSIR_OP_SAMPLE_C_LZ
        | vkd3d_shader_opcode::VSIR_OP_SAMPLE_GRAD
        | vkd3d_shader_opcode::VSIR_OP_SAMPLE_LOD => {
            shader_glsl_sample(r#gen, ins);
        }
        vkd3d_shader_opcode::VSIR_OP_GEO
        | vkd3d_shader_opcode::VSIR_OP_IGE
        | vkd3d_shader_opcode::VSIR_OP_UGE => {
            shader_glsl_relop(
                r#gen,
                ins,
                b">=\0".as_ptr() as *const ::core::ffi::c_char,
                b"greaterThanEqual\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_IF => {
            shader_glsl_if(r#gen, ins);
        }
        vkd3d_shader_opcode::VSIR_OP_ILOG2 | vkd3d_shader_opcode::VSIR_OP_ULOG2 => {
            shader_glsl_intrinsic(
                r#gen,
                ins,
                b"findMSB\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_CMP_EXCH => {
            shader_glsl_atomic(
                r#gen,
                ins,
                b"atomicCompSwap\0".as_ptr() as *const ::core::ffi::c_char,
                b"imageAtomicCompSwap\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_MAD => {
            shader_glsl_intrinsic(
                r#gen,
                ins,
                b"fma\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_ILT
        | vkd3d_shader_opcode::VSIR_OP_LTO
        | vkd3d_shader_opcode::VSIR_OP_ULT => {
            shader_glsl_relop(
                r#gen,
                ins,
                b"<\0".as_ptr() as *const ::core::ffi::c_char,
                b"lessThan\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_IMAX
        | vkd3d_shader_opcode::VSIR_OP_MAX
        | vkd3d_shader_opcode::VSIR_OP_UMAX => {
            shader_glsl_intrinsic(
                r#gen,
                ins,
                b"max\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_MIN | vkd3d_shader_opcode::VSIR_OP_UMIN => {
            shader_glsl_intrinsic(
                r#gen,
                ins,
                b"min\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_IMUL_LOW => {
            shader_glsl_binop(r#gen, ins, b"*\0".as_ptr() as *const ::core::ffi::c_char);
        }
        vkd3d_shader_opcode::VSIR_OP_INE | vkd3d_shader_opcode::VSIR_OP_NEU => {
            shader_glsl_relop(
                r#gen,
                ins,
                b"!=\0".as_ptr() as *const ::core::ffi::c_char,
                b"notEqual\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_INEG | vkd3d_shader_opcode::VSIR_OP_NEG => {
            shader_glsl_unary_op(
                r#gen,
                ins,
                b"-\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_ISHL => {
            shader_glsl_binop(
                r#gen,
                ins,
                b"<<\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_ISHR | vkd3d_shader_opcode::VSIR_OP_USHR => {
            shader_glsl_binop(
                r#gen,
                ins,
                b">>\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_ITOF | vkd3d_shader_opcode::VSIR_OP_UTOF => {
            shader_glsl_cast(
                r#gen,
                ins,
                b"float\0".as_ptr() as *const ::core::ffi::c_char,
                b"vec\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_LD | vkd3d_shader_opcode::VSIR_OP_LD2DMS => {
            shader_glsl_ld(r#gen, ins);
        }
        vkd3d_shader_opcode::VSIR_OP_LD_RAW
        | vkd3d_shader_opcode::VSIR_OP_LD_STRUCTURED => {
            shader_glsl_load_raw_structured(r#gen, ins);
        }
        vkd3d_shader_opcode::VSIR_OP_LD_UAV_TYPED => {
            shader_glsl_load_uav_typed(r#gen, ins);
        }
        vkd3d_shader_opcode::VSIR_OP_LOG => {
            shader_glsl_intrinsic(
                r#gen,
                ins,
                b"log2\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_LOOP => {
            shader_glsl_loop(r#gen);
        }
        vkd3d_shader_opcode::VSIR_OP_MOV => {
            shader_glsl_mov(r#gen, ins);
        }
        vkd3d_shader_opcode::VSIR_OP_MOVC => {
            shader_glsl_movc(r#gen, ins);
        }
        vkd3d_shader_opcode::VSIR_OP_MUL => {
            shader_glsl_binop(r#gen, ins, b"*\0".as_ptr() as *const ::core::ffi::c_char);
        }
        vkd3d_shader_opcode::VSIR_OP_NOT => {
            shader_glsl_unary_op(
                r#gen,
                ins,
                b"~\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_OR => {
            shader_glsl_binop(r#gen, ins, b"|\0".as_ptr() as *const ::core::ffi::c_char);
        }
        vkd3d_shader_opcode::VSIR_OP_RET => {
            shader_glsl_ret(r#gen, ins);
        }
        vkd3d_shader_opcode::VSIR_OP_ROUND_NE => {
            shader_glsl_intrinsic(
                r#gen,
                ins,
                b"roundEven\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_ROUND_NI => {
            shader_glsl_intrinsic(
                r#gen,
                ins,
                b"floor\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_ROUND_PI => {
            shader_glsl_intrinsic(
                r#gen,
                ins,
                b"ceil\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_ROUND_Z => {
            shader_glsl_intrinsic(
                r#gen,
                ins,
                b"trunc\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_RSQ => {
            shader_glsl_intrinsic(
                r#gen,
                ins,
                b"inversesqrt\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_SATURATE => {
            shader_glsl_saturate(r#gen, ins);
        }
        vkd3d_shader_opcode::VSIR_OP_SIN => {
            shader_glsl_intrinsic(
                r#gen,
                ins,
                b"sin\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_SQRT => {
            shader_glsl_intrinsic(
                r#gen,
                ins,
                b"sqrt\0".as_ptr() as *const ::core::ffi::c_char,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_STORE_RAW
        | vkd3d_shader_opcode::VSIR_OP_STORE_STRUCTURED => {
            shader_glsl_store_raw_structured(r#gen, ins);
        }
        vkd3d_shader_opcode::VSIR_OP_STORE_UAV_TYPED => {
            shader_glsl_store_uav_typed(r#gen, ins);
        }
        vkd3d_shader_opcode::VSIR_OP_SWITCH => {
            shader_glsl_switch(r#gen, ins);
        }
        vkd3d_shader_opcode::VSIR_OP_SYNC => {
            shader_glsl_barrier(r#gen, ins);
        }
        vkd3d_shader_opcode::VSIR_OP_UDIV_SIMPLE => {
            shader_glsl_binop(r#gen, ins, b"/\0".as_ptr() as *const ::core::ffi::c_char);
        }
        vkd3d_shader_opcode::VSIR_OP_UREM => {
            shader_glsl_binop(r#gen, ins, b"%\0".as_ptr() as *const ::core::ffi::c_char);
        }
        vkd3d_shader_opcode::VSIR_OP_XOR => {
            shader_glsl_binop(r#gen, ins, b"^\0".as_ptr() as *const ::core::ffi::c_char);
        }
        _ => {
            shader_glsl_unhandled(r#gen, ins);
        }
    };
}
unsafe extern "C" fn shader_glsl_check_shader_visibility(
    mut r#gen: *const vkd3d_glsl_generator,
    mut visibility: vkd3d_shader_visibility,
) -> bool {
    let mut t: vkd3d_shader_type = (*(*r#gen).program).shader_version.r#type;
    match visibility {
        vkd3d_shader_visibility::VKD3D_SHADER_VISIBILITY_ALL => return r#true != 0,
        vkd3d_shader_visibility::VKD3D_SHADER_VISIBILITY_VERTEX => {
            return t.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX.0;
        }
        vkd3d_shader_visibility::VKD3D_SHADER_VISIBILITY_HULL => {
            return t.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_HULL.0;
        }
        vkd3d_shader_visibility::VKD3D_SHADER_VISIBILITY_DOMAIN => {
            return t.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_DOMAIN.0;
        }
        vkd3d_shader_visibility::VKD3D_SHADER_VISIBILITY_GEOMETRY => {
            return t.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_GEOMETRY.0;
        }
        vkd3d_shader_visibility::VKD3D_SHADER_VISIBILITY_PIXEL => {
            return t.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL.0;
        }
        vkd3d_shader_visibility::VKD3D_SHADER_VISIBILITY_COMPUTE => {
            return t.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_COMPUTE.0;
        }
        _ => {
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"shader_glsl_check_shader_visibility\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Invalid shader visibility %#x.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (visibility.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            return r#false != 0;
        }
    };
}
unsafe extern "C" fn shader_glsl_get_uav_binding(
    mut r#gen: *const vkd3d_glsl_generator,
    mut register_space: ::core::ffi::c_uint,
    mut register_idx: ::core::ffi::c_uint,
    mut resource_type: vkd3d_shader_resource_type,
    mut binding_idx: *mut ::core::ffi::c_uint,
) -> bool {
    let mut interface_info: *const vkd3d_shader_interface_info = (*r#gen).interface_info;
    let mut binding: *const vkd3d_shader_resource_binding = ::core::ptr::null::<
        vkd3d_shader_resource_binding,
    >();
    let mut resource_type_flag: vkd3d_shader_binding_flag = vkd3d_shader_binding_flag(0);
    let mut i: ::core::ffi::c_uint = 0;
    if interface_info.is_null() {
        return r#false != 0;
    }
    resource_type_flag = vkd3d_shader_binding_flag(
        (if resource_type.0 == vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_BUFFER.0
        {
            vkd3d_shader_binding_flag::VKD3D_SHADER_BINDING_FLAG_BUFFER.0
                as ::core::ffi::c_int
        } else {
            vkd3d_shader_binding_flag::VKD3D_SHADER_BINDING_FLAG_IMAGE.0
                as ::core::ffi::c_int
        }) as ::core::ffi::c_uint,
    );
    i = 0 as ::core::ffi::c_uint;
    while i < (*interface_info).binding_count {
        binding = (*interface_info).bindings.offset(i as isize);
        if (*binding).r#type.0
            == vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_UAV.0
        {
            if (*binding).register_space == register_space {
                if (*binding).register_index == register_idx {
                    if shader_glsl_check_shader_visibility(
                        r#gen,
                        (*binding).shader_visibility,
                    ) {
                        if (*binding).flags & resource_type_flag.0 != 0 {
                            *binding_idx = i;
                            return r#true != 0;
                        }
                    }
                }
            }
        }
        i = i.wrapping_add(1);
    }
    return r#false != 0;
}
unsafe extern "C" fn shader_glsl_generate_uav_declaration(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut uav: *const vsir_descriptor,
) {
    let mut resource_type_info: *const glsl_resource_type_info = ::core::ptr::null::<
        glsl_resource_type_info,
    >();
    let mut image_type_prefix: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut image_type: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut read_format: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut binding: *const vkd3d_shader_descriptor_binding = ::core::ptr::null::<
        vkd3d_shader_descriptor_binding,
    >();
    let mut offset: *const vkd3d_shader_descriptor_offset = ::core::ptr::null::<
        vkd3d_shader_descriptor_offset,
    >();
    let mut buffer: *mut vkd3d_string_buffer = (*r#gen).buffer;
    let mut binding_idx: ::core::ffi::c_uint = 0;
    if (*uav).count != 1 as ::core::ffi::c_uint {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_UNSUPPORTED,
            b"shader_glsl_generate_uav_declaration\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"UAV %u has unsupported descriptor array size %u.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*uav).register_id) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*uav).count) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return;
    }
    if !shader_glsl_get_uav_binding(
        r#gen,
        (*uav).register_space,
        (*uav).register_index,
        (*uav).resource_type,
        &raw mut binding_idx,
    ) {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_BINDING_NOT_FOUND,
            b"shader_glsl_generate_uav_declaration\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"No descriptor binding specified for UAV %u.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*uav).register_id) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return;
    }
    binding = &raw const (*(*(*r#gen).interface_info)
        .bindings
        .offset(binding_idx as isize))
        .binding;
    if (*binding).set != 0 as ::core::ffi::c_uint {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_BINDING_NOT_FOUND,
            b"shader_glsl_generate_uav_declaration\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Unsupported binding set %u specified for UAV %u.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*binding).set) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*uav).register_id) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return;
    }
    if (*binding).count != 1 as ::core::ffi::c_uint {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_BINDING_NOT_FOUND,
            b"shader_glsl_generate_uav_declaration\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Unsupported binding count %u specified for UAV %u.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*binding).count) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*uav).register_id) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return;
    }
    if !(*r#gen).offset_info.is_null()
        && !(*(*r#gen).offset_info).binding_offsets.is_null()
    {
        offset = (*(*r#gen).offset_info).binding_offsets.offset(binding_idx as isize);
        if (*offset).static_offset != 0
            || (*offset).dynamic_offset_index != !(0 as ::core::ffi::c_uint)
        {
            vkd3d_glsl_compiler_error_(
                r#gen,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                b"shader_glsl_generate_uav_declaration\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Internal compiler error: Unhandled descriptor offset specified for UAV %u.\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*uav).register_id) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            return;
        }
    }
    resource_type_info = shader_glsl_get_resource_type_info((*uav).resource_type);
    if !resource_type_info.is_null() {
        image_type = (*crate::required(resource_type_info)).type_suffix;
    } else {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
            b"shader_glsl_generate_uav_declaration\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Internal compiler error: Unhandled UAV type %#x.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*uav).resource_type.0) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        image_type = b"<unhandled image type>\0".as_ptr() as *const ::core::ffi::c_char;
    }
    's_158: {
        match (*uav).resource_data_type {
            vsir_data_type::VSIR_DATA_I32 => {
                image_type_prefix = b"i\0".as_ptr() as *const ::core::ffi::c_char;
                read_format = b"r32i\0".as_ptr() as *const ::core::ffi::c_char;
                break 's_158;
            }
            vsir_data_type::VSIR_DATA_U32 => {
                image_type_prefix = b"u\0".as_ptr() as *const ::core::ffi::c_char;
                read_format = b"r32ui\0".as_ptr() as *const ::core::ffi::c_char;
                break 's_158;
            }
            vsir_data_type::VSIR_DATA_F32
            | vsir_data_type::VSIR_DATA_SNORM
            | vsir_data_type::VSIR_DATA_UNORM => {}
            _ => {
                vkd3d_glsl_compiler_error_(
                    r#gen,
                    vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                    b"shader_glsl_generate_uav_declaration\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Internal compiler error: Unhandled data type \"%s\" (%#x) for UAV %u.\0"
                        .as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (vsir_data_type_get_name(
                                (*uav).resource_data_type,
                                b"<unknown>\0".as_ptr() as *const ::core::ffi::c_char,
                            )) as *const ::core::ffi::c_void,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*uav).resource_data_type.0) as u32 as u64,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*uav).register_id) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
            }
        }
        image_type_prefix = b"\0".as_ptr() as *const ::core::ffi::c_char;
        read_format = b"r32f\0".as_ptr() as *const ::core::ffi::c_char;
    }
    vkd3d_string_buffer_printf(
        buffer,
        b"layout(binding = %u\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: ((*binding).binding) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    if (*uav).flags
        & vkd3d_shader_descriptor_info_flag::VKD3D_SHADER_DESCRIPTOR_INFO_FLAG_UAV_READ.0
        != 0
    {
        vkd3d_string_buffer_printf(
            buffer,
            b", %s) \0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (read_format) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    } else {
        vkd3d_string_buffer_printf(
            buffer,
            b") writeonly \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    vkd3d_string_buffer_printf(
        buffer,
        b"uniform %simage%s \0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (image_type_prefix) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (image_type) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    shader_glsl_print_image_name(
        buffer,
        r#gen,
        (*uav).register_index,
        (*uav).register_space,
    );
    vkd3d_string_buffer_printf(
        buffer,
        b";\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
}
unsafe extern "C" fn shader_glsl_get_cbv_binding(
    mut r#gen: *const vkd3d_glsl_generator,
    mut register_space: ::core::ffi::c_uint,
    mut register_idx: ::core::ffi::c_uint,
    mut binding_idx: *mut ::core::ffi::c_uint,
) -> bool {
    let mut interface_info: *const vkd3d_shader_interface_info = (*r#gen).interface_info;
    let mut binding: *const vkd3d_shader_resource_binding = ::core::ptr::null::<
        vkd3d_shader_resource_binding,
    >();
    let mut i: ::core::ffi::c_uint = 0;
    if interface_info.is_null() {
        return r#false != 0;
    }
    i = 0 as ::core::ffi::c_uint;
    while i < (*interface_info).binding_count {
        binding = (*interface_info).bindings.offset(i as isize);
        if (*binding).r#type.0
            == vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_CBV.0
        {
            if (*binding).register_space == register_space {
                if (*binding).register_index == register_idx {
                    if shader_glsl_check_shader_visibility(
                        r#gen,
                        (*binding).shader_visibility,
                    ) {
                        if (*binding).flags
                            & vkd3d_shader_binding_flag::VKD3D_SHADER_BINDING_FLAG_BUFFER
                                .0 != 0
                        {
                            *binding_idx = i;
                            return r#true != 0;
                        }
                    }
                }
            }
        }
        i = i.wrapping_add(1);
    }
    return r#false != 0;
}
unsafe extern "C" fn shader_glsl_generate_cbv_declaration(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut cbv: *const vsir_descriptor,
) {
    let mut binding: *const vkd3d_shader_descriptor_binding = ::core::ptr::null::<
        vkd3d_shader_descriptor_binding,
    >();
    let mut offset: *const vkd3d_shader_descriptor_offset = ::core::ptr::null::<
        vkd3d_shader_descriptor_offset,
    >();
    let mut buffer: *mut vkd3d_string_buffer = (*r#gen).buffer;
    let mut prefix: *const ::core::ffi::c_char = (*r#gen).prefix;
    let mut binding_idx: ::core::ffi::c_uint = 0;
    let mut size: size_t = 0;
    if (*cbv).count != 1 as ::core::ffi::c_uint {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_UNSUPPORTED,
            b"shader_glsl_generate_cbv_declaration\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Constant buffer %u has unsupported descriptor array size %u.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*cbv).register_id) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*cbv).count) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return;
    }
    if !shader_glsl_get_cbv_binding(
        r#gen,
        (*cbv).register_space,
        (*cbv).register_index,
        &raw mut binding_idx,
    ) {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_BINDING_NOT_FOUND,
            b"shader_glsl_generate_cbv_declaration\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"No descriptor binding specified for constant buffer %u.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*cbv).register_id) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return;
    }
    binding = &raw const (*(*(*r#gen).interface_info)
        .bindings
        .offset(binding_idx as isize))
        .binding;
    if (*binding).set != 0 as ::core::ffi::c_uint {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_BINDING_NOT_FOUND,
            b"shader_glsl_generate_cbv_declaration\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Unsupported binding set %u specified for constant buffer %u.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*binding).set) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*cbv).register_id) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return;
    }
    if (*binding).count != 1 as ::core::ffi::c_uint {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_BINDING_NOT_FOUND,
            b"shader_glsl_generate_cbv_declaration\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Unsupported binding count %u specified for constant buffer %u.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*binding).count) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*cbv).register_id) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return;
    }
    if !(*r#gen).offset_info.is_null()
        && !(*(*r#gen).offset_info).binding_offsets.is_null()
    {
        offset = (*(*r#gen).offset_info).binding_offsets.offset(binding_idx as isize);
        if (*offset).static_offset != 0
            || (*offset).dynamic_offset_index != !(0 as ::core::ffi::c_uint)
        {
            vkd3d_glsl_compiler_error_(
                r#gen,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                b"shader_glsl_generate_cbv_declaration\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Internal compiler error: Unhandled descriptor offset specified for constant buffer %u.\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*cbv).register_id) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            return;
        }
    }
    size = align(
        (*cbv).buffer_size as uint64_t,
        (VKD3D_VEC4_SIZE as size_t).wrapping_mul(::core::mem::size_of::<uint32_t>()),
    ) as size_t;
    size = (size as ::core::ffi::c_ulong)
        .wrapping_div(
            (VKD3D_VEC4_SIZE as usize).wrapping_mul(::core::mem::size_of::<uint32_t>())
                as ::core::ffi::c_ulong,
        ) as size_t;
    vkd3d_string_buffer_printf(
        buffer,
        b"layout(std140, binding = %u) uniform block_%s_cb_%u { vec4 %s_cb_%u[%zu]; };\n\0"
            .as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: ((*binding).binding) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (prefix) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: ((*cbv).register_id) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (prefix) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: ((*cbv).register_id) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: (size) as u64,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn shader_glsl_get_combined_sampler_binding(
    mut r#gen: *const vkd3d_glsl_generator,
    mut crs: *const vkd3d_shader_combined_resource_sampler_info,
    mut resource_type: vkd3d_shader_resource_type,
    mut binding_idx: *mut ::core::ffi::c_uint,
) -> bool {
    let mut interface_info: *const vkd3d_shader_interface_info = (*r#gen).interface_info;
    let mut s: *const vkd3d_shader_combined_resource_sampler = ::core::ptr::null::<
        vkd3d_shader_combined_resource_sampler,
    >();
    let mut resource_type_flag: vkd3d_shader_binding_flag = vkd3d_shader_binding_flag(0);
    let mut i: ::core::ffi::c_uint = 0;
    if interface_info.is_null() {
        return r#false != 0;
    }
    resource_type_flag = vkd3d_shader_binding_flag(
        (if resource_type.0 == vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_BUFFER.0
        {
            vkd3d_shader_binding_flag::VKD3D_SHADER_BINDING_FLAG_BUFFER.0
                as ::core::ffi::c_int
        } else {
            vkd3d_shader_binding_flag::VKD3D_SHADER_BINDING_FLAG_IMAGE.0
                as ::core::ffi::c_int
        }) as ::core::ffi::c_uint,
    );
    i = 0 as ::core::ffi::c_uint;
    while i < (*interface_info).combined_sampler_count {
        s = (*interface_info).combined_samplers.offset(i as isize);
        's_22: {
            if (*s).resource_space == (*crs).resource_space {
                if (*s).resource_index == (*crs).resource_index {
                    if (*crs).sampler_index != VKD3D_SHADER_DUMMY_SAMPLER_INDEX {
                        if (*s).sampler_space != (*crs).sampler_space {
                            break 's_22;
                        } else if (*s).sampler_index != (*crs).sampler_index {
                            break 's_22;
                        }
                    }
                    if shader_glsl_check_shader_visibility(
                        r#gen,
                        (*s).shader_visibility,
                    ) {
                        if (*s).flags & resource_type_flag.0 != 0 {
                            *binding_idx = i;
                            return r#true != 0;
                        }
                    }
                }
            }
        }
        i = i.wrapping_add(1);
    }
    return r#false != 0;
}
unsafe extern "C" fn shader_glsl_generate_sampler_declaration(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut crs: *const vkd3d_shader_combined_resource_sampler_info,
) {
    let mut resource_type_info: *const glsl_resource_type_info = ::core::ptr::null::<
        glsl_resource_type_info,
    >();
    let mut binding: *const vkd3d_shader_descriptor_binding = ::core::ptr::null::<
        vkd3d_shader_descriptor_binding,
    >();
    let mut buffer: *mut vkd3d_string_buffer = (*r#gen).buffer;
    let mut sampler_type: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut sampler_type_prefix: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut resource_type: vkd3d_shader_resource_type = vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_NONE;
    let mut sampler: *const vsir_descriptor = ::core::ptr::null::<vsir_descriptor>();
    let mut srv: *const vsir_descriptor = ::core::ptr::null::<vsir_descriptor>();
    let mut binding_idx: ::core::ffi::c_uint = 0;
    let mut shadow: bool = r#false != 0;
    if (*crs).sampler_index != VKD3D_SHADER_DUMMY_SAMPLER_INDEX {
        sampler = shader_glsl_get_descriptor(
            r#gen,
            vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_SAMPLER,
            (*crs).sampler_index,
            (*crs).sampler_space,
        );
        if sampler.is_null() {
            vkd3d_glsl_compiler_error_(
                r#gen,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                b"shader_glsl_generate_sampler_declaration\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Internal compiler error: No descriptor found for sampler %u, space %u.\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*crs).sampler_index) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*crs).sampler_space) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            return;
        }
        shadow = (*crate::required(sampler)).flags
            & vkd3d_shader_descriptor_info_flag::VKD3D_SHADER_DESCRIPTOR_INFO_FLAG_SAMPLER_COMPARISON_MODE
                .0 != 0;
    }
    srv = shader_glsl_get_descriptor(
        r#gen,
        vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_SRV,
        (*crs).resource_index,
        (*crs).resource_space,
    );
    if srv.is_null() {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
            b"shader_glsl_generate_sampler_declaration\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Internal compiler error: No descriptor found for resource %u, space %u.\0"
                .as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*crs).resource_index) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*crs).resource_space) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return;
    }
    resource_type = (*crate::required(srv)).resource_type;
    if (*crate::required(srv)).sample_count == 1 as ::core::ffi::c_uint {
        if resource_type.0
            == vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_2DMS.0
        {
            resource_type = vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_2D;
        } else if resource_type.0
            == vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_2DMSARRAY.0
        {
            resource_type = vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_2DARRAY;
        }
    }
    resource_type_info = shader_glsl_get_resource_type_info(resource_type);
    if !resource_type_info.is_null() {
        sampler_type = (*crate::required(resource_type_info)).type_suffix;
        if shadow as ::core::ffi::c_int != 0 && !(*crate::required(resource_type_info)).shadow {
            vkd3d_glsl_compiler_error_(
                r#gen,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_UNSUPPORTED,
                b"shader_glsl_generate_sampler_declaration\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Comparison samplers are not supported with resource type %#x.\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (resource_type.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
    } else {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
            b"shader_glsl_generate_sampler_declaration\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Internal compiler error: Unhandled resource type %#x for combined resource/sampler for resource %u, space %u and sampler %u, space %u.\0"
                .as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (resource_type.0) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*crs).resource_index) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*crs).resource_space) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*crs).sampler_index) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*crs).sampler_space) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        sampler_type = b"<unhandled sampler type>\0".as_ptr()
            as *const ::core::ffi::c_char;
    }
    match (*crate::required(srv)).resource_data_type {
        vsir_data_type::VSIR_DATA_F32
        | vsir_data_type::VSIR_DATA_SNORM
        | vsir_data_type::VSIR_DATA_UNORM => {
            sampler_type_prefix = b"\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vsir_data_type::VSIR_DATA_I32 => {
            sampler_type_prefix = b"i\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vsir_data_type::VSIR_DATA_U32 => {
            sampler_type_prefix = b"u\0".as_ptr() as *const ::core::ffi::c_char;
        }
        _ => {
            vkd3d_glsl_compiler_error_(
                r#gen,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                b"shader_glsl_generate_sampler_declaration\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Internal compiler error: Unhandled data type \"%s\" (%#x) for combined resource/sampler for resource %u, space %u and sampler %u, space %u.\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (vsir_data_type_get_name(
                            (*crate::required(srv)).resource_data_type,
                            b"<unknown>\0".as_ptr() as *const ::core::ffi::c_char,
                        )) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*crate::required(srv)).resource_data_type.0) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*crs).resource_index) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*crs).resource_space) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*crs).sampler_index) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*crs).sampler_space) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            sampler_type_prefix = b"\0".as_ptr() as *const ::core::ffi::c_char;
        }
    }
    if !shader_glsl_get_combined_sampler_binding(
        r#gen,
        crs,
        resource_type,
        &raw mut binding_idx,
    ) {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_BINDING_NOT_FOUND,
            b"shader_glsl_generate_sampler_declaration\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"No descriptor binding specified for combined resource/sampler for resource %u, space %u and sampler %u, space %u.\0"
                .as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*crs).resource_index) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*crs).resource_space) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*crs).sampler_index) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*crs).sampler_space) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return;
    }
    binding = &raw const (*(*(*r#gen).interface_info)
        .combined_samplers
        .offset(binding_idx as isize))
        .binding;
    if (*binding).set != 0 as ::core::ffi::c_uint {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_BINDING_NOT_FOUND,
            b"shader_glsl_generate_sampler_declaration\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Unsupported binding set %u specified for combined resource/sampler for resource %u, space %u and sampler %u, space %u.\0"
                .as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*binding).set) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*crs).resource_index) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*crs).resource_space) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*crs).sampler_index) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*crs).sampler_space) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return;
    }
    if (*binding).count != 1 as ::core::ffi::c_uint {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_BINDING_NOT_FOUND,
            b"shader_glsl_generate_sampler_declaration\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Unsupported binding count %u specified for combined resource/sampler for resource %u, space %u and sampler %u, space %u.\0"
                .as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*binding).count) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*crs).resource_index) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*crs).resource_space) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*crs).sampler_index) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*crs).sampler_space) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return;
    }
    vkd3d_string_buffer_printf(
        buffer,
        b"layout(binding = %u) uniform %ssampler%s%s \0".as_ptr()
            as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: ((*binding).binding) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (sampler_type_prefix) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (sampler_type) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (if shadow as ::core::ffi::c_int != 0 {
                    b"Shadow\0".as_ptr() as *const ::core::ffi::c_char
                } else {
                    b"\0".as_ptr() as *const ::core::ffi::c_char
                }) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    shader_glsl_print_combined_sampler_name(
        buffer,
        r#gen,
        (*crs).resource_index,
        (*crs).resource_space,
        (*crs).sampler_index,
        (*crs).sampler_space,
    );
    vkd3d_string_buffer_printf(
        buffer,
        b";\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
}
unsafe extern "C" fn shader_glsl_generate_tgsm_declaration(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut t: *mut vsir_tgsm,
) {
    let mut buffer: *mut vkd3d_string_buffer = (*r#gen).buffer;
    vkd3d_string_buffer_printf(
        buffer,
        b"shared uint \0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    shader_glsl_print_tgsm_name(buffer, r#gen, (*t).id);
    vkd3d_string_buffer_printf(
        buffer,
        b"[%zu];\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: ((*t).byte_count.wrapping_div(4 as size_t)) as u64,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn shader_glsl_generate_descriptor_declarations(
    mut r#gen: *mut vkd3d_glsl_generator,
) {
    let mut sampler_info: *const vkd3d_shader_scan_combined_resource_sampler_info = (*r#gen)
        .combined_sampler_info;
    let mut descriptors: *const vsir_descriptor_info = &raw mut (*(*r#gen).program)
        .descriptors;
    let mut program: *const vsir_program = (*r#gen).program;
    let mut descriptor: *const vsir_descriptor = ::core::ptr::null::<vsir_descriptor>();
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while (i as size_t) < (*descriptors).count {
        descriptor = (*descriptors).descriptors.offset(i as isize);
        match (*descriptor).r#type {
            vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_SRV
            | vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_SAMPLER => {}
            vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_UAV => {
                shader_glsl_generate_uav_declaration(r#gen, descriptor);
            }
            vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_CBV => {
                shader_glsl_generate_cbv_declaration(r#gen, descriptor);
            }
            _ => {
                vkd3d_string_buffer_printf(
                    (*r#gen).buffer,
                    b"/* <unhandled descriptor type %#x> */\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*descriptor).r#type.0) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
                vkd3d_glsl_compiler_error_(
                    r#gen,
                    vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                    b"shader_glsl_generate_descriptor_declarations\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Internal compiler error: Unhandled descriptor type %#x.\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*descriptor).r#type.0) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
            }
        }
        i = i.wrapping_add(1);
    }
    i = 0 as ::core::ffi::c_uint;
    while i < (*sampler_info).combined_sampler_count {
        shader_glsl_generate_sampler_declaration(
            r#gen,
            (*sampler_info).combined_samplers.offset(i as isize),
        );
        i = i.wrapping_add(1);
    }
    i = 0 as ::core::ffi::c_uint;
    while (i as size_t) < (*program).tgsm_count {
        shader_glsl_generate_tgsm_declaration(
            r#gen,
            (*program).tgsms.offset(i as isize),
        );
        i = i.wrapping_add(1);
    }
    if (*descriptors).count != 0 || (*program).tgsm_count != 0 {
        vkd3d_string_buffer_printf(
            (*r#gen).buffer,
            b"\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
}
unsafe extern "C" fn signature_get_element_by_location(
    mut signature: *const vsir_signature,
    mut location: ::core::ffi::c_uint,
) -> *const vsir_signature_element {
    let mut e: *const vsir_signature_element = ::core::ptr::null::<
        vsir_signature_element,
    >();
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < (*signature).element_count {
        e = (*signature).elements.offset(i as isize);
        if (*e).target_location != location {
            i = i.wrapping_add(1);
        } else {
            return e
        }
    }
    return ::core::ptr::null::<vsir_signature_element>();
}
unsafe extern "C" fn shader_glsl_get_interpolation(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut signature: *const vsir_signature,
    mut r#type: *const ::core::ffi::c_char,
    mut location: ::core::ffi::c_uint,
) -> *const ::core::ffi::c_char {
    let mut m: vkd3d_shader_interpolation_mode = vkd3d_shader_interpolation_mode::VKD3DSIM_NONE;
    let mut e: *const vsir_signature_element = ::core::ptr::null::<
        vsir_signature_element,
    >();
    e = signature_get_element_by_location(signature, location);
    if !e.is_null() {
        m = (*crate::required(e)).interpolation_mode;
    } else {
        m = vkd3d_shader_interpolation_mode::VKD3DSIM_NONE;
    }
    match m {
        vkd3d_shader_interpolation_mode::VKD3DSIM_NONE
        | vkd3d_shader_interpolation_mode::VKD3DSIM_LINEAR => {
            return b"\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_shader_interpolation_mode::VKD3DSIM_CONSTANT => {
            return b"flat \0".as_ptr() as *const ::core::ffi::c_char;
        }
        _ => {
            vkd3d_glsl_compiler_error_(
                r#gen,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                b"shader_glsl_get_interpolation\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Internal compiler error: Unhandled interpolation mode %#x for %s location %u.\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (m.0) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (r#type) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (location) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            return b"\0".as_ptr() as *const ::core::ffi::c_char;
        }
    };
}
unsafe extern "C" fn shader_glsl_generate_interface_block(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut signature: *const vsir_signature,
    mut r#type: *const ::core::ffi::c_char,
    mut count: ::core::ffi::c_uint,
) {
    let mut buffer: *mut vkd3d_string_buffer = (*r#gen).buffer;
    let mut interpolation: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut i: ::core::ffi::c_uint = 0;
    vkd3d_string_buffer_printf(
        buffer,
        b"%s shader_in_out\n{\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (r#type) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    i = 0 as ::core::ffi::c_uint;
    while i < count {
        interpolation = shader_glsl_get_interpolation(r#gen, signature, r#type, i);
        vkd3d_string_buffer_printf(
            buffer,
            b"    %svec4 reg_%u;\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (interpolation) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (i) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        i = i.wrapping_add(1);
    }
    vkd3d_string_buffer_printf(
        buffer,
        b"} shader_%s;\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (r#type) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn shader_glsl_generate_input_declarations(
    mut r#gen: *mut vkd3d_glsl_generator,
) {
    let mut signature: *const vsir_signature = &raw mut (*(*r#gen).program)
        .input_signature;
    let mut buffer: *mut vkd3d_string_buffer = (*r#gen).buffer;
    let mut e: *const vsir_signature_element = ::core::ptr::null::<
        vsir_signature_element,
    >();
    let mut i: ::core::ffi::c_uint = 0;
    let mut count: ::core::ffi::c_uint = 0;
    if !(*r#gen).interstage_input {
        i = 0 as ::core::ffi::c_uint;
        count = 0 as ::core::ffi::c_uint;
        while i < (*signature).element_count {
            e = (*signature).elements.offset(i as isize);
            if !((*e).target_location == SIGNATURE_TARGET_LOCATION_UNUSED
                || (*e).sysval_semantic.0 != 0)
            {
                if (*e).min_precision.0
                    != vkd3d_shader_minimum_precision::VKD3D_SHADER_MINIMUM_PRECISION_NONE
                        .0
                {
                    vkd3d_glsl_compiler_error_(
                        r#gen,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                        b"shader_glsl_generate_input_declarations\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Internal compiler error: Unhandled minimum precision %#x.\0"
                            .as_ptr() as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                integer: ((*e).min_precision.0) as u32 as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                } else if (*e).interpolation_mode.0
                    != vkd3d_shader_interpolation_mode::VKD3DSIM_NONE.0
                {
                    vkd3d_glsl_compiler_error_(
                        r#gen,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                        b"shader_glsl_generate_input_declarations\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Internal compiler error: Unhandled interpolation mode %#x.\0"
                            .as_ptr() as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                integer: ((*e).interpolation_mode.0) as u32 as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                } else {
                    vkd3d_string_buffer_printf(
                        buffer,
                        b"layout(location = %u) in \0".as_ptr()
                            as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                integer: ((*e).target_location) as u32 as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                    match (*e).component_type {
                        vkd3d_shader_component_type::VKD3D_SHADER_COMPONENT_UINT => {
                            vkd3d_string_buffer_printf(
                                buffer,
                                b"uvec4\0".as_ptr() as *const ::core::ffi::c_char,
                                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                            );
                        }
                        vkd3d_shader_component_type::VKD3D_SHADER_COMPONENT_INT => {
                            vkd3d_string_buffer_printf(
                                buffer,
                                b"ivec4\0".as_ptr() as *const ::core::ffi::c_char,
                                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                            );
                        }
                        vkd3d_shader_component_type::VKD3D_SHADER_COMPONENT_FLOAT => {
                            vkd3d_string_buffer_printf(
                                buffer,
                                b"vec4\0".as_ptr() as *const ::core::ffi::c_char,
                                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                            );
                        }
                        _ => {
                            vkd3d_string_buffer_printf(
                                buffer,
                                b"<unhandled type %#x>\0".as_ptr()
                                    as *const ::core::ffi::c_char,
                                [
                                    crate::c2rust_stable_varargs::Slot {
                                        integer: ((*e).component_type.0) as u32 as u64,
                                    },
                                ]
                                    .as_ptr(),
                            );
                            vkd3d_glsl_compiler_error_(
                                r#gen,
                                vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                                b"shader_glsl_generate_input_declarations\0".as_ptr()
                                    as *const ::core::ffi::c_char,
                                b"Internal compiler error: Unhandled input component type %#x.\0"
                                    .as_ptr() as *const ::core::ffi::c_char,
                                [
                                    crate::c2rust_stable_varargs::Slot {
                                        integer: ((*e).component_type.0) as u32 as u64,
                                    },
                                ]
                                    .as_ptr(),
                            );
                        }
                    }
                    vkd3d_string_buffer_printf(
                        buffer,
                        b" shader_in_%u[%u];\n\0".as_ptr() as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                integer: (i) as u32 as u64,
                            },
                            crate::c2rust_stable_varargs::Slot {
                                integer: ((*e).register_count) as u32 as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                    count = count.wrapping_add(1);
                }
            }
            i = i.wrapping_add(1);
        }
        if count != 0 {
            vkd3d_string_buffer_printf(
                buffer,
                b"\n\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
    } else if (*r#gen).limits.input_count != 0 {
        shader_glsl_generate_interface_block(
            r#gen,
            signature,
            b"in\0".as_ptr() as *const ::core::ffi::c_char,
            (*r#gen).limits.input_count,
        );
        vkd3d_string_buffer_printf(
            buffer,
            b"\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
}
unsafe extern "C" fn shader_glsl_generate_output_declarations(
    mut r#gen: *mut vkd3d_glsl_generator,
) {
    let mut signature: *const vsir_signature = &raw mut (*(*r#gen).program)
        .output_signature;
    let mut buffer: *mut vkd3d_string_buffer = (*r#gen).buffer;
    let mut e: *const vsir_signature_element = ::core::ptr::null::<
        vsir_signature_element,
    >();
    let mut i: ::core::ffi::c_uint = 0;
    let mut count: ::core::ffi::c_uint = 0;
    if !(*r#gen).interstage_output {
        i = 0 as ::core::ffi::c_uint;
        count = 0 as ::core::ffi::c_uint;
        while i < (*signature).element_count {
            e = (*signature).elements.offset(i as isize);
            if (*e).sysval_semantic.0
                == vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_TARGET.0
            {
                if (*e).min_precision.0
                    != vkd3d_shader_minimum_precision::VKD3D_SHADER_MINIMUM_PRECISION_NONE
                        .0
                {
                    vkd3d_glsl_compiler_error_(
                        r#gen,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                        b"shader_glsl_generate_output_declarations\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Internal compiler error: Unhandled minimum precision %#x.\0"
                            .as_ptr() as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                integer: ((*e).min_precision.0) as u32 as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                } else if (*e).interpolation_mode.0
                    != vkd3d_shader_interpolation_mode::VKD3DSIM_NONE.0
                {
                    vkd3d_glsl_compiler_error_(
                        r#gen,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                        b"shader_glsl_generate_output_declarations\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Internal compiler error: Unhandled interpolation mode %#x.\0"
                            .as_ptr() as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                integer: ((*e).interpolation_mode.0) as u32 as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                } else {
                    vkd3d_string_buffer_printf(
                        buffer,
                        b"layout(location = %u) out \0".as_ptr()
                            as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                integer: ((*e).target_location) as u32 as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                    match (*e).component_type {
                        vkd3d_shader_component_type::VKD3D_SHADER_COMPONENT_UINT => {
                            vkd3d_string_buffer_printf(
                                buffer,
                                b"uvec4\0".as_ptr() as *const ::core::ffi::c_char,
                                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                            );
                        }
                        vkd3d_shader_component_type::VKD3D_SHADER_COMPONENT_INT => {
                            vkd3d_string_buffer_printf(
                                buffer,
                                b"ivec4\0".as_ptr() as *const ::core::ffi::c_char,
                                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                            );
                        }
                        vkd3d_shader_component_type::VKD3D_SHADER_COMPONENT_FLOAT => {
                            vkd3d_string_buffer_printf(
                                buffer,
                                b"vec4\0".as_ptr() as *const ::core::ffi::c_char,
                                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                            );
                        }
                        _ => {
                            vkd3d_string_buffer_printf(
                                buffer,
                                b"<unhandled type %#x>\0".as_ptr()
                                    as *const ::core::ffi::c_char,
                                [
                                    crate::c2rust_stable_varargs::Slot {
                                        integer: ((*e).component_type.0) as u32 as u64,
                                    },
                                ]
                                    .as_ptr(),
                            );
                            vkd3d_glsl_compiler_error_(
                                r#gen,
                                vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                                b"shader_glsl_generate_output_declarations\0".as_ptr()
                                    as *const ::core::ffi::c_char,
                                b"Internal compiler error: Unhandled output component type %#x.\0"
                                    .as_ptr() as *const ::core::ffi::c_char,
                                [
                                    crate::c2rust_stable_varargs::Slot {
                                        integer: ((*e).component_type.0) as u32 as u64,
                                    },
                                ]
                                    .as_ptr(),
                            );
                        }
                    }
                    vkd3d_string_buffer_printf(
                        buffer,
                        b" shader_out_%u;\n\0".as_ptr() as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                integer: ((*e).semantic_index) as u32 as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                    count = count.wrapping_add(1);
                }
            }
            i = i.wrapping_add(1);
        }
        if count != 0 {
            vkd3d_string_buffer_printf(
                buffer,
                b"\n\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
    } else if (*r#gen).limits.output_count != 0 {
        shader_glsl_generate_interface_block(
            r#gen,
            signature,
            b"out\0".as_ptr() as *const ::core::ffi::c_char,
            (*r#gen).limits.output_count,
        );
        vkd3d_string_buffer_printf(
            buffer,
            b"\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
}
unsafe extern "C" fn shader_glsl_handle_global_flags(
    mut buffer: *mut vkd3d_string_buffer,
    mut r#gen: *mut vkd3d_glsl_generator,
    mut flags: vsir_global_flags,
) {
    static mut ignored_flags: uint64_t = (vsir_global_flags::VKD3DSGF_REFACTORING_ALLOWED
        .0 as ::core::ffi::c_int
        | vsir_global_flags::VKD3DSGF_ENABLE_RAW_AND_STRUCTURED_BUFFERS.0
            as ::core::ffi::c_int
        | vsir_global_flags::VKD3DSGF_BIND_FOR_DURATION.0 as ::core::ffi::c_int)
        as uint64_t;
    if flags.0 & vsir_global_flags::VKD3DSGF_FORCE_EARLY_DEPTH_STENCIL.0 != 0 {
        vkd3d_string_buffer_printf(
            buffer,
            b"layout(early_fragment_tests) in;\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        flags = vsir_global_flags(
            flags.0
                & !(vsir_global_flags::VKD3DSGF_FORCE_EARLY_DEPTH_STENCIL.0
                    as ::core::ffi::c_int) as ::core::ffi::c_ulong,
        );
    }
    if flags.0 as uint64_t & ignored_flags != 0 {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"shader_glsl_handle_global_flags\0".as_ptr() as *const ::core::ffi::c_char,
            b"Ignoring global flags %#lx.\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (flags.0 as uint64_t & ignored_flags) as u64,
                },
            ]
                .as_ptr(),
        );
        flags = vsir_global_flags(flags.0 & !ignored_flags as ::core::ffi::c_ulong);
    }
    if flags.0 != 0 {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
            b"shader_glsl_handle_global_flags\0".as_ptr() as *const ::core::ffi::c_char,
            b"Internal compiler error: Unhandled global flags %#lx.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (flags.0 as uint64_t) as u64,
                },
            ]
                .as_ptr(),
        );
    }
    if (*(*r#gen).program).f16_denormal_mode.0
        != vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_ANY.0
        || (*(*r#gen).program).f32_denormal_mode.0
            != vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_ANY.0
        || (*(*r#gen).program).f64_denormal_mode.0
            != vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_ANY.0
    {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_UNSUPPORTED,
            b"shader_glsl_handle_global_flags\0".as_ptr() as *const ::core::ffi::c_char,
            b"Cannot emit denormal modes. The target environment does not support float controls.\0"
                .as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        return;
    }
}
unsafe extern "C" fn shader_glsl_generate_declarations(
    mut r#gen: *mut vkd3d_glsl_generator,
) {
    let mut program: *const vsir_program = (*r#gen).program;
    let mut buffer: *mut vkd3d_string_buffer = (*r#gen).buffer;
    let mut group_size: *const vsir_thread_group_size = ::core::ptr::null::<
        vsir_thread_group_size,
    >();
    if (*program).shader_version.r#type.0
        == vkd3d_shader_type::VKD3D_SHADER_TYPE_COMPUTE.0
    {
        group_size = &raw const (*program).thread_group_size;
        vkd3d_string_buffer_printf(
            buffer,
            b"layout(local_size_x = %u, local_size_y = %u, local_size_z = %u) in;\n\n\0"
                .as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*group_size).x) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*group_size).y) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*group_size).z) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    }
    shader_glsl_handle_global_flags(buffer, r#gen, (*program).global_flags);
    shader_glsl_generate_descriptor_declarations(r#gen);
    shader_glsl_generate_input_declarations(r#gen);
    shader_glsl_generate_output_declarations(r#gen);
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while i < (*program).input_signature.element_count {
        vkd3d_string_buffer_printf(
            buffer,
            b"vec4 %s_in_%u[%u];\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*r#gen).prefix) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (i) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*(*program).input_signature.elements.offset(i as isize))
                        .register_count) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        i = i.wrapping_add(1);
    }
    if (*r#gen).limits.output_count != 0 {
        vkd3d_string_buffer_printf(
            buffer,
            b"vec4 %s_out[%u];\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*r#gen).prefix) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*r#gen).limits.output_count) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    }
    if bitmap_is_set(
        &raw mut (*(*r#gen).program).io_dcls as *mut uint32_t,
        vsir_register_type::VSIR_REGISTER_SAMPLEMASK.0,
    ) {
        vkd3d_string_buffer_printf(
            (*r#gen).buffer,
            b"float o_mask;\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    if (*program).temp_count != 0 {
        vkd3d_string_buffer_printf(
            buffer,
            b"vec4 r[%u];\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*program).temp_count) as u32 as u64,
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
}
unsafe extern "C" fn vkd3d_glsl_generator_generate(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut out: *mut vkd3d_shader_code,
) -> ::core::ffi::c_int {
    let mut buffer: *mut vkd3d_string_buffer = (*r#gen).buffer;
    let mut ins: *mut vkd3d_shader_instruction = ::core::ptr::null_mut::<
        vkd3d_shader_instruction,
    >();
    let mut it: vsir_program_iterator = vsir_program_iterator {
        array: ::core::ptr::null_mut::<vkd3d_shader_instruction_array>(),
        idx: 0,
    };
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_MESSAGE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"vkd3d_glsl_generator_generate\0".as_ptr() as *const ::core::ffi::c_char,
        b"Generating a GLSL shader. This is unsupported; you get to keep all the pieces if it breaks.\n\0"
            .as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    vkd3d_string_buffer_printf(
        buffer,
        b"#version 440\n\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    vkd3d_string_buffer_printf(
        buffer,
        b"/* Generated by %s. */\n\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (vkd3d_shader_get_version(
                    ::core::ptr::null_mut::<::core::ffi::c_uint>(),
                    ::core::ptr::null_mut::<::core::ffi::c_uint>(),
                )) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    shader_glsl_generate_declarations(r#gen);
    vkd3d_string_buffer_printf(
        buffer,
        b"void main()\n{\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    (*r#gen).indent = (*r#gen).indent.wrapping_add(1);
    shader_glsl_shader_prologue(r#gen);
    it = vsir_program_iterator(&raw mut (*(*r#gen).program).instructions);
    ins = vsir_program_iterator_head(&raw mut it);
    while let Some(current_instruction) = crate::RequiredPointer::checked(ins) {
        vkd3d_glsl_handle_instruction(r#gen, current_instruction);
        ins = vsir_program_iterator_next(&raw mut it);
    }
    vkd3d_string_buffer_printf(
        buffer,
        b"}\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    if vkd3d_debug_channel_get_flags(
        vkd3d_debug_channel_default,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
    ) as ::core::ffi::c_uint
        & (1 as ::core::ffi::c_uint)
            << vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE.0 as ::core::ffi::c_int != 0
    {
        vkd3d_string_buffer_trace_(
            buffer,
            b"vkd3d_glsl_generator_generate\0".as_ptr() as *const ::core::ffi::c_char,
        );
    }
    if (*r#gen).failed {
        return vkd3d_result::VKD3D_ERROR_INVALID_SHADER.0;
    }
    vkd3d_shader_code_from_string_buffer(out, buffer);
    return vkd3d_result::VKD3D_OK.0;
}
unsafe extern "C" fn vkd3d_glsl_generator_cleanup(mut r#gen: *mut vkd3d_glsl_generator) {
    vkd3d_string_buffer_release(&raw mut (*r#gen).string_buffers, (*r#gen).buffer);
    vkd3d_string_buffer_cache_cleanup(&raw mut (*r#gen).string_buffers);
}
unsafe extern "C" fn shader_glsl_init_limits(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut version: *const vkd3d_shader_version,
) {
    let mut limits: *mut shader_limits = &raw mut (*r#gen).limits;
    if ((*version).major as ::core::ffi::c_int) < 4 as ::core::ffi::c_int
        || (*version).major as ::core::ffi::c_int >= 6 as ::core::ffi::c_int
    {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
            b"shader_glsl_init_limits\0".as_ptr() as *const ::core::ffi::c_char,
            b"Internal compiler error: Unhandled shader version %u.%u.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*version).major as ::core::ffi::c_int) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*version).minor as ::core::ffi::c_int) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    }
    match (*version).r#type {
        vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX => {
            (*limits).input_count = 32 as ::core::ffi::c_uint;
            (*limits).output_count = 32 as ::core::ffi::c_uint;
        }
        vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL => {
            (*limits).input_count = 32 as ::core::ffi::c_uint;
            (*limits).output_count = 8 as ::core::ffi::c_uint;
        }
        vkd3d_shader_type::VKD3D_SHADER_TYPE_COMPUTE => {
            (*limits).input_count = 0 as ::core::ffi::c_uint;
            (*limits).output_count = 0 as ::core::ffi::c_uint;
        }
        _ => {
            vkd3d_glsl_compiler_error_(
                r#gen,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
                b"shader_glsl_init_limits\0".as_ptr() as *const ::core::ffi::c_char,
                b"Internal compiler error: Unhandled shader type %#x.\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*version).r#type.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            (*limits).input_count = 0 as ::core::ffi::c_uint;
            (*limits).output_count = 0 as ::core::ffi::c_uint;
        }
    };
}
unsafe extern "C" fn vkd3d_glsl_generator_init(
    mut r#gen: *mut vkd3d_glsl_generator,
    mut program: *mut vsir_program,
    mut compile_info: *const vkd3d_shader_compile_info,
    mut combined_sampler_info: *const vkd3d_shader_scan_combined_resource_sampler_info,
    mut message_context: *mut vkd3d_shader_message_context,
) {
    let mut r#type: vkd3d_shader_type = (*program).shader_version.r#type;
    memset(
        r#gen as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<vkd3d_glsl_generator>(),
    );
    (*r#gen).program = program;
    vkd3d_string_buffer_cache_init(&raw mut (*r#gen).string_buffers);
    (*r#gen).buffer = vkd3d_string_buffer_get(&raw mut (*r#gen).string_buffers);
    (*r#gen).location.source_name = (*compile_info).source_name;
    (*r#gen).message_context = message_context;
    (*r#gen).prefix = shader_glsl_get_prefix(r#type);
    if (*r#gen).prefix.is_null() {
        vkd3d_glsl_compiler_error_(
            r#gen,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_GLSL_INTERNAL,
            b"vkd3d_glsl_generator_init\0".as_ptr() as *const ::core::ffi::c_char,
            b"Internal compiler error: Unhandled shader type %#x.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (r#type.0) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        (*r#gen).prefix = b"unknown\0".as_ptr() as *const ::core::ffi::c_char;
    }
    shader_glsl_init_limits(r#gen, &raw mut (*program).shader_version);
    (*r#gen).interstage_input = r#type.0 != vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX.0
        && r#type.0 != vkd3d_shader_type::VKD3D_SHADER_TYPE_COMPUTE.0;
    (*r#gen).interstage_output = r#type.0 != vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL.0
        && r#type.0 != vkd3d_shader_type::VKD3D_SHADER_TYPE_COMPUTE.0;
    (*r#gen).interface_info = vkd3d_find_struct_(
        (*compile_info).next as *const vkd3d_struct,
        vkd3d_shader_structure_type::VKD3D_SHADER_STRUCTURE_TYPE_INTERFACE_INFO,
    ) as *const vkd3d_shader_interface_info;
    (*r#gen).offset_info = vkd3d_find_struct_(
        (*compile_info).next as *const vkd3d_struct,
        vkd3d_shader_structure_type::VKD3D_SHADER_STRUCTURE_TYPE_DESCRIPTOR_OFFSET_INFO,
    ) as *const vkd3d_shader_descriptor_offset_info;
    (*r#gen).combined_sampler_info = combined_sampler_info;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn glsl_compile(
    mut program: *mut vsir_program,
    mut config_flags: uint64_t,
    mut combined_sampler_info: *const vkd3d_shader_scan_combined_resource_sampler_info,
    mut compile_info: *const vkd3d_shader_compile_info,
    mut out: *mut vkd3d_shader_code,
    mut message_context: *mut vkd3d_shader_message_context,
) -> ::core::ffi::c_int {
    let mut generator: vkd3d_glsl_generator = vkd3d_glsl_generator {
        program: ::core::ptr::null_mut::<vsir_program>(),
        string_buffers: vkd3d_string_buffer_cache {
            buffers: ::core::ptr::null_mut::<*mut vkd3d_string_buffer>(),
            count: 0,
            max_count: 0,
            capacity: 0,
        },
        buffer: ::core::ptr::null_mut::<vkd3d_string_buffer>(),
        location: vkd3d_shader_location {
            source_name: ::core::ptr::null::<::core::ffi::c_char>(),
            line: 0,
            column: 0,
        },
        message_context: ::core::ptr::null_mut::<vkd3d_shader_message_context>(),
        indent: 0,
        prefix: ::core::ptr::null::<::core::ffi::c_char>(),
        failed: false,
        limits: shader_limits {
            input_count: 0,
            output_count: 0,
        },
        interstage_input: false,
        interstage_output: false,
        interface_info: ::core::ptr::null::<vkd3d_shader_interface_info>(),
        offset_info: ::core::ptr::null::<vkd3d_shader_descriptor_offset_info>(),
        combined_sampler_info: ::core::ptr::null::<
            vkd3d_shader_scan_combined_resource_sampler_info,
        >(),
    };
    let mut ret: ::core::ffi::c_int = 0;
    ret = vsir_program_transform(program, config_flags, compile_info, message_context).0;
    if ret < 0 as ::core::ffi::c_int {
        return ret;
    }
    ret = vsir_program_allocate_temp_registers(
            program,
            config_flags,
            compile_info,
            message_context,
        )
        .0;
    if ret < 0 as ::core::ffi::c_int {
        return ret;
    }
    if !((*program).normalisation_level.0
        == vsir_normalisation_level::VSIR_NORMALISED_SM6.0)
    {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"glsl_compile\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"program->normalisation_level == VSIR_NORMALISED_SM6\0"
                        .as_ptr() as *const ::core::ffi::c_char)
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if !(*program).normalisation_flags.has_descriptor_info {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"glsl_compile\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"program->normalisation_flags.has_descriptor_info\0"
                        .as_ptr() as *const ::core::ffi::c_char)
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if !(*program).normalisation_flags.has_no_modifiers {
        let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_1,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_1,
            b"glsl_compile\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"program->normalisation_flags.has_no_modifiers\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    vkd3d_glsl_generator_init(
        &raw mut generator,
        program,
        compile_info,
        combined_sampler_info,
        message_context,
    );
    ret = vkd3d_glsl_generator_generate(&raw mut generator, out);
    vkd3d_glsl_generator_cleanup(&raw mut generator);
    return ret;
}
