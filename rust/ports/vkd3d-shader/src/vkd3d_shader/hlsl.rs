use ::c2rust_bitfields;
unsafe extern "C" {
    unsafe fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    unsafe fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
    unsafe fn free(__ptr: *mut ::core::ffi::c_void);
    unsafe fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    unsafe fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    unsafe fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    unsafe fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    unsafe fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    #[link_name = "c2rust_internal_varargs_vkd3d_debug_channel_printf"]
    unsafe fn vkd3d_debug_channel_printf(
        channel: *mut vkd3d_debug_channel,
        vkd3d_dbg_env_name: *const ::core::ffi::c_char,
        cls: vkd3d_debug_class,
        function: *const ::core::ffi::c_char,
        fmt: *const ::core::ffi::c_char,
        _: *const crate::c2rust_stable_varargs::Slot,
    );
    #[link_name = "c2rust_internal_varargs_vkd3d_dbg_sprintf"]
    unsafe fn vkd3d_dbg_sprintf(
        fmt: *const ::core::ffi::c_char,
        _: *const crate::c2rust_stable_varargs::Slot,
    ) -> *const ::core::ffi::c_char;
    unsafe fn debugstr_a(str: *const ::core::ffi::c_char) -> *const ::core::ffi::c_char;
    unsafe fn vkd3d_array_reserve(
        elements: *mut *mut ::core::ffi::c_void,
        capacity: *mut size_t,
        element_count: size_t,
        element_size: size_t,
    ) -> bool;
    unsafe fn newlocale(
        __category_mask: ::core::ffi::c_int,
        __locale: *const ::core::ffi::c_char,
        __base: locale_t,
    ) -> locale_t;
    unsafe fn freelocale(__dataset: locale_t);
    unsafe fn vkd3d_shader_source_list_append(
        l: *mut vkd3d_shader_source_list,
        source: *const ::core::ffi::c_char,
    ) -> bool;
    unsafe fn vkd3d_shader_source_list_cleanup(l: *mut vkd3d_shader_source_list);
    unsafe fn vkd3d_shader_source_list_init(l: *mut vkd3d_shader_source_list);
    unsafe fn vsir_compile_info_init(
        vsir: *mut vsir_compile_info,
        vkd3d: *const vkd3d_shader_compile_info,
    );
    unsafe fn vsir_program_cleanup(program: *mut vsir_program);
    unsafe fn vsir_program_init(
        program: *mut vsir_program,
        compile_info: *const vkd3d_shader_compile_info,
        version: *const vkd3d_shader_version,
        reserve: ::core::ffi::c_uint,
        cf_type: vsir_control_flow_type,
        normalisation_level: vsir_normalisation_level,
    ) -> bool;
    unsafe fn vsir_program_trace(program: *mut vsir_program);
    unsafe fn vkd3d_string_buffer_cleanup(buffer: *mut vkd3d_string_buffer);
    unsafe fn vkd3d_string_buffer_get(
        list: *mut vkd3d_string_buffer_cache,
    ) -> *mut vkd3d_string_buffer;
    unsafe fn vkd3d_string_buffer_init(buffer: *mut vkd3d_string_buffer);
    unsafe fn vkd3d_string_buffer_cache_cleanup(list: *mut vkd3d_string_buffer_cache);
    unsafe fn vkd3d_string_buffer_cache_init(list: *mut vkd3d_string_buffer_cache);
    unsafe fn vkd3d_string_buffer_clear(buffer: *mut vkd3d_string_buffer);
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
    #[link_name = "c2rust_internal_varargs_vkd3d_shader_error_"]
    unsafe fn vkd3d_shader_error_(
        context: *mut vkd3d_shader_message_context,
        location: *const vkd3d_shader_location,
        error: vkd3d_shader_error,
        function: *const ::core::ffi::c_char,
        format: *const ::core::ffi::c_char,
        _: *const crate::c2rust_stable_varargs::Slot,
    );
    unsafe fn vkd3d_shader_verror(
        context: *mut vkd3d_shader_message_context,
        location: *const vkd3d_shader_location,
        error: vkd3d_shader_error,
        function: *const ::core::ffi::c_char,
        format: *const ::core::ffi::c_char,
        args: crate::c2rust_stable_varargs::Arg,
    );
    unsafe fn vkd3d_shader_vnote(
        context: *mut vkd3d_shader_message_context,
        location: *const vkd3d_shader_location,
        level: vkd3d_shader_log_level,
        function: *const ::core::ffi::c_char,
        format: *const ::core::ffi::c_char,
        args: crate::c2rust_stable_varargs::Arg,
    );
    unsafe fn vkd3d_shader_vwarning(
        context: *mut vkd3d_shader_message_context,
        location: *const vkd3d_shader_location,
        error: vkd3d_shader_error,
        function: *const ::core::ffi::c_char,
        format: *const ::core::ffi::c_char,
        args: crate::c2rust_stable_varargs::Arg,
    );
    unsafe fn debug_vsir_writemask(
        writemask: ::core::ffi::c_uint,
    ) -> *const ::core::ffi::c_char;
    unsafe fn hlsl_emit_effect_binary(
        ctx: *mut hlsl_ctx,
        out: *mut vkd3d_shader_code,
    ) -> ::core::ffi::c_int;
    unsafe fn hlsl_emit_vsir(
        ctx: *mut hlsl_ctx,
        compile_info: *const vkd3d_shader_compile_info,
        entry_func: *mut hlsl_ir_function_decl,
        initializers: *const hlsl_block,
        program: *mut vsir_program,
        reflection_data: *mut vkd3d_shader_code,
    ) -> ::core::ffi::c_int;
    unsafe fn hlsl_lexer_compile(
        ctx: *mut hlsl_ctx,
        hlsl: *const vkd3d_shader_code,
    ) -> ::core::ffi::c_int;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __locale_struct {
    pub __locales: [*mut __locale_data; 13],
    pub __ctype_b: *const ::core::ffi::c_ushort,
    pub __ctype_tolower: *const ::core::ffi::c_int,
    pub __ctype_toupper: *const ::core::ffi::c_int,
    pub __names: [*const ::core::ffi::c_char; 13],
}
#[repr(C)]
pub struct __locale_data {
    _private: ::core::convert::Infallible,
    _marker: ::core::marker::PhantomData<(*mut u8, ::core::marker::PhantomPinned)>,
}
pub type __locale_t = *mut __locale_struct;
pub type locale_t = __locale_t;
pub type int32_t = i32;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_hlsl_source_info {
    pub r#type: vkd3d_shader_structure_type,
    pub next: *const ::core::ffi::c_void,
    pub entry_point: *const ::core::ffi::c_char,
    pub secondary_code: vkd3d_shader_code,
    pub profile: *const ::core::ffi::c_char,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct list {
    pub next: *mut list,
    pub prev: *mut list,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_string_buffer_cache {
    pub buffers: *mut *mut vkd3d_string_buffer,
    pub count: size_t,
    pub max_count: size_t,
    pub capacity: size_t,
}
#[derive(Copy, Clone, ::c2rust_bitfields::BitfieldStruct)]
#[repr(C)]
pub struct hlsl_ctx {
    pub compile_info: vsir_compile_info,
    pub profile: *const hlsl_profile_info,
    pub source_files: *mut vkd3d_shader_source_list,
    pub location: vkd3d_shader_location,
    pub message_context: *mut vkd3d_shader_message_context,
    pub string_buffers: vkd3d_string_buffer_cache,
    pub result: ::core::ffi::c_int,
    pub scanner: *mut ::core::ffi::c_void,
    pub c_locale: locale_t,
    pub cur_scope: *mut hlsl_scope,
    pub globals: *mut hlsl_scope,
    pub dummy_scope: *mut hlsl_scope,
    pub scopes: list,
    pub extern_vars: list,
    pub buffers: list,
    pub cur_buffer: *mut hlsl_buffer,
    pub globals_buffer: *mut hlsl_buffer,
    pub params_buffer: *mut hlsl_buffer,
    pub types: list,
    pub type_count: size_t,
    pub functions: rb_tree,
    pub cur_function: *const hlsl_ir_function_decl,
    pub internal_name_counter: ::core::ffi::c_uint,
    pub matrix_majority: ::core::ffi::c_uint,
    pub builtin_types: C2Rust_Unnamed_10,
    pub error_instr: *mut hlsl_ir_node,
    pub static_initializers: hlsl_block,
    pub constant_defs: hlsl_constant_defs,
    pub d3dsincosconst1: hlsl_reg,
    pub d3dsincosconst2: hlsl_reg,
    pub d3d255intconst: hlsl_reg,
    pub ssa_count: ::core::ffi::c_uint,
    pub temp_count: ::core::ffi::c_uint,
    pub indexable_temp_count: ::core::ffi::c_uint,
    pub thread_count: [uint32_t; 3],
    pub domain: vkd3d_tessellator_domain,
    pub output_control_point_count: ::core::ffi::c_uint,
    pub output_control_point_type: *mut hlsl_type,
    pub output_primitive: vkd3d_shader_tessellator_output_primitive,
    pub partitioning: vkd3d_shader_tessellator_partitioning,
    pub patch_constant_func: *mut hlsl_ir_function_decl,
    pub input_control_point_count: ::core::ffi::c_uint,
    pub input_control_point_type: *mut hlsl_type,
    pub input_primitive_param: *mut hlsl_ir_var,
    pub is_patch_constant_func: bool,
    pub max_vertex_count: ::core::ffi::c_uint,
    pub input_primitive_type: vkd3d_primitive_type,
    pub output_topology_type: vkd3d_primitive_type,
    pub internal_func_name: *const ::core::ffi::c_char,
    #[bitfield(name = "in_state_block", ty = "uint32_t", bits = "0..=0")]
    #[bitfield(name = "found_numthreads", ty = "uint32_t", bits = "1..=1")]
    pub in_state_block_found_numthreads: [u8; 1],
    #[bitfield(padding)]
    pub c2rust_padding: [u8; 7],
}
#[derive(Copy, Clone, ::c2rust_bitfields::BitfieldStruct)]
#[repr(C)]
pub struct hlsl_ir_var {
    pub data_type: *mut hlsl_type,
    pub loc: vkd3d_shader_location,
    pub name: *const ::core::ffi::c_char,
    pub semantic: hlsl_semantic,
    pub buffer: *mut hlsl_buffer,
    pub storage_modifiers: uint32_t,
    pub reg_reservation: hlsl_reg_reservation,
    pub scope_entry: list,
    pub extern_entry: list,
    pub scope: *mut hlsl_scope,
    pub annotations: *mut hlsl_scope,
    pub default_values: *mut hlsl_default_value,
    pub temp_copy: *mut hlsl_ir_var,
    pub state_blocks: *mut *mut hlsl_state_block,
    pub state_block_count: ::core::ffi::c_uint,
    pub state_block_capacity: size_t,
    pub first_write: ::core::ffi::c_uint,
    pub last_read: ::core::ffi::c_uint,
    pub is_read: bool,
    pub buffer_offset: ::core::ffi::c_uint,
    pub regs: [hlsl_reg; 5],
    pub objects_usage: [*mut C2Rust_Unnamed_2; 4],
    pub bind_count: [::core::ffi::c_uint; 5],
    pub indexable: bool,
    pub force_align: bool,
    pub is_combined_sampler: bool,
    pub is_compile_time_const: bool,
    #[bitfield(name = "is_input_semantic", ty = "uint32_t", bits = "0..=0")]
    #[bitfield(name = "is_output_semantic", ty = "uint32_t", bits = "1..=1")]
    #[bitfield(name = "is_uniform", ty = "uint32_t", bits = "2..=2")]
    #[bitfield(name = "is_param", ty = "uint32_t", bits = "3..=3")]
    #[bitfield(name = "is_separated_resource", ty = "uint32_t", bits = "4..=4")]
    #[bitfield(name = "is_synthetic", ty = "uint32_t", bits = "5..=5")]
    #[bitfield(name = "is_tgsm", ty = "uint32_t", bits = "6..=6")]
    #[bitfield(name = "has_explicit_bind_point", ty = "uint32_t", bits = "7..=7")]
    pub is_input_semantic_is_output_semantic_is_uniform_is_param_is_separated_resource_is_synthetic_is_tgsm_has_explicit_bind_point: [u8; 1],
    #[bitfield(padding)]
    pub c2rust_padding: [u8; 7],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_2 {
    pub used: bool,
    pub uav_read: bool,
    pub uav_atomics: bool,
    pub sampler_dim: hlsl_sampler_dim,
    pub first_sampler_dim_loc: vkd3d_shader_location,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct hlsl_sampler_dim(pub ::core::ffi::c_uint);
impl hlsl_sampler_dim {
    pub const HLSL_SAMPLER_DIM_GENERIC: Self = Self(0);
    pub const HLSL_SAMPLER_DIM_COMPARISON: Self = Self(1);
    pub const HLSL_SAMPLER_DIM_1D: Self = Self(2);
    pub const HLSL_SAMPLER_DIM_2D: Self = Self(3);
    pub const HLSL_SAMPLER_DIM_3D: Self = Self(4);
    pub const HLSL_SAMPLER_DIM_CUBE: Self = Self(5);
    pub const HLSL_SAMPLER_DIM_LAST_SAMPLER: Self = Self(5);
    pub const HLSL_SAMPLER_DIM_1DARRAY: Self = Self(6);
    pub const HLSL_SAMPLER_DIM_2DARRAY: Self = Self(7);
    pub const HLSL_SAMPLER_DIM_2DMS: Self = Self(8);
    pub const HLSL_SAMPLER_DIM_2DMSARRAY: Self = Self(9);
    pub const HLSL_SAMPLER_DIM_CUBEARRAY: Self = Self(10);
    pub const HLSL_SAMPLER_DIM_BUFFER: Self = Self(11);
    pub const HLSL_SAMPLER_DIM_STRUCTURED_BUFFER: Self = Self(12);
    pub const HLSL_SAMPLER_DIM_RAW_BUFFER: Self = Self(13);
    pub const HLSL_SAMPLER_DIM_MAX: Self = Self(13);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_reg {
    pub id: uint32_t,
    pub index: uint32_t,
    pub space: uint32_t,
    pub allocation_size: uint32_t,
    pub writemask: ::core::ffi::c_uint,
    pub allocated: bool,
    pub r#type: vsir_register_type,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_state_block {
    pub entries: *mut *mut hlsl_state_block_entry,
    pub count: size_t,
    pub capacity: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_state_block_entry {
    pub is_function_call: bool,
    pub name: *mut ::core::ffi::c_char,
    pub name_id: ::core::ffi::c_uint,
    pub lhs_has_index: bool,
    pub lhs_index: ::core::ffi::c_uint,
    pub instrs: *mut hlsl_block,
    pub args: *mut hlsl_src,
    pub args_count: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_src {
    pub node: *mut hlsl_ir_node,
    pub entry: list,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_ir_node {
    pub entry: list,
    pub r#type: hlsl_ir_node_type,
    pub data_type: *mut hlsl_type,
    pub uses: list,
    pub loc: vkd3d_shader_location,
    pub index: ::core::ffi::c_uint,
    pub last_read: ::core::ffi::c_uint,
    pub reg: hlsl_reg,
}
#[derive(Copy, Clone, ::c2rust_bitfields::BitfieldStruct)]
#[repr(C)]
pub struct hlsl_type {
    pub entry: list,
    pub scope_entry: rb_entry,
    pub class: hlsl_type_class,
    pub sampler_dim: hlsl_sampler_dim,
    pub name: *const ::core::ffi::c_char,
    pub modifiers: uint32_t,
    pub sample_count: ::core::ffi::c_uint,
    pub e: C2Rust_Unnamed_3,
    pub reg_size: [::core::ffi::c_uint; 5],
    pub type_id: size_t,
    pub is_typedef: bool,
    #[bitfield(name = "is_minimum_precision", ty = "uint32_t", bits = "0..=0")]
    pub is_minimum_precision: [u8; 1],
    #[bitfield(padding)]
    pub c2rust_padding: [u8; 6],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2Rust_Unnamed_3 {
    pub numeric: C2Rust_Unnamed_8,
    pub record: C2Rust_Unnamed_7,
    pub array: C2Rust_Unnamed_6,
    pub resource: C2Rust_Unnamed_5,
    pub version: ::core::ffi::c_uint,
    pub so: C2Rust_Unnamed_4,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_4 {
    pub r#type: *mut hlsl_type,
    pub so_type: hlsl_so_object_type,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct hlsl_so_object_type(pub ::core::ffi::c_uint);
impl hlsl_so_object_type {
    pub const HLSL_STREAM_OUTPUT_POINT_STREAM: Self = Self(0);
    pub const HLSL_STREAM_OUTPUT_LINE_STREAM: Self = Self(1);
    pub const HLSL_STREAM_OUTPUT_TRIANGLE_STREAM: Self = Self(2);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_5 {
    pub format: *mut hlsl_type,
    pub rasteriser_ordered: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_6 {
    pub r#type: *mut hlsl_type,
    pub elements_count: ::core::ffi::c_uint,
    pub array_type: hlsl_array_type,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct hlsl_array_type(pub ::core::ffi::c_uint);
impl hlsl_array_type {
    pub const HLSL_ARRAY_GENERIC: Self = Self(0);
    pub const HLSL_ARRAY_PATCH_INPUT: Self = Self(1);
    pub const HLSL_ARRAY_PATCH_OUTPUT: Self = Self(2);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_7 {
    pub fields: *mut hlsl_struct_field,
    pub field_count: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_struct_field {
    pub loc: vkd3d_shader_location,
    pub r#type: *mut hlsl_type,
    pub name: *const ::core::ffi::c_char,
    pub semantic: hlsl_semantic,
    pub storage_modifiers: uint32_t,
    pub reg_offset: [::core::ffi::c_uint; 5],
    pub name_bytecode_offset: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_semantic {
    pub name: *const ::core::ffi::c_char,
    pub index: uint32_t,
    pub stream_index: uint32_t,
    pub modifiers: uint32_t,
    pub raw_name: *const ::core::ffi::c_char,
    pub reported_missing: bool,
    pub reported_duplicated_output_next_index: uint32_t,
    pub reported_duplicated_input_incompatible_next_index: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_8 {
    pub r#type: hlsl_base_type,
    pub dimx: ::core::ffi::c_uint,
    pub dimy: ::core::ffi::c_uint,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct hlsl_base_type(pub ::core::ffi::c_uint);
impl hlsl_base_type {
    pub const HLSL_TYPE_FLOAT: Self = Self(0);
    pub const HLSL_TYPE_HALF: Self = Self(1);
    pub const HLSL_TYPE_DOUBLE: Self = Self(2);
    pub const HLSL_TYPE_INT: Self = Self(3);
    pub const HLSL_TYPE_UINT: Self = Self(4);
    pub const HLSL_TYPE_MIN16UINT: Self = Self(5);
    pub const HLSL_TYPE_BOOL: Self = Self(6);
    pub const HLSL_TYPE_LAST_SCALAR: Self = Self(6);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct hlsl_type_class(pub ::core::ffi::c_uint);
impl hlsl_type_class {
    pub const HLSL_CLASS_SCALAR: Self = Self(0);
    pub const HLSL_CLASS_VECTOR: Self = Self(1);
    pub const HLSL_CLASS_MATRIX: Self = Self(2);
    pub const HLSL_CLASS_LAST_NUMERIC: Self = Self(2);
    pub const HLSL_CLASS_STRUCT: Self = Self(3);
    pub const HLSL_CLASS_ARRAY: Self = Self(4);
    pub const HLSL_CLASS_DEPTH_STENCIL_STATE: Self = Self(5);
    pub const HLSL_CLASS_DEPTH_STENCIL_VIEW: Self = Self(6);
    pub const HLSL_CLASS_EFFECT_GROUP: Self = Self(7);
    pub const HLSL_CLASS_PASS: Self = Self(8);
    pub const HLSL_CLASS_PIXEL_SHADER: Self = Self(9);
    pub const HLSL_CLASS_RASTERIZER_STATE: Self = Self(10);
    pub const HLSL_CLASS_RENDER_TARGET_VIEW: Self = Self(11);
    pub const HLSL_CLASS_SAMPLER: Self = Self(12);
    pub const HLSL_CLASS_STRING: Self = Self(13);
    pub const HLSL_CLASS_TECHNIQUE: Self = Self(14);
    pub const HLSL_CLASS_TEXTURE: Self = Self(15);
    pub const HLSL_CLASS_UAV: Self = Self(16);
    pub const HLSL_CLASS_VERTEX_SHADER: Self = Self(17);
    pub const HLSL_CLASS_COMPUTE_SHADER: Self = Self(18);
    pub const HLSL_CLASS_DOMAIN_SHADER: Self = Self(19);
    pub const HLSL_CLASS_HULL_SHADER: Self = Self(20);
    pub const HLSL_CLASS_GEOMETRY_SHADER: Self = Self(21);
    pub const HLSL_CLASS_CONSTANT_BUFFER: Self = Self(22);
    pub const HLSL_CLASS_BLEND_STATE: Self = Self(23);
    pub const HLSL_CLASS_STREAM_OUTPUT: Self = Self(24);
    pub const HLSL_CLASS_VOID: Self = Self(25);
    pub const HLSL_CLASS_NULL: Self = Self(26);
    pub const HLSL_CLASS_ERROR: Self = Self(27);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct rb_entry {
    pub parent: *mut rb_entry,
    pub left: *mut rb_entry,
    pub right: *mut rb_entry,
    pub flags: ::core::ffi::c_uint,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct hlsl_ir_node_type(pub ::core::ffi::c_uint);
impl hlsl_ir_node_type {
    pub const HLSL_IR_CALL: Self = Self(0);
    pub const HLSL_IR_CONSTANT: Self = Self(1);
    pub const HLSL_IR_EXPR: Self = Self(2);
    pub const HLSL_IR_IF: Self = Self(3);
    pub const HLSL_IR_INDEX: Self = Self(4);
    pub const HLSL_IR_LOAD: Self = Self(5);
    pub const HLSL_IR_LOOP: Self = Self(6);
    pub const HLSL_IR_JUMP: Self = Self(7);
    pub const HLSL_IR_RESOURCE_LOAD: Self = Self(8);
    pub const HLSL_IR_RESOURCE_STORE: Self = Self(9);
    pub const HLSL_IR_STRING_CONSTANT: Self = Self(10);
    pub const HLSL_IR_STORE: Self = Self(11);
    pub const HLSL_IR_SWIZZLE: Self = Self(12);
    pub const HLSL_IR_SWITCH: Self = Self(13);
    pub const HLSL_IR_INTERLOCKED: Self = Self(14);
    pub const HLSL_IR_SYNC: Self = Self(15);
    pub const HLSL_IR_COMPILE: Self = Self(16);
    pub const HLSL_IR_SAMPLER_STATE: Self = Self(17);
    pub const HLSL_IR_STATEBLOCK_CONSTANT: Self = Self(18);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_block {
    pub instrs: list,
    pub value: *mut hlsl_ir_node,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_default_value {
    pub string: *const ::core::ffi::c_char,
    pub number: hlsl_constant_value_component,
    pub shader: *mut hlsl_ir_compile,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_ir_compile {
    pub node: hlsl_ir_node,
    pub profile: *const hlsl_profile_info,
    pub decl: *mut hlsl_ir_function_decl,
    pub initializers: hlsl_block,
    pub output: C2Rust_Unnamed_9,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_9 {
    pub stream: uint32_t,
    pub count: ::core::ffi::c_uint,
    pub decls: [*const ::core::ffi::c_char; 4],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_ir_function_decl {
    pub return_type: *mut hlsl_type,
    pub return_var: *mut hlsl_ir_var,
    pub loc: vkd3d_shader_location,
    pub entry: list,
    pub storage_modifiers: uint32_t,
    pub func: *mut hlsl_ir_function,
    pub parameters: hlsl_func_parameters,
    pub body: hlsl_block,
    pub has_body: bool,
    pub attr_count: ::core::ffi::c_uint,
    pub attrs: *const *const hlsl_attribute,
    pub early_depth_test: bool,
    pub early_return_var: *mut hlsl_ir_var,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_attribute {
    pub name: *const ::core::ffi::c_char,
    pub instrs: hlsl_block,
    pub loc: vkd3d_shader_location,
    pub args_count: ::core::ffi::c_uint,
    pub args: [hlsl_src; 0],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_func_parameters {
    pub vars: *mut *mut hlsl_ir_var,
    pub count: size_t,
    pub capacity: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_ir_function {
    pub entry: rb_entry,
    pub name: *const ::core::ffi::c_char,
    pub overloads: list,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_profile_info {
    pub name: *const ::core::ffi::c_char,
    pub r#type: vkd3d_shader_type,
    pub major_version: ::core::ffi::c_uint,
    pub minor_version: ::core::ffi::c_uint,
    pub major_level: ::core::ffi::c_uint,
    pub minor_level: ::core::ffi::c_uint,
    pub software: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union hlsl_constant_value_component {
    pub u: uint32_t,
    pub i: int32_t,
    pub f: ::core::ffi::c_float,
    pub d: ::core::ffi::c_double,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_scope {
    pub entry: list,
    pub vars: list,
    pub types: rb_tree,
    pub upper: *mut hlsl_scope,
    pub r#loop: bool,
    pub _switch: bool,
    pub annotations: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct rb_tree {
    pub compare: rb_compare_func,
    pub root: *mut rb_entry,
}
pub type rb_compare_func = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const rb_entry,
    ) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_reg_reservation {
    pub reg_type: ::core::ffi::c_char,
    pub reg_space: ::core::ffi::c_uint,
    pub reg_index: ::core::ffi::c_uint,
    pub offset_type: ::core::ffi::c_char,
    pub offset_index: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_buffer {
    pub loc: vkd3d_shader_location,
    pub r#type: hlsl_buffer_type,
    pub name: *const ::core::ffi::c_char,
    pub modifiers: uint32_t,
    pub reservation: hlsl_reg_reservation,
    pub annotations: *mut hlsl_scope,
    pub entry: list,
    pub size: ::core::ffi::c_uint,
    pub used_size: ::core::ffi::c_uint,
    pub reg: hlsl_reg,
    pub manually_packed_elements: bool,
    pub automatically_packed_elements: bool,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct hlsl_buffer_type(pub ::core::ffi::c_uint);
impl hlsl_buffer_type {
    pub const HLSL_BUFFER_CONSTANT: Self = Self(0);
    pub const HLSL_BUFFER_TEXTURE: Self = Self(1);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_constant_defs {
    pub regs: *mut hlsl_constant_register,
    pub count: size_t,
    pub size: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_constant_register {
    pub is_int: bool,
    pub index: uint32_t,
    pub allocated_mask: uint32_t,
    pub value: [hlsl_constant_value_component; 4],
    pub loc: vkd3d_shader_location,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_10 {
    pub scalar: [*mut hlsl_type; 7],
    pub vector: [[*mut hlsl_type; 4]; 7],
    pub matrix: [[[*mut hlsl_type; 4]; 4]; 7],
    pub sampler: [*mut hlsl_type; 6],
    pub string: *mut hlsl_type,
    pub Void: *mut hlsl_type,
    pub null: *mut hlsl_type,
    pub error: *mut hlsl_type,
}
pub type rb_traverse_func = unsafe extern "C" fn(
    *mut rb_entry,
    *mut ::core::ffi::c_void,
) -> ();
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_ir_stateblock_constant {
    pub node: hlsl_ir_node,
    pub name: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_ir_sampler_state {
    pub node: hlsl_ir_node,
    pub state_block: *mut hlsl_state_block,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_ir_sync {
    pub node: hlsl_ir_node,
    pub sync_flags: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_ir_interlocked {
    pub node: hlsl_ir_node,
    pub op: hlsl_interlocked_op,
    pub dst: hlsl_deref,
    pub coords: hlsl_src,
    pub cmp_value: hlsl_src,
    pub value: hlsl_src,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_deref {
    pub var: *mut hlsl_ir_var,
    pub path_len: ::core::ffi::c_uint,
    pub path: *mut hlsl_src,
    pub rel_offset: hlsl_src,
    pub const_offset: ::core::ffi::c_uint,
    pub data_type: *mut hlsl_type,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct hlsl_interlocked_op(pub ::core::ffi::c_uint);
impl hlsl_interlocked_op {
    pub const HLSL_INTERLOCKED_ADD: Self = Self(0);
    pub const HLSL_INTERLOCKED_AND: Self = Self(1);
    pub const HLSL_INTERLOCKED_CMP_EXCH: Self = Self(2);
    pub const HLSL_INTERLOCKED_EXCH: Self = Self(3);
    pub const HLSL_INTERLOCKED_MAX: Self = Self(4);
    pub const HLSL_INTERLOCKED_MIN: Self = Self(5);
    pub const HLSL_INTERLOCKED_OR: Self = Self(6);
    pub const HLSL_INTERLOCKED_XOR: Self = Self(7);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_ir_switch {
    pub node: hlsl_ir_node,
    pub selector: hlsl_src,
    pub cases: list,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_ir_switch_case {
    pub value: ::core::ffi::c_uint,
    pub is_default: bool,
    pub body: hlsl_block,
    pub entry: list,
    pub loc: vkd3d_shader_location,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_ir_swizzle {
    pub node: hlsl_ir_node,
    pub val: hlsl_src,
    pub u: C2Rust_Unnamed_11,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2Rust_Unnamed_11 {
    pub vector: uint32_t,
    pub matrix: hlsl_matrix_swizzle,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_matrix_swizzle {
    pub components: [C2Rust_Unnamed_12; 4],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_12 {
    pub x: uint8_t,
    pub y: uint8_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_ir_store {
    pub node: hlsl_ir_node,
    pub lhs: hlsl_deref,
    pub rhs: hlsl_src,
    pub writemask: ::core::ffi::c_uchar,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_ir_resource_store {
    pub node: hlsl_ir_node,
    pub store_type: hlsl_resource_store_type,
    pub resource: hlsl_deref,
    pub byte_offset: hlsl_src,
    pub coords: hlsl_src,
    pub value: hlsl_src,
    pub writemask: uint8_t,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct hlsl_resource_store_type(pub ::core::ffi::c_uint);
impl hlsl_resource_store_type {
    pub const HLSL_RESOURCE_STORE: Self = Self(0);
    pub const HLSL_RESOURCE_STREAM_APPEND: Self = Self(1);
    pub const HLSL_RESOURCE_STREAM_RESTART: Self = Self(2);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_ir_string_constant {
    pub node: hlsl_ir_node,
    pub string: *mut ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_ir_resource_load {
    pub node: hlsl_ir_node,
    pub load_type: hlsl_resource_load_type,
    pub resource: hlsl_deref,
    pub sampler: hlsl_deref,
    pub byte_offset: hlsl_src,
    pub coords: hlsl_src,
    pub lod: hlsl_src,
    pub ddx: hlsl_src,
    pub ddy: hlsl_src,
    pub cmp: hlsl_src,
    pub sample_index: hlsl_src,
    pub texel_offset: hlsl_src,
    pub sampling_dim: hlsl_sampler_dim,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct hlsl_resource_load_type(pub ::core::ffi::c_uint);
impl hlsl_resource_load_type {
    pub const HLSL_RESOURCE_LOAD: Self = Self(0);
    pub const HLSL_RESOURCE_SAMPLE: Self = Self(1);
    pub const HLSL_RESOURCE_SAMPLE_CMP: Self = Self(2);
    pub const HLSL_RESOURCE_SAMPLE_CMP_LZ: Self = Self(3);
    pub const HLSL_RESOURCE_SAMPLE_LOD: Self = Self(4);
    pub const HLSL_RESOURCE_SAMPLE_LOD_BIAS: Self = Self(5);
    pub const HLSL_RESOURCE_SAMPLE_GRAD: Self = Self(6);
    pub const HLSL_RESOURCE_SAMPLE_PROJ: Self = Self(7);
    pub const HLSL_RESOURCE_GATHER_RED: Self = Self(8);
    pub const HLSL_RESOURCE_GATHER_GREEN: Self = Self(9);
    pub const HLSL_RESOURCE_GATHER_BLUE: Self = Self(10);
    pub const HLSL_RESOURCE_GATHER_ALPHA: Self = Self(11);
    pub const HLSL_RESOURCE_GATHER_CMP_RED: Self = Self(12);
    pub const HLSL_RESOURCE_GATHER_CMP_GREEN: Self = Self(13);
    pub const HLSL_RESOURCE_GATHER_CMP_BLUE: Self = Self(14);
    pub const HLSL_RESOURCE_GATHER_CMP_ALPHA: Self = Self(15);
    pub const HLSL_RESOURCE_SAMPLE_INFO: Self = Self(16);
    pub const HLSL_RESOURCE_RESINFO: Self = Self(17);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_ir_loop {
    pub node: hlsl_ir_node,
    pub iter: hlsl_block,
    pub body: hlsl_block,
    pub r#type: hlsl_loop_type,
    pub next_index: ::core::ffi::c_uint,
    pub unroll_limit: hlsl_src,
    pub unroll_type: hlsl_loop_unroll_type,
    pub limiter: *mut hlsl_ir_var,
    pub limiter_component: ::core::ffi::c_uint,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct hlsl_loop_unroll_type(pub ::core::ffi::c_uint);
impl hlsl_loop_unroll_type {
    pub const HLSL_LOOP_UNROLL: Self = Self(0);
    pub const HLSL_LOOP_FORCE_UNROLL: Self = Self(1);
    pub const HLSL_LOOP_FORCE_LOOP: Self = Self(2);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct hlsl_loop_type(pub ::core::ffi::c_uint);
impl hlsl_loop_type {
    pub const HLSL_LOOP_FOR: Self = Self(0);
    pub const HLSL_LOOP_WHILE: Self = Self(1);
    pub const HLSL_LOOP_DO_WHILE: Self = Self(2);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_ir_load {
    pub node: hlsl_ir_node,
    pub src: hlsl_deref,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_ir_jump {
    pub node: hlsl_ir_node,
    pub r#type: hlsl_ir_jump_type,
    pub condition: hlsl_src,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct hlsl_ir_jump_type(pub ::core::ffi::c_uint);
impl hlsl_ir_jump_type {
    pub const HLSL_IR_JUMP_BREAK: Self = Self(0);
    pub const HLSL_IR_JUMP_CONTINUE: Self = Self(1);
    pub const HLSL_IR_JUMP_DISCARD_NEG: Self = Self(2);
    pub const HLSL_IR_JUMP_DISCARD_NZ: Self = Self(3);
    pub const HLSL_IR_JUMP_RETURN: Self = Self(4);
    pub const HLSL_IR_JUMP_UNRESOLVED_CONTINUE: Self = Self(5);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_ir_index {
    pub node: hlsl_ir_node,
    pub val: hlsl_src,
    pub idx: hlsl_src,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_ir_if {
    pub node: hlsl_ir_node,
    pub condition: hlsl_src,
    pub then_block: hlsl_block,
    pub else_block: hlsl_block,
    pub flatten_type: hlsl_if_flatten_type,
    pub is_loop_conditional: bool,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct hlsl_if_flatten_type(pub ::core::ffi::c_uint);
impl hlsl_if_flatten_type {
    pub const HLSL_IF_FLATTEN_DEFAULT: Self = Self(0);
    pub const HLSL_IF_FORCE_FLATTEN: Self = Self(1);
    pub const HLSL_IF_FORCE_BRANCH: Self = Self(2);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_ir_expr {
    pub node: hlsl_ir_node,
    pub op: hlsl_ir_expr_op,
    pub operands: [hlsl_src; 3],
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct hlsl_ir_expr_op(pub ::core::ffi::c_uint);
impl hlsl_ir_expr_op {
    pub const HLSL_OP0_ERROR: Self = Self(0);
    pub const HLSL_OP0_VOID: Self = Self(1);
    pub const HLSL_OP0_RASTERIZER_SAMPLE_COUNT: Self = Self(2);
    pub const HLSL_OP1_ABS: Self = Self(3);
    pub const HLSL_OP1_BIT_NOT: Self = Self(4);
    pub const HLSL_OP1_CAST: Self = Self(5);
    pub const HLSL_OP1_CEIL: Self = Self(6);
    pub const HLSL_OP1_CLZ: Self = Self(7);
    pub const HLSL_OP1_COS: Self = Self(8);
    pub const HLSL_OP1_COS_REDUCED: Self = Self(9);
    pub const HLSL_OP1_COUNTBITS: Self = Self(10);
    pub const HLSL_OP1_CTZ: Self = Self(11);
    pub const HLSL_OP1_DSX: Self = Self(12);
    pub const HLSL_OP1_DSX_COARSE: Self = Self(13);
    pub const HLSL_OP1_DSX_FINE: Self = Self(14);
    pub const HLSL_OP1_DSY: Self = Self(15);
    pub const HLSL_OP1_DSY_COARSE: Self = Self(16);
    pub const HLSL_OP1_DSY_FINE: Self = Self(17);
    pub const HLSL_OP1_EXP2: Self = Self(18);
    pub const HLSL_OP1_F16TOF32: Self = Self(19);
    pub const HLSL_OP1_F32TOF16: Self = Self(20);
    pub const HLSL_OP1_FIND_MSB: Self = Self(21);
    pub const HLSL_OP1_FLOOR: Self = Self(22);
    pub const HLSL_OP1_FRACT: Self = Self(23);
    pub const HLSL_OP1_ISINF: Self = Self(24);
    pub const HLSL_OP1_LOG2: Self = Self(25);
    pub const HLSL_OP1_LOGIC_NOT: Self = Self(26);
    pub const HLSL_OP1_NOISE: Self = Self(27);
    pub const HLSL_OP1_NEG: Self = Self(28);
    pub const HLSL_OP1_RCP: Self = Self(29);
    pub const HLSL_OP1_REINTERPRET: Self = Self(30);
    pub const HLSL_OP1_ROUND: Self = Self(31);
    pub const HLSL_OP1_RSQ: Self = Self(32);
    pub const HLSL_OP1_SAT: Self = Self(33);
    pub const HLSL_OP1_SIN: Self = Self(34);
    pub const HLSL_OP1_SIN_REDUCED: Self = Self(35);
    pub const HLSL_OP1_SQRT: Self = Self(36);
    pub const HLSL_OP1_TRUNC: Self = Self(37);
    pub const HLSL_OP2_ADD: Self = Self(38);
    pub const HLSL_OP2_BIT_AND: Self = Self(39);
    pub const HLSL_OP2_BIT_OR: Self = Self(40);
    pub const HLSL_OP2_BIT_XOR: Self = Self(41);
    pub const HLSL_OP2_DIV: Self = Self(42);
    pub const HLSL_OP2_DOT: Self = Self(43);
    pub const HLSL_OP2_EQUAL: Self = Self(44);
    pub const HLSL_OP2_GEQUAL: Self = Self(45);
    pub const HLSL_OP2_LESS: Self = Self(46);
    pub const HLSL_OP2_LOGIC_AND: Self = Self(47);
    pub const HLSL_OP2_LOGIC_OR: Self = Self(48);
    pub const HLSL_OP2_LSHIFT: Self = Self(49);
    pub const HLSL_OP2_MAX: Self = Self(50);
    pub const HLSL_OP2_MIN: Self = Self(51);
    pub const HLSL_OP2_MOD: Self = Self(52);
    pub const HLSL_OP2_MUL: Self = Self(53);
    pub const HLSL_OP2_NEQUAL: Self = Self(54);
    pub const HLSL_OP2_RSHIFT: Self = Self(55);
    pub const HLSL_OP2_SLT: Self = Self(56);
    pub const HLSL_OP3_DP2ADD: Self = Self(57);
    pub const HLSL_OP3_CMP: Self = Self(58);
    pub const HLSL_OP3_TERNARY: Self = Self(59);
    pub const HLSL_OP3_MAD: Self = Self(60);
    // 既存の演算子番号は他の翻訳単位と共有する。
    pub const HLSL_OP2_POW: Self = Self(61);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_ir_constant {
    pub node: hlsl_ir_node,
    pub value: hlsl_constant_value,
    pub reg: hlsl_reg,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_constant_value {
    pub u: [hlsl_constant_value_component; 4],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_ir_call {
    pub node: hlsl_ir_node,
    pub decl: *mut hlsl_ir_function_decl,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_13 {
    pub name: *const ::core::ffi::c_char,
    pub version: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_14 {
    pub name: [::core::ffi::c_char; 20],
    pub class: hlsl_type_class,
    pub base_type: hlsl_base_type,
    pub dimx: ::core::ffi::c_uint,
    pub dimy: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_struct {
    pub r#type: vkd3d_shader_structure_type,
    pub next: *const ::core::ffi::c_void,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct hlsl_regset(pub ::core::ffi::c_uint);
impl hlsl_regset {
    pub const HLSL_REGSET_SAMPLERS: Self = Self(0);
    pub const HLSL_REGSET_TEXTURES: Self = Self(1);
    pub const HLSL_REGSET_UAVS: Self = Self(2);
    pub const HLSL_REGSET_STREAM_OUTPUTS: Self = Self(3);
    pub const HLSL_REGSET_LAST_OBJECT: Self = Self(3);
    pub const HLSL_REGSET_NUMERIC: Self = Self(4);
    pub const HLSL_REGSET_LAST: Self = Self(4);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_resource_load_params {
    pub format: *mut hlsl_type,
    pub r#type: hlsl_resource_load_type,
    pub resource: *mut hlsl_ir_node,
    pub sampler: *mut hlsl_ir_node,
    pub coords: *mut hlsl_ir_node,
    pub lod: *mut hlsl_ir_node,
    pub ddx: *mut hlsl_ir_node,
    pub ddy: *mut hlsl_ir_node,
    pub cmp: *mut hlsl_ir_node,
    pub sample_index: *mut hlsl_ir_node,
    pub texel_offset: *mut hlsl_ir_node,
    pub sampling_dim: hlsl_sampler_dim,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_15 {
    pub src: *const hlsl_ir_node,
    pub dst: *mut hlsl_ir_node,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct clone_instr_map {
    pub instrs: *mut C2Rust_Unnamed_15,
    pub count: size_t,
    pub capacity: size_t,
}
static mut swizzles: [::core::ffi::c_uint; 16] = [0; 16];
pub const VKD3D_DEBUG_ENV_NAME: [::core::ffi::c_char; 19] = unsafe {
    ::core::mem::transmute::<
        [u8; 19],
        [::core::ffi::c_char; 19],
    >(*b"VKD3D_SHADER_DEBUG\0")
};
pub const UINT_MAX: ::core::ffi::c_uint = (__INT_MAX__ as ::core::ffi::c_uint)
    .wrapping_mul(2 as ::core::ffi::c_uint)
    .wrapping_add(1 as ::core::ffi::c_uint);
pub const r#true: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const r#false: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const __LC_CTYPE: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const __LC_NUMERIC: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const __LC_TIME: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const __LC_COLLATE: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const __LC_MONETARY: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const __LC_MESSAGES: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const __LC_PAPER: ::core::ffi::c_int = 7 as ::core::ffi::c_int;
pub const __LC_NAME: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const __LC_ADDRESS: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const __LC_TELEPHONE: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const __LC_MEASUREMENT: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const __LC_IDENTIFICATION: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn align(mut addr: uint64_t, mut alignment: size_t) -> uint64_t {
    return addr.wrapping_add((alignment as uint64_t).wrapping_sub(1 as uint64_t))
        & !(alignment as uint64_t).wrapping_sub(1 as uint64_t);
}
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
unsafe extern "C" fn ascii_isupper(mut c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return ('A' as ::core::ffi::c_int <= c && c <= 'Z' as ::core::ffi::c_int)
        as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn ascii_tolower(mut c: ::core::ffi::c_int) -> ::core::ffi::c_int {
    return if ascii_isupper(c) != 0 {
        c - 'A' as ::core::ffi::c_int + 'a' as ::core::ffi::c_int
    } else {
        c
    };
}
#[inline]
unsafe extern "C" fn ascii_strcasecmp(
    mut a: *const ::core::ffi::c_char,
    mut b: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut c_a: ::core::ffi::c_int = 0;
    let mut c_b: ::core::ffi::c_int = 0;
    loop {
        let c2rust_fresh0 = a;
        a = a.offset(1);
        c_a = ascii_tolower(*c2rust_fresh0 as ::core::ffi::c_int);
        let c2rust_fresh1 = b;
        b = b.offset(1);
        c_b = ascii_tolower(*c2rust_fresh1 as ::core::ffi::c_int);
        if !(c_a == c_b && c_a != '\0' as ::core::ffi::c_int) {
            break;
        }
    }
    return c_a - c_b;
}
#[inline]
unsafe extern "C" fn vkd3d_malloc(mut size: size_t) -> *mut ::core::ffi::c_void {
    let mut ptr: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    ptr = malloc(size);
    if ptr.is_null() {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"vkd3d_malloc\0".as_ptr() as *const ::core::ffi::c_char,
            b"Out of memory.\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    return ptr;
}
#[inline]
unsafe extern "C" fn vkd3d_calloc(
    mut count: size_t,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut ptr: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
        ::core::ffi::c_void,
    >();
    if !(size == 0 || count <= (!(0 as ::core::ffi::c_int as size_t)).wrapping_div(size))
    {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"vkd3d_calloc\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"!size || count <= ~(size_t)0 / size\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    ptr = calloc(count, size);
    if ptr.is_null() {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"vkd3d_calloc\0".as_ptr() as *const ::core::ffi::c_char,
            b"Out of memory.\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    return ptr;
}
#[inline]
unsafe extern "C" fn vkd3d_free(mut ptr: *mut ::core::ffi::c_void) {
    free(ptr);
}
#[inline]
unsafe extern "C" fn vkd3d_strdup(
    mut string: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut len: size_t = strlen(string).wrapping_add(1 as size_t);
    let mut ptr: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    ptr = vkd3d_malloc(len) as *mut ::core::ffi::c_char;
    if !ptr.is_null() {
        memcpy(
            ptr as *mut ::core::ffi::c_void,
            string as *const ::core::ffi::c_void,
            len,
        );
    }
    return ptr;
}
pub const VKD3D_SHADER_SWIZZLE_MASK: ::core::ffi::c_uint = 0xff as ::core::ffi::c_uint;
#[inline]
unsafe extern "C" fn list_add_before(mut elem: *mut list, mut to_add: *mut list) {
    (*to_add).next = elem;
    (*to_add).prev = (*elem).prev;
    (*(*elem).prev).next = to_add;
    (*elem).prev = to_add;
}
#[inline]
unsafe extern "C" fn list_add_tail(mut list: *mut list, mut elem: *mut list) {
    list_add_before(list, elem);
}
#[inline]
unsafe extern "C" fn list_remove(mut elem: *mut list) {
    (*(*elem).next).prev = (*elem).prev;
    (*(*elem).prev).next = (*elem).next;
}
#[inline]
unsafe extern "C" fn list_next(
    mut list: *const list,
    mut elem: *const list,
) -> *mut list {
    let mut ret: *mut list = (*elem).next;
    if (*elem).next == list as *mut list {
        ret = ::core::ptr::null_mut::<list>();
    }
    return ret;
}
#[inline]
unsafe extern "C" fn list_head(mut list: *const list) -> *mut list {
    return list_next(list, list);
}
#[inline]
unsafe extern "C" fn list_empty(mut list: *const list) -> ::core::ffi::c_int {
    return ((*list).next == list as *mut list) as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn list_init(mut list: *mut list) {
    (*list).prev = list;
    (*list).next = (*list).prev;
}
#[inline]
unsafe extern "C" fn list_move_before(mut dst: *mut list, mut src: *mut list) {
    if list_empty(src) != 0 {
        return;
    }
    (*(*dst).prev).next = (*src).next;
    (*(*src).next).prev = (*dst).prev;
    (*dst).prev = (*src).prev;
    (*(*src).prev).next = dst;
    list_init(src);
}
#[inline]
unsafe extern "C" fn list_move_after(mut dst: *mut list, mut src: *mut list) {
    if list_empty(src) != 0 {
        return;
    }
    (*(*dst).next).prev = (*src).prev;
    (*(*src).prev).next = (*dst).next;
    (*dst).next = (*src).next;
    (*(*src).next).prev = dst;
    list_init(src);
}
#[inline]
unsafe extern "C" fn list_move_head(mut dst: *mut list, mut src: *mut list) {
    list_move_after(dst, src);
}
#[inline]
unsafe extern "C" fn list_move_tail(mut dst: *mut list, mut src: *mut list) {
    list_move_before(dst, src);
}
pub const LC_CTYPE_MASK: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << __LC_CTYPE;
pub const LC_NUMERIC_MASK: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << __LC_NUMERIC;
pub const LC_TIME_MASK: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << __LC_TIME;
pub const LC_COLLATE_MASK: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << __LC_COLLATE;
pub const LC_MONETARY_MASK: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << __LC_MONETARY;
pub const LC_MESSAGES_MASK: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << __LC_MESSAGES;
pub const LC_PAPER_MASK: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << __LC_PAPER;
pub const LC_NAME_MASK: ::core::ffi::c_int = (1 as ::core::ffi::c_int) << __LC_NAME;
pub const LC_ADDRESS_MASK: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << __LC_ADDRESS;
pub const LC_TELEPHONE_MASK: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << __LC_TELEPHONE;
pub const LC_MEASUREMENT_MASK: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << __LC_MEASUREMENT;
pub const LC_IDENTIFICATION_MASK: ::core::ffi::c_int = (1 as ::core::ffi::c_int)
    << __LC_IDENTIFICATION;
pub const LC_ALL_MASK: ::core::ffi::c_int = LC_CTYPE_MASK | LC_NUMERIC_MASK
    | LC_TIME_MASK | LC_COLLATE_MASK | LC_MONETARY_MASK | LC_MESSAGES_MASK
    | LC_PAPER_MASK | LC_NAME_MASK | LC_ADDRESS_MASK | LC_TELEPHONE_MASK
    | LC_MEASUREMENT_MASK | LC_IDENTIFICATION_MASK;
pub const VKD3DSP_WRITEMASK_ALL: ::core::ffi::c_uint = 0xf as ::core::ffi::c_uint;
#[inline]
unsafe extern "C" fn vsir_swizzle_get_component(
    mut swizzle: uint32_t,
    mut idx: ::core::ffi::c_uint,
) -> ::core::ffi::c_uint {
    return swizzle as ::core::ffi::c_uint >> (8 as ::core::ffi::c_uint).wrapping_mul(idx)
        & VKD3D_SHADER_SWIZZLE_MASK;
}
#[inline]
unsafe extern "C" fn vsir_swizzle_set_component(
    mut swizzle: *mut uint32_t,
    mut idx: ::core::ffi::c_uint,
    mut component: ::core::ffi::c_uint,
) {
    *swizzle = (*swizzle as ::core::ffi::c_uint
        & !(VKD3D_SHADER_SWIZZLE_MASK << (8 as ::core::ffi::c_uint).wrapping_mul(idx)))
        as uint32_t;
    *swizzle = (*swizzle as ::core::ffi::c_uint
        | component << (8 as ::core::ffi::c_uint).wrapping_mul(idx)) as uint32_t;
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
    return NULL_0;
}
pub const RB_FLAG_RED: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn rb_is_red(mut entry: *mut rb_entry) -> ::core::ffi::c_int {
    return (!entry.is_null() && (*entry).flags & RB_FLAG_RED as ::core::ffi::c_uint != 0)
        as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn rb_rotate_left(mut tree: *mut rb_tree, mut e: *mut rb_entry) {
    let mut right: *mut rb_entry = (*e).right;
    if (*e).parent.is_null() {
        (*tree).root = right;
    } else if (*(*e).parent).left == e {
        (*(*e).parent).left = right;
    } else {
        (*(*e).parent).right = right;
    }
    (*e).right = (*right).left;
    if !(*e).right.is_null() {
        (*(*e).right).parent = e;
    }
    (*right).left = e;
    (*right).parent = (*e).parent;
    (*e).parent = right;
}
#[inline]
unsafe extern "C" fn rb_rotate_right(mut tree: *mut rb_tree, mut e: *mut rb_entry) {
    let mut left: *mut rb_entry = (*e).left;
    if (*e).parent.is_null() {
        (*tree).root = left;
    } else if (*(*e).parent).left == e {
        (*(*e).parent).left = left;
    } else {
        (*(*e).parent).right = left;
    }
    (*e).left = (*left).right;
    if !(*e).left.is_null() {
        (*(*e).left).parent = e;
    }
    (*left).right = e;
    (*left).parent = (*e).parent;
    (*e).parent = left;
}
#[inline]
unsafe extern "C" fn rb_flip_color(mut entry: *mut rb_entry) {
    (*entry).flags ^= RB_FLAG_RED as ::core::ffi::c_uint;
    (*(*entry).left).flags ^= RB_FLAG_RED as ::core::ffi::c_uint;
    (*(*entry).right).flags ^= RB_FLAG_RED as ::core::ffi::c_uint;
}
#[inline]
unsafe extern "C" fn rb_postorder_head(mut iter: *mut rb_entry) -> *mut rb_entry {
    if iter.is_null() {
        return ::core::ptr::null_mut::<rb_entry>();
    }
    loop {
        while !(*iter).left.is_null() {
            iter = (*iter).left;
        }
        if (*iter).right.is_null() {
            return iter;
        }
        iter = (*iter).right;
    };
}
#[inline]
unsafe extern "C" fn rb_postorder_next(mut iter: *mut rb_entry) -> *mut rb_entry {
    if (*crate::required(iter)).parent.is_null() {
        return ::core::ptr::null_mut::<rb_entry>();
    }
    if iter == (*(*crate::required(iter)).parent).right || (*(*crate::required(iter)).parent).right.is_null() {
        return (*crate::required(iter)).parent;
    }
    return rb_postorder_head((*(*crate::required(iter)).parent).right);
}
#[inline]
unsafe extern "C" fn rb_postorder(
    mut tree: *mut rb_tree,
    mut callback: Option<rb_traverse_func>,
    mut context: *mut ::core::ffi::c_void,
) {
    let mut entry: *mut rb_entry = rb_postorder_head((*tree).root);
    let mut next: *mut rb_entry = ::core::ptr::null_mut::<rb_entry>();
    while !entry.is_null() {
        next = rb_postorder_next(entry);
        callback.expect("non-null function pointer")(entry, context);
        entry = next;
    }
}
#[inline]
unsafe extern "C" fn rb_init(mut tree: *mut rb_tree, mut compare: rb_compare_func) {
    (*tree).compare = compare;
    (*tree).root = ::core::ptr::null_mut::<rb_entry>();
}
#[inline]
unsafe extern "C" fn rb_clear(
    mut tree: *mut rb_tree,
    mut callback: Option<rb_traverse_func>,
    mut context: *mut ::core::ffi::c_void,
) {
    if { callback }.is_some() {
        rb_postorder(tree, callback, context);
    }
    (*tree).root = ::core::ptr::null_mut::<rb_entry>();
}
#[inline]
unsafe extern "C" fn rb_destroy(
    mut tree: *mut rb_tree,
    mut callback: Option<rb_traverse_func>,
    mut context: *mut ::core::ffi::c_void,
) {
    rb_clear(tree, callback, context);
}
#[inline]
unsafe extern "C" fn rb_get(
    mut tree: *const rb_tree,
    mut key: *const ::core::ffi::c_void,
) -> *mut rb_entry {
    let mut entry: *mut rb_entry = (*tree).root;
    while !entry.is_null() {
        let mut c: ::core::ffi::c_int = (*tree)
            .compare
            .expect("non-null function pointer")(key, entry);
        if c == 0 {
            return entry;
        }
        entry = if c < 0 as ::core::ffi::c_int { (*entry).left } else { (*entry).right };
    }
    return ::core::ptr::null_mut::<rb_entry>();
}
#[inline]
unsafe extern "C" fn rb_put(
    mut tree: *mut rb_tree,
    mut key: *const ::core::ffi::c_void,
    mut entry: *mut rb_entry,
) -> ::core::ffi::c_int {
    let mut iter: *mut *mut rb_entry = &raw mut (*tree).root;
    let mut parent: *mut rb_entry = (*tree).root;
    while !(*iter).is_null() {
        let mut c: ::core::ffi::c_int = 0;
        parent = *iter;
        c = (*tree).compare.expect("non-null function pointer")(key, parent);
        if c == 0 {
            return -1 as ::core::ffi::c_int
        } else if c < 0 as ::core::ffi::c_int {
            iter = &raw mut (*parent).left;
        } else {
            iter = &raw mut (*parent).right;
        }
    }
    (*entry).flags = RB_FLAG_RED as ::core::ffi::c_uint;
    (*entry).parent = parent;
    (*entry).left = ::core::ptr::null_mut::<rb_entry>();
    (*entry).right = ::core::ptr::null_mut::<rb_entry>();
    *iter = entry;
    while rb_is_red((*entry).parent) != 0 {
        if (*entry).parent == (*(*(*entry).parent).parent).left {
            if rb_is_red((*(*(*entry).parent).parent).right) != 0 {
                rb_flip_color((*(*entry).parent).parent);
                entry = (*(*entry).parent).parent;
            } else {
                if entry == (*(*entry).parent).right {
                    entry = (*entry).parent;
                    rb_rotate_left(tree, entry);
                }
                (*(*entry).parent).flags &= !RB_FLAG_RED as ::core::ffi::c_uint;
                (*(*(*entry).parent).parent).flags |= RB_FLAG_RED as ::core::ffi::c_uint;
                rb_rotate_right(tree, (*(*entry).parent).parent);
            }
        } else if rb_is_red((*(*(*entry).parent).parent).left) != 0 {
            rb_flip_color((*(*entry).parent).parent);
            entry = (*(*entry).parent).parent;
        } else {
            if entry == (*(*entry).parent).left {
                entry = (*entry).parent;
                rb_rotate_right(tree, entry);
            }
            (*(*entry).parent).flags &= !RB_FLAG_RED as ::core::ffi::c_uint;
            (*(*(*entry).parent).parent).flags |= RB_FLAG_RED as ::core::ffi::c_uint;
            rb_rotate_left(tree, (*(*entry).parent).parent);
        }
    }
    (*(*tree).root).flags &= !RB_FLAG_RED as ::core::ffi::c_uint;
    return 0 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn hlsl_swizzle_get_component(
    mut swizzle: uint32_t,
    mut idx: ::core::ffi::c_uint,
) -> ::core::ffi::c_uint {
    return vsir_swizzle_get_component(swizzle, idx);
}
#[inline]
unsafe extern "C" fn hlsl_swizzle_set_component(
    mut swizzle: *mut uint32_t,
    mut idx: ::core::ffi::c_uint,
    mut component: ::core::ffi::c_uint,
) {
    vsir_swizzle_set_component(swizzle, idx, component);
}
pub const HLSL_STORAGE_EXTERN: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const HLSL_STORAGE_NOINTERPOLATION: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const HLSL_MODIFIER_PRECISE: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const HLSL_STORAGE_SHARED: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const HLSL_STORAGE_GROUPSHARED: ::core::ffi::c_int = 0x10 as ::core::ffi::c_int;
pub const HLSL_STORAGE_STATIC: ::core::ffi::c_int = 0x20 as ::core::ffi::c_int;
pub const HLSL_STORAGE_UNIFORM: ::core::ffi::c_int = 0x40 as ::core::ffi::c_int;
pub const HLSL_MODIFIER_VOLATILE: ::core::ffi::c_int = 0x80 as ::core::ffi::c_int;
pub const HLSL_MODIFIER_CONST: ::core::ffi::c_int = 0x100 as ::core::ffi::c_int;
pub const HLSL_MODIFIER_ROW_MAJOR: ::core::ffi::c_int = 0x200 as ::core::ffi::c_int;
pub const HLSL_MODIFIER_COLUMN_MAJOR: ::core::ffi::c_int = 0x400 as ::core::ffi::c_int;
pub const HLSL_STORAGE_IN: ::core::ffi::c_int = 0x800 as ::core::ffi::c_int;
pub const HLSL_STORAGE_OUT: ::core::ffi::c_int = 0x1000 as ::core::ffi::c_int;
pub const HLSL_STORAGE_CENTROID: ::core::ffi::c_int = 0x4000 as ::core::ffi::c_int;
pub const HLSL_STORAGE_NOPERSPECTIVE: ::core::ffi::c_int = 0x8000 as ::core::ffi::c_int;
pub const HLSL_STORAGE_LINEAR: ::core::ffi::c_int = 0x10000 as ::core::ffi::c_int;
pub const HLSL_PRIMITIVE_POINT: ::core::ffi::c_int = 0x400000 as ::core::ffi::c_int;
pub const HLSL_PRIMITIVE_LINE: ::core::ffi::c_int = 0x800000 as ::core::ffi::c_int;
pub const HLSL_PRIMITIVE_TRIANGLE: ::core::ffi::c_int = 0x1000000 as ::core::ffi::c_int;
pub const HLSL_PRIMITIVE_LINEADJ: ::core::ffi::c_int = 0x2000000 as ::core::ffi::c_int;
pub const HLSL_PRIMITIVE_TRIANGLEADJ: ::core::ffi::c_int = 0x4000000
    as ::core::ffi::c_int;
pub const HLSL_MODIFIERS_MAJORITY_MASK: ::core::ffi::c_int = HLSL_MODIFIER_ROW_MAJOR
    | HLSL_MODIFIER_COLUMN_MAJOR;
pub const HLSL_PRIMITIVE_MODIFIERS_MASK: ::core::ffi::c_int = HLSL_PRIMITIVE_POINT
    | HLSL_PRIMITIVE_LINE | HLSL_PRIMITIVE_TRIANGLE | HLSL_PRIMITIVE_LINEADJ
    | HLSL_PRIMITIVE_TRIANGLEADJ;
pub const HLSL_ARRAY_ELEMENTS_COUNT_IMPLICIT: ::core::ffi::c_int = 0
    as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn hlsl_func_parameters_cleanup(mut p: *mut hlsl_func_parameters) {
    vkd3d_free((*p).vars as *mut ::core::ffi::c_void);
}
pub const HLSL_MAX_OPERANDS: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn hlsl_deref_is_lowered(mut deref: *const hlsl_deref) -> bool {
    return !(*deref).data_type.is_null();
}
#[inline]
unsafe extern "C" fn hlsl_ir_call(mut node: *const hlsl_ir_node) -> *mut hlsl_ir_call {
    if !((*node).r#type.0 == hlsl_ir_node_type::HLSL_IR_CALL.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_ir_call\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"node->type == HLSL_IR_CALL\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    return (node as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_call;
}
#[inline]
unsafe extern "C" fn hlsl_ir_constant(
    mut node: *const hlsl_ir_node,
) -> *mut hlsl_ir_constant {
    if !((*crate::required(node)).r#type.0 == hlsl_ir_node_type::HLSL_IR_CONSTANT.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_ir_constant\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"node->type == HLSL_IR_CONSTANT\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    return (node as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_constant;
}
#[inline]
unsafe extern "C" fn hlsl_ir_string_constant(
    mut node: *const hlsl_ir_node,
) -> *mut hlsl_ir_string_constant {
    if !((*node).r#type.0 == hlsl_ir_node_type::HLSL_IR_STRING_CONSTANT.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_ir_string_constant\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"node->type == HLSL_IR_STRING_CONSTANT\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    return (node as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_string_constant;
}
#[inline]
unsafe extern "C" fn hlsl_ir_expr(mut node: *const hlsl_ir_node) -> *mut hlsl_ir_expr {
    if !((*node).r#type.0 == hlsl_ir_node_type::HLSL_IR_EXPR.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_ir_expr\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"node->type == HLSL_IR_EXPR\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    return (node as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_expr;
}
#[inline]
unsafe extern "C" fn hlsl_ir_if(mut node: *const hlsl_ir_node) -> *mut hlsl_ir_if {
    if !((*node).r#type.0 == hlsl_ir_node_type::HLSL_IR_IF.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_ir_if\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"node->type == HLSL_IR_IF\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    return (node as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_if;
}
#[inline]
unsafe extern "C" fn hlsl_ir_jump(mut node: *const hlsl_ir_node) -> *mut hlsl_ir_jump {
    if !((*node).r#type.0 == hlsl_ir_node_type::HLSL_IR_JUMP.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_ir_jump\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"node->type == HLSL_IR_JUMP\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    return (node as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_jump;
}
#[inline]
unsafe extern "C" fn hlsl_ir_load(mut node: *const hlsl_ir_node) -> *mut hlsl_ir_load {
    if !((*node).r#type.0 == hlsl_ir_node_type::HLSL_IR_LOAD.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_ir_load\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"node->type == HLSL_IR_LOAD\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    return (node as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_load;
}
#[inline]
unsafe extern "C" fn hlsl_ir_loop(mut node: *const hlsl_ir_node) -> *mut hlsl_ir_loop {
    if !((*crate::required(node)).r#type.0 == hlsl_ir_node_type::HLSL_IR_LOOP.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_ir_loop\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"node->type == HLSL_IR_LOOP\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    return (node as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_loop;
}
#[inline]
unsafe extern "C" fn hlsl_ir_resource_load(
    mut node: *const hlsl_ir_node,
) -> *mut hlsl_ir_resource_load {
    if !((*node).r#type.0 == hlsl_ir_node_type::HLSL_IR_RESOURCE_LOAD.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_ir_resource_load\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"node->type == HLSL_IR_RESOURCE_LOAD\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    return (node as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_resource_load;
}
#[inline]
unsafe extern "C" fn hlsl_ir_resource_store(
    mut node: *const hlsl_ir_node,
) -> *mut hlsl_ir_resource_store {
    if !((*node).r#type.0 == hlsl_ir_node_type::HLSL_IR_RESOURCE_STORE.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_ir_resource_store\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"node->type == HLSL_IR_RESOURCE_STORE\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    return (node as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_resource_store;
}
#[inline]
unsafe extern "C" fn hlsl_ir_store(mut node: *const hlsl_ir_node) -> *mut hlsl_ir_store {
    if !((*node).r#type.0 == hlsl_ir_node_type::HLSL_IR_STORE.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_ir_store\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"node->type == HLSL_IR_STORE\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    return (node as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_store;
}
#[inline]
unsafe extern "C" fn hlsl_ir_swizzle(
    mut node: *const hlsl_ir_node,
) -> *mut hlsl_ir_swizzle {
    if !((*node).r#type.0 == hlsl_ir_node_type::HLSL_IR_SWIZZLE.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_ir_swizzle\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"node->type == HLSL_IR_SWIZZLE\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    return (node as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_swizzle;
}
#[inline]
unsafe extern "C" fn hlsl_ir_index(mut node: *const hlsl_ir_node) -> *mut hlsl_ir_index {
    if !((*node).r#type.0 == hlsl_ir_node_type::HLSL_IR_INDEX.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_ir_index\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"node->type == HLSL_IR_INDEX\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    return (node as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_index;
}
#[inline]
unsafe extern "C" fn hlsl_ir_switch(
    mut node: *const hlsl_ir_node,
) -> *mut hlsl_ir_switch {
    if !((*node).r#type.0 == hlsl_ir_node_type::HLSL_IR_SWITCH.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_ir_switch\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"node->type == HLSL_IR_SWITCH\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    return (node as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_switch;
}
#[inline]
unsafe extern "C" fn hlsl_ir_interlocked(
    mut node: *const hlsl_ir_node,
) -> *mut hlsl_ir_interlocked {
    if !((*node).r#type.0 == hlsl_ir_node_type::HLSL_IR_INTERLOCKED.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_ir_interlocked\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"node->type == HLSL_IR_INTERLOCKED\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    return (node as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_interlocked;
}
#[inline]
unsafe extern "C" fn hlsl_ir_sync(mut node: *const hlsl_ir_node) -> *mut hlsl_ir_sync {
    if !((*node).r#type.0 == hlsl_ir_node_type::HLSL_IR_SYNC.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_ir_sync\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"node->type == HLSL_IR_SYNC\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    return (node as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_sync;
}
#[inline]
unsafe extern "C" fn hlsl_ir_compile(
    mut node: *const hlsl_ir_node,
) -> *mut hlsl_ir_compile {
    if !((*node).r#type.0 == hlsl_ir_node_type::HLSL_IR_COMPILE.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_ir_compile\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"node->type == HLSL_IR_COMPILE\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    return (node as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_compile;
}
#[inline]
unsafe extern "C" fn hlsl_ir_sampler_state(
    mut node: *const hlsl_ir_node,
) -> *mut hlsl_ir_sampler_state {
    if !((*node).r#type.0 == hlsl_ir_node_type::HLSL_IR_SAMPLER_STATE.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_ir_sampler_state\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"node->type == HLSL_IR_SAMPLER_STATE\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    return (node as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_sampler_state;
}
#[inline]
unsafe extern "C" fn hlsl_ir_stateblock_constant(
    mut node: *const hlsl_ir_node,
) -> *mut hlsl_ir_stateblock_constant {
    if !((*node).r#type.0 == hlsl_ir_node_type::HLSL_IR_STATEBLOCK_CONSTANT.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_ir_stateblock_constant\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"node->type == HLSL_IR_STATEBLOCK_CONSTANT\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    return (node as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulong as isize))
        as *mut hlsl_ir_stateblock_constant;
}
#[inline]
unsafe extern "C" fn hlsl_block_init(mut block: *mut hlsl_block) {
    list_init(&raw mut (*block).instrs);
    (*block).value = ::core::ptr::null_mut::<hlsl_ir_node>();
}
#[inline]
unsafe extern "C" fn hlsl_block_add_instr(
    mut block: *mut hlsl_block,
    mut instr: *mut hlsl_ir_node,
) {
    list_add_tail(&raw mut (*block).instrs, &raw mut (*crate::required(instr)).entry);
    (*block).value = if !(*crate::required(instr)).data_type.is_null() {
        instr
    } else {
        ::core::ptr::null_mut::<hlsl_ir_node>()
    };
}
#[inline]
unsafe extern "C" fn hlsl_block_add_block(
    mut block: *mut hlsl_block,
    mut add: *mut hlsl_block,
) {
    list_move_tail(&raw mut (*block).instrs, &raw mut (*add).instrs);
    (*block).value = (*add).value;
}
#[inline]
unsafe extern "C" fn hlsl_src_from_node(
    mut src: *mut hlsl_src,
    mut node: *mut hlsl_ir_node,
) {
    (*src).node = node;
    if !node.is_null() {
        list_add_tail(&raw mut (*crate::required(node)).uses, &raw mut (*src).entry);
    }
}
#[inline]
unsafe extern "C" fn hlsl_src_remove(mut src: *mut hlsl_src) {
    if !(*src).node.is_null() {
        list_remove(&raw mut (*src).entry);
    }
    (*src).node = ::core::ptr::null_mut::<hlsl_ir_node>();
}
#[inline]
unsafe extern "C" fn hlsl_alloc(
    mut ctx: *mut hlsl_ctx,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut ptr: *mut ::core::ffi::c_void = vkd3d_calloc(1 as size_t, size);
    if ptr.is_null() {
        (*ctx).result = vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY.0;
    }
    return ptr;
}
#[inline]
unsafe extern "C" fn hlsl_calloc(
    mut ctx: *mut hlsl_ctx,
    mut count: size_t,
    mut size: size_t,
) -> *mut ::core::ffi::c_void {
    let mut ptr: *mut ::core::ffi::c_void = vkd3d_calloc(count, size);
    if ptr.is_null() {
        (*ctx).result = vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY.0;
    }
    return ptr;
}
#[inline]
unsafe extern "C" fn hlsl_strdup(
    mut ctx: *mut hlsl_ctx,
    mut string: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut ptr: *mut ::core::ffi::c_char = vkd3d_strdup(string);
    if ptr.is_null() {
        (*ctx).result = vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY.0;
    }
    return ptr;
}
#[inline]
unsafe extern "C" fn hlsl_array_reserve(
    mut ctx: *mut hlsl_ctx,
    mut elements: *mut *mut ::core::ffi::c_void,
    mut capacity: *mut size_t,
    mut element_count: size_t,
    mut element_size: size_t,
) -> bool {
    let mut ret: bool = vkd3d_array_reserve(
        elements,
        capacity,
        element_count,
        element_size,
    );
    if !ret {
        (*ctx).result = vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY.0;
    }
    return ret;
}
#[inline]
unsafe extern "C" fn hlsl_get_string_buffer(
    mut ctx: *mut hlsl_ctx,
) -> *mut vkd3d_string_buffer {
    let mut ret: *mut vkd3d_string_buffer = vkd3d_string_buffer_get(
        &raw mut (*ctx).string_buffers,
    );
    if ret.is_null() {
        (*ctx).result = vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY.0;
    }
    return ret;
}
#[inline]
unsafe extern "C" fn hlsl_release_string_buffer(
    mut ctx: *mut hlsl_ctx,
    mut buffer: *mut vkd3d_string_buffer,
) {
    vkd3d_string_buffer_release(&raw mut (*ctx).string_buffers, buffer);
}
#[inline]
unsafe extern "C" fn hlsl_get_scalar_type(
    mut ctx: *const hlsl_ctx,
    mut base_type: hlsl_base_type,
) -> *mut hlsl_type {
    return (*ctx).builtin_types.scalar[base_type.0 as usize];
}
#[inline]
unsafe extern "C" fn hlsl_get_vector_type(
    mut ctx: *const hlsl_ctx,
    mut base_type: hlsl_base_type,
    mut dimx: ::core::ffi::c_uint,
) -> *mut hlsl_type {
    return (*ctx)
        .builtin_types
        .vector[base_type.0
        as usize][dimx.wrapping_sub(1 as ::core::ffi::c_uint) as usize];
}
#[inline]
unsafe extern "C" fn hlsl_is_numeric_type(mut r#type: *const hlsl_type) -> bool {
    return (*r#type).class.0 <= hlsl_type_class::HLSL_CLASS_LAST_NUMERIC.0;
}
#[unsafe(export_name = "c2rust_internal_varargs_hlsl_note_")]
pub unsafe extern "C" fn hlsl_note_(
    mut ctx: *mut hlsl_ctx,
    mut loc: *const vkd3d_shader_location,
    mut level: vkd3d_shader_log_level,
    mut function: *const ::core::ffi::c_char,
    mut fmt: *const ::core::ffi::c_char,
    c2rust_args: *const crate::c2rust_stable_varargs::Slot,
) {
    let mut args: crate::c2rust_stable_varargs::Cursor;
    args = crate::c2rust_stable_varargs::Cursor::start(c2rust_args);
    let args = args.as_arg();
    vkd3d_shader_vnote((*ctx).message_context, loc, level, function, fmt, args);
}
#[unsafe(export_name = "c2rust_internal_varargs_hlsl_error_")]
pub unsafe extern "C" fn hlsl_error_(
    mut ctx: *mut hlsl_ctx,
    mut loc: *const vkd3d_shader_location,
    mut error: vkd3d_shader_error,
    mut function: *const ::core::ffi::c_char,
    mut fmt: *const ::core::ffi::c_char,
    c2rust_args: *const crate::c2rust_stable_varargs::Slot,
) {
    let mut args: crate::c2rust_stable_varargs::Cursor;
    args = crate::c2rust_stable_varargs::Cursor::start(c2rust_args);
    let args = args.as_arg();
    vkd3d_shader_verror((*ctx).message_context, loc, error, function, fmt, args);
    if (*ctx).result == 0 {
        (*ctx).result = vkd3d_result::VKD3D_ERROR_INVALID_SHADER.0;
    }
}
#[unsafe(export_name = "c2rust_internal_varargs_hlsl_warning_")]
pub unsafe extern "C" fn hlsl_warning_(
    mut ctx: *mut hlsl_ctx,
    mut loc: *const vkd3d_shader_location,
    mut error: vkd3d_shader_error,
    mut function: *const ::core::ffi::c_char,
    mut fmt: *const ::core::ffi::c_char,
    c2rust_args: *const crate::c2rust_stable_varargs::Slot,
) {
    let mut args: crate::c2rust_stable_varargs::Cursor;
    args = crate::c2rust_stable_varargs::Cursor::start(c2rust_args);
    let args = args.as_arg();
    vkd3d_shader_vwarning((*ctx).message_context, loc, error, function, fmt, args);
}
#[unsafe(export_name = "c2rust_internal_varargs_hlsl_fixme_")]
pub unsafe extern "C" fn hlsl_fixme_(
    mut ctx: *mut hlsl_ctx,
    mut loc: *const vkd3d_shader_location,
    mut function: *const ::core::ffi::c_char,
    mut fmt: *const ::core::ffi::c_char,
    c2rust_args: *const crate::c2rust_stable_varargs::Slot,
) {
    let mut string: *mut vkd3d_string_buffer = ::core::ptr::null_mut::<
        vkd3d_string_buffer,
    >();
    let mut args: crate::c2rust_stable_varargs::Cursor;
    args = crate::c2rust_stable_varargs::Cursor::start(c2rust_args);
    let args = args.as_arg();
    string = hlsl_get_string_buffer(ctx);
    vkd3d_string_buffer_printf(
        string,
        b"Aborting due to not yet implemented feature: \0".as_ptr()
            as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    vkd3d_string_buffer_vprintf(string, fmt, args);
    vkd3d_shader_error_(
        (*ctx).message_context,
        loc,
        vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_NOT_IMPLEMENTED,
        function,
        b"%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*string).buffer) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    hlsl_release_string_buffer(ctx, string);
    if (*ctx).result == 0 {
        (*ctx).result = vkd3d_result::VKD3D_ERROR_NOT_IMPLEMENTED.0;
    }
}
#[unsafe(export_name = "c2rust_internal_varargs_hlsl_sprintf_alloc")]
pub unsafe extern "C" fn hlsl_sprintf_alloc(
    mut ctx: *mut hlsl_ctx,
    mut fmt: *const ::core::ffi::c_char,
    c2rust_args: *const crate::c2rust_stable_varargs::Slot,
) -> *mut ::core::ffi::c_char {
    let mut string: *mut vkd3d_string_buffer = ::core::ptr::null_mut::<
        vkd3d_string_buffer,
    >();
    let mut args: crate::c2rust_stable_varargs::Cursor;
    let mut ret: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    string = hlsl_get_string_buffer(ctx);
    if string.is_null() {
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    args = crate::c2rust_stable_varargs::Cursor::start(c2rust_args);
    let args = args.as_arg();
    if vkd3d_string_buffer_vprintf(string, fmt, args) < 0 as ::core::ffi::c_int {
        hlsl_release_string_buffer(ctx, string);
        return ::core::ptr::null_mut::<::core::ffi::c_char>();
    }
    ret = hlsl_strdup(ctx, (*string).buffer);
    hlsl_release_string_buffer(ctx, string);
    return ret;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_add_var(
    mut ctx: *mut hlsl_ctx,
    mut decl: *mut hlsl_ir_var,
) {
    let mut scope: *mut hlsl_scope = (*ctx).cur_scope;
    let mut allow_redefinition: bool = r#false != 0;
    let mut var: *mut hlsl_ir_var = ::core::ptr::null_mut::<hlsl_ir_var>();
    if (*scope).r#loop {
        allow_redefinition = r#true != 0;
        scope = (*scope).upper;
        if scope.is_null() {
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"hlsl_add_var\0".as_ptr() as *const ::core::ffi::c_char,
                b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (b"scope\0".as_ptr() as *const ::core::ffi::c_char)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
    }
    if !(*decl).name.is_null() {
        var = ((*scope).vars.next as *mut ::core::ffi::c_char)
            .offset(-(112 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_var;
        while &raw mut (*var).scope_entry != &raw mut (*scope).vars {
            if !(*var).name.is_null() && strcmp((*decl).name, (*var).name) == 0 {
                if allow_redefinition {
                    hlsl_warning_(
                        ctx,
                        &raw mut (*decl).loc,
                        vkd3d_shader_error::VKD3D_SHADER_WARNING_HLSL_REDEFINED,
                        b"hlsl_add_var\0".as_ptr() as *const ::core::ffi::c_char,
                        b"Identifier \"%s\" was already declared in this scope.\0"
                            .as_ptr() as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                pointer: ((*var).name) as *const ::core::ffi::c_void,
                            },
                        ]
                            .as_ptr(),
                    );
                    hlsl_note_(
                        ctx,
                        &raw mut (*var).loc,
                        vkd3d_shader_log_level::VKD3D_SHADER_LOG_ERROR,
                        b"hlsl_add_var\0".as_ptr() as *const ::core::ffi::c_char,
                        b"\"%s\" was previously declared here.\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                pointer: ((*var).name) as *const ::core::ffi::c_void,
                            },
                        ]
                            .as_ptr(),
                    );
                } else {
                    hlsl_error_(
                        ctx,
                        &raw mut (*decl).loc,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_REDEFINED,
                        b"hlsl_add_var\0".as_ptr() as *const ::core::ffi::c_char,
                        b"Identifier \"%s\" was already declared in this scope.\0"
                            .as_ptr() as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                pointer: ((*var).name) as *const ::core::ffi::c_void,
                            },
                        ]
                            .as_ptr(),
                    );
                    hlsl_note_(
                        ctx,
                        &raw mut (*var).loc,
                        vkd3d_shader_log_level::VKD3D_SHADER_LOG_ERROR,
                        b"hlsl_add_var\0".as_ptr() as *const ::core::ffi::c_char,
                        b"\"%s\" was previously declared here.\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                pointer: ((*var).name) as *const ::core::ffi::c_void,
                            },
                        ]
                            .as_ptr(),
                    );
                    break;
                }
            }
            var = ((*var).scope_entry.next as *mut ::core::ffi::c_char)
                .offset(-(112 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_var;
        }
    }
    list_add_tail(&raw mut (*scope).vars, &raw mut (*decl).scope_entry);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_get_var(
    mut scope: *mut hlsl_scope,
    mut name: *const ::core::ffi::c_char,
) -> *mut hlsl_ir_var {
    let mut var: *mut hlsl_ir_var = ::core::ptr::null_mut::<hlsl_ir_var>();
    var = ((*scope).vars.prev as *mut ::core::ffi::c_char)
        .offset(-(112 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_var;
    while &raw mut (*var).scope_entry != &raw mut (*scope).vars {
        if !(*var).name.is_null() && strcmp(name, (*var).name) == 0 {
            return var;
        }
        var = ((*var).scope_entry.prev as *mut ::core::ffi::c_char)
            .offset(-(112 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_var;
    }
    if (*scope).upper.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_var>();
    }
    return hlsl_get_var((*scope).upper, name);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_free_state_block_entry(
    mut entry: *mut hlsl_state_block_entry,
) {
    let mut i: ::core::ffi::c_uint = 0;
    vkd3d_free((*entry).name as *mut ::core::ffi::c_void);
    i = 0 as ::core::ffi::c_uint;
    while i < (*entry).args_count {
        hlsl_src_remove((*entry).args.offset(i as isize));
        i = i.wrapping_add(1);
    }
    vkd3d_free((*entry).args as *mut ::core::ffi::c_void);
    hlsl_block_cleanup((*entry).instrs);
    vkd3d_free((*entry).instrs as *mut ::core::ffi::c_void);
    vkd3d_free(entry as *mut ::core::ffi::c_void);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_free_state_block(mut state_block: *mut hlsl_state_block) {
    let mut k: ::core::ffi::c_uint = 0;
    if state_block.is_null() {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_free_state_block\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"state_block\0".as_ptr() as *const ::core::ffi::c_char)
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    k = 0 as ::core::ffi::c_uint;
    while (k as size_t) < (*state_block).count {
        hlsl_free_state_block_entry(*(*state_block).entries.offset(k as isize));
        k = k.wrapping_add(1);
    }
    vkd3d_free((*state_block).entries as *mut ::core::ffi::c_void);
    vkd3d_free(state_block as *mut ::core::ffi::c_void);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_free_default_value(mut value: *mut hlsl_default_value) {
    vkd3d_free((*value).string as *mut ::core::ffi::c_void);
    if !(*value).shader.is_null() {
        hlsl_free_instr(&raw mut (*(*value).shader).node);
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_free_default_values(mut decl: *mut hlsl_ir_var) {
    let mut component_count: ::core::ffi::c_uint = 0;
    if (*decl).default_values.is_null() {
        return;
    }
    component_count = hlsl_type_component_count((*decl).data_type);
    let mut i: size_t = 0 as size_t;
    while i < component_count as size_t {
        hlsl_free_default_value((*decl).default_values.offset(i as isize));
        i = i.wrapping_add(1);
    }
    vkd3d_free((*decl).default_values as *mut ::core::ffi::c_void);
    (*decl).default_values = ::core::ptr::null_mut::<hlsl_default_value>();
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_free_var(mut decl: *mut hlsl_ir_var) {
    let mut k: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    vkd3d_free((*decl).name as *mut ::core::ffi::c_void);
    hlsl_cleanup_semantic(&raw mut (*decl).semantic);
    k = 0 as ::core::ffi::c_uint;
    while k <= hlsl_regset::HLSL_REGSET_LAST_OBJECT.0 {
        vkd3d_free((*decl).objects_usage[k as usize] as *mut ::core::ffi::c_void);
        k = k.wrapping_add(1);
    }
    hlsl_free_default_values(decl);
    i = 0 as ::core::ffi::c_uint;
    while i < (*decl).state_block_count {
        hlsl_free_state_block(*(*decl).state_blocks.offset(i as isize));
        i = i.wrapping_add(1);
    }
    vkd3d_free((*decl).state_blocks as *mut ::core::ffi::c_void);
    vkd3d_free(decl as *mut ::core::ffi::c_void);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_type_is_row_major(mut r#type: *const hlsl_type) -> bool {
    return (*r#type).modifiers & HLSL_MODIFIER_ROW_MAJOR as uint32_t != 0;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_type_minor_size(
    mut r#type: *const hlsl_type,
) -> ::core::ffi::c_uint {
    if !hlsl_is_numeric_type(r#type) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_type_minor_size\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"hlsl_is_numeric_type(type)\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if (*r#type).class.0 != hlsl_type_class::HLSL_CLASS_MATRIX.0
        || hlsl_type_is_row_major(r#type) as ::core::ffi::c_int != 0
    {
        return (*r#type).e.numeric.dimx
    } else {
        return (*r#type).e.numeric.dimy
    };
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_type_major_size(
    mut r#type: *const hlsl_type,
) -> ::core::ffi::c_uint {
    if !hlsl_is_numeric_type(r#type) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_type_major_size\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"hlsl_is_numeric_type(type)\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if (*r#type).class.0 != hlsl_type_class::HLSL_CLASS_MATRIX.0
        || hlsl_type_is_row_major(r#type) as ::core::ffi::c_int != 0
    {
        return (*r#type).e.numeric.dimy
    } else {
        return (*r#type).e.numeric.dimx
    };
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_type_element_count(
    mut r#type: *const hlsl_type,
) -> ::core::ffi::c_uint {
    match (*r#type).class {
        hlsl_type_class::HLSL_CLASS_VECTOR => return (*r#type).e.numeric.dimx,
        hlsl_type_class::HLSL_CLASS_MATRIX => return hlsl_type_major_size(r#type),
        hlsl_type_class::HLSL_CLASS_ARRAY => return (*r#type).e.array.elements_count,
        hlsl_type_class::HLSL_CLASS_STRUCT => {
            return (*r#type).e.record.field_count as ::core::ffi::c_uint;
        }
        _ => return 0 as ::core::ffi::c_uint,
    };
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_get_multiarray_element_type(
    mut r#type: *const hlsl_type,
) -> *const hlsl_type {
    if (*r#type).class.0 == hlsl_type_class::HLSL_CLASS_ARRAY.0 {
        return hlsl_get_multiarray_element_type((*r#type).e.array.r#type);
    }
    return r#type;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_get_multiarray_size(
    mut r#type: *const hlsl_type,
) -> ::core::ffi::c_uint {
    if (*r#type).class.0 == hlsl_type_class::HLSL_CLASS_ARRAY.0 {
        return hlsl_get_multiarray_size((*r#type).e.array.r#type)
            .wrapping_mul((*r#type).e.array.elements_count);
    }
    return 1 as ::core::ffi::c_uint;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_get_stream_output_type(
    mut r#type: *const hlsl_type,
) -> *const hlsl_type {
    let mut i: ::core::ffi::c_uint = 0;
    match (*r#type).class {
        hlsl_type_class::HLSL_CLASS_ARRAY => {
            return hlsl_get_stream_output_type((*r#type).e.array.r#type);
        }
        hlsl_type_class::HLSL_CLASS_STRUCT => {
            i = 0 as ::core::ffi::c_uint;
            while (i as size_t) < (*r#type).e.record.field_count {
                let mut field_type: *const hlsl_type = hlsl_get_stream_output_type(
                    (*(*r#type).e.record.fields.offset(i as isize)).r#type,
                );
                if !field_type.is_null() {
                    return field_type;
                }
                i = i.wrapping_add(1);
            }
            return ::core::ptr::null::<hlsl_type>();
        }
        hlsl_type_class::HLSL_CLASS_STREAM_OUTPUT => return r#type,
        _ => return ::core::ptr::null::<hlsl_type>(),
    };
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_type_is_resource(mut r#type: *const hlsl_type) -> bool {
    match (*r#type).class {
        hlsl_type_class::HLSL_CLASS_ARRAY => {
            return hlsl_type_is_resource((*r#type).e.array.r#type);
        }
        hlsl_type_class::HLSL_CLASS_SAMPLER
        | hlsl_type_class::HLSL_CLASS_TEXTURE
        | hlsl_type_class::HLSL_CLASS_UAV => return r#true != 0,
        _ => return r#false != 0,
    };
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_type_is_shader(mut r#type: *const hlsl_type) -> bool {
    match (*r#type).class {
        hlsl_type_class::HLSL_CLASS_ARRAY => {
            return hlsl_type_is_shader((*r#type).e.array.r#type);
        }
        hlsl_type_class::HLSL_CLASS_COMPUTE_SHADER
        | hlsl_type_class::HLSL_CLASS_DOMAIN_SHADER
        | hlsl_type_class::HLSL_CLASS_GEOMETRY_SHADER
        | hlsl_type_class::HLSL_CLASS_HULL_SHADER
        | hlsl_type_class::HLSL_CLASS_PIXEL_SHADER
        | hlsl_type_class::HLSL_CLASS_VERTEX_SHADER => return r#true != 0,
        hlsl_type_class::HLSL_CLASS_SCALAR
        | hlsl_type_class::HLSL_CLASS_VECTOR
        | hlsl_type_class::HLSL_CLASS_MATRIX
        | hlsl_type_class::HLSL_CLASS_STRUCT
        | hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_STATE
        | hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_VIEW
        | hlsl_type_class::HLSL_CLASS_EFFECT_GROUP
        | hlsl_type_class::HLSL_CLASS_ERROR
        | hlsl_type_class::HLSL_CLASS_PASS
        | hlsl_type_class::HLSL_CLASS_RASTERIZER_STATE
        | hlsl_type_class::HLSL_CLASS_RENDER_TARGET_VIEW
        | hlsl_type_class::HLSL_CLASS_SAMPLER
        | hlsl_type_class::HLSL_CLASS_STRING
        | hlsl_type_class::HLSL_CLASS_TECHNIQUE
        | hlsl_type_class::HLSL_CLASS_TEXTURE
        | hlsl_type_class::HLSL_CLASS_UAV
        | hlsl_type_class::HLSL_CLASS_CONSTANT_BUFFER
        | hlsl_type_class::HLSL_CLASS_BLEND_STATE
        | hlsl_type_class::HLSL_CLASS_STREAM_OUTPUT
        | hlsl_type_class::HLSL_CLASS_VOID
        | hlsl_type_class::HLSL_CLASS_NULL => return r#false != 0,
        _ => {}
    }
    return r#false != 0;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_type_is_minimum_precision(
    mut r#type: *const hlsl_type,
) -> bool {
    if !hlsl_is_numeric_type(r#type) {
        return r#false != 0;
    }
    match (*r#type).e.numeric.r#type {
        hlsl_base_type::HLSL_TYPE_BOOL
        | hlsl_base_type::HLSL_TYPE_DOUBLE
        | hlsl_base_type::HLSL_TYPE_FLOAT
        | hlsl_base_type::HLSL_TYPE_HALF
        | hlsl_base_type::HLSL_TYPE_INT
        | hlsl_base_type::HLSL_TYPE_UINT => return r#false != 0,
        hlsl_base_type::HLSL_TYPE_MIN16UINT => return r#true != 0,
        _ => {}
    }
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"hlsl_type_is_minimum_precision\0".as_ptr() as *const ::core::ffi::c_char,
        b"%s:%u: Unreachable code reached.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (b"/source/libs/vkd3d-shader/hlsl.c\0".as_ptr()
                    as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: (378 as ::core::ffi::c_int) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    unreachable!();
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_type_is_patch_array(mut r#type: *const hlsl_type) -> bool {
    return (*r#type).class.0 == hlsl_type_class::HLSL_CLASS_ARRAY.0
        && ((*r#type).e.array.array_type.0 == hlsl_array_type::HLSL_ARRAY_PATCH_INPUT.0
            || (*r#type).e.array.array_type.0
                == hlsl_array_type::HLSL_ARRAY_PATCH_OUTPUT.0);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_type_is_primitive_array(
    mut r#type: *const hlsl_type,
) -> bool {
    return (*r#type).class.0 == hlsl_type_class::HLSL_CLASS_ARRAY.0
        && ((*r#type).e.array.array_type.0 != hlsl_array_type::HLSL_ARRAY_GENERIC.0
            || (*r#type).modifiers & HLSL_PRIMITIVE_MODIFIERS_MASK as uint32_t != 0);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_base_type_is_integer(mut r#type: hlsl_base_type) -> bool {
    match r#type {
        hlsl_base_type::HLSL_TYPE_BOOL
        | hlsl_base_type::HLSL_TYPE_INT
        | hlsl_base_type::HLSL_TYPE_MIN16UINT
        | hlsl_base_type::HLSL_TYPE_UINT => return r#true != 0,
        hlsl_base_type::HLSL_TYPE_DOUBLE
        | hlsl_base_type::HLSL_TYPE_FLOAT
        | hlsl_base_type::HLSL_TYPE_HALF => return r#false != 0,
        _ => {}
    }
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"hlsl_base_type_is_integer\0".as_ptr() as *const ::core::ffi::c_char,
        b"%s:%u: Unreachable code reached.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (b"/source/libs/vkd3d-shader/hlsl.c\0".as_ptr()
                    as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: (409 as ::core::ffi::c_int) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    unreachable!();
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_type_is_signed_integer(
    mut r#type: *const hlsl_type,
) -> bool {
    if !hlsl_is_numeric_type(r#type) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_type_is_signed_integer\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"hlsl_is_numeric_type(type)\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    match (*r#type).e.numeric.r#type {
        hlsl_base_type::HLSL_TYPE_INT => return r#true != 0,
        hlsl_base_type::HLSL_TYPE_BOOL
        | hlsl_base_type::HLSL_TYPE_DOUBLE
        | hlsl_base_type::HLSL_TYPE_FLOAT
        | hlsl_base_type::HLSL_TYPE_HALF
        | hlsl_base_type::HLSL_TYPE_MIN16UINT
        | hlsl_base_type::HLSL_TYPE_UINT => return r#false != 0,
        _ => {}
    }
    let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
    let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel_0,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class_0,
        b"hlsl_type_is_signed_integer\0".as_ptr() as *const ::core::ffi::c_char,
        b"%s:%u: Unreachable code reached.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (b"/source/libs/vkd3d-shader/hlsl.c\0".as_ptr()
                    as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: (430 as ::core::ffi::c_int) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    unreachable!();
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_type_is_unsigned_integer(
    mut r#type: *const hlsl_type,
) -> bool {
    return hlsl_type_is_integer(r#type) as ::core::ffi::c_int != 0
        && !hlsl_type_is_signed_integer(r#type);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_type_is_integer(mut r#type: *const hlsl_type) -> bool {
    if !hlsl_is_numeric_type(r#type) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_type_is_integer\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"hlsl_is_numeric_type(type)\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    return hlsl_base_type_is_integer((*r#type).e.numeric.r#type);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_type_is_floating_point(
    mut r#type: *const hlsl_type,
) -> bool {
    if !hlsl_is_numeric_type(r#type) {
        return r#false != 0;
    }
    return !hlsl_type_is_integer(r#type);
}
unsafe extern "C" fn type_get_regset(mut r#type: *const hlsl_type) -> hlsl_regset {
    match (*r#type).class {
        hlsl_type_class::HLSL_CLASS_SCALAR
        | hlsl_type_class::HLSL_CLASS_VECTOR
        | hlsl_type_class::HLSL_CLASS_MATRIX => return hlsl_regset::HLSL_REGSET_NUMERIC,
        hlsl_type_class::HLSL_CLASS_ARRAY => {
            return type_get_regset((*r#type).e.array.r#type);
        }
        hlsl_type_class::HLSL_CLASS_SAMPLER => return hlsl_regset::HLSL_REGSET_SAMPLERS,
        hlsl_type_class::HLSL_CLASS_TEXTURE => return hlsl_regset::HLSL_REGSET_TEXTURES,
        hlsl_type_class::HLSL_CLASS_UAV => return hlsl_regset::HLSL_REGSET_UAVS,
        hlsl_type_class::HLSL_CLASS_STREAM_OUTPUT => {
            return hlsl_regset::HLSL_REGSET_STREAM_OUTPUTS;
        }
        _ => {}
    }
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"type_get_regset\0".as_ptr() as *const ::core::ffi::c_char,
        b"%s:%u: Unreachable code reached.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (b"/source/libs/vkd3d-shader/hlsl.c\0".as_ptr()
                    as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: (482 as ::core::ffi::c_int) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    unreachable!();
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_deref_get_regset(
    mut ctx: *mut hlsl_ctx,
    mut deref: *const hlsl_deref,
) -> hlsl_regset {
    if (*(*deref).var).is_tgsm() != 0 {
        return hlsl_regset::HLSL_REGSET_NUMERIC;
    }
    return type_get_regset(hlsl_deref_get_type(ctx, deref));
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_type_get_sm4_offset(
    mut r#type: *const hlsl_type,
    mut offset: ::core::ffi::c_uint,
) -> ::core::ffi::c_uint {
    if (*r#type).class.0 == hlsl_type_class::HLSL_CLASS_STRUCT.0
        || (*r#type).class.0 == hlsl_type_class::HLSL_CLASS_ARRAY.0
        || (offset & 3 as ::core::ffi::c_uint)
            .wrapping_add(
                (*r#type)
                    .reg_size[hlsl_regset::HLSL_REGSET_NUMERIC.0 as ::core::ffi::c_int
                    as usize],
            ) > 4 as ::core::ffi::c_uint
    {
        return align(offset as uint64_t, 4 as size_t) as ::core::ffi::c_uint;
    }
    return offset;
}
unsafe extern "C" fn hlsl_type_calculate_reg_size(
    mut ctx: *mut hlsl_ctx,
    mut r#type: *mut hlsl_type,
) {
    let mut is_sm4: bool = (*(*ctx).profile).major_version >= 4 as ::core::ffi::c_uint;
    let mut k: ::core::ffi::c_uint = 0;
    k = 0 as ::core::ffi::c_uint;
    while k <= hlsl_regset::HLSL_REGSET_LAST.0 {
        (*r#type).reg_size[k as usize] = 0 as ::core::ffi::c_uint;
        k = k.wrapping_add(1);
    }
    match (*r#type).class {
        hlsl_type_class::HLSL_CLASS_SCALAR | hlsl_type_class::HLSL_CLASS_VECTOR => {
            (*r#type)
                .reg_size[hlsl_regset::HLSL_REGSET_NUMERIC.0 as ::core::ffi::c_int
                as usize] = if is_sm4 as ::core::ffi::c_int != 0 {
                (*r#type).e.numeric.dimx
            } else {
                4 as ::core::ffi::c_uint
            };
        }
        hlsl_type_class::HLSL_CLASS_MATRIX => {
            if hlsl_type_is_row_major(r#type) {
                if is_sm4 {
                    (*r#type)
                        .reg_size[hlsl_regset::HLSL_REGSET_NUMERIC.0
                        as ::core::ffi::c_int as usize] = (4 as ::core::ffi::c_uint)
                        .wrapping_mul(
                            (*r#type)
                                .e
                                .numeric
                                .dimy
                                .wrapping_sub(1 as ::core::ffi::c_uint),
                        )
                        .wrapping_add((*r#type).e.numeric.dimx);
                } else {
                    (*r#type)
                        .reg_size[hlsl_regset::HLSL_REGSET_NUMERIC.0
                        as ::core::ffi::c_int as usize] = (4 as ::core::ffi::c_uint)
                        .wrapping_mul((*r#type).e.numeric.dimy);
                }
            } else if is_sm4 {
                (*r#type)
                    .reg_size[hlsl_regset::HLSL_REGSET_NUMERIC.0 as ::core::ffi::c_int
                    as usize] = (4 as ::core::ffi::c_uint)
                    .wrapping_mul(
                        (*r#type).e.numeric.dimx.wrapping_sub(1 as ::core::ffi::c_uint),
                    )
                    .wrapping_add((*r#type).e.numeric.dimy);
            } else {
                (*r#type)
                    .reg_size[hlsl_regset::HLSL_REGSET_NUMERIC.0 as ::core::ffi::c_int
                    as usize] = (4 as ::core::ffi::c_uint)
                    .wrapping_mul((*r#type).e.numeric.dimx);
            }
        }
        hlsl_type_class::HLSL_CLASS_ARRAY => {
            if (*r#type).e.array.elements_count
                != HLSL_ARRAY_ELEMENTS_COUNT_IMPLICIT as ::core::ffi::c_uint
            {
                k = 0 as ::core::ffi::c_uint;
                while k <= hlsl_regset::HLSL_REGSET_LAST.0 {
                    let mut element_size: ::core::ffi::c_uint = (*(*r#type)
                        .e
                        .array
                        .r#type)
                        .reg_size[k as usize];
                    if is_sm4 as ::core::ffi::c_int != 0
                        && k == hlsl_regset::HLSL_REGSET_NUMERIC.0
                    {
                        (*r#type).reg_size[k as usize] = ((*r#type)
                            .e
                            .array
                            .elements_count
                            .wrapping_sub(1 as ::core::ffi::c_uint) as uint64_t)
                            .wrapping_mul(align(element_size as uint64_t, 4 as size_t))
                            .wrapping_add(element_size as uint64_t)
                            as ::core::ffi::c_uint;
                    } else {
                        (*r#type).reg_size[k as usize] = (*r#type)
                            .e
                            .array
                            .elements_count
                            .wrapping_mul(element_size);
                    }
                    k = k.wrapping_add(1);
                }
            }
        }
        hlsl_type_class::HLSL_CLASS_STRUCT => {
            let mut i: ::core::ffi::c_uint = 0;
            i = 0 as ::core::ffi::c_uint;
            while (i as size_t) < (*r#type).e.record.field_count {
                let mut field: *mut hlsl_struct_field = (*r#type)
                    .e
                    .record
                    .fields
                    .offset(i as isize);
                k = 0 as ::core::ffi::c_uint;
                while k <= hlsl_regset::HLSL_REGSET_LAST.0 {
                    if k == hlsl_regset::HLSL_REGSET_NUMERIC.0 {
                        (*r#type).reg_size[k as usize] = hlsl_type_get_sm4_offset(
                            (*field).r#type,
                            (*r#type).reg_size[k as usize],
                        );
                    }
                    (*field).reg_offset[k as usize] = (*r#type).reg_size[k as usize];
                    (*r#type).reg_size[k as usize] = (*r#type)
                        .reg_size[k as usize]
                        .wrapping_add((*(*field).r#type).reg_size[k as usize]);
                    k = k.wrapping_add(1);
                }
                i = i.wrapping_add(1);
            }
        }
        hlsl_type_class::HLSL_CLASS_SAMPLER => {
            (*r#type)
                .reg_size[hlsl_regset::HLSL_REGSET_SAMPLERS.0 as ::core::ffi::c_int
                as usize] = 1 as ::core::ffi::c_uint;
        }
        hlsl_type_class::HLSL_CLASS_TEXTURE => {
            (*r#type)
                .reg_size[hlsl_regset::HLSL_REGSET_TEXTURES.0 as ::core::ffi::c_int
                as usize] = 1 as ::core::ffi::c_uint;
        }
        hlsl_type_class::HLSL_CLASS_UAV => {
            (*r#type)
                .reg_size[hlsl_regset::HLSL_REGSET_UAVS.0 as ::core::ffi::c_int
                as usize] = 1 as ::core::ffi::c_uint;
        }
        hlsl_type_class::HLSL_CLASS_STREAM_OUTPUT => {
            (*r#type)
                .reg_size[hlsl_regset::HLSL_REGSET_STREAM_OUTPUTS.0 as ::core::ffi::c_int
                as usize] = 1 as ::core::ffi::c_uint;
        }
        hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_STATE
        | hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_VIEW
        | hlsl_type_class::HLSL_CLASS_EFFECT_GROUP
        | hlsl_type_class::HLSL_CLASS_ERROR
        | hlsl_type_class::HLSL_CLASS_PASS
        | hlsl_type_class::HLSL_CLASS_PIXEL_SHADER
        | hlsl_type_class::HLSL_CLASS_RASTERIZER_STATE
        | hlsl_type_class::HLSL_CLASS_RENDER_TARGET_VIEW
        | hlsl_type_class::HLSL_CLASS_STRING
        | hlsl_type_class::HLSL_CLASS_TECHNIQUE
        | hlsl_type_class::HLSL_CLASS_VERTEX_SHADER
        | hlsl_type_class::HLSL_CLASS_VOID
        | hlsl_type_class::HLSL_CLASS_CONSTANT_BUFFER
        | hlsl_type_class::HLSL_CLASS_COMPUTE_SHADER
        | hlsl_type_class::HLSL_CLASS_DOMAIN_SHADER
        | hlsl_type_class::HLSL_CLASS_HULL_SHADER
        | hlsl_type_class::HLSL_CLASS_GEOMETRY_SHADER
        | hlsl_type_class::HLSL_CLASS_BLEND_STATE
        | hlsl_type_class::HLSL_CLASS_NULL
        | _ => {}
    };
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_type_get_array_element_reg_size(
    mut r#type: *const hlsl_type,
    mut regset: hlsl_regset,
) -> ::core::ffi::c_uint {
    if regset.0 == hlsl_regset::HLSL_REGSET_NUMERIC.0 {
        return align((*r#type).reg_size[regset.0 as usize] as uint64_t, 4 as size_t)
            as ::core::ffi::c_uint;
    }
    return (*r#type).reg_size[regset.0 as usize];
}
unsafe extern "C" fn hlsl_new_simple_type(
    mut ctx: *mut hlsl_ctx,
    mut name: *const ::core::ffi::c_char,
    mut class: hlsl_type_class,
) -> *mut hlsl_type {
    let mut r#type: *mut hlsl_type = ::core::ptr::null_mut::<hlsl_type>();
    r#type = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_type>()) as *mut hlsl_type;
    if r#type.is_null() {
        return ::core::ptr::null_mut::<hlsl_type>();
    }
    (*r#type).name = hlsl_strdup(ctx, name);
    if (*r#type).name.is_null() {
        vkd3d_free(r#type as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<hlsl_type>();
    }
    (*r#type).class = class;
    hlsl_type_calculate_reg_size(ctx, r#type);
    list_add_tail(&raw mut (*ctx).types, &raw mut (*r#type).entry);
    let c2rust_fresh2 = (*ctx).type_count;
    (*ctx).type_count = (*ctx).type_count.wrapping_add(1);
    (*r#type).type_id = c2rust_fresh2;
    return r#type;
}
unsafe extern "C" fn hlsl_new_type(
    mut ctx: *mut hlsl_ctx,
    mut name: *const ::core::ffi::c_char,
    mut type_class: hlsl_type_class,
    mut base_type: hlsl_base_type,
    mut dimx: ::core::ffi::c_uint,
    mut dimy: ::core::ffi::c_uint,
) -> *mut hlsl_type {
    let mut r#type: *mut hlsl_type = ::core::ptr::null_mut::<hlsl_type>();
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"hlsl_new_type\0".as_ptr() as *const ::core::ffi::c_char,
        b"New type %s.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (name) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    r#type = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_type>()) as *mut hlsl_type;
    if r#type.is_null() {
        return ::core::ptr::null_mut::<hlsl_type>();
    }
    (*r#type).name = hlsl_strdup(ctx, name);
    if (*r#type).name.is_null() {
        vkd3d_free(r#type as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<hlsl_type>();
    }
    (*r#type).class = type_class;
    (*r#type).e.numeric.r#type = base_type;
    (*r#type).e.numeric.dimx = dimx;
    (*r#type).e.numeric.dimy = dimy;
    hlsl_type_calculate_reg_size(ctx, r#type);
    list_add_tail(&raw mut (*ctx).types, &raw mut (*r#type).entry);
    let c2rust_fresh3 = (*ctx).type_count;
    (*ctx).type_count = (*ctx).type_count.wrapping_add(1);
    (*r#type).type_id = c2rust_fresh3;
    return r#type;
}
unsafe extern "C" fn type_is_single_component(mut r#type: *const hlsl_type) -> bool {
    match (*r#type).class {
        hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_STATE
        | hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_VIEW
        | hlsl_type_class::HLSL_CLASS_ERROR
        | hlsl_type_class::HLSL_CLASS_PIXEL_SHADER
        | hlsl_type_class::HLSL_CLASS_SCALAR
        | hlsl_type_class::HLSL_CLASS_SAMPLER
        | hlsl_type_class::HLSL_CLASS_STRING
        | hlsl_type_class::HLSL_CLASS_RASTERIZER_STATE
        | hlsl_type_class::HLSL_CLASS_RENDER_TARGET_VIEW
        | hlsl_type_class::HLSL_CLASS_TEXTURE
        | hlsl_type_class::HLSL_CLASS_UAV
        | hlsl_type_class::HLSL_CLASS_VERTEX_SHADER
        | hlsl_type_class::HLSL_CLASS_COMPUTE_SHADER
        | hlsl_type_class::HLSL_CLASS_DOMAIN_SHADER
        | hlsl_type_class::HLSL_CLASS_HULL_SHADER
        | hlsl_type_class::HLSL_CLASS_GEOMETRY_SHADER
        | hlsl_type_class::HLSL_CLASS_BLEND_STATE
        | hlsl_type_class::HLSL_CLASS_STREAM_OUTPUT
        | hlsl_type_class::HLSL_CLASS_NULL => return r#true != 0,
        hlsl_type_class::HLSL_CLASS_VECTOR
        | hlsl_type_class::HLSL_CLASS_MATRIX
        | hlsl_type_class::HLSL_CLASS_STRUCT
        | hlsl_type_class::HLSL_CLASS_ARRAY
        | hlsl_type_class::HLSL_CLASS_CONSTANT_BUFFER => return r#false != 0,
        hlsl_type_class::HLSL_CLASS_EFFECT_GROUP
        | hlsl_type_class::HLSL_CLASS_PASS
        | hlsl_type_class::HLSL_CLASS_TECHNIQUE
        | hlsl_type_class::HLSL_CLASS_VOID
        | _ => {}
    }
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"type_is_single_component\0".as_ptr() as *const ::core::ffi::c_char,
        b"%s:%u: Unreachable code reached.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (b"/source/libs/vkd3d-shader/hlsl.c\0".as_ptr()
                    as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: (709 as ::core::ffi::c_int) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    unreachable!();
}
unsafe extern "C" fn traverse_path_from_component_index(
    mut ctx: *mut hlsl_ctx,
    mut type_ptr: *mut *mut hlsl_type,
    mut index_ptr: *mut ::core::ffi::c_uint,
) -> ::core::ffi::c_uint {
    let mut r#type: *mut hlsl_type = *type_ptr;
    let mut index: ::core::ffi::c_uint = *index_ptr;
    if type_is_single_component(r#type) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"traverse_path_from_component_index\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"!type_is_single_component(type)\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if !(index < hlsl_type_component_count(r#type)) {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"traverse_path_from_component_index\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"index < hlsl_type_component_count(type)\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    match (*r#type).class {
        hlsl_type_class::HLSL_CLASS_VECTOR => {
            if !(index < (*r#type).e.numeric.dimx) {
                let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
                let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_1,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_1,
                    b"traverse_path_from_component_index\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (b"index < type->e.numeric.dimx\0".as_ptr()
                                as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
            }
            *type_ptr = hlsl_get_scalar_type(ctx, (*r#type).e.numeric.r#type);
            *index_ptr = 0 as ::core::ffi::c_uint;
            return index;
        }
        hlsl_type_class::HLSL_CLASS_MATRIX => {
            let mut y: ::core::ffi::c_uint = index
                .wrapping_div((*r#type).e.numeric.dimx);
            let mut x: ::core::ffi::c_uint = index
                .wrapping_rem((*r#type).e.numeric.dimx);
            let mut row_major: bool = hlsl_type_is_row_major(r#type);
            if !(index < (*r#type).e.numeric.dimx.wrapping_mul((*r#type).e.numeric.dimy))
            {
                let vkd3d_dbg_class_2: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
                let mut vkd3d_dbg_channel_2: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_2,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_2,
                    b"traverse_path_from_component_index\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (b"index < type->e.numeric.dimx * type->e.numeric.dimy\0"
                                .as_ptr() as *const ::core::ffi::c_char)
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
            }
            *type_ptr = hlsl_get_vector_type(
                ctx,
                (*r#type).e.numeric.r#type,
                if row_major as ::core::ffi::c_int != 0 {
                    (*r#type).e.numeric.dimx
                } else {
                    (*r#type).e.numeric.dimy
                },
            );
            *index_ptr = if row_major as ::core::ffi::c_int != 0 { x } else { y };
            return if row_major as ::core::ffi::c_int != 0 { y } else { x };
        }
        hlsl_type_class::HLSL_CLASS_ARRAY => {
            let mut elem_comp_count: ::core::ffi::c_uint = hlsl_type_component_count(
                (*r#type).e.array.r#type,
            );
            let mut array_index: ::core::ffi::c_uint = 0;
            *type_ptr = (*r#type).e.array.r#type;
            *index_ptr = index.wrapping_rem(elem_comp_count);
            array_index = index.wrapping_div(elem_comp_count);
            if !(array_index < (*r#type).e.array.elements_count) {
                let vkd3d_dbg_class_3: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
                let mut vkd3d_dbg_channel_3: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_3,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_3,
                    b"traverse_path_from_component_index\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (b"array_index < type->e.array.elements_count\0"
                                .as_ptr() as *const ::core::ffi::c_char)
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
            }
            return array_index;
        }
        hlsl_type_class::HLSL_CLASS_STRUCT => {
            let mut field: *mut hlsl_struct_field = ::core::ptr::null_mut::<
                hlsl_struct_field,
            >();
            let mut field_comp_count: ::core::ffi::c_uint = 0;
            let mut i: ::core::ffi::c_uint = 0;
            i = 0 as ::core::ffi::c_uint;
            while (i as size_t) < (*r#type).e.record.field_count {
                field = (*r#type).e.record.fields.offset(i as isize)
                    as *mut hlsl_struct_field;
                field_comp_count = hlsl_type_component_count((*field).r#type);
                if index < field_comp_count {
                    *type_ptr = (*field).r#type;
                    *index_ptr = index;
                    return i;
                }
                index = index.wrapping_sub(field_comp_count);
                i = i.wrapping_add(1);
            }
            let vkd3d_dbg_class_4: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel_4: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel_4,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class_4,
                b"traverse_path_from_component_index\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"%s:%u: Unreachable code reached.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (b"/source/libs/vkd3d-shader/hlsl.c\0".as_ptr()
                            as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (777 as ::core::ffi::c_int) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            unreachable!();
        }
        hlsl_type_class::HLSL_CLASS_CONSTANT_BUFFER => {
            *type_ptr = (*r#type).e.resource.format;
            return traverse_path_from_component_index(ctx, type_ptr, index_ptr);
        }
        _ => {
            let vkd3d_dbg_class_5: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel_5: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel_5,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class_5,
                b"traverse_path_from_component_index\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"%s:%u: Unreachable code reached.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (b"/source/libs/vkd3d-shader/hlsl.c\0".as_ptr()
                            as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (787 as ::core::ffi::c_int) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            unreachable!();
        }
    };
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_type_get_component_type(
    mut ctx: *mut hlsl_ctx,
    mut r#type: *mut hlsl_type,
    mut index: ::core::ffi::c_uint,
) -> *mut hlsl_type {
    while !type_is_single_component(r#type) {
        traverse_path_from_component_index(ctx, &raw mut r#type, &raw mut index);
    }
    return r#type;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_type_get_component_offset(
    mut ctx: *mut hlsl_ctx,
    mut r#type: *mut hlsl_type,
    mut index: ::core::ffi::c_uint,
    mut regset: *mut hlsl_regset,
) -> ::core::ffi::c_uint {
    let mut offset: [::core::ffi::c_uint; 5] = [0 as ::core::ffi::c_uint, 0, 0, 0, 0];
    let mut next_type: *mut hlsl_type = ::core::ptr::null_mut::<hlsl_type>();
    let mut idx: ::core::ffi::c_uint = 0;
    let mut r: ::core::ffi::c_uint = 0;
    while !type_is_single_component(r#type) {
        next_type = r#type;
        idx = traverse_path_from_component_index(
            ctx,
            &raw mut next_type,
            &raw mut index,
        );
        match (*r#type).class {
            hlsl_type_class::HLSL_CLASS_VECTOR => {
                offset[hlsl_regset::HLSL_REGSET_NUMERIC.0 as ::core::ffi::c_int
                    as usize] = offset[hlsl_regset::HLSL_REGSET_NUMERIC.0
                        as ::core::ffi::c_int as usize]
                    .wrapping_add(idx);
            }
            hlsl_type_class::HLSL_CLASS_MATRIX => {
                offset[hlsl_regset::HLSL_REGSET_NUMERIC.0 as ::core::ffi::c_int
                    as usize] = offset[hlsl_regset::HLSL_REGSET_NUMERIC.0
                        as ::core::ffi::c_int as usize]
                    .wrapping_add((4 as ::core::ffi::c_uint).wrapping_mul(idx));
            }
            hlsl_type_class::HLSL_CLASS_STRUCT => {
                r = 0 as ::core::ffi::c_uint;
                while r <= hlsl_regset::HLSL_REGSET_LAST.0 {
                    offset[r as usize] = offset[r as usize]
                        .wrapping_add(
                            (*(*r#type).e.record.fields.offset(idx as isize))
                                .reg_offset[r as usize],
                        );
                    r = r.wrapping_add(1);
                }
            }
            hlsl_type_class::HLSL_CLASS_ARRAY => {
                r = 0 as ::core::ffi::c_uint;
                while r <= hlsl_regset::HLSL_REGSET_LAST.0 {
                    if r == hlsl_regset::HLSL_REGSET_NUMERIC.0 {
                        offset[r as usize] = (offset[r as usize] as uint64_t)
                            .wrapping_add(
                                (idx as uint64_t)
                                    .wrapping_mul(
                                        align(
                                            (*(*r#type).e.array.r#type).reg_size[r as usize]
                                                as uint64_t,
                                            4 as size_t,
                                        ),
                                    ),
                            ) as ::core::ffi::c_uint;
                    } else {
                        offset[r as usize] = offset[r as usize]
                            .wrapping_add(
                                idx
                                    .wrapping_mul(
                                        (*(*r#type).e.array.r#type).reg_size[r as usize],
                                    ),
                            );
                    }
                    r = r.wrapping_add(1);
                }
            }
            hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_STATE
            | hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_VIEW
            | hlsl_type_class::HLSL_CLASS_PIXEL_SHADER
            | hlsl_type_class::HLSL_CLASS_RASTERIZER_STATE
            | hlsl_type_class::HLSL_CLASS_RENDER_TARGET_VIEW
            | hlsl_type_class::HLSL_CLASS_SAMPLER
            | hlsl_type_class::HLSL_CLASS_STRING
            | hlsl_type_class::HLSL_CLASS_TEXTURE
            | hlsl_type_class::HLSL_CLASS_UAV
            | hlsl_type_class::HLSL_CLASS_VERTEX_SHADER
            | hlsl_type_class::HLSL_CLASS_COMPUTE_SHADER
            | hlsl_type_class::HLSL_CLASS_DOMAIN_SHADER
            | hlsl_type_class::HLSL_CLASS_HULL_SHADER
            | hlsl_type_class::HLSL_CLASS_GEOMETRY_SHADER
            | hlsl_type_class::HLSL_CLASS_BLEND_STATE
            | hlsl_type_class::HLSL_CLASS_STREAM_OUTPUT => {
                if !(idx == 0 as ::core::ffi::c_uint) {
                    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
                    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                    vkd3d_debug_channel_printf(
                        vkd3d_dbg_channel,
                        VKD3D_DEBUG_ENV_NAME.as_ptr(),
                        vkd3d_dbg_class,
                        b"hlsl_type_get_component_offset\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Failed assertion: %s\n\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                pointer: (b"idx == 0\0".as_ptr()
                                    as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                            },
                        ]
                            .as_ptr(),
                    );
                }
            }
            hlsl_type_class::HLSL_CLASS_EFFECT_GROUP
            | hlsl_type_class::HLSL_CLASS_ERROR
            | hlsl_type_class::HLSL_CLASS_PASS
            | hlsl_type_class::HLSL_CLASS_TECHNIQUE
            | hlsl_type_class::HLSL_CLASS_VOID
            | hlsl_type_class::HLSL_CLASS_SCALAR
            | hlsl_type_class::HLSL_CLASS_CONSTANT_BUFFER
            | hlsl_type_class::HLSL_CLASS_NULL => {
                let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
                let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_0,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_0,
                    b"hlsl_type_get_component_offset\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"%s:%u: Unreachable code reached.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (b"/source/libs/vkd3d-shader/hlsl.c\0".as_ptr()
                                as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            integer: (864 as ::core::ffi::c_int) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
                unreachable!();
            }
            _ => {}
        }
        r#type = next_type;
    }
    *regset = type_get_regset(r#type);
    return offset[(*regset).0 as usize];
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_deref_init(
    mut deref: *mut hlsl_deref,
    mut var: *mut hlsl_ir_var,
    mut path_len: ::core::ffi::c_uint,
    mut ctx: *mut hlsl_ctx,
) -> bool {
    (*deref).var = var;
    (*deref).path_len = path_len;
    (*deref).rel_offset.node = ::core::ptr::null_mut::<hlsl_ir_node>();
    (*deref).const_offset = 0 as ::core::ffi::c_uint;
    (*deref).data_type = ::core::ptr::null_mut::<hlsl_type>();
    if path_len == 0 as ::core::ffi::c_uint {
        (*deref).path = ::core::ptr::null_mut::<hlsl_src>();
        return r#true != 0;
    }
    (*deref).path = hlsl_calloc(
        ctx,
        (*deref).path_len as size_t,
        ::core::mem::size_of::<hlsl_src>(),
    ) as *mut hlsl_src;
    if (*deref).path.is_null() {
        (*deref).var = ::core::ptr::null_mut::<hlsl_ir_var>();
        (*deref).path_len = 0 as ::core::ffi::c_uint;
        return r#false != 0;
    }
    return r#true != 0;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_deref_init_child(
    mut dst: *mut hlsl_deref,
    mut src: *const hlsl_deref,
    mut idx: *mut hlsl_ir_node,
    mut ctx: *mut hlsl_ctx,
) -> bool {
    if idx.is_null() {
        return hlsl_deref_copy(dst, src, ctx);
    }
    if !hlsl_deref_init(
        dst,
        (*src).var,
        (*src).path_len.wrapping_add(1 as ::core::ffi::c_uint),
        ctx,
    ) {
        return r#false != 0;
    }
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while i < (*src).path_len {
        hlsl_src_from_node(
            (*dst).path.offset(i as isize),
            (*(*src).path.offset(i as isize)).node,
        );
        i = i.wrapping_add(1);
    }
    hlsl_src_from_node((*dst).path.offset((*src).path_len as isize), idx);
    return r#true != 0;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_deref_init_from_index_chain(
    mut deref: *mut hlsl_deref,
    mut chain: *mut hlsl_ir_node,
    mut ctx: *mut hlsl_ctx,
) -> bool {
    let mut index: *mut hlsl_ir_index = ::core::ptr::null_mut::<hlsl_ir_index>();
    let mut load: *mut hlsl_ir_load = ::core::ptr::null_mut::<hlsl_ir_load>();
    let mut chain_len: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut ptr: *mut hlsl_ir_node = ::core::ptr::null_mut::<hlsl_ir_node>();
    (*deref).path = ::core::ptr::null_mut::<hlsl_src>();
    (*deref).path_len = 0 as ::core::ffi::c_uint;
    (*deref).rel_offset.node = ::core::ptr::null_mut::<hlsl_ir_node>();
    (*deref).const_offset = 0 as ::core::ffi::c_uint;
    if chain.is_null() {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_deref_init_from_index_chain\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"chain\0".as_ptr() as *const ::core::ffi::c_char)
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if (*chain).r#type.0 == hlsl_ir_node_type::HLSL_IR_INDEX.0 {
        if hlsl_index_is_noncontiguous(hlsl_ir_index(chain)) {
            let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel_0,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class_0,
                b"hlsl_deref_init_from_index_chain\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (b"!hlsl_index_is_noncontiguous(hlsl_ir_index(chain))\0"
                            .as_ptr() as *const ::core::ffi::c_char)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
    }
    chain_len = 0 as ::core::ffi::c_uint;
    ptr = chain;
    while (*ptr).r#type.0 == hlsl_ir_node_type::HLSL_IR_INDEX.0 {
        index = hlsl_ir_index(ptr);
        chain_len = chain_len.wrapping_add(1);
        ptr = (*index).val.node;
    }
    if (*ptr).r#type.0 != hlsl_ir_node_type::HLSL_IR_LOAD.0 {
        hlsl_error_(
            ctx,
            &raw mut (*chain).loc,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_INVALID_LVALUE,
            b"hlsl_deref_init_from_index_chain\0".as_ptr() as *const ::core::ffi::c_char,
            b"Invalid l-value.\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        return r#false != 0;
    }
    load = hlsl_ir_load(ptr);
    if !hlsl_deref_init(
        deref,
        (*load).src.var,
        (*load).src.path_len.wrapping_add(chain_len),
        ctx,
    ) {
        return r#false != 0;
    }
    i = 0 as ::core::ffi::c_uint;
    while i < (*load).src.path_len {
        hlsl_src_from_node(
            (*deref).path.offset(i as isize),
            (*(*load).src.path.offset(i as isize)).node,
        );
        i = i.wrapping_add(1);
    }
    chain_len = 0 as ::core::ffi::c_uint;
    ptr = chain;
    while (*ptr).r#type.0 == hlsl_ir_node_type::HLSL_IR_INDEX.0 {
        let mut p: ::core::ffi::c_uint = (*deref)
            .path_len
            .wrapping_sub(1 as ::core::ffi::c_uint)
            .wrapping_sub(chain_len);
        index = hlsl_ir_index(ptr);
        if hlsl_index_is_noncontiguous(index) {
            hlsl_src_from_node(
                (*deref).path.offset(p as isize),
                (*(*deref)
                    .path
                    .offset(p.wrapping_add(1 as ::core::ffi::c_uint) as isize))
                    .node,
            );
            hlsl_src_remove(
                (*deref).path.offset(p.wrapping_add(1 as ::core::ffi::c_uint) as isize),
            );
            hlsl_src_from_node(
                (*deref).path.offset(p.wrapping_add(1 as ::core::ffi::c_uint) as isize),
                (*index).idx.node,
            );
        } else {
            hlsl_src_from_node((*deref).path.offset(p as isize), (*index).idx.node);
        }
        chain_len = chain_len.wrapping_add(1);
        ptr = (*index).val.node;
    }
    if !((*deref).path_len == (*load).src.path_len.wrapping_add(chain_len)) {
        let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_1,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_1,
            b"hlsl_deref_init_from_index_chain\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"deref->path_len == load->src.path_len + chain_len\0"
                        .as_ptr() as *const ::core::ffi::c_char)
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    return r#true != 0;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_deref_get_type(
    mut ctx: *mut hlsl_ctx,
    mut deref: *const hlsl_deref,
) -> *mut hlsl_type {
    let mut r#type: *mut hlsl_type = ::core::ptr::null_mut::<hlsl_type>();
    let mut i: ::core::ffi::c_uint = 0;
    if deref.is_null() {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_deref_get_type\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"deref\0".as_ptr() as *const ::core::ffi::c_char)
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if hlsl_deref_is_lowered(deref) {
        return (*deref).data_type;
    }
    r#type = (*(*deref).var).data_type;
    i = 0 as ::core::ffi::c_uint;
    while i < (*deref).path_len {
        r#type = hlsl_get_element_type_from_path_index(
            ctx,
            r#type,
            (*(*deref).path.offset(i as isize)).node,
        );
        i = i.wrapping_add(1);
    }
    return r#type;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_deref_init_from_component_index(
    mut deref: *mut hlsl_deref,
    mut block: *mut hlsl_block,
    mut prefix: *const hlsl_deref,
    mut index: ::core::ffi::c_uint,
    mut loc: *const vkd3d_shader_location,
    mut ctx: *mut hlsl_ctx,
) -> bool {
    let mut path_len: ::core::ffi::c_uint = 0;
    let mut path_index: ::core::ffi::c_uint = 0;
    let mut deref_path_len: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut path_type: *mut hlsl_type = ::core::ptr::null_mut::<hlsl_type>();
    let mut c: *mut hlsl_ir_node = ::core::ptr::null_mut::<hlsl_ir_node>();
    hlsl_block_init(block);
    path_len = 0 as ::core::ffi::c_uint;
    path_type = hlsl_deref_get_type(ctx, prefix);
    path_index = index;
    while !type_is_single_component(path_type) {
        traverse_path_from_component_index(ctx, &raw mut path_type, &raw mut path_index);
        path_len = path_len.wrapping_add(1);
    }
    if !hlsl_deref_init(
        deref,
        (*prefix).var,
        (*prefix).path_len.wrapping_add(path_len),
        ctx,
    ) {
        return r#false != 0;
    }
    deref_path_len = 0 as ::core::ffi::c_uint;
    i = 0 as ::core::ffi::c_uint;
    while i < (*prefix).path_len {
        let c2rust_fresh4 = deref_path_len;
        deref_path_len = deref_path_len.wrapping_add(1);
        hlsl_src_from_node(
            (*deref).path.offset(c2rust_fresh4 as isize),
            (*(*prefix).path.offset(i as isize)).node,
        );
        i = i.wrapping_add(1);
    }
    path_type = hlsl_deref_get_type(ctx, prefix);
    path_index = index;
    while !type_is_single_component(path_type) {
        let mut next_index: ::core::ffi::c_uint = traverse_path_from_component_index(
            ctx,
            &raw mut path_type,
            &raw mut path_index,
        );
        c = hlsl_block_add_uint_constant(ctx, block, next_index, loc);
        let c2rust_fresh5 = deref_path_len;
        deref_path_len = deref_path_len.wrapping_add(1);
        hlsl_src_from_node((*deref).path.offset(c2rust_fresh5 as isize), c);
    }
    if !(deref_path_len == (*deref).path_len) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_deref_init_from_component_index\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"deref_path_len == deref->path_len\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    return r#true != 0;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_get_element_type_from_path_index(
    mut ctx: *mut hlsl_ctx,
    mut r#type: *const hlsl_type,
    mut idx: *mut hlsl_ir_node,
) -> *mut hlsl_type {
    if idx.is_null() {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_get_element_type_from_path_index\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"idx\0".as_ptr() as *const ::core::ffi::c_char)
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    match (*r#type).class {
        hlsl_type_class::HLSL_CLASS_VECTOR => {
            return hlsl_get_scalar_type(ctx, (*r#type).e.numeric.r#type);
        }
        hlsl_type_class::HLSL_CLASS_MATRIX => {
            if hlsl_type_is_row_major(r#type) {
                return hlsl_get_vector_type(
                    ctx,
                    (*r#type).e.numeric.r#type,
                    (*r#type).e.numeric.dimx,
                )
            } else {
                return hlsl_get_vector_type(
                    ctx,
                    (*r#type).e.numeric.r#type,
                    (*r#type).e.numeric.dimy,
                )
            }
        }
        hlsl_type_class::HLSL_CLASS_ARRAY => return (*r#type).e.array.r#type,
        hlsl_type_class::HLSL_CLASS_STRUCT => {
            let mut c: *mut hlsl_ir_constant = hlsl_ir_constant(idx);
            if !(((*c).value.u[0usize].u as size_t) < (*r#type).e.record.field_count) {
                let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
                let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_0,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_0,
                    b"hlsl_get_element_type_from_path_index\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (b"c->value.u[0].u < type->e.record.field_count\0"
                                .as_ptr() as *const ::core::ffi::c_char)
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
            }
            return (*(*r#type).e.record.fields.offset((*c).value.u[0usize].u as isize))
                .r#type;
        }
        hlsl_type_class::HLSL_CLASS_TEXTURE | hlsl_type_class::HLSL_CLASS_UAV => {
            return (*r#type).e.resource.format;
        }
        _ => {
            let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel_1,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class_1,
                b"hlsl_get_element_type_from_path_index\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"%s:%u: Unreachable code reached.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (b"/source/libs/vkd3d-shader/hlsl.c\0".as_ptr()
                            as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (1069 as ::core::ffi::c_int) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            unreachable!();
        }
    };
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_new_array_type(
    mut ctx: *mut hlsl_ctx,
    mut basic_type: *mut hlsl_type,
    mut array_size: ::core::ffi::c_uint,
    mut array_type: hlsl_array_type,
) -> *mut hlsl_type {
    let mut r#type: *mut hlsl_type = ::core::ptr::null_mut::<hlsl_type>();
    r#type = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_type>()) as *mut hlsl_type;
    if r#type.is_null() {
        return ::core::ptr::null_mut::<hlsl_type>();
    }
    (*r#type).class = hlsl_type_class::HLSL_CLASS_ARRAY;
    (*r#type).modifiers = (*basic_type).modifiers;
    (*r#type).e.array.elements_count = array_size;
    (*r#type).e.array.r#type = basic_type;
    (*r#type).e.array.array_type = array_type;
    (*r#type).sampler_dim = (*basic_type).sampler_dim;
    hlsl_type_calculate_reg_size(ctx, r#type);
    list_add_tail(&raw mut (*ctx).types, &raw mut (*r#type).entry);
    let c2rust_fresh7 = (*ctx).type_count;
    (*ctx).type_count = (*ctx).type_count.wrapping_add(1);
    (*r#type).type_id = c2rust_fresh7;
    return r#type;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_new_stream_output_type(
    mut ctx: *mut hlsl_ctx,
    mut so_type: hlsl_so_object_type,
    mut data_type: *mut hlsl_type,
) -> *mut hlsl_type {
    let mut r#type: *mut hlsl_type = ::core::ptr::null_mut::<hlsl_type>();
    r#type = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_type>()) as *mut hlsl_type;
    if r#type.is_null() {
        return ::core::ptr::null_mut::<hlsl_type>();
    }
    (*r#type).class = hlsl_type_class::HLSL_CLASS_STREAM_OUTPUT;
    (*r#type).e.so.so_type = so_type;
    (*r#type).e.so.r#type = data_type;
    hlsl_type_calculate_reg_size(ctx, r#type);
    list_add_tail(&raw mut (*ctx).types, &raw mut (*r#type).entry);
    let c2rust_fresh9 = (*ctx).type_count;
    (*ctx).type_count = (*ctx).type_count.wrapping_add(1);
    (*r#type).type_id = c2rust_fresh9;
    return r#type;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_new_struct_type(
    mut ctx: *mut hlsl_ctx,
    mut name: *const ::core::ffi::c_char,
    mut fields: *mut hlsl_struct_field,
    mut field_count: size_t,
) -> *mut hlsl_type {
    let mut r#type: *mut hlsl_type = ::core::ptr::null_mut::<hlsl_type>();
    r#type = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_type>()) as *mut hlsl_type;
    if r#type.is_null() {
        return ::core::ptr::null_mut::<hlsl_type>();
    }
    (*r#type).class = hlsl_type_class::HLSL_CLASS_STRUCT;
    (*r#type).name = name;
    (*r#type).e.record.fields = fields as *mut hlsl_struct_field;
    (*r#type).e.record.field_count = field_count;
    hlsl_type_calculate_reg_size(ctx, r#type);
    list_add_tail(&raw mut (*ctx).types, &raw mut (*r#type).entry);
    let c2rust_fresh10 = (*ctx).type_count;
    (*ctx).type_count = (*ctx).type_count.wrapping_add(1);
    (*r#type).type_id = c2rust_fresh10;
    return r#type;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_new_texture_type(
    mut ctx: *mut hlsl_ctx,
    mut dim: hlsl_sampler_dim,
    mut format: *mut hlsl_type,
    mut sample_count: ::core::ffi::c_uint,
) -> *mut hlsl_type {
    let mut r#type: *mut hlsl_type = ::core::ptr::null_mut::<hlsl_type>();
    r#type = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_type>()) as *mut hlsl_type;
    if r#type.is_null() {
        return ::core::ptr::null_mut::<hlsl_type>();
    }
    (*r#type).class = hlsl_type_class::HLSL_CLASS_TEXTURE;
    (*r#type).sampler_dim = dim;
    (*r#type).e.resource.format = format;
    (*r#type).sample_count = sample_count;
    hlsl_type_calculate_reg_size(ctx, r#type);
    list_add_tail(&raw mut (*ctx).types, &raw mut (*r#type).entry);
    let c2rust_fresh11 = (*ctx).type_count;
    (*ctx).type_count = (*ctx).type_count.wrapping_add(1);
    (*r#type).type_id = c2rust_fresh11;
    return r#type;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_new_uav_type(
    mut ctx: *mut hlsl_ctx,
    mut dim: hlsl_sampler_dim,
    mut format: *mut hlsl_type,
    mut rasteriser_ordered: bool,
) -> *mut hlsl_type {
    let mut r#type: *mut hlsl_type = ::core::ptr::null_mut::<hlsl_type>();
    r#type = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_type>()) as *mut hlsl_type;
    if r#type.is_null() {
        return ::core::ptr::null_mut::<hlsl_type>();
    }
    (*r#type).class = hlsl_type_class::HLSL_CLASS_UAV;
    (*r#type).sampler_dim = dim;
    (*r#type).e.resource.format = format;
    (*r#type).e.resource.rasteriser_ordered = rasteriser_ordered;
    hlsl_type_calculate_reg_size(ctx, r#type);
    list_add_tail(&raw mut (*ctx).types, &raw mut (*r#type).entry);
    let c2rust_fresh12 = (*ctx).type_count;
    (*ctx).type_count = (*ctx).type_count.wrapping_add(1);
    (*r#type).type_id = c2rust_fresh12;
    return r#type;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_new_cb_type(
    mut ctx: *mut hlsl_ctx,
    mut format: *mut hlsl_type,
) -> *mut hlsl_type {
    let mut r#type: *mut hlsl_type = ::core::ptr::null_mut::<hlsl_type>();
    r#type = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_type>()) as *mut hlsl_type;
    if r#type.is_null() {
        return ::core::ptr::null_mut::<hlsl_type>();
    }
    (*r#type).class = hlsl_type_class::HLSL_CLASS_CONSTANT_BUFFER;
    (*r#type).e.resource.format = format;
    hlsl_type_calculate_reg_size(ctx, r#type);
    list_add_tail(&raw mut (*ctx).types, &raw mut (*r#type).entry);
    let c2rust_fresh13 = (*ctx).type_count;
    (*ctx).type_count = (*ctx).type_count.wrapping_add(1);
    (*r#type).type_id = c2rust_fresh13;
    return r#type;
}
unsafe extern "C" fn get_case_insensitive_typename(
    mut name: *const ::core::ffi::c_char,
) -> *const ::core::ffi::c_char {
    static mut names: [*const ::core::ffi::c_char; 9] = [
        b"dword\0".as_ptr() as *const ::core::ffi::c_char,
        b"float\0".as_ptr() as *const ::core::ffi::c_char,
        b"geometryshader\0".as_ptr() as *const ::core::ffi::c_char,
        b"matrix\0".as_ptr() as *const ::core::ffi::c_char,
        b"pixelshader\0".as_ptr() as *const ::core::ffi::c_char,
        b"texture\0".as_ptr() as *const ::core::ffi::c_char,
        b"vector\0".as_ptr() as *const ::core::ffi::c_char,
        b"vertexshader\0".as_ptr() as *const ::core::ffi::c_char,
        b"string\0".as_ptr() as *const ::core::ffi::c_char,
    ];
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while (i as usize)
        < ::core::mem::size_of::<[*const ::core::ffi::c_char; 9]>()
            .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>())
    {
        if ascii_strcasecmp(names[i as usize], name) == 0 {
            return names[i as usize];
        }
        i = i.wrapping_add(1);
    }
    return ::core::ptr::null::<::core::ffi::c_char>();
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_get_type(
    mut scope: *mut hlsl_scope,
    mut name: *const ::core::ffi::c_char,
    mut recursive: bool,
    mut case_insensitive: bool,
) -> *mut hlsl_type {
    let mut entry: *mut rb_entry = rb_get(
        &raw mut (*scope).types,
        name as *const ::core::ffi::c_void,
    );
    if !entry.is_null() {
        return (entry as *mut ::core::ffi::c_char)
            .offset(-(16 as ::core::ffi::c_ulong as isize)) as *mut hlsl_type;
    }
    if !(*scope).upper.is_null() {
        if recursive {
            return hlsl_get_type((*scope).upper, name, recursive, case_insensitive);
        }
    } else if case_insensitive as ::core::ffi::c_int != 0
        && {
            name = get_case_insensitive_typename(name);
            !name.is_null()
        }
    {
        entry = rb_get(&raw mut (*scope).types, name as *const ::core::ffi::c_void);
        if !entry.is_null() {
            return (entry as *mut ::core::ffi::c_char)
                .offset(-(16 as ::core::ffi::c_ulong as isize)) as *mut hlsl_type;
        }
    }
    return ::core::ptr::null_mut::<hlsl_type>();
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_get_function(
    mut ctx: *mut hlsl_ctx,
    mut name: *const ::core::ffi::c_char,
) -> *mut hlsl_ir_function {
    let mut entry: *mut rb_entry = ::core::ptr::null_mut::<rb_entry>();
    entry = rb_get(&raw mut (*ctx).functions, name as *const ::core::ffi::c_void);
    if !entry.is_null() {
        return (entry as *mut ::core::ffi::c_char)
            .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_function;
    }
    return ::core::ptr::null_mut::<hlsl_ir_function>();
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_get_first_func_decl(
    mut ctx: *mut hlsl_ctx,
    mut name: *const ::core::ffi::c_char,
) -> *mut hlsl_ir_function_decl {
    let mut func: *mut hlsl_ir_function = ::core::ptr::null_mut::<hlsl_ir_function>();
    let mut entry: *mut rb_entry = ::core::ptr::null_mut::<rb_entry>();
    entry = rb_get(&raw mut (*ctx).functions, name as *const ::core::ffi::c_void);
    if !entry.is_null() {
        func = (entry as *mut ::core::ffi::c_char)
            .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_function;
        return (list_head(&raw mut (*func).overloads) as *mut ::core::ffi::c_char)
            .offset(-(32 as ::core::ffi::c_ulong as isize))
            as *mut hlsl_ir_function_decl;
    }
    return ::core::ptr::null_mut::<hlsl_ir_function_decl>();
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_type_component_count(
    mut r#type: *const hlsl_type,
) -> ::core::ffi::c_uint {
    match (*r#type).class {
        hlsl_type_class::HLSL_CLASS_SCALAR
        | hlsl_type_class::HLSL_CLASS_VECTOR
        | hlsl_type_class::HLSL_CLASS_MATRIX => {
            return (*r#type).e.numeric.dimx.wrapping_mul((*r#type).e.numeric.dimy);
        }
        hlsl_type_class::HLSL_CLASS_STRUCT => {
            let mut count: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
            let mut i: ::core::ffi::c_uint = 0;
            i = 0 as ::core::ffi::c_uint;
            while (i as size_t) < (*r#type).e.record.field_count {
                count = count
                    .wrapping_add(
                        hlsl_type_component_count(
                            (*(*r#type).e.record.fields.offset(i as isize)).r#type,
                        ),
                    );
                i = i.wrapping_add(1);
            }
            return count;
        }
        hlsl_type_class::HLSL_CLASS_ARRAY => {
            return hlsl_type_component_count((*r#type).e.array.r#type)
                .wrapping_mul((*r#type).e.array.elements_count);
        }
        hlsl_type_class::HLSL_CLASS_CONSTANT_BUFFER => {
            return hlsl_type_component_count((*r#type).e.resource.format);
        }
        hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_STATE
        | hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_VIEW
        | hlsl_type_class::HLSL_CLASS_ERROR
        | hlsl_type_class::HLSL_CLASS_PIXEL_SHADER
        | hlsl_type_class::HLSL_CLASS_RASTERIZER_STATE
        | hlsl_type_class::HLSL_CLASS_RENDER_TARGET_VIEW
        | hlsl_type_class::HLSL_CLASS_SAMPLER
        | hlsl_type_class::HLSL_CLASS_STRING
        | hlsl_type_class::HLSL_CLASS_TEXTURE
        | hlsl_type_class::HLSL_CLASS_UAV
        | hlsl_type_class::HLSL_CLASS_VERTEX_SHADER
        | hlsl_type_class::HLSL_CLASS_COMPUTE_SHADER
        | hlsl_type_class::HLSL_CLASS_DOMAIN_SHADER
        | hlsl_type_class::HLSL_CLASS_HULL_SHADER
        | hlsl_type_class::HLSL_CLASS_GEOMETRY_SHADER
        | hlsl_type_class::HLSL_CLASS_BLEND_STATE
        | hlsl_type_class::HLSL_CLASS_STREAM_OUTPUT
        | hlsl_type_class::HLSL_CLASS_NULL => return 1 as ::core::ffi::c_uint,
        hlsl_type_class::HLSL_CLASS_EFFECT_GROUP
        | hlsl_type_class::HLSL_CLASS_PASS
        | hlsl_type_class::HLSL_CLASS_TECHNIQUE
        | hlsl_type_class::HLSL_CLASS_VOID
        | _ => {}
    }
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"hlsl_type_component_count\0".as_ptr() as *const ::core::ffi::c_char,
        b"%s:%u: Unreachable code reached.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (b"/source/libs/vkd3d-shader/hlsl.c\0".as_ptr()
                    as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: (1306 as ::core::ffi::c_int) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    unreachable!();
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_types_are_equal(
    mut t1: *const hlsl_type,
    mut t2: *const hlsl_type,
) -> bool {
    if t1 == t2 {
        return r#true != 0;
    }
    if (*t1).class.0 != (*t2).class.0 {
        return r#false != 0;
    }
    's_174: {
        'c_6: {
            match (*t1).class {
                hlsl_type_class::HLSL_CLASS_SCALAR
                | hlsl_type_class::HLSL_CLASS_VECTOR
                | hlsl_type_class::HLSL_CLASS_MATRIX => {
                    if (*t1).e.numeric.r#type.0 != (*t2).e.numeric.r#type.0 {
                        return r#false != 0;
                    }
                    if (*t1).modifiers & HLSL_MODIFIER_ROW_MAJOR as uint32_t
                        != (*t2).modifiers & HLSL_MODIFIER_ROW_MAJOR as uint32_t
                    {
                        return r#false != 0;
                    }
                    if (*t1).e.numeric.dimx != (*t2).e.numeric.dimx {
                        return r#false != 0;
                    }
                    if (*t1).e.numeric.dimy != (*t2).e.numeric.dimy {
                        return r#false != 0;
                    }
                    return r#true != 0;
                }
                hlsl_type_class::HLSL_CLASS_UAV => {
                    if (*t1).e.resource.rasteriser_ordered as ::core::ffi::c_int
                        != (*t2).e.resource.rasteriser_ordered as ::core::ffi::c_int
                    {
                        return r#false != 0;
                    }
                }
                hlsl_type_class::HLSL_CLASS_TEXTURE => {}
                hlsl_type_class::HLSL_CLASS_SAMPLER => {
                    break 'c_6;
                }
                hlsl_type_class::HLSL_CLASS_STRUCT => {
                    if (*t1).e.record.field_count != (*t2).e.record.field_count {
                        return r#false != 0;
                    }
                    let mut i: size_t = 0 as size_t;
                    while i < (*t1).e.record.field_count {
                        let mut field1: *const hlsl_struct_field = (*t1)
                            .e
                            .record
                            .fields
                            .offset(i as isize);
                        let mut field2: *const hlsl_struct_field = (*t2)
                            .e
                            .record
                            .fields
                            .offset(i as isize);
                        if !hlsl_types_are_equal((*field1).r#type, (*field2).r#type) {
                            return r#false != 0;
                        }
                        if strcmp((*field1).name, (*field2).name) != 0 {
                            return r#false != 0;
                        }
                        i = i.wrapping_add(1);
                    }
                    return r#true != 0;
                }
                hlsl_type_class::HLSL_CLASS_ARRAY => {
                    return (*t1).e.array.elements_count == (*t2).e.array.elements_count
                        && (*t1).e.array.array_type.0 == (*t2).e.array.array_type.0
                        && hlsl_types_are_equal(
                            (*t1).e.array.r#type,
                            (*t2).e.array.r#type,
                        ) as ::core::ffi::c_int != 0;
                }
                hlsl_type_class::HLSL_CLASS_TECHNIQUE => {
                    return (*t1).e.version == (*t2).e.version;
                }
                hlsl_type_class::HLSL_CLASS_CONSTANT_BUFFER => {
                    return hlsl_types_are_equal(
                        (*t1).e.resource.format,
                        (*t2).e.resource.format,
                    );
                }
                hlsl_type_class::HLSL_CLASS_STREAM_OUTPUT => {
                    if (*t1).e.so.so_type.0 != (*t2).e.so.so_type.0 {
                        return r#false != 0;
                    }
                    return hlsl_types_are_equal((*t1).e.so.r#type, (*t2).e.so.r#type);
                }
                hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_STATE
                | hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_VIEW
                | hlsl_type_class::HLSL_CLASS_EFFECT_GROUP
                | hlsl_type_class::HLSL_CLASS_ERROR
                | hlsl_type_class::HLSL_CLASS_PASS
                | hlsl_type_class::HLSL_CLASS_PIXEL_SHADER
                | hlsl_type_class::HLSL_CLASS_RASTERIZER_STATE
                | hlsl_type_class::HLSL_CLASS_RENDER_TARGET_VIEW
                | hlsl_type_class::HLSL_CLASS_STRING
                | hlsl_type_class::HLSL_CLASS_VERTEX_SHADER
                | hlsl_type_class::HLSL_CLASS_VOID
                | hlsl_type_class::HLSL_CLASS_COMPUTE_SHADER
                | hlsl_type_class::HLSL_CLASS_DOMAIN_SHADER
                | hlsl_type_class::HLSL_CLASS_HULL_SHADER
                | hlsl_type_class::HLSL_CLASS_GEOMETRY_SHADER
                | hlsl_type_class::HLSL_CLASS_BLEND_STATE
                | hlsl_type_class::HLSL_CLASS_NULL => return r#true != 0,
                _ => {
                    break 's_174;
                }
            }
            if (*t1).sampler_dim.0 != hlsl_sampler_dim::HLSL_SAMPLER_DIM_GENERIC.0
                && !hlsl_types_are_equal(
                    (*t1).e.resource.format,
                    (*t2).e.resource.format,
                )
            {
                return r#false != 0;
            }
        }
        if (*t1).sampler_dim.0 != (*t2).sampler_dim.0 {
            return r#false != 0;
        }
        return r#true != 0;
    }
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"hlsl_types_are_equal\0".as_ptr() as *const ::core::ffi::c_char,
        b"%s:%u: Unreachable code reached.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (b"/source/libs/vkd3d-shader/hlsl.c\0".as_ptr()
                    as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: (1400 as ::core::ffi::c_int) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    unreachable!();
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_type_clone(
    mut ctx: *mut hlsl_ctx,
    mut old: *mut hlsl_type,
    mut default_majority: ::core::ffi::c_uint,
    mut modifiers: uint32_t,
) -> *mut hlsl_type {
    let mut r#type: *mut hlsl_type = ::core::ptr::null_mut::<hlsl_type>();
    r#type = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_type>()) as *mut hlsl_type;
    if r#type.is_null() {
        return ::core::ptr::null_mut::<hlsl_type>();
    }
    if !(*old).name.is_null() {
        (*r#type).name = hlsl_strdup(ctx, (*old).name);
        if (*r#type).name.is_null() {
            vkd3d_free(r#type as *mut ::core::ffi::c_void);
            return ::core::ptr::null_mut::<hlsl_type>();
        }
    }
    (*r#type).class = (*old).class;
    (*r#type).modifiers = (*old).modifiers | modifiers;
    if (*r#type).modifiers & HLSL_MODIFIERS_MAJORITY_MASK as uint32_t == 0 {
        (*r#type).modifiers = ((*r#type).modifiers as ::core::ffi::c_uint
            | default_majority) as uint32_t;
    }
    (*r#type).sampler_dim = (*old).sampler_dim;
    (*r#type).set_is_minimum_precision((*old).is_minimum_precision() as uint32_t);
    (*r#type).sample_count = (*old).sample_count;
    's_206: {
        match (*old).class {
            hlsl_type_class::HLSL_CLASS_SCALAR
            | hlsl_type_class::HLSL_CLASS_VECTOR
            | hlsl_type_class::HLSL_CLASS_MATRIX => {
                (*r#type).e.numeric.dimx = (*old).e.numeric.dimx;
                (*r#type).e.numeric.dimy = (*old).e.numeric.dimy;
                (*r#type).e.numeric.r#type = (*old).e.numeric.r#type;
                break 's_206;
            }
            hlsl_type_class::HLSL_CLASS_ARRAY => {
                (*r#type).e.array.r#type = hlsl_type_clone(
                    ctx,
                    (*old).e.array.r#type,
                    default_majority,
                    modifiers,
                );
                if (*r#type).e.array.r#type.is_null() {
                    vkd3d_free((*r#type).name as *mut ::core::ffi::c_void);
                    vkd3d_free(r#type as *mut ::core::ffi::c_void);
                    return ::core::ptr::null_mut::<hlsl_type>();
                }
                (*r#type).e.array.elements_count = (*old).e.array.elements_count;
                (*r#type).e.array.array_type = (*old).e.array.array_type;
                break 's_206;
            }
            hlsl_type_class::HLSL_CLASS_STRUCT => {
                let mut field_count: size_t = (*old).e.record.field_count;
                let mut i: size_t = 0;
                (*r#type).e.record.field_count = field_count;
                (*r#type).e.record.fields = hlsl_calloc(
                    ctx,
                    field_count,
                    ::core::mem::size_of::<hlsl_struct_field>(),
                ) as *mut hlsl_struct_field;
                if (*r#type).e.record.fields.is_null() {
                    vkd3d_free((*r#type).name as *mut ::core::ffi::c_void);
                    vkd3d_free(r#type as *mut ::core::ffi::c_void);
                    return ::core::ptr::null_mut::<hlsl_type>();
                }
                i = 0 as size_t;
                while i < field_count {
                    let mut src_field: *const hlsl_struct_field = (*old)
                        .e
                        .record
                        .fields
                        .offset(i as isize);
                    let mut dst_field: *mut hlsl_struct_field = (*r#type)
                        .e
                        .record
                        .fields
                        .offset(i as isize);
                    (*dst_field).loc = (*src_field).loc;
                    (*dst_field).r#type = hlsl_type_clone(
                        ctx,
                        (*src_field).r#type,
                        default_majority,
                        modifiers,
                    );
                    if (*dst_field).r#type.is_null() {
                        vkd3d_free(
                            (*r#type).e.record.fields as *mut ::core::ffi::c_void,
                        );
                        vkd3d_free((*r#type).name as *mut ::core::ffi::c_void);
                        vkd3d_free(r#type as *mut ::core::ffi::c_void);
                        return ::core::ptr::null_mut::<hlsl_type>();
                    }
                    (*dst_field).name = hlsl_strdup(ctx, (*src_field).name);
                    hlsl_clone_semantic(
                        ctx,
                        &raw mut (*dst_field).semantic,
                        &raw const (*src_field).semantic,
                    );
                    i = i.wrapping_add(1);
                }
                break 's_206;
            }
            hlsl_type_class::HLSL_CLASS_UAV => {
                (*r#type).e.resource.rasteriser_ordered = (*old)
                    .e
                    .resource
                    .rasteriser_ordered;
            }
            hlsl_type_class::HLSL_CLASS_TEXTURE => {}
            hlsl_type_class::HLSL_CLASS_TECHNIQUE => {
                (*r#type).e.version = (*old).e.version;
                break 's_206;
            }
            hlsl_type_class::HLSL_CLASS_STREAM_OUTPUT => {
                (*r#type).e.so.so_type = (*old).e.so.so_type;
                break 's_206;
            }
            _ => {
                break 's_206;
            }
        }
        (*r#type).e.resource.format = (*old).e.resource.format;
    }
    hlsl_type_calculate_reg_size(ctx, r#type);
    list_add_tail(&raw mut (*ctx).types, &raw mut (*r#type).entry);
    let c2rust_fresh14 = (*ctx).type_count;
    (*ctx).type_count = (*ctx).type_count.wrapping_add(1);
    (*r#type).type_id = c2rust_fresh14;
    return r#type;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_scope_add_type(
    mut scope: *mut hlsl_scope,
    mut r#type: *mut hlsl_type,
) -> bool {
    if !hlsl_get_type(scope, (*crate::required(r#type)).name, r#false != 0, r#false != 0).is_null() {
        return r#false != 0;
    }
    rb_put(
        &raw mut (*scope).types,
        (*crate::required(r#type)).name as *const ::core::ffi::c_void,
        &raw mut (*crate::required(r#type)).scope_entry,
    );
    return r#true != 0;
}
unsafe extern "C" fn append_new_instr(
    mut ctx: *mut hlsl_ctx,
    mut block: *mut hlsl_block,
    mut instr: *mut hlsl_ir_node,
) -> *mut hlsl_ir_node {
    if instr.is_null() {
        (*block).value = (*ctx).error_instr;
        return (*ctx).error_instr;
    }
    hlsl_block_add_instr(block, instr);
    return instr;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_new_copy(
    mut ctx: *mut hlsl_ctx,
    mut node: *mut hlsl_ir_node,
) -> *mut hlsl_ir_node {
    return hlsl_new_cast(ctx, node, (*node).data_type, &raw mut (*node).loc);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_new_var(
    mut ctx: *mut hlsl_ctx,
    mut name: *const ::core::ffi::c_char,
    mut r#type: *mut hlsl_type,
    mut loc: *const vkd3d_shader_location,
    mut semantic: *const hlsl_semantic,
    mut modifiers: uint32_t,
    mut reg_reservation: *const hlsl_reg_reservation,
) -> *mut hlsl_ir_var {
    let mut var: *mut hlsl_ir_var = ::core::ptr::null_mut::<hlsl_ir_var>();
    let mut k: ::core::ffi::c_uint = 0;
    var = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_ir_var>()) as *mut hlsl_ir_var;
    if var.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_var>();
    }
    (*var).name = name;
    (*var).data_type = r#type;
    (*var).loc = *loc;
    if !semantic.is_null() {
        (*var).semantic = *crate::required(semantic);
    }
    (*var).storage_modifiers = modifiers;
    if !reg_reservation.is_null() {
        (*var).reg_reservation = *crate::required(reg_reservation);
    }
    k = 0 as ::core::ffi::c_uint;
    while k <= hlsl_regset::HLSL_REGSET_LAST_OBJECT.0 {
        let mut i: ::core::ffi::c_uint = 0;
        let mut obj_count: ::core::ffi::c_uint = (*r#type).reg_size[k as usize];
        if obj_count != 0 as ::core::ffi::c_uint {
            (*var).objects_usage[k as usize] = hlsl_calloc(
                ctx,
                obj_count as size_t,
                ::core::mem::size_of::<C2Rust_Unnamed_2>(),
            ) as *mut C2Rust_Unnamed_2;
            if (*var).objects_usage[k as usize].is_null() {
                i = 0 as ::core::ffi::c_uint;
                while i < k {
                    vkd3d_free(
                        (*var).objects_usage[i as usize] as *mut ::core::ffi::c_void,
                    );
                    i = i.wrapping_add(1);
                }
                vkd3d_free(var as *mut ::core::ffi::c_void);
                return ::core::ptr::null_mut::<hlsl_ir_var>();
            }
        }
        k = k.wrapping_add(1);
    }
    return var;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_new_synthetic_var(
    mut ctx: *mut hlsl_ctx,
    mut template: *const ::core::ffi::c_char,
    mut r#type: *mut hlsl_type,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_var {
    let mut string: *mut vkd3d_string_buffer = ::core::ptr::null_mut::<
        vkd3d_string_buffer,
    >();
    let mut var: *mut hlsl_ir_var = ::core::ptr::null_mut::<hlsl_ir_var>();
    string = hlsl_get_string_buffer(ctx);
    if string.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_var>();
    }
    let c2rust_fresh8 = (*ctx).internal_name_counter;
    (*ctx).internal_name_counter = (*ctx).internal_name_counter.wrapping_add(1);
    vkd3d_string_buffer_printf(
        string,
        b"<%s-%u>\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (template) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: (c2rust_fresh8) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    var = hlsl_new_synthetic_var_named(ctx, (*string).buffer, r#type, loc, r#true != 0);
    hlsl_release_string_buffer(ctx, string);
    return var;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_new_synthetic_var_named(
    mut ctx: *mut hlsl_ctx,
    mut name: *const ::core::ffi::c_char,
    mut r#type: *mut hlsl_type,
    mut loc: *const vkd3d_shader_location,
    mut dummy_scope: bool,
) -> *mut hlsl_ir_var {
    let mut var: *mut hlsl_ir_var = ::core::ptr::null_mut::<hlsl_ir_var>();
    let mut name_copy: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    name_copy = hlsl_strdup(ctx, name);
    if name_copy.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_var>();
    }
    var = hlsl_new_var(
        ctx,
        name_copy,
        r#type,
        loc,
        ::core::ptr::null::<hlsl_semantic>(),
        0 as uint32_t,
        ::core::ptr::null::<hlsl_reg_reservation>(),
    );
    if !var.is_null() {
        if dummy_scope {
            list_add_tail(
                &raw mut (*(*ctx).dummy_scope).vars,
                &raw mut (*crate::required(var)).scope_entry,
            );
        } else {
            list_add_tail(&raw mut (*(*ctx).globals).vars, &raw mut (*crate::required(var)).scope_entry);
        }
        (*crate::required(var)).set_is_synthetic(r#true as uint32_t as uint32_t);
    }
    return var;
}
unsafe extern "C" fn type_is_single_reg(mut r#type: *const hlsl_type) -> bool {
    return (*r#type).class.0 == hlsl_type_class::HLSL_CLASS_SCALAR.0
        || (*r#type).class.0 == hlsl_type_class::HLSL_CLASS_VECTOR.0;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_deref_copy(
    mut deref: *mut hlsl_deref,
    mut other: *const hlsl_deref,
    mut ctx: *mut hlsl_ctx,
) -> bool {
    let mut i: ::core::ffi::c_uint = 0;
    memset(
        deref as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<hlsl_deref>(),
    );
    if other.is_null() {
        return r#true != 0;
    }
    if hlsl_deref_is_lowered(other) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_deref_copy\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"!hlsl_deref_is_lowered(other)\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if !hlsl_deref_init(deref, (*other).var, (*other).path_len, ctx) {
        return r#false != 0;
    }
    i = 0 as ::core::ffi::c_uint;
    while i < (*deref).path_len {
        hlsl_src_from_node(
            (*deref).path.offset(i as isize),
            (*(*other).path.offset(i as isize)).node,
        );
        i = i.wrapping_add(1);
    }
    return r#true != 0;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_deref_cleanup(mut deref: *mut hlsl_deref) {
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < (*deref).path_len {
        hlsl_src_remove((*deref).path.offset(i as isize));
        i = i.wrapping_add(1);
    }
    vkd3d_free((*deref).path as *mut ::core::ffi::c_void);
    (*deref).path = ::core::ptr::null_mut::<hlsl_src>();
    (*deref).path_len = 0 as ::core::ffi::c_uint;
    hlsl_src_remove(&raw mut (*deref).rel_offset);
    (*deref).const_offset = 0 as ::core::ffi::c_uint;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_deref_init_simple(
    mut deref: *mut hlsl_deref,
    mut var: *mut hlsl_ir_var,
) {
    memset(
        deref as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<hlsl_deref>(),
    );
    (*deref).var = var;
}
unsafe extern "C" fn init_node(
    mut node: *mut hlsl_ir_node,
    mut r#type: hlsl_ir_node_type,
    mut data_type: *mut hlsl_type,
    mut loc: *const vkd3d_shader_location,
) {
    memset(
        node as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<hlsl_ir_node>(),
    );
    (*node).r#type = r#type;
    (*node).data_type = data_type;
    (*node).loc = *loc;
    list_init(&raw mut (*node).uses);
}
unsafe extern "C" fn hlsl_new_store_index(
    mut ctx: *mut hlsl_ctx,
    mut lhs: *const hlsl_deref,
    mut idx: *mut hlsl_ir_node,
    mut rhs: *mut hlsl_ir_node,
    mut writemask: ::core::ffi::c_uint,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    let mut store: *mut hlsl_ir_store = ::core::ptr::null_mut::<hlsl_ir_store>();
    if lhs.is_null() {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_new_store_index\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"lhs\0".as_ptr() as *const ::core::ffi::c_char)
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if hlsl_deref_is_lowered(lhs) {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"hlsl_new_store_index\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"!hlsl_deref_is_lowered(lhs)\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    store = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_ir_store>())
        as *mut hlsl_ir_store;
    if store.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    init_node(
        &raw mut (*store).node,
        hlsl_ir_node_type::HLSL_IR_STORE,
        ::core::ptr::null_mut::<hlsl_type>(),
        loc,
    );
    if !hlsl_deref_init_child(&raw mut (*store).lhs, lhs, idx, ctx) {
        vkd3d_free(store as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    hlsl_src_from_node(&raw mut (*store).rhs, rhs);
    if writemask == 0 && type_is_single_reg((*crate::required(rhs)).data_type) as ::core::ffi::c_int != 0
    {
        writemask = (((1 as ::core::ffi::c_int) << (*(*crate::required(rhs)).data_type).e.numeric.dimx)
            - 1 as ::core::ffi::c_int) as ::core::ffi::c_uint;
    }
    (*store).writemask = writemask as ::core::ffi::c_uchar;
    return &raw mut (*store).node;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_block_add_store_index(
    mut ctx: *mut hlsl_ctx,
    mut block: *mut hlsl_block,
    mut lhs: *const hlsl_deref,
    mut idx: *mut hlsl_ir_node,
    mut rhs: *mut hlsl_ir_node,
    mut writemask: ::core::ffi::c_uint,
    mut loc: *const vkd3d_shader_location,
) {
    append_new_instr(
        ctx,
        block,
        hlsl_new_store_index(ctx, lhs, idx, rhs, writemask, loc),
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_block_add_simple_store(
    mut ctx: *mut hlsl_ctx,
    mut block: *mut hlsl_block,
    mut lhs: *mut hlsl_ir_var,
    mut rhs: *mut hlsl_ir_node,
) {
    let mut lhs_deref: hlsl_deref = hlsl_deref {
        var: ::core::ptr::null_mut::<hlsl_ir_var>(),
        path_len: 0,
        path: ::core::ptr::null_mut::<hlsl_src>(),
        rel_offset: hlsl_src {
            node: ::core::ptr::null_mut::<hlsl_ir_node>(),
            entry: list {
                next: ::core::ptr::null_mut::<list>(),
                prev: ::core::ptr::null_mut::<list>(),
            },
        },
        const_offset: 0,
        data_type: ::core::ptr::null_mut::<hlsl_type>(),
    };
    hlsl_deref_init_simple(&raw mut lhs_deref, lhs);
    hlsl_block_add_store_index(
        ctx,
        block,
        &raw mut lhs_deref,
        ::core::ptr::null_mut::<hlsl_ir_node>(),
        rhs,
        0 as ::core::ffi::c_uint,
        &raw mut (*crate::required(rhs)).loc,
    );
}
unsafe extern "C" fn hlsl_new_store_parent(
    mut ctx: *mut hlsl_ctx,
    mut lhs: *const hlsl_deref,
    mut path_len: ::core::ffi::c_uint,
    mut rhs: *mut hlsl_ir_node,
    mut writemask: ::core::ffi::c_uint,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    let mut store: *mut hlsl_ir_store = ::core::ptr::null_mut::<hlsl_ir_store>();
    if hlsl_deref_is_lowered(lhs) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_new_store_parent\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"!hlsl_deref_is_lowered(lhs)\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if !((*lhs).path_len >= path_len) {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"hlsl_new_store_parent\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"lhs->path_len >= path_len\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    store = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_ir_store>())
        as *mut hlsl_ir_store;
    if store.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    init_node(
        &raw mut (*store).node,
        hlsl_ir_node_type::HLSL_IR_STORE,
        ::core::ptr::null_mut::<hlsl_type>(),
        loc,
    );
    if !hlsl_deref_init(&raw mut (*store).lhs, (*lhs).var, path_len, ctx) {
        vkd3d_free(store as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while i < path_len {
        hlsl_src_from_node(
            (*store).lhs.path.offset(i as isize),
            (*(*lhs).path.offset(i as isize)).node,
        );
        i = i.wrapping_add(1);
    }
    hlsl_src_from_node(&raw mut (*store).rhs, rhs);
    if writemask == 0 && type_is_single_reg((*rhs).data_type) as ::core::ffi::c_int != 0
    {
        writemask = (((1 as ::core::ffi::c_int) << (*(*rhs).data_type).e.numeric.dimx)
            - 1 as ::core::ffi::c_int) as ::core::ffi::c_uint;
    }
    (*store).writemask = writemask as ::core::ffi::c_uchar;
    return &raw mut (*store).node;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_block_add_store_parent(
    mut ctx: *mut hlsl_ctx,
    mut block: *mut hlsl_block,
    mut lhs: *const hlsl_deref,
    mut path_len: ::core::ffi::c_uint,
    mut rhs: *mut hlsl_ir_node,
    mut writemask: ::core::ffi::c_uint,
    mut loc: *const vkd3d_shader_location,
) {
    append_new_instr(
        ctx,
        block,
        hlsl_new_store_parent(ctx, lhs, path_len, rhs, writemask, loc),
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_block_add_store_component(
    mut ctx: *mut hlsl_ctx,
    mut block: *mut hlsl_block,
    mut lhs: *const hlsl_deref,
    mut comp: ::core::ffi::c_uint,
    mut rhs: *mut hlsl_ir_node,
) {
    let mut comp_path_block: hlsl_block = hlsl_block {
        instrs: list {
            next: ::core::ptr::null_mut::<list>(),
            prev: ::core::ptr::null_mut::<list>(),
        },
        value: ::core::ptr::null_mut::<hlsl_ir_node>(),
    };
    let mut store: *mut hlsl_ir_store = ::core::ptr::null_mut::<hlsl_ir_store>();
    store = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_ir_store>())
        as *mut hlsl_ir_store;
    if store.is_null() {
        return;
    }
    init_node(
        &raw mut (*store).node,
        hlsl_ir_node_type::HLSL_IR_STORE,
        ::core::ptr::null_mut::<hlsl_type>(),
        &raw mut (*rhs).loc,
    );
    if !hlsl_deref_init_from_component_index(
        &raw mut (*store).lhs,
        &raw mut comp_path_block,
        lhs,
        comp,
        &raw mut (*rhs).loc,
        ctx,
    ) {
        vkd3d_free(store as *mut ::core::ffi::c_void);
        return;
    }
    hlsl_block_add_block(block, &raw mut comp_path_block);
    hlsl_src_from_node(&raw mut (*store).rhs, rhs);
    if type_is_single_reg((*rhs).data_type) {
        (*store).writemask = (((1 as ::core::ffi::c_int)
            << (*(*rhs).data_type).e.numeric.dimx) - 1 as ::core::ffi::c_int)
            as ::core::ffi::c_uchar;
    }
    hlsl_block_add_instr(block, &raw mut (*store).node);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_new_call(
    mut ctx: *mut hlsl_ctx,
    mut decl: *mut hlsl_ir_function_decl,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    let mut call: *mut hlsl_ir_call = ::core::ptr::null_mut::<hlsl_ir_call>();
    call = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_ir_call>()) as *mut hlsl_ir_call;
    if call.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    init_node(
        &raw mut (*call).node,
        hlsl_ir_node_type::HLSL_IR_CALL,
        ::core::ptr::null_mut::<hlsl_type>(),
        loc,
    );
    (*call).decl = decl;
    return &raw mut (*call).node;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_new_constant(
    mut ctx: *mut hlsl_ctx,
    mut r#type: *mut hlsl_type,
    mut value: *const hlsl_constant_value,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    let mut c: *mut hlsl_ir_constant = ::core::ptr::null_mut::<hlsl_ir_constant>();
    if !((*r#type).class.0 <= hlsl_type_class::HLSL_CLASS_VECTOR.0
        || (*r#type).class.0 == hlsl_type_class::HLSL_CLASS_NULL.0)
    {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_new_constant\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type->class <= HLSL_CLASS_VECTOR || type->class == HLSL_CLASS_NULL\0"
                        .as_ptr() as *const ::core::ffi::c_char)
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    c = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_ir_constant>())
        as *mut hlsl_ir_constant;
    if c.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    init_node(&raw mut (*c).node, hlsl_ir_node_type::HLSL_IR_CONSTANT, r#type, loc);
    (*c).value = *value as hlsl_constant_value;
    return &raw mut (*c).node;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_block_add_constant(
    mut ctx: *mut hlsl_ctx,
    mut block: *mut hlsl_block,
    mut r#type: *mut hlsl_type,
    mut value: *const hlsl_constant_value,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    return append_new_instr(ctx, block, hlsl_new_constant(ctx, r#type, value, loc));
}
unsafe extern "C" fn hlsl_new_bool_constant(
    mut ctx: *mut hlsl_ctx,
    mut b: bool,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    let mut value: hlsl_constant_value = hlsl_constant_value {
        u: [hlsl_constant_value_component {
            u: 0,
        }; 4],
    };
    value.u[0usize].u = (if b as ::core::ffi::c_int != 0 {
        !(0 as ::core::ffi::c_uint)
    } else {
        0 as ::core::ffi::c_uint
    }) as uint32_t;
    return hlsl_new_constant(
        ctx,
        hlsl_get_scalar_type(ctx, hlsl_base_type::HLSL_TYPE_BOOL),
        &raw mut value,
        loc,
    );
}
unsafe extern "C" fn hlsl_new_float_constant(
    mut ctx: *mut hlsl_ctx,
    mut f: ::core::ffi::c_float,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    let mut value: hlsl_constant_value = hlsl_constant_value {
        u: [hlsl_constant_value_component {
            u: 0,
        }; 4],
    };
    value.u[0usize].f = f;
    return hlsl_new_constant(
        ctx,
        hlsl_get_scalar_type(ctx, hlsl_base_type::HLSL_TYPE_FLOAT),
        &raw mut value,
        loc,
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_block_add_bool_constant(
    mut ctx: *mut hlsl_ctx,
    mut block: *mut hlsl_block,
    mut b: bool,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    return append_new_instr(ctx, block, hlsl_new_bool_constant(ctx, b, loc));
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_block_add_float_constant(
    mut ctx: *mut hlsl_ctx,
    mut block: *mut hlsl_block,
    mut f: ::core::ffi::c_float,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    return append_new_instr(ctx, block, hlsl_new_float_constant(ctx, f, loc));
}
unsafe extern "C" fn hlsl_new_int_constant(
    mut ctx: *mut hlsl_ctx,
    mut n: int32_t,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    let mut value: hlsl_constant_value = hlsl_constant_value {
        u: [hlsl_constant_value_component {
            u: 0,
        }; 4],
    };
    value.u[0usize].i = n;
    return hlsl_new_constant(
        ctx,
        hlsl_get_scalar_type(ctx, hlsl_base_type::HLSL_TYPE_INT),
        &raw mut value,
        loc,
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_block_add_int_constant(
    mut ctx: *mut hlsl_ctx,
    mut block: *mut hlsl_block,
    mut n: int32_t,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    return append_new_instr(ctx, block, hlsl_new_int_constant(ctx, n, loc));
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_new_uint_constant(
    mut ctx: *mut hlsl_ctx,
    mut n: ::core::ffi::c_uint,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    let mut value: hlsl_constant_value = hlsl_constant_value {
        u: [hlsl_constant_value_component {
            u: 0,
        }; 4],
    };
    value.u[0usize].u = n as uint32_t;
    return hlsl_new_constant(
        ctx,
        hlsl_get_scalar_type(ctx, hlsl_base_type::HLSL_TYPE_UINT),
        &raw mut value,
        loc,
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_block_add_uint_constant(
    mut ctx: *mut hlsl_ctx,
    mut block: *mut hlsl_block,
    mut n: ::core::ffi::c_uint,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    return append_new_instr(ctx, block, hlsl_new_uint_constant(ctx, n, loc));
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_new_string_constant(
    mut ctx: *mut hlsl_ctx,
    mut str: *const ::core::ffi::c_char,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    let mut s: *mut hlsl_ir_string_constant = ::core::ptr::null_mut::<
        hlsl_ir_string_constant,
    >();
    s = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_ir_string_constant>())
        as *mut hlsl_ir_string_constant;
    if s.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    init_node(
        &raw mut (*s).node,
        hlsl_ir_node_type::HLSL_IR_STRING_CONSTANT,
        (*ctx).builtin_types.string,
        loc,
    );
    (*s).string = hlsl_strdup(ctx, str);
    if (*s).string.is_null() {
        hlsl_free_instr(&raw mut (*s).node);
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    return &raw mut (*s).node;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_new_null_constant(
    mut ctx: *mut hlsl_ctx,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    let mut value: hlsl_constant_value = hlsl_constant_value {
        u: [
            hlsl_constant_value_component {
                u: 0 as uint32_t,
            },
            hlsl_constant_value_component {
                u: 0,
            },
            hlsl_constant_value_component {
                u: 0,
            },
            hlsl_constant_value_component {
                u: 0,
            },
        ],
    };
    return hlsl_new_constant(ctx, (*ctx).builtin_types.null, &raw mut value, loc);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_constant_is_zero(mut c: *mut hlsl_ir_constant) -> bool {
    let mut data_type: *mut hlsl_type = (*c).node.data_type;
    let mut k: ::core::ffi::c_uint = 0;
    k = 0 as ::core::ffi::c_uint;
    while k < (*data_type).e.numeric.dimx {
        match (*data_type).e.numeric.r#type {
            hlsl_base_type::HLSL_TYPE_FLOAT | hlsl_base_type::HLSL_TYPE_HALF => {
                if (*c).value.u[k as usize].f != 0.0f32 {
                    return r#false != 0;
                }
            }
            hlsl_base_type::HLSL_TYPE_DOUBLE => {
                if (*c).value.u[k as usize].d != 0.0f64 {
                    return r#false != 0;
                }
            }
            hlsl_base_type::HLSL_TYPE_UINT
            | hlsl_base_type::HLSL_TYPE_INT
            | hlsl_base_type::HLSL_TYPE_BOOL
            | hlsl_base_type::HLSL_TYPE_MIN16UINT => {
                if (*c).value.u[k as usize].u != 0 as uint32_t {
                    return r#false != 0;
                }
            }
            _ => {}
        }
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_constant_is_one(mut c: *mut hlsl_ir_constant) -> bool {
    let mut data_type: *mut hlsl_type = (*c).node.data_type;
    let mut k: ::core::ffi::c_uint = 0;
    k = 0 as ::core::ffi::c_uint;
    while k < (*data_type).e.numeric.dimx {
        match (*data_type).e.numeric.r#type {
            hlsl_base_type::HLSL_TYPE_FLOAT | hlsl_base_type::HLSL_TYPE_HALF => {
                if (*c).value.u[k as usize].f != 1.0f32 {
                    return r#false != 0;
                }
            }
            hlsl_base_type::HLSL_TYPE_DOUBLE => {
                if (*c).value.u[k as usize].d != 1.0f64 {
                    return r#false != 0;
                }
            }
            hlsl_base_type::HLSL_TYPE_UINT
            | hlsl_base_type::HLSL_TYPE_INT
            | hlsl_base_type::HLSL_TYPE_MIN16UINT => {
                if (*c).value.u[k as usize].u != 1 as uint32_t {
                    return r#false != 0;
                }
            }
            hlsl_base_type::HLSL_TYPE_BOOL => {
                if (*c).value.u[k as usize].u != !(0 as ::core::ffi::c_int) as uint32_t {
                    return r#false != 0;
                }
            }
            _ => {}
        }
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn hlsl_new_expr(
    mut ctx: *mut hlsl_ctx,
    mut op: hlsl_ir_expr_op,
    mut operands: *mut *mut hlsl_ir_node,
    mut data_type: *mut hlsl_type,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    let mut expr: *mut hlsl_ir_expr = ::core::ptr::null_mut::<hlsl_ir_expr>();
    let mut i: ::core::ffi::c_uint = 0;
    expr = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_ir_expr>()) as *mut hlsl_ir_expr;
    if expr.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    init_node(&raw mut (*expr).node, hlsl_ir_node_type::HLSL_IR_EXPR, data_type, loc);
    (*expr).op = op;
    i = 0 as ::core::ffi::c_uint;
    while i < HLSL_MAX_OPERANDS as ::core::ffi::c_uint {
        hlsl_src_from_node(
            (&raw mut (*expr).operands as *mut hlsl_src).offset(i as isize),
            *operands.offset(i as isize),
        );
        i = i.wrapping_add(1);
    }
    return &raw mut (*expr).node;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_block_add_expr(
    mut ctx: *mut hlsl_ctx,
    mut block: *mut hlsl_block,
    mut op: hlsl_ir_expr_op,
    mut operands: *mut *mut hlsl_ir_node,
    mut data_type: *mut hlsl_type,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    return append_new_instr(
        ctx,
        block,
        hlsl_new_expr(ctx, op, operands, data_type, loc),
    );
}
unsafe extern "C" fn hlsl_new_unary_expr(
    mut ctx: *mut hlsl_ctx,
    mut op: hlsl_ir_expr_op,
    mut arg: *mut hlsl_ir_node,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    let mut operands: [*mut hlsl_ir_node; 3] = [
        arg,
        ::core::ptr::null_mut::<hlsl_ir_node>(),
        ::core::ptr::null_mut::<hlsl_ir_node>(),
    ];
    return hlsl_new_expr(
        ctx,
        op,
        &raw mut operands as *mut *mut hlsl_ir_node,
        (*arg).data_type,
        loc,
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_block_add_unary_expr(
    mut ctx: *mut hlsl_ctx,
    mut block: *mut hlsl_block,
    mut op: hlsl_ir_expr_op,
    mut arg: *mut hlsl_ir_node,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    return append_new_instr(ctx, block, hlsl_new_unary_expr(ctx, op, arg, loc));
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_new_binary_expr(
    mut ctx: *mut hlsl_ctx,
    mut op: hlsl_ir_expr_op,
    mut arg1: *mut hlsl_ir_node,
    mut arg2: *mut hlsl_ir_node,
) -> *mut hlsl_ir_node {
    let mut operands: [*mut hlsl_ir_node; 3] = [
        arg1,
        arg2,
        ::core::ptr::null_mut::<hlsl_ir_node>(),
    ];
    return hlsl_new_expr(
        ctx,
        op,
        &raw mut operands as *mut *mut hlsl_ir_node,
        (*arg1).data_type,
        &raw mut (*arg1).loc,
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_block_add_binary_expr(
    mut ctx: *mut hlsl_ctx,
    mut block: *mut hlsl_block,
    mut op: hlsl_ir_expr_op,
    mut arg1: *mut hlsl_ir_node,
    mut arg2: *mut hlsl_ir_node,
) -> *mut hlsl_ir_node {
    return append_new_instr(ctx, block, hlsl_new_binary_expr(ctx, op, arg1, arg2));
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_new_ternary_expr(
    mut ctx: *mut hlsl_ctx,
    mut op: hlsl_ir_expr_op,
    mut arg1: *mut hlsl_ir_node,
    mut arg2: *mut hlsl_ir_node,
    mut arg3: *mut hlsl_ir_node,
) -> *mut hlsl_ir_node {
    let mut operands: [*mut hlsl_ir_node; 3] = [arg1, arg2, arg3];
    return hlsl_new_expr(
        ctx,
        op,
        &raw mut operands as *mut *mut hlsl_ir_node,
        (*arg1).data_type,
        &raw mut (*arg1).loc,
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_new_cast(
    mut ctx: *mut hlsl_ctx,
    mut node: *mut hlsl_ir_node,
    mut r#type: *mut hlsl_type,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    let mut cast: *mut hlsl_ir_node = ::core::ptr::null_mut::<hlsl_ir_node>();
    cast = hlsl_new_unary_expr(ctx, hlsl_ir_expr_op::HLSL_OP1_CAST, node, loc);
    if !cast.is_null() {
        (*crate::required(cast)).data_type = r#type;
    }
    return cast;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_block_add_cast(
    mut ctx: *mut hlsl_ctx,
    mut block: *mut hlsl_block,
    mut arg: *mut hlsl_ir_node,
    mut r#type: *mut hlsl_type,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    return append_new_instr(ctx, block, hlsl_new_cast(ctx, arg, r#type, loc));
}
unsafe extern "C" fn hlsl_new_error_expr(mut ctx: *mut hlsl_ctx) -> *mut hlsl_ir_node {
    static mut loc: vkd3d_shader_location = vkd3d_shader_location {
        source_name: b"<error>\0".as_ptr() as *const ::core::ffi::c_char,
        line: 0,
        column: 0,
    };
    let mut operands: [*mut hlsl_ir_node; 3] = [
        ::core::ptr::null_mut::<hlsl_ir_node>(),
        ::core::ptr::null_mut::<hlsl_ir_node>(),
        ::core::ptr::null_mut::<hlsl_ir_node>(),
    ];
    return hlsl_new_expr(
        ctx,
        hlsl_ir_expr_op::HLSL_OP0_ERROR,
        &raw mut operands as *mut *mut hlsl_ir_node,
        (*ctx).builtin_types.error,
        &raw const loc,
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_new_if(
    mut ctx: *mut hlsl_ctx,
    mut condition: *mut hlsl_ir_node,
    mut then_block: *mut hlsl_block,
    mut else_block: *mut hlsl_block,
    mut flatten_type: hlsl_if_flatten_type,
    mut is_loop_condition: bool,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    let mut iff: *mut hlsl_ir_if = ::core::ptr::null_mut::<hlsl_ir_if>();
    iff = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_ir_if>()) as *mut hlsl_ir_if;
    if iff.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    init_node(
        &raw mut (*iff).node,
        hlsl_ir_node_type::HLSL_IR_IF,
        ::core::ptr::null_mut::<hlsl_type>(),
        loc,
    );
    (*iff).flatten_type = flatten_type;
    hlsl_src_from_node(&raw mut (*iff).condition, condition);
    hlsl_block_init(&raw mut (*iff).then_block);
    hlsl_block_add_block(&raw mut (*iff).then_block, then_block);
    hlsl_block_init(&raw mut (*iff).else_block);
    if !else_block.is_null() {
        hlsl_block_add_block(&raw mut (*iff).else_block, else_block);
    }
    (*iff).is_loop_conditional = is_loop_condition;
    return &raw mut (*iff).node;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_block_add_if(
    mut ctx: *mut hlsl_ctx,
    mut block: *mut hlsl_block,
    mut condition: *mut hlsl_ir_node,
    mut then_block: *mut hlsl_block,
    mut else_block: *mut hlsl_block,
    mut flatten_type: hlsl_if_flatten_type,
    mut is_loop_condition: bool,
    mut loc: *const vkd3d_shader_location,
) {
    let mut instr: *mut hlsl_ir_node = hlsl_new_if(
        ctx,
        condition,
        then_block,
        else_block,
        flatten_type,
        is_loop_condition,
        loc,
    );
    if !instr.is_null() {
        hlsl_block_add_instr(block, instr);
    } else {
        hlsl_block_cleanup(then_block);
        if !else_block.is_null() {
            hlsl_block_cleanup(else_block);
        }
    };
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_new_switch_case(
    mut ctx: *mut hlsl_ctx,
    mut value: ::core::ffi::c_uint,
    mut is_default: bool,
    mut body: *mut hlsl_block,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_switch_case {
    let mut c: *mut hlsl_ir_switch_case = ::core::ptr::null_mut::<hlsl_ir_switch_case>();
    c = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_ir_switch_case>())
        as *mut hlsl_ir_switch_case;
    if c.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_switch_case>();
    }
    (*c).value = value;
    (*c).is_default = is_default;
    hlsl_block_init(&raw mut (*c).body);
    if !body.is_null() {
        hlsl_block_add_block(&raw mut (*c).body, body);
    }
    (*c).loc = *loc;
    return c;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_new_switch(
    mut ctx: *mut hlsl_ctx,
    mut selector: *mut hlsl_ir_node,
    mut cases: *mut list,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    let mut s: *mut hlsl_ir_switch = ::core::ptr::null_mut::<hlsl_ir_switch>();
    s = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_ir_switch>()) as *mut hlsl_ir_switch;
    if s.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    init_node(
        &raw mut (*s).node,
        hlsl_ir_node_type::HLSL_IR_SWITCH,
        ::core::ptr::null_mut::<hlsl_type>(),
        loc,
    );
    hlsl_src_from_node(&raw mut (*s).selector, selector);
    list_init(&raw mut (*s).cases);
    if !cases.is_null() {
        list_move_head(&raw mut (*s).cases, cases);
    }
    return &raw mut (*s).node;
}
unsafe extern "C" fn hlsl_new_load_index(
    mut ctx: *mut hlsl_ctx,
    mut deref: *const hlsl_deref,
    mut idx: *mut hlsl_ir_node,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_load {
    let mut load: *mut hlsl_ir_load = ::core::ptr::null_mut::<hlsl_ir_load>();
    let mut r#type: *mut hlsl_type = ::core::ptr::null_mut::<hlsl_type>();
    if hlsl_deref_is_lowered(deref) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_new_load_index\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"!hlsl_deref_is_lowered(deref)\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    r#type = hlsl_deref_get_type(ctx, deref);
    if !idx.is_null() {
        r#type = hlsl_get_element_type_from_path_index(ctx, r#type, idx);
    }
    load = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_ir_load>()) as *mut hlsl_ir_load;
    if load.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_load>();
    }
    init_node(&raw mut (*load).node, hlsl_ir_node_type::HLSL_IR_LOAD, r#type, loc);
    if !hlsl_deref_init_child(&raw mut (*load).src, deref, idx, ctx) {
        vkd3d_free(load as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<hlsl_ir_load>();
    }
    return load;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_block_add_load_index(
    mut ctx: *mut hlsl_ctx,
    mut block: *mut hlsl_block,
    mut deref: *const hlsl_deref,
    mut idx: *mut hlsl_ir_node,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    let mut load: *mut hlsl_ir_load = hlsl_new_load_index(ctx, deref, idx, loc);
    return append_new_instr(
        ctx,
        block,
        if !load.is_null() {
            &raw mut (*crate::required(load)).node
        } else {
            ::core::ptr::null_mut::<hlsl_ir_node>()
        },
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_block_add_load_parent(
    mut ctx: *mut hlsl_ctx,
    mut block: *mut hlsl_block,
    mut deref: *const hlsl_deref,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    let mut tmp_deref: hlsl_deref = hlsl_deref {
        var: ::core::ptr::null_mut::<hlsl_ir_var>(),
        path_len: 0,
        path: ::core::ptr::null_mut::<hlsl_src>(),
        rel_offset: hlsl_src {
            node: ::core::ptr::null_mut::<hlsl_ir_node>(),
            entry: list {
                next: ::core::ptr::null_mut::<list>(),
                prev: ::core::ptr::null_mut::<list>(),
            },
        },
        const_offset: 0,
        data_type: ::core::ptr::null_mut::<hlsl_type>(),
    };
    if !((*deref).path_len >= 1 as ::core::ffi::c_uint) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_block_add_load_parent\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"deref->path_len >= 1\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    tmp_deref = *deref;
    tmp_deref.path_len = (*deref).path_len.wrapping_sub(1 as ::core::ffi::c_uint);
    return hlsl_block_add_load_index(
        ctx,
        block,
        &raw mut tmp_deref,
        ::core::ptr::null_mut::<hlsl_ir_node>(),
        loc,
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_new_var_load(
    mut ctx: *mut hlsl_ctx,
    mut var: *mut hlsl_ir_var,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_load {
    let mut var_deref: hlsl_deref = hlsl_deref {
        var: ::core::ptr::null_mut::<hlsl_ir_var>(),
        path_len: 0,
        path: ::core::ptr::null_mut::<hlsl_src>(),
        rel_offset: hlsl_src {
            node: ::core::ptr::null_mut::<hlsl_ir_node>(),
            entry: list {
                next: ::core::ptr::null_mut::<list>(),
                prev: ::core::ptr::null_mut::<list>(),
            },
        },
        const_offset: 0,
        data_type: ::core::ptr::null_mut::<hlsl_type>(),
    };
    hlsl_deref_init_simple(&raw mut var_deref, var);
    return hlsl_new_load_index(
        ctx,
        &raw mut var_deref,
        ::core::ptr::null_mut::<hlsl_ir_node>(),
        loc,
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_block_add_simple_load(
    mut ctx: *mut hlsl_ctx,
    mut block: *mut hlsl_block,
    mut var: *mut hlsl_ir_var,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    let mut var_deref: hlsl_deref = hlsl_deref {
        var: ::core::ptr::null_mut::<hlsl_ir_var>(),
        path_len: 0,
        path: ::core::ptr::null_mut::<hlsl_src>(),
        rel_offset: hlsl_src {
            node: ::core::ptr::null_mut::<hlsl_ir_node>(),
            entry: list {
                next: ::core::ptr::null_mut::<list>(),
                prev: ::core::ptr::null_mut::<list>(),
            },
        },
        const_offset: 0,
        data_type: ::core::ptr::null_mut::<hlsl_type>(),
    };
    hlsl_deref_init_simple(&raw mut var_deref, var);
    return hlsl_block_add_load_index(
        ctx,
        block,
        &raw mut var_deref,
        ::core::ptr::null_mut::<hlsl_ir_node>(),
        loc,
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_block_add_load_component(
    mut ctx: *mut hlsl_ctx,
    mut block: *mut hlsl_block,
    mut deref: *const hlsl_deref,
    mut comp: ::core::ffi::c_uint,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    let mut r#type: *mut hlsl_type = ::core::ptr::null_mut::<hlsl_type>();
    let mut comp_type: *mut hlsl_type = ::core::ptr::null_mut::<hlsl_type>();
    let mut comp_path_block: hlsl_block = hlsl_block {
        instrs: list {
            next: ::core::ptr::null_mut::<list>(),
            prev: ::core::ptr::null_mut::<list>(),
        },
        value: ::core::ptr::null_mut::<hlsl_ir_node>(),
    };
    let mut load: *mut hlsl_ir_load = ::core::ptr::null_mut::<hlsl_ir_load>();
    load = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_ir_load>()) as *mut hlsl_ir_load;
    if load.is_null() {
        (*block).value = (*ctx).error_instr;
        return (*ctx).error_instr;
    }
    r#type = hlsl_deref_get_type(ctx, deref);
    comp_type = hlsl_type_get_component_type(ctx, r#type, comp);
    init_node(&raw mut (*load).node, hlsl_ir_node_type::HLSL_IR_LOAD, comp_type, loc);
    if !hlsl_deref_init_from_component_index(
        &raw mut (*load).src,
        &raw mut comp_path_block,
        deref,
        comp,
        loc,
        ctx,
    ) {
        vkd3d_free(load as *mut ::core::ffi::c_void);
        (*block).value = (*ctx).error_instr;
        return (*ctx).error_instr;
    }
    hlsl_block_add_block(block, &raw mut comp_path_block);
    hlsl_block_add_instr(block, &raw mut (*load).node);
    return &raw mut (*load).node;
}
unsafe extern "C" fn hlsl_new_resource_load(
    mut ctx: *mut hlsl_ctx,
    mut params: *const hlsl_resource_load_params,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_resource_load {
    let mut load: *mut hlsl_ir_resource_load = ::core::ptr::null_mut::<
        hlsl_ir_resource_load,
    >();
    load = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_ir_resource_load>())
        as *mut hlsl_ir_resource_load;
    if load.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_resource_load>();
    }
    init_node(
        &raw mut (*load).node,
        hlsl_ir_node_type::HLSL_IR_RESOURCE_LOAD,
        (*params).format,
        loc,
    );
    (*load).load_type = (*params).r#type;
    if !hlsl_deref_init_from_index_chain(
        &raw mut (*load).resource,
        (*params).resource,
        ctx,
    ) {
        vkd3d_free(load as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<hlsl_ir_resource_load>();
    }
    if !(*params).sampler.is_null() {
        if !hlsl_deref_init_from_index_chain(
            &raw mut (*load).sampler,
            (*params).sampler,
            ctx,
        ) {
            hlsl_deref_cleanup(&raw mut (*load).resource);
            vkd3d_free(load as *mut ::core::ffi::c_void);
            return ::core::ptr::null_mut::<hlsl_ir_resource_load>();
        }
    }
    hlsl_src_from_node(&raw mut (*load).coords, (*params).coords);
    hlsl_src_from_node(&raw mut (*load).sample_index, (*params).sample_index);
    hlsl_src_from_node(&raw mut (*load).texel_offset, (*params).texel_offset);
    hlsl_src_from_node(&raw mut (*load).lod, (*params).lod);
    hlsl_src_from_node(&raw mut (*load).ddx, (*params).ddx);
    hlsl_src_from_node(&raw mut (*load).ddy, (*params).ddy);
    hlsl_src_from_node(&raw mut (*load).cmp, (*params).cmp);
    (*load).sampling_dim = (*params).sampling_dim;
    if (*load).sampling_dim.0 == hlsl_sampler_dim::HLSL_SAMPLER_DIM_GENERIC.0 {
        (*load).sampling_dim = (*hlsl_deref_get_type(ctx, &raw mut (*load).resource))
            .sampler_dim;
    }
    return load;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_block_add_resource_load(
    mut ctx: *mut hlsl_ctx,
    mut block: *mut hlsl_block,
    mut params: *const hlsl_resource_load_params,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    let mut load: *mut hlsl_ir_resource_load = ::core::ptr::null_mut::<
        hlsl_ir_resource_load,
    >();
    load = hlsl_new_resource_load(ctx, params, loc);
    if load.is_null() {
        (*block).value = (*ctx).error_instr;
        return (*ctx).error_instr;
    }
    if (*crate::required(load)).sampling_dim.0 == hlsl_sampler_dim::HLSL_SAMPLER_DIM_STRUCTURED_BUFFER.0
        || (*(*crate::required(load)).resource.var).is_tgsm() as ::core::ffi::c_int != 0
    {
        hlsl_src_from_node(
            &raw mut (*crate::required(load)).byte_offset,
            hlsl_block_add_uint_constant(ctx, block, 0 as ::core::ffi::c_uint, loc),
        );
    }
    return append_new_instr(ctx, block, &raw mut (*crate::required(load)).node);
}
unsafe extern "C" fn hlsl_new_resource_store(
    mut ctx: *mut hlsl_ctx,
    mut r#type: hlsl_resource_store_type,
    mut resource: *const hlsl_deref,
    mut byte_offset: *mut hlsl_ir_node,
    mut coords: *mut hlsl_ir_node,
    mut value: *mut hlsl_ir_node,
    mut writemask: uint32_t,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    let mut store: *mut hlsl_ir_resource_store = ::core::ptr::null_mut::<
        hlsl_ir_resource_store,
    >();
    if r#type.0 != hlsl_resource_store_type::HLSL_RESOURCE_STORE.0
        || (*(*resource).var).is_tgsm() == 0
            && (*hlsl_deref_get_type(ctx, resource)).sampler_dim.0
                != hlsl_sampler_dim::HLSL_SAMPLER_DIM_STRUCTURED_BUFFER.0
    {
        if !byte_offset.is_null() {
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"hlsl_new_resource_store\0".as_ptr() as *const ::core::ffi::c_char,
                b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (b"!byte_offset\0".as_ptr()
                            as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
    }
    store = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_ir_resource_store>())
        as *mut hlsl_ir_resource_store;
    if store.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    init_node(
        &raw mut (*store).node,
        hlsl_ir_node_type::HLSL_IR_RESOURCE_STORE,
        ::core::ptr::null_mut::<hlsl_type>(),
        loc,
    );
    (*store).store_type = r#type;
    (*store).writemask = writemask as uint8_t;
    hlsl_deref_copy(&raw mut (*store).resource, resource, ctx);
    hlsl_src_from_node(&raw mut (*store).byte_offset, byte_offset);
    hlsl_src_from_node(&raw mut (*store).coords, coords);
    hlsl_src_from_node(&raw mut (*store).value, value);
    return &raw mut (*store).node;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_block_add_resource_store(
    mut ctx: *mut hlsl_ctx,
    mut block: *mut hlsl_block,
    mut r#type: hlsl_resource_store_type,
    mut resource: *const hlsl_deref,
    mut byte_offset: *mut hlsl_ir_node,
    mut coords: *mut hlsl_ir_node,
    mut value: *mut hlsl_ir_node,
    mut writemask: uint32_t,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    return append_new_instr(
        ctx,
        block,
        hlsl_new_resource_store(
            ctx,
            r#type,
            resource,
            byte_offset,
            coords,
            value,
            writemask,
            loc,
        ),
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_new_swizzle(
    mut ctx: *mut hlsl_ctx,
    mut s: uint32_t,
    mut component_count: ::core::ffi::c_uint,
    mut val: *mut hlsl_ir_node,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    let mut swizzle: *mut hlsl_ir_swizzle = ::core::ptr::null_mut::<hlsl_ir_swizzle>();
    let mut r#type: *mut hlsl_type = ::core::ptr::null_mut::<hlsl_type>();
    if (*(*crate::required(val)).data_type).class.0 == hlsl_type_class::HLSL_CLASS_ERROR.0 {
        return val;
    }
    if !((*(*crate::required(val)).data_type).class.0 <= hlsl_type_class::HLSL_CLASS_VECTOR.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_new_swizzle\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"val->data_type->class <= HLSL_CLASS_VECTOR\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    swizzle = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_ir_swizzle>())
        as *mut hlsl_ir_swizzle;
    if swizzle.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    if component_count > 1 as ::core::ffi::c_uint {
        r#type = hlsl_get_vector_type(
            ctx,
            (*(*crate::required(val)).data_type).e.numeric.r#type,
            component_count,
        );
    } else {
        r#type = hlsl_get_scalar_type(ctx, (*(*crate::required(val)).data_type).e.numeric.r#type);
    }
    init_node(&raw mut (*swizzle).node, hlsl_ir_node_type::HLSL_IR_SWIZZLE, r#type, loc);
    hlsl_src_from_node(&raw mut (*swizzle).val, val);
    (*swizzle).u.vector = s;
    return &raw mut (*swizzle).node;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_block_add_swizzle(
    mut ctx: *mut hlsl_ctx,
    mut block: *mut hlsl_block,
    mut s: uint32_t,
    mut width: ::core::ffi::c_uint,
    mut val: *mut hlsl_ir_node,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    return append_new_instr(ctx, block, hlsl_new_swizzle(ctx, s, width, val, loc));
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_new_matrix_swizzle(
    mut ctx: *mut hlsl_ctx,
    mut s: hlsl_matrix_swizzle,
    mut component_count: ::core::ffi::c_uint,
    mut val: *mut hlsl_ir_node,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    let mut swizzle: *mut hlsl_ir_swizzle = ::core::ptr::null_mut::<hlsl_ir_swizzle>();
    let mut r#type: *mut hlsl_type = ::core::ptr::null_mut::<hlsl_type>();
    if !((*(*crate::required(val)).data_type).class.0 == hlsl_type_class::HLSL_CLASS_MATRIX.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_new_matrix_swizzle\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"val->data_type->class == HLSL_CLASS_MATRIX\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    swizzle = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_ir_swizzle>())
        as *mut hlsl_ir_swizzle;
    if swizzle.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    if component_count > 1 as ::core::ffi::c_uint {
        r#type = hlsl_get_vector_type(
            ctx,
            (*(*crate::required(val)).data_type).e.numeric.r#type,
            component_count,
        );
    } else {
        r#type = hlsl_get_scalar_type(ctx, (*(*crate::required(val)).data_type).e.numeric.r#type);
    }
    init_node(&raw mut (*swizzle).node, hlsl_ir_node_type::HLSL_IR_SWIZZLE, r#type, loc);
    hlsl_src_from_node(&raw mut (*swizzle).val, val);
    (*swizzle).u.matrix = s as hlsl_matrix_swizzle;
    return &raw mut (*swizzle).node;
}
unsafe extern "C" fn new_compile(
    mut ctx: *mut hlsl_ctx,
    mut profile: *const hlsl_profile_info,
    mut decl: *mut hlsl_ir_function_decl,
    mut initializer: *mut hlsl_block,
    mut r#type: *mut hlsl_type,
    mut stream: uint32_t,
    mut count: size_t,
    mut output_decls: *mut *const ::core::ffi::c_char,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_compile {
    let mut compile: *mut hlsl_ir_compile = ::core::ptr::null_mut::<hlsl_ir_compile>();
    compile = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_ir_compile>())
        as *mut hlsl_ir_compile;
    if compile.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_compile>();
    }
    init_node(&raw mut (*compile).node, hlsl_ir_node_type::HLSL_IR_COMPILE, r#type, loc);
    hlsl_block_init(&raw mut (*compile).initializers);
    hlsl_block_add_block(&raw mut (*compile).initializers, initializer);
    (*compile).profile = profile as *const hlsl_profile_info;
    (*compile).decl = decl;
    (*compile).output.stream = stream;
    (*compile).output.count = count as ::core::ffi::c_uint;
    let mut i: size_t = 0 as size_t;
    while i < count {
        if !(*output_decls.offset(i as isize)).is_null() {
            (*compile).output.decls[i] = hlsl_strdup(
                ctx,
                *output_decls.offset(i as isize),
            );
        }
        i = i.wrapping_add(1);
    }
    return compile;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_new_compile(
    mut ctx: *mut hlsl_ctx,
    mut profile: *const hlsl_profile_info,
    mut decl: *mut hlsl_ir_function_decl,
    mut initializer: *mut hlsl_block,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    let mut compile: *mut hlsl_ir_compile = ::core::ptr::null_mut::<hlsl_ir_compile>();
    let mut r#type: *mut hlsl_type = ::core::ptr::null_mut::<hlsl_type>();
    match (*profile).r#type {
        vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL => {
            r#type = hlsl_get_type(
                (*ctx).cur_scope,
                b"PixelShader\0".as_ptr() as *const ::core::ffi::c_char,
                r#true != 0,
                r#true != 0,
            );
        }
        vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX => {
            r#type = hlsl_get_type(
                (*ctx).cur_scope,
                b"VertexShader\0".as_ptr() as *const ::core::ffi::c_char,
                r#true != 0,
                r#true != 0,
            );
        }
        vkd3d_shader_type::VKD3D_SHADER_TYPE_GEOMETRY => {
            r#type = hlsl_get_type(
                (*ctx).cur_scope,
                b"GeometryShader\0".as_ptr() as *const ::core::ffi::c_char,
                r#true != 0,
                r#true != 0,
            );
        }
        vkd3d_shader_type::VKD3D_SHADER_TYPE_HULL => {
            r#type = hlsl_get_type(
                (*ctx).cur_scope,
                b"HullShader\0".as_ptr() as *const ::core::ffi::c_char,
                r#true != 0,
                r#true != 0,
            );
        }
        vkd3d_shader_type::VKD3D_SHADER_TYPE_DOMAIN => {
            r#type = hlsl_get_type(
                (*ctx).cur_scope,
                b"DomainShader\0".as_ptr() as *const ::core::ffi::c_char,
                r#true != 0,
                r#true != 0,
            );
        }
        vkd3d_shader_type::VKD3D_SHADER_TYPE_COMPUTE => {
            r#type = hlsl_get_type(
                (*ctx).cur_scope,
                b"ComputeShader\0".as_ptr() as *const ::core::ffi::c_char,
                r#true != 0,
                r#true != 0,
            );
        }
        _ => {
            hlsl_error_(
                ctx,
                loc,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_INVALID_PROFILE,
                b"hlsl_new_compile\0".as_ptr() as *const ::core::ffi::c_char,
                b"Invalid profile \"%s\".\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*profile).name) as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
            return ::core::ptr::null_mut::<hlsl_ir_node>();
        }
    }
    compile = new_compile(
        ctx,
        profile,
        decl,
        initializer,
        r#type,
        0 as uint32_t,
        0 as size_t,
        ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
        loc,
    );
    if compile.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    return &raw mut (*crate::required(compile)).node;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_new_compile_with_so(
    mut ctx: *mut hlsl_ctx,
    mut shader: *mut hlsl_ir_compile,
    mut stream: uint32_t,
    mut count: size_t,
    mut output_decls: *mut *const ::core::ffi::c_char,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    let mut r#type: *mut hlsl_type = hlsl_get_type(
        (*ctx).cur_scope,
        b"GeometryShader\0".as_ptr() as *const ::core::ffi::c_char,
        r#true != 0,
        r#true != 0,
    );
    let mut profile: *const hlsl_profile_info = ::core::ptr::null::<hlsl_profile_info>();
    let mut decl: *mut hlsl_ir_function_decl = ::core::ptr::null_mut::<
        hlsl_ir_function_decl,
    >();
    let mut compile: *mut hlsl_ir_compile = ::core::ptr::null_mut::<hlsl_ir_compile>();
    let mut initializers: hlsl_block = hlsl_block {
        instrs: list {
            next: ::core::ptr::null_mut::<list>(),
            prev: ::core::ptr::null_mut::<list>(),
        },
        value: ::core::ptr::null_mut::<hlsl_ir_node>(),
    };
    hlsl_block_init(&raw mut initializers);
    if !shader.is_null() {
        decl = (*shader).decl;
        profile = (*shader).profile as *const hlsl_profile_info;
        if !hlsl_clone_block(
            ctx,
            &raw mut initializers,
            &raw mut (*shader).initializers,
        ) {
            return ::core::ptr::null_mut::<hlsl_ir_node>();
        }
    }
    compile = new_compile(
        ctx,
        profile,
        decl,
        &raw mut initializers,
        r#type,
        stream,
        count,
        output_decls,
        loc,
    );
    if compile.is_null() {
        hlsl_block_cleanup(&raw mut initializers);
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    return &raw mut (*crate::required(compile)).node;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_state_block_add_entry(
    mut state_block: *mut hlsl_state_block,
    mut entry: *mut hlsl_state_block_entry,
) -> bool {
    if !vkd3d_array_reserve(
        &raw mut (*state_block).entries as *mut *mut ::core::ffi::c_void,
        &raw mut (*state_block).capacity,
        (*state_block).count.wrapping_add(1 as size_t),
        ::core::mem::size_of::<*mut hlsl_state_block_entry>(),
    ) {
        return r#false != 0;
    }
    let c2rust_fresh6 = (*state_block).count;
    (*state_block).count = (*state_block).count.wrapping_add(1);
    *(*state_block).entries.offset(c2rust_fresh6 as isize) = entry;
    return r#true != 0;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_new_sampler_state(
    mut ctx: *mut hlsl_ctx,
    mut state_block: *const hlsl_state_block,
    mut loc: *mut vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    let mut sampler_state: *mut hlsl_ir_sampler_state = ::core::ptr::null_mut::<
        hlsl_ir_sampler_state,
    >();
    let mut r#type: *mut hlsl_type = (*ctx)
        .builtin_types
        .sampler[hlsl_sampler_dim::HLSL_SAMPLER_DIM_GENERIC.0 as ::core::ffi::c_int
        as usize];
    sampler_state = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_ir_sampler_state>())
        as *mut hlsl_ir_sampler_state;
    if sampler_state.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    init_node(
        &raw mut (*sampler_state).node,
        hlsl_ir_node_type::HLSL_IR_SAMPLER_STATE,
        r#type,
        loc,
    );
    (*sampler_state).state_block = hlsl_alloc(
        ctx,
        ::core::mem::size_of::<hlsl_state_block>(),
    ) as *mut hlsl_state_block;
    if (*sampler_state).state_block.is_null() {
        vkd3d_free(sampler_state as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    if !state_block.is_null() {
        let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
        while (i as size_t) < (*state_block).count {
            let mut src: *const hlsl_state_block_entry = *(*state_block)
                .entries
                .offset(i as isize);
            let mut entry: *mut hlsl_state_block_entry = ::core::ptr::null_mut::<
                hlsl_state_block_entry,
            >();
            entry = clone_stateblock_entry(
                ctx,
                src,
                (*src).name,
                (*src).lhs_has_index,
                (*src).lhs_index,
                r#false != 0,
                0 as ::core::ffi::c_uint,
            );
            if entry.is_null() {
                hlsl_free_instr(&raw mut (*sampler_state).node);
                return ::core::ptr::null_mut::<hlsl_ir_node>();
            }
            if !hlsl_state_block_add_entry((*sampler_state).state_block, entry) {
                hlsl_free_instr(&raw mut (*sampler_state).node);
                return ::core::ptr::null_mut::<hlsl_ir_node>();
            }
            i = i.wrapping_add(1);
        }
    }
    return &raw mut (*sampler_state).node;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_new_stateblock_constant(
    mut ctx: *mut hlsl_ctx,
    mut name: *const ::core::ffi::c_char,
    mut loc: *mut vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    let mut constant: *mut hlsl_ir_stateblock_constant = ::core::ptr::null_mut::<
        hlsl_ir_stateblock_constant,
    >();
    let mut r#type: *mut hlsl_type = hlsl_get_scalar_type(
        ctx,
        hlsl_base_type::HLSL_TYPE_INT,
    );
    constant = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_ir_stateblock_constant>())
        as *mut hlsl_ir_stateblock_constant;
    if constant.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    init_node(
        &raw mut (*constant).node,
        hlsl_ir_node_type::HLSL_IR_STATEBLOCK_CONSTANT,
        r#type,
        loc,
    );
    (*constant).name = hlsl_alloc(ctx, strlen(name).wrapping_add(1 as size_t))
        as *mut ::core::ffi::c_char;
    if (*constant).name.is_null() {
        vkd3d_free(constant as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    strcpy((*constant).name, name);
    return &raw mut (*constant).node;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_new_interlocked(
    mut ctx: *mut hlsl_ctx,
    mut op: hlsl_interlocked_op,
    mut r#type: *mut hlsl_type,
    mut dst: *const hlsl_deref,
    mut coords: *mut hlsl_ir_node,
    mut cmp_value: *mut hlsl_ir_node,
    mut value: *mut hlsl_ir_node,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    let mut interlocked: *mut hlsl_ir_interlocked = ::core::ptr::null_mut::<
        hlsl_ir_interlocked,
    >();
    interlocked = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_ir_interlocked>())
        as *mut hlsl_ir_interlocked;
    if interlocked.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    init_node(
        &raw mut (*interlocked).node,
        hlsl_ir_node_type::HLSL_IR_INTERLOCKED,
        r#type,
        loc,
    );
    (*interlocked).op = op;
    hlsl_deref_copy(&raw mut (*interlocked).dst, dst, ctx);
    hlsl_src_from_node(&raw mut (*interlocked).coords, coords);
    hlsl_src_from_node(&raw mut (*interlocked).cmp_value, cmp_value);
    hlsl_src_from_node(&raw mut (*interlocked).value, value);
    return &raw mut (*interlocked).node;
}
unsafe extern "C" fn hlsl_new_sync(
    mut ctx: *mut hlsl_ctx,
    mut sync_flags: uint32_t,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    let mut sync: *mut hlsl_ir_sync = ::core::ptr::null_mut::<hlsl_ir_sync>();
    sync = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_ir_sync>()) as *mut hlsl_ir_sync;
    if sync.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    init_node(
        &raw mut (*sync).node,
        hlsl_ir_node_type::HLSL_IR_SYNC,
        ::core::ptr::null_mut::<hlsl_type>(),
        loc,
    );
    (*sync).sync_flags = sync_flags;
    return &raw mut (*sync).node;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_block_add_sync(
    mut ctx: *mut hlsl_ctx,
    mut block: *mut hlsl_block,
    mut sync_flags: uint32_t,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    return append_new_instr(ctx, block, hlsl_new_sync(ctx, sync_flags, loc));
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_index_is_noncontiguous(
    mut index: *mut hlsl_ir_index,
) -> bool {
    let mut r#type: *mut hlsl_type = (*(*index).val.node).data_type;
    return (*r#type).class.0 == hlsl_type_class::HLSL_CLASS_MATRIX.0
        && !hlsl_type_is_row_major(r#type);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_index_is_resource_access(
    mut index: *mut hlsl_ir_index,
) -> bool {
    let mut r#type: *const hlsl_type = (*(*index).val.node).data_type;
    return (*r#type).class.0 == hlsl_type_class::HLSL_CLASS_TEXTURE.0
        || (*r#type).class.0 == hlsl_type_class::HLSL_CLASS_UAV.0;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_index_chain_find_resource_access(
    mut index: *mut hlsl_ir_index,
) -> *mut hlsl_ir_index {
    if hlsl_index_is_resource_access(index) {
        return index;
    }
    if (*(*index).val.node).r#type.0 == hlsl_ir_node_type::HLSL_IR_INDEX.0 {
        return hlsl_index_chain_find_resource_access(hlsl_ir_index((*index).val.node));
    }
    return ::core::ptr::null_mut::<hlsl_ir_index>();
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_index_chain_has_tgsm_access(
    mut index: *mut hlsl_ir_index,
) -> bool {
    if (*(*index).val.node).r#type.0 == hlsl_ir_node_type::HLSL_IR_LOAD.0 {
        let mut load: *mut hlsl_ir_load = hlsl_ir_load((*index).val.node);
        return (*(*load).src.var).storage_modifiers
            & HLSL_STORAGE_GROUPSHARED as uint32_t != 0;
    }
    if (*(*index).val.node).r#type.0 == hlsl_ir_node_type::HLSL_IR_INDEX.0 {
        return hlsl_index_chain_has_tgsm_access(hlsl_ir_index((*index).val.node));
    }
    return r#false != 0;
}
unsafe extern "C" fn hlsl_new_index(
    mut ctx: *mut hlsl_ctx,
    mut val: *mut hlsl_ir_node,
    mut idx: *mut hlsl_ir_node,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    let mut r#type: *mut hlsl_type = (*crate::required(val)).data_type;
    let mut index: *mut hlsl_ir_index = ::core::ptr::null_mut::<hlsl_ir_index>();
    index = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_ir_index>())
        as *mut hlsl_ir_index;
    if index.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    if (*r#type).class.0 == hlsl_type_class::HLSL_CLASS_TEXTURE.0
        || (*r#type).class.0 == hlsl_type_class::HLSL_CLASS_UAV.0
    {
        r#type = (*r#type).e.resource.format;
    } else if (*r#type).class.0 == hlsl_type_class::HLSL_CLASS_MATRIX.0 {
        r#type = hlsl_get_vector_type(
            ctx,
            (*r#type).e.numeric.r#type,
            (*r#type).e.numeric.dimx,
        );
    } else {
        r#type = hlsl_get_element_type_from_path_index(ctx, r#type, idx);
    }
    init_node(&raw mut (*index).node, hlsl_ir_node_type::HLSL_IR_INDEX, r#type, loc);
    hlsl_src_from_node(&raw mut (*index).val, val);
    hlsl_src_from_node(&raw mut (*index).idx, idx);
    return &raw mut (*index).node;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_block_add_index(
    mut ctx: *mut hlsl_ctx,
    mut block: *mut hlsl_block,
    mut val: *mut hlsl_ir_node,
    mut idx: *mut hlsl_ir_node,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    return append_new_instr(ctx, block, hlsl_new_index(ctx, val, idx, loc));
}
unsafe extern "C" fn hlsl_new_jump(
    mut ctx: *mut hlsl_ctx,
    mut r#type: hlsl_ir_jump_type,
    mut condition: *mut hlsl_ir_node,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    let mut jump: *mut hlsl_ir_jump = ::core::ptr::null_mut::<hlsl_ir_jump>();
    jump = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_ir_jump>()) as *mut hlsl_ir_jump;
    if jump.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    init_node(
        &raw mut (*jump).node,
        hlsl_ir_node_type::HLSL_IR_JUMP,
        ::core::ptr::null_mut::<hlsl_type>(),
        loc,
    );
    (*jump).r#type = r#type;
    hlsl_src_from_node(&raw mut (*jump).condition, condition);
    return &raw mut (*jump).node;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_block_add_jump(
    mut ctx: *mut hlsl_ctx,
    mut block: *mut hlsl_block,
    mut r#type: hlsl_ir_jump_type,
    mut condition: *mut hlsl_ir_node,
    mut loc: *const vkd3d_shader_location,
) {
    append_new_instr(ctx, block, hlsl_new_jump(ctx, r#type, condition, loc));
}
unsafe extern "C" fn hlsl_new_loop(
    mut ctx: *mut hlsl_ctx,
    mut iter: *mut hlsl_block,
    mut block: *mut hlsl_block,
    mut unroll_type: hlsl_loop_unroll_type,
    mut unroll_limit: *mut hlsl_ir_node,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_node {
    let mut r#loop: *mut hlsl_ir_loop = ::core::ptr::null_mut::<hlsl_ir_loop>();
    r#loop = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_ir_loop>())
        as *mut hlsl_ir_loop;
    if r#loop.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    init_node(
        &raw mut (*r#loop).node,
        hlsl_ir_node_type::HLSL_IR_LOOP,
        ::core::ptr::null_mut::<hlsl_type>(),
        loc,
    );
    hlsl_block_init(&raw mut (*r#loop).body);
    hlsl_block_add_block(&raw mut (*r#loop).body, block);
    hlsl_block_init(&raw mut (*r#loop).iter);
    if !iter.is_null() {
        hlsl_block_add_block(&raw mut (*r#loop).iter, iter);
    }
    (*r#loop).unroll_type = unroll_type;
    hlsl_src_from_node(&raw mut (*r#loop).unroll_limit, unroll_limit);
    return &raw mut (*r#loop).node;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_block_add_loop(
    mut ctx: *mut hlsl_ctx,
    mut block: *mut hlsl_block,
    mut iter: *mut hlsl_block,
    mut body: *mut hlsl_block,
    mut unroll_type: hlsl_loop_unroll_type,
    mut unroll_limit: *mut hlsl_ir_node,
    mut loc: *const vkd3d_shader_location,
) {
    let mut instr: *mut hlsl_ir_node = hlsl_new_loop(
        ctx,
        iter,
        body,
        unroll_type,
        unroll_limit,
        loc,
    );
    if !instr.is_null() {
        hlsl_block_add_instr(block, instr);
    } else {
        hlsl_block_cleanup(body);
    };
}
unsafe extern "C" fn clone_block(
    mut ctx: *mut hlsl_ctx,
    mut dst_block: *mut hlsl_block,
    mut src_block: *const hlsl_block,
    mut map: *mut clone_instr_map,
) -> bool {
    let mut src: *const hlsl_ir_node = ::core::ptr::null::<hlsl_ir_node>();
    let mut dst: *mut hlsl_ir_node = ::core::ptr::null_mut::<hlsl_ir_node>();
    hlsl_block_init(dst_block);
    src = ((*src_block).instrs.next as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_node;
    while &raw const (*src).entry != &raw const (*src_block).instrs {
        dst = clone_instr(ctx, map, src);
        if dst.is_null() {
            hlsl_block_cleanup(dst_block);
            return r#false != 0;
        }
        hlsl_block_add_instr(dst_block, dst);
        if list_empty(&raw const (*src).uses) == 0 {
            if !hlsl_array_reserve(
                ctx,
                &raw mut (*map).instrs as *mut *mut ::core::ffi::c_void,
                &raw mut (*map).capacity,
                (*map).count.wrapping_add(1 as size_t),
                ::core::mem::size_of::<C2Rust_Unnamed_15>(),
            ) {
                hlsl_block_cleanup(dst_block);
                return r#false != 0;
            }
            (*(*map).instrs.offset((*map).count as isize)).dst = dst;
            (*(*map).instrs.offset((*map).count as isize)).src = src;
            (*map).count = (*map).count.wrapping_add(1);
        }
        src = ((*src).entry.next as *mut ::core::ffi::c_char)
            .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_node;
    }
    return r#true != 0;
}
unsafe extern "C" fn map_instr(
    mut map: *const clone_instr_map,
    mut src: *mut hlsl_ir_node,
) -> *mut hlsl_ir_node {
    let mut i: size_t = 0;
    if src.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    i = 0 as size_t;
    while i < (*map).count {
        if (*(*map).instrs.offset(i as isize)).src == src {
            return (*(*map).instrs.offset(i as isize)).dst;
        }
        i = i.wrapping_add(1);
    }
    return src;
}
unsafe extern "C" fn clone_deref(
    mut ctx: *mut hlsl_ctx,
    mut map: *mut clone_instr_map,
    mut dst: *mut hlsl_deref,
    mut src: *const hlsl_deref,
) -> bool {
    let mut i: ::core::ffi::c_uint = 0;
    if hlsl_deref_is_lowered(src) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"clone_deref\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"!hlsl_deref_is_lowered(src)\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if !hlsl_deref_init(dst, (*src).var, (*src).path_len, ctx) {
        return r#false != 0;
    }
    i = 0 as ::core::ffi::c_uint;
    while i < (*src).path_len {
        hlsl_src_from_node(
            (*dst).path.offset(i as isize),
            map_instr(map, (*(*src).path.offset(i as isize)).node),
        );
        i = i.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn clone_src(
    mut map: *mut clone_instr_map,
    mut dst: *mut hlsl_src,
    mut src: *const hlsl_src,
) {
    hlsl_src_from_node(dst, map_instr(map, (*src).node));
}
unsafe extern "C" fn clone_call(
    mut ctx: *mut hlsl_ctx,
    mut src: *mut hlsl_ir_call,
) -> *mut hlsl_ir_node {
    return hlsl_new_call(ctx, (*src).decl, &raw mut (*src).node.loc);
}
unsafe extern "C" fn clone_constant(
    mut ctx: *mut hlsl_ctx,
    mut src: *mut hlsl_ir_constant,
) -> *mut hlsl_ir_node {
    return hlsl_new_constant(
        ctx,
        (*src).node.data_type,
        &raw mut (*src).value,
        &raw mut (*src).node.loc,
    );
}
unsafe extern "C" fn clone_expr(
    mut ctx: *mut hlsl_ctx,
    mut map: *mut clone_instr_map,
    mut src: *mut hlsl_ir_expr,
) -> *mut hlsl_ir_node {
    let mut operands: [*mut hlsl_ir_node; 3] = [::core::ptr::null_mut::<
        hlsl_ir_node,
    >(); 3];
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while (i as usize)
        < ::core::mem::size_of::<[*mut hlsl_ir_node; 3]>()
            .wrapping_div(::core::mem::size_of::<*mut hlsl_ir_node>())
    {
        operands[i as usize] = map_instr(map, (*src).operands[i as usize].node);
        i = i.wrapping_add(1);
    }
    return hlsl_new_expr(
        ctx,
        (*src).op,
        &raw mut operands as *mut *mut hlsl_ir_node,
        (*src).node.data_type,
        &raw mut (*src).node.loc,
    );
}
unsafe extern "C" fn clone_if(
    mut ctx: *mut hlsl_ctx,
    mut map: *mut clone_instr_map,
    mut src: *mut hlsl_ir_if,
) -> *mut hlsl_ir_node {
    let mut then_block: hlsl_block = hlsl_block {
        instrs: list {
            next: ::core::ptr::null_mut::<list>(),
            prev: ::core::ptr::null_mut::<list>(),
        },
        value: ::core::ptr::null_mut::<hlsl_ir_node>(),
    };
    let mut else_block: hlsl_block = hlsl_block {
        instrs: list {
            next: ::core::ptr::null_mut::<list>(),
            prev: ::core::ptr::null_mut::<list>(),
        },
        value: ::core::ptr::null_mut::<hlsl_ir_node>(),
    };
    let mut dst: *mut hlsl_ir_node = ::core::ptr::null_mut::<hlsl_ir_node>();
    if !clone_block(ctx, &raw mut then_block, &raw mut (*src).then_block, map) {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    if !clone_block(ctx, &raw mut else_block, &raw mut (*src).else_block, map) {
        hlsl_block_cleanup(&raw mut then_block);
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    dst = hlsl_new_if(
        ctx,
        map_instr(map, (*src).condition.node),
        &raw mut then_block,
        &raw mut else_block,
        (*src).flatten_type,
        (*src).is_loop_conditional,
        &raw mut (*src).node.loc,
    );
    if dst.is_null() {
        hlsl_block_cleanup(&raw mut then_block);
        hlsl_block_cleanup(&raw mut else_block);
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    return dst;
}
unsafe extern "C" fn clone_jump(
    mut ctx: *mut hlsl_ctx,
    mut map: *mut clone_instr_map,
    mut src: *mut hlsl_ir_jump,
) -> *mut hlsl_ir_node {
    return hlsl_new_jump(
        ctx,
        (*src).r#type,
        map_instr(map, (*src).condition.node),
        &raw mut (*src).node.loc,
    );
}
unsafe extern "C" fn clone_load(
    mut ctx: *mut hlsl_ctx,
    mut map: *mut clone_instr_map,
    mut src: *mut hlsl_ir_load,
) -> *mut hlsl_ir_node {
    let mut dst: *mut hlsl_ir_load = ::core::ptr::null_mut::<hlsl_ir_load>();
    dst = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_ir_load>()) as *mut hlsl_ir_load;
    if dst.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    init_node(
        &raw mut (*dst).node,
        hlsl_ir_node_type::HLSL_IR_LOAD,
        (*src).node.data_type,
        &raw mut (*src).node.loc,
    );
    if !clone_deref(ctx, map, &raw mut (*dst).src, &raw mut (*src).src) {
        vkd3d_free(dst as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    return &raw mut (*dst).node;
}
unsafe extern "C" fn clone_loop(
    mut ctx: *mut hlsl_ctx,
    mut map: *mut clone_instr_map,
    mut src: *mut hlsl_ir_loop,
) -> *mut hlsl_ir_node {
    let mut dst: *mut hlsl_ir_node = ::core::ptr::null_mut::<hlsl_ir_node>();
    let mut unroll_limit: *mut hlsl_ir_node = ::core::ptr::null_mut::<hlsl_ir_node>();
    let mut iter: hlsl_block = hlsl_block {
        instrs: list {
            next: ::core::ptr::null_mut::<list>(),
            prev: ::core::ptr::null_mut::<list>(),
        },
        value: ::core::ptr::null_mut::<hlsl_ir_node>(),
    };
    let mut body: hlsl_block = hlsl_block {
        instrs: list {
            next: ::core::ptr::null_mut::<list>(),
            prev: ::core::ptr::null_mut::<list>(),
        },
        value: ::core::ptr::null_mut::<hlsl_ir_node>(),
    };
    if !clone_block(ctx, &raw mut iter, &raw mut (*src).iter, map) {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    if !clone_block(ctx, &raw mut body, &raw mut (*src).body, map) {
        hlsl_block_cleanup(&raw mut iter);
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    unroll_limit = map_instr(map, (*src).unroll_limit.node);
    dst = hlsl_new_loop(
        ctx,
        &raw mut iter,
        &raw mut body,
        (*src).unroll_type,
        unroll_limit,
        &raw mut (*src).node.loc,
    );
    if dst.is_null() {
        hlsl_block_cleanup(&raw mut iter);
        hlsl_block_cleanup(&raw mut body);
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    (*hlsl_ir_loop(dst)).limiter = (*src).limiter;
    (*hlsl_ir_loop(dst)).limiter_component = (*src).limiter_component;
    return dst;
}
unsafe extern "C" fn clone_resource_load(
    mut ctx: *mut hlsl_ctx,
    mut map: *mut clone_instr_map,
    mut src: *mut hlsl_ir_resource_load,
) -> *mut hlsl_ir_node {
    let mut dst: *mut hlsl_ir_resource_load = ::core::ptr::null_mut::<
        hlsl_ir_resource_load,
    >();
    dst = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_ir_resource_load>())
        as *mut hlsl_ir_resource_load;
    if dst.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    init_node(
        &raw mut (*dst).node,
        hlsl_ir_node_type::HLSL_IR_RESOURCE_LOAD,
        (*src).node.data_type,
        &raw mut (*src).node.loc,
    );
    (*dst).load_type = (*src).load_type;
    if !clone_deref(ctx, map, &raw mut (*dst).resource, &raw mut (*src).resource) {
        vkd3d_free(dst as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    if !clone_deref(ctx, map, &raw mut (*dst).sampler, &raw mut (*src).sampler) {
        hlsl_deref_cleanup(&raw mut (*dst).resource);
        vkd3d_free(dst as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    clone_src(map, &raw mut (*dst).byte_offset, &raw mut (*src).byte_offset);
    clone_src(map, &raw mut (*dst).coords, &raw mut (*src).coords);
    clone_src(map, &raw mut (*dst).lod, &raw mut (*src).lod);
    clone_src(map, &raw mut (*dst).ddx, &raw mut (*src).ddx);
    clone_src(map, &raw mut (*dst).ddy, &raw mut (*src).ddy);
    clone_src(map, &raw mut (*dst).sample_index, &raw mut (*src).sample_index);
    clone_src(map, &raw mut (*dst).cmp, &raw mut (*src).cmp);
    clone_src(map, &raw mut (*dst).texel_offset, &raw mut (*src).texel_offset);
    (*dst).sampling_dim = (*src).sampling_dim;
    return &raw mut (*dst).node;
}
unsafe extern "C" fn clone_resource_store(
    mut ctx: *mut hlsl_ctx,
    mut map: *mut clone_instr_map,
    mut src: *mut hlsl_ir_resource_store,
) -> *mut hlsl_ir_node {
    let mut dst: *mut hlsl_ir_resource_store = ::core::ptr::null_mut::<
        hlsl_ir_resource_store,
    >();
    dst = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_ir_resource_store>())
        as *mut hlsl_ir_resource_store;
    if dst.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    init_node(
        &raw mut (*dst).node,
        hlsl_ir_node_type::HLSL_IR_RESOURCE_STORE,
        ::core::ptr::null_mut::<hlsl_type>(),
        &raw mut (*src).node.loc,
    );
    (*dst).store_type = (*src).store_type;
    (*dst).writemask = (*src).writemask;
    if !clone_deref(ctx, map, &raw mut (*dst).resource, &raw mut (*src).resource) {
        vkd3d_free(dst as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    clone_src(map, &raw mut (*dst).coords, &raw mut (*src).coords);
    clone_src(map, &raw mut (*dst).value, &raw mut (*src).value);
    clone_src(map, &raw mut (*dst).byte_offset, &raw mut (*src).byte_offset);
    return &raw mut (*dst).node;
}
unsafe extern "C" fn clone_string_constant(
    mut ctx: *mut hlsl_ctx,
    mut src: *mut hlsl_ir_string_constant,
) -> *mut hlsl_ir_node {
    return hlsl_new_string_constant(ctx, (*src).string, &raw mut (*src).node.loc);
}
unsafe extern "C" fn clone_store(
    mut ctx: *mut hlsl_ctx,
    mut map: *mut clone_instr_map,
    mut src: *mut hlsl_ir_store,
) -> *mut hlsl_ir_node {
    let mut dst: *mut hlsl_ir_store = ::core::ptr::null_mut::<hlsl_ir_store>();
    dst = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_ir_store>()) as *mut hlsl_ir_store;
    if dst.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    init_node(
        &raw mut (*dst).node,
        hlsl_ir_node_type::HLSL_IR_STORE,
        ::core::ptr::null_mut::<hlsl_type>(),
        &raw mut (*src).node.loc,
    );
    if !clone_deref(ctx, map, &raw mut (*dst).lhs, &raw mut (*src).lhs) {
        vkd3d_free(dst as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    clone_src(map, &raw mut (*dst).rhs, &raw mut (*src).rhs);
    (*dst).writemask = (*src).writemask;
    return &raw mut (*dst).node;
}
unsafe extern "C" fn clone_swizzle(
    mut ctx: *mut hlsl_ctx,
    mut map: *mut clone_instr_map,
    mut src: *mut hlsl_ir_swizzle,
) -> *mut hlsl_ir_node {
    if (*(*(*src).val.node).data_type).class.0 == hlsl_type_class::HLSL_CLASS_MATRIX.0 {
        return hlsl_new_matrix_swizzle(
            ctx,
            (*src).u.matrix,
            (*(*src).node.data_type).e.numeric.dimx,
            map_instr(map, (*src).val.node),
            &raw mut (*src).node.loc,
        )
    } else {
        return hlsl_new_swizzle(
            ctx,
            (*src).u.vector,
            (*(*src).node.data_type).e.numeric.dimx,
            map_instr(map, (*src).val.node),
            &raw mut (*src).node.loc,
        )
    };
}
unsafe extern "C" fn clone_index(
    mut ctx: *mut hlsl_ctx,
    mut map: *mut clone_instr_map,
    mut src: *mut hlsl_ir_index,
) -> *mut hlsl_ir_node {
    let mut dst: *mut hlsl_ir_node = ::core::ptr::null_mut::<hlsl_ir_node>();
    dst = hlsl_new_index(
        ctx,
        map_instr(map, (*src).val.node),
        map_instr(map, (*src).idx.node),
        &raw mut (*src).node.loc,
    );
    if dst.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    return dst;
}
unsafe extern "C" fn clone_interlocked(
    mut ctx: *mut hlsl_ctx,
    mut map: *mut clone_instr_map,
    mut src: *mut hlsl_ir_interlocked,
) -> *mut hlsl_ir_node {
    let mut dst: *mut hlsl_ir_interlocked = ::core::ptr::null_mut::<
        hlsl_ir_interlocked,
    >();
    dst = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_ir_interlocked>())
        as *mut hlsl_ir_interlocked;
    if dst.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    init_node(
        &raw mut (*dst).node,
        hlsl_ir_node_type::HLSL_IR_INTERLOCKED,
        (*src).node.data_type,
        &raw mut (*src).node.loc,
    );
    (*dst).op = (*src).op;
    if !clone_deref(ctx, map, &raw mut (*dst).dst, &raw mut (*src).dst) {
        vkd3d_free(dst as *mut ::core::ffi::c_void);
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    clone_src(map, &raw mut (*dst).coords, &raw mut (*src).coords);
    clone_src(map, &raw mut (*dst).cmp_value, &raw mut (*src).cmp_value);
    clone_src(map, &raw mut (*dst).value, &raw mut (*src).value);
    return &raw mut (*dst).node;
}
unsafe extern "C" fn clone_sync(
    mut ctx: *mut hlsl_ctx,
    mut src: *mut hlsl_ir_sync,
) -> *mut hlsl_ir_node {
    let mut dst: *mut hlsl_ir_sync = ::core::ptr::null_mut::<hlsl_ir_sync>();
    dst = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_ir_sync>()) as *mut hlsl_ir_sync;
    if dst.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    init_node(
        &raw mut (*dst).node,
        hlsl_ir_node_type::HLSL_IR_SYNC,
        ::core::ptr::null_mut::<hlsl_type>(),
        &raw mut (*src).node.loc,
    );
    (*dst).sync_flags = (*src).sync_flags;
    return &raw mut (*dst).node;
}
unsafe extern "C" fn clone_compile(
    mut ctx: *mut hlsl_ctx,
    mut map: *mut clone_instr_map,
    mut compile: *mut hlsl_ir_compile,
) -> *mut hlsl_ir_node {
    let mut initializers: hlsl_block = hlsl_block {
        instrs: list {
            next: ::core::ptr::null_mut::<list>(),
            prev: ::core::ptr::null_mut::<list>(),
        },
        value: ::core::ptr::null_mut::<hlsl_ir_node>(),
    };
    hlsl_clone_block(ctx, &raw mut initializers, &raw mut (*crate::required(compile)).initializers);
    compile = new_compile(
        ctx,
        (*crate::required(compile)).profile,
        (*crate::required(compile)).decl,
        &raw mut initializers,
        (*crate::required(compile)).node.data_type,
        (*crate::required(compile)).output.stream,
        (*crate::required(compile)).output.count as size_t,
        &raw mut (*crate::required(compile)).output.decls as *mut *const ::core::ffi::c_char,
        &raw mut (*crate::required(compile)).node.loc,
    );
    hlsl_block_cleanup(&raw mut initializers);
    return if !compile.is_null() {
        &raw mut (*crate::required(compile)).node
    } else {
        ::core::ptr::null_mut::<hlsl_ir_node>()
    };
}
unsafe extern "C" fn clone_sampler_state(
    mut ctx: *mut hlsl_ctx,
    mut map: *mut clone_instr_map,
    mut sampler_state: *mut hlsl_ir_sampler_state,
) -> *mut hlsl_ir_node {
    return hlsl_new_sampler_state(
        ctx,
        (*sampler_state).state_block,
        &raw mut (*sampler_state).node.loc,
    );
}
unsafe extern "C" fn clone_stateblock_constant(
    mut ctx: *mut hlsl_ctx,
    mut map: *mut clone_instr_map,
    mut constant: *mut hlsl_ir_stateblock_constant,
) -> *mut hlsl_ir_node {
    return hlsl_new_stateblock_constant(
        ctx,
        (*constant).name,
        &raw mut (*constant).node.loc,
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn clone_stateblock_entry(
    mut ctx: *mut hlsl_ctx,
    mut src: *const hlsl_state_block_entry,
    mut name: *const ::core::ffi::c_char,
    mut lhs_has_index: bool,
    mut lhs_index: ::core::ffi::c_uint,
    mut single_arg: bool,
    mut arg_index: ::core::ffi::c_uint,
) -> *mut hlsl_state_block_entry {
    let mut entry: *mut hlsl_state_block_entry = ::core::ptr::null_mut::<
        hlsl_state_block_entry,
    >();
    let mut map: clone_instr_map = clone_instr_map {
        instrs: ::core::ptr::null_mut::<C2Rust_Unnamed_15>(),
        count: 0,
        capacity: 0,
    };
    entry = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_state_block_entry>())
        as *mut hlsl_state_block_entry;
    if entry.is_null() {
        return ::core::ptr::null_mut::<hlsl_state_block_entry>();
    }
    (*entry).name = hlsl_strdup(ctx, name);
    (*entry).lhs_has_index = lhs_has_index;
    (*entry).lhs_index = lhs_index;
    (*entry).instrs = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_block>())
        as *mut hlsl_block;
    if (*entry).instrs.is_null() {
        hlsl_free_state_block_entry(entry);
        return ::core::ptr::null_mut::<hlsl_state_block_entry>();
    }
    if single_arg {
        (*entry).args_count = 1 as ::core::ffi::c_uint;
    } else {
        (*entry).args_count = (*src).args_count;
    }
    (*entry).args = hlsl_alloc(
        ctx,
        ::core::mem::size_of::<hlsl_src>().wrapping_mul((*entry).args_count as size_t),
    ) as *mut hlsl_src;
    if (*entry).args.is_null() {
        hlsl_free_state_block_entry(entry);
        return ::core::ptr::null_mut::<hlsl_state_block_entry>();
    }
    hlsl_block_init((*entry).instrs);
    if !clone_block(ctx, (*entry).instrs, (*src).instrs, &raw mut map) {
        hlsl_free_state_block_entry(entry);
        return ::core::ptr::null_mut::<hlsl_state_block_entry>();
    }
    if single_arg {
        clone_src(&raw mut map, (*entry).args, (*src).args.offset(arg_index as isize));
    } else {
        let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
        while i < (*src).args_count {
            clone_src(
                &raw mut map,
                (*entry).args.offset(i as isize),
                (*src).args.offset(i as isize),
            );
            i = i.wrapping_add(1);
        }
    }
    vkd3d_free(map.instrs as *mut ::core::ffi::c_void);
    return entry;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_free_ir_switch_case(mut c: *mut hlsl_ir_switch_case) {
    hlsl_block_cleanup(&raw mut (*c).body);
    list_remove(&raw mut (*c).entry);
    vkd3d_free(c as *mut ::core::ffi::c_void);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_cleanup_ir_switch_cases(mut cases: *mut list) {
    let mut c: *mut hlsl_ir_switch_case = ::core::ptr::null_mut::<hlsl_ir_switch_case>();
    let mut next: *mut hlsl_ir_switch_case = ::core::ptr::null_mut::<
        hlsl_ir_switch_case,
    >();
    c = ((*cases).next as *mut ::core::ffi::c_char)
        .offset(-(32 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_switch_case;
    next = ((*c).entry.next as *mut ::core::ffi::c_char)
        .offset(-(32 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_switch_case;
    while &raw mut (*c).entry != cases {
        hlsl_free_ir_switch_case(c);
        c = next;
        next = ((*c).entry.next as *mut ::core::ffi::c_char)
            .offset(-(32 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_switch_case;
    }
}
unsafe extern "C" fn clone_switch(
    mut ctx: *mut hlsl_ctx,
    mut map: *mut clone_instr_map,
    mut s: *mut hlsl_ir_switch,
) -> *mut hlsl_ir_node {
    let mut c: *mut hlsl_ir_switch_case = ::core::ptr::null_mut::<hlsl_ir_switch_case>();
    let mut d: *mut hlsl_ir_switch_case = ::core::ptr::null_mut::<hlsl_ir_switch_case>();
    let mut ret: *mut hlsl_ir_node = ::core::ptr::null_mut::<hlsl_ir_node>();
    let mut body: hlsl_block = hlsl_block {
        instrs: list {
            next: ::core::ptr::null_mut::<list>(),
            prev: ::core::ptr::null_mut::<list>(),
        },
        value: ::core::ptr::null_mut::<hlsl_ir_node>(),
    };
    let mut cases: list = list {
        next: ::core::ptr::null_mut::<list>(),
        prev: ::core::ptr::null_mut::<list>(),
    };
    list_init(&raw mut cases);
    c = ((*s).cases.next as *mut ::core::ffi::c_char)
        .offset(-(32 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_switch_case;
    while &raw mut (*c).entry != &raw mut (*s).cases {
        if !clone_block(ctx, &raw mut body, &raw mut (*c).body, map) {
            hlsl_cleanup_ir_switch_cases(&raw mut cases);
            return ::core::ptr::null_mut::<hlsl_ir_node>();
        }
        d = hlsl_new_switch_case(
            ctx,
            (*c).value,
            (*c).is_default,
            &raw mut body,
            &raw mut (*c).loc,
        );
        hlsl_block_cleanup(&raw mut body);
        if d.is_null() {
            hlsl_cleanup_ir_switch_cases(&raw mut cases);
            return ::core::ptr::null_mut::<hlsl_ir_node>();
        }
        list_add_tail(&raw mut cases, &raw mut (*crate::required(d)).entry);
        c = ((*c).entry.next as *mut ::core::ffi::c_char)
            .offset(-(32 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_switch_case;
    }
    ret = hlsl_new_switch(
        ctx,
        map_instr(map, (*s).selector.node),
        &raw mut cases,
        &raw mut (*s).node.loc,
    );
    hlsl_cleanup_ir_switch_cases(&raw mut cases);
    return ret;
}
unsafe extern "C" fn clone_instr(
    mut ctx: *mut hlsl_ctx,
    mut map: *mut clone_instr_map,
    mut instr: *const hlsl_ir_node,
) -> *mut hlsl_ir_node {
    match (*instr).r#type {
        hlsl_ir_node_type::HLSL_IR_CALL => return clone_call(ctx, hlsl_ir_call(instr)),
        hlsl_ir_node_type::HLSL_IR_CONSTANT => {
            return clone_constant(ctx, hlsl_ir_constant(instr));
        }
        hlsl_ir_node_type::HLSL_IR_EXPR => {
            return clone_expr(ctx, map, hlsl_ir_expr(instr));
        }
        hlsl_ir_node_type::HLSL_IR_IF => return clone_if(ctx, map, hlsl_ir_if(instr)),
        hlsl_ir_node_type::HLSL_IR_INDEX => {
            return clone_index(ctx, map, hlsl_ir_index(instr));
        }
        hlsl_ir_node_type::HLSL_IR_JUMP => {
            return clone_jump(ctx, map, hlsl_ir_jump(instr));
        }
        hlsl_ir_node_type::HLSL_IR_LOAD => {
            return clone_load(ctx, map, hlsl_ir_load(instr));
        }
        hlsl_ir_node_type::HLSL_IR_LOOP => {
            return clone_loop(ctx, map, hlsl_ir_loop(instr));
        }
        hlsl_ir_node_type::HLSL_IR_RESOURCE_LOAD => {
            return clone_resource_load(ctx, map, hlsl_ir_resource_load(instr));
        }
        hlsl_ir_node_type::HLSL_IR_RESOURCE_STORE => {
            return clone_resource_store(ctx, map, hlsl_ir_resource_store(instr));
        }
        hlsl_ir_node_type::HLSL_IR_STRING_CONSTANT => {
            return clone_string_constant(ctx, hlsl_ir_string_constant(instr));
        }
        hlsl_ir_node_type::HLSL_IR_STORE => {
            return clone_store(ctx, map, hlsl_ir_store(instr));
        }
        hlsl_ir_node_type::HLSL_IR_SWITCH => {
            return clone_switch(ctx, map, hlsl_ir_switch(instr));
        }
        hlsl_ir_node_type::HLSL_IR_SWIZZLE => {
            return clone_swizzle(ctx, map, hlsl_ir_swizzle(instr));
        }
        hlsl_ir_node_type::HLSL_IR_INTERLOCKED => {
            return clone_interlocked(ctx, map, hlsl_ir_interlocked(instr));
        }
        hlsl_ir_node_type::HLSL_IR_SYNC => return clone_sync(ctx, hlsl_ir_sync(instr)),
        hlsl_ir_node_type::HLSL_IR_COMPILE => {
            return clone_compile(ctx, map, hlsl_ir_compile(instr));
        }
        hlsl_ir_node_type::HLSL_IR_SAMPLER_STATE => {
            return clone_sampler_state(ctx, map, hlsl_ir_sampler_state(instr));
        }
        hlsl_ir_node_type::HLSL_IR_STATEBLOCK_CONSTANT => {
            return clone_stateblock_constant(
                ctx,
                map,
                hlsl_ir_stateblock_constant(instr),
            );
        }
        _ => {}
    }
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"clone_instr\0".as_ptr() as *const ::core::ffi::c_char,
        b"%s:%u: Unreachable code reached.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (b"/source/libs/vkd3d-shader/hlsl.c\0".as_ptr()
                    as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: (3177 as ::core::ffi::c_int) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    unreachable!();
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_clone_block(
    mut ctx: *mut hlsl_ctx,
    mut dst_block: *mut hlsl_block,
    mut src_block: *const hlsl_block,
) -> bool {
    let mut map: clone_instr_map = clone_instr_map {
        instrs: ::core::ptr::null_mut::<C2Rust_Unnamed_15>(),
        count: 0,
        capacity: 0,
    };
    let mut ret: bool = false;
    ret = clone_block(ctx, dst_block, src_block, &raw mut map);
    vkd3d_free(map.instrs as *mut ::core::ffi::c_void);
    return ret;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_clone_instr(
    mut ctx: *mut hlsl_ctx,
    mut instr: *const hlsl_ir_node,
) -> *mut hlsl_ir_node {
    let mut map: clone_instr_map = clone_instr_map {
        instrs: ::core::ptr::null_mut::<C2Rust_Unnamed_15>(),
        count: 0,
        capacity: 0,
    };
    let mut ret: *mut hlsl_ir_node = ::core::ptr::null_mut::<hlsl_ir_node>();
    ret = clone_instr(ctx, &raw mut map, instr);
    vkd3d_free(map.instrs as *mut ::core::ffi::c_void);
    return ret;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_new_func_decl(
    mut ctx: *mut hlsl_ctx,
    mut storage_modifiers: uint32_t,
    mut return_type: *mut hlsl_type,
    mut parameters: *const hlsl_func_parameters,
    mut semantic: *const hlsl_semantic,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_ir_function_decl {
    let mut decl: *mut hlsl_ir_function_decl = ::core::ptr::null_mut::<
        hlsl_ir_function_decl,
    >();
    let mut constant: *mut hlsl_ir_node = ::core::ptr::null_mut::<hlsl_ir_node>();
    decl = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_ir_function_decl>())
        as *mut hlsl_ir_function_decl;
    if decl.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_function_decl>();
    }
    hlsl_block_init(&raw mut (*decl).body);
    (*decl).storage_modifiers = storage_modifiers;
    (*decl).return_type = return_type;
    (*decl).parameters = *parameters;
    (*decl).loc = *loc;
    if !hlsl_types_are_equal(return_type, (*ctx).builtin_types.Void) {
        (*decl).return_var = hlsl_new_synthetic_var(
            ctx,
            b"retval\0".as_ptr() as *const ::core::ffi::c_char,
            return_type,
            loc,
        );
        if (*decl).return_var.is_null() {
            vkd3d_free(decl as *mut ::core::ffi::c_void);
            return ::core::ptr::null_mut::<hlsl_ir_function_decl>();
        }
        (*(*decl).return_var).semantic = *semantic;
    }
    (*decl).early_return_var = hlsl_new_synthetic_var(
        ctx,
        b"early_return\0".as_ptr() as *const ::core::ffi::c_char,
        hlsl_get_scalar_type(ctx, hlsl_base_type::HLSL_TYPE_BOOL),
        loc,
    );
    if (*decl).early_return_var.is_null() {
        return decl;
    }
    constant = hlsl_new_bool_constant(ctx, r#false != 0, loc);
    if constant.is_null() {
        return decl;
    }
    hlsl_block_add_instr(&raw mut (*decl).body, constant);
    hlsl_block_add_simple_store(
        ctx,
        &raw mut (*decl).body,
        (*decl).early_return_var,
        constant,
    );
    return decl;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_new_buffer(
    mut ctx: *mut hlsl_ctx,
    mut r#type: hlsl_buffer_type,
    mut name: *const ::core::ffi::c_char,
    mut modifiers: uint32_t,
    mut reservation: *const hlsl_reg_reservation,
    mut annotations: *mut hlsl_scope,
    mut loc: *const vkd3d_shader_location,
) -> *mut hlsl_buffer {
    let mut buffer: *mut hlsl_buffer = ::core::ptr::null_mut::<hlsl_buffer>();
    buffer = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_buffer>()) as *mut hlsl_buffer;
    if buffer.is_null() {
        return ::core::ptr::null_mut::<hlsl_buffer>();
    }
    (*buffer).r#type = r#type;
    (*buffer).name = name;
    (*buffer).modifiers = modifiers;
    if !reservation.is_null() {
        (*buffer).reservation = *crate::required(reservation);
    }
    (*buffer).annotations = annotations;
    (*buffer).loc = *loc;
    list_add_tail(&raw mut (*ctx).buffers, &raw mut (*buffer).entry);
    return buffer;
}
unsafe extern "C" fn compare_hlsl_types_rb(
    mut key: *const ::core::ffi::c_void,
    mut entry: *const rb_entry,
) -> ::core::ffi::c_int {
    let mut r#type: *const hlsl_type = (entry as *mut ::core::ffi::c_char)
        .offset(-(16 as ::core::ffi::c_ulong as isize)) as *const hlsl_type;
    let mut name: *const ::core::ffi::c_char = key as *const ::core::ffi::c_char;
    if name == (*r#type).name {
        return 0 as ::core::ffi::c_int;
    }
    if name.is_null() || (*r#type).name.is_null() {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"compare_hlsl_types_rb\0".as_ptr() as *const ::core::ffi::c_char,
            b"hlsl_type without a name in a scope?\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        return -1 as ::core::ffi::c_int;
    }
    return strcmp(name, (*r#type).name);
}
unsafe extern "C" fn hlsl_new_scope(
    mut ctx: *mut hlsl_ctx,
    mut upper: *mut hlsl_scope,
) -> *mut hlsl_scope {
    let mut scope: *mut hlsl_scope = ::core::ptr::null_mut::<hlsl_scope>();
    scope = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_scope>()) as *mut hlsl_scope;
    if scope.is_null() {
        return ::core::ptr::null_mut::<hlsl_scope>();
    }
    list_init(&raw mut (*scope).vars);
    rb_init(
        &raw mut (*scope).types,
        Some(
            compare_hlsl_types_rb
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const rb_entry,
                ) -> ::core::ffi::c_int,
        ),
    );
    (*scope).upper = upper;
    list_add_tail(&raw mut (*ctx).scopes, &raw mut (*scope).entry);
    return scope;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_push_scope(mut ctx: *mut hlsl_ctx) {
    let mut new_scope: *mut hlsl_scope = ::core::ptr::null_mut::<hlsl_scope>();
    new_scope = hlsl_new_scope(ctx, (*ctx).cur_scope);
    if new_scope.is_null() {
        return;
    }
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"hlsl_push_scope\0".as_ptr() as *const ::core::ffi::c_char,
        b"Pushing a new scope.\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    (*ctx).cur_scope = new_scope;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_pop_scope(mut ctx: *mut hlsl_ctx) {
    let mut prev_scope: *mut hlsl_scope = (*(*ctx).cur_scope).upper;
    if prev_scope.is_null() {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_pop_scope\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"prev_scope\0".as_ptr() as *const ::core::ffi::c_char)
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel_0,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class_0,
        b"hlsl_pop_scope\0".as_ptr() as *const ::core::ffi::c_char,
        b"Popping current scope.\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    (*ctx).cur_scope = prev_scope;
}
unsafe extern "C" fn func_decl_matches(
    mut decl: *const hlsl_ir_function_decl,
    mut parameters: *const hlsl_func_parameters,
) -> bool {
    let mut i: size_t = 0;
    if (*parameters).count != (*decl).parameters.count {
        return r#false != 0;
    }
    i = 0 as size_t;
    while i < (*parameters).count {
        if !hlsl_types_are_equal(
            (**(*parameters).vars.offset(i as isize)).data_type,
            (**(*decl).parameters.vars.offset(i as isize)).data_type,
        ) {
            return r#false != 0;
        }
        i = i.wrapping_add(1);
    }
    return r#true != 0;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_get_func_decl(
    mut ctx: *mut hlsl_ctx,
    mut name: *const ::core::ffi::c_char,
    mut parameters: *const hlsl_func_parameters,
) -> *mut hlsl_ir_function_decl {
    let mut decl: *mut hlsl_ir_function_decl = ::core::ptr::null_mut::<
        hlsl_ir_function_decl,
    >();
    let mut func: *mut hlsl_ir_function = ::core::ptr::null_mut::<hlsl_ir_function>();
    func = hlsl_get_function(ctx, name);
    if func.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_function_decl>();
    }
    decl = ((*crate::required(func)).overloads.next as *mut ::core::ffi::c_char)
        .offset(-(32 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_function_decl;
    while &raw mut (*decl).entry != &raw mut (*crate::required(func)).overloads {
        if func_decl_matches(decl, parameters) {
            return decl;
        }
        decl = ((*decl).entry.next as *mut ::core::ffi::c_char)
            .offset(-(32 as ::core::ffi::c_ulong as isize))
            as *mut hlsl_ir_function_decl;
    }
    return ::core::ptr::null_mut::<hlsl_ir_function_decl>();
}
unsafe extern "C" fn hlsl_dump_type(
    mut buffer: *mut vkd3d_string_buffer,
    mut r#type: *const hlsl_type,
) {
    static mut base_types: [*const ::core::ffi::c_char; 7] = [
        b"float\0".as_ptr() as *const ::core::ffi::c_char,
        b"half\0".as_ptr() as *const ::core::ffi::c_char,
        b"double\0".as_ptr() as *const ::core::ffi::c_char,
        b"int\0".as_ptr() as *const ::core::ffi::c_char,
        b"uint\0".as_ptr() as *const ::core::ffi::c_char,
        b"min16uint\0".as_ptr() as *const ::core::ffi::c_char,
        b"bool\0".as_ptr() as *const ::core::ffi::c_char,
    ];
    static mut dimensions: [*const ::core::ffi::c_char; 11] = [
        ::core::ptr::null::<::core::ffi::c_char>(),
        ::core::ptr::null::<::core::ffi::c_char>(),
        b"1D\0".as_ptr() as *const ::core::ffi::c_char,
        b"2D\0".as_ptr() as *const ::core::ffi::c_char,
        b"3D\0".as_ptr() as *const ::core::ffi::c_char,
        b"Cube\0".as_ptr() as *const ::core::ffi::c_char,
        b"1DArray\0".as_ptr() as *const ::core::ffi::c_char,
        b"2DArray\0".as_ptr() as *const ::core::ffi::c_char,
        b"2DMS\0".as_ptr() as *const ::core::ffi::c_char,
        b"2DMSArray\0".as_ptr() as *const ::core::ffi::c_char,
        b"CubeArray\0".as_ptr() as *const ::core::ffi::c_char,
    ];
    if !(*r#type).name.is_null() {
        vkd3d_string_buffer_printf(
            buffer,
            b"%s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*r#type).name) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        return;
    }
    match (*r#type).class {
        hlsl_type_class::HLSL_CLASS_SCALAR => {
            if !(((*r#type).e.numeric.r#type.0 as usize)
                < ::core::mem::size_of::<[*const ::core::ffi::c_char; 7]>()
                    .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>()))
            {
                let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
                let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class,
                    b"hlsl_dump_type\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (b"type->e.numeric.type < ARRAY_SIZE(base_types)\0"
                                .as_ptr() as *const ::core::ffi::c_char)
                                as *const ::core::ffi::c_void,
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
                        pointer: (base_types[(*r#type).e.numeric.r#type.0 as usize])
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
            return;
        }
        hlsl_type_class::HLSL_CLASS_VECTOR => {
            if !(((*r#type).e.numeric.r#type.0 as usize)
                < ::core::mem::size_of::<[*const ::core::ffi::c_char; 7]>()
                    .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>()))
            {
                let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
                let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_0,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_0,
                    b"hlsl_dump_type\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (b"type->e.numeric.type < ARRAY_SIZE(base_types)\0"
                                .as_ptr() as *const ::core::ffi::c_char)
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
            }
            vkd3d_string_buffer_printf(
                buffer,
                b"%s%u\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (base_types[(*r#type).e.numeric.r#type.0 as usize])
                            as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*r#type).e.numeric.dimx) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            return;
        }
        hlsl_type_class::HLSL_CLASS_MATRIX => {
            if !(((*r#type).e.numeric.r#type.0 as usize)
                < ::core::mem::size_of::<[*const ::core::ffi::c_char; 7]>()
                    .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>()))
            {
                let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
                let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_1,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_1,
                    b"hlsl_dump_type\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (b"type->e.numeric.type < ARRAY_SIZE(base_types)\0"
                                .as_ptr() as *const ::core::ffi::c_char)
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
            }
            vkd3d_string_buffer_printf(
                buffer,
                b"%s%ux%u\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (base_types[(*r#type).e.numeric.r#type.0 as usize])
                            as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*r#type).e.numeric.dimy) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*r#type).e.numeric.dimx) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            return;
        }
        hlsl_type_class::HLSL_CLASS_ARRAY => {
            if hlsl_type_is_patch_array(r#type) {
                if (*r#type).e.array.array_type.0
                    == hlsl_array_type::HLSL_ARRAY_PATCH_INPUT.0
                {
                    vkd3d_string_buffer_printf(
                        buffer,
                        b"InputPatch<\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                } else {
                    vkd3d_string_buffer_printf(
                        buffer,
                        b"OutputPatch<\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
                hlsl_dump_type(buffer, (*r#type).e.array.r#type);
                vkd3d_string_buffer_printf(
                    buffer,
                    b", %u>\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*r#type).e.array.elements_count) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
            } else {
                let mut t: *const hlsl_type = ::core::ptr::null::<hlsl_type>();
                t = r#type;
                while (*t).class.0 == hlsl_type_class::HLSL_CLASS_ARRAY.0 {
                    t = (*t).e.array.r#type;
                }
                hlsl_dump_type(buffer, t);
                t = r#type;
                while (*t).class.0 == hlsl_type_class::HLSL_CLASS_ARRAY.0 {
                    if (*t).e.array.elements_count
                        == HLSL_ARRAY_ELEMENTS_COUNT_IMPLICIT as ::core::ffi::c_uint
                    {
                        vkd3d_string_buffer_printf(
                            buffer,
                            b"[]\0".as_ptr() as *const ::core::ffi::c_char,
                            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                        );
                    } else {
                        vkd3d_string_buffer_printf(
                            buffer,
                            b"[%u]\0".as_ptr() as *const ::core::ffi::c_char,
                            [
                                crate::c2rust_stable_varargs::Slot {
                                    integer: ((*t).e.array.elements_count) as u32 as u64,
                                },
                            ]
                                .as_ptr(),
                        );
                    }
                    t = (*t).e.array.r#type;
                }
            }
            return;
        }
        hlsl_type_class::HLSL_CLASS_STRUCT => {
            vkd3d_string_buffer_printf(
                buffer,
                b"<anonymous struct>\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        hlsl_type_class::HLSL_CLASS_TEXTURE => {
            if (*r#type).sampler_dim.0 == hlsl_sampler_dim::HLSL_SAMPLER_DIM_RAW_BUFFER.0
            {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"ByteAddressBuffer\0".as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
                return;
            }
            if (*r#type).sampler_dim.0 == hlsl_sampler_dim::HLSL_SAMPLER_DIM_GENERIC.0 {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"Texture\0".as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
                return;
            }
            if (*r#type).sampler_dim.0 == hlsl_sampler_dim::HLSL_SAMPLER_DIM_BUFFER.0 {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"Buffer<\0".as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
            } else if (*r#type).sampler_dim.0
                == hlsl_sampler_dim::HLSL_SAMPLER_DIM_STRUCTURED_BUFFER.0
            {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"StructuredBuffer<\0".as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
            } else {
                if !(((*r#type).sampler_dim.0 as usize)
                    < ::core::mem::size_of::<[*const ::core::ffi::c_char; 11]>()
                        .wrapping_div(
                            ::core::mem::size_of::<*const ::core::ffi::c_char>(),
                        ))
                {
                    let vkd3d_dbg_class_2: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
                    let mut vkd3d_dbg_channel_2: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                    vkd3d_debug_channel_printf(
                        vkd3d_dbg_channel_2,
                        VKD3D_DEBUG_ENV_NAME.as_ptr(),
                        vkd3d_dbg_class_2,
                        b"hlsl_dump_type\0".as_ptr() as *const ::core::ffi::c_char,
                        b"Failed assertion: %s\n\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                pointer: (b"type->sampler_dim < ARRAY_SIZE(dimensions)\0"
                                    .as_ptr() as *const ::core::ffi::c_char)
                                    as *const ::core::ffi::c_void,
                            },
                        ]
                            .as_ptr(),
                    );
                }
                vkd3d_string_buffer_printf(
                    buffer,
                    b"Texture%s<\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (dimensions[(*r#type).sampler_dim.0 as usize])
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
            }
            hlsl_dump_type(buffer, (*r#type).e.resource.format);
            vkd3d_string_buffer_printf(
                buffer,
                b">\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        hlsl_type_class::HLSL_CLASS_UAV => {
            if (*r#type).sampler_dim.0 == hlsl_sampler_dim::HLSL_SAMPLER_DIM_RAW_BUFFER.0
            {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"RWByteAddressBuffer\0".as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
                return;
            }
            if (*r#type).sampler_dim.0 == hlsl_sampler_dim::HLSL_SAMPLER_DIM_BUFFER.0 {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"RWBuffer<\0".as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
            } else if (*r#type).sampler_dim.0
                == hlsl_sampler_dim::HLSL_SAMPLER_DIM_STRUCTURED_BUFFER.0
            {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"RWStructuredBuffer<\0".as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
            } else {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"RWTexture%s<\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (dimensions[(*r#type).sampler_dim.0 as usize])
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
            }
            hlsl_dump_type(buffer, (*r#type).e.resource.format);
            vkd3d_string_buffer_printf(
                buffer,
                b">\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        hlsl_type_class::HLSL_CLASS_CONSTANT_BUFFER => {
            vkd3d_string_buffer_printf(
                buffer,
                b"ConstantBuffer<\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            hlsl_dump_type(buffer, (*r#type).e.resource.format);
            vkd3d_string_buffer_printf(
                buffer,
                b">\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        hlsl_type_class::HLSL_CLASS_ERROR => {
            vkd3d_string_buffer_printf(
                buffer,
                b"<error type>\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        hlsl_type_class::HLSL_CLASS_STREAM_OUTPUT => {
            if (*r#type).e.so.so_type.0
                == hlsl_so_object_type::HLSL_STREAM_OUTPUT_POINT_STREAM.0
            {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"PointStream<\0".as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
            } else if (*r#type).e.so.so_type.0
                == hlsl_so_object_type::HLSL_STREAM_OUTPUT_LINE_STREAM.0
            {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"LineStream<\0".as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
            } else {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"TriangleStream<\0".as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
            }
            hlsl_dump_type(buffer, (*r#type).e.so.r#type);
            vkd3d_string_buffer_printf(
                buffer,
                b">\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return;
        }
        hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_STATE
        | hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_VIEW
        | hlsl_type_class::HLSL_CLASS_EFFECT_GROUP
        | hlsl_type_class::HLSL_CLASS_PASS
        | hlsl_type_class::HLSL_CLASS_PIXEL_SHADER
        | hlsl_type_class::HLSL_CLASS_RASTERIZER_STATE
        | hlsl_type_class::HLSL_CLASS_RENDER_TARGET_VIEW
        | hlsl_type_class::HLSL_CLASS_SAMPLER
        | hlsl_type_class::HLSL_CLASS_STRING
        | hlsl_type_class::HLSL_CLASS_TECHNIQUE
        | hlsl_type_class::HLSL_CLASS_VERTEX_SHADER
        | hlsl_type_class::HLSL_CLASS_VOID
        | hlsl_type_class::HLSL_CLASS_COMPUTE_SHADER
        | hlsl_type_class::HLSL_CLASS_DOMAIN_SHADER
        | hlsl_type_class::HLSL_CLASS_HULL_SHADER
        | hlsl_type_class::HLSL_CLASS_GEOMETRY_SHADER
        | hlsl_type_class::HLSL_CLASS_BLEND_STATE
        | hlsl_type_class::HLSL_CLASS_NULL
        | _ => {}
    }
    vkd3d_string_buffer_printf(
        buffer,
        b"<unexpected type>\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_type_to_string(
    mut ctx: *mut hlsl_ctx,
    mut r#type: *const hlsl_type,
) -> *mut vkd3d_string_buffer {
    let mut buffer: *mut vkd3d_string_buffer = ::core::ptr::null_mut::<
        vkd3d_string_buffer,
    >();
    buffer = hlsl_get_string_buffer(ctx);
    if buffer.is_null() {
        return ::core::ptr::null_mut::<vkd3d_string_buffer>();
    }
    hlsl_dump_type(buffer, r#type);
    return buffer;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_component_to_string(
    mut ctx: *mut hlsl_ctx,
    mut var: *const hlsl_ir_var,
    mut index: ::core::ffi::c_uint,
) -> *mut vkd3d_string_buffer {
    let mut r#type: *mut hlsl_type = (*var).data_type;
    let mut current_type: *mut hlsl_type = ::core::ptr::null_mut::<hlsl_type>();
    let mut buffer: *mut vkd3d_string_buffer = ::core::ptr::null_mut::<
        vkd3d_string_buffer,
    >();
    let mut element_index: ::core::ffi::c_uint = 0;
    buffer = hlsl_get_string_buffer(ctx);
    if buffer.is_null() {
        return ::core::ptr::null_mut::<vkd3d_string_buffer>();
    }
    vkd3d_string_buffer_printf(
        buffer,
        b"%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*var).name) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    while !type_is_single_component(r#type) {
        current_type = r#type;
        element_index = traverse_path_from_component_index(
            ctx,
            &raw mut r#type,
            &raw mut index,
        );
        if (*current_type).class.0 == hlsl_type_class::HLSL_CLASS_STRUCT.0 {
            vkd3d_string_buffer_printf(
                buffer,
                b".%s\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*(*current_type)
                            .e
                            .record
                            .fields
                            .offset(element_index as isize))
                            .name) as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        } else {
            vkd3d_string_buffer_printf(
                buffer,
                b"[%u]\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (element_index) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
    }
    return buffer;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn debug_hlsl_type(
    mut ctx: *mut hlsl_ctx,
    mut r#type: *const hlsl_type,
) -> *const ::core::ffi::c_char {
    let mut string: *mut vkd3d_string_buffer = ::core::ptr::null_mut::<
        vkd3d_string_buffer,
    >();
    let mut ret: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    string = hlsl_type_to_string(ctx, r#type);
    if string.is_null() {
        return ::core::ptr::null::<::core::ffi::c_char>();
    }
    ret = vkd3d_dbg_sprintf(
        b"%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*crate::required(string)).buffer) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    hlsl_release_string_buffer(ctx, string);
    return ret;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_modifiers_to_string(
    mut ctx: *mut hlsl_ctx,
    mut modifiers: uint32_t,
) -> *mut vkd3d_string_buffer {
    let mut string: *mut vkd3d_string_buffer = ::core::ptr::null_mut::<
        vkd3d_string_buffer,
    >();
    string = hlsl_get_string_buffer(ctx);
    if string.is_null() {
        return ::core::ptr::null_mut::<vkd3d_string_buffer>();
    }
    if modifiers & HLSL_STORAGE_EXTERN as uint32_t != 0 {
        vkd3d_string_buffer_printf(
            string,
            b"extern \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    if modifiers & HLSL_STORAGE_LINEAR as uint32_t != 0 {
        vkd3d_string_buffer_printf(
            string,
            b"linear \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    if modifiers & HLSL_STORAGE_NOINTERPOLATION as uint32_t != 0 {
        vkd3d_string_buffer_printf(
            string,
            b"nointerpolation \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    if modifiers & HLSL_STORAGE_CENTROID as uint32_t != 0 {
        vkd3d_string_buffer_printf(
            string,
            b"centroid \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    if modifiers & HLSL_STORAGE_NOPERSPECTIVE as uint32_t != 0 {
        vkd3d_string_buffer_printf(
            string,
            b"noperspective \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    if modifiers & HLSL_MODIFIER_PRECISE as uint32_t != 0 {
        vkd3d_string_buffer_printf(
            string,
            b"precise \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    if modifiers & HLSL_STORAGE_SHARED as uint32_t != 0 {
        vkd3d_string_buffer_printf(
            string,
            b"shared \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    if modifiers & HLSL_STORAGE_GROUPSHARED as uint32_t != 0 {
        vkd3d_string_buffer_printf(
            string,
            b"groupshared \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    if modifiers & HLSL_STORAGE_STATIC as uint32_t != 0 {
        vkd3d_string_buffer_printf(
            string,
            b"static \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    if modifiers & HLSL_STORAGE_UNIFORM as uint32_t != 0 {
        vkd3d_string_buffer_printf(
            string,
            b"uniform \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    if modifiers & HLSL_MODIFIER_VOLATILE as uint32_t != 0 {
        vkd3d_string_buffer_printf(
            string,
            b"volatile \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    if modifiers & HLSL_MODIFIER_CONST as uint32_t != 0 {
        vkd3d_string_buffer_printf(
            string,
            b"const \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    if modifiers & HLSL_MODIFIER_ROW_MAJOR as uint32_t != 0 {
        vkd3d_string_buffer_printf(
            string,
            b"row_major \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    if modifiers & HLSL_MODIFIER_COLUMN_MAJOR as uint32_t != 0 {
        vkd3d_string_buffer_printf(
            string,
            b"column_major \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    if modifiers & HLSL_PRIMITIVE_POINT as uint32_t != 0 {
        vkd3d_string_buffer_printf(
            string,
            b"point \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    if modifiers & HLSL_PRIMITIVE_LINE as uint32_t != 0 {
        vkd3d_string_buffer_printf(
            string,
            b"line \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    if modifiers & HLSL_PRIMITIVE_TRIANGLE as uint32_t != 0 {
        vkd3d_string_buffer_printf(
            string,
            b"triangle \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    if modifiers & HLSL_PRIMITIVE_LINEADJ as uint32_t != 0 {
        vkd3d_string_buffer_printf(
            string,
            b"lineadj \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    if modifiers & HLSL_PRIMITIVE_TRIANGLEADJ as uint32_t != 0 {
        vkd3d_string_buffer_printf(
            string,
            b"triangleadj \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    if modifiers & (HLSL_STORAGE_IN | HLSL_STORAGE_OUT) as uint32_t
        == (HLSL_STORAGE_IN | HLSL_STORAGE_OUT) as uint32_t
    {
        vkd3d_string_buffer_printf(
            string,
            b"inout \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    } else if modifiers & HLSL_STORAGE_IN as uint32_t != 0 {
        vkd3d_string_buffer_printf(
            string,
            b"in \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    } else if modifiers & HLSL_STORAGE_OUT as uint32_t != 0 {
        vkd3d_string_buffer_printf(
            string,
            b"out \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    if (*string).content_size != 0 {
        (*string).content_size = (*string).content_size.wrapping_sub(1);
        *(*string).buffer.offset((*string).content_size as isize) = 0
            as ::core::ffi::c_char;
    }
    return string;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_node_type_to_string(
    mut r#type: hlsl_ir_node_type,
) -> *const ::core::ffi::c_char {
    static mut names: [*const ::core::ffi::c_char; 19] = [
        b"HLSL_IR_CALL\0".as_ptr() as *const ::core::ffi::c_char,
        b"HLSL_IR_CONSTANT\0".as_ptr() as *const ::core::ffi::c_char,
        b"HLSL_IR_EXPR\0".as_ptr() as *const ::core::ffi::c_char,
        b"HLSL_IR_IF\0".as_ptr() as *const ::core::ffi::c_char,
        b"HLSL_IR_INDEX\0".as_ptr() as *const ::core::ffi::c_char,
        b"HLSL_IR_LOAD\0".as_ptr() as *const ::core::ffi::c_char,
        b"HLSL_IR_LOOP\0".as_ptr() as *const ::core::ffi::c_char,
        b"HLSL_IR_JUMP\0".as_ptr() as *const ::core::ffi::c_char,
        b"HLSL_IR_RESOURCE_LOAD\0".as_ptr() as *const ::core::ffi::c_char,
        b"HLSL_IR_RESOURCE_STORE\0".as_ptr() as *const ::core::ffi::c_char,
        b"HLSL_IR_STRING_CONSTANT\0".as_ptr() as *const ::core::ffi::c_char,
        b"HLSL_IR_STORE\0".as_ptr() as *const ::core::ffi::c_char,
        b"HLSL_IR_SWIZZLE\0".as_ptr() as *const ::core::ffi::c_char,
        b"HLSL_IR_SWITCH\0".as_ptr() as *const ::core::ffi::c_char,
        b"HLSL_IR_INTERLOCKED\0".as_ptr() as *const ::core::ffi::c_char,
        b"HLSL_IR_SYNC\0".as_ptr() as *const ::core::ffi::c_char,
        b"HLSL_IR_COMPILE\0".as_ptr() as *const ::core::ffi::c_char,
        b"HLSL_IR_SAMPLER_STATE\0".as_ptr() as *const ::core::ffi::c_char,
        b"HLSL_IR_STATEBLOCK_CONSTANT\0".as_ptr() as *const ::core::ffi::c_char,
    ];
    if r#type.0 as usize
        >= ::core::mem::size_of::<[*const ::core::ffi::c_char; 19]>()
            .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>())
    {
        return b"Unexpected node type\0".as_ptr() as *const ::core::ffi::c_char;
    }
    return names[r#type.0 as usize];
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_jump_type_to_string(
    mut r#type: hlsl_ir_jump_type,
) -> *const ::core::ffi::c_char {
    static mut names: [*const ::core::ffi::c_char; 5] = [
        b"HLSL_IR_JUMP_BREAK\0".as_ptr() as *const ::core::ffi::c_char,
        b"HLSL_IR_JUMP_CONTINUE\0".as_ptr() as *const ::core::ffi::c_char,
        b"HLSL_IR_JUMP_DISCARD_NEG\0".as_ptr() as *const ::core::ffi::c_char,
        b"HLSL_IR_JUMP_DISCARD_NZ\0".as_ptr() as *const ::core::ffi::c_char,
        b"HLSL_IR_JUMP_RETURN\0".as_ptr() as *const ::core::ffi::c_char,
    ];
    if !((r#type.0 as usize)
        < ::core::mem::size_of::<[*const ::core::ffi::c_char; 5]>()
            .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>()))
    {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_jump_type_to_string\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type < ARRAY_SIZE(names)\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    return names[r#type.0 as usize];
}
unsafe extern "C" fn dump_block(
    mut ctx: *mut hlsl_ctx,
    mut buffer: *mut vkd3d_string_buffer,
    mut block: *const hlsl_block,
) {
    let mut instr: *mut hlsl_ir_node = ::core::ptr::null_mut::<hlsl_ir_node>();
    instr = ((*block).instrs.next as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_node;
    while &raw mut (*instr).entry != &raw const (*block).instrs as *mut list {
        dump_instr(ctx, buffer, instr);
        vkd3d_string_buffer_printf(
            buffer,
            b"\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        instr = ((*instr).entry.next as *mut ::core::ffi::c_char)
            .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_node;
    }
}
unsafe extern "C" fn dump_src(
    mut buffer: *mut vkd3d_string_buffer,
    mut src: *const hlsl_src,
) {
    if (*(*src).node).index != 0 {
        vkd3d_string_buffer_printf(
            buffer,
            b"@%u\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*(*src).node).index) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    } else {
        vkd3d_string_buffer_printf(
            buffer,
            b"%p\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*src).node) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    };
}
unsafe extern "C" fn dump_ir_var(
    mut ctx: *mut hlsl_ctx,
    mut buffer: *mut vkd3d_string_buffer,
    mut var: *const hlsl_ir_var,
) {
    if (*var).storage_modifiers != 0 {
        let mut string: *mut vkd3d_string_buffer = ::core::ptr::null_mut::<
            vkd3d_string_buffer,
        >();
        string = hlsl_modifiers_to_string(ctx, (*var).storage_modifiers);
        if !string.is_null() {
            vkd3d_string_buffer_printf(
                buffer,
                b"%s \0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*crate::required(string)).buffer) as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
        hlsl_release_string_buffer(ctx, string);
    }
    hlsl_dump_type(buffer, (*var).data_type);
    vkd3d_string_buffer_printf(
        buffer,
        b" %s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*var).name) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    if !(*var).semantic.name.is_null() {
        vkd3d_string_buffer_printf(
            buffer,
            b" : %s%u\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*var).semantic.name) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*var).semantic.index) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    }
}
unsafe extern "C" fn dump_deref(
    mut buffer: *mut vkd3d_string_buffer,
    mut deref: *const hlsl_deref,
) {
    let mut i: ::core::ffi::c_uint = 0;
    if !(*deref).var.is_null() {
        vkd3d_string_buffer_printf(
            buffer,
            b"%s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*(*deref).var).name) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        if !hlsl_deref_is_lowered(deref) {
            if (*deref).path_len != 0 {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"[\0".as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
                i = 0 as ::core::ffi::c_uint;
                while i < (*deref).path_len {
                    vkd3d_string_buffer_printf(
                        buffer,
                        b"[\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                    dump_src(buffer, (*deref).path.offset(i as isize));
                    vkd3d_string_buffer_printf(
                        buffer,
                        b"]\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                    i = i.wrapping_add(1);
                }
                vkd3d_string_buffer_printf(
                    buffer,
                    b"]\0".as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
            }
        } else {
            let mut show_rel: bool = false;
            let mut show_const: bool = false;
            show_rel = !(*deref).rel_offset.node.is_null();
            show_const = (*deref).const_offset != 0 as ::core::ffi::c_uint || !show_rel;
            vkd3d_string_buffer_printf(
                buffer,
                b"[\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            if show_rel {
                dump_src(buffer, &raw const (*deref).rel_offset);
            }
            if show_rel as ::core::ffi::c_int != 0
                && show_const as ::core::ffi::c_int != 0
            {
                vkd3d_string_buffer_printf(
                    buffer,
                    b" + \0".as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
            }
            if show_const {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"%uc\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*deref).const_offset) as u32 as u64,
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
        }
    } else {
        vkd3d_string_buffer_printf(
            buffer,
            b"(nil)\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    };
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn debug_hlsl_writemask(
    mut writemask: ::core::ffi::c_uint,
) -> *const ::core::ffi::c_char {
    return debug_vsir_writemask(writemask);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn debug_hlsl_swizzle(
    mut swizzle: uint32_t,
    mut size: ::core::ffi::c_uint,
) -> *const ::core::ffi::c_char {
    static mut components: [::core::ffi::c_char; 4] = [
        'x' as ::core::ffi::c_char,
        'y' as ::core::ffi::c_char,
        'z' as ::core::ffi::c_char,
        'w' as ::core::ffi::c_char,
    ];
    let mut string: [::core::ffi::c_char; 5] = [0; 5];
    let mut i: ::core::ffi::c_uint = 0;
    if !(size as usize
        <= ::core::mem::size_of::<[::core::ffi::c_char; 4]>()
            .wrapping_div(::core::mem::size_of::<::core::ffi::c_char>()))
    {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"debug_hlsl_swizzle\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"size <= ARRAY_SIZE(components)\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    i = 0 as ::core::ffi::c_uint;
    while i < size {
        string[i as usize] = components[hlsl_swizzle_get_component(swizzle, i) as usize];
        i = i.wrapping_add(1);
    }
    string[size as usize] = 0 as ::core::ffi::c_char;
    return vkd3d_dbg_sprintf(
        b".%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (&raw mut string as *mut ::core::ffi::c_char)
                    as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_dump_ir_function_decl(
    mut ctx: *mut hlsl_ctx,
    mut buffer: *mut vkd3d_string_buffer,
    mut f: *const hlsl_ir_function_decl,
) {
    let mut i: size_t = 0;
    hlsl_dump_type(buffer, (*f).return_type);
    vkd3d_string_buffer_printf(
        buffer,
        b" %s(\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*(*f).func).name) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    i = 0 as size_t;
    while i < (*f).parameters.count {
        if i != 0 {
            vkd3d_string_buffer_printf(
                buffer,
                b", \0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        dump_ir_var(ctx, buffer, *(*f).parameters.vars.offset(i as isize));
        i = i.wrapping_add(1);
    }
    vkd3d_string_buffer_printf(
        buffer,
        b")\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
}
unsafe extern "C" fn dump_ir_call(
    mut ctx: *mut hlsl_ctx,
    mut buffer: *mut vkd3d_string_buffer,
    mut call: *const hlsl_ir_call,
) {
    vkd3d_string_buffer_printf(
        buffer,
        b"call \0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    hlsl_dump_ir_function_decl(ctx, buffer, (*call).decl);
}
unsafe extern "C" fn dump_ir_constant(
    mut buffer: *mut vkd3d_string_buffer,
    mut constant: *const hlsl_ir_constant,
) {
    let mut r#type: *mut hlsl_type = (*constant).node.data_type;
    let mut x: ::core::ffi::c_uint = 0;
    if (*r#type).e.numeric.dimx != 1 as ::core::ffi::c_uint {
        vkd3d_string_buffer_printf(
            buffer,
            b"{\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    x = 0 as ::core::ffi::c_uint;
    while x < (*r#type).e.numeric.dimx {
        let mut value: *const hlsl_constant_value_component = (&raw const (*constant)
            .value
            .u as *const hlsl_constant_value_component)
            .offset(x as isize);
        match (*r#type).e.numeric.r#type {
            hlsl_base_type::HLSL_TYPE_BOOL => {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"%s \0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (if (*value).u != 0 {
                                b"true\0".as_ptr() as *const ::core::ffi::c_char
                            } else {
                                b"false\0".as_ptr() as *const ::core::ffi::c_char
                            }) as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
            }
            hlsl_base_type::HLSL_TYPE_DOUBLE => {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"%.16e \0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            double: (*value).d,
                        },
                    ]
                        .as_ptr(),
                );
            }
            hlsl_base_type::HLSL_TYPE_FLOAT | hlsl_base_type::HLSL_TYPE_HALF => {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"%.8e \0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            double: (*value).f as ::core::ffi::c_double,
                        },
                    ]
                        .as_ptr(),
                );
            }
            hlsl_base_type::HLSL_TYPE_INT => {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"%d \0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*value).i) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
            }
            hlsl_base_type::HLSL_TYPE_MIN16UINT | hlsl_base_type::HLSL_TYPE_UINT => {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"%u \0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*value).u) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
            }
            _ => {}
        }
        x = x.wrapping_add(1);
    }
    if (*r#type).e.numeric.dimx != 1 as ::core::ffi::c_uint {
        vkd3d_string_buffer_printf(
            buffer,
            b"}\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn debug_hlsl_expr_op(
    mut op: hlsl_ir_expr_op,
) -> *const ::core::ffi::c_char {
    static mut op_names: [*const ::core::ffi::c_char; 62] = [
        b"error\0".as_ptr() as *const ::core::ffi::c_char,
        b"void\0".as_ptr() as *const ::core::ffi::c_char,
        b"GetRenderTargetSampleCount\0".as_ptr() as *const ::core::ffi::c_char,
        b"abs\0".as_ptr() as *const ::core::ffi::c_char,
        b"~\0".as_ptr() as *const ::core::ffi::c_char,
        b"cast\0".as_ptr() as *const ::core::ffi::c_char,
        b"ceil\0".as_ptr() as *const ::core::ffi::c_char,
        b"clz\0".as_ptr() as *const ::core::ffi::c_char,
        b"cos\0".as_ptr() as *const ::core::ffi::c_char,
        b"cos_reduced\0".as_ptr() as *const ::core::ffi::c_char,
        b"countbits\0".as_ptr() as *const ::core::ffi::c_char,
        b"ctz\0".as_ptr() as *const ::core::ffi::c_char,
        b"dsx\0".as_ptr() as *const ::core::ffi::c_char,
        b"dsx_coarse\0".as_ptr() as *const ::core::ffi::c_char,
        b"dsx_fine\0".as_ptr() as *const ::core::ffi::c_char,
        b"dsy\0".as_ptr() as *const ::core::ffi::c_char,
        b"dsy_coarse\0".as_ptr() as *const ::core::ffi::c_char,
        b"dsy_fine\0".as_ptr() as *const ::core::ffi::c_char,
        b"exp2\0".as_ptr() as *const ::core::ffi::c_char,
        b"f16tof32\0".as_ptr() as *const ::core::ffi::c_char,
        b"f32tof16\0".as_ptr() as *const ::core::ffi::c_char,
        b"find_msb\0".as_ptr() as *const ::core::ffi::c_char,
        b"floor\0".as_ptr() as *const ::core::ffi::c_char,
        b"fract\0".as_ptr() as *const ::core::ffi::c_char,
        b"isinf\0".as_ptr() as *const ::core::ffi::c_char,
        b"log2\0".as_ptr() as *const ::core::ffi::c_char,
        b"!\0".as_ptr() as *const ::core::ffi::c_char,
        b"noise\0".as_ptr() as *const ::core::ffi::c_char,
        b"-\0".as_ptr() as *const ::core::ffi::c_char,
        b"rcp\0".as_ptr() as *const ::core::ffi::c_char,
        b"reinterpret\0".as_ptr() as *const ::core::ffi::c_char,
        b"round\0".as_ptr() as *const ::core::ffi::c_char,
        b"rsq\0".as_ptr() as *const ::core::ffi::c_char,
        b"sat\0".as_ptr() as *const ::core::ffi::c_char,
        b"sin\0".as_ptr() as *const ::core::ffi::c_char,
        b"sin_reduced\0".as_ptr() as *const ::core::ffi::c_char,
        b"sqrt\0".as_ptr() as *const ::core::ffi::c_char,
        b"trunc\0".as_ptr() as *const ::core::ffi::c_char,
        b"+\0".as_ptr() as *const ::core::ffi::c_char,
        b"&\0".as_ptr() as *const ::core::ffi::c_char,
        b"|\0".as_ptr() as *const ::core::ffi::c_char,
        b"^\0".as_ptr() as *const ::core::ffi::c_char,
        b"/\0".as_ptr() as *const ::core::ffi::c_char,
        b"dot\0".as_ptr() as *const ::core::ffi::c_char,
        b"==\0".as_ptr() as *const ::core::ffi::c_char,
        b">=\0".as_ptr() as *const ::core::ffi::c_char,
        b"<\0".as_ptr() as *const ::core::ffi::c_char,
        b"&&\0".as_ptr() as *const ::core::ffi::c_char,
        b"||\0".as_ptr() as *const ::core::ffi::c_char,
        b"<<\0".as_ptr() as *const ::core::ffi::c_char,
        b"max\0".as_ptr() as *const ::core::ffi::c_char,
        b"min\0".as_ptr() as *const ::core::ffi::c_char,
        b"%\0".as_ptr() as *const ::core::ffi::c_char,
        b"*\0".as_ptr() as *const ::core::ffi::c_char,
        b"!=\0".as_ptr() as *const ::core::ffi::c_char,
        b">>\0".as_ptr() as *const ::core::ffi::c_char,
        b"slt\0".as_ptr() as *const ::core::ffi::c_char,
        b"dp2add\0".as_ptr() as *const ::core::ffi::c_char,
        b"cmp\0".as_ptr() as *const ::core::ffi::c_char,
        b"ternary\0".as_ptr() as *const ::core::ffi::c_char,
        b"mad\0".as_ptr() as *const ::core::ffi::c_char,
        c"pow".as_ptr(),
    ];
    return op_names[op.0 as usize];
}
unsafe extern "C" fn dump_ir_expr(
    mut buffer: *mut vkd3d_string_buffer,
    mut expr: *const hlsl_ir_expr,
) {
    let mut i: ::core::ffi::c_uint = 0;
    vkd3d_string_buffer_printf(
        buffer,
        b"%s (\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (debug_hlsl_expr_op((*expr).op)) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    i = 0 as ::core::ffi::c_uint;
    while i < HLSL_MAX_OPERANDS as ::core::ffi::c_uint
        && !(*expr).operands[i as usize].node.is_null()
    {
        if i != 0 {
            vkd3d_string_buffer_printf(
                buffer,
                b" \0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        dump_src(
            buffer,
            (&raw const (*expr).operands as *const hlsl_src).offset(i as isize),
        );
        i = i.wrapping_add(1);
    }
    vkd3d_string_buffer_printf(
        buffer,
        b")\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
}
unsafe extern "C" fn dump_ir_if(
    mut ctx: *mut hlsl_ctx,
    mut buffer: *mut vkd3d_string_buffer,
    mut if_node: *const hlsl_ir_if,
) {
    vkd3d_string_buffer_printf(
        buffer,
        b"if (\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    dump_src(buffer, &raw const (*if_node).condition);
    vkd3d_string_buffer_printf(
        buffer,
        b") {\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    if (*if_node).is_loop_conditional {
        vkd3d_string_buffer_printf(
            buffer,
            b" // loop conditional.\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    vkd3d_string_buffer_printf(
        buffer,
        b"\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    dump_block(ctx, buffer, &raw const (*if_node).then_block);
    vkd3d_string_buffer_printf(
        buffer,
        b"      %10s   } else {\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (b"\0".as_ptr() as *const ::core::ffi::c_char)
                    as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    dump_block(ctx, buffer, &raw const (*if_node).else_block);
    vkd3d_string_buffer_printf(
        buffer,
        b"      %10s   }\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (b"\0".as_ptr() as *const ::core::ffi::c_char)
                    as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn dump_ir_jump(
    mut buffer: *mut vkd3d_string_buffer,
    mut jump: *const hlsl_ir_jump,
) {
    match (*jump).r#type {
        hlsl_ir_jump_type::HLSL_IR_JUMP_BREAK => {
            vkd3d_string_buffer_printf(
                buffer,
                b"break\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        hlsl_ir_jump_type::HLSL_IR_JUMP_CONTINUE => {
            vkd3d_string_buffer_printf(
                buffer,
                b"continue\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        hlsl_ir_jump_type::HLSL_IR_JUMP_DISCARD_NEG => {
            vkd3d_string_buffer_printf(
                buffer,
                b"discard_neg\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        hlsl_ir_jump_type::HLSL_IR_JUMP_DISCARD_NZ => {
            vkd3d_string_buffer_printf(
                buffer,
                b"discard_nz\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        hlsl_ir_jump_type::HLSL_IR_JUMP_RETURN => {
            vkd3d_string_buffer_printf(
                buffer,
                b"return\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        hlsl_ir_jump_type::HLSL_IR_JUMP_UNRESOLVED_CONTINUE => {
            vkd3d_string_buffer_printf(
                buffer,
                b"unresolved_continue\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        _ => {}
    }
    if !(*jump).condition.node.is_null() {
        vkd3d_string_buffer_printf(
            buffer,
            b" (\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        dump_src(buffer, &raw const (*jump).condition);
        vkd3d_string_buffer_printf(
            buffer,
            b")\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
}
unsafe extern "C" fn dump_ir_loop(
    mut ctx: *mut hlsl_ctx,
    mut buffer: *mut vkd3d_string_buffer,
    mut r#loop: *const hlsl_ir_loop,
) {
    vkd3d_string_buffer_printf(
        buffer,
        b"loop {\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    if !(*r#loop).limiter.is_null() {
        vkd3d_string_buffer_printf(
            buffer,
            b" // limiter: %s[%u]\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*(*r#loop).limiter).name) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*r#loop).limiter_component) as u32 as u64,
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
    dump_block(ctx, buffer, &raw const (*r#loop).body);
    vkd3d_string_buffer_printf(
        buffer,
        b"      %10s   }\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (b"\0".as_ptr() as *const ::core::ffi::c_char)
                    as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    if list_empty(&raw const (*r#loop).iter.instrs) == 0 {
        vkd3d_string_buffer_printf(
            buffer,
            b" iterator {\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        dump_block(ctx, buffer, &raw const (*r#loop).iter);
        vkd3d_string_buffer_printf(
            buffer,
            b"      %10s   }\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"\0".as_ptr() as *const ::core::ffi::c_char)
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
}
unsafe extern "C" fn dump_ir_resource_load(
    mut buffer: *mut vkd3d_string_buffer,
    mut load: *const hlsl_ir_resource_load,
) {
    static mut type_names: [*const ::core::ffi::c_char; 18] = [
        b"load_resource\0".as_ptr() as *const ::core::ffi::c_char,
        b"sample\0".as_ptr() as *const ::core::ffi::c_char,
        b"sample_cmp\0".as_ptr() as *const ::core::ffi::c_char,
        b"sample_cmp_lz\0".as_ptr() as *const ::core::ffi::c_char,
        b"sample_lod\0".as_ptr() as *const ::core::ffi::c_char,
        b"sample_biased\0".as_ptr() as *const ::core::ffi::c_char,
        b"sample_grad\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
        b"gather_red\0".as_ptr() as *const ::core::ffi::c_char,
        b"gather_green\0".as_ptr() as *const ::core::ffi::c_char,
        b"gather_blue\0".as_ptr() as *const ::core::ffi::c_char,
        b"gather_alpha\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
        ::core::ptr::null::<::core::ffi::c_char>(),
        ::core::ptr::null::<::core::ffi::c_char>(),
        ::core::ptr::null::<::core::ffi::c_char>(),
        b"sample_info\0".as_ptr() as *const ::core::ffi::c_char,
        b"resinfo\0".as_ptr() as *const ::core::ffi::c_char,
    ];
    if !(((*load).load_type.0 as usize)
        < ::core::mem::size_of::<[*const ::core::ffi::c_char; 18]>()
            .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>()))
    {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"dump_ir_resource_load\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"load->load_type < ARRAY_SIZE(type_names)\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    vkd3d_string_buffer_printf(
        buffer,
        b"%s(resource = \0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (type_names[(*load).load_type.0 as usize])
                    as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    dump_deref(buffer, &raw const (*load).resource);
    vkd3d_string_buffer_printf(
        buffer,
        b", sampler = \0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    dump_deref(buffer, &raw const (*load).sampler);
    if !(*load).byte_offset.node.is_null() {
        vkd3d_string_buffer_printf(
            buffer,
            b", byte_offset = \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        dump_src(buffer, &raw const (*load).byte_offset);
    }
    if !(*load).coords.node.is_null() {
        vkd3d_string_buffer_printf(
            buffer,
            b", coords = \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        dump_src(buffer, &raw const (*load).coords);
    }
    if !(*load).sample_index.node.is_null() {
        vkd3d_string_buffer_printf(
            buffer,
            b", sample index = \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        dump_src(buffer, &raw const (*load).sample_index);
    }
    if !(*load).texel_offset.node.is_null() {
        vkd3d_string_buffer_printf(
            buffer,
            b", offset = \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        dump_src(buffer, &raw const (*load).texel_offset);
    }
    if !(*load).lod.node.is_null() {
        vkd3d_string_buffer_printf(
            buffer,
            b", lod = \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        dump_src(buffer, &raw const (*load).lod);
    }
    if !(*load).ddx.node.is_null() {
        vkd3d_string_buffer_printf(
            buffer,
            b", ddx = \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        dump_src(buffer, &raw const (*load).ddx);
    }
    if !(*load).ddy.node.is_null() {
        vkd3d_string_buffer_printf(
            buffer,
            b", ddy = \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        dump_src(buffer, &raw const (*load).ddy);
    }
    if !(*load).cmp.node.is_null() {
        vkd3d_string_buffer_printf(
            buffer,
            b", cmp = \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        dump_src(buffer, &raw const (*load).cmp);
    }
    vkd3d_string_buffer_printf(
        buffer,
        b")\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
}
unsafe extern "C" fn dump_ir_resource_store(
    mut ctx: *mut hlsl_ctx,
    mut buffer: *mut vkd3d_string_buffer,
    mut store: *const hlsl_ir_resource_store,
) {
    static mut type_names: [*const ::core::ffi::c_char; 3] = [
        b"store_resource\0".as_ptr() as *const ::core::ffi::c_char,
        b"stream_append\0".as_ptr() as *const ::core::ffi::c_char,
        b"stream_restart\0".as_ptr() as *const ::core::ffi::c_char,
    ];
    if !(((*store).store_type.0 as usize)
        < ::core::mem::size_of::<[*const ::core::ffi::c_char; 3]>()
            .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>()))
    {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"dump_ir_resource_store\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"store->store_type < ARRAY_SIZE(type_names)\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    vkd3d_string_buffer_printf(
        buffer,
        b"%s(resource = \0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (type_names[(*store).store_type.0 as usize])
                    as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    dump_deref(buffer, &raw const (*store).resource);
    if (*store).writemask as ::core::ffi::c_uint != VKD3DSP_WRITEMASK_ALL
        && type_is_single_reg(hlsl_deref_get_type(ctx, &raw const (*store).resource))
            as ::core::ffi::c_int != 0
    {
        vkd3d_string_buffer_printf(
            buffer,
            b"%s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (debug_hlsl_writemask(
                        (*store).writemask as ::core::ffi::c_uint,
                    )) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if !(*store).coords.node.is_null() {
        vkd3d_string_buffer_printf(
            buffer,
            b", coords = \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        dump_src(buffer, &raw const (*store).coords);
    }
    if !(*store).value.node.is_null() {
        vkd3d_string_buffer_printf(
            buffer,
            b", value = \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        dump_src(buffer, &raw const (*store).value);
    }
    if !(*store).byte_offset.node.is_null() {
        vkd3d_string_buffer_printf(
            buffer,
            b", byte_offset = \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        dump_src(buffer, &raw const (*store).byte_offset);
    }
    vkd3d_string_buffer_printf(
        buffer,
        b")\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
}
unsafe extern "C" fn dump_ir_string(
    mut buffer: *mut vkd3d_string_buffer,
    mut string: *const hlsl_ir_string_constant,
) {
    vkd3d_string_buffer_printf(
        buffer,
        b"\"%s\"\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (debugstr_a((*string).string)) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn dump_ir_store(
    mut ctx: *mut hlsl_ctx,
    mut buffer: *mut vkd3d_string_buffer,
    mut store: *const hlsl_ir_store,
) {
    vkd3d_string_buffer_printf(
        buffer,
        b"= (\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    dump_deref(buffer, &raw const (*store).lhs);
    if (*store).writemask as ::core::ffi::c_uint != VKD3DSP_WRITEMASK_ALL
        && type_is_single_reg(hlsl_deref_get_type(ctx, &raw const (*store).lhs))
            as ::core::ffi::c_int != 0
    {
        vkd3d_string_buffer_printf(
            buffer,
            b"%s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (debug_hlsl_writemask(
                        (*store).writemask as ::core::ffi::c_uint,
                    )) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    vkd3d_string_buffer_printf(
        buffer,
        b" \0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    dump_src(buffer, &raw const (*store).rhs);
    vkd3d_string_buffer_printf(
        buffer,
        b")\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
}
unsafe extern "C" fn dump_ir_swizzle(
    mut buffer: *mut vkd3d_string_buffer,
    mut swizzle: *const hlsl_ir_swizzle,
) {
    let mut i: ::core::ffi::c_uint = 0;
    dump_src(buffer, &raw const (*swizzle).val);
    if (*(*(*swizzle).val.node).data_type).e.numeric.dimy > 1 as ::core::ffi::c_uint {
        vkd3d_string_buffer_printf(
            buffer,
            b".\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        i = 0 as ::core::ffi::c_uint;
        while i < (*(*swizzle).node.data_type).e.numeric.dimx {
            vkd3d_string_buffer_printf(
                buffer,
                b"_m%u%u\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*swizzle).u.matrix.components[i as usize].y
                            as ::core::ffi::c_int) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*swizzle).u.matrix.components[i as usize].x
                            as ::core::ffi::c_int) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            i = i.wrapping_add(1);
        }
    } else {
        vkd3d_string_buffer_printf(
            buffer,
            b"%s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (debug_hlsl_swizzle(
                        (*swizzle).u.vector,
                        (*(*swizzle).node.data_type).e.numeric.dimx,
                    )) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    };
}
unsafe extern "C" fn dump_ir_index(
    mut buffer: *mut vkd3d_string_buffer,
    mut index: *const hlsl_ir_index,
) {
    dump_src(buffer, &raw const (*index).val);
    vkd3d_string_buffer_printf(
        buffer,
        b"[idx:\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    dump_src(buffer, &raw const (*index).idx);
    vkd3d_string_buffer_printf(
        buffer,
        b"]\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
}
unsafe extern "C" fn dump_ir_interlocked(
    mut buffer: *mut vkd3d_string_buffer,
    mut interlocked: *const hlsl_ir_interlocked,
) {
    static mut op_names: [*const ::core::ffi::c_char; 8] = [
        b"add\0".as_ptr() as *const ::core::ffi::c_char,
        b"and\0".as_ptr() as *const ::core::ffi::c_char,
        b"cmp_exch\0".as_ptr() as *const ::core::ffi::c_char,
        b"exch\0".as_ptr() as *const ::core::ffi::c_char,
        b"max\0".as_ptr() as *const ::core::ffi::c_char,
        b"min\0".as_ptr() as *const ::core::ffi::c_char,
        b"or\0".as_ptr() as *const ::core::ffi::c_char,
        b"xor\0".as_ptr() as *const ::core::ffi::c_char,
    ];
    if !(((*interlocked).op.0 as usize)
        < ::core::mem::size_of::<[*const ::core::ffi::c_char; 8]>()
            .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>()))
    {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"dump_ir_interlocked\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"interlocked->op < ARRAY_SIZE(op_names)\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    vkd3d_string_buffer_printf(
        buffer,
        b"interlocked_%s(dst = \0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (op_names[(*interlocked).op.0 as usize])
                    as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    dump_deref(buffer, &raw const (*interlocked).dst);
    if !(*interlocked).coords.node.is_null() {
        vkd3d_string_buffer_printf(
            buffer,
            b", coords = \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        dump_src(buffer, &raw const (*interlocked).coords);
    }
    if !(*interlocked).cmp_value.node.is_null() {
        vkd3d_string_buffer_printf(
            buffer,
            b", cmp_value = \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        dump_src(buffer, &raw const (*interlocked).cmp_value);
    }
    vkd3d_string_buffer_printf(
        buffer,
        b", value = \0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    dump_src(buffer, &raw const (*interlocked).value);
    vkd3d_string_buffer_printf(
        buffer,
        b")\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
}
unsafe extern "C" fn dump_ir_sync(
    mut buffer: *mut vkd3d_string_buffer,
    mut sync: *const hlsl_ir_sync,
) {
    vkd3d_string_buffer_printf(
        buffer,
        b"sync\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    if (*sync).sync_flags
        & vkd3d_shader_sync_flags::VKD3DSSF_GLOBAL_UAV.0 as ::core::ffi::c_int
            as uint32_t != 0
    {
        vkd3d_string_buffer_printf(
            buffer,
            b"_uglobal\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    if (*sync).sync_flags
        & vkd3d_shader_sync_flags::VKD3DSSF_THREAD_GROUP_UAV.0 as ::core::ffi::c_int
            as uint32_t != 0
    {
        vkd3d_string_buffer_printf(
            buffer,
            b"_ugroup\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    if (*sync).sync_flags
        & vkd3d_shader_sync_flags::VKD3DSSF_GROUP_SHARED_MEMORY.0 as ::core::ffi::c_int
            as uint32_t != 0
    {
        vkd3d_string_buffer_printf(
            buffer,
            b"_g\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    if (*sync).sync_flags
        & vkd3d_shader_sync_flags::VKD3DSSF_THREAD_GROUP.0 as ::core::ffi::c_int
            as uint32_t != 0
    {
        vkd3d_string_buffer_printf(
            buffer,
            b"_t\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
}
unsafe extern "C" fn dump_ir_compile(
    mut ctx: *mut hlsl_ctx,
    mut buffer: *mut vkd3d_string_buffer,
    mut compile: *const hlsl_ir_compile,
) {
    vkd3d_string_buffer_printf(
        buffer,
        b"compile %s {\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*(*compile).profile).name) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    dump_block(ctx, buffer, &raw const (*compile).initializers);
    vkd3d_string_buffer_printf(
        buffer,
        b"      %10s   }\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (b"\0".as_ptr() as *const ::core::ffi::c_char)
                    as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    if (*compile).output.count == 0 {
        return;
    }
    vkd3d_string_buffer_printf(
        buffer,
        b"(\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    let mut i: size_t = 0 as size_t;
    while i < (*compile).output.count as size_t {
        let mut output: *const ::core::ffi::c_char = (*compile).output.decls[i];
        if output.is_null() {
            output = b"NULL\0".as_ptr() as *const ::core::ffi::c_char;
        }
        vkd3d_string_buffer_printf(
            buffer,
            b"%s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (output) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        if i.wrapping_add(1 as size_t) < (*compile).output.count as size_t {
            vkd3d_string_buffer_printf(
                buffer,
                b", \0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        i = i.wrapping_add(1);
    }
    vkd3d_string_buffer_printf(
        buffer,
        b")\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
}
unsafe extern "C" fn dump_ir_sampler_state(
    mut buffer: *mut vkd3d_string_buffer,
    mut sampler_state: *const hlsl_ir_sampler_state,
) {
    vkd3d_string_buffer_printf(
        buffer,
        b"sampler_state {...}\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
}
unsafe extern "C" fn dump_ir_stateblock_constant(
    mut buffer: *mut vkd3d_string_buffer,
    mut constant: *const hlsl_ir_stateblock_constant,
) {
    vkd3d_string_buffer_printf(
        buffer,
        b"%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*constant).name) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn dump_ir_switch(
    mut ctx: *mut hlsl_ctx,
    mut buffer: *mut vkd3d_string_buffer,
    mut s: *const hlsl_ir_switch,
) {
    let mut c: *mut hlsl_ir_switch_case = ::core::ptr::null_mut::<hlsl_ir_switch_case>();
    vkd3d_string_buffer_printf(
        buffer,
        b"switch (\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    dump_src(buffer, &raw const (*s).selector);
    vkd3d_string_buffer_printf(
        buffer,
        b") {\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    c = ((*s).cases.next as *mut ::core::ffi::c_char)
        .offset(-(32 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_switch_case;
    while &raw mut (*c).entry != &raw const (*s).cases as *mut list {
        if (*c).is_default {
            vkd3d_string_buffer_printf(
                buffer,
                b"      %10s   default: {\n\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (b"\0".as_ptr() as *const ::core::ffi::c_char)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        } else {
            vkd3d_string_buffer_printf(
                buffer,
                b"      %10s   case %u : {\n\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (b"\0".as_ptr() as *const ::core::ffi::c_char)
                            as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*c).value) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
        dump_block(ctx, buffer, &raw mut (*c).body);
        vkd3d_string_buffer_printf(
            buffer,
            b"      %10s   }\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"\0".as_ptr() as *const ::core::ffi::c_char)
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        c = ((*c).entry.next as *mut ::core::ffi::c_char)
            .offset(-(32 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_switch_case;
    }
    vkd3d_string_buffer_printf(
        buffer,
        b"      %10s   }\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (b"\0".as_ptr() as *const ::core::ffi::c_char)
                    as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn dump_instr(
    mut ctx: *mut hlsl_ctx,
    mut buffer: *mut vkd3d_string_buffer,
    mut instr: *const hlsl_ir_node,
) {
    if (*instr).index != 0 {
        vkd3d_string_buffer_printf(
            buffer,
            b"%4u: \0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*instr).index) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    } else {
        vkd3d_string_buffer_printf(
            buffer,
            b"%p: \0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (instr) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    vkd3d_string_buffer_printf(
        buffer,
        b"%10s | \0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (if !(*instr).data_type.is_null() {
                    debug_hlsl_type(ctx, (*instr).data_type)
                } else {
                    b"\0".as_ptr() as *const ::core::ffi::c_char
                }) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    match (*instr).r#type {
        hlsl_ir_node_type::HLSL_IR_CALL => {
            dump_ir_call(ctx, buffer, hlsl_ir_call(instr));
        }
        hlsl_ir_node_type::HLSL_IR_CONSTANT => {
            dump_ir_constant(buffer, hlsl_ir_constant(instr));
        }
        hlsl_ir_node_type::HLSL_IR_EXPR => {
            dump_ir_expr(buffer, hlsl_ir_expr(instr));
        }
        hlsl_ir_node_type::HLSL_IR_IF => {
            dump_ir_if(ctx, buffer, hlsl_ir_if(instr));
        }
        hlsl_ir_node_type::HLSL_IR_INDEX => {
            dump_ir_index(buffer, hlsl_ir_index(instr));
        }
        hlsl_ir_node_type::HLSL_IR_JUMP => {
            dump_ir_jump(buffer, hlsl_ir_jump(instr));
        }
        hlsl_ir_node_type::HLSL_IR_LOAD => {
            dump_deref(
                buffer,
                &raw mut (*(hlsl_ir_load
                    as unsafe extern "C" fn(
                        *const hlsl_ir_node,
                    ) -> *mut hlsl_ir_load)(instr))
                    .src,
            );
        }
        hlsl_ir_node_type::HLSL_IR_LOOP => {
            dump_ir_loop(ctx, buffer, hlsl_ir_loop(instr));
        }
        hlsl_ir_node_type::HLSL_IR_RESOURCE_LOAD => {
            dump_ir_resource_load(buffer, hlsl_ir_resource_load(instr));
        }
        hlsl_ir_node_type::HLSL_IR_RESOURCE_STORE => {
            dump_ir_resource_store(ctx, buffer, hlsl_ir_resource_store(instr));
        }
        hlsl_ir_node_type::HLSL_IR_STRING_CONSTANT => {
            dump_ir_string(buffer, hlsl_ir_string_constant(instr));
        }
        hlsl_ir_node_type::HLSL_IR_STORE => {
            dump_ir_store(ctx, buffer, hlsl_ir_store(instr));
        }
        hlsl_ir_node_type::HLSL_IR_SWITCH => {
            dump_ir_switch(ctx, buffer, hlsl_ir_switch(instr));
        }
        hlsl_ir_node_type::HLSL_IR_SWIZZLE => {
            dump_ir_swizzle(buffer, hlsl_ir_swizzle(instr));
        }
        hlsl_ir_node_type::HLSL_IR_INTERLOCKED => {
            dump_ir_interlocked(buffer, hlsl_ir_interlocked(instr));
        }
        hlsl_ir_node_type::HLSL_IR_SYNC => {
            dump_ir_sync(buffer, hlsl_ir_sync(instr));
        }
        hlsl_ir_node_type::HLSL_IR_COMPILE => {
            dump_ir_compile(ctx, buffer, hlsl_ir_compile(instr));
        }
        hlsl_ir_node_type::HLSL_IR_SAMPLER_STATE => {
            dump_ir_sampler_state(buffer, hlsl_ir_sampler_state(instr));
        }
        hlsl_ir_node_type::HLSL_IR_STATEBLOCK_CONSTANT => {
            dump_ir_stateblock_constant(buffer, hlsl_ir_stateblock_constant(instr));
        }
        _ => {}
    };
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_dump_function(
    mut ctx: *mut hlsl_ctx,
    mut func: *const hlsl_ir_function_decl,
    mut description: *const ::core::ffi::c_char,
    mut processed_block: *const hlsl_block,
) {
    let mut buffer: vkd3d_string_buffer = vkd3d_string_buffer {
        buffer: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        buffer_size: 0,
        content_size: 0,
    };
    let mut i: size_t = 0;
    vkd3d_string_buffer_init(&raw mut buffer);
    vkd3d_string_buffer_printf(
        &raw mut buffer,
        b"Dumping %s \"%s\".\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (description) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*(*func).func).name) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    vkd3d_string_buffer_printf(
        &raw mut buffer,
        b"Function parameters:\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    i = 0 as size_t;
    while i < (*func).parameters.count {
        dump_ir_var(ctx, &raw mut buffer, *(*func).parameters.vars.offset(i as isize));
        vkd3d_string_buffer_printf(
            &raw mut buffer,
            b"\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        i = i.wrapping_add(1);
    }
    if !processed_block.is_null() {
        dump_block(ctx, &raw mut buffer, processed_block);
    } else if (*func).has_body {
        dump_block(ctx, &raw mut buffer, &raw const (*func).body);
    }
    vkd3d_string_buffer_trace_(
        &raw mut buffer,
        b"hlsl_dump_function\0".as_ptr() as *const ::core::ffi::c_char,
    );
    vkd3d_string_buffer_cleanup(&raw mut buffer);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_dump_var_default_values(mut var: *const hlsl_ir_var) {
    let mut k: ::core::ffi::c_uint = 0;
    let mut component_count: ::core::ffi::c_uint = hlsl_type_component_count(
        (*var).data_type,
    );
    let mut buffer: vkd3d_string_buffer = vkd3d_string_buffer {
        buffer: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        buffer_size: 0,
        content_size: 0,
    };
    vkd3d_string_buffer_init(&raw mut buffer);
    if (*var).default_values.is_null() {
        vkd3d_string_buffer_printf(
            &raw mut buffer,
            b"var \"%s\" has no default values.\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*var).name) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        vkd3d_string_buffer_trace_(
            &raw mut buffer,
            b"hlsl_dump_var_default_values\0".as_ptr() as *const ::core::ffi::c_char,
        );
        vkd3d_string_buffer_cleanup(&raw mut buffer);
        return;
    }
    vkd3d_string_buffer_printf(
        &raw mut buffer,
        b"var \"%s\" default values:\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: ((*var).name) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    k = 0 as ::core::ffi::c_uint;
    while k < component_count {
        let mut is_string: bool = !(*(*var).default_values.offset(k as isize))
            .string
            .is_null();
        if k.wrapping_rem(4 as ::core::ffi::c_uint) == 0 as ::core::ffi::c_uint
            || is_string as ::core::ffi::c_int != 0
        {
            vkd3d_string_buffer_printf(
                &raw mut buffer,
                b"\n   \0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        if is_string {
            vkd3d_string_buffer_printf(
                &raw mut buffer,
                b" %s\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (debugstr_a(
                            (*(*var).default_values.offset(k as isize)).string,
                        )) as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        } else {
            vkd3d_string_buffer_printf(
                &raw mut buffer,
                b" 0x%08x\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*(*var).default_values.offset(k as isize)).number.u)
                            as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
        k = k.wrapping_add(1);
    }
    vkd3d_string_buffer_printf(
        &raw mut buffer,
        b"\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    vkd3d_string_buffer_trace_(
        &raw mut buffer,
        b"hlsl_dump_var_default_values\0".as_ptr() as *const ::core::ffi::c_char,
    );
    vkd3d_string_buffer_cleanup(&raw mut buffer);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_replace_node(
    mut old: *mut hlsl_ir_node,
    mut new: *mut hlsl_ir_node,
) {
    let mut old_type: *const hlsl_type = (*old).data_type;
    let mut new_type: *const hlsl_type = (*new).data_type;
    let mut src: *mut hlsl_src = ::core::ptr::null_mut::<hlsl_src>();
    let mut next: *mut hlsl_src = ::core::ptr::null_mut::<hlsl_src>();
    if !old_type.is_null() && hlsl_is_numeric_type(old_type) as ::core::ffi::c_int != 0 {
        if !hlsl_is_numeric_type(new_type) {
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"hlsl_replace_node\0".as_ptr() as *const ::core::ffi::c_char,
                b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (b"hlsl_is_numeric_type(new_type)\0".as_ptr()
                            as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
        if !((*old_type).e.numeric.dimx == (*new_type).e.numeric.dimx) {
            let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel_0,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class_0,
                b"hlsl_replace_node\0".as_ptr() as *const ::core::ffi::c_char,
                b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (b"old_type->e.numeric.dimx == new_type->e.numeric.dimx\0"
                            .as_ptr() as *const ::core::ffi::c_char)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
        if !((*old_type).e.numeric.dimy == (*new_type).e.numeric.dimy) {
            let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel_1,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class_1,
                b"hlsl_replace_node\0".as_ptr() as *const ::core::ffi::c_char,
                b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (b"old_type->e.numeric.dimy == new_type->e.numeric.dimy\0"
                            .as_ptr() as *const ::core::ffi::c_char)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
    }
    src = ((*old).uses.next as *mut ::core::ffi::c_char)
        .offset(-(8 as ::core::ffi::c_ulong as isize)) as *mut hlsl_src;
    next = ((*src).entry.next as *mut ::core::ffi::c_char)
        .offset(-(8 as ::core::ffi::c_ulong as isize)) as *mut hlsl_src;
    while &raw mut (*src).entry != &raw mut (*old).uses {
        hlsl_src_remove(src);
        hlsl_src_from_node(src, new);
        src = next;
        next = ((*src).entry.next as *mut ::core::ffi::c_char)
            .offset(-(8 as ::core::ffi::c_ulong as isize)) as *mut hlsl_src;
    }
    list_remove(&raw mut (*old).entry);
    hlsl_free_instr(old);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_free_type(mut r#type: *mut hlsl_type) {
    let mut field: *mut hlsl_struct_field = ::core::ptr::null_mut::<hlsl_struct_field>();
    let mut i: size_t = 0;
    vkd3d_free((*r#type).name as *mut ::core::ffi::c_void);
    if (*r#type).class.0 == hlsl_type_class::HLSL_CLASS_STRUCT.0 {
        i = 0 as size_t;
        while i < (*r#type).e.record.field_count {
            field = (*r#type).e.record.fields.offset(i as isize)
                as *mut hlsl_struct_field;
            vkd3d_free((*field).name as *mut ::core::ffi::c_void);
            hlsl_cleanup_semantic(&raw mut (*field).semantic);
            i = i.wrapping_add(1);
        }
        vkd3d_free((*r#type).e.record.fields as *mut ::core::ffi::c_void);
    }
    vkd3d_free(r#type as *mut ::core::ffi::c_void);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_free_instr_list(mut list: *mut list) {
    let mut node: *mut hlsl_ir_node = ::core::ptr::null_mut::<hlsl_ir_node>();
    let mut next_node: *mut hlsl_ir_node = ::core::ptr::null_mut::<hlsl_ir_node>();
    if list.is_null() {
        return;
    }
    node = ((*list).prev as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_node;
    next_node = ((*node).entry.prev as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_node;
    while &raw mut (*node).entry != list {
        hlsl_free_instr(node);
        node = next_node;
        next_node = ((*node).entry.prev as *mut ::core::ffi::c_char)
            .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_node;
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_block_cleanup(mut block: *mut hlsl_block) {
    hlsl_free_instr_list(&raw mut (*block).instrs);
}
unsafe extern "C" fn free_ir_call(mut call: *mut hlsl_ir_call) {
    vkd3d_free(call as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn free_ir_constant(mut constant: *mut hlsl_ir_constant) {
    vkd3d_free(constant as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn free_ir_expr(mut expr: *mut hlsl_ir_expr) {
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while (i as usize)
        < ::core::mem::size_of::<[hlsl_src; 3]>()
            .wrapping_div(::core::mem::size_of::<hlsl_src>())
    {
        hlsl_src_remove((&raw mut (*expr).operands as *mut hlsl_src).offset(i as isize));
        i = i.wrapping_add(1);
    }
    vkd3d_free(expr as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn free_ir_if(mut if_node: *mut hlsl_ir_if) {
    hlsl_block_cleanup(&raw mut (*if_node).then_block);
    hlsl_block_cleanup(&raw mut (*if_node).else_block);
    hlsl_src_remove(&raw mut (*if_node).condition);
    vkd3d_free(if_node as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn free_ir_jump(mut jump: *mut hlsl_ir_jump) {
    hlsl_src_remove(&raw mut (*jump).condition);
    vkd3d_free(jump as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn free_ir_load(mut load: *mut hlsl_ir_load) {
    hlsl_deref_cleanup(&raw mut (*load).src);
    vkd3d_free(load as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn free_ir_loop(mut r#loop: *mut hlsl_ir_loop) {
    hlsl_block_cleanup(&raw mut (*r#loop).iter);
    hlsl_block_cleanup(&raw mut (*r#loop).body);
    hlsl_src_remove(&raw mut (*r#loop).unroll_limit);
    vkd3d_free(r#loop as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn free_ir_resource_load(mut load: *mut hlsl_ir_resource_load) {
    hlsl_deref_cleanup(&raw mut (*load).sampler);
    hlsl_deref_cleanup(&raw mut (*load).resource);
    hlsl_src_remove(&raw mut (*load).byte_offset);
    hlsl_src_remove(&raw mut (*load).coords);
    hlsl_src_remove(&raw mut (*load).lod);
    hlsl_src_remove(&raw mut (*load).ddx);
    hlsl_src_remove(&raw mut (*load).ddy);
    hlsl_src_remove(&raw mut (*load).cmp);
    hlsl_src_remove(&raw mut (*load).texel_offset);
    hlsl_src_remove(&raw mut (*load).sample_index);
    vkd3d_free(load as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn free_ir_string_constant(mut string: *mut hlsl_ir_string_constant) {
    vkd3d_free((*string).string as *mut ::core::ffi::c_void);
    vkd3d_free(string as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn free_ir_resource_store(mut store: *mut hlsl_ir_resource_store) {
    hlsl_deref_cleanup(&raw mut (*store).resource);
    hlsl_src_remove(&raw mut (*store).byte_offset);
    hlsl_src_remove(&raw mut (*store).coords);
    hlsl_src_remove(&raw mut (*store).value);
    vkd3d_free(store as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn free_ir_store(mut store: *mut hlsl_ir_store) {
    hlsl_src_remove(&raw mut (*store).rhs);
    hlsl_deref_cleanup(&raw mut (*store).lhs);
    vkd3d_free(store as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn free_ir_swizzle(mut swizzle: *mut hlsl_ir_swizzle) {
    hlsl_src_remove(&raw mut (*swizzle).val);
    vkd3d_free(swizzle as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn free_ir_switch(mut s: *mut hlsl_ir_switch) {
    hlsl_src_remove(&raw mut (*s).selector);
    hlsl_cleanup_ir_switch_cases(&raw mut (*s).cases);
    vkd3d_free(s as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn free_ir_index(mut index: *mut hlsl_ir_index) {
    hlsl_src_remove(&raw mut (*index).val);
    hlsl_src_remove(&raw mut (*index).idx);
    vkd3d_free(index as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn free_ir_interlocked(mut interlocked: *mut hlsl_ir_interlocked) {
    hlsl_deref_cleanup(&raw mut (*interlocked).dst);
    hlsl_src_remove(&raw mut (*interlocked).coords);
    hlsl_src_remove(&raw mut (*interlocked).cmp_value);
    hlsl_src_remove(&raw mut (*interlocked).value);
    vkd3d_free(interlocked as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn free_ir_sync(mut sync: *mut hlsl_ir_sync) {
    vkd3d_free(sync as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn free_ir_compile(mut compile: *mut hlsl_ir_compile) {
    hlsl_block_cleanup(&raw mut (*compile).initializers);
    let mut i: size_t = 0 as size_t;
    while i < (*compile).output.count as size_t {
        vkd3d_free((*compile).output.decls[i] as *mut ::core::ffi::c_void);
        i = i.wrapping_add(1);
    }
    vkd3d_free(compile as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn free_ir_sampler_state(
    mut sampler_state: *mut hlsl_ir_sampler_state,
) {
    if !(*sampler_state).state_block.is_null() {
        hlsl_free_state_block((*sampler_state).state_block);
    }
    vkd3d_free(sampler_state as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn free_ir_stateblock_constant(
    mut constant: *mut hlsl_ir_stateblock_constant,
) {
    vkd3d_free((*constant).name as *mut ::core::ffi::c_void);
    vkd3d_free(constant as *mut ::core::ffi::c_void);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_free_instr(mut node: *mut hlsl_ir_node) {
    if list_empty(&raw mut (*node).uses) == 0 {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_free_instr\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"list_empty(&node->uses)\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    match (*node).r#type {
        hlsl_ir_node_type::HLSL_IR_CALL => {
            free_ir_call(hlsl_ir_call(node));
        }
        hlsl_ir_node_type::HLSL_IR_CONSTANT => {
            free_ir_constant(hlsl_ir_constant(node));
        }
        hlsl_ir_node_type::HLSL_IR_EXPR => {
            free_ir_expr(hlsl_ir_expr(node));
        }
        hlsl_ir_node_type::HLSL_IR_IF => {
            free_ir_if(hlsl_ir_if(node));
        }
        hlsl_ir_node_type::HLSL_IR_INDEX => {
            free_ir_index(hlsl_ir_index(node));
        }
        hlsl_ir_node_type::HLSL_IR_JUMP => {
            free_ir_jump(hlsl_ir_jump(node));
        }
        hlsl_ir_node_type::HLSL_IR_LOAD => {
            free_ir_load(hlsl_ir_load(node));
        }
        hlsl_ir_node_type::HLSL_IR_LOOP => {
            free_ir_loop(hlsl_ir_loop(node));
        }
        hlsl_ir_node_type::HLSL_IR_RESOURCE_LOAD => {
            free_ir_resource_load(hlsl_ir_resource_load(node));
        }
        hlsl_ir_node_type::HLSL_IR_STRING_CONSTANT => {
            free_ir_string_constant(hlsl_ir_string_constant(node));
        }
        hlsl_ir_node_type::HLSL_IR_RESOURCE_STORE => {
            free_ir_resource_store(hlsl_ir_resource_store(node));
        }
        hlsl_ir_node_type::HLSL_IR_STORE => {
            free_ir_store(hlsl_ir_store(node));
        }
        hlsl_ir_node_type::HLSL_IR_SWIZZLE => {
            free_ir_swizzle(hlsl_ir_swizzle(node));
        }
        hlsl_ir_node_type::HLSL_IR_SWITCH => {
            free_ir_switch(hlsl_ir_switch(node));
        }
        hlsl_ir_node_type::HLSL_IR_INTERLOCKED => {
            free_ir_interlocked(hlsl_ir_interlocked(node));
        }
        hlsl_ir_node_type::HLSL_IR_SYNC => {
            free_ir_sync(hlsl_ir_sync(node));
        }
        hlsl_ir_node_type::HLSL_IR_COMPILE => {
            free_ir_compile(hlsl_ir_compile(node));
        }
        hlsl_ir_node_type::HLSL_IR_SAMPLER_STATE => {
            free_ir_sampler_state(hlsl_ir_sampler_state(node));
        }
        hlsl_ir_node_type::HLSL_IR_STATEBLOCK_CONSTANT => {
            free_ir_stateblock_constant(hlsl_ir_stateblock_constant(node));
        }
        _ => {}
    };
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_free_attribute(mut attr: *mut hlsl_attribute) {
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < (*attr).args_count {
        hlsl_src_remove((&raw mut (*attr).args as *mut hlsl_src).offset(i as isize));
        i = i.wrapping_add(1);
    }
    hlsl_block_cleanup(&raw mut (*attr).instrs);
    vkd3d_free((*attr).name as *mut ::core::ffi::c_void);
    vkd3d_free(attr as *mut ::core::ffi::c_void);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_cleanup_semantic(mut semantic: *mut hlsl_semantic) {
    vkd3d_free((*semantic).name as *mut ::core::ffi::c_void);
    vkd3d_free((*semantic).raw_name as *mut ::core::ffi::c_void);
    memset(
        semantic as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<hlsl_semantic>(),
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_clone_semantic(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_semantic,
    mut src: *const hlsl_semantic,
) -> bool {
    *dst = *src;
    (*dst).raw_name = ::core::ptr::null::<::core::ffi::c_char>();
    (*dst).name = (*dst).raw_name;
    if !(*src).name.is_null()
        && {
            (*dst).name = hlsl_strdup(ctx, (*src).name);
            (*dst).name.is_null()
        }
    {
        return r#false != 0;
    }
    if !(*src).raw_name.is_null()
        && {
            (*dst).raw_name = hlsl_strdup(ctx, (*src).raw_name);
            (*dst).raw_name.is_null()
        }
    {
        hlsl_cleanup_semantic(dst);
        return r#false != 0;
    }
    return r#true != 0;
}
unsafe extern "C" fn free_function_decl(mut decl: *mut hlsl_ir_function_decl) {
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < (*decl).attr_count {
        hlsl_free_attribute(
            *(*decl).attrs.offset(i as isize) as *mut ::core::ffi::c_void
                as *mut hlsl_attribute,
        );
        i = i.wrapping_add(1);
    }
    vkd3d_free((*decl).attrs as *mut ::core::ffi::c_void);
    hlsl_func_parameters_cleanup(&raw mut (*decl).parameters);
    hlsl_block_cleanup(&raw mut (*decl).body);
    vkd3d_free(decl as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn free_function(mut func: *mut hlsl_ir_function) {
    let mut decl: *mut hlsl_ir_function_decl = ::core::ptr::null_mut::<
        hlsl_ir_function_decl,
    >();
    let mut next: *mut hlsl_ir_function_decl = ::core::ptr::null_mut::<
        hlsl_ir_function_decl,
    >();
    decl = ((*func).overloads.next as *mut ::core::ffi::c_char)
        .offset(-(32 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_function_decl;
    next = ((*decl).entry.next as *mut ::core::ffi::c_char)
        .offset(-(32 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_function_decl;
    while &raw mut (*decl).entry != &raw mut (*func).overloads {
        free_function_decl(decl);
        decl = next;
        next = ((*decl).entry.next as *mut ::core::ffi::c_char)
            .offset(-(32 as ::core::ffi::c_ulong as isize))
            as *mut hlsl_ir_function_decl;
    }
    vkd3d_free((*func).name as *mut ::core::ffi::c_void);
    vkd3d_free(func as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn free_function_rb(
    mut entry: *mut rb_entry,
    mut context: *mut ::core::ffi::c_void,
) {
    free_function(
        (entry as *mut ::core::ffi::c_char).offset(-(0 as ::core::ffi::c_ulong as isize))
            as *mut hlsl_ir_function,
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_add_function(
    mut ctx: *mut hlsl_ctx,
    mut name: *mut ::core::ffi::c_char,
    mut decl: *mut hlsl_ir_function_decl,
) {
    let mut func: *mut hlsl_ir_function = ::core::ptr::null_mut::<hlsl_ir_function>();
    let mut func_entry: *mut rb_entry = ::core::ptr::null_mut::<rb_entry>();
    if !(*ctx).internal_func_name.is_null() {
        let mut internal_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
            ::core::ffi::c_char,
        >();
        internal_name = hlsl_strdup(ctx, (*ctx).internal_func_name);
        if internal_name.is_null() {
            return;
        }
        vkd3d_free(name as *mut ::core::ffi::c_void);
        name = internal_name;
    }
    func_entry = rb_get(&raw mut (*ctx).functions, name as *const ::core::ffi::c_void);
    if !func_entry.is_null() {
        func = (func_entry as *mut ::core::ffi::c_char)
            .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_function;
        (*decl).func = func;
        list_add_tail(&raw mut (*func).overloads, &raw mut (*decl).entry);
        vkd3d_free(name as *mut ::core::ffi::c_void);
        return;
    }
    func = hlsl_alloc(ctx, ::core::mem::size_of::<hlsl_ir_function>())
        as *mut hlsl_ir_function;
    (*func).name = name;
    list_init(&raw mut (*func).overloads);
    (*decl).func = func;
    list_add_tail(&raw mut (*func).overloads, &raw mut (*decl).entry);
    rb_put(
        &raw mut (*ctx).functions,
        (*func).name as *const ::core::ffi::c_void,
        &raw mut (*func).entry,
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_map_swizzle(
    mut swizzle: uint32_t,
    mut writemask: ::core::ffi::c_uint,
) -> uint32_t {
    let mut src_component: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut ret: uint32_t = 0 as uint32_t;
    if swizzle
        == ((vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0
            as ::core::ffi::c_int)
            << (8 as ::core::ffi::c_uint).wrapping_mul(0 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(1 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(2 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(3 as ::core::ffi::c_uint))
            as uint32_t
        || swizzle
            == ((vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Y.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(0 as ::core::ffi::c_uint)
                | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Y.0
                    as ::core::ffi::c_int)
                    << (8 as ::core::ffi::c_uint).wrapping_mul(1 as ::core::ffi::c_uint)
                | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Y.0
                    as ::core::ffi::c_int)
                    << (8 as ::core::ffi::c_uint).wrapping_mul(2 as ::core::ffi::c_uint)
                | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Y.0
                    as ::core::ffi::c_int)
                    << (8 as ::core::ffi::c_uint).wrapping_mul(3 as ::core::ffi::c_uint))
                as uint32_t
        || swizzle
            == ((vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Z.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(0 as ::core::ffi::c_uint)
                | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Z.0
                    as ::core::ffi::c_int)
                    << (8 as ::core::ffi::c_uint).wrapping_mul(1 as ::core::ffi::c_uint)
                | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Z.0
                    as ::core::ffi::c_int)
                    << (8 as ::core::ffi::c_uint).wrapping_mul(2 as ::core::ffi::c_uint)
                | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Z.0
                    as ::core::ffi::c_int)
                    << (8 as ::core::ffi::c_uint).wrapping_mul(3 as ::core::ffi::c_uint))
                as uint32_t
        || swizzle
            == ((vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_W.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(0 as ::core::ffi::c_uint)
                | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_W.0
                    as ::core::ffi::c_int)
                    << (8 as ::core::ffi::c_uint).wrapping_mul(1 as ::core::ffi::c_uint)
                | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_W.0
                    as ::core::ffi::c_int)
                    << (8 as ::core::ffi::c_uint).wrapping_mul(2 as ::core::ffi::c_uint)
                | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_W.0
                    as ::core::ffi::c_int)
                    << (8 as ::core::ffi::c_uint).wrapping_mul(3 as ::core::ffi::c_uint))
                as uint32_t
    {
        return swizzle;
    }
    let mut dst_component: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while dst_component < 4 as ::core::ffi::c_uint {
        if writemask
            & ((1 as ::core::ffi::c_int) << dst_component) as ::core::ffi::c_uint != 0
        {
            let c2rust_fresh16 = src_component;
            src_component = src_component.wrapping_add(1);
            hlsl_swizzle_set_component(
                &raw mut ret,
                dst_component,
                hlsl_swizzle_get_component(swizzle, c2rust_fresh16),
            );
        }
        dst_component = dst_component.wrapping_add(1);
    }
    return ret;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_swizzle_from_writemask(
    mut writemask: ::core::ffi::c_uint,
) -> uint32_t {
    return swizzles[(writemask & 0xf as ::core::ffi::c_uint) as usize] as uint32_t;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_combine_writemasks(
    mut first: ::core::ffi::c_uint,
    mut second: ::core::ffi::c_uint,
) -> ::core::ffi::c_uint {
    let mut ret: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    i = 0 as ::core::ffi::c_uint;
    while i < 4 as ::core::ffi::c_uint {
        if first & ((1 as ::core::ffi::c_int) << i) as ::core::ffi::c_uint != 0 {
            let c2rust_fresh15 = j;
            j = j.wrapping_add(1);
            if second
                & ((1 as ::core::ffi::c_int) << c2rust_fresh15) as ::core::ffi::c_uint
                != 0
            {
                ret |= ((1 as ::core::ffi::c_int) << i) as ::core::ffi::c_uint;
            }
        }
        i = i.wrapping_add(1);
    }
    return ret;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_combine_swizzles(
    mut first: uint32_t,
    mut second: uint32_t,
    mut dim: ::core::ffi::c_uint,
) -> uint32_t {
    let mut ret: uint32_t = 0 as uint32_t;
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < dim {
        let mut s: ::core::ffi::c_uint = hlsl_swizzle_get_component(second, i);
        hlsl_swizzle_set_component(
            &raw mut ret,
            i,
            hlsl_swizzle_get_component(first, s),
        );
        i = i.wrapping_add(1);
    }
    return ret;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_get_target_info(
    mut target: *const ::core::ffi::c_char,
) -> *const hlsl_profile_info {
    let mut i: ::core::ffi::c_uint = 0;
    static mut profiles: [hlsl_profile_info; 66] = [
        hlsl_profile_info {
            name: b"cs_4_0\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_COMPUTE,
            major_version: 4 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"cs_4_1\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_COMPUTE,
            major_version: 4 as ::core::ffi::c_uint,
            minor_version: 1 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"cs_5_0\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_COMPUTE,
            major_version: 5 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"cs_5_1\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_COMPUTE,
            major_version: 5 as ::core::ffi::c_uint,
            minor_version: 1 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"ds_5_0\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_DOMAIN,
            major_version: 5 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"ds_5_1\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_DOMAIN,
            major_version: 5 as ::core::ffi::c_uint,
            minor_version: 1 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"fx_2_0\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_EFFECT,
            major_version: 2 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"fx_4_0\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_EFFECT,
            major_version: 4 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"fx_4_1\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_EFFECT,
            major_version: 4 as ::core::ffi::c_uint,
            minor_version: 1 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"fx_5_0\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_EFFECT,
            major_version: 5 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"gs_4_0\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_GEOMETRY,
            major_version: 4 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"gs_4_1\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_GEOMETRY,
            major_version: 4 as ::core::ffi::c_uint,
            minor_version: 1 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"gs_5_0\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_GEOMETRY,
            major_version: 5 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"gs_5_1\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_GEOMETRY,
            major_version: 5 as ::core::ffi::c_uint,
            minor_version: 1 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"hs_5_0\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_HULL,
            major_version: 5 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"hs_5_1\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_HULL,
            major_version: 5 as ::core::ffi::c_uint,
            minor_version: 1 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"ps.1.0\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 1 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"ps.1.1\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 1 as ::core::ffi::c_uint,
            minor_version: 1 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"ps.1.2\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 1 as ::core::ffi::c_uint,
            minor_version: 2 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"ps.1.3\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 1 as ::core::ffi::c_uint,
            minor_version: 3 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"ps.1.4\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 1 as ::core::ffi::c_uint,
            minor_version: 4 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"ps.2.0\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 2 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"ps.2.a\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 2 as ::core::ffi::c_uint,
            minor_version: 1 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"ps.2.b\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 2 as ::core::ffi::c_uint,
            minor_version: 2 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"ps.2.sw\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 2 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#true != 0,
        },
        hlsl_profile_info {
            name: b"ps.3.0\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 3 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"ps_1_0\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 1 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"ps_1_1\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 1 as ::core::ffi::c_uint,
            minor_version: 1 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"ps_1_2\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 1 as ::core::ffi::c_uint,
            minor_version: 2 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"ps_1_3\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 1 as ::core::ffi::c_uint,
            minor_version: 3 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"ps_1_4\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 1 as ::core::ffi::c_uint,
            minor_version: 4 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"ps_2_0\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 2 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"ps_2_a\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 2 as ::core::ffi::c_uint,
            minor_version: 1 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"ps_2_b\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 2 as ::core::ffi::c_uint,
            minor_version: 2 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"ps_2_sw\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 2 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#true != 0,
        },
        hlsl_profile_info {
            name: b"ps_3_0\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 3 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"ps_3_sw\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 3 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#true != 0,
        },
        hlsl_profile_info {
            name: b"ps_4_0\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 4 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"ps_4_0_level_9_0\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 4 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 9 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"ps_4_0_level_9_1\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 4 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 9 as ::core::ffi::c_uint,
            minor_level: 1 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"ps_4_0_level_9_3\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 4 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 9 as ::core::ffi::c_uint,
            minor_level: 3 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"ps_4_1\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 4 as ::core::ffi::c_uint,
            minor_version: 1 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"ps_5_0\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 5 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"ps_5_1\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 5 as ::core::ffi::c_uint,
            minor_version: 1 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"tx_1_0\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_TEXTURE,
            major_version: 1 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"vs.1.0\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            major_version: 1 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"vs.1.1\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            major_version: 1 as ::core::ffi::c_uint,
            minor_version: 1 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"vs.2.0\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            major_version: 2 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"vs.2.a\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            major_version: 2 as ::core::ffi::c_uint,
            minor_version: 1 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"vs.2.sw\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            major_version: 2 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#true != 0,
        },
        hlsl_profile_info {
            name: b"vs.3.0\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            major_version: 3 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"vs.3.sw\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            major_version: 3 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#true != 0,
        },
        hlsl_profile_info {
            name: b"vs_1_0\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            major_version: 1 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"vs_1_1\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            major_version: 1 as ::core::ffi::c_uint,
            minor_version: 1 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"vs_2_0\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            major_version: 2 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"vs_2_a\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            major_version: 2 as ::core::ffi::c_uint,
            minor_version: 1 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"vs_2_sw\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            major_version: 2 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#true != 0,
        },
        hlsl_profile_info {
            name: b"vs_3_0\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            major_version: 3 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"vs_3_sw\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            major_version: 3 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#true != 0,
        },
        hlsl_profile_info {
            name: b"vs_4_0\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            major_version: 4 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"vs_4_0_level_9_0\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            major_version: 4 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 9 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"vs_4_0_level_9_1\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            major_version: 4 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 9 as ::core::ffi::c_uint,
            minor_level: 1 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"vs_4_0_level_9_3\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            major_version: 4 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 9 as ::core::ffi::c_uint,
            minor_level: 3 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"vs_4_1\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            major_version: 4 as ::core::ffi::c_uint,
            minor_version: 1 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"vs_5_0\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            major_version: 5 as ::core::ffi::c_uint,
            minor_version: 0 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
        hlsl_profile_info {
            name: b"vs_5_1\0".as_ptr() as *const ::core::ffi::c_char,
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            major_version: 5 as ::core::ffi::c_uint,
            minor_version: 1 as ::core::ffi::c_uint,
            major_level: 0 as ::core::ffi::c_uint,
            minor_level: 0 as ::core::ffi::c_uint,
            software: r#false != 0,
        },
    ];
    i = 0 as ::core::ffi::c_uint;
    while (i as usize)
        < ::core::mem::size_of::<[hlsl_profile_info; 66]>()
            .wrapping_div(::core::mem::size_of::<hlsl_profile_info>())
    {
        if strcmp(target, profiles[i as usize].name) == 0 {
            return (&raw const profiles as *const hlsl_profile_info).offset(i as isize);
        }
        i = i.wrapping_add(1);
    }
    return ::core::ptr::null::<hlsl_profile_info>();
}
unsafe extern "C" fn compare_function_rb(
    mut key: *const ::core::ffi::c_void,
    mut entry: *const rb_entry,
) -> ::core::ffi::c_int {
    let mut name: *const ::core::ffi::c_char = key as *const ::core::ffi::c_char;
    let mut func: *const hlsl_ir_function = (entry as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulong as isize)) as *const hlsl_ir_function;
    return strcmp(name, (*func).name);
}
unsafe extern "C" fn declare_predefined_types(mut ctx: *mut hlsl_ctx) {
    let mut name: *mut vkd3d_string_buffer = ::core::ptr::null_mut::<
        vkd3d_string_buffer,
    >();
    let mut x: ::core::ffi::c_uint = 0;
    let mut y: ::core::ffi::c_uint = 0;
    let mut bt: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut v: ::core::ffi::c_uint = 0;
    let mut r#type: *mut hlsl_type = ::core::ptr::null_mut::<hlsl_type>();
    static mut names: [*const ::core::ffi::c_char; 7] = [
        b"float\0".as_ptr() as *const ::core::ffi::c_char,
        b"half\0".as_ptr() as *const ::core::ffi::c_char,
        b"double\0".as_ptr() as *const ::core::ffi::c_char,
        b"int\0".as_ptr() as *const ::core::ffi::c_char,
        b"uint\0".as_ptr() as *const ::core::ffi::c_char,
        b"min16uint\0".as_ptr() as *const ::core::ffi::c_char,
        b"bool\0".as_ptr() as *const ::core::ffi::c_char,
    ];
    static mut variants_float: [*const ::core::ffi::c_char; 2] = [
        b"min10float\0".as_ptr() as *const ::core::ffi::c_char,
        b"min16float\0".as_ptr() as *const ::core::ffi::c_char,
    ];
    static mut variants_int: [*const ::core::ffi::c_char; 2] = [
        b"min12int\0".as_ptr() as *const ::core::ffi::c_char,
        b"min16int\0".as_ptr() as *const ::core::ffi::c_char,
    ];
    static mut sampler_names: [*const ::core::ffi::c_char; 6] = [
        b"sampler\0".as_ptr() as *const ::core::ffi::c_char,
        b"SamplerComparisonState\0".as_ptr() as *const ::core::ffi::c_char,
        b"sampler1D\0".as_ptr() as *const ::core::ffi::c_char,
        b"sampler2D\0".as_ptr() as *const ::core::ffi::c_char,
        b"sampler3D\0".as_ptr() as *const ::core::ffi::c_char,
        b"samplerCUBE\0".as_ptr() as *const ::core::ffi::c_char,
    ];
    static mut effect_types: [C2Rust_Unnamed_14; 3] = unsafe {
        [
            C2Rust_Unnamed_14 {
                name: ::core::mem::transmute::<
                    [u8; 20],
                    [::core::ffi::c_char; 20],
                >(*b"dword\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                class: hlsl_type_class::HLSL_CLASS_SCALAR,
                base_type: hlsl_base_type::HLSL_TYPE_UINT,
                dimx: 1 as ::core::ffi::c_uint,
                dimy: 1 as ::core::ffi::c_uint,
            },
            C2Rust_Unnamed_14 {
                name: ::core::mem::transmute::<
                    [u8; 20],
                    [::core::ffi::c_char; 20],
                >(*b"vector\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                class: hlsl_type_class::HLSL_CLASS_VECTOR,
                base_type: hlsl_base_type::HLSL_TYPE_FLOAT,
                dimx: 4 as ::core::ffi::c_uint,
                dimy: 1 as ::core::ffi::c_uint,
            },
            C2Rust_Unnamed_14 {
                name: ::core::mem::transmute::<
                    [u8; 20],
                    [::core::ffi::c_char; 20],
                >(*b"matrix\0\0\0\0\0\0\0\0\0\0\0\0\0\0"),
                class: hlsl_type_class::HLSL_CLASS_MATRIX,
                base_type: hlsl_base_type::HLSL_TYPE_FLOAT,
                dimx: 4 as ::core::ffi::c_uint,
                dimy: 4 as ::core::ffi::c_uint,
            },
        ]
    };
    static mut technique_types: [C2Rust_Unnamed_13; 3] = [
        C2Rust_Unnamed_13 {
            name: b"technique\0".as_ptr() as *const ::core::ffi::c_char,
            version: 9 as ::core::ffi::c_uint,
        },
        C2Rust_Unnamed_13 {
            name: b"technique10\0".as_ptr() as *const ::core::ffi::c_char,
            version: 10 as ::core::ffi::c_uint,
        },
        C2Rust_Unnamed_13 {
            name: b"technique11\0".as_ptr() as *const ::core::ffi::c_char,
            version: 11 as ::core::ffi::c_uint,
        },
    ];
    name = hlsl_get_string_buffer(ctx);
    if name.is_null() {
        return;
    }
    bt = 0 as ::core::ffi::c_uint;
    while bt <= hlsl_base_type::HLSL_TYPE_LAST_SCALAR.0 {
        y = 1 as ::core::ffi::c_uint;
        while y <= 4 as ::core::ffi::c_uint {
            x = 1 as ::core::ffi::c_uint;
            while x <= 4 as ::core::ffi::c_uint {
                vkd3d_string_buffer_clear(name);
                vkd3d_string_buffer_printf(
                    name,
                    b"%s%ux%u\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (names[bt as usize]) as *const ::core::ffi::c_void,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            integer: (y) as u32 as u64,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            integer: (x) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
                r#type = hlsl_new_type(
                    ctx,
                    (*name).buffer,
                    hlsl_type_class::HLSL_CLASS_MATRIX,
                    hlsl_base_type(bt),
                    x,
                    y,
                );
                hlsl_scope_add_type((*ctx).globals, r#type);
                (*ctx)
                    .builtin_types
                    .matrix[bt
                    as usize][x.wrapping_sub(1 as ::core::ffi::c_uint)
                    as usize][y.wrapping_sub(1 as ::core::ffi::c_uint) as usize] = r#type;
                if y == 1 as ::core::ffi::c_uint {
                    vkd3d_string_buffer_clear(name);
                    vkd3d_string_buffer_printf(
                        name,
                        b"%s%u\0".as_ptr() as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                pointer: (names[bt as usize]) as *const ::core::ffi::c_void,
                            },
                            crate::c2rust_stable_varargs::Slot {
                                integer: (x) as u32 as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                    r#type = hlsl_new_type(
                        ctx,
                        (*name).buffer,
                        hlsl_type_class::HLSL_CLASS_VECTOR,
                        hlsl_base_type(bt),
                        x,
                        y,
                    );
                    hlsl_scope_add_type((*ctx).globals, r#type);
                    (*ctx)
                        .builtin_types
                        .vector[bt
                        as usize][x.wrapping_sub(1 as ::core::ffi::c_uint) as usize] = r#type;
                    if x == 1 as ::core::ffi::c_uint {
                        vkd3d_string_buffer_clear(name);
                        vkd3d_string_buffer_printf(
                            name,
                            b"%s\0".as_ptr() as *const ::core::ffi::c_char,
                            [
                                crate::c2rust_stable_varargs::Slot {
                                    pointer: (names[bt as usize]) as *const ::core::ffi::c_void,
                                },
                            ]
                                .as_ptr(),
                        );
                        r#type = hlsl_new_type(
                            ctx,
                            (*name).buffer,
                            hlsl_type_class::HLSL_CLASS_SCALAR,
                            hlsl_base_type(bt),
                            x,
                            y,
                        );
                        hlsl_scope_add_type((*ctx).globals, r#type);
                        (*ctx).builtin_types.scalar[bt as usize] = r#type;
                    }
                }
                x = x.wrapping_add(1);
            }
            y = y.wrapping_add(1);
        }
        bt = bt.wrapping_add(1);
    }
    bt = 0 as ::core::ffi::c_uint;
    while bt <= hlsl_base_type::HLSL_TYPE_LAST_SCALAR.0 {
        let mut variants: *const *const ::core::ffi::c_char = ::core::ptr::null::<
            *const ::core::ffi::c_char,
        >();
        let mut n_variants: ::core::ffi::c_uint = 0;
        match bt {
            0 => {
                variants = &raw const variants_float
                    as *const *const ::core::ffi::c_char;
                n_variants = ::core::mem::size_of::<[*const ::core::ffi::c_char; 2]>()
                    .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>())
                    as ::core::ffi::c_uint;
            }
            3 => {
                variants = &raw const variants_int as *const *const ::core::ffi::c_char;
                n_variants = ::core::mem::size_of::<[*const ::core::ffi::c_char; 2]>()
                    .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>())
                    as ::core::ffi::c_uint;
            }
            _ => {
                n_variants = 0 as ::core::ffi::c_uint;
                variants = ::core::ptr::null::<*const ::core::ffi::c_char>();
            }
        }
        v = 0 as ::core::ffi::c_uint;
        while v < n_variants {
            y = 1 as ::core::ffi::c_uint;
            while y <= 4 as ::core::ffi::c_uint {
                x = 1 as ::core::ffi::c_uint;
                while x <= 4 as ::core::ffi::c_uint {
                    vkd3d_string_buffer_clear(name);
                    vkd3d_string_buffer_printf(
                        name,
                        b"%s%ux%u\0".as_ptr() as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                pointer: (*variants.offset(v as isize))
                                    as *const ::core::ffi::c_void,
                            },
                            crate::c2rust_stable_varargs::Slot {
                                integer: (y) as u32 as u64,
                            },
                            crate::c2rust_stable_varargs::Slot {
                                integer: (x) as u32 as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                    r#type = hlsl_new_type(
                        ctx,
                        (*name).buffer,
                        hlsl_type_class::HLSL_CLASS_MATRIX,
                        hlsl_base_type(bt),
                        x,
                        y,
                    );
                    (*crate::required(r#type)).set_is_minimum_precision(1 as uint32_t as uint32_t);
                    hlsl_scope_add_type((*ctx).globals, r#type);
                    if y == 1 as ::core::ffi::c_uint {
                        vkd3d_string_buffer_clear(name);
                        vkd3d_string_buffer_printf(
                            name,
                            b"%s%u\0".as_ptr() as *const ::core::ffi::c_char,
                            [
                                crate::c2rust_stable_varargs::Slot {
                                    pointer: (*variants.offset(v as isize))
                                        as *const ::core::ffi::c_void,
                                },
                                crate::c2rust_stable_varargs::Slot {
                                    integer: (x) as u32 as u64,
                                },
                            ]
                                .as_ptr(),
                        );
                        r#type = hlsl_new_type(
                            ctx,
                            (*name).buffer,
                            hlsl_type_class::HLSL_CLASS_VECTOR,
                            hlsl_base_type(bt),
                            x,
                            y,
                        );
                        (*crate::required(r#type)).set_is_minimum_precision(1 as uint32_t as uint32_t);
                        hlsl_scope_add_type((*ctx).globals, r#type);
                        if x == 1 as ::core::ffi::c_uint {
                            vkd3d_string_buffer_clear(name);
                            vkd3d_string_buffer_printf(
                                name,
                                b"%s\0".as_ptr() as *const ::core::ffi::c_char,
                                [
                                    crate::c2rust_stable_varargs::Slot {
                                        pointer: (*variants.offset(v as isize))
                                            as *const ::core::ffi::c_void,
                                    },
                                ]
                                    .as_ptr(),
                            );
                            r#type = hlsl_new_type(
                                ctx,
                                (*name).buffer,
                                hlsl_type_class::HLSL_CLASS_SCALAR,
                                hlsl_base_type(bt),
                                x,
                                y,
                            );
                            (*crate::required(r#type))
                                .set_is_minimum_precision(1 as uint32_t as uint32_t);
                            hlsl_scope_add_type((*ctx).globals, r#type);
                        }
                    }
                    x = x.wrapping_add(1);
                }
                y = y.wrapping_add(1);
            }
            v = v.wrapping_add(1);
        }
        bt = bt.wrapping_add(1);
    }
    bt = 0 as ::core::ffi::c_uint;
    while bt <= hlsl_sampler_dim::HLSL_SAMPLER_DIM_LAST_SAMPLER.0 {
        r#type = hlsl_new_simple_type(
            ctx,
            sampler_names[bt as usize],
            hlsl_type_class::HLSL_CLASS_SAMPLER,
        );
        (*crate::required(r#type)).sampler_dim = hlsl_sampler_dim(bt);
        (*ctx).builtin_types.sampler[bt as usize] = r#type;
        bt = bt.wrapping_add(1);
    }
    (*ctx).builtin_types.Void = hlsl_new_simple_type(
        ctx,
        b"void\0".as_ptr() as *const ::core::ffi::c_char,
        hlsl_type_class::HLSL_CLASS_VOID,
    );
    (*ctx).builtin_types.null = hlsl_new_simple_type(
        ctx,
        b"NULL\0".as_ptr() as *const ::core::ffi::c_char,
        hlsl_type_class::HLSL_CLASS_NULL,
    );
    (*ctx).builtin_types.string = hlsl_new_simple_type(
        ctx,
        b"string\0".as_ptr() as *const ::core::ffi::c_char,
        hlsl_type_class::HLSL_CLASS_STRING,
    );
    (*ctx).builtin_types.error = hlsl_new_simple_type(
        ctx,
        b"<error type>\0".as_ptr() as *const ::core::ffi::c_char,
        hlsl_type_class::HLSL_CLASS_ERROR,
    );
    hlsl_scope_add_type((*ctx).globals, (*ctx).builtin_types.string);
    hlsl_scope_add_type(
        (*ctx).globals,
        hlsl_new_simple_type(
            ctx,
            b"DepthStencilView\0".as_ptr() as *const ::core::ffi::c_char,
            hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_VIEW,
        ),
    );
    hlsl_scope_add_type(
        (*ctx).globals,
        hlsl_new_simple_type(
            ctx,
            b"DepthStencilState\0".as_ptr() as *const ::core::ffi::c_char,
            hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_STATE,
        ),
    );
    hlsl_scope_add_type(
        (*ctx).globals,
        hlsl_new_simple_type(
            ctx,
            b"fxgroup\0".as_ptr() as *const ::core::ffi::c_char,
            hlsl_type_class::HLSL_CLASS_EFFECT_GROUP,
        ),
    );
    hlsl_scope_add_type(
        (*ctx).globals,
        hlsl_new_simple_type(
            ctx,
            b"pass\0".as_ptr() as *const ::core::ffi::c_char,
            hlsl_type_class::HLSL_CLASS_PASS,
        ),
    );
    hlsl_scope_add_type(
        (*ctx).globals,
        hlsl_new_simple_type(
            ctx,
            b"pixelshader\0".as_ptr() as *const ::core::ffi::c_char,
            hlsl_type_class::HLSL_CLASS_PIXEL_SHADER,
        ),
    );
    hlsl_scope_add_type(
        (*ctx).globals,
        hlsl_new_simple_type(
            ctx,
            b"RasterizerState\0".as_ptr() as *const ::core::ffi::c_char,
            hlsl_type_class::HLSL_CLASS_RASTERIZER_STATE,
        ),
    );
    hlsl_scope_add_type(
        (*ctx).globals,
        hlsl_new_simple_type(
            ctx,
            b"RenderTargetView\0".as_ptr() as *const ::core::ffi::c_char,
            hlsl_type_class::HLSL_CLASS_RENDER_TARGET_VIEW,
        ),
    );
    hlsl_scope_add_type(
        (*ctx).globals,
        hlsl_new_simple_type(
            ctx,
            b"texture\0".as_ptr() as *const ::core::ffi::c_char,
            hlsl_type_class::HLSL_CLASS_TEXTURE,
        ),
    );
    hlsl_scope_add_type(
        (*ctx).globals,
        hlsl_new_simple_type(
            ctx,
            b"vertexshader\0".as_ptr() as *const ::core::ffi::c_char,
            hlsl_type_class::HLSL_CLASS_VERTEX_SHADER,
        ),
    );
    hlsl_scope_add_type(
        (*ctx).globals,
        hlsl_new_simple_type(
            ctx,
            b"ComputeShader\0".as_ptr() as *const ::core::ffi::c_char,
            hlsl_type_class::HLSL_CLASS_COMPUTE_SHADER,
        ),
    );
    hlsl_scope_add_type(
        (*ctx).globals,
        hlsl_new_simple_type(
            ctx,
            b"DomainShader\0".as_ptr() as *const ::core::ffi::c_char,
            hlsl_type_class::HLSL_CLASS_DOMAIN_SHADER,
        ),
    );
    hlsl_scope_add_type(
        (*ctx).globals,
        hlsl_new_simple_type(
            ctx,
            b"HullShader\0".as_ptr() as *const ::core::ffi::c_char,
            hlsl_type_class::HLSL_CLASS_HULL_SHADER,
        ),
    );
    hlsl_scope_add_type(
        (*ctx).globals,
        hlsl_new_simple_type(
            ctx,
            b"GeometryShader\0".as_ptr() as *const ::core::ffi::c_char,
            hlsl_type_class::HLSL_CLASS_GEOMETRY_SHADER,
        ),
    );
    hlsl_scope_add_type(
        (*ctx).globals,
        hlsl_new_simple_type(
            ctx,
            b"BlendState\0".as_ptr() as *const ::core::ffi::c_char,
            hlsl_type_class::HLSL_CLASS_BLEND_STATE,
        ),
    );
    i = 0 as ::core::ffi::c_uint;
    while (i as usize)
        < ::core::mem::size_of::<[C2Rust_Unnamed_14; 3]>()
            .wrapping_div(::core::mem::size_of::<C2Rust_Unnamed_14>())
    {
        r#type = hlsl_new_type(
            ctx,
            &raw const (*(&raw const effect_types as *const C2Rust_Unnamed_14)
                .offset(i as isize))
                .name as *const ::core::ffi::c_char,
            effect_types[i as usize].class,
            effect_types[i as usize].base_type,
            effect_types[i as usize].dimx,
            effect_types[i as usize].dimy,
        );
        hlsl_scope_add_type((*ctx).globals, r#type);
        i = i.wrapping_add(1);
    }
    i = 0 as ::core::ffi::c_uint;
    while (i as usize)
        < ::core::mem::size_of::<[C2Rust_Unnamed_13; 3]>()
            .wrapping_div(::core::mem::size_of::<C2Rust_Unnamed_13>())
    {
        r#type = hlsl_new_simple_type(
            ctx,
            technique_types[i as usize].name,
            hlsl_type_class::HLSL_CLASS_TECHNIQUE,
        );
        (*crate::required(r#type)).e.version = technique_types[i as usize].version;
        hlsl_scope_add_type((*ctx).globals, r#type);
        i = i.wrapping_add(1);
    }
    hlsl_release_string_buffer(ctx, name);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_ctx_init_entry_function_attributes(
    mut ctx: *mut hlsl_ctx,
) {
    (*ctx).domain = vkd3d_tessellator_domain::VKD3D_TESSELLATOR_DOMAIN_INVALID;
    (*ctx).output_control_point_count = UINT_MAX;
    (*ctx).output_control_point_type = ::core::ptr::null_mut::<hlsl_type>();
    (*ctx).output_primitive = vkd3d_shader_tessellator_output_primitive(
        0 as ::core::ffi::c_int as ::core::ffi::c_uint,
    );
    (*ctx).partitioning = vkd3d_shader_tessellator_partitioning(
        0 as ::core::ffi::c_int as ::core::ffi::c_uint,
    );
    (*ctx).patch_constant_func = ::core::ptr::null_mut::<hlsl_ir_function_decl>();
    (*ctx).input_control_point_count = UINT_MAX;
    (*ctx).input_control_point_type = ::core::ptr::null_mut::<hlsl_type>();
    (*ctx).input_primitive_param = ::core::ptr::null_mut::<hlsl_ir_var>();
    (*ctx).max_vertex_count = 0 as ::core::ffi::c_uint;
    (*ctx).input_primitive_type = vkd3d_primitive_type::VKD3D_PT_UNDEFINED;
    (*ctx).output_topology_type = vkd3d_primitive_type::VKD3D_PT_UNDEFINED;
    (*ctx).set_found_numthreads(0 as uint32_t as uint32_t);
    memset(
        &raw mut (*ctx).thread_count as *mut uint32_t as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<[uint32_t; 3]>(),
    );
}
unsafe extern "C" fn hlsl_ctx_cleanup_locale(mut ctx: *mut hlsl_ctx) {
    freelocale((*ctx).c_locale);
}
unsafe extern "C" fn hlsl_ctx_init_locale(mut ctx: *mut hlsl_ctx) {
    (*ctx).c_locale = newlocale(
        LC_ALL_MASK,
        b"C\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null_mut::<__locale_struct>(),
    );
}
unsafe extern "C" fn hlsl_ctx_init(
    mut ctx: *mut hlsl_ctx,
    mut source_files: *mut vkd3d_shader_source_list,
    mut compile_info: *const vkd3d_shader_compile_info,
    mut profile: *const hlsl_profile_info,
    mut message_context: *mut vkd3d_shader_message_context,
) -> bool {
    memset(
        ctx as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<hlsl_ctx>(),
    );
    vsir_compile_info_init(&raw mut (*ctx).compile_info, compile_info);
    (*ctx).profile = profile;
    (*ctx).message_context = message_context;
    (*ctx).source_files = source_files;
    if !vkd3d_shader_source_list_append(
        source_files,
        if !(*compile_info).source_name.is_null() {
            (*compile_info).source_name
        } else {
            b"<anonymous>\0".as_ptr() as *const ::core::ffi::c_char
        },
    ) {
        return r#false != 0;
    }
    (*ctx).location.source_name = *(*source_files).sources.offset(0isize);
    (*ctx).location.column = 1 as ::core::ffi::c_uint;
    (*ctx).location.line = (*ctx).location.column;
    vkd3d_string_buffer_cache_init(&raw mut (*ctx).string_buffers);
    hlsl_ctx_init_locale(ctx);
    list_init(&raw mut (*ctx).scopes);
    (*ctx).dummy_scope = hlsl_new_scope(ctx, ::core::ptr::null_mut::<hlsl_scope>());
    if (*ctx).dummy_scope.is_null() {
        hlsl_ctx_cleanup_locale(ctx);
        vkd3d_string_buffer_cache_cleanup(&raw mut (*ctx).string_buffers);
        return r#false != 0;
    }
    hlsl_push_scope(ctx);
    (*ctx).globals = (*ctx).cur_scope;
    list_init(&raw mut (*ctx).types);
    declare_predefined_types(ctx);
    rb_init(
        &raw mut (*ctx).functions,
        Some(
            compare_function_rb
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const rb_entry,
                ) -> ::core::ffi::c_int,
        ),
    );
    hlsl_block_init(&raw mut (*ctx).static_initializers);
    list_init(&raw mut (*ctx).extern_vars);
    list_init(&raw mut (*ctx).buffers);
    (*ctx).globals_buffer = hlsl_new_buffer(
        ctx,
        hlsl_buffer_type::HLSL_BUFFER_CONSTANT,
        hlsl_strdup(ctx, b"$Globals\0".as_ptr() as *const ::core::ffi::c_char),
        0 as uint32_t,
        ::core::ptr::null::<hlsl_reg_reservation>(),
        ::core::ptr::null_mut::<hlsl_scope>(),
        &raw mut (*ctx).location,
    );
    if (*ctx).globals_buffer.is_null() {
        hlsl_ctx_cleanup_locale(ctx);
        return r#false != 0;
    }
    (*ctx).params_buffer = hlsl_new_buffer(
        ctx,
        hlsl_buffer_type::HLSL_BUFFER_CONSTANT,
        hlsl_strdup(ctx, b"$Params\0".as_ptr() as *const ::core::ffi::c_char),
        0 as uint32_t,
        ::core::ptr::null::<hlsl_reg_reservation>(),
        ::core::ptr::null_mut::<hlsl_scope>(),
        &raw mut (*ctx).location,
    );
    if (*ctx).params_buffer.is_null() {
        hlsl_ctx_cleanup_locale(ctx);
        return r#false != 0;
    }
    (*ctx).cur_buffer = (*ctx).globals_buffer;
    if (*ctx).compile_info.matrix_majority.0
        == vkd3d_shader_compile_option_pack_matrix_order::VKD3D_SHADER_COMPILE_OPTION_PACK_MATRIX_ROW_MAJOR
            .0
    {
        (*ctx).matrix_majority = HLSL_MODIFIER_ROW_MAJOR as ::core::ffi::c_uint;
    } else if (*ctx).compile_info.matrix_majority.0
        == vkd3d_shader_compile_option_pack_matrix_order::VKD3D_SHADER_COMPILE_OPTION_PACK_MATRIX_COLUMN_MAJOR
            .0
    {
        (*ctx).matrix_majority = HLSL_MODIFIER_COLUMN_MAJOR as ::core::ffi::c_uint;
    }
    (*ctx).error_instr = hlsl_new_error_expr(ctx);
    if (*ctx).error_instr.is_null() {
        hlsl_ctx_cleanup_locale(ctx);
        return r#false != 0;
    }
    hlsl_block_add_instr(&raw mut (*ctx).static_initializers, (*ctx).error_instr);
    hlsl_ctx_init_entry_function_attributes(ctx);
    return r#true != 0;
}
unsafe extern "C" fn hlsl_ctx_cleanup(mut ctx: *mut hlsl_ctx) {
    let mut buffer: *mut hlsl_buffer = ::core::ptr::null_mut::<hlsl_buffer>();
    let mut next_buffer: *mut hlsl_buffer = ::core::ptr::null_mut::<hlsl_buffer>();
    let mut scope: *mut hlsl_scope = ::core::ptr::null_mut::<hlsl_scope>();
    let mut next_scope: *mut hlsl_scope = ::core::ptr::null_mut::<hlsl_scope>();
    let mut var: *mut hlsl_ir_var = ::core::ptr::null_mut::<hlsl_ir_var>();
    let mut next_var: *mut hlsl_ir_var = ::core::ptr::null_mut::<hlsl_ir_var>();
    let mut r#type: *mut hlsl_type = ::core::ptr::null_mut::<hlsl_type>();
    let mut next_type: *mut hlsl_type = ::core::ptr::null_mut::<hlsl_type>();
    let mut i: ::core::ffi::c_uint = 0;
    vkd3d_string_buffer_cache_cleanup(&raw mut (*ctx).string_buffers);
    rb_destroy(
        &raw mut (*ctx).functions,
        Some(
            free_function_rb
                as unsafe extern "C" fn(*mut rb_entry, *mut ::core::ffi::c_void) -> (),
        ),
        NULL_0,
    );
    scope = ((*ctx).scopes.next as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_scope;
    next_scope = ((*scope).entry.next as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_scope;
    while &raw mut (*scope).entry != &raw mut (*ctx).scopes {
        var = ((*scope).vars.next as *mut ::core::ffi::c_char)
            .offset(-(112 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_var;
        next_var = ((*var).scope_entry.next as *mut ::core::ffi::c_char)
            .offset(-(112 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_var;
        while &raw mut (*var).scope_entry != &raw mut (*scope).vars {
            i = 0 as ::core::ffi::c_uint;
            while i < (*var).state_block_count {
                hlsl_free_state_block(*(*var).state_blocks.offset(i as isize));
                i = i.wrapping_add(1);
            }
            vkd3d_free((*var).state_blocks as *mut ::core::ffi::c_void);
            (*var).state_blocks = ::core::ptr::null_mut::<*mut hlsl_state_block>();
            (*var).state_block_count = 0 as ::core::ffi::c_uint;
            (*var).state_block_capacity = 0 as size_t;
            var = next_var;
            next_var = ((*var).scope_entry.next as *mut ::core::ffi::c_char)
                .offset(-(112 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_var;
        }
        scope = next_scope;
        next_scope = ((*scope).entry.next as *mut ::core::ffi::c_char)
            .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_scope;
    }
    hlsl_block_cleanup(&raw mut (*ctx).static_initializers);
    scope = ((*ctx).scopes.next as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_scope;
    next_scope = ((*scope).entry.next as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_scope;
    while &raw mut (*scope).entry != &raw mut (*ctx).scopes {
        var = ((*scope).vars.next as *mut ::core::ffi::c_char)
            .offset(-(112 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_var;
        next_var = ((*var).scope_entry.next as *mut ::core::ffi::c_char)
            .offset(-(112 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_var;
        while &raw mut (*var).scope_entry != &raw mut (*scope).vars {
            hlsl_free_var(var);
            var = next_var;
            next_var = ((*var).scope_entry.next as *mut ::core::ffi::c_char)
                .offset(-(112 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_var;
        }
        rb_destroy(&raw mut (*scope).types, None, NULL_0);
        vkd3d_free(scope as *mut ::core::ffi::c_void);
        scope = next_scope;
        next_scope = ((*scope).entry.next as *mut ::core::ffi::c_char)
            .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_scope;
    }
    r#type = ((*ctx).types.next as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_type;
    next_type = ((*r#type).entry.next as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_type;
    while &raw mut (*r#type).entry != &raw mut (*ctx).types {
        hlsl_free_type(r#type);
        r#type = next_type;
        next_type = ((*r#type).entry.next as *mut ::core::ffi::c_char)
            .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut hlsl_type;
    }
    buffer = ((*ctx).buffers.next as *mut ::core::ffi::c_char)
        .offset(-(64 as ::core::ffi::c_ulong as isize)) as *mut hlsl_buffer;
    next_buffer = ((*buffer).entry.next as *mut ::core::ffi::c_char)
        .offset(-(64 as ::core::ffi::c_ulong as isize)) as *mut hlsl_buffer;
    while &raw mut (*buffer).entry != &raw mut (*ctx).buffers {
        vkd3d_free((*buffer).name as *mut ::core::ffi::c_void);
        vkd3d_free(buffer as *mut ::core::ffi::c_void);
        buffer = next_buffer;
        next_buffer = ((*buffer).entry.next as *mut ::core::ffi::c_char)
            .offset(-(64 as ::core::ffi::c_ulong as isize)) as *mut hlsl_buffer;
    }
    vkd3d_free((*ctx).constant_defs.regs as *mut ::core::ffi::c_void);
    hlsl_ctx_cleanup_locale(ctx);
}
unsafe extern "C" fn hlsl_ctx_parse(
    mut ctx: *mut hlsl_ctx,
    mut source_list: *mut vkd3d_shader_source_list,
    mut compile_info: *const vkd3d_shader_compile_info,
    mut profile: *const hlsl_profile_info,
    mut message_context: *mut vkd3d_shader_message_context,
) -> ::core::ffi::c_int {
    let mut target_type: vkd3d_shader_target_type = (*compile_info).target_type;
    let mut ret: ::core::ffi::c_int = 0;
    if target_type.0 != vkd3d_shader_target_type::VKD3D_SHADER_TARGET_FX.0
        && (*crate::required(profile)).r#type.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_EFFECT.0
    {
        vkd3d_shader_error_(
            message_context,
            ::core::ptr::null::<vkd3d_shader_location>(),
            vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_INCOMPATIBLE_PROFILE,
            b"hlsl_ctx_parse\0".as_ptr() as *const ::core::ffi::c_char,
            b"The '%s' target profile is only compatible with the 'fx' target type.\0"
                .as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*crate::required(profile)).name) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
    } else if target_type.0
        == vkd3d_shader_target_type::VKD3D_SHADER_TARGET_D3D_BYTECODE.0
        && (*crate::required(profile)).major_version > 3 as ::core::ffi::c_uint
    {
        vkd3d_shader_error_(
            message_context,
            ::core::ptr::null::<vkd3d_shader_location>(),
            vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_INCOMPATIBLE_PROFILE,
            b"hlsl_ctx_parse\0".as_ptr() as *const ::core::ffi::c_char,
            b"The '%s' target profile is incompatible with the 'd3dbc' target type.\0"
                .as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*crate::required(profile)).name) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
    } else if target_type.0 == vkd3d_shader_target_type::VKD3D_SHADER_TARGET_DXBC_TPF.0
        && (*crate::required(profile)).major_version < 4 as ::core::ffi::c_uint
    {
        vkd3d_shader_error_(
            message_context,
            ::core::ptr::null::<vkd3d_shader_location>(),
            vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_INCOMPATIBLE_PROFILE,
            b"hlsl_ctx_parse\0".as_ptr() as *const ::core::ffi::c_char,
            b"The '%s' target profile is incompatible with the 'dxbc-tpf' target type.\0"
                .as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*crate::required(profile)).name) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
    } else if target_type.0 == vkd3d_shader_target_type::VKD3D_SHADER_TARGET_FX.0
        && (*crate::required(profile)).r#type.0 != vkd3d_shader_type::VKD3D_SHADER_TYPE_EFFECT.0
    {
        vkd3d_shader_error_(
            message_context,
            ::core::ptr::null::<vkd3d_shader_location>(),
            vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_INCOMPATIBLE_PROFILE,
            b"hlsl_ctx_parse\0".as_ptr() as *const ::core::ffi::c_char,
            b"The '%s' target profile is incompatible with the 'fx' target type.\0"
                .as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*crate::required(profile)).name) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
    }
    if !hlsl_ctx_init(ctx, source_list, compile_info, profile, message_context) {
        return vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY.0;
    }
    ret = hlsl_lexer_compile(ctx, &raw const (*compile_info).source);
    if ret == 2 as ::core::ffi::c_int {
        hlsl_ctx_cleanup(ctx);
        return vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY.0;
    }
    if (*ctx).result != 0 {
        hlsl_ctx_cleanup(ctx);
        return (*ctx).result;
    }
    if ret != 0 {
        hlsl_ctx_cleanup(ctx);
        return vkd3d_result::VKD3D_ERROR_NOT_IMPLEMENTED.0;
    }
    return vkd3d_result::VKD3D_OK.0;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_compile_effect(
    mut compile_info: *const vkd3d_shader_compile_info,
    mut message_context: *mut vkd3d_shader_message_context,
    mut out: *mut vkd3d_shader_code,
) -> ::core::ffi::c_int {
    let mut hlsl_source_info: *const vkd3d_shader_hlsl_source_info = ::core::ptr::null::<
        vkd3d_shader_hlsl_source_info,
    >();
    let mut source_list: vkd3d_shader_source_list = vkd3d_shader_source_list {
        sources: ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
        capacity: 0,
        count: 0,
    };
    let mut profile: *const hlsl_profile_info = ::core::ptr::null::<hlsl_profile_info>();
    let mut ctx: hlsl_ctx = hlsl_ctx {
        compile_info: vsir_compile_info {
            formatting: vkd3d_shader_compile_option_formatting_flags::VKD3D_SHADER_COMPILE_OPTION_FORMATTING_NONE,
            api_version: vkd3d_shader_api_version::VKD3D_SHADER_API_VERSION_1_0,
            matrix_majority: vkd3d_shader_compile_option_pack_matrix_order(0),
            denormal_mode_f16: vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_ANY,
            denormal_mode_f32: vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_ANY,
            denormal_mode_f64: vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_ANY,
            strip_debug_ssbo_uavs_uav_read_without_format_write_tess_geom_point_size_map_semantic_names_double_as_float_alias_const_global_uniforms_allow_half_globals_fragment_origin_lower_left_feature_int64_feature_float64_feature_wave_ops_feature_zero_init_tgsm_child_effect_warn_implicit_truncation_include_empty_buffers_denormal_mode_override_f16_denormal_mode_override_f32_denormal_mode_override_f64: [0; 3],
            c2rust_padding: [0; 1],
        },
        profile: ::core::ptr::null::<hlsl_profile_info>(),
        source_files: ::core::ptr::null_mut::<vkd3d_shader_source_list>(),
        location: vkd3d_shader_location {
            source_name: ::core::ptr::null::<::core::ffi::c_char>(),
            line: 0,
            column: 0,
        },
        message_context: ::core::ptr::null_mut::<vkd3d_shader_message_context>(),
        string_buffers: vkd3d_string_buffer_cache {
            buffers: ::core::ptr::null_mut::<*mut vkd3d_string_buffer>(),
            count: 0,
            max_count: 0,
            capacity: 0,
        },
        result: 0,
        scanner: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        c_locale: ::core::ptr::null_mut::<__locale_struct>(),
        cur_scope: ::core::ptr::null_mut::<hlsl_scope>(),
        globals: ::core::ptr::null_mut::<hlsl_scope>(),
        dummy_scope: ::core::ptr::null_mut::<hlsl_scope>(),
        scopes: list {
            next: ::core::ptr::null_mut::<list>(),
            prev: ::core::ptr::null_mut::<list>(),
        },
        extern_vars: list {
            next: ::core::ptr::null_mut::<list>(),
            prev: ::core::ptr::null_mut::<list>(),
        },
        buffers: list {
            next: ::core::ptr::null_mut::<list>(),
            prev: ::core::ptr::null_mut::<list>(),
        },
        cur_buffer: ::core::ptr::null_mut::<hlsl_buffer>(),
        globals_buffer: ::core::ptr::null_mut::<hlsl_buffer>(),
        params_buffer: ::core::ptr::null_mut::<hlsl_buffer>(),
        types: list {
            next: ::core::ptr::null_mut::<list>(),
            prev: ::core::ptr::null_mut::<list>(),
        },
        type_count: 0,
        functions: rb_tree {
            compare: None,
            root: ::core::ptr::null_mut::<rb_entry>(),
        },
        cur_function: ::core::ptr::null::<hlsl_ir_function_decl>(),
        internal_name_counter: 0,
        matrix_majority: 0,
        builtin_types: C2Rust_Unnamed_10 {
            scalar: [::core::ptr::null_mut::<hlsl_type>(); 7],
            vector: [[::core::ptr::null_mut::<hlsl_type>(); 4]; 7],
            matrix: [[[::core::ptr::null_mut::<hlsl_type>(); 4]; 4]; 7],
            sampler: [::core::ptr::null_mut::<hlsl_type>(); 6],
            string: ::core::ptr::null_mut::<hlsl_type>(),
            Void: ::core::ptr::null_mut::<hlsl_type>(),
            null: ::core::ptr::null_mut::<hlsl_type>(),
            error: ::core::ptr::null_mut::<hlsl_type>(),
        },
        error_instr: ::core::ptr::null_mut::<hlsl_ir_node>(),
        static_initializers: hlsl_block {
            instrs: list {
                next: ::core::ptr::null_mut::<list>(),
                prev: ::core::ptr::null_mut::<list>(),
            },
            value: ::core::ptr::null_mut::<hlsl_ir_node>(),
        },
        constant_defs: hlsl_constant_defs {
            regs: ::core::ptr::null_mut::<hlsl_constant_register>(),
            count: 0,
            size: 0,
        },
        d3dsincosconst1: hlsl_reg {
            id: 0,
            index: 0,
            space: 0,
            allocation_size: 0,
            writemask: 0,
            allocated: false,
            r#type: vsir_register_type::VSIR_REGISTER_TEMP,
        },
        d3dsincosconst2: hlsl_reg {
            id: 0,
            index: 0,
            space: 0,
            allocation_size: 0,
            writemask: 0,
            allocated: false,
            r#type: vsir_register_type::VSIR_REGISTER_TEMP,
        },
        d3d255intconst: hlsl_reg {
            id: 0,
            index: 0,
            space: 0,
            allocation_size: 0,
            writemask: 0,
            allocated: false,
            r#type: vsir_register_type::VSIR_REGISTER_TEMP,
        },
        ssa_count: 0,
        temp_count: 0,
        indexable_temp_count: 0,
        thread_count: [0; 3],
        domain: vkd3d_tessellator_domain::VKD3D_TESSELLATOR_DOMAIN_INVALID,
        output_control_point_count: 0,
        output_control_point_type: ::core::ptr::null_mut::<hlsl_type>(),
        output_primitive: vkd3d_shader_tessellator_output_primitive(0),
        partitioning: vkd3d_shader_tessellator_partitioning(0),
        patch_constant_func: ::core::ptr::null_mut::<hlsl_ir_function_decl>(),
        input_control_point_count: 0,
        input_control_point_type: ::core::ptr::null_mut::<hlsl_type>(),
        input_primitive_param: ::core::ptr::null_mut::<hlsl_ir_var>(),
        is_patch_constant_func: false,
        max_vertex_count: 0,
        input_primitive_type: vkd3d_primitive_type::VKD3D_PT_UNDEFINED,
        output_topology_type: vkd3d_primitive_type::VKD3D_PT_UNDEFINED,
        internal_func_name: ::core::ptr::null::<::core::ffi::c_char>(),
        in_state_block_found_numthreads: [0; 1],
        c2rust_padding: [0; 7],
    };
    let mut ret: ::core::ffi::c_int = 0;
    hlsl_source_info = vkd3d_find_struct_(
        (*compile_info).next as *const vkd3d_struct,
        vkd3d_shader_structure_type::VKD3D_SHADER_STRUCTURE_TYPE_HLSL_SOURCE_INFO,
    ) as *const vkd3d_shader_hlsl_source_info;
    if hlsl_source_info.is_null() {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_compile_effect\0".as_ptr() as *const ::core::ffi::c_char,
            b"No HLSL source info given.\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
    }
    profile = hlsl_get_target_info((*crate::required(hlsl_source_info)).profile);
    if profile.is_null() {
        vkd3d_shader_error_(
            message_context,
            ::core::ptr::null::<vkd3d_shader_location>(),
            vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_INVALID_PROFILE,
            b"hlsl_compile_effect\0".as_ptr() as *const ::core::ffi::c_char,
            b"Unknown target profile '%s'.\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*crate::required(hlsl_source_info)).profile) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        return vkd3d_result::VKD3D_ERROR_NOT_IMPLEMENTED.0;
    }
    vkd3d_shader_source_list_init(&raw mut source_list);
    ret = hlsl_ctx_parse(
        &raw mut ctx,
        &raw mut source_list,
        compile_info,
        profile,
        message_context,
    );
    if ret < 0 as ::core::ffi::c_int {
        vkd3d_shader_source_list_cleanup(&raw mut source_list);
        return ret;
    }
    ret = hlsl_emit_effect_binary(&raw mut ctx, out);
    hlsl_ctx_cleanup(&raw mut ctx);
    vkd3d_shader_source_list_cleanup(&raw mut source_list);
    return ret;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_parse(
    mut compile_info: *const vkd3d_shader_compile_info,
    mut message_context: *mut vkd3d_shader_message_context,
    mut program: *mut vsir_program,
    mut reflection_data: *mut vkd3d_shader_code,
) -> ::core::ffi::c_int {
    let mut hlsl_source_info: *const vkd3d_shader_hlsl_source_info = ::core::ptr::null::<
        vkd3d_shader_hlsl_source_info,
    >();
    let mut decl: *mut hlsl_ir_function_decl = ::core::ptr::null_mut::<
        hlsl_ir_function_decl,
    >();
    let mut entry_func: *mut hlsl_ir_function_decl = ::core::ptr::null_mut::<
        hlsl_ir_function_decl,
    >();
    let mut normalisation_level: vsir_normalisation_level = vsir_normalisation_level::VSIR_NORMALISED_SM1;
    let mut profile: *const hlsl_profile_info = ::core::ptr::null::<hlsl_profile_info>();
    let mut version: vkd3d_shader_version = vkd3d_shader_version {
        r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
        major: 0,
        minor: 0,
    };
    let mut func: *mut hlsl_ir_function = ::core::ptr::null_mut::<hlsl_ir_function>();
    let mut entry_point: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut ctx: hlsl_ctx = hlsl_ctx {
        compile_info: vsir_compile_info {
            formatting: vkd3d_shader_compile_option_formatting_flags::VKD3D_SHADER_COMPILE_OPTION_FORMATTING_NONE,
            api_version: vkd3d_shader_api_version::VKD3D_SHADER_API_VERSION_1_0,
            matrix_majority: vkd3d_shader_compile_option_pack_matrix_order(0),
            denormal_mode_f16: vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_ANY,
            denormal_mode_f32: vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_ANY,
            denormal_mode_f64: vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_ANY,
            strip_debug_ssbo_uavs_uav_read_without_format_write_tess_geom_point_size_map_semantic_names_double_as_float_alias_const_global_uniforms_allow_half_globals_fragment_origin_lower_left_feature_int64_feature_float64_feature_wave_ops_feature_zero_init_tgsm_child_effect_warn_implicit_truncation_include_empty_buffers_denormal_mode_override_f16_denormal_mode_override_f32_denormal_mode_override_f64: [0; 3],
            c2rust_padding: [0; 1],
        },
        profile: ::core::ptr::null::<hlsl_profile_info>(),
        source_files: ::core::ptr::null_mut::<vkd3d_shader_source_list>(),
        location: vkd3d_shader_location {
            source_name: ::core::ptr::null::<::core::ffi::c_char>(),
            line: 0,
            column: 0,
        },
        message_context: ::core::ptr::null_mut::<vkd3d_shader_message_context>(),
        string_buffers: vkd3d_string_buffer_cache {
            buffers: ::core::ptr::null_mut::<*mut vkd3d_string_buffer>(),
            count: 0,
            max_count: 0,
            capacity: 0,
        },
        result: 0,
        scanner: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        c_locale: ::core::ptr::null_mut::<__locale_struct>(),
        cur_scope: ::core::ptr::null_mut::<hlsl_scope>(),
        globals: ::core::ptr::null_mut::<hlsl_scope>(),
        dummy_scope: ::core::ptr::null_mut::<hlsl_scope>(),
        scopes: list {
            next: ::core::ptr::null_mut::<list>(),
            prev: ::core::ptr::null_mut::<list>(),
        },
        extern_vars: list {
            next: ::core::ptr::null_mut::<list>(),
            prev: ::core::ptr::null_mut::<list>(),
        },
        buffers: list {
            next: ::core::ptr::null_mut::<list>(),
            prev: ::core::ptr::null_mut::<list>(),
        },
        cur_buffer: ::core::ptr::null_mut::<hlsl_buffer>(),
        globals_buffer: ::core::ptr::null_mut::<hlsl_buffer>(),
        params_buffer: ::core::ptr::null_mut::<hlsl_buffer>(),
        types: list {
            next: ::core::ptr::null_mut::<list>(),
            prev: ::core::ptr::null_mut::<list>(),
        },
        type_count: 0,
        functions: rb_tree {
            compare: None,
            root: ::core::ptr::null_mut::<rb_entry>(),
        },
        cur_function: ::core::ptr::null::<hlsl_ir_function_decl>(),
        internal_name_counter: 0,
        matrix_majority: 0,
        builtin_types: C2Rust_Unnamed_10 {
            scalar: [::core::ptr::null_mut::<hlsl_type>(); 7],
            vector: [[::core::ptr::null_mut::<hlsl_type>(); 4]; 7],
            matrix: [[[::core::ptr::null_mut::<hlsl_type>(); 4]; 4]; 7],
            sampler: [::core::ptr::null_mut::<hlsl_type>(); 6],
            string: ::core::ptr::null_mut::<hlsl_type>(),
            Void: ::core::ptr::null_mut::<hlsl_type>(),
            null: ::core::ptr::null_mut::<hlsl_type>(),
            error: ::core::ptr::null_mut::<hlsl_type>(),
        },
        error_instr: ::core::ptr::null_mut::<hlsl_ir_node>(),
        static_initializers: hlsl_block {
            instrs: list {
                next: ::core::ptr::null_mut::<list>(),
                prev: ::core::ptr::null_mut::<list>(),
            },
            value: ::core::ptr::null_mut::<hlsl_ir_node>(),
        },
        constant_defs: hlsl_constant_defs {
            regs: ::core::ptr::null_mut::<hlsl_constant_register>(),
            count: 0,
            size: 0,
        },
        d3dsincosconst1: hlsl_reg {
            id: 0,
            index: 0,
            space: 0,
            allocation_size: 0,
            writemask: 0,
            allocated: false,
            r#type: vsir_register_type::VSIR_REGISTER_TEMP,
        },
        d3dsincosconst2: hlsl_reg {
            id: 0,
            index: 0,
            space: 0,
            allocation_size: 0,
            writemask: 0,
            allocated: false,
            r#type: vsir_register_type::VSIR_REGISTER_TEMP,
        },
        d3d255intconst: hlsl_reg {
            id: 0,
            index: 0,
            space: 0,
            allocation_size: 0,
            writemask: 0,
            allocated: false,
            r#type: vsir_register_type::VSIR_REGISTER_TEMP,
        },
        ssa_count: 0,
        temp_count: 0,
        indexable_temp_count: 0,
        thread_count: [0; 3],
        domain: vkd3d_tessellator_domain::VKD3D_TESSELLATOR_DOMAIN_INVALID,
        output_control_point_count: 0,
        output_control_point_type: ::core::ptr::null_mut::<hlsl_type>(),
        output_primitive: vkd3d_shader_tessellator_output_primitive(0),
        partitioning: vkd3d_shader_tessellator_partitioning(0),
        patch_constant_func: ::core::ptr::null_mut::<hlsl_ir_function_decl>(),
        input_control_point_count: 0,
        input_control_point_type: ::core::ptr::null_mut::<hlsl_type>(),
        input_primitive_param: ::core::ptr::null_mut::<hlsl_ir_var>(),
        is_patch_constant_func: false,
        max_vertex_count: 0,
        input_primitive_type: vkd3d_primitive_type::VKD3D_PT_UNDEFINED,
        output_topology_type: vkd3d_primitive_type::VKD3D_PT_UNDEFINED,
        internal_func_name: ::core::ptr::null::<::core::ffi::c_char>(),
        in_state_block_found_numthreads: [0; 1],
        c2rust_padding: [0; 7],
    };
    let mut ret: ::core::ffi::c_int = 0;
    hlsl_source_info = vkd3d_find_struct_(
        (*compile_info).next as *const vkd3d_struct,
        vkd3d_shader_structure_type::VKD3D_SHADER_STRUCTURE_TYPE_HLSL_SOURCE_INFO,
    ) as *const vkd3d_shader_hlsl_source_info;
    if hlsl_source_info.is_null() {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_parse\0".as_ptr() as *const ::core::ffi::c_char,
            b"No HLSL source info given.\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
    }
    profile = hlsl_get_target_info((*crate::required(hlsl_source_info)).profile);
    if profile.is_null() {
        vkd3d_shader_error_(
            message_context,
            ::core::ptr::null::<vkd3d_shader_location>(),
            vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_INVALID_PROFILE,
            b"hlsl_parse\0".as_ptr() as *const ::core::ffi::c_char,
            b"Unknown target profile '%s'.\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*crate::required(hlsl_source_info)).profile) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        return vkd3d_result::VKD3D_ERROR_NOT_IMPLEMENTED.0;
    }
    version = vkd3d_shader_version {
        r#type: (*crate::required(profile)).r#type,
        major: (*crate::required(profile)).major_version as uint8_t,
        minor: (*crate::required(profile)).minor_version as uint8_t,
    };
    normalisation_level = vsir_normalisation_level::VSIR_NORMALISED_SM4;
    if (version.major as ::core::ffi::c_int) < 4 as ::core::ffi::c_int
        && ((*compile_info).target_type.0
            == vkd3d_shader_target_type::VKD3D_SHADER_TARGET_D3D_ASM.0
            || (*compile_info).target_type.0
                == vkd3d_shader_target_type::VKD3D_SHADER_TARGET_D3D_BYTECODE.0)
    {
        normalisation_level = vsir_normalisation_level::VSIR_NORMALISED_SM1;
    }
    if !vsir_program_init(
        program,
        compile_info,
        &raw mut version,
        0 as ::core::ffi::c_uint,
        vsir_control_flow_type::VSIR_CF_STRUCTURED,
        normalisation_level,
    ) {
        return vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY.0;
    }
    (*program).f32_denormal_mode = vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_FLUSH_TO_ZERO;
    ret = hlsl_ctx_parse(
        &raw mut ctx,
        &raw mut (*program).source_files,
        compile_info,
        profile,
        message_context,
    );
    if ret < 0 as ::core::ffi::c_int {
        vsir_program_cleanup(program);
        return ret;
    }
    entry_point = if !(*crate::required(hlsl_source_info)).entry_point.is_null() {
        (*crate::required(hlsl_source_info)).entry_point
    } else {
        b"main\0".as_ptr() as *const ::core::ffi::c_char
    };
    func = hlsl_get_function(&raw mut ctx, entry_point);
    if !func.is_null() {
        decl = ((*crate::required(func)).overloads.next as *mut ::core::ffi::c_char)
            .offset(-(32 as ::core::ffi::c_ulong as isize))
            as *mut hlsl_ir_function_decl;
        while &raw mut (*decl).entry != &raw mut (*crate::required(func)).overloads {
            if (*decl).has_body {
                if (*decl).storage_modifiers & HLSL_STORAGE_STATIC as uint32_t == 0 {
                    if !entry_func.is_null() {
                        hlsl_fixme_(
                            &raw mut ctx,
                            &raw mut (*decl).loc,
                            b"hlsl_parse\0".as_ptr() as *const ::core::ffi::c_char,
                            b"Multiple valid entry point definitions.\0".as_ptr()
                                as *const ::core::ffi::c_char,
                            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                        );
                    }
                    entry_func = decl;
                }
            }
            decl = ((*decl).entry.next as *mut ::core::ffi::c_char)
                .offset(-(32 as ::core::ffi::c_ulong as isize))
                as *mut hlsl_ir_function_decl;
        }
    }
    if entry_func.is_null() {
        let loc: vkd3d_shader_location = vkd3d_shader_location {
            source_name: (*compile_info).source_name,
            line: 0,
            column: 0,
        };
        hlsl_error_(
            &raw mut ctx,
            &raw const loc,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_NOT_DEFINED,
            b"hlsl_parse\0".as_ptr() as *const ::core::ffi::c_char,
            b"Entry point \"%s\" is not defined.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (entry_point) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        hlsl_ctx_cleanup(&raw mut ctx);
        vsir_program_cleanup(program);
        return vkd3d_result::VKD3D_ERROR_INVALID_SHADER.0;
    }
    ret = hlsl_emit_vsir(
        &raw mut ctx,
        compile_info,
        entry_func,
        ::core::ptr::null::<hlsl_block>(),
        program,
        reflection_data,
    );
    hlsl_ctx_cleanup(&raw mut ctx);
    if ret < 0 as ::core::ffi::c_int {
        vsir_program_cleanup(program);
    } else {
        vsir_program_trace(program);
    }
    return ret;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_compile_internal_function(
    mut ctx: *mut hlsl_ctx,
    mut name: *const ::core::ffi::c_char,
    mut hlsl: *const ::core::ffi::c_char,
) -> *mut hlsl_ir_function_decl {
    let mut saved_cur_function: *const hlsl_ir_function_decl = (*ctx).cur_function;
    let mut code: vkd3d_shader_code = vkd3d_shader_code {
        code: hlsl as *const ::core::ffi::c_void,
        size: strlen(hlsl),
    };
    let mut saved_internal_func_name: *const ::core::ffi::c_char = (*ctx)
        .internal_func_name;
    let mut internal_name: *mut vkd3d_string_buffer = ::core::ptr::null_mut::<
        vkd3d_string_buffer,
    >();
    let mut func: *mut hlsl_ir_function_decl = ::core::ptr::null_mut::<
        hlsl_ir_function_decl,
    >();
    let mut saved_scanner: *mut ::core::ffi::c_void = (*ctx).scanner;
    let mut ret: ::core::ffi::c_int = 0;
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"hlsl_compile_internal_function\0".as_ptr() as *const ::core::ffi::c_char,
        b"name %s, hlsl %s.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (debugstr_a(name)) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (debugstr_a(hlsl)) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    internal_name = hlsl_get_string_buffer(ctx);
    if internal_name.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_function_decl>();
    }
    let c2rust_fresh17 = (*ctx).internal_name_counter;
    (*ctx).internal_name_counter = (*ctx).internal_name_counter.wrapping_add(1);
    vkd3d_string_buffer_printf(
        internal_name,
        b"<%s-%u>\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (name) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: (c2rust_fresh17) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    hlsl_push_scope(ctx);
    (*ctx).scanner = NULL_0;
    (*ctx).internal_func_name = (*internal_name).buffer;
    (*ctx).cur_function = ::core::ptr::null::<hlsl_ir_function_decl>();
    ret = hlsl_lexer_compile(ctx, &raw mut code);
    (*ctx).scanner = saved_scanner;
    (*ctx).internal_func_name = saved_internal_func_name;
    (*ctx).cur_function = saved_cur_function;
    hlsl_pop_scope(ctx);
    if ret != 0 {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"hlsl_compile_internal_function\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed to compile intrinsic, error %u.\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (ret) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        hlsl_release_string_buffer(ctx, internal_name);
        return ::core::ptr::null_mut::<hlsl_ir_function_decl>();
    }
    func = hlsl_get_first_func_decl(ctx, (*internal_name).buffer);
    hlsl_release_string_buffer(ctx, internal_name);
    return func;
}
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
unsafe extern "C" fn c2rust_run_static_initializers() {
    swizzles = [
        0 as ::core::ffi::c_uint,
        ((vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0 as ::core::ffi::c_int)
            << (8 as ::core::ffi::c_uint).wrapping_mul(0 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(1 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(2 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(3 as ::core::ffi::c_uint))
            as ::core::ffi::c_uint,
        ((vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Y.0 as ::core::ffi::c_int)
            << (8 as ::core::ffi::c_uint).wrapping_mul(0 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Y.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(1 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Y.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(2 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Y.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(3 as ::core::ffi::c_uint))
            as ::core::ffi::c_uint,
        ((vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0 as ::core::ffi::c_int)
            << (8 as ::core::ffi::c_uint).wrapping_mul(0 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Y.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(1 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(2 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(3 as ::core::ffi::c_uint))
            as ::core::ffi::c_uint,
        ((vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Z.0 as ::core::ffi::c_int)
            << (8 as ::core::ffi::c_uint).wrapping_mul(0 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Z.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(1 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Z.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(2 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Z.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(3 as ::core::ffi::c_uint))
            as ::core::ffi::c_uint,
        ((vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0 as ::core::ffi::c_int)
            << (8 as ::core::ffi::c_uint).wrapping_mul(0 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Z.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(1 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(2 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(3 as ::core::ffi::c_uint))
            as ::core::ffi::c_uint,
        ((vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Y.0 as ::core::ffi::c_int)
            << (8 as ::core::ffi::c_uint).wrapping_mul(0 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Z.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(1 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(2 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(3 as ::core::ffi::c_uint))
            as ::core::ffi::c_uint,
        ((vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0 as ::core::ffi::c_int)
            << (8 as ::core::ffi::c_uint).wrapping_mul(0 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Y.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(1 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Z.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(2 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(3 as ::core::ffi::c_uint))
            as ::core::ffi::c_uint,
        ((vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_W.0 as ::core::ffi::c_int)
            << (8 as ::core::ffi::c_uint).wrapping_mul(0 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_W.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(1 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_W.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(2 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_W.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(3 as ::core::ffi::c_uint))
            as ::core::ffi::c_uint,
        ((vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0 as ::core::ffi::c_int)
            << (8 as ::core::ffi::c_uint).wrapping_mul(0 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_W.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(1 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(2 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(3 as ::core::ffi::c_uint))
            as ::core::ffi::c_uint,
        ((vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Y.0 as ::core::ffi::c_int)
            << (8 as ::core::ffi::c_uint).wrapping_mul(0 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_W.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(1 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(2 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(3 as ::core::ffi::c_uint))
            as ::core::ffi::c_uint,
        ((vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0 as ::core::ffi::c_int)
            << (8 as ::core::ffi::c_uint).wrapping_mul(0 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Y.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(1 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_W.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(2 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(3 as ::core::ffi::c_uint))
            as ::core::ffi::c_uint,
        ((vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Z.0 as ::core::ffi::c_int)
            << (8 as ::core::ffi::c_uint).wrapping_mul(0 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_W.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(1 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(2 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(3 as ::core::ffi::c_uint))
            as ::core::ffi::c_uint,
        ((vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0 as ::core::ffi::c_int)
            << (8 as ::core::ffi::c_uint).wrapping_mul(0 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Z.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(1 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_W.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(2 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(3 as ::core::ffi::c_uint))
            as ::core::ffi::c_uint,
        ((vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Y.0 as ::core::ffi::c_int)
            << (8 as ::core::ffi::c_uint).wrapping_mul(0 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Z.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(1 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_W.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(2 as ::core::ffi::c_uint)
            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0
                as ::core::ffi::c_int)
                << (8 as ::core::ffi::c_uint).wrapping_mul(3 as ::core::ffi::c_uint))
            as ::core::ffi::c_uint,
        ((vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0 as ::core::ffi::c_int)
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
            as ::core::ffi::c_uint,
    ];
}
#[used]
#[cfg_attr(target_os = "linux", unsafe(link_section = ".init_array"))]
#[cfg_attr(target_os = "windows", unsafe(link_section = ".CRT$XIB"))]
#[cfg_attr(target_os = "macos", unsafe(link_section = "__DATA,__mod_init_func"))]
static INIT_ARRAY: [unsafe extern "C" fn(); 1] = [c2rust_run_static_initializers];
