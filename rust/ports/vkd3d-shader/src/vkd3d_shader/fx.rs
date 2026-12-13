use ::c2rust_bitfields;
unsafe extern "C" {
    unsafe fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    unsafe fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
    unsafe fn free(__ptr: *mut ::core::ffi::c_void);
    unsafe fn bsearch(
        __key: *const ::core::ffi::c_void,
        __base: *const ::core::ffi::c_void,
        __nmemb: size_t,
        __size: size_t,
        __compar: __compar_fn_t,
    ) -> *mut ::core::ffi::c_void;
    unsafe fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    unsafe fn memmove(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    unsafe fn memset(
        __s: *mut ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    unsafe fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    unsafe fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    unsafe fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    unsafe fn strnlen(__string: *const ::core::ffi::c_char, __maxlen: size_t) -> size_t;
    #[link_name = "c2rust_internal_varargs_vkd3d_debug_channel_printf"]
    unsafe fn vkd3d_debug_channel_printf(
        channel: *mut vkd3d_debug_channel,
        vkd3d_dbg_env_name: *const ::core::ffi::c_char,
        cls: vkd3d_debug_class,
        function: *const ::core::ffi::c_char,
        fmt: *const ::core::ffi::c_char,
        _: *const crate::c2rust_stable_varargs::Slot,
    );
    unsafe fn vkd3d_array_reserve(
        elements: *mut *mut ::core::ffi::c_void,
        capacity: *mut size_t,
        element_count: size_t,
        element_size: size_t,
    ) -> bool;
    unsafe fn vkd3d_shader_compile(
        compile_info: *const vkd3d_shader_compile_info,
        out: *mut vkd3d_shader_code,
        messages: *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    unsafe fn vkd3d_shader_free_shader_code(code: *mut vkd3d_shader_code);
    unsafe fn vkd3d_shader_free_dxbc(dxbc: *mut vkd3d_shader_dxbc_desc);
    unsafe fn vkd3d_shader_parse_dxbc(
        dxbc: *const vkd3d_shader_code,
        flags: uint32_t,
        desc: *mut vkd3d_shader_dxbc_desc,
        messages: *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    unsafe fn vsir_program_cleanup(program: *mut vsir_program);
    unsafe fn vsir_program_init(
        program: *mut vsir_program,
        compile_info: *const vkd3d_shader_compile_info,
        version: *const vkd3d_shader_version,
        reserve: ::core::ffi::c_uint,
        cf_type: vsir_control_flow_type,
        normalisation_level: vsir_normalisation_level,
    ) -> bool;
    unsafe fn vsir_program_compile(
        program: *mut vsir_program,
        reflection_data: *const vkd3d_shader_code,
        config_flags: uint64_t,
        compile_info: *const vkd3d_shader_compile_info,
        out: *mut vkd3d_shader_code,
        message_context: *mut vkd3d_shader_message_context,
    ) -> ::core::ffi::c_int;
    unsafe fn vkd3d_string_buffer_init(buffer: *mut vkd3d_string_buffer);
    unsafe fn vkd3d_string_buffer_print_f32(
        buffer: *mut vkd3d_string_buffer,
        f: ::core::ffi::c_float,
    ) -> ::core::ffi::c_int;
    unsafe fn vkd3d_string_buffer_print_f64(
        buffer: *mut vkd3d_string_buffer,
        d: ::core::ffi::c_double,
    ) -> ::core::ffi::c_int;
    unsafe fn vkd3d_string_buffer_print_string_escaped(
        buffer: *mut vkd3d_string_buffer,
        s: *const ::core::ffi::c_char,
        len: size_t,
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
    unsafe fn bytecode_put_bytes(
        buffer: *mut vkd3d_bytecode_buffer,
        bytes: *const ::core::ffi::c_void,
        size: size_t,
    ) -> size_t;
    unsafe fn bytecode_put_bytes_unaligned(
        buffer: *mut vkd3d_bytecode_buffer,
        bytes: *const ::core::ffi::c_void,
        size: size_t,
    ) -> size_t;
    unsafe fn set_u32(
        buffer: *mut vkd3d_bytecode_buffer,
        offset: size_t,
        value: uint32_t,
    );
    unsafe fn vkd3d_bytecode_buffer_cleanup(buffer: *mut vkd3d_bytecode_buffer);
    unsafe fn vkd3d_shader_code_from_bytecode_buffer(
        code: *mut vkd3d_shader_code,
        buffer: *mut vkd3d_bytecode_buffer,
    );
    unsafe fn vkd3d_shader_verror(
        context: *mut vkd3d_shader_message_context,
        location: *const vkd3d_shader_location,
        error: vkd3d_shader_error,
        function: *const ::core::ffi::c_char,
        format: *const ::core::ffi::c_char,
        args: crate::c2rust_stable_varargs::Arg,
    );
    unsafe fn vkd3d_shader_init_config_flags() -> uint64_t;
    unsafe fn clone_stateblock_entry(
        ctx: *mut hlsl_ctx,
        src: *const hlsl_state_block_entry,
        name: *const ::core::ffi::c_char,
        lhs_has_index: bool,
        lhs_index: ::core::ffi::c_uint,
        single_arg: bool,
        arg_index: ::core::ffi::c_uint,
    ) -> *mut hlsl_state_block_entry;
    unsafe fn hlsl_run_const_passes(ctx: *mut hlsl_ctx, body: *mut hlsl_block);
    unsafe fn hlsl_emit_vsir(
        ctx: *mut hlsl_ctx,
        compile_info: *const vkd3d_shader_compile_info,
        entry_func: *mut hlsl_ir_function_decl,
        initializers: *const hlsl_block,
        program: *mut vsir_program,
        reflection_data: *mut vkd3d_shader_code,
    ) -> ::core::ffi::c_int;
    unsafe fn hlsl_replace_node(old: *mut hlsl_ir_node, new: *mut hlsl_ir_node);
    unsafe fn hlsl_free_state_block_entry(
        state_block_entry: *mut hlsl_state_block_entry,
    );
    unsafe fn hlsl_new_binary_expr(
        ctx: *mut hlsl_ctx,
        op: hlsl_ir_expr_op,
        arg1: *mut hlsl_ir_node,
        arg2: *mut hlsl_ir_node,
    ) -> *mut hlsl_ir_node;
    unsafe fn hlsl_new_cast(
        ctx: *mut hlsl_ctx,
        node: *mut hlsl_ir_node,
        r#type: *mut hlsl_type,
        loc: *const vkd3d_shader_location,
    ) -> *mut hlsl_ir_node;
    unsafe fn hlsl_new_uint_constant(
        ctx: *mut hlsl_ctx,
        n: ::core::ffi::c_uint,
        loc: *const vkd3d_shader_location,
    ) -> *mut hlsl_ir_node;
    #[link_name = "c2rust_internal_varargs_hlsl_error_"]
    unsafe fn hlsl_error_(
        ctx: *mut hlsl_ctx,
        loc: *const vkd3d_shader_location,
        error: vkd3d_shader_error,
        function: *const ::core::ffi::c_char,
        fmt: *const ::core::ffi::c_char,
        _: *const crate::c2rust_stable_varargs::Slot,
    );
    #[link_name = "c2rust_internal_varargs_hlsl_fixme_"]
    unsafe fn hlsl_fixme_(
        ctx: *mut hlsl_ctx,
        loc: *const vkd3d_shader_location,
        function: *const ::core::ffi::c_char,
        fmt: *const ::core::ffi::c_char,
        _: *const crate::c2rust_stable_varargs::Slot,
    );
    unsafe fn hlsl_type_component_count(r#type: *const hlsl_type) -> ::core::ffi::c_uint;
    unsafe fn hlsl_types_are_equal(t1: *const hlsl_type, t2: *const hlsl_type) -> bool;
    unsafe fn hlsl_calculate_buffer_offsets(ctx: *mut hlsl_ctx);
    unsafe fn hlsl_get_multiarray_element_type(
        r#type: *const hlsl_type,
    ) -> *const hlsl_type;
    unsafe fn hlsl_get_multiarray_size(r#type: *const hlsl_type) -> ::core::ffi::c_uint;
    unsafe fn hlsl_transform_ir(
        ctx: *mut hlsl_ctx,
        func: Option<
            unsafe extern "C" fn(
                *mut hlsl_ctx,
                *mut hlsl_ir_node,
                *mut ::core::ffi::c_void,
            ) -> bool,
        >,
        block: *mut hlsl_block,
        context: *mut ::core::ffi::c_void,
    ) -> bool;
    unsafe fn hlsl_sm1_class(r#type: *const hlsl_type) -> D3DXPARAMETER_CLASS;
    unsafe fn hlsl_sm1_base_type(
        r#type: *const hlsl_type,
        is_combined_sampler: bool,
        sampler_dim: hlsl_sampler_dim,
    ) -> D3DXPARAMETER_TYPE;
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
pub type uint16_t = u16;
pub type uint32_t = u32;
pub type uint64_t = u64;
pub type __compar_fn_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_dxbc_section_desc {
    pub tag: uint32_t,
    pub data: vkd3d_shader_code,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_dxbc_desc {
    pub tag: uint32_t,
    pub checksum: [uint32_t; 4],
    pub version: ::core::ffi::c_uint,
    pub size: size_t,
    pub section_count: size_t,
    pub sections: *mut vkd3d_shader_dxbc_section_desc,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_bytecode_buffer {
    pub data: *mut uint8_t,
    pub size: size_t,
    pub capacity: size_t,
    pub status: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fx_parser {
    pub source_type: vkd3d_shader_source_type,
    pub ptr: *const uint8_t,
    pub start: *const uint8_t,
    pub end: *const uint8_t,
    pub message_context: *mut vkd3d_shader_message_context,
    pub buffer: vkd3d_string_buffer,
    pub indent: ::core::ffi::c_uint,
    pub version: C2Rust_Unnamed_4,
    pub unstructured: C2Rust_Unnamed_3,
    pub buffer_count: uint32_t,
    pub object_count: uint32_t,
    pub group_count: uint32_t,
    pub objects: C2Rust_Unnamed_2,
    pub failed: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_2 {
    pub count: uint32_t,
    pub types: *mut uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_3 {
    pub ptr: *const uint8_t,
    pub end: *const uint8_t,
    pub size: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_4 {
    pub major: ::core::ffi::c_uint,
    pub minor: ::core::ffi::c_uint,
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
pub struct fx_pass {
    pub name: uint32_t,
    pub count: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fx_assignment {
    pub id: uint32_t,
    pub lhs_index: uint32_t,
    pub r#type: uint32_t,
    pub value: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fx_5_shader {
    pub offset: uint32_t,
    pub sodecl: [uint32_t; 4],
    pub sodecl_count: uint32_t,
    pub rast_stream: uint32_t,
    pub iface_bindings_count: uint32_t,
    pub iface_bindings: uint32_t,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct state_property_component_type(pub ::core::ffi::c_uint);
impl state_property_component_type {
    pub const FX_BOOL: Self = Self(0);
    pub const FX_FLOAT: Self = Self(1);
    pub const FX_UINT: Self = Self(2);
    pub const FX_UINT8: Self = Self(3);
    pub const FX_DEPTHSTENCIL: Self = Self(4);
    pub const FX_RASTERIZER: Self = Self(5);
    pub const FX_DOMAINSHADER: Self = Self(6);
    pub const FX_HULLSHADER: Self = Self(7);
    pub const FX_COMPUTESHADER: Self = Self(8);
    pub const FX_TEXTURE: Self = Self(9);
    pub const FX_DEPTHSTENCILVIEW: Self = Self(10);
    pub const FX_RENDERTARGETVIEW: Self = Self(11);
    pub const FX_BLEND: Self = Self(12);
    pub const FX_VERTEXSHADER: Self = Self(13);
    pub const FX_PIXELSHADER: Self = Self(14);
    pub const FX_GEOMETRYSHADER: Self = Self(15);
    pub const FX_COMPONENT_TYPE_COUNT: Self = Self(16);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fx_state {
    pub name: *const ::core::ffi::c_char,
    pub container: hlsl_type_class,
    pub class: hlsl_type_class,
    pub r#type: state_property_component_type,
    pub dimx: ::core::ffi::c_uint,
    pub array_size: uint32_t,
    pub id: uint32_t,
    pub values: *const rhs_named_value,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct rhs_named_value {
    pub name: *const ::core::ffi::c_char,
    pub value: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fxlvm_code {
    pub code: *const uint32_t,
    pub pos: size_t,
    pub size: size_t,
    pub failed: bool,
    pub cli: C2Rust_Unnamed_5,
    pub cli_count: uint32_t,
    pub constants: *const fx_4_ctab_entry,
    pub ctab_offset: uint32_t,
    pub ctab_count: uint32_t,
    pub ctab: *const ::core::ffi::c_char,
    pub comp_count: ::core::ffi::c_uint,
    pub scalar: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fx_4_ctab_entry {
    pub name: uint32_t,
    pub register_set: uint16_t,
    pub register_index: uint16_t,
    pub register_count: uint16_t,
    pub reserved: uint16_t,
    pub typeinfo: uint32_t,
    pub default_value: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2Rust_Unnamed_5 {
    pub _4: *const ::core::ffi::c_float,
    pub _8: *const ::core::ffi::c_double,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fxlc_arg {
    pub index_count: uint32_t,
    pub registers: [fxlc_register; 0],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fxlc_register {
    pub r#type: uint32_t,
    pub address: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_6 {
    pub opcode: uint32_t,
    pub name: *const ::core::ffi::c_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_7 {
    pub name: uint32_t,
    pub index: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2Rust_Unnamed_8 {
    pub u: uint32_t,
    pub f: ::core::ffi::c_float,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_9 {
    pub r#type: uint32_t,
    pub c2rust_unnamed: C2Rust_Unnamed_8,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fx_state_table {
    pub ptr: *const fx_state,
    pub count: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fx_4_binary_type {
    pub name: uint32_t,
    pub class: uint32_t,
    pub element_count: uint32_t,
    pub unpacked_size: uint32_t,
    pub stride: uint32_t,
    pub packed_size: uint32_t,
    pub typeinfo: uint32_t,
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
pub struct fx_4_annotation {
    pub name: uint32_t,
    pub r#type: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fx_technique {
    pub name: uint32_t,
    pub count: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fx_group {
    pub name: uint32_t,
    pub count: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fx_4_object_variable {
    pub name: uint32_t,
    pub r#type: uint32_t,
    pub semantic: uint32_t,
    pub bind_point: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fx_buffer {
    pub name: uint32_t,
    pub size: uint32_t,
    pub flags: uint32_t,
    pub count: uint32_t,
    pub bind_point: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fx_4_numeric_variable {
    pub name: uint32_t,
    pub r#type: uint32_t,
    pub semantic: uint32_t,
    pub offset: uint32_t,
    pub value: uint32_t,
    pub flags: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fx_5_header {
    pub version: uint32_t,
    pub buffer_count: uint32_t,
    pub numeric_variable_count: uint32_t,
    pub object_count: uint32_t,
    pub shared_buffer_count: uint32_t,
    pub shared_numeric_variable_count: uint32_t,
    pub shared_object_count: uint32_t,
    pub technique_count: uint32_t,
    pub unstructured_size: uint32_t,
    pub string_count: uint32_t,
    pub texture_count: uint32_t,
    pub depth_stencil_state_count: uint32_t,
    pub blend_state_count: uint32_t,
    pub rasterizer_state_count: uint32_t,
    pub sampler_state_count: uint32_t,
    pub rtv_count: uint32_t,
    pub dsv_count: uint32_t,
    pub shader_count: uint32_t,
    pub inline_shader_count: uint32_t,
    pub group_count: uint32_t,
    pub uav_count: uint32_t,
    pub interface_variable_count: uint32_t,
    pub interface_variable_element_count: uint32_t,
    pub class_instance_element_count: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fx_4_header {
    pub version: uint32_t,
    pub buffer_count: uint32_t,
    pub numeric_variable_count: uint32_t,
    pub object_count: uint32_t,
    pub shared_buffer_count: uint32_t,
    pub shared_numeric_variable_count: uint32_t,
    pub shared_object_count: uint32_t,
    pub technique_count: uint32_t,
    pub unstructured_size: uint32_t,
    pub string_count: uint32_t,
    pub texture_count: uint32_t,
    pub depth_stencil_state_count: uint32_t,
    pub blend_state_count: uint32_t,
    pub rasterizer_state_count: uint32_t,
    pub sampler_state_count: uint32_t,
    pub rtv_count: uint32_t,
    pub dsv_count: uint32_t,
    pub shader_count: uint32_t,
    pub inline_shader_count: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_10 {
    pub technique: uint32_t,
    pub index: uint32_t,
    pub element: uint32_t,
    pub state: uint32_t,
    pub assignment_type: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fx_pass_0 {
    pub name: uint32_t,
    pub annotation_count: uint32_t,
    pub assignment_count: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fx_2_var {
    pub r#type: uint32_t,
    pub class: uint32_t,
    pub name: uint32_t,
    pub semantic: uint32_t,
    pub element_count: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fx_2_var_0 {
    pub r#type: uint32_t,
    pub class: uint32_t,
    pub name: uint32_t,
    pub semantic: uint32_t,
    pub element_count: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fx_technique_0 {
    pub name: uint32_t,
    pub annotation_count: uint32_t,
    pub pass_count: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fx_2_parameter {
    pub r#type: uint32_t,
    pub value: uint32_t,
    pub flags: uint32_t,
    pub annotation_count: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct rb_entry {
    pub parent: *mut rb_entry,
    pub left: *mut rb_entry,
    pub right: *mut rb_entry,
    pub flags: ::core::ffi::c_uint,
}
pub type rb_compare_func = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const rb_entry,
    ) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct rb_tree {
    pub compare: rb_compare_func,
    pub root: *mut rb_entry,
}
pub type rb_traverse_func = unsafe extern "C" fn(
    *mut rb_entry,
    *mut ::core::ffi::c_void,
) -> ();
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct D3DXPARAMETER_CLASS(pub ::core::ffi::c_uint);
impl D3DXPARAMETER_CLASS {
    pub const D3DXPC_SCALAR: Self = Self(0);
    pub const D3DXPC_VECTOR: Self = Self(1);
    pub const D3DXPC_MATRIX_ROWS: Self = Self(2);
    pub const D3DXPC_MATRIX_COLUMNS: Self = Self(3);
    pub const D3DXPC_OBJECT: Self = Self(4);
    pub const D3DXPC_STRUCT: Self = Self(5);
    pub const D3DXPC_FORCE_DWORD: Self = Self(2147483647);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct D3DXPARAMETER_TYPE(pub ::core::ffi::c_uint);
impl D3DXPARAMETER_TYPE {
    pub const D3DXPT_VOID: Self = Self(0);
    pub const D3DXPT_BOOL: Self = Self(1);
    pub const D3DXPT_INT: Self = Self(2);
    pub const D3DXPT_FLOAT: Self = Self(3);
    pub const D3DXPT_STRING: Self = Self(4);
    pub const D3DXPT_TEXTURE: Self = Self(5);
    pub const D3DXPT_TEXTURE1D: Self = Self(6);
    pub const D3DXPT_TEXTURE2D: Self = Self(7);
    pub const D3DXPT_TEXTURE3D: Self = Self(8);
    pub const D3DXPT_TEXTURECUBE: Self = Self(9);
    pub const D3DXPT_SAMPLER: Self = Self(10);
    pub const D3DXPT_SAMPLER1D: Self = Self(11);
    pub const D3DXPT_SAMPLER2D: Self = Self(12);
    pub const D3DXPT_SAMPLER3D: Self = Self(13);
    pub const D3DXPT_SAMPLERCUBE: Self = Self(14);
    pub const D3DXPT_PIXELSHADER: Self = Self(15);
    pub const D3DXPT_VERTEXSHADER: Self = Self(16);
    pub const D3DXPT_PIXELFRAGMENT: Self = Self(17);
    pub const D3DXPT_VERTEXFRAGMENT: Self = Self(18);
    pub const D3DXPT_UNSUPPORTED: Self = Self(19);
    pub const D3DXPT_FORCE_DWORD: Self = Self(2147483647);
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
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct hlsl_so_object_type(pub ::core::ffi::c_uint);
impl hlsl_so_object_type {
    pub const HLSL_STREAM_OUTPUT_POINT_STREAM: Self = Self(0);
    pub const HLSL_STREAM_OUTPUT_LINE_STREAM: Self = Self(1);
    pub const HLSL_STREAM_OUTPUT_TRIANGLE_STREAM: Self = Self(2);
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
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct hlsl_array_type(pub ::core::ffi::c_uint);
impl hlsl_array_type {
    pub const HLSL_ARRAY_GENERIC: Self = Self(0);
    pub const HLSL_ARRAY_PATCH_INPUT: Self = Self(1);
    pub const HLSL_ARRAY_PATCH_OUTPUT: Self = Self(2);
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
    pub e: C2Rust_Unnamed_11,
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
pub union C2Rust_Unnamed_11 {
    pub numeric: C2Rust_Unnamed_16,
    pub record: C2Rust_Unnamed_15,
    pub array: C2Rust_Unnamed_14,
    pub resource: C2Rust_Unnamed_13,
    pub version: ::core::ffi::c_uint,
    pub so: C2Rust_Unnamed_12,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_12 {
    pub r#type: *mut hlsl_type,
    pub so_type: hlsl_so_object_type,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_13 {
    pub format: *mut hlsl_type,
    pub rasteriser_ordered: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_14 {
    pub r#type: *mut hlsl_type,
    pub elements_count: ::core::ffi::c_uint,
    pub array_type: hlsl_array_type,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_15 {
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
pub struct C2Rust_Unnamed_16 {
    pub r#type: hlsl_base_type,
    pub dimx: ::core::ffi::c_uint,
    pub dimy: ::core::ffi::c_uint,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_block {
    pub instrs: list,
    pub value: *mut hlsl_ir_node,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_src {
    pub node: *mut hlsl_ir_node,
    pub entry: list,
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
pub struct hlsl_reg_reservation {
    pub reg_type: ::core::ffi::c_char,
    pub reg_space: ::core::ffi::c_uint,
    pub reg_index: ::core::ffi::c_uint,
    pub offset_type: ::core::ffi::c_char,
    pub offset_index: ::core::ffi::c_uint,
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
    pub objects_usage: [*mut C2Rust_Unnamed_17; 4],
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
pub struct C2Rust_Unnamed_17 {
    pub used: bool,
    pub uav_read: bool,
    pub uav_atomics: bool,
    pub sampler_dim: hlsl_sampler_dim,
    pub first_sampler_dim_loc: vkd3d_shader_location,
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
    pub output: C2Rust_Unnamed_18,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_18 {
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
pub struct hlsl_deref {
    pub var: *mut hlsl_ir_var,
    pub path_len: ::core::ffi::c_uint,
    pub path: *mut hlsl_src,
    pub rel_offset: hlsl_src,
    pub const_offset: ::core::ffi::c_uint,
    pub data_type: *mut hlsl_type,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_ir_load {
    pub node: hlsl_ir_node,
    pub src: hlsl_deref,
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
pub struct hlsl_ir_stateblock_constant {
    pub node: hlsl_ir_node,
    pub name: *mut ::core::ffi::c_char,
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
    pub builtin_types: C2Rust_Unnamed_19,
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
pub struct C2Rust_Unnamed_19 {
    pub scalar: [*mut hlsl_type; 7],
    pub vector: [[*mut hlsl_type; 4]; 7],
    pub matrix: [[[*mut hlsl_type; 4]; 4]; 7],
    pub sampler: [*mut hlsl_type; 6],
    pub string: *mut hlsl_type,
    pub Void: *mut hlsl_type,
    pub null: *mut hlsl_type,
    pub error: *mut hlsl_type,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct state_block_function_info {
    pub name: *const ::core::ffi::c_char,
    pub min_args: ::core::ffi::c_uint,
    pub max_args: ::core::ffi::c_uint,
    pub components: [function_component; 3],
    pub min_profile: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct function_component {
    pub name: *const ::core::ffi::c_char,
    pub lhs_has_index: bool,
    pub lhs_index: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fx_write_context {
    pub ctx: *mut hlsl_ctx,
    pub unstructured: vkd3d_bytecode_buffer,
    pub structured: vkd3d_bytecode_buffer,
    pub objects: vkd3d_bytecode_buffer,
    pub strings: rb_tree,
    pub types: list,
    pub min_technique_version: ::core::ffi::c_uint,
    pub max_technique_version: ::core::ffi::c_uint,
    pub technique_count: uint32_t,
    pub group_count: uint32_t,
    pub buffer_count: uint32_t,
    pub shared_buffer_count: uint32_t,
    pub numeric_variable_count: uint32_t,
    pub shared_numeric_variable_count: uint32_t,
    pub object_variable_count: uint32_t,
    pub shared_object_count: uint32_t,
    pub shader_count: uint32_t,
    pub parameter_count: uint32_t,
    pub dsv_count: uint32_t,
    pub rtv_count: uint32_t,
    pub texture_count: uint32_t,
    pub uav_count: uint32_t,
    pub sampler_state_count: uint32_t,
    pub depth_stencil_state_count: uint32_t,
    pub rasterizer_state_count: uint32_t,
    pub blend_state_count: uint32_t,
    pub string_count: uint32_t,
    pub inline_shader_count: uint32_t,
    pub status: ::core::ffi::c_int,
    pub child_effect: bool,
    pub include_empty_buffers: bool,
    pub ops: *const fx_write_context_ops,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fx_write_context_ops {
    pub write_string: Option<
        unsafe extern "C" fn(
            *const ::core::ffi::c_char,
            *mut fx_write_context,
        ) -> uint32_t,
    >,
    pub write_technique: Option<
        unsafe extern "C" fn(*mut hlsl_ir_var, *mut fx_write_context) -> (),
    >,
    pub write_pass: Option<
        unsafe extern "C" fn(*mut hlsl_ir_var, *mut fx_write_context) -> (),
    >,
    pub write_annotation: Option<
        unsafe extern "C" fn(*mut hlsl_ir_var, *mut fx_write_context) -> (),
    >,
    pub write_state_assignment: Option<
        unsafe extern "C" fn(
            *const hlsl_ir_var,
            *mut hlsl_state_block_entry,
            *mut fx_write_context,
        ) -> (),
    >,
    pub resolve_state_block_values: Option<
        unsafe extern "C" fn(
            *mut hlsl_ir_var,
            *mut hlsl_state_block_entry,
            *mut fx_write_context,
        ) -> (),
    >,
    pub are_child_effects_supported: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct type_entry {
    pub entry: list,
    pub name: *const ::core::ffi::c_char,
    pub element_type: *const hlsl_type,
    pub elements_count: uint32_t,
    pub unpacked_size: uint32_t,
    pub modifiers: uint32_t,
    pub offset: uint32_t,
    pub shader_type: fx_shader_type,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct fx_shader_type(pub ::core::ffi::c_uint);
impl fx_shader_type {
    pub const FX_SHADER_NONE: Self = Self(0);
    pub const FX4_SHADER: Self = Self(1);
    pub const FX4_SHADER_SO: Self = Self(2);
    pub const FX5_SHADER: Self = Self(3);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct string_entry {
    pub entry: rb_entry,
    pub string: *const ::core::ffi::c_char,
    pub offset: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct field_offsets {
    pub name: uint32_t,
    pub semantic: uint32_t,
    pub offset: uint32_t,
    pub r#type: uint32_t,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct fx_4_buffer_flags(pub ::core::ffi::c_uint);
impl fx_4_buffer_flags {
    pub const IS_TBUFFER: Self = Self(1);
    pub const IS_SINGLE: Self = Self(2);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct replace_state_context {
    pub values: *const rhs_named_value,
    pub var: *mut hlsl_ir_var,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct fx_2_write_type_context {
    pub names: *mut uint32_t,
    pub semantics: *mut uint32_t,
    pub count: uint32_t,
    pub offset: uint32_t,
    pub is_combined_sampler: bool,
    pub fx: *mut fx_write_context,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct fx_2_parameter_flags(pub ::core::ffi::c_uint);
impl fx_2_parameter_flags {
    pub const IS_SHARED: Self = Self(1);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct fx_2_type_constants(pub ::core::ffi::c_uint);
impl fx_2_type_constants {
    pub const FX_2_ASSIGNMENT_CODE_BLOB: Self = Self(0);
    pub const FX_2_ASSIGNMENT_PARAMETER: Self = Self(1);
    pub const FX_2_ASSIGNMENT_ARRAY_SELECTOR: Self = Self(2);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct fxlvm_constants(pub ::core::ffi::c_uint);
impl fxlvm_constants {
    pub const FX_FXLC_COMP_COUNT_MASK: Self = Self(65535);
    pub const FX_FXLC_OPCODE_MASK: Self = Self(2047);
    pub const FX_FXLC_OPCODE_SHIFT: Self = Self(20);
    pub const FX_FXLC_IS_SCALAR_MASK: Self = Self(2147483648);
    pub const FX_FXLC_REG_UNUSED: Self = Self(0);
    pub const FX_FXLC_REG_LITERAL: Self = Self(1);
    pub const FX_FXLC_REG_CB: Self = Self(2);
    pub const FX_FXLC_REG_INPUT: Self = Self(3);
    pub const FX_FXLC_REG_OUTPUT: Self = Self(4);
    pub const FX_FXLC_REG_TEMP: Self = Self(7);
    pub const FX_FXLC_REG_MAX: Self = Self(7);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct fx_4_type_constants(pub ::core::ffi::c_uint);
impl fx_4_type_constants {
    pub const FX_4_NUMERIC_TYPE_FLOAT: Self = Self(1);
    pub const FX_4_NUMERIC_TYPE_INT: Self = Self(2);
    pub const FX_4_NUMERIC_TYPE_UINT: Self = Self(3);
    pub const FX_4_NUMERIC_TYPE_BOOL: Self = Self(4);
    pub const FX_4_NUMERIC_CLASS_SCALAR: Self = Self(1);
    pub const FX_4_NUMERIC_CLASS_VECTOR: Self = Self(2);
    pub const FX_4_NUMERIC_CLASS_MATRIX: Self = Self(3);
    pub const FX_4_NUMERIC_BASE_TYPE_SHIFT: Self = Self(3);
    pub const FX_4_NUMERIC_ROWS_SHIFT: Self = Self(8);
    pub const FX_4_NUMERIC_COLUMNS_SHIFT: Self = Self(11);
    pub const FX_4_NUMERIC_COLUMN_MAJOR_MASK: Self = Self(16384);
    pub const FX_4_HAS_EXPLICIT_BIND_POINT: Self = Self(4);
    pub const FX_4_OBJECT_TYPE_STRING: Self = Self(1);
    pub const FX_4_OBJECT_TYPE_BLEND_STATE: Self = Self(2);
    pub const FX_4_OBJECT_TYPE_DEPTH_STENCIL_STATE: Self = Self(3);
    pub const FX_4_OBJECT_TYPE_RASTERIZER_STATE: Self = Self(4);
    pub const FX_4_OBJECT_TYPE_PIXEL_SHADER: Self = Self(5);
    pub const FX_4_OBJECT_TYPE_VERTEX_SHADER: Self = Self(6);
    pub const FX_4_OBJECT_TYPE_GEOMETRY_SHADER: Self = Self(7);
    pub const FX_4_OBJECT_TYPE_GEOMETRY_SHADER_SO: Self = Self(8);
    pub const FX_4_OBJECT_TYPE_TEXTURE: Self = Self(9);
    pub const FX_4_OBJECT_TYPE_TEXTURE_1D: Self = Self(10);
    pub const FX_4_OBJECT_TYPE_TEXTURE_1DARRAY: Self = Self(11);
    pub const FX_4_OBJECT_TYPE_TEXTURE_2D: Self = Self(12);
    pub const FX_4_OBJECT_TYPE_TEXTURE_2DARRAY: Self = Self(13);
    pub const FX_4_OBJECT_TYPE_TEXTURE_2DMS: Self = Self(14);
    pub const FX_4_OBJECT_TYPE_TEXTURE_2DMSARRAY: Self = Self(15);
    pub const FX_4_OBJECT_TYPE_TEXTURE_3D: Self = Self(16);
    pub const FX_4_OBJECT_TYPE_TEXTURE_CUBE: Self = Self(17);
    pub const FX_4_OBJECT_TYPE_RTV: Self = Self(19);
    pub const FX_4_OBJECT_TYPE_DSV: Self = Self(20);
    pub const FX_4_OBJECT_TYPE_SAMPLER_STATE: Self = Self(21);
    pub const FX_4_OBJECT_TYPE_BUFFER: Self = Self(22);
    pub const FX_4_OBJECT_TYPE_TEXTURE_CUBEARRAY: Self = Self(23);
    pub const FX_5_OBJECT_TYPE_GEOMETRY_SHADER: Self = Self(27);
    pub const FX_5_OBJECT_TYPE_COMPUTE_SHADER: Self = Self(28);
    pub const FX_5_OBJECT_TYPE_HULL_SHADER: Self = Self(29);
    pub const FX_5_OBJECT_TYPE_DOMAIN_SHADER: Self = Self(30);
    pub const FX_5_OBJECT_TYPE_UAV_1D: Self = Self(31);
    pub const FX_5_OBJECT_TYPE_UAV_1DARRAY: Self = Self(32);
    pub const FX_5_OBJECT_TYPE_UAV_2D: Self = Self(33);
    pub const FX_5_OBJECT_TYPE_UAV_2DARRAY: Self = Self(34);
    pub const FX_5_OBJECT_TYPE_UAV_3D: Self = Self(35);
    pub const FX_5_OBJECT_TYPE_UAV_BUFFER: Self = Self(36);
    pub const FX_5_OBJECT_TYPE_SRV_RAW_BUFFER: Self = Self(37);
    pub const FX_5_OBJECT_TYPE_UAV_RAW_BUFFER: Self = Self(38);
    pub const FX_5_OBJECT_TYPE_SRV_STRUCTURED_BUFFER: Self = Self(39);
    pub const FX_5_OBJECT_TYPE_UAV_STRUCTURED_BUFFER: Self = Self(40);
    pub const FX_5_OBJECT_TYPE_SRV_APPEND_STRUCTURED_BUFFER: Self = Self(43);
    pub const FX_5_OBJECT_TYPE_SRV_CONSUME_STRUCTURED_BUFFER: Self = Self(44);
    pub const FX_4_TYPE_CLASS_NUMERIC: Self = Self(1);
    pub const FX_4_TYPE_CLASS_OBJECT: Self = Self(2);
    pub const FX_4_TYPE_CLASS_STRUCT: Self = Self(3);
    pub const FX_4_ASSIGNMENT_CONSTANT: Self = Self(1);
    pub const FX_4_ASSIGNMENT_VARIABLE: Self = Self(2);
    pub const FX_4_ASSIGNMENT_ARRAY_CONSTANT_INDEX: Self = Self(3);
    pub const FX_4_ASSIGNMENT_ARRAY_VARIABLE_INDEX: Self = Self(4);
    pub const FX_4_ASSIGNMENT_INDEX_EXPRESSION: Self = Self(5);
    pub const FX_4_ASSIGNMENT_VALUE_EXPRESSION: Self = Self(6);
    pub const FX_4_ASSIGNMENT_INLINE_SHADER: Self = Self(7);
    pub const FX_5_ASSIGNMENT_INLINE_SHADER: Self = Self(8);
}
pub const VKD3D_DEBUG_ENV_NAME: [::core::ffi::c_char; 19] = unsafe {
    ::core::mem::transmute::<
        [u8; 19],
        [::core::ffi::c_char; 19],
    >(*b"VKD3D_SHADER_DEBUG\0")
};
pub const r#true: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const r#false: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const TAG_CLI4: uint32_t = 'C' as ::core::ffi::c_int as uint32_t
    | ('L' as ::core::ffi::c_int as uint32_t) << 8 as ::core::ffi::c_int
    | ('I' as ::core::ffi::c_int as uint32_t) << 16 as ::core::ffi::c_int
    | ('4' as ::core::ffi::c_int as uint32_t) << 24 as ::core::ffi::c_int;
pub const TAG_CLIT: uint32_t = 'C' as ::core::ffi::c_int as uint32_t
    | ('L' as ::core::ffi::c_int as uint32_t) << 8 as ::core::ffi::c_int
    | ('I' as ::core::ffi::c_int as uint32_t) << 16 as ::core::ffi::c_int
    | ('T' as ::core::ffi::c_int as uint32_t) << 24 as ::core::ffi::c_int;
pub const TAG_CTAB: uint32_t = 'C' as ::core::ffi::c_int as uint32_t
    | ('T' as ::core::ffi::c_int as uint32_t) << 8 as ::core::ffi::c_int
    | ('A' as ::core::ffi::c_int as uint32_t) << 16 as ::core::ffi::c_int
    | ('B' as ::core::ffi::c_int as uint32_t) << 24 as ::core::ffi::c_int;
pub const TAG_FXLC: uint32_t = 'F' as ::core::ffi::c_int as uint32_t
    | ('X' as ::core::ffi::c_int as uint32_t) << 8 as ::core::ffi::c_int
    | ('L' as ::core::ffi::c_int as uint32_t) << 16 as ::core::ffi::c_int
    | ('C' as ::core::ffi::c_int as uint32_t) << 24 as ::core::ffi::c_int;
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
#[inline]
unsafe extern "C" fn list_add_after(mut elem: *mut list, mut to_add: *mut list) {
    (*to_add).next = (*elem).next;
    (*to_add).prev = elem;
    (*(*elem).next).prev = to_add;
    (*elem).next = to_add;
}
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
unsafe extern "C" fn list_init(mut list: *mut list) {
    (*list).prev = list;
    (*list).next = (*list).prev;
}
#[inline]
unsafe extern "C" fn put_u32(
    mut buffer: *mut vkd3d_bytecode_buffer,
    mut value: uint32_t,
) -> size_t {
    return bytecode_put_bytes(
        buffer,
        &raw mut value as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint32_t>(),
    );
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
pub const HLSL_STORAGE_SHARED: ::core::ffi::c_int = 0x8 as ::core::ffi::c_int;
pub const HLSL_STORAGE_UNIFORM: ::core::ffi::c_int = 0x40 as ::core::ffi::c_int;
pub const HLSL_MODIFIER_ROW_MAJOR: ::core::ffi::c_int = 0x200 as ::core::ffi::c_int;
pub const HLSL_MODIFIER_COLUMN_MAJOR: ::core::ffi::c_int = 0x400 as ::core::ffi::c_int;
pub const HLSL_MODIFIER_SINGLE: ::core::ffi::c_int = 0x20000 as ::core::ffi::c_int;
pub const HLSL_MODIFIERS_MAJORITY_MASK: ::core::ffi::c_int = HLSL_MODIFIER_ROW_MAJOR
    | HLSL_MODIFIER_COLUMN_MAJOR;
#[inline]
unsafe extern "C" fn hlsl_version_ge(
    mut ctx: *const hlsl_ctx,
    mut major: ::core::ffi::c_uint,
    mut minor: ::core::ffi::c_uint,
) -> bool {
    return (*(*ctx).profile).major_version > major
        || (*(*ctx).profile).major_version == major
            && (*(*ctx).profile).minor_version >= minor;
}
#[inline]
unsafe extern "C" fn hlsl_version_lt(
    mut ctx: *const hlsl_ctx,
    mut major: ::core::ffi::c_uint,
    mut minor: ::core::ffi::c_uint,
) -> bool {
    return !hlsl_version_ge(ctx, major, minor);
}
#[inline]
unsafe extern "C" fn hlsl_ir_constant(
    mut node: *const hlsl_ir_node,
) -> *mut hlsl_ir_constant {
    if !((*node).r#type.0 == hlsl_ir_node_type::HLSL_IR_CONSTANT.0) {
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
unsafe extern "C" fn hlsl_src_from_node(
    mut src: *mut hlsl_src,
    mut node: *mut hlsl_ir_node,
) {
    (*src).node = node;
    if !node.is_null() {
        list_add_tail(&raw mut (*node).uses, &raw mut (*src).entry);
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
pub const TAG_FX20: ::core::ffi::c_int = 0x46580200 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn put_u32_unaligned(
    mut buffer: *mut vkd3d_bytecode_buffer,
    mut value: uint32_t,
) -> size_t {
    return bytecode_put_bytes_unaligned(
        buffer,
        &raw mut value as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint32_t>(),
    );
}
unsafe extern "C" fn string_storage_compare(
    mut key: *const ::core::ffi::c_void,
    mut entry: *const rb_entry,
) -> ::core::ffi::c_int {
    let mut string_entry: *mut string_entry = (entry as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut string_entry;
    let mut string: *const ::core::ffi::c_char = key as *const ::core::ffi::c_char;
    return strcmp(string, (*string_entry).string);
}
unsafe extern "C" fn string_storage_destroy(
    mut entry: *mut rb_entry,
    mut context: *mut ::core::ffi::c_void,
) {
    let mut string_entry: *mut string_entry = (entry as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut string_entry;
    vkd3d_free(string_entry as *mut ::core::ffi::c_void);
}
static mut function_info: [state_block_function_info; 10] = [
    state_block_function_info {
        name: b"SetBlendState\0".as_ptr() as *const ::core::ffi::c_char,
        min_args: 3 as ::core::ffi::c_uint,
        max_args: 3 as ::core::ffi::c_uint,
        components: [
            function_component {
                name: b"AB_BlendFactor\0".as_ptr() as *const ::core::ffi::c_char,
                lhs_has_index: false,
                lhs_index: 0,
            },
            function_component {
                name: b"AB_SampleMask\0".as_ptr() as *const ::core::ffi::c_char,
                lhs_has_index: false,
                lhs_index: 0,
            },
            function_component {
                name: b"BlendState\0".as_ptr() as *const ::core::ffi::c_char,
                lhs_has_index: false,
                lhs_index: 0,
            },
        ],
        min_profile: 4 as ::core::ffi::c_uint,
    },
    state_block_function_info {
        name: b"SetDepthStencilState\0".as_ptr() as *const ::core::ffi::c_char,
        min_args: 2 as ::core::ffi::c_uint,
        max_args: 2 as ::core::ffi::c_uint,
        components: [
            function_component {
                name: b"DS_StencilRef\0".as_ptr() as *const ::core::ffi::c_char,
                lhs_has_index: false,
                lhs_index: 0,
            },
            function_component {
                name: b"DepthStencilState\0".as_ptr() as *const ::core::ffi::c_char,
                lhs_has_index: false,
                lhs_index: 0,
            },
            function_component {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                lhs_has_index: false,
                lhs_index: 0,
            },
        ],
        min_profile: 4 as ::core::ffi::c_uint,
    },
    state_block_function_info {
        name: b"SetRasterizerState\0".as_ptr() as *const ::core::ffi::c_char,
        min_args: 1 as ::core::ffi::c_uint,
        max_args: 1 as ::core::ffi::c_uint,
        components: [
            function_component {
                name: b"RasterizerState\0".as_ptr() as *const ::core::ffi::c_char,
                lhs_has_index: false,
                lhs_index: 0,
            },
            function_component {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                lhs_has_index: false,
                lhs_index: 0,
            },
            function_component {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                lhs_has_index: false,
                lhs_index: 0,
            },
        ],
        min_profile: 4 as ::core::ffi::c_uint,
    },
    state_block_function_info {
        name: b"SetVertexShader\0".as_ptr() as *const ::core::ffi::c_char,
        min_args: 1 as ::core::ffi::c_uint,
        max_args: 1 as ::core::ffi::c_uint,
        components: [
            function_component {
                name: b"VertexShader\0".as_ptr() as *const ::core::ffi::c_char,
                lhs_has_index: false,
                lhs_index: 0,
            },
            function_component {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                lhs_has_index: false,
                lhs_index: 0,
            },
            function_component {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                lhs_has_index: false,
                lhs_index: 0,
            },
        ],
        min_profile: 4 as ::core::ffi::c_uint,
    },
    state_block_function_info {
        name: b"SetDomainShader\0".as_ptr() as *const ::core::ffi::c_char,
        min_args: 1 as ::core::ffi::c_uint,
        max_args: 1 as ::core::ffi::c_uint,
        components: [
            function_component {
                name: b"DomainShader\0".as_ptr() as *const ::core::ffi::c_char,
                lhs_has_index: false,
                lhs_index: 0,
            },
            function_component {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                lhs_has_index: false,
                lhs_index: 0,
            },
            function_component {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                lhs_has_index: false,
                lhs_index: 0,
            },
        ],
        min_profile: 5 as ::core::ffi::c_uint,
    },
    state_block_function_info {
        name: b"SetHullShader\0".as_ptr() as *const ::core::ffi::c_char,
        min_args: 1 as ::core::ffi::c_uint,
        max_args: 1 as ::core::ffi::c_uint,
        components: [
            function_component {
                name: b"HullShader\0".as_ptr() as *const ::core::ffi::c_char,
                lhs_has_index: false,
                lhs_index: 0,
            },
            function_component {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                lhs_has_index: false,
                lhs_index: 0,
            },
            function_component {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                lhs_has_index: false,
                lhs_index: 0,
            },
        ],
        min_profile: 5 as ::core::ffi::c_uint,
    },
    state_block_function_info {
        name: b"SetGeometryShader\0".as_ptr() as *const ::core::ffi::c_char,
        min_args: 1 as ::core::ffi::c_uint,
        max_args: 1 as ::core::ffi::c_uint,
        components: [
            function_component {
                name: b"GeometryShader\0".as_ptr() as *const ::core::ffi::c_char,
                lhs_has_index: false,
                lhs_index: 0,
            },
            function_component {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                lhs_has_index: false,
                lhs_index: 0,
            },
            function_component {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                lhs_has_index: false,
                lhs_index: 0,
            },
        ],
        min_profile: 4 as ::core::ffi::c_uint,
    },
    state_block_function_info {
        name: b"SetPixelShader\0".as_ptr() as *const ::core::ffi::c_char,
        min_args: 1 as ::core::ffi::c_uint,
        max_args: 1 as ::core::ffi::c_uint,
        components: [
            function_component {
                name: b"PixelShader\0".as_ptr() as *const ::core::ffi::c_char,
                lhs_has_index: false,
                lhs_index: 0,
            },
            function_component {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                lhs_has_index: false,
                lhs_index: 0,
            },
            function_component {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                lhs_has_index: false,
                lhs_index: 0,
            },
        ],
        min_profile: 4 as ::core::ffi::c_uint,
    },
    state_block_function_info {
        name: b"SetComputeShader\0".as_ptr() as *const ::core::ffi::c_char,
        min_args: 1 as ::core::ffi::c_uint,
        max_args: 1 as ::core::ffi::c_uint,
        components: [
            function_component {
                name: b"ComputeShader\0".as_ptr() as *const ::core::ffi::c_char,
                lhs_has_index: false,
                lhs_index: 0,
            },
            function_component {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                lhs_has_index: false,
                lhs_index: 0,
            },
            function_component {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                lhs_has_index: false,
                lhs_index: 0,
            },
        ],
        min_profile: 4 as ::core::ffi::c_uint,
    },
    state_block_function_info {
        name: b"OMSetRenderTargets\0".as_ptr() as *const ::core::ffi::c_char,
        min_args: 2 as ::core::ffi::c_uint,
        max_args: 9 as ::core::ffi::c_uint,
        components: [
            function_component {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                lhs_has_index: false,
                lhs_index: 0,
            },
            function_component {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                lhs_has_index: false,
                lhs_index: 0,
            },
            function_component {
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                lhs_has_index: false,
                lhs_index: 0,
            },
        ],
        min_profile: 4 as ::core::ffi::c_uint,
    },
];
unsafe extern "C" fn get_state_block_function_info(
    mut name: *const ::core::ffi::c_char,
) -> *const state_block_function_info {
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while (i as usize)
        < ::core::mem::size_of::<[state_block_function_info; 10]>()
            .wrapping_div(::core::mem::size_of::<state_block_function_info>())
    {
        if strcmp(name, function_info[i as usize].name) == 0 {
            return (&raw const function_info as *const state_block_function_info)
                .offset(i as isize);
        }
        i = i.wrapping_add(1);
    }
    return ::core::ptr::null::<state_block_function_info>();
}
unsafe extern "C" fn add_function_component(
    mut components: *mut *mut function_component,
    mut name: *const ::core::ffi::c_char,
    mut lhs_has_index: bool,
    mut lhs_index: ::core::ffi::c_uint,
) {
    let mut comp: *mut function_component = *components;
    (*comp).name = name;
    (*comp).lhs_has_index = lhs_has_index;
    (*comp).lhs_index = lhs_index;
    *components = (*components).offset(1 as ::core::ffi::c_int as isize);
}
unsafe extern "C" fn get_state_block_function_components(
    mut info: *const state_block_function_info,
    mut components: *mut function_component,
    mut comp_count: ::core::ffi::c_uint,
) {
    let mut i: ::core::ffi::c_uint = 0;
    if !(comp_count <= (*crate::required(info)).max_args) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"get_state_block_function_components\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"comp_count <= info->max_args\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if (*crate::required(info)).min_args == (*crate::required(info)).max_args {
        let mut c: *const function_component = &raw const (*crate::required(info)).components
            as *const function_component;
        i = 0 as ::core::ffi::c_uint;
        while i < comp_count {
            add_function_component(
                &raw mut components,
                (*c).name,
                (*c).lhs_has_index,
                (*c).lhs_index,
            );
            i = i.wrapping_add(1);
            c = c.offset(1);
        }
        return;
    }
    if strcmp(
        (*crate::required(info)).name,
        b"OMSetRenderTargets\0".as_ptr() as *const ::core::ffi::c_char,
    ) == 0
    {
        i = 0 as ::core::ffi::c_uint;
        while i < comp_count.wrapping_sub(2 as ::core::ffi::c_uint) {
            add_function_component(
                &raw mut components,
                b"RenderTargetView\0".as_ptr() as *const ::core::ffi::c_char,
                r#true != 0,
                i.wrapping_add(1 as ::core::ffi::c_uint),
            );
            i = i.wrapping_add(1);
        }
        add_function_component(
            &raw mut components,
            b"DepthStencilView\0".as_ptr() as *const ::core::ffi::c_char,
            r#false != 0,
            0 as ::core::ffi::c_uint,
        );
        add_function_component(
            &raw mut components,
            b"RenderTargetView\0".as_ptr() as *const ::core::ffi::c_char,
            r#true != 0,
            0 as ::core::ffi::c_uint,
        );
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_validate_state_block_entry(
    mut ctx: *mut hlsl_ctx,
    mut entry: *mut hlsl_state_block_entry,
    mut loc: *const vkd3d_shader_location,
) -> bool {
    if (*entry).is_function_call {
        let mut info: *const state_block_function_info = get_state_block_function_info(
            (*entry).name,
        );
        if info.is_null() {
            hlsl_error_(
                ctx,
                loc,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_INVALID_STATE_BLOCK_ENTRY,
                b"hlsl_validate_state_block_entry\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Invalid state block function '%s'.\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*entry).name) as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
            return r#false != 0;
        }
        if (*entry).args_count < (*crate::required(info)).min_args
            || (*entry).args_count > (*crate::required(info)).max_args
        {
            if (*crate::required(info)).min_args == (*crate::required(info)).max_args {
                hlsl_error_(
                    ctx,
                    loc,
                    vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_INVALID_STATE_BLOCK_ENTRY,
                    b"hlsl_validate_state_block_entry\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Invalid argument count for state block function '%s' (expected %u).\0"
                        .as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: ((*entry).name) as *const ::core::ffi::c_void,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*crate::required(info)).min_args) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
            } else {
                hlsl_error_(
                    ctx,
                    loc,
                    vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_INVALID_STATE_BLOCK_ENTRY,
                    b"hlsl_validate_state_block_entry\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Invalid argument count for state block function '%s' (expected from %u to %u).\0"
                        .as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: ((*entry).name) as *const ::core::ffi::c_void,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*crate::required(info)).min_args) as u32 as u64,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*crate::required(info)).max_args) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
            }
            return r#false != 0;
        }
    }
    return r#true != 0;
}
unsafe extern "C" fn set_status(
    mut fx: *mut fx_write_context,
    mut status: ::core::ffi::c_int,
) {
    if (*fx).status < 0 as ::core::ffi::c_int {
        return;
    }
    if status < 0 as ::core::ffi::c_int {
        (*fx).status = status;
    }
}
unsafe extern "C" fn write_string(
    mut string: *const ::core::ffi::c_char,
    mut fx: *mut fx_write_context,
) -> uint32_t {
    return (*(*fx).ops).write_string.expect("non-null function pointer")(string, fx);
}
unsafe extern "C" fn write_pass(
    mut var: *mut hlsl_ir_var,
    mut fx: *mut fx_write_context,
) {
    (*(*fx).ops).write_pass.expect("non-null function pointer")(var, fx);
}
unsafe extern "C" fn write_state_assignment(
    mut var: *const hlsl_ir_var,
    mut entry: *mut hlsl_state_block_entry,
    mut fx: *mut fx_write_context,
) {
    (*(*fx).ops)
        .write_state_assignment
        .expect("non-null function pointer")(var, entry, fx);
}
unsafe extern "C" fn resolve_state_block_values(
    mut var: *mut hlsl_ir_var,
    mut entry: *mut hlsl_state_block_entry,
    mut fx: *mut fx_write_context,
) {
    (*(*fx).ops)
        .resolve_state_block_values
        .expect("non-null function pointer")(var, entry, fx);
}
unsafe extern "C" fn write_annotations(
    mut scope: *mut hlsl_scope,
    mut fx: *mut fx_write_context,
) -> uint32_t {
    let mut ctx: *mut hlsl_ctx = (*fx).ctx;
    let mut v: *mut hlsl_ir_var = ::core::ptr::null_mut::<hlsl_ir_var>();
    let mut count: uint32_t = 0 as uint32_t;
    if scope.is_null() {
        return 0 as uint32_t;
    }
    v = ((*crate::required(scope)).vars.next as *mut ::core::ffi::c_char)
        .offset(-(112 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_var;
    while &raw mut (*v).scope_entry != &raw mut (*crate::required(scope)).vars {
        if (*v).default_values.is_null() {
            hlsl_error_(
                ctx,
                &raw mut (*v).loc,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_INVALID_SYNTAX,
                b"write_annotations\0".as_ptr() as *const ::core::ffi::c_char,
                b"Annotation variable is missing default value.\0".as_ptr()
                    as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        (*(*fx).ops).write_annotation.expect("non-null function pointer")(v, fx);
        count = count.wrapping_add(1);
        v = ((*v).scope_entry.next as *mut ::core::ffi::c_char)
            .offset(-(112 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_var;
    }
    return count;
}
unsafe extern "C" fn write_fx_4_annotations(
    mut scope: *mut hlsl_scope,
    mut fx: *mut fx_write_context,
) {
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut (*fx).structured;
    let mut count_offset: uint32_t = 0;
    let mut count: uint32_t = 0;
    count_offset = put_u32(buffer, 0 as uint32_t) as uint32_t;
    count = write_annotations(scope, fx);
    set_u32(buffer, count_offset as size_t, count);
}
unsafe extern "C" fn write_type(
    mut r#type: *const type_entry,
    mut fx: *mut fx_write_context,
) -> uint32_t {
    let mut type_entry: *mut type_entry = ::core::ptr::null_mut::<type_entry>();
    let mut offset: uint32_t = 0;
    if !(*r#type).name.is_null() {
        type_entry = ((*fx).types.next as *mut ::core::ffi::c_char)
            .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut type_entry;
        while &raw mut (*type_entry).entry != &raw mut (*fx).types {
            if strcmp((*type_entry).name, (*r#type).name) == 0 {
                if (*type_entry).elements_count == (*r#type).elements_count {
                    if (*type_entry).modifiers == (*r#type).modifiers {
                        if (*type_entry).shader_type.0 == (*r#type).shader_type.0 {
                            return (*type_entry).offset;
                        }
                    }
                }
            }
            type_entry = ((*type_entry).entry.next as *mut ::core::ffi::c_char)
                .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut type_entry;
        }
    }
    offset = write_fx_4_type(r#type, fx);
    if (*r#type).name.is_null() {
        return offset;
    }
    type_entry = hlsl_alloc((*fx).ctx, ::core::mem::size_of::<type_entry>())
        as *mut type_entry;
    if type_entry.is_null() {
        return offset;
    }
    *type_entry = *r#type;
    (*type_entry).offset = offset;
    list_add_tail(&raw mut (*fx).types, &raw mut (*type_entry).entry);
    return offset;
}
unsafe extern "C" fn type_entry_from_type(
    mut e: *mut type_entry,
    mut r#type: *const hlsl_type,
    mut fx: *const fx_write_context,
) {
    let mut element_type: *const hlsl_type = hlsl_get_multiarray_element_type(r#type);
    if !((*(*(*fx).ctx).profile).major_version >= 4 as ::core::ffi::c_uint) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"type_entry_from_type\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"fx->ctx->profile->major_version >= 4\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    *e = type_entry {
        entry: list {
            next: ::core::ptr::null_mut::<list>(),
            prev: ::core::ptr::null_mut::<list>(),
        },
        name: get_fx_4_type_name(element_type),
        element_type: element_type,
        elements_count: if (*r#type).class.0 == hlsl_type_class::HLSL_CLASS_ARRAY.0 {
            hlsl_get_multiarray_size(r#type) as uint32_t
        } else {
            0 as uint32_t
        },
        unpacked_size: ((*r#type)
            .reg_size[hlsl_regset::HLSL_REGSET_NUMERIC.0 as ::core::ffi::c_int as usize]
            as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_float>()) as uint32_t,
        modifiers: (*element_type).modifiers & HLSL_MODIFIERS_MAJORITY_MASK as uint32_t,
        offset: 0,
        shader_type: fx_shader_type::FX_SHADER_NONE,
    };
}
unsafe extern "C" fn get_shader_type(
    mut shader: *mut hlsl_ir_var,
    mut fx: *mut fx_write_context,
) -> fx_shader_type {
    let mut r#type: *const hlsl_type = hlsl_get_multiarray_element_type(
        (*shader).data_type,
    );
    let mut elements_count: uint32_t = hlsl_get_multiarray_size((*shader).data_type)
        as uint32_t;
    let mut shader_type: fx_shader_type = fx_shader_type::FX4_SHADER;
    let mut ctx: *mut hlsl_ctx = (*fx).ctx;
    match (*r#type).class {
        hlsl_type_class::HLSL_CLASS_PIXEL_SHADER
        | hlsl_type_class::HLSL_CLASS_VERTEX_SHADER => return fx_shader_type::FX4_SHADER,
        hlsl_type_class::HLSL_CLASS_HULL_SHADER
        | hlsl_type_class::HLSL_CLASS_COMPUTE_SHADER
        | hlsl_type_class::HLSL_CLASS_DOMAIN_SHADER => return fx_shader_type::FX5_SHADER,
        hlsl_type_class::HLSL_CLASS_GEOMETRY_SHADER => {}
        _ => return fx_shader_type::FX_SHADER_NONE,
    }
    let mut i: size_t = 0 as size_t;
    while i < elements_count as size_t {
        let mut compile: *mut hlsl_ir_compile = ::core::ptr::null_mut::<
            hlsl_ir_compile,
        >();
        if !((*shader).default_values.is_null()
            || {
                compile = (*(*shader).default_values.offset(i as isize)).shader
                    as *mut hlsl_ir_compile;
                compile.is_null()
            } || (*compile).output.count == 0)
        {
            if (*compile).output.count > 1 as ::core::ffi::c_uint {
                shader_type = fx_shader_type::FX5_SHADER;
                break;
            } else {
                shader_type = fx_shader_type::FX4_SHADER_SO;
            }
        }
        i = i.wrapping_add(1);
    }
    if shader_type.0 == fx_shader_type::FX5_SHADER.0
        && hlsl_version_lt(ctx, 5 as ::core::ffi::c_uint, 0 as ::core::ffi::c_uint)
            as ::core::ffi::c_int != 0
    {
        hlsl_error_(
            ctx,
            &raw mut (*shader).loc,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_INCOMPATIBLE_PROFILE,
            b"get_shader_type\0".as_ptr() as *const ::core::ffi::c_char,
            b"Multi-stream output is not supported by the fx_4_0 profile.\0".as_ptr()
                as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    return shader_type;
}
unsafe extern "C" fn write_var_type(
    mut var: *mut hlsl_ir_var,
    mut fx: *mut fx_write_context,
) -> uint32_t {
    let mut entry: type_entry = type_entry {
        entry: list {
            next: ::core::ptr::null_mut::<list>(),
            prev: ::core::ptr::null_mut::<list>(),
        },
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        element_type: ::core::ptr::null::<hlsl_type>(),
        elements_count: 0,
        unpacked_size: 0,
        modifiers: 0,
        offset: 0,
        shader_type: fx_shader_type::FX_SHADER_NONE,
    };
    type_entry_from_type(&raw mut entry, (*var).data_type, fx);
    entry.shader_type = get_shader_type(var, fx);
    return write_type(&raw mut entry, fx);
}
unsafe extern "C" fn fx_write_context_init(
    mut ctx: *mut hlsl_ctx,
    mut ops: *const fx_write_context_ops,
    mut fx: *mut fx_write_context,
) {
    let mut version: ::core::ffi::c_uint = (*(*ctx).profile).major_version;
    let mut var: *mut hlsl_ir_var = ::core::ptr::null_mut::<hlsl_ir_var>();
    memset(
        fx as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<fx_write_context>(),
    );
    (*fx).ctx = ctx;
    (*fx).ops = ops;
    if version == 2 as ::core::ffi::c_uint {
        (*fx).min_technique_version = 9 as ::core::ffi::c_uint;
        (*fx).max_technique_version = 9 as ::core::ffi::c_uint;
    } else if version == 4 as ::core::ffi::c_uint {
        (*fx).min_technique_version = 10 as ::core::ffi::c_uint;
        (*fx).max_technique_version = 10 as ::core::ffi::c_uint;
    } else if version == 5 as ::core::ffi::c_uint {
        (*fx).min_technique_version = 10 as ::core::ffi::c_uint;
        (*fx).max_technique_version = 11 as ::core::ffi::c_uint;
    }
    rb_init(
        &raw mut (*fx).strings,
        Some(
            string_storage_compare
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const rb_entry,
                ) -> ::core::ffi::c_int,
        ),
    );
    list_init(&raw mut (*fx).types);
    (*fx).child_effect = (*(*fx).ops).are_child_effects_supported as ::core::ffi::c_int
        != 0 && (*ctx).compile_info.child_effect() as ::core::ffi::c_int != 0;
    (*fx).include_empty_buffers = version == 4 as ::core::ffi::c_uint
        && (*ctx).compile_info.include_empty_buffers() as ::core::ffi::c_int != 0;
    var = ((*(*ctx).globals).vars.next as *mut ::core::ffi::c_char)
        .offset(-(112 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_var;
    while &raw mut (*var).scope_entry != &raw mut (*(*ctx).globals).vars {
        if (*var).storage_modifiers & HLSL_STORAGE_UNIFORM as uint32_t != 0 {
            list_add_tail(&raw mut (*ctx).extern_vars, &raw mut (*var).extern_entry);
            (*var).set_is_uniform(1 as uint32_t as uint32_t);
        }
        var = ((*var).scope_entry.next as *mut ::core::ffi::c_char)
            .offset(-(112 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_var;
    }
    hlsl_calculate_buffer_offsets((*fx).ctx);
}
unsafe extern "C" fn fx_write_context_cleanup(
    mut fx: *mut fx_write_context,
) -> ::core::ffi::c_int {
    let mut r#type: *mut type_entry = ::core::ptr::null_mut::<type_entry>();
    let mut next_type: *mut type_entry = ::core::ptr::null_mut::<type_entry>();
    rb_destroy(
        &raw mut (*fx).strings,
        Some(
            string_storage_destroy
                as unsafe extern "C" fn(*mut rb_entry, *mut ::core::ffi::c_void) -> (),
        ),
        NULL,
    );
    r#type = ((*fx).types.next as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut type_entry;
    next_type = ((*r#type).entry.next as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut type_entry;
    while &raw mut (*r#type).entry != &raw mut (*fx).types {
        list_remove(&raw mut (*r#type).entry);
        vkd3d_free(r#type as *mut ::core::ffi::c_void);
        r#type = next_type;
        next_type = ((*r#type).entry.next as *mut ::core::ffi::c_char)
            .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut type_entry;
    }
    return (*(*fx).ctx).result;
}
unsafe extern "C" fn technique_matches_version(
    mut var: *const hlsl_ir_var,
    mut fx: *const fx_write_context,
) -> bool {
    let mut r#type: *const hlsl_type = (*var).data_type;
    if (*r#type).class.0 != hlsl_type_class::HLSL_CLASS_TECHNIQUE.0 {
        return r#false != 0;
    }
    return (*r#type).e.version >= (*fx).min_technique_version
        && (*r#type).e.version <= (*fx).max_technique_version;
}
unsafe extern "C" fn write_fx_4_string(
    mut string: *const ::core::ffi::c_char,
    mut fx: *mut fx_write_context,
) -> uint32_t {
    let mut string_entry: *mut string_entry = ::core::ptr::null_mut::<string_entry>();
    let mut entry: *mut rb_entry = ::core::ptr::null_mut::<rb_entry>();
    if string.is_null() {
        return 0 as uint32_t;
    }
    entry = rb_get(&raw mut (*fx).strings, string as *const ::core::ffi::c_void);
    if !entry.is_null() {
        string_entry = (entry as *mut ::core::ffi::c_char)
            .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut string_entry;
        return (*string_entry).offset;
    }
    string_entry = hlsl_alloc((*fx).ctx, ::core::mem::size_of::<string_entry>())
        as *mut string_entry;
    if string_entry.is_null() {
        return 0 as uint32_t;
    }
    (*string_entry).offset = bytecode_put_bytes_unaligned(
        &raw mut (*fx).unstructured,
        string as *const ::core::ffi::c_void,
        strlen(string).wrapping_add(1 as size_t),
    ) as uint32_t;
    (*string_entry).string = string;
    rb_put(
        &raw mut (*fx).strings,
        string as *const ::core::ffi::c_void,
        &raw mut (*string_entry).entry,
    );
    return (*string_entry).offset;
}
unsafe extern "C" fn write_fx_4_pass(
    mut var: *mut hlsl_ir_var,
    mut fx: *mut fx_write_context,
) {
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut (*fx).structured;
    let mut name_offset: uint32_t = 0;
    let mut count_offset: uint32_t = 0;
    let mut count: uint32_t = 0;
    name_offset = write_string((*var).name, fx);
    put_u32(buffer, name_offset);
    count_offset = put_u32(buffer, 0 as uint32_t) as uint32_t;
    fx_4_decompose_state_blocks(var, fx);
    write_fx_4_annotations((*var).annotations, fx);
    count = write_state_block(var, 0 as ::core::ffi::c_uint, fx);
    set_u32(buffer, count_offset as size_t, count);
}
unsafe extern "C" fn write_fx_2_annotations(
    mut var: *mut hlsl_ir_var,
    mut count_offset: uint32_t,
    mut fx: *mut fx_write_context,
) {
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut (*fx).structured;
    let mut count: uint32_t = 0;
    count = write_annotations((*var).annotations, fx);
    set_u32(buffer, count_offset as size_t, count);
}
static mut fx_2_zenable_values: [rhs_named_value; 2] = [
    rhs_named_value {
        name: b"USEW\0".as_ptr() as *const ::core::ffi::c_char,
        value: 2 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        value: 0,
    },
];
static mut fx_2_fillmode_values: [rhs_named_value; 4] = [
    rhs_named_value {
        name: b"POINT\0".as_ptr() as *const ::core::ffi::c_char,
        value: 1 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"WIREFRAME\0".as_ptr() as *const ::core::ffi::c_char,
        value: 2 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"SOLID\0".as_ptr() as *const ::core::ffi::c_char,
        value: 3 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        value: 0,
    },
];
static mut fx_2_shademode_values: [rhs_named_value; 4] = [
    rhs_named_value {
        name: b"FLAT\0".as_ptr() as *const ::core::ffi::c_char,
        value: 1 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"GOURAUD\0".as_ptr() as *const ::core::ffi::c_char,
        value: 2 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"PHONG\0".as_ptr() as *const ::core::ffi::c_char,
        value: 3 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        value: 0,
    },
];
static mut fx_2_blendmode_values: [rhs_named_value; 18] = [
    rhs_named_value {
        name: b"ZERO\0".as_ptr() as *const ::core::ffi::c_char,
        value: 1 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"ONE\0".as_ptr() as *const ::core::ffi::c_char,
        value: 2 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"SRCCOLOR\0".as_ptr() as *const ::core::ffi::c_char,
        value: 3 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"INVSRCCOLOR\0".as_ptr() as *const ::core::ffi::c_char,
        value: 4 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"SRCALPHA\0".as_ptr() as *const ::core::ffi::c_char,
        value: 5 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"INVSRCALPHA\0".as_ptr() as *const ::core::ffi::c_char,
        value: 6 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"DESTALPHA\0".as_ptr() as *const ::core::ffi::c_char,
        value: 7 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"INVDESTALPHA\0".as_ptr() as *const ::core::ffi::c_char,
        value: 8 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"DESTCOLOR\0".as_ptr() as *const ::core::ffi::c_char,
        value: 9 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"INVDESTCOLOR\0".as_ptr() as *const ::core::ffi::c_char,
        value: 10 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"SRCALPHASAT\0".as_ptr() as *const ::core::ffi::c_char,
        value: 11 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"BOTHSRCALPHA\0".as_ptr() as *const ::core::ffi::c_char,
        value: 12 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"BOTHINVSRCALPHA\0".as_ptr() as *const ::core::ffi::c_char,
        value: 13 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"BLENDFACTOR\0".as_ptr() as *const ::core::ffi::c_char,
        value: 14 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"INVBLENDFACTOR\0".as_ptr() as *const ::core::ffi::c_char,
        value: 15 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"SRCCOLOR2\0".as_ptr() as *const ::core::ffi::c_char,
        value: 16 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"INVSRCCOLOR2\0".as_ptr() as *const ::core::ffi::c_char,
        value: 17 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        value: 0,
    },
];
static mut fx_2_cullmode_values: [rhs_named_value; 4] = [
    rhs_named_value {
        name: b"NONE\0".as_ptr() as *const ::core::ffi::c_char,
        value: 1 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"CW\0".as_ptr() as *const ::core::ffi::c_char,
        value: 2 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"CCW\0".as_ptr() as *const ::core::ffi::c_char,
        value: 3 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        value: 0,
    },
];
static mut fx_2_cmpfunc_values: [rhs_named_value; 9] = [
    rhs_named_value {
        name: b"NEVER\0".as_ptr() as *const ::core::ffi::c_char,
        value: 1 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"LESS\0".as_ptr() as *const ::core::ffi::c_char,
        value: 2 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"EQUAL\0".as_ptr() as *const ::core::ffi::c_char,
        value: 3 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"LESSEQUAL\0".as_ptr() as *const ::core::ffi::c_char,
        value: 4 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"GREATER\0".as_ptr() as *const ::core::ffi::c_char,
        value: 5 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"NOTEQUAL\0".as_ptr() as *const ::core::ffi::c_char,
        value: 6 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"GREATEREQUAL\0".as_ptr() as *const ::core::ffi::c_char,
        value: 7 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"ALWAYS\0".as_ptr() as *const ::core::ffi::c_char,
        value: 8 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        value: 0,
    },
];
static mut fx_2_fogmode_values: [rhs_named_value; 5] = [
    rhs_named_value {
        name: b"NONE\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"EXP\0".as_ptr() as *const ::core::ffi::c_char,
        value: 1 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"EXP2\0".as_ptr() as *const ::core::ffi::c_char,
        value: 2 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"LINEAR\0".as_ptr() as *const ::core::ffi::c_char,
        value: 3 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        value: 0,
    },
];
static mut fx_2_stencilcaps_values: [rhs_named_value; 10] = [
    rhs_named_value {
        name: b"KEEP\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x1 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"ZERO\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x2 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"REPLACE\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x4 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"INCRSAT\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x8 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"DECRSAT\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x10 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"INVERT\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x20 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"INCR\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x40 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"DECR\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x80 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"TWOSIDED\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x100 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        value: 0,
    },
];
static mut fx_2_wrap_values: [rhs_named_value; 8] = [
    rhs_named_value {
        name: b"COORD_0\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x1 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"COORD_1\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x2 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"COORD_2\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x4 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"COORD_3\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x8 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"U\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x1 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"V\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x2 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"W\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x4 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        value: 0,
    },
];
static mut fx_2_materialcolorsource_values: [rhs_named_value; 4] = [
    rhs_named_value {
        name: b"MATERIAL\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"COORD1\0".as_ptr() as *const ::core::ffi::c_char,
        value: 1 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"COORD2\0".as_ptr() as *const ::core::ffi::c_char,
        value: 2 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        value: 0,
    },
];
static mut fx_2_vertexblend_values: [rhs_named_value; 7] = [
    rhs_named_value {
        name: b"DISABLE\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"1WEIGHTS\0".as_ptr() as *const ::core::ffi::c_char,
        value: 1 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"2WEIGHTS\0".as_ptr() as *const ::core::ffi::c_char,
        value: 2 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"3WEIGHTS\0".as_ptr() as *const ::core::ffi::c_char,
        value: 3 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"TWEENING\0".as_ptr() as *const ::core::ffi::c_char,
        value: 255 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"0WEIGHTS\0".as_ptr() as *const ::core::ffi::c_char,
        value: 256 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        value: 0,
    },
];
static mut fx_2_clipplane_values: [rhs_named_value; 7] = [
    rhs_named_value {
        name: b"CLIPPLANE0\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x1 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"CLIPPLANE1\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x2 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"CLIPPLANE2\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x4 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"CLIPPLANE3\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x8 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"CLIPPLANE4\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x10 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"CLIPPLANE5\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x20 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        value: 0,
    },
];
static mut fx_2_patchedgestyle_values: [rhs_named_value; 3] = [
    rhs_named_value {
        name: b"DISCRETE\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"CONTINUOUS\0".as_ptr() as *const ::core::ffi::c_char,
        value: 1 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        value: 0,
    },
];
static mut fx_2_colorwriteenable_values: [rhs_named_value; 5] = [
    rhs_named_value {
        name: b"RED\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x1 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"GREEN\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x2 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"BLUE\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x4 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"ALPHA\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x8 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        value: 0,
    },
];
static mut fx_2_blendop_values: [rhs_named_value; 6] = [
    rhs_named_value {
        name: b"ADD\0".as_ptr() as *const ::core::ffi::c_char,
        value: 1 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"SUBTRACT\0".as_ptr() as *const ::core::ffi::c_char,
        value: 2 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"REVSUBTRACT\0".as_ptr() as *const ::core::ffi::c_char,
        value: 3 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"MIN\0".as_ptr() as *const ::core::ffi::c_char,
        value: 4 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"MAX\0".as_ptr() as *const ::core::ffi::c_char,
        value: 5 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        value: 0,
    },
];
static mut fx_2_degree_values: [rhs_named_value; 5] = [
    rhs_named_value {
        name: b"LINEAR\0".as_ptr() as *const ::core::ffi::c_char,
        value: 1 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"QUADRATIC\0".as_ptr() as *const ::core::ffi::c_char,
        value: 2 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"CUBIC\0".as_ptr() as *const ::core::ffi::c_char,
        value: 3 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"QUINTIC\0".as_ptr() as *const ::core::ffi::c_char,
        value: 4 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        value: 0,
    },
];
static mut fx_2_textureop_values: [rhs_named_value; 27] = [
    rhs_named_value {
        name: b"DISABLE\0".as_ptr() as *const ::core::ffi::c_char,
        value: 1 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"SELECTARG1\0".as_ptr() as *const ::core::ffi::c_char,
        value: 2 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"SELECTARG2\0".as_ptr() as *const ::core::ffi::c_char,
        value: 3 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"MODULATE\0".as_ptr() as *const ::core::ffi::c_char,
        value: 4 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"MODULATE2X\0".as_ptr() as *const ::core::ffi::c_char,
        value: 5 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"MODULATE4X\0".as_ptr() as *const ::core::ffi::c_char,
        value: 6 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"ADD\0".as_ptr() as *const ::core::ffi::c_char,
        value: 7 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"ADDSIGNED\0".as_ptr() as *const ::core::ffi::c_char,
        value: 8 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"ADDSIGNED2X\0".as_ptr() as *const ::core::ffi::c_char,
        value: 9 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"SUBTRACT\0".as_ptr() as *const ::core::ffi::c_char,
        value: 10 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"ADDSMOOTH\0".as_ptr() as *const ::core::ffi::c_char,
        value: 11 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"BLENDDIFFUSEALPHA\0".as_ptr() as *const ::core::ffi::c_char,
        value: 12 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"BLENDTEXTUREALPHA\0".as_ptr() as *const ::core::ffi::c_char,
        value: 13 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"BLENDFACTORALPHA\0".as_ptr() as *const ::core::ffi::c_char,
        value: 14 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"BLENDTEXTUREALPHAPM\0".as_ptr() as *const ::core::ffi::c_char,
        value: 15 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"BLENDCURRENTALPHA\0".as_ptr() as *const ::core::ffi::c_char,
        value: 16 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"PREMODULATE\0".as_ptr() as *const ::core::ffi::c_char,
        value: 17 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"MODULATEALPHA_ADDCOLOR\0".as_ptr() as *const ::core::ffi::c_char,
        value: 18 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"MODULATECOLOR_ADDALPHA\0".as_ptr() as *const ::core::ffi::c_char,
        value: 19 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"MODULATEINVALPHA_ADDCOLOR\0".as_ptr() as *const ::core::ffi::c_char,
        value: 20 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"MODULATEINVCOLOR_ADDALPHA\0".as_ptr() as *const ::core::ffi::c_char,
        value: 21 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"BUMPENVMAP\0".as_ptr() as *const ::core::ffi::c_char,
        value: 22 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"BUMPENVMAPLUMINANCE\0".as_ptr() as *const ::core::ffi::c_char,
        value: 23 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"DOTPRODUCT3\0".as_ptr() as *const ::core::ffi::c_char,
        value: 24 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"MULTIPLYADD\0".as_ptr() as *const ::core::ffi::c_char,
        value: 25 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"LERP\0".as_ptr() as *const ::core::ffi::c_char,
        value: 26 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        value: 0,
    },
];
static mut fx_2_colorarg_values: [rhs_named_value; 10] = [
    rhs_named_value {
        name: b"DIFFUSE\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"CURRENT\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x1 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"TEXTURE\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x2 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"TFACTOR\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x3 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"SPECULAR\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x4 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"TEMP\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x5 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"CONSTANT\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x6 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"COMPLEMENT\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x10 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"ALPHAREPLICATE\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x20 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        value: 0,
    },
];
static mut fx_2_texturetransform_values: [rhs_named_value; 7] = [
    rhs_named_value {
        name: b"DISABLE\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"COUNT1\0".as_ptr() as *const ::core::ffi::c_char,
        value: 1 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"COUNT2\0".as_ptr() as *const ::core::ffi::c_char,
        value: 2 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"COUNT3\0".as_ptr() as *const ::core::ffi::c_char,
        value: 3 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"COUNT4\0".as_ptr() as *const ::core::ffi::c_char,
        value: 4 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"PROJECTED\0".as_ptr() as *const ::core::ffi::c_char,
        value: 256 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        value: 0,
    },
];
static mut fx_2_lighttype_values: [rhs_named_value; 4] = [
    rhs_named_value {
        name: b"POINT\0".as_ptr() as *const ::core::ffi::c_char,
        value: 1 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"SPOT\0".as_ptr() as *const ::core::ffi::c_char,
        value: 2 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"DIRECTIONAL\0".as_ptr() as *const ::core::ffi::c_char,
        value: 3 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        value: 0,
    },
];
static mut fx_2_address_values: [rhs_named_value; 6] = [
    rhs_named_value {
        name: b"WRAP\0".as_ptr() as *const ::core::ffi::c_char,
        value: 1 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"MIRROR\0".as_ptr() as *const ::core::ffi::c_char,
        value: 2 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"CLAMP\0".as_ptr() as *const ::core::ffi::c_char,
        value: 3 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"BORDER\0".as_ptr() as *const ::core::ffi::c_char,
        value: 4 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"MIRROR_ONCE\0".as_ptr() as *const ::core::ffi::c_char,
        value: 5 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        value: 0,
    },
];
static mut fx_2_filter_values: [rhs_named_value; 8] = [
    rhs_named_value {
        name: b"NONE\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"POINT\0".as_ptr() as *const ::core::ffi::c_char,
        value: 1 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"LINEAR\0".as_ptr() as *const ::core::ffi::c_char,
        value: 2 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"ANISOTROPIC\0".as_ptr() as *const ::core::ffi::c_char,
        value: 3 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"PYRAMIDALQUAD\0".as_ptr() as *const ::core::ffi::c_char,
        value: 6 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"GAUSSIANQUAD\0".as_ptr() as *const ::core::ffi::c_char,
        value: 7 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"CONVOLUTIONMONO\0".as_ptr() as *const ::core::ffi::c_char,
        value: 8 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        value: 0,
    },
];
static mut fx_2_pass_states: [fx_state; 177] = [
    fx_state {
        name: b"ZEnable\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 0 as uint32_t,
        values: &raw const fx_2_zenable_values as *const rhs_named_value,
    },
    fx_state {
        name: b"FillMode\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 1 as uint32_t,
        values: &raw const fx_2_fillmode_values as *const rhs_named_value,
    },
    fx_state {
        name: b"ShadeMode\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 2 as uint32_t,
        values: &raw const fx_2_shademode_values as *const rhs_named_value,
    },
    fx_state {
        name: b"ZWriteEnable\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 3 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"AlphaTestEnable\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 4 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"LastPixel\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 5 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"SrcBlend\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 6 as uint32_t,
        values: &raw const fx_2_blendmode_values as *const rhs_named_value,
    },
    fx_state {
        name: b"DestBlend\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 7 as uint32_t,
        values: &raw const fx_2_blendmode_values as *const rhs_named_value,
    },
    fx_state {
        name: b"CullMode\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 8 as uint32_t,
        values: &raw const fx_2_cullmode_values as *const rhs_named_value,
    },
    fx_state {
        name: b"ZFunc\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 9 as uint32_t,
        values: &raw const fx_2_cmpfunc_values as *const rhs_named_value,
    },
    fx_state {
        name: b"AlphaRef\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 10 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"AlphaFunc\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 11 as uint32_t,
        values: &raw const fx_2_cmpfunc_values as *const rhs_named_value,
    },
    fx_state {
        name: b"DitherEnable\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 12 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"AlphaBlendEnable\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 13 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"FogEnable\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 14 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"SpecularEnable\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 15 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"FogColor\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 16 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"FogTableMode\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 17 as uint32_t,
        values: &raw const fx_2_fogmode_values as *const rhs_named_value,
    },
    fx_state {
        name: b"FogStart\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 18 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"FogEnd\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 19 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"FogDensity\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 20 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"RangeFogEnable\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 21 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"StencilEnable\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 22 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"StencilFail\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 23 as uint32_t,
        values: &raw const fx_2_stencilcaps_values as *const rhs_named_value,
    },
    fx_state {
        name: b"StencilZFail\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 24 as uint32_t,
        values: &raw const fx_2_stencilcaps_values as *const rhs_named_value,
    },
    fx_state {
        name: b"StencilPass\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 25 as uint32_t,
        values: &raw const fx_2_stencilcaps_values as *const rhs_named_value,
    },
    fx_state {
        name: b"StencilFunc\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 26 as uint32_t,
        values: &raw const fx_2_cmpfunc_values as *const rhs_named_value,
    },
    fx_state {
        name: b"StencilRef\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 27 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"StencilMask\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 28 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"StencilWriteMask\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 29 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"TextureFactor\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 30 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"Wrap0\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 31 as uint32_t,
        values: &raw const fx_2_wrap_values as *const rhs_named_value,
    },
    fx_state {
        name: b"Wrap1\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 32 as uint32_t,
        values: &raw const fx_2_wrap_values as *const rhs_named_value,
    },
    fx_state {
        name: b"Wrap2\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 33 as uint32_t,
        values: &raw const fx_2_wrap_values as *const rhs_named_value,
    },
    fx_state {
        name: b"Wrap3\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 34 as uint32_t,
        values: &raw const fx_2_wrap_values as *const rhs_named_value,
    },
    fx_state {
        name: b"Wrap4\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 35 as uint32_t,
        values: &raw const fx_2_wrap_values as *const rhs_named_value,
    },
    fx_state {
        name: b"Wrap5\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 36 as uint32_t,
        values: &raw const fx_2_wrap_values as *const rhs_named_value,
    },
    fx_state {
        name: b"Wrap6\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 37 as uint32_t,
        values: &raw const fx_2_wrap_values as *const rhs_named_value,
    },
    fx_state {
        name: b"Wrap7\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 38 as uint32_t,
        values: &raw const fx_2_wrap_values as *const rhs_named_value,
    },
    fx_state {
        name: b"Wrap8\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 39 as uint32_t,
        values: &raw const fx_2_wrap_values as *const rhs_named_value,
    },
    fx_state {
        name: b"Wrap9\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 40 as uint32_t,
        values: &raw const fx_2_wrap_values as *const rhs_named_value,
    },
    fx_state {
        name: b"Wrap10\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 41 as uint32_t,
        values: &raw const fx_2_wrap_values as *const rhs_named_value,
    },
    fx_state {
        name: b"Wrap11\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 42 as uint32_t,
        values: &raw const fx_2_wrap_values as *const rhs_named_value,
    },
    fx_state {
        name: b"Wrap12\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 43 as uint32_t,
        values: &raw const fx_2_wrap_values as *const rhs_named_value,
    },
    fx_state {
        name: b"Wrap13\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 44 as uint32_t,
        values: &raw const fx_2_wrap_values as *const rhs_named_value,
    },
    fx_state {
        name: b"Wrap14\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 45 as uint32_t,
        values: &raw const fx_2_wrap_values as *const rhs_named_value,
    },
    fx_state {
        name: b"Wrap15\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 46 as uint32_t,
        values: &raw const fx_2_wrap_values as *const rhs_named_value,
    },
    fx_state {
        name: b"Clipping\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 47 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"Lighting\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 48 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"Ambient\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_VECTOR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 4 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 49 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"FogVertexMode\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 50 as uint32_t,
        values: &raw const fx_2_fogmode_values as *const rhs_named_value,
    },
    fx_state {
        name: b"ColorVertex\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 51 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"LocalViewer\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 52 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"NormalizeNormals\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 53 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"DiffuseMaterialSource\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 54 as uint32_t,
        values: &raw const fx_2_materialcolorsource_values as *const rhs_named_value,
    },
    fx_state {
        name: b"SpecularMaterialSource\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 55 as uint32_t,
        values: &raw const fx_2_materialcolorsource_values as *const rhs_named_value,
    },
    fx_state {
        name: b"AmbientMaterialSource\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 56 as uint32_t,
        values: &raw const fx_2_materialcolorsource_values as *const rhs_named_value,
    },
    fx_state {
        name: b"EmissiveMaterialSource\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 57 as uint32_t,
        values: &raw const fx_2_materialcolorsource_values as *const rhs_named_value,
    },
    fx_state {
        name: b"VertexBlend\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 58 as uint32_t,
        values: &raw const fx_2_vertexblend_values as *const rhs_named_value,
    },
    fx_state {
        name: b"ClipPlaneEnable\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 59 as uint32_t,
        values: &raw const fx_2_clipplane_values as *const rhs_named_value,
    },
    fx_state {
        name: b"PointSize\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 60 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"PointSize_Min\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 61 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"PointSize_Max\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 62 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"PointSpriteEnable\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 63 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"PointScaleEnable\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 64 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"PointScale_A\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 65 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"PointScale_B\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 66 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"PointScale_C\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 67 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"MultiSampleAntialias\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 68 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"MultiSampleMask\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 69 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"PatchEdgeStyle\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 70 as uint32_t,
        values: &raw const fx_2_patchedgestyle_values as *const rhs_named_value,
    },
    fx_state {
        name: b"DebugMonitorToken\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 71 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"IndexedVertexBlendEnable\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 72 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"ColorWriteEnable\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 73 as uint32_t,
        values: &raw const fx_2_colorwriteenable_values as *const rhs_named_value,
    },
    fx_state {
        name: b"TweenFactor\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 74 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"BlendOp\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 75 as uint32_t,
        values: &raw const fx_2_blendop_values as *const rhs_named_value,
    },
    fx_state {
        name: b"PositionDegree\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 76 as uint32_t,
        values: &raw const fx_2_degree_values as *const rhs_named_value,
    },
    fx_state {
        name: b"NormalDegree\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 77 as uint32_t,
        values: &raw const fx_2_degree_values as *const rhs_named_value,
    },
    fx_state {
        name: b"ScissorTestEnable\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 78 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"SlopeScaleDepthBias\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 79 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"AntialiasedLineEnable\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 80 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"MinTessellationLevel\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 81 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"MaxTessellationLevel\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 82 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"AdaptiveTess_X\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 83 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"AdaptiveTess_Y\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 84 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"AdaptiveTess_Z\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 85 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"AdaptiveTess_W\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 86 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"EnableAdaptiveTessellation\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 87 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"TwoSidedStencilMode\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 88 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"StencilFail\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 89 as uint32_t,
        values: &raw const fx_2_stencilcaps_values as *const rhs_named_value,
    },
    fx_state {
        name: b"StencilZFail\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 90 as uint32_t,
        values: &raw const fx_2_stencilcaps_values as *const rhs_named_value,
    },
    fx_state {
        name: b"StencilPass\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 91 as uint32_t,
        values: &raw const fx_2_stencilcaps_values as *const rhs_named_value,
    },
    fx_state {
        name: b"StencilFunc\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 92 as uint32_t,
        values: &raw const fx_2_cmpfunc_values as *const rhs_named_value,
    },
    fx_state {
        name: b"ColorWriteEnable1\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 93 as uint32_t,
        values: &raw const fx_2_colorwriteenable_values as *const rhs_named_value,
    },
    fx_state {
        name: b"ColorWriteEnable2\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 94 as uint32_t,
        values: &raw const fx_2_colorwriteenable_values as *const rhs_named_value,
    },
    fx_state {
        name: b"ColorWriteEnable3\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 95 as uint32_t,
        values: &raw const fx_2_colorwriteenable_values as *const rhs_named_value,
    },
    fx_state {
        name: b"BlendFactor\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 96 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"SRGBWriteEnable\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 97 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"DepthBias\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 98 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"SeparateAlphaBlendEnable\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 99 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"SrcBlendAlpha\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 100 as uint32_t,
        values: &raw const fx_2_blendmode_values as *const rhs_named_value,
    },
    fx_state {
        name: b"DestBlendAlpha\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 101 as uint32_t,
        values: &raw const fx_2_blendmode_values as *const rhs_named_value,
    },
    fx_state {
        name: b"BlendOpAlpha\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 102 as uint32_t,
        values: &raw const fx_2_blendmode_values as *const rhs_named_value,
    },
    fx_state {
        name: b"ColorOp\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 8 as uint32_t,
        id: 103 as uint32_t,
        values: &raw const fx_2_textureop_values as *const rhs_named_value,
    },
    fx_state {
        name: b"ColorArg0\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 8 as uint32_t,
        id: 104 as uint32_t,
        values: &raw const fx_2_colorarg_values as *const rhs_named_value,
    },
    fx_state {
        name: b"ColorArg1\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 8 as uint32_t,
        id: 105 as uint32_t,
        values: &raw const fx_2_colorarg_values as *const rhs_named_value,
    },
    fx_state {
        name: b"ColorArg2\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 8 as uint32_t,
        id: 106 as uint32_t,
        values: &raw const fx_2_colorarg_values as *const rhs_named_value,
    },
    fx_state {
        name: b"AlphaOp\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 8 as uint32_t,
        id: 107 as uint32_t,
        values: &raw const fx_2_textureop_values as *const rhs_named_value,
    },
    fx_state {
        name: b"AlphaArg0\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 8 as uint32_t,
        id: 108 as uint32_t,
        values: &raw const fx_2_colorarg_values as *const rhs_named_value,
    },
    fx_state {
        name: b"AlphaArg1\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 8 as uint32_t,
        id: 109 as uint32_t,
        values: &raw const fx_2_colorarg_values as *const rhs_named_value,
    },
    fx_state {
        name: b"AlphaArg2\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 8 as uint32_t,
        id: 110 as uint32_t,
        values: &raw const fx_2_colorarg_values as *const rhs_named_value,
    },
    fx_state {
        name: b"ResultArg\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 8 as uint32_t,
        id: 111 as uint32_t,
        values: &raw const fx_2_colorarg_values as *const rhs_named_value,
    },
    fx_state {
        name: b"BumpEnvMat00\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 8 as uint32_t,
        id: 112 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"BumpEnvMat01\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 8 as uint32_t,
        id: 113 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"BumpEnvMat10\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 8 as uint32_t,
        id: 114 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"BumpEnvMat11\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 8 as uint32_t,
        id: 115 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"TexCoordIndex\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 8 as uint32_t,
        id: 116 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"BumpEnvLScale\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 8 as uint32_t,
        id: 117 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"BumpEnvLOffset\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 8 as uint32_t,
        id: 118 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"TextureTransformFlags\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 8 as uint32_t,
        id: 119 as uint32_t,
        values: &raw const fx_2_texturetransform_values as *const rhs_named_value,
    },
    fx_state {
        name: b"Constant\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 8 as uint32_t,
        id: 120 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"PatchSegments\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 121 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"FVF\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 122 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"ProjectionTransform\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_MATRIX,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 4 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 123 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"ViewTransform\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_MATRIX,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 4 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 124 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"WorldTransform\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_MATRIX,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 4 as ::core::ffi::c_uint,
        array_size: 256 as uint32_t,
        id: 125 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"TextureTransform\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_MATRIX,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 4 as ::core::ffi::c_uint,
        array_size: 8 as uint32_t,
        id: 126 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"MaterialDiffuse\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_VECTOR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 4 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 127 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"MaterialAmbient\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_VECTOR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 4 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 128 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"MaterialSpecular\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_VECTOR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 4 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 129 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"MaterialEmissive\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_VECTOR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 4 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 130 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"MaterialPower\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 131 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"LightType\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: !(0 as uint32_t),
        id: 132 as uint32_t,
        values: &raw const fx_2_lighttype_values as *const rhs_named_value,
    },
    fx_state {
        name: b"LightDiffuse\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_VECTOR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 4 as ::core::ffi::c_uint,
        array_size: !(0 as uint32_t),
        id: 133 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"LightSpecular\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_VECTOR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 4 as ::core::ffi::c_uint,
        array_size: !(0 as uint32_t),
        id: 134 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"LightAmbient\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_VECTOR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 4 as ::core::ffi::c_uint,
        array_size: !(0 as uint32_t),
        id: 135 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"LightPosition\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_VECTOR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 3 as ::core::ffi::c_uint,
        array_size: !(0 as uint32_t),
        id: 136 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"LightDirection\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_VECTOR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 3 as ::core::ffi::c_uint,
        array_size: !(0 as uint32_t),
        id: 137 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"LightRange\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: !(0 as uint32_t),
        id: 138 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"LightFalloff\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: !(0 as uint32_t),
        id: 139 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"LightAttenuation0\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: !(0 as uint32_t),
        id: 140 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"LightAttenuation1\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: !(0 as uint32_t),
        id: 141 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"LightAttenuation2\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: !(0 as uint32_t),
        id: 142 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"LightTheta\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: !(0 as uint32_t),
        id: 143 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"LightPhi\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: !(0 as uint32_t),
        id: 144 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"LightEnable\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: !(0 as uint32_t),
        id: 145 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"VertexShader\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_VERTEXSHADER,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 146 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"PixelShader\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_PIXELSHADER,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 147 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"VertexShaderConstantF\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: !(0 as uint32_t),
        id: 148 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"VertexShaderConstantB\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_BOOL,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: !(0 as uint32_t),
        id: 149 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"VertexShaderConstantI\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: !(0 as uint32_t),
        id: 150 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"VertexShaderConstant\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: !(0 as uint32_t),
        id: 151 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"VertexShaderConstant1\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: !(0 as uint32_t),
        id: 152 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"VertexShaderConstant2\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: !(0 as uint32_t),
        id: 153 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"VertexShaderConstant3\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: !(0 as uint32_t),
        id: 154 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"VertexShaderConstant4\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: !(0 as uint32_t),
        id: 155 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"PixelShaderConstantF\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: !(0 as uint32_t),
        id: 156 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"PixelShaderConstantB\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_BOOL,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: !(0 as uint32_t),
        id: 157 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"PixelShaderConstantI\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: !(0 as uint32_t),
        id: 158 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"PixelShaderConstant\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: !(0 as uint32_t),
        id: 159 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"PixelShaderConstant1\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: !(0 as uint32_t),
        id: 160 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"PixelShaderConstant2\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: !(0 as uint32_t),
        id: 161 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"PixelShaderConstant3\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: !(0 as uint32_t),
        id: 162 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"PixelShaderConstant4\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: !(0 as uint32_t),
        id: 163 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"Texture\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_TEXTURE,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 261 as uint32_t,
        id: 164 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"AddressU\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 261 as uint32_t,
        id: 165 as uint32_t,
        values: &raw const fx_2_address_values as *const rhs_named_value,
    },
    fx_state {
        name: b"AddressV\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 261 as uint32_t,
        id: 166 as uint32_t,
        values: &raw const fx_2_address_values as *const rhs_named_value,
    },
    fx_state {
        name: b"AddressW\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 261 as uint32_t,
        id: 167 as uint32_t,
        values: &raw const fx_2_address_values as *const rhs_named_value,
    },
    fx_state {
        name: b"BorderColor\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 261 as uint32_t,
        id: 168 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"MagFilter\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 261 as uint32_t,
        id: 169 as uint32_t,
        values: &raw const fx_2_filter_values as *const rhs_named_value,
    },
    fx_state {
        name: b"MinFilter\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 261 as uint32_t,
        id: 170 as uint32_t,
        values: &raw const fx_2_filter_values as *const rhs_named_value,
    },
    fx_state {
        name: b"MipFilter\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 261 as uint32_t,
        id: 171 as uint32_t,
        values: &raw const fx_2_filter_values as *const rhs_named_value,
    },
    fx_state {
        name: b"MipMapLodBias\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 261 as uint32_t,
        id: 172 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"MaxMipLevel\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 261 as uint32_t,
        id: 173 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"MaxAnisotropy\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 261 as uint32_t,
        id: 174 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"SRGBTexture\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 261 as uint32_t,
        id: 175 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"ElementIndex\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 261 as uint32_t,
        id: 176 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
];
static mut fx_2_sampler_states: [fx_state; 13] = [
    fx_state {
        name: b"Texture\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_SAMPLER,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_TEXTURE,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 164 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"AddressU\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_SAMPLER,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 165 as uint32_t,
        values: &raw const fx_2_address_values as *const rhs_named_value,
    },
    fx_state {
        name: b"AddressV\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_SAMPLER,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 166 as uint32_t,
        values: &raw const fx_2_address_values as *const rhs_named_value,
    },
    fx_state {
        name: b"AddressW\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_SAMPLER,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 167 as uint32_t,
        values: &raw const fx_2_address_values as *const rhs_named_value,
    },
    fx_state {
        name: b"BorderColor\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_SAMPLER,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 168 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"MagFilter\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_SAMPLER,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 169 as uint32_t,
        values: &raw const fx_2_filter_values as *const rhs_named_value,
    },
    fx_state {
        name: b"MinFilter\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_SAMPLER,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 170 as uint32_t,
        values: &raw const fx_2_filter_values as *const rhs_named_value,
    },
    fx_state {
        name: b"MipFilter\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_SAMPLER,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 171 as uint32_t,
        values: &raw const fx_2_filter_values as *const rhs_named_value,
    },
    fx_state {
        name: b"MipMapLodBias\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_SAMPLER,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 172 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"MaxMipLevel\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_SAMPLER,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 173 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"MaxAnisotropy\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_SAMPLER,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 174 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"SRGBTexture\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_SAMPLER,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 175 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"ElementIndex\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_SAMPLER,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 176 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
];
unsafe extern "C" fn write_fx_2_pass(
    mut var: *mut hlsl_ir_var,
    mut fx: *mut fx_write_context,
) {
    let mut name_offset: uint32_t = 0;
    let mut annotation_count_offset: uint32_t = 0;
    let mut count_offset: uint32_t = 0;
    let mut count: uint32_t = 0;
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut (*fx).structured;
    name_offset = write_string((*var).name, fx);
    put_u32(buffer, name_offset);
    annotation_count_offset = put_u32(buffer, 0 as uint32_t) as uint32_t;
    count_offset = put_u32(buffer, 0 as uint32_t) as uint32_t;
    write_fx_2_annotations(var, annotation_count_offset, fx);
    count = write_state_block(var, 0 as ::core::ffi::c_uint, fx);
    set_u32(buffer, count_offset as size_t, count);
    (*fx).shader_count = (*fx).shader_count.wrapping_add(1);
}
static mut fx_4_numeric_base_types: [uint32_t; 7] = [
    fx_4_type_constants::FX_4_NUMERIC_TYPE_FLOAT.0 as ::core::ffi::c_int as uint32_t,
    fx_4_type_constants::FX_4_NUMERIC_TYPE_FLOAT.0 as ::core::ffi::c_int as uint32_t,
    0,
    fx_4_type_constants::FX_4_NUMERIC_TYPE_INT.0 as ::core::ffi::c_int as uint32_t,
    fx_4_type_constants::FX_4_NUMERIC_TYPE_UINT.0 as ::core::ffi::c_int as uint32_t,
    0,
    fx_4_type_constants::FX_4_NUMERIC_TYPE_BOOL.0 as ::core::ffi::c_int as uint32_t,
];
unsafe extern "C" fn get_fx_4_numeric_type_description(
    mut r#type: *const hlsl_type,
    mut fx: *mut fx_write_context,
) -> uint32_t {
    static mut numeric_type_class: [uint32_t; 3] = [
        fx_4_type_constants::FX_4_NUMERIC_CLASS_SCALAR.0 as ::core::ffi::c_int
            as uint32_t,
        fx_4_type_constants::FX_4_NUMERIC_CLASS_VECTOR.0 as ::core::ffi::c_int
            as uint32_t,
        fx_4_type_constants::FX_4_NUMERIC_CLASS_MATRIX.0 as ::core::ffi::c_int
            as uint32_t,
    ];
    let mut ctx: *mut hlsl_ctx = (*fx).ctx;
    let mut value: uint32_t = 0 as uint32_t;
    match (*r#type).class {
        hlsl_type_class::HLSL_CLASS_SCALAR
        | hlsl_type_class::HLSL_CLASS_VECTOR
        | hlsl_type_class::HLSL_CLASS_MATRIX => {
            value |= numeric_type_class[(*r#type).class.0 as usize];
        }
        _ => {
            hlsl_fixme_(
                ctx,
                &raw mut (*ctx).location,
                b"get_fx_4_numeric_type_description\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Not implemented for type class %u.\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*r#type).class.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            return 0 as uint32_t;
        }
    }
    match (*r#type).e.numeric.r#type {
        hlsl_base_type::HLSL_TYPE_FLOAT
        | hlsl_base_type::HLSL_TYPE_HALF
        | hlsl_base_type::HLSL_TYPE_INT
        | hlsl_base_type::HLSL_TYPE_UINT
        | hlsl_base_type::HLSL_TYPE_BOOL => {
            value
                |= fx_4_numeric_base_types[(*r#type).e.numeric.r#type.0 as usize]
                    << fx_4_type_constants::FX_4_NUMERIC_BASE_TYPE_SHIFT.0
                        as ::core::ffi::c_int;
        }
        _ => {
            hlsl_fixme_(
                ctx,
                &raw mut (*ctx).location,
                b"get_fx_4_numeric_type_description\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Not implemented for base type %u.\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*r#type).e.numeric.r#type.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            return 0 as uint32_t;
        }
    }
    value = (value as ::core::ffi::c_uint
        | ((*r#type).e.numeric.dimy & 0x7 as ::core::ffi::c_uint)
            << fx_4_type_constants::FX_4_NUMERIC_ROWS_SHIFT.0 as ::core::ffi::c_int)
        as uint32_t;
    value = (value as ::core::ffi::c_uint
        | ((*r#type).e.numeric.dimx & 0x7 as ::core::ffi::c_uint)
            << fx_4_type_constants::FX_4_NUMERIC_COLUMNS_SHIFT.0 as ::core::ffi::c_int)
        as uint32_t;
    if (*r#type).modifiers & HLSL_MODIFIER_COLUMN_MAJOR as uint32_t != 0 {
        value
            |= fx_4_type_constants::FX_4_NUMERIC_COLUMN_MAJOR_MASK.0
                as ::core::ffi::c_int as uint32_t;
    }
    return value;
}
unsafe extern "C" fn get_fx_4_type_name(
    mut r#type: *const hlsl_type,
) -> *const ::core::ffi::c_char {
    static mut texture_type_names: [*const ::core::ffi::c_char; 14] = [
        b"texture\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
        b"Texture1D\0".as_ptr() as *const ::core::ffi::c_char,
        b"Texture2D\0".as_ptr() as *const ::core::ffi::c_char,
        b"Texture3D\0".as_ptr() as *const ::core::ffi::c_char,
        b"TextureCube\0".as_ptr() as *const ::core::ffi::c_char,
        b"Texture1DArray\0".as_ptr() as *const ::core::ffi::c_char,
        b"Texture2DArray\0".as_ptr() as *const ::core::ffi::c_char,
        b"Texture2DMS\0".as_ptr() as *const ::core::ffi::c_char,
        b"Texture2DMSArray\0".as_ptr() as *const ::core::ffi::c_char,
        b"TextureCubeArray\0".as_ptr() as *const ::core::ffi::c_char,
        b"Buffer\0".as_ptr() as *const ::core::ffi::c_char,
        b"StructuredBuffer\0".as_ptr() as *const ::core::ffi::c_char,
        b"ByteAddressBuffer\0".as_ptr() as *const ::core::ffi::c_char,
    ];
    static mut uav_type_names: [*const ::core::ffi::c_char; 14] = [
        ::core::ptr::null::<::core::ffi::c_char>(),
        ::core::ptr::null::<::core::ffi::c_char>(),
        b"RWTexture1D\0".as_ptr() as *const ::core::ffi::c_char,
        b"RWTexture2D\0".as_ptr() as *const ::core::ffi::c_char,
        b"RWTexture3D\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
        b"RWTexture1DArray\0".as_ptr() as *const ::core::ffi::c_char,
        b"RWTexture2DArray\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
        ::core::ptr::null::<::core::ffi::c_char>(),
        ::core::ptr::null::<::core::ffi::c_char>(),
        b"RWBuffer\0".as_ptr() as *const ::core::ffi::c_char,
        b"RWStructuredBuffer\0".as_ptr() as *const ::core::ffi::c_char,
        b"RWByteAddressBuffer\0".as_ptr() as *const ::core::ffi::c_char,
    ];
    match (*r#type).class {
        hlsl_type_class::HLSL_CLASS_SAMPLER => {
            return b"SamplerState\0".as_ptr() as *const ::core::ffi::c_char;
        }
        hlsl_type_class::HLSL_CLASS_TEXTURE => {
            if !(((*r#type).sampler_dim.0 as usize)
                < ::core::mem::size_of::<[*const ::core::ffi::c_char; 14]>()
                    .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>()))
            {
                let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
                let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class,
                    b"get_fx_4_type_name\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (b"type->sampler_dim < ARRAY_SIZE(texture_type_names)\0"
                                .as_ptr() as *const ::core::ffi::c_char)
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
            }
            return texture_type_names[(*r#type).sampler_dim.0 as usize];
        }
        hlsl_type_class::HLSL_CLASS_UAV => {
            if !(((*r#type).sampler_dim.0 as usize)
                < ::core::mem::size_of::<[*const ::core::ffi::c_char; 14]>()
                    .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>()))
            {
                let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
                let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_0,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_0,
                    b"get_fx_4_type_name\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (b"type->sampler_dim < ARRAY_SIZE(uav_type_names)\0"
                                .as_ptr() as *const ::core::ffi::c_char)
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
            }
            return uav_type_names[(*r#type).sampler_dim.0 as usize];
        }
        hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_STATE => {
            return b"DepthStencilState\0".as_ptr() as *const ::core::ffi::c_char;
        }
        hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_VIEW => {
            return b"DepthStencilView\0".as_ptr() as *const ::core::ffi::c_char;
        }
        hlsl_type_class::HLSL_CLASS_RENDER_TARGET_VIEW => {
            return b"RenderTargetView\0".as_ptr() as *const ::core::ffi::c_char;
        }
        hlsl_type_class::HLSL_CLASS_VERTEX_SHADER => {
            return b"VertexShader\0".as_ptr() as *const ::core::ffi::c_char;
        }
        hlsl_type_class::HLSL_CLASS_GEOMETRY_SHADER => {
            return b"GeometryShader\0".as_ptr() as *const ::core::ffi::c_char;
        }
        hlsl_type_class::HLSL_CLASS_PIXEL_SHADER => {
            return b"PixelShader\0".as_ptr() as *const ::core::ffi::c_char;
        }
        hlsl_type_class::HLSL_CLASS_HULL_SHADER => {
            return b"HullShader\0".as_ptr() as *const ::core::ffi::c_char;
        }
        hlsl_type_class::HLSL_CLASS_DOMAIN_SHADER => {
            return b"DomainShader\0".as_ptr() as *const ::core::ffi::c_char;
        }
        hlsl_type_class::HLSL_CLASS_COMPUTE_SHADER => {
            return b"ComputeShader\0".as_ptr() as *const ::core::ffi::c_char;
        }
        hlsl_type_class::HLSL_CLASS_STRING => {
            return b"String\0".as_ptr() as *const ::core::ffi::c_char;
        }
        hlsl_type_class::HLSL_CLASS_SCALAR
        | hlsl_type_class::HLSL_CLASS_VECTOR
        | hlsl_type_class::HLSL_CLASS_MATRIX => {
            if (*r#type).e.numeric.r#type.0 == hlsl_base_type::HLSL_TYPE_HALF.0 {
                return b"float\0".as_ptr() as *const ::core::ffi::c_char;
            }
        }
        _ => {}
    }
    return (*r#type).name;
}
unsafe extern "C" fn is_numeric_fx_4_type(mut r#type: *const hlsl_type) -> bool {
    r#type = hlsl_get_multiarray_element_type(r#type);
    return (*r#type).class.0 == hlsl_type_class::HLSL_CLASS_STRUCT.0
        || hlsl_is_numeric_type(r#type) as ::core::ffi::c_int != 0;
}
unsafe extern "C" fn write_fx_4_type(
    mut r#type: *const type_entry,
    mut fx: *mut fx_write_context,
) -> uint32_t {
    let mut name_offset: uint32_t = 0;
    let mut offset: uint32_t = 0;
    let mut packed_size: uint32_t = 0;
    let mut stride: uint32_t = 0;
    let mut numeric_desc: uint32_t = 0;
    let mut element_type: *const hlsl_type = (*r#type).element_type;
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut (*fx).unstructured;
    let mut elements_count: uint32_t = (*r#type).elements_count;
    let mut unpacked_size: uint32_t = (*r#type).unpacked_size;
    let mut field_offsets: *mut field_offsets = ::core::ptr::null_mut::<field_offsets>();
    let mut ctx: *mut hlsl_ctx = (*fx).ctx;
    let mut name: *const ::core::ffi::c_char = (*r#type).name;
    let mut i: size_t = 0;
    name_offset = write_string(
        if !name.is_null() {
            name
        } else {
            b"<unnamed>\0".as_ptr() as *const ::core::ffi::c_char
        },
        fx,
    );
    if (*element_type).class.0 == hlsl_type_class::HLSL_CLASS_STRUCT.0 {
        field_offsets = hlsl_calloc(
            ctx,
            (*element_type).e.record.field_count,
            ::core::mem::size_of::<field_offsets>(),
        ) as *mut field_offsets;
        if field_offsets.is_null() {
            return 0 as uint32_t;
        }
        i = 0 as size_t;
        while i < (*element_type).e.record.field_count {
            let mut field: *const hlsl_struct_field = (*element_type)
                .e
                .record
                .fields
                .offset(i as isize);
            let mut entry: type_entry = type_entry {
                entry: list {
                    next: ::core::ptr::null_mut::<list>(),
                    prev: ::core::ptr::null_mut::<list>(),
                },
                name: ::core::ptr::null::<::core::ffi::c_char>(),
                element_type: ::core::ptr::null::<hlsl_type>(),
                elements_count: 0,
                unpacked_size: 0,
                modifiers: 0,
                offset: 0,
                shader_type: fx_shader_type::FX_SHADER_NONE,
            };
            type_entry_from_type(&raw mut entry, (*field).r#type, fx);
            (*field_offsets.offset(i as isize)).name = write_string((*field).name, fx);
            (*field_offsets.offset(i as isize)).semantic = write_string(
                (*field).semantic.raw_name,
                fx,
            );
            (*field_offsets.offset(i as isize)).offset = ((*field)
                .reg_offset[hlsl_regset::HLSL_REGSET_NUMERIC.0 as ::core::ffi::c_int
                as usize] as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_float>())
                as uint32_t;
            (*field_offsets.offset(i as isize)).r#type = write_type(&raw mut entry, fx);
            i = i.wrapping_add(1);
        }
    }
    offset = put_u32_unaligned(buffer, name_offset) as uint32_t;
    match (*element_type).class {
        hlsl_type_class::HLSL_CLASS_SCALAR
        | hlsl_type_class::HLSL_CLASS_VECTOR
        | hlsl_type_class::HLSL_CLASS_MATRIX => {
            put_u32_unaligned(
                buffer,
                fx_4_type_constants::FX_4_TYPE_CLASS_NUMERIC.0 as ::core::ffi::c_int
                    as uint32_t,
            );
        }
        hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_STATE
        | hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_VIEW
        | hlsl_type_class::HLSL_CLASS_PIXEL_SHADER
        | hlsl_type_class::HLSL_CLASS_RASTERIZER_STATE
        | hlsl_type_class::HLSL_CLASS_RENDER_TARGET_VIEW
        | hlsl_type_class::HLSL_CLASS_SAMPLER
        | hlsl_type_class::HLSL_CLASS_TEXTURE
        | hlsl_type_class::HLSL_CLASS_UAV
        | hlsl_type_class::HLSL_CLASS_VERTEX_SHADER
        | hlsl_type_class::HLSL_CLASS_COMPUTE_SHADER
        | hlsl_type_class::HLSL_CLASS_DOMAIN_SHADER
        | hlsl_type_class::HLSL_CLASS_HULL_SHADER
        | hlsl_type_class::HLSL_CLASS_GEOMETRY_SHADER
        | hlsl_type_class::HLSL_CLASS_BLEND_STATE
        | hlsl_type_class::HLSL_CLASS_STRING => {
            put_u32_unaligned(
                buffer,
                fx_4_type_constants::FX_4_TYPE_CLASS_OBJECT.0 as ::core::ffi::c_int
                    as uint32_t,
            );
        }
        hlsl_type_class::HLSL_CLASS_STRUCT => {
            put_u32_unaligned(
                buffer,
                fx_4_type_constants::FX_4_TYPE_CLASS_STRUCT.0 as ::core::ffi::c_int
                    as uint32_t,
            );
        }
        hlsl_type_class::HLSL_CLASS_ARRAY
        | hlsl_type_class::HLSL_CLASS_EFFECT_GROUP
        | hlsl_type_class::HLSL_CLASS_ERROR
        | hlsl_type_class::HLSL_CLASS_PASS
        | hlsl_type_class::HLSL_CLASS_TECHNIQUE
        | hlsl_type_class::HLSL_CLASS_CONSTANT_BUFFER
        | hlsl_type_class::HLSL_CLASS_NULL
        | hlsl_type_class::HLSL_CLASS_STREAM_OUTPUT => {
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"write_fx_4_type\0".as_ptr() as *const ::core::ffi::c_char,
                b"%s:%u: Unreachable code reached.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (b"/source/libs/vkd3d-shader/fx.c\0".as_ptr()
                            as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (1419 as ::core::ffi::c_int) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            unreachable!();
        }
        hlsl_type_class::HLSL_CLASS_VOID => {
            let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
            let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel_0,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class_0,
                b"write_fx_4_type\0".as_ptr() as *const ::core::ffi::c_char,
                b"Writing type class %u is not implemented.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*element_type).class.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            set_status(fx, vkd3d_result::VKD3D_ERROR_NOT_IMPLEMENTED.0);
            return 0 as uint32_t;
        }
        _ => {}
    }
    packed_size = 0 as uint32_t;
    if is_numeric_fx_4_type(element_type) {
        packed_size = (hlsl_type_component_count(element_type) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_float>()) as uint32_t;
    }
    if elements_count != 0 {
        packed_size = packed_size.wrapping_mul(elements_count);
    }
    stride = ((*element_type)
        .reg_size[hlsl_regset::HLSL_REGSET_NUMERIC.0 as ::core::ffi::c_int as usize]
        as usize)
        .wrapping_mul(::core::mem::size_of::<::core::ffi::c_float>()) as uint32_t;
    stride = align(
        stride as uint64_t,
        (4 as size_t).wrapping_mul(::core::mem::size_of::<::core::ffi::c_float>()),
    ) as uint32_t;
    put_u32_unaligned(buffer, elements_count);
    put_u32_unaligned(buffer, unpacked_size);
    put_u32_unaligned(buffer, stride);
    put_u32_unaligned(buffer, packed_size);
    if (*element_type).class.0 == hlsl_type_class::HLSL_CLASS_STRUCT.0 {
        put_u32_unaligned(buffer, (*element_type).e.record.field_count as uint32_t);
        i = 0 as size_t;
        while i < (*element_type).e.record.field_count {
            let mut field_0: *const field_offsets = field_offsets.offset(i as isize);
            put_u32_unaligned(buffer, (*field_0).name);
            put_u32_unaligned(buffer, (*field_0).semantic);
            put_u32_unaligned(buffer, (*field_0).offset);
            put_u32_unaligned(buffer, (*field_0).r#type);
            i = i.wrapping_add(1);
        }
        if (*(*ctx).profile).major_version == 5 as ::core::ffi::c_uint {
            put_u32_unaligned(buffer, 0 as uint32_t);
            put_u32_unaligned(buffer, 0 as uint32_t);
        }
    } else if (*element_type).class.0 == hlsl_type_class::HLSL_CLASS_TEXTURE.0 {
        static mut texture_type: [uint32_t; 14] = [
            fx_4_type_constants::FX_4_OBJECT_TYPE_TEXTURE.0 as ::core::ffi::c_int
                as uint32_t,
            0,
            fx_4_type_constants::FX_4_OBJECT_TYPE_TEXTURE_1D.0 as ::core::ffi::c_int
                as uint32_t,
            fx_4_type_constants::FX_4_OBJECT_TYPE_TEXTURE_2D.0 as ::core::ffi::c_int
                as uint32_t,
            fx_4_type_constants::FX_4_OBJECT_TYPE_TEXTURE_3D.0 as ::core::ffi::c_int
                as uint32_t,
            fx_4_type_constants::FX_4_OBJECT_TYPE_TEXTURE_CUBE.0 as ::core::ffi::c_int
                as uint32_t,
            fx_4_type_constants::FX_4_OBJECT_TYPE_TEXTURE_1DARRAY.0 as ::core::ffi::c_int
                as uint32_t,
            fx_4_type_constants::FX_4_OBJECT_TYPE_TEXTURE_2DARRAY.0 as ::core::ffi::c_int
                as uint32_t,
            fx_4_type_constants::FX_4_OBJECT_TYPE_TEXTURE_2DMS.0 as ::core::ffi::c_int
                as uint32_t,
            fx_4_type_constants::FX_4_OBJECT_TYPE_TEXTURE_2DMSARRAY.0
                as ::core::ffi::c_int as uint32_t,
            fx_4_type_constants::FX_4_OBJECT_TYPE_TEXTURE_CUBEARRAY.0
                as ::core::ffi::c_int as uint32_t,
            fx_4_type_constants::FX_4_OBJECT_TYPE_BUFFER.0 as ::core::ffi::c_int
                as uint32_t,
            fx_4_type_constants::FX_5_OBJECT_TYPE_SRV_STRUCTURED_BUFFER.0
                as ::core::ffi::c_int as uint32_t,
            fx_4_type_constants::FX_5_OBJECT_TYPE_SRV_RAW_BUFFER.0 as ::core::ffi::c_int
                as uint32_t,
        ];
        if !(((*element_type).sampler_dim.0 as usize)
            < ::core::mem::size_of::<[uint32_t; 14]>()
                .wrapping_div(::core::mem::size_of::<uint32_t>()))
        {
            let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel_1,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class_1,
                b"write_fx_4_type\0".as_ptr() as *const ::core::ffi::c_char,
                b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (b"element_type->sampler_dim < ARRAY_SIZE(texture_type)\0"
                            .as_ptr() as *const ::core::ffi::c_char)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
        put_u32_unaligned(buffer, texture_type[(*element_type).sampler_dim.0 as usize]);
    } else if (*element_type).class.0 == hlsl_type_class::HLSL_CLASS_SAMPLER.0 {
        put_u32_unaligned(
            buffer,
            fx_4_type_constants::FX_4_OBJECT_TYPE_SAMPLER_STATE.0 as ::core::ffi::c_int
                as uint32_t,
        );
    } else if (*element_type).class.0 == hlsl_type_class::HLSL_CLASS_UAV.0 {
        static mut uav_type: [uint32_t; 14] = [
            0,
            0,
            fx_4_type_constants::FX_5_OBJECT_TYPE_UAV_1D.0 as ::core::ffi::c_int
                as uint32_t,
            fx_4_type_constants::FX_5_OBJECT_TYPE_UAV_2D.0 as ::core::ffi::c_int
                as uint32_t,
            fx_4_type_constants::FX_5_OBJECT_TYPE_UAV_3D.0 as ::core::ffi::c_int
                as uint32_t,
            0,
            fx_4_type_constants::FX_5_OBJECT_TYPE_UAV_1DARRAY.0 as ::core::ffi::c_int
                as uint32_t,
            fx_4_type_constants::FX_5_OBJECT_TYPE_UAV_2DARRAY.0 as ::core::ffi::c_int
                as uint32_t,
            0,
            0,
            0,
            fx_4_type_constants::FX_5_OBJECT_TYPE_UAV_BUFFER.0 as ::core::ffi::c_int
                as uint32_t,
            fx_4_type_constants::FX_5_OBJECT_TYPE_UAV_STRUCTURED_BUFFER.0
                as ::core::ffi::c_int as uint32_t,
            fx_4_type_constants::FX_5_OBJECT_TYPE_UAV_RAW_BUFFER.0 as ::core::ffi::c_int
                as uint32_t,
        ];
        if !(((*element_type).sampler_dim.0 as usize)
            < ::core::mem::size_of::<[uint32_t; 14]>()
                .wrapping_div(::core::mem::size_of::<uint32_t>()))
        {
            let vkd3d_dbg_class_2: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel_2: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel_2,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class_2,
                b"write_fx_4_type\0".as_ptr() as *const ::core::ffi::c_char,
                b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (b"element_type->sampler_dim < ARRAY_SIZE(uav_type)\0"
                            .as_ptr() as *const ::core::ffi::c_char)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
        put_u32_unaligned(buffer, uav_type[(*element_type).sampler_dim.0 as usize]);
    } else if (*element_type).class.0 == hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_VIEW.0
    {
        put_u32_unaligned(
            buffer,
            fx_4_type_constants::FX_4_OBJECT_TYPE_DSV.0 as ::core::ffi::c_int as uint32_t,
        );
    } else if (*element_type).class.0 == hlsl_type_class::HLSL_CLASS_RENDER_TARGET_VIEW.0
    {
        put_u32_unaligned(
            buffer,
            fx_4_type_constants::FX_4_OBJECT_TYPE_RTV.0 as ::core::ffi::c_int as uint32_t,
        );
    } else if (*element_type).class.0 == hlsl_type_class::HLSL_CLASS_PIXEL_SHADER.0 {
        put_u32_unaligned(
            buffer,
            fx_4_type_constants::FX_4_OBJECT_TYPE_PIXEL_SHADER.0 as ::core::ffi::c_int
                as uint32_t,
        );
    } else if (*element_type).class.0 == hlsl_type_class::HLSL_CLASS_VERTEX_SHADER.0 {
        put_u32_unaligned(
            buffer,
            fx_4_type_constants::FX_4_OBJECT_TYPE_VERTEX_SHADER.0 as ::core::ffi::c_int
                as uint32_t,
        );
    } else if (*element_type).class.0 == hlsl_type_class::HLSL_CLASS_GEOMETRY_SHADER.0 {
        match (*r#type).shader_type {
            fx_shader_type::FX4_SHADER => {
                put_u32_unaligned(
                    buffer,
                    fx_4_type_constants::FX_4_OBJECT_TYPE_GEOMETRY_SHADER.0
                        as ::core::ffi::c_int as uint32_t,
                );
            }
            fx_shader_type::FX4_SHADER_SO => {
                put_u32_unaligned(
                    buffer,
                    fx_4_type_constants::FX_4_OBJECT_TYPE_GEOMETRY_SHADER_SO.0
                        as ::core::ffi::c_int as uint32_t,
                );
            }
            fx_shader_type::FX5_SHADER => {
                put_u32_unaligned(
                    buffer,
                    fx_4_type_constants::FX_5_OBJECT_TYPE_GEOMETRY_SHADER.0
                        as ::core::ffi::c_int as uint32_t,
                );
            }
            fx_shader_type::FX_SHADER_NONE => {
                let vkd3d_dbg_class_3: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
                let mut vkd3d_dbg_channel_3: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_3,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_3,
                    b"write_fx_4_type\0".as_ptr() as *const ::core::ffi::c_char,
                    b"%s:%u: Unreachable code reached.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (b"/source/libs/vkd3d-shader/fx.c\0".as_ptr()
                                as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            integer: (1533 as ::core::ffi::c_int) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
                unreachable!();
            }
            _ => {}
        }
    } else if (*element_type).class.0 == hlsl_type_class::HLSL_CLASS_RASTERIZER_STATE.0 {
        put_u32_unaligned(
            buffer,
            fx_4_type_constants::FX_4_OBJECT_TYPE_RASTERIZER_STATE.0
                as ::core::ffi::c_int as uint32_t,
        );
    } else if (*element_type).class.0
        == hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_STATE.0
    {
        put_u32_unaligned(
            buffer,
            fx_4_type_constants::FX_4_OBJECT_TYPE_DEPTH_STENCIL_STATE.0
                as ::core::ffi::c_int as uint32_t,
        );
    } else if (*element_type).class.0 == hlsl_type_class::HLSL_CLASS_BLEND_STATE.0 {
        put_u32_unaligned(
            buffer,
            fx_4_type_constants::FX_4_OBJECT_TYPE_BLEND_STATE.0 as ::core::ffi::c_int
                as uint32_t,
        );
    } else if (*element_type).class.0 == hlsl_type_class::HLSL_CLASS_STRING.0 {
        put_u32_unaligned(
            buffer,
            fx_4_type_constants::FX_4_OBJECT_TYPE_STRING.0 as ::core::ffi::c_int
                as uint32_t,
        );
    } else if hlsl_is_numeric_type(element_type) {
        numeric_desc = get_fx_4_numeric_type_description(element_type, fx);
        put_u32_unaligned(buffer, numeric_desc);
    } else if (*element_type).class.0 == hlsl_type_class::HLSL_CLASS_COMPUTE_SHADER.0 {
        put_u32_unaligned(
            buffer,
            fx_4_type_constants::FX_5_OBJECT_TYPE_COMPUTE_SHADER.0 as ::core::ffi::c_int
                as uint32_t,
        );
    } else if (*element_type).class.0 == hlsl_type_class::HLSL_CLASS_HULL_SHADER.0 {
        put_u32_unaligned(
            buffer,
            fx_4_type_constants::FX_5_OBJECT_TYPE_HULL_SHADER.0 as ::core::ffi::c_int
                as uint32_t,
        );
    } else if (*element_type).class.0 == hlsl_type_class::HLSL_CLASS_DOMAIN_SHADER.0 {
        put_u32_unaligned(
            buffer,
            fx_4_type_constants::FX_5_OBJECT_TYPE_DOMAIN_SHADER.0 as ::core::ffi::c_int
                as uint32_t,
        );
    } else {
        let vkd3d_dbg_class_4: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
        let mut vkd3d_dbg_channel_4: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_4,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_4,
            b"write_fx_4_type\0".as_ptr() as *const ::core::ffi::c_char,
            b"Type %u is not supported.\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*element_type).class.0) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        set_status(fx, vkd3d_result::VKD3D_ERROR_NOT_IMPLEMENTED.0);
    }
    vkd3d_free(field_offsets as *mut ::core::ffi::c_void);
    return offset;
}
unsafe extern "C" fn write_fx_4_technique(
    mut var: *mut hlsl_ir_var,
    mut fx: *mut fx_write_context,
) {
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut (*fx).structured;
    let mut name_offset: uint32_t = 0;
    let mut count: uint32_t = 0 as uint32_t;
    let mut pass: *mut hlsl_ir_var = ::core::ptr::null_mut::<hlsl_ir_var>();
    let mut count_offset: uint32_t = 0;
    name_offset = write_string((*var).name, fx);
    put_u32(buffer, name_offset);
    count_offset = put_u32(buffer, 0 as uint32_t) as uint32_t;
    write_fx_4_annotations((*var).annotations, fx);
    count = 0 as uint32_t;
    pass = ((*(*var).scope).vars.next as *mut ::core::ffi::c_char)
        .offset(-(112 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_var;
    while &raw mut (*pass).scope_entry != &raw mut (*(*var).scope).vars {
        write_pass(pass, fx);
        count = count.wrapping_add(1);
        pass = ((*pass).scope_entry.next as *mut ::core::ffi::c_char)
            .offset(-(112 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_var;
    }
    set_u32(buffer, count_offset as size_t, count);
}
unsafe extern "C" fn write_techniques(
    mut scope: *mut hlsl_scope,
    mut fx: *mut fx_write_context,
) {
    let mut var: *mut hlsl_ir_var = ::core::ptr::null_mut::<hlsl_ir_var>();
    var = ((*scope).vars.next as *mut ::core::ffi::c_char)
        .offset(-(112 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_var;
    while &raw mut (*var).scope_entry != &raw mut (*scope).vars {
        if technique_matches_version(var, fx) {
            (*(*fx).ops).write_technique.expect("non-null function pointer")(var, fx);
            (*fx).technique_count = (*fx).technique_count.wrapping_add(1);
        }
        var = ((*var).scope_entry.next as *mut ::core::ffi::c_char)
            .offset(-(112 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_var;
    }
    set_status(fx, (*fx).unstructured.status);
    set_status(fx, (*fx).structured.status);
}
unsafe extern "C" fn write_group(
    mut var: *mut hlsl_ir_var,
    mut fx: *mut fx_write_context,
) {
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut (*fx).structured;
    let mut name_offset: uint32_t = write_string(
        if !var.is_null() {
            (*crate::required(var)).name
        } else {
            ::core::ptr::null::<::core::ffi::c_char>()
        },
        fx,
    );
    let mut count_offset: uint32_t = 0;
    let mut count: uint32_t = 0;
    put_u32(buffer, name_offset);
    count_offset = put_u32(buffer, 0 as uint32_t) as uint32_t;
    write_fx_4_annotations(
        if !var.is_null() {
            (*crate::required(var)).annotations
        } else {
            ::core::ptr::null_mut::<hlsl_scope>()
        },
        fx,
    );
    count = (*fx).technique_count;
    write_techniques(
        if !var.is_null() { (*crate::required(var)).scope } else { (*(*fx).ctx).globals },
        fx,
    );
    set_u32(buffer, count_offset as size_t, (*fx).technique_count.wrapping_sub(count));
    (*fx).group_count = (*fx).group_count.wrapping_add(1);
}
unsafe extern "C" fn write_groups(mut fx: *mut fx_write_context) {
    let mut scope: *mut hlsl_scope = (*(*fx).ctx).globals;
    let mut needs_default_group: bool = r#false != 0;
    let mut var: *mut hlsl_ir_var = ::core::ptr::null_mut::<hlsl_ir_var>();
    var = ((*scope).vars.next as *mut ::core::ffi::c_char)
        .offset(-(112 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_var;
    while &raw mut (*var).scope_entry != &raw mut (*scope).vars {
        if technique_matches_version(var, fx) {
            needs_default_group = r#true != 0;
            break;
        } else {
            var = ((*var).scope_entry.next as *mut ::core::ffi::c_char)
                .offset(-(112 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_var;
        }
    }
    if needs_default_group {
        write_group(::core::ptr::null_mut::<hlsl_ir_var>(), fx);
    }
    var = ((*scope).vars.next as *mut ::core::ffi::c_char)
        .offset(-(112 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_var;
    while &raw mut (*var).scope_entry != &raw mut (*scope).vars {
        let mut r#type: *const hlsl_type = (*var).data_type;
        if (*r#type).class.0 == hlsl_type_class::HLSL_CLASS_EFFECT_GROUP.0 {
            write_group(var, fx);
        }
        var = ((*var).scope_entry.next as *mut ::core::ffi::c_char)
            .offset(-(112 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_var;
    }
}
unsafe extern "C" fn write_fx_2_string(
    mut string: *const ::core::ffi::c_char,
    mut fx: *mut fx_write_context,
) -> uint32_t {
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut (*fx).unstructured;
    let mut s: *const ::core::ffi::c_char = if !string.is_null() {
        string
    } else {
        b"\0".as_ptr() as *const ::core::ffi::c_char
    };
    static mut tail: [::core::ffi::c_char; 3] = [0; 3];
    let mut size: uint32_t = 0;
    let mut offset: uint32_t = 0;
    size = strlen(s).wrapping_add(1 as size_t) as uint32_t;
    offset = put_u32(buffer, size) as uint32_t;
    bytecode_put_bytes(buffer, s as *const ::core::ffi::c_void, size as size_t);
    size = size.wrapping_rem(4 as uint32_t);
    if size != 0 {
        bytecode_put_bytes_unaligned(
            buffer,
            &raw const tail as *const ::core::ffi::c_char as *const ::core::ffi::c_void,
            (4 as uint32_t).wrapping_sub(size) as size_t,
        );
    }
    return offset;
}
unsafe extern "C" fn get_fx_2_type_class(mut r#type: *const hlsl_type) -> uint32_t {
    if (*r#type).class.0 == hlsl_type_class::HLSL_CLASS_MATRIX.0 {
        return D3DXPARAMETER_CLASS::D3DXPC_MATRIX_ROWS.0 as ::core::ffi::c_int
            as uint32_t;
    }
    return hlsl_sm1_class(r#type).0 as uint32_t;
}
unsafe extern "C" fn count_type_iter(
    mut r#type: *const hlsl_type,
    mut name: *const ::core::ffi::c_char,
    mut semantic: *const hlsl_semantic,
    mut context: *mut ::core::ffi::c_void,
) {
    let mut ctx: *mut fx_2_write_type_context = context as *mut fx_2_write_type_context;
    (*ctx).count = (*ctx).count.wrapping_add(1);
}
unsafe extern "C" fn write_fx_2_type_iter(
    mut r#type: *const hlsl_type,
    mut name: *const ::core::ffi::c_char,
    mut semantic: *const hlsl_semantic,
    mut context: *mut ::core::ffi::c_void,
) {
    let mut ctx: *mut fx_2_write_type_context = context as *mut fx_2_write_type_context;
    let mut fx: *mut fx_write_context = (*ctx).fx;
    let mut buffer: *mut vkd3d_bytecode_buffer = ::core::ptr::null_mut::<
        vkd3d_bytecode_buffer,
    >();
    let mut offset: uint32_t = 0;
    let mut elements_count: uint32_t = 0 as uint32_t;
    if (*r#type).class.0 == hlsl_type_class::HLSL_CLASS_ARRAY.0 {
        elements_count = hlsl_get_multiarray_size(r#type) as uint32_t;
        r#type = hlsl_get_multiarray_element_type(r#type);
    }
    buffer = &raw mut (*fx).unstructured;
    offset = put_u32(
        buffer,
        hlsl_sm1_base_type(
                r#type,
                (*ctx).is_combined_sampler,
                hlsl_sampler_dim::HLSL_SAMPLER_DIM_GENERIC,
            )
            .0 as uint32_t,
    ) as uint32_t;
    put_u32(buffer, get_fx_2_type_class(r#type));
    let c2rust_fresh8 = (*ctx).names;
    (*ctx).names = (*ctx).names.offset(1);
    *c2rust_fresh8 = put_u32(buffer, 0 as uint32_t) as uint32_t;
    let c2rust_fresh9 = (*ctx).semantics;
    (*ctx).semantics = (*ctx).semantics.offset(1);
    *c2rust_fresh9 = put_u32(buffer, 0 as uint32_t) as uint32_t;
    put_u32(buffer, elements_count);
    match (*r#type).class {
        hlsl_type_class::HLSL_CLASS_VECTOR => {
            put_u32(buffer, (*r#type).e.numeric.dimx as uint32_t);
            put_u32(buffer, (*r#type).e.numeric.dimy as uint32_t);
        }
        hlsl_type_class::HLSL_CLASS_SCALAR | hlsl_type_class::HLSL_CLASS_MATRIX => {
            put_u32(buffer, (*r#type).e.numeric.dimy as uint32_t);
            put_u32(buffer, (*r#type).e.numeric.dimx as uint32_t);
        }
        hlsl_type_class::HLSL_CLASS_STRUCT => {
            put_u32(buffer, (*r#type).e.record.field_count as uint32_t);
        }
        hlsl_type_class::HLSL_CLASS_VERTEX_SHADER
        | hlsl_type_class::HLSL_CLASS_PIXEL_SHADER => {
            (*fx).shader_count = (*fx).shader_count.wrapping_add(elements_count);
        }
        _ => {}
    }
    if (*ctx).offset == 0 {
        (*ctx).offset = offset;
    }
}
unsafe extern "C" fn write_fx_2_type_strings_iter(
    mut r#type: *const hlsl_type,
    mut name: *const ::core::ffi::c_char,
    mut semantic: *const hlsl_semantic,
    mut context: *mut ::core::ffi::c_void,
) {
    let mut ctx: *mut fx_2_write_type_context = context as *mut fx_2_write_type_context;
    let mut fx: *mut fx_write_context = (*ctx).fx;
    let mut buffer: *mut vkd3d_bytecode_buffer = ::core::ptr::null_mut::<
        vkd3d_bytecode_buffer,
    >();
    buffer = &raw mut (*fx).unstructured;
    let c2rust_fresh6 = (*ctx).names;
    (*ctx).names = (*ctx).names.offset(1);
    set_u32(buffer, *c2rust_fresh6 as size_t, write_string(name, fx));
    let c2rust_fresh7 = (*ctx).semantics;
    (*ctx).semantics = (*ctx).semantics.offset(1);
    set_u32(
        buffer,
        *c2rust_fresh7 as size_t,
        if !(*semantic).raw_name.is_null() {
            write_string((*semantic).raw_name, fx)
        } else {
            0 as uint32_t
        },
    );
}
unsafe extern "C" fn foreach_type(
    mut r#type: *const hlsl_type,
    mut name: *const ::core::ffi::c_char,
    mut semantic: *const hlsl_semantic,
    mut iter_func: Option<
        unsafe extern "C" fn(
            *const hlsl_type,
            *const ::core::ffi::c_char,
            *const hlsl_semantic,
            *mut ::core::ffi::c_void,
        ) -> (),
    >,
    mut context: *mut ::core::ffi::c_void,
) {
    iter_func.expect("non-null function pointer")(r#type, name, semantic, context);
    r#type = hlsl_get_multiarray_element_type(r#type);
    if (*r#type).class.0 == hlsl_type_class::HLSL_CLASS_STRUCT.0 {
        let mut i: size_t = 0 as size_t;
        while i < (*r#type).e.record.field_count {
            let mut field: *const hlsl_struct_field = (*r#type)
                .e
                .record
                .fields
                .offset(i as isize);
            foreach_type(
                (*field).r#type,
                (*field).name,
                &raw const (*field).semantic,
                iter_func,
                context,
            );
            i = i.wrapping_add(1);
        }
    }
}
unsafe extern "C" fn write_fx_2_parameter(
    mut var: *const hlsl_ir_var,
    mut fx: *mut fx_write_context,
) -> uint32_t {
    let mut ctx: fx_2_write_type_context = fx_2_write_type_context {
        names: ::core::ptr::null_mut::<uint32_t>(),
        semantics: ::core::ptr::null_mut::<uint32_t>(),
        count: 0,
        offset: 0,
        is_combined_sampler: (*var).is_combined_sampler,
        fx: fx,
    };
    let mut offsets: *mut uint32_t = ::core::ptr::null_mut::<uint32_t>();
    foreach_type(
        (*var).data_type,
        (*var).name,
        &raw const (*var).semantic,
        Some(
            count_type_iter
                as unsafe extern "C" fn(
                    *const hlsl_type,
                    *const ::core::ffi::c_char,
                    *const hlsl_semantic,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
        &raw mut ctx as *mut ::core::ffi::c_void,
    );
    offsets = calloc(
        ctx.count as size_t,
        (2 as size_t).wrapping_mul(::core::mem::size_of::<uint32_t>()),
    ) as *mut uint32_t;
    if offsets.is_null() {
        return 0 as uint32_t;
    }
    ctx.names = offsets;
    ctx.semantics = offsets.offset(ctx.count as isize);
    foreach_type(
        (*var).data_type,
        (*var).name,
        &raw const (*var).semantic,
        Some(
            write_fx_2_type_iter
                as unsafe extern "C" fn(
                    *const hlsl_type,
                    *const ::core::ffi::c_char,
                    *const hlsl_semantic,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
        &raw mut ctx as *mut ::core::ffi::c_void,
    );
    ctx.names = offsets;
    ctx.semantics = offsets.offset(ctx.count as isize);
    foreach_type(
        (*var).data_type,
        (*var).name,
        &raw const (*var).semantic,
        Some(
            write_fx_2_type_strings_iter
                as unsafe extern "C" fn(
                    *const hlsl_type,
                    *const ::core::ffi::c_char,
                    *const hlsl_semantic,
                    *mut ::core::ffi::c_void,
                ) -> (),
        ),
        &raw mut ctx as *mut ::core::ffi::c_void,
    );
    free(offsets as *mut ::core::ffi::c_void);
    return ctx.offset;
}
unsafe extern "C" fn write_fx_2_technique(
    mut var: *mut hlsl_ir_var,
    mut fx: *mut fx_write_context,
) {
    let mut name_offset: uint32_t = 0;
    let mut pass_count_offset: uint32_t = 0;
    let mut annotation_count_offset: uint32_t = 0;
    let mut count: uint32_t = 0 as uint32_t;
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut (*fx).structured;
    let mut pass: *mut hlsl_ir_var = ::core::ptr::null_mut::<hlsl_ir_var>();
    name_offset = write_string((*var).name, fx);
    put_u32(buffer, name_offset);
    annotation_count_offset = put_u32(buffer, 0 as uint32_t) as uint32_t;
    pass_count_offset = put_u32(buffer, 0 as uint32_t) as uint32_t;
    write_fx_2_annotations(var, annotation_count_offset, fx);
    pass = ((*(*var).scope).vars.next as *mut ::core::ffi::c_char)
        .offset(-(112 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_var;
    while &raw mut (*pass).scope_entry != &raw mut (*(*var).scope).vars {
        write_pass(pass, fx);
        count = count.wrapping_add(1);
        pass = ((*pass).scope_entry.next as *mut ::core::ffi::c_char)
            .offset(-(112 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_var;
    }
    set_u32(buffer, pass_count_offset as size_t, count);
}
unsafe extern "C" fn get_fx_default_numeric_value(
    mut r#type: *const hlsl_type,
    mut value: uint32_t,
) -> uint32_t {
    if (*r#type).e.numeric.r#type.0 == hlsl_base_type::HLSL_TYPE_BOOL.0 {
        return (value != 0) as ::core::ffi::c_int as uint32_t;
    }
    return value;
}
unsafe extern "C" fn write_fx_2_default_value(
    mut value_type: *mut hlsl_type,
    mut value: *mut hlsl_default_value,
    mut fx: *mut fx_write_context,
) -> uint32_t {
    let mut r#type: *const hlsl_type = hlsl_get_multiarray_element_type(value_type);
    let mut elements_count: uint32_t = hlsl_get_multiarray_size(value_type) as uint32_t;
    let mut i: uint32_t = 0;
    let mut j: uint32_t = 0;
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut (*fx).unstructured;
    let mut ctx: *mut hlsl_ctx = (*fx).ctx;
    let mut offset: uint32_t = (*buffer).size as uint32_t;
    let mut comp_count: ::core::ffi::c_uint = 0;
    if value.is_null() {
        return 0 as uint32_t;
    }
    comp_count = hlsl_type_component_count(r#type);
    i = 0 as uint32_t;
    while i < elements_count {
        match (*r#type).class {
            hlsl_type_class::HLSL_CLASS_SCALAR
            | hlsl_type_class::HLSL_CLASS_VECTOR
            | hlsl_type_class::HLSL_CLASS_MATRIX => {
                match (*r#type).e.numeric.r#type {
                    hlsl_base_type::HLSL_TYPE_FLOAT
                    | hlsl_base_type::HLSL_TYPE_HALF
                    | hlsl_base_type::HLSL_TYPE_INT
                    | hlsl_base_type::HLSL_TYPE_UINT
                    | hlsl_base_type::HLSL_TYPE_BOOL => {
                        j = 0 as uint32_t;
                        while j < comp_count as uint32_t {
                            put_u32(
                                buffer,
                                get_fx_default_numeric_value(r#type, (*value).number.u),
                            );
                            value = value.offset(1);
                            j = j.wrapping_add(1);
                        }
                    }
                    _ => {
                        hlsl_fixme_(
                            ctx,
                            &raw mut (*ctx).location,
                            b"write_fx_2_default_value\0".as_ptr()
                                as *const ::core::ffi::c_char,
                            b"Writing default values for numeric type %u is not implemented.\0"
                                .as_ptr() as *const ::core::ffi::c_char,
                            [
                                crate::c2rust_stable_varargs::Slot {
                                    integer: ((*r#type).e.numeric.r#type.0) as u32 as u64,
                                },
                            ]
                                .as_ptr(),
                        );
                    }
                }
            }
            hlsl_type_class::HLSL_CLASS_STRUCT => {
                let mut fields: *mut hlsl_struct_field = (*r#type).e.record.fields;
                j = 0 as uint32_t;
                while (j as size_t) < (*r#type).e.record.field_count {
                    write_fx_2_default_value(
                        (*fields.offset(j as isize)).r#type,
                        value,
                        fx,
                    );
                    value = value
                        .offset(
                            hlsl_type_component_count(
                                (*fields.offset(j as isize)).r#type,
                            ) as isize,
                        );
                    j = j.wrapping_add(1);
                }
            }
            _ => {
                hlsl_fixme_(
                    ctx,
                    &raw mut (*ctx).location,
                    b"write_fx_2_default_value\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Writing default values for class %u is not implemented.\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*r#type).class.0) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
            }
        }
        i = i.wrapping_add(1);
    }
    return offset;
}
unsafe extern "C" fn compile_shader(
    mut compile: *const hlsl_ir_compile,
    mut fx: *mut fx_write_context,
    mut code: *mut vkd3d_shader_code,
) -> bool {
    let mut d3dbc: bool = (*(*crate::required(compile)).profile).major_version < 4 as ::core::ffi::c_uint;
    let mut reflection: vkd3d_shader_code = vkd3d_shader_code {
        code: ::core::ptr::null::<::core::ffi::c_void>(),
        size: 0,
    };
    let mut profile: *const hlsl_profile_info = ::core::ptr::null::<hlsl_profile_info>();
    let mut ctx: *mut hlsl_ctx = (*fx).ctx;
    let mut program: vsir_program = vsir_program {
        shader_version: vkd3d_shader_version {
            r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major: 0,
            minor: 0,
        },
        instructions: vkd3d_shader_instruction_array {
            elements: ::core::ptr::null_mut::<vkd3d_shader_instruction>(),
            capacity: 0,
            count: 0,
        },
        input_signature: vsir_signature {
            elements: ::core::ptr::null_mut::<vsir_signature_element>(),
            elements_capacity: 0,
            element_count: 0,
        },
        output_signature: vsir_signature {
            elements: ::core::ptr::null_mut::<vsir_signature_element>(),
            elements_capacity: 0,
            element_count: 0,
        },
        patch_constant_signature: vsir_signature {
            elements: ::core::ptr::null_mut::<vsir_signature_element>(),
            elements_capacity: 0,
            element_count: 0,
        },
        descriptors: vsir_descriptor_info {
            descriptors: ::core::ptr::null_mut::<vsir_descriptor>(),
            capacity: 0,
            count: 0,
        },
        tgsms: ::core::ptr::null_mut::<vsir_tgsm>(),
        tgsm_capacity: 0,
        tgsm_count: 0,
        parameter_count: 0,
        parameters: ::core::ptr::null::<vkd3d_shader_parameter1>(),
        free_parameters: false,
        input_control_point_count: 0,
        output_control_point_count: 0,
        thread_group_size: vsir_thread_group_size {
            x: 0,
            y: 0,
            z: 0,
        },
        block_count: 0,
        temp_count: 0,
        ssa_count: 0,
        global_flags: vsir_global_flags(0),
        use_vocp: false,
        has_point_size: false,
        has_point_coord: false,
        has_fog: false,
        diffuse_written_mask: 0,
        cf_type: vsir_control_flow_type::VSIR_CF_STRUCTURED,
        tess_domain: vkd3d_tessellator_domain::VKD3D_TESSELLATOR_DOMAIN_INVALID,
        tess_partitioning: vkd3d_shader_tessellator_partitioning(0),
        tess_output_primitive: vkd3d_shader_tessellator_output_primitive(0),
        input_primitive: vkd3d_primitive_type::VKD3D_PT_UNDEFINED,
        output_topology: vkd3d_primitive_type::VKD3D_PT_UNDEFINED,
        vertices_out_count: 0,
        normalisation_level: vsir_normalisation_level::VSIR_NORMALISED_SM1,
        normalisation_flags: vsir_normalisation_flags {
            has_descriptor_info: false,
            has_no_modifiers: false,
            normalised_clip_cull_arrays: false,
        },
        io_dcls: [0; 2],
        features: vsir_features { rovs: false },
        source_files: vkd3d_shader_source_list {
            sources: ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
            capacity: 0,
            count: 0,
        },
        block_names: ::core::ptr::null_mut::<*const ::core::ffi::c_char>(),
        block_name_count: 0,
        icbs: ::core::ptr::null_mut::<*mut vkd3d_shader_immediate_constant_buffer>(),
        icb_capacity: 0,
        icb_count: 0,
        src_operands: vkd3d_shader_param_allocator {
            head: ::core::ptr::null_mut::<vkd3d_shader_param_node>(),
            current: ::core::ptr::null_mut::<vkd3d_shader_param_node>(),
            count: 0,
            stride: 0,
            index: 0,
        },
        dst_operands: vkd3d_shader_param_allocator {
            head: ::core::ptr::null_mut::<vkd3d_shader_param_node>(),
            current: ::core::ptr::null_mut::<vkd3d_shader_param_node>(),
            count: 0,
            stride: 0,
            index: 0,
        },
        f16_denormal_mode: vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_ANY,
        f32_denormal_mode: vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_ANY,
        f64_denormal_mode: vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_ANY,
    };
    let mut ret: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    static mut version_option: vkd3d_shader_compile_option = vkd3d_shader_compile_option {
        name: vkd3d_shader_compile_option_name::VKD3D_SHADER_COMPILE_OPTION_API_VERSION,
        value: vkd3d_shader_api_version::VKD3D_SHADER_API_VERSION_2_1.0,
    };
    let mut compile_info: vkd3d_shader_compile_info = vkd3d_shader_compile_info {
        r#type: vkd3d_shader_structure_type::VKD3D_SHADER_STRUCTURE_TYPE_COMPILE_INFO,
        next: ::core::ptr::null::<::core::ffi::c_void>(),
        source: vkd3d_shader_code {
            code: ::core::ptr::null::<::core::ffi::c_void>(),
            size: 0,
        },
        source_type: vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_NONE,
        target_type: vkd3d_shader_target_type::VKD3D_SHADER_TARGET_NONE,
        options: &raw const version_option,
        option_count: 1 as ::core::ffi::c_uint,
        log_level: vkd3d_shader_log_level::VKD3D_SHADER_LOG_NONE,
        source_name: ::core::ptr::null::<::core::ffi::c_char>(),
    };
    let mut version: vkd3d_shader_version = vkd3d_shader_version {
        r#type: (*(*crate::required(compile)).profile).r#type,
        major: (*(*crate::required(compile)).profile).major_version as uint8_t,
        minor: (*(*crate::required(compile)).profile).minor_version as uint8_t,
    };
    compile_info.target_type = vkd3d_shader_target_type(
        (if d3dbc as ::core::ffi::c_int != 0 {
            vkd3d_shader_target_type::VKD3D_SHADER_TARGET_D3D_BYTECODE.0
                as ::core::ffi::c_int
        } else {
            vkd3d_shader_target_type::VKD3D_SHADER_TARGET_DXBC_TPF.0
                as ::core::ffi::c_int
        }) as ::core::ffi::c_uint,
    );
    if !vsir_program_init(
        &raw mut program,
        &raw mut compile_info,
        &raw mut version,
        0 as ::core::ffi::c_uint,
        vsir_control_flow_type::VSIR_CF_STRUCTURED,
        vsir_normalisation_level(
            (if d3dbc as ::core::ffi::c_int != 0 {
                vsir_normalisation_level::VSIR_NORMALISED_SM1.0 as ::core::ffi::c_int
            } else {
                vsir_normalisation_level::VSIR_NORMALISED_SM4.0 as ::core::ffi::c_int
            }) as ::core::ffi::c_uint,
        ),
    ) {
        return r#false != 0;
    }
    profile = (*ctx).profile;
    (*ctx).profile = (*crate::required(compile)).profile as *const hlsl_profile_info;
    ret = hlsl_emit_vsir(
        ctx,
        &raw mut compile_info,
        (*crate::required(compile)).decl,
        &raw const (*crate::required(compile)).initializers,
        &raw mut program,
        &raw mut reflection,
    );
    (*ctx).profile = profile;
    if ret < 0 as ::core::ffi::c_int {
        vsir_program_cleanup(&raw mut program);
        return r#false != 0;
    }
    ret = vsir_program_compile(
        &raw mut program,
        &raw mut reflection,
        vkd3d_shader_init_config_flags(),
        &raw mut compile_info,
        code,
        (*ctx).message_context,
    );
    vkd3d_shader_free_shader_code(&raw mut reflection);
    vsir_program_cleanup(&raw mut program);
    return ret >= 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn write_fx_2_object_initializer(
    mut var: *const hlsl_ir_var,
    mut fx: *mut fx_write_context,
) -> uint32_t {
    let mut r#type: *const hlsl_type = hlsl_get_multiarray_element_type(
        (*var).data_type,
    );
    let mut i: ::core::ffi::c_uint = 0;
    let mut elements_count: ::core::ffi::c_uint = hlsl_get_multiarray_size(
        (*var).data_type,
    );
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut (*fx).objects;
    let mut offset: uint32_t = (*fx).unstructured.size as uint32_t;
    let mut id: uint32_t = 0;
    let mut size: uint32_t = 0;
    let mut ctx: *mut hlsl_ctx = (*fx).ctx;
    let mut code: vkd3d_shader_code = vkd3d_shader_code {
        code: ::core::ptr::null::<::core::ffi::c_void>(),
        size: 0,
    };
    let mut data: *const ::core::ffi::c_void = ::core::ptr::null::<
        ::core::ffi::c_void,
    >();
    i = 0 as ::core::ffi::c_uint;
    while i < elements_count {
        if (*r#type).class.0 == hlsl_type_class::HLSL_CLASS_SAMPLER.0 {
            hlsl_fixme_(
                ctx,
                &raw const (*var).loc,
                b"write_fx_2_object_initializer\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Writing fx_2_0 sampler objects initializers is not implemented.\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        } else {
            size = 0 as uint32_t;
            memset(
                &raw mut code as *mut ::core::ffi::c_void,
                0 as ::core::ffi::c_int,
                ::core::mem::size_of::<vkd3d_shader_code>(),
            );
            match (*r#type).class {
                hlsl_type_class::HLSL_CLASS_STRING => {
                    let mut string: *const ::core::ffi::c_char = if !(*(*var)
                        .default_values
                        .offset(i as isize))
                        .string
                        .is_null()
                    {
                        (*(*var).default_values.offset(i as isize)).string
                    } else {
                        b"\0".as_ptr() as *const ::core::ffi::c_char
                    };
                    size = strlen(string).wrapping_add(1 as size_t) as uint32_t;
                    data = string as *const ::core::ffi::c_void;
                }
                hlsl_type_class::HLSL_CLASS_TEXTURE => {}
                hlsl_type_class::HLSL_CLASS_PIXEL_SHADER
                | hlsl_type_class::HLSL_CLASS_VERTEX_SHADER => {
                    if !(*var).default_values.is_null()
                        && !(*(*var).default_values.offset(i as isize)).shader.is_null()
                        && compile_shader(
                            (*(*var).default_values.offset(i as isize)).shader,
                            fx,
                            &raw mut code,
                        ) as ::core::ffi::c_int != 0
                    {
                        size = code.size as uint32_t;
                        data = code.code;
                    }
                }
                _ => {
                    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
                    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                    vkd3d_debug_channel_printf(
                        vkd3d_dbg_channel,
                        VKD3D_DEBUG_ENV_NAME.as_ptr(),
                        vkd3d_dbg_class,
                        b"write_fx_2_object_initializer\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"%s:%u: Unreachable code reached.\n\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                pointer: (b"/source/libs/vkd3d-shader/fx.c\0".as_ptr()
                                    as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                            },
                            crate::c2rust_stable_varargs::Slot {
                                integer: (2005 as ::core::ffi::c_int) as u32 as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                    unreachable!();
                }
            }
            let c2rust_fresh5 = (*fx).object_variable_count;
            (*fx).object_variable_count = (*fx).object_variable_count.wrapping_add(1);
            id = c2rust_fresh5;
            put_u32(&raw mut (*fx).unstructured, id);
            put_u32(buffer, id);
            put_u32(buffer, size);
            if size != 0 {
                static mut pad: uint32_t = 0;
                bytecode_put_bytes(buffer, data, size as size_t);
                if size.wrapping_rem(4 as uint32_t) != 0 {
                    bytecode_put_bytes_unaligned(
                        buffer,
                        &raw const pad as *const ::core::ffi::c_void,
                        (4 as uint32_t).wrapping_sub(size.wrapping_rem(4 as uint32_t))
                            as size_t,
                    );
                }
            }
            vkd3d_shader_free_shader_code(&raw mut code);
        }
        i = i.wrapping_add(1);
    }
    return offset;
}
unsafe extern "C" fn write_fx_2_initial_value(
    mut var: *const hlsl_ir_var,
    mut fx: *mut fx_write_context,
) -> uint32_t {
    let mut r#type: *const hlsl_type = hlsl_get_multiarray_element_type(
        (*var).data_type,
    );
    let mut ctx: *mut hlsl_ctx = (*fx).ctx;
    let mut offset: uint32_t = 0;
    match (*r#type).class {
        hlsl_type_class::HLSL_CLASS_SCALAR
        | hlsl_type_class::HLSL_CLASS_VECTOR
        | hlsl_type_class::HLSL_CLASS_MATRIX
        | hlsl_type_class::HLSL_CLASS_STRUCT => {
            offset = write_fx_2_default_value(
                (*var).data_type,
                (*var).default_values,
                fx,
            );
        }
        hlsl_type_class::HLSL_CLASS_SAMPLER
        | hlsl_type_class::HLSL_CLASS_TEXTURE
        | hlsl_type_class::HLSL_CLASS_STRING
        | hlsl_type_class::HLSL_CLASS_PIXEL_SHADER
        | hlsl_type_class::HLSL_CLASS_VERTEX_SHADER => {
            offset = write_fx_2_object_initializer(var, fx);
        }
        _ => {
            offset = 0 as uint32_t;
            hlsl_fixme_(
                ctx,
                &raw const (*var).loc,
                b"write_fx_2_initial_value\0".as_ptr() as *const ::core::ffi::c_char,
                b"Writing initializer not implemented for parameter class %#x.\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*r#type).class.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
    }
    return offset;
}
unsafe extern "C" fn is_type_supported_fx_2(
    mut ctx: *mut hlsl_ctx,
    mut r#type: *const hlsl_type,
    mut loc: *const vkd3d_shader_location,
) -> bool {
    match (*r#type).class {
        hlsl_type_class::HLSL_CLASS_STRUCT => return r#true != 0,
        hlsl_type_class::HLSL_CLASS_SCALAR
        | hlsl_type_class::HLSL_CLASS_VECTOR
        | hlsl_type_class::HLSL_CLASS_MATRIX => return r#true != 0,
        hlsl_type_class::HLSL_CLASS_ARRAY => {
            return is_type_supported_fx_2(ctx, (*r#type).e.array.r#type, loc);
        }
        hlsl_type_class::HLSL_CLASS_TEXTURE | hlsl_type_class::HLSL_CLASS_SAMPLER => {
            match (*r#type).sampler_dim {
                hlsl_sampler_dim::HLSL_SAMPLER_DIM_1D
                | hlsl_sampler_dim::HLSL_SAMPLER_DIM_2D
                | hlsl_sampler_dim::HLSL_SAMPLER_DIM_3D
                | hlsl_sampler_dim::HLSL_SAMPLER_DIM_CUBE
                | hlsl_sampler_dim::HLSL_SAMPLER_DIM_GENERIC => return r#true != 0,
                _ => return r#false != 0,
            }
        }
        hlsl_type_class::HLSL_CLASS_STRING
        | hlsl_type_class::HLSL_CLASS_PIXEL_SHADER
        | hlsl_type_class::HLSL_CLASS_VERTEX_SHADER => return r#true != 0,
        hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_STATE
        | hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_VIEW
        | hlsl_type_class::HLSL_CLASS_UAV
        | hlsl_type_class::HLSL_CLASS_RASTERIZER_STATE
        | hlsl_type_class::HLSL_CLASS_RENDER_TARGET_VIEW
        | hlsl_type_class::HLSL_CLASS_VOID
        | hlsl_type_class::HLSL_CLASS_COMPUTE_SHADER
        | hlsl_type_class::HLSL_CLASS_DOMAIN_SHADER
        | hlsl_type_class::HLSL_CLASS_HULL_SHADER
        | hlsl_type_class::HLSL_CLASS_GEOMETRY_SHADER
        | hlsl_type_class::HLSL_CLASS_BLEND_STATE
        | hlsl_type_class::HLSL_CLASS_EFFECT_GROUP
        | hlsl_type_class::HLSL_CLASS_ERROR
        | hlsl_type_class::HLSL_CLASS_PASS
        | hlsl_type_class::HLSL_CLASS_TECHNIQUE
        | hlsl_type_class::HLSL_CLASS_CONSTANT_BUFFER
        | hlsl_type_class::HLSL_CLASS_NULL
        | hlsl_type_class::HLSL_CLASS_STREAM_OUTPUT
        | _ => {}
    }
    return r#false != 0;
}
unsafe extern "C" fn write_fx_2_parameters(mut fx: *mut fx_write_context) {
    let mut desc_offset: uint32_t = 0;
    let mut value_offset: uint32_t = 0;
    let mut flags: uint32_t = 0;
    let mut annotation_count_offset: uint32_t = 0;
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut (*fx).structured;
    let mut ctx: *mut hlsl_ctx = (*fx).ctx;
    let mut var: *mut hlsl_ir_var = ::core::ptr::null_mut::<hlsl_ir_var>();
    var = ((*(*ctx).globals).vars.next as *mut ::core::ffi::c_char)
        .offset(-(112 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_var;
    while &raw mut (*var).scope_entry != &raw mut (*(*ctx).globals).vars {
        if is_type_supported_fx_2(ctx, (*var).data_type, &raw mut (*var).loc) {
            desc_offset = write_fx_2_parameter(var, fx);
            value_offset = write_fx_2_initial_value(var, fx);
            flags = 0 as uint32_t;
            if (*var).storage_modifiers & HLSL_STORAGE_SHARED as uint32_t != 0 {
                flags
                    |= fx_2_parameter_flags::IS_SHARED.0 as ::core::ffi::c_int
                        as uint32_t;
            }
            put_u32(buffer, desc_offset);
            put_u32(buffer, value_offset);
            put_u32(buffer, flags);
            annotation_count_offset = put_u32(buffer, 0 as uint32_t) as uint32_t;
            write_fx_2_annotations(var, annotation_count_offset, fx);
            (*fx).parameter_count = (*fx).parameter_count.wrapping_add(1);
        }
        var = ((*var).scope_entry.next as *mut ::core::ffi::c_char)
            .offset(-(112 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_var;
    }
}
unsafe extern "C" fn write_fx_2_annotation(
    mut var: *mut hlsl_ir_var,
    mut fx: *mut fx_write_context,
) {
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut (*fx).structured;
    let mut desc_offset: uint32_t = 0;
    let mut value_offset: uint32_t = 0;
    desc_offset = write_fx_2_parameter(var, fx);
    value_offset = write_fx_2_initial_value(var, fx);
    put_u32(buffer, desc_offset);
    put_u32(buffer, value_offset);
}
unsafe extern "C" fn write_fx_2_state_type(
    mut entry: *const hlsl_state_block_entry,
    mut fx: *mut fx_write_context,
) -> uint32_t {
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut (*fx).unstructured;
    let mut value: *mut hlsl_ir_node = (*(*entry).args).node;
    let mut data_type: *mut hlsl_type = (*value).data_type;
    let mut offset: uint32_t = 0;
    offset = put_u32(
        buffer,
        hlsl_sm1_base_type(
                data_type,
                r#false != 0,
                hlsl_sampler_dim::HLSL_SAMPLER_DIM_GENERIC,
            )
            .0 as uint32_t,
    ) as uint32_t;
    put_u32(
        buffer,
        D3DXPARAMETER_CLASS::D3DXPC_MATRIX_ROWS.0 as ::core::ffi::c_int as uint32_t,
    );
    put_u32(buffer, 0 as uint32_t);
    put_u32(buffer, 0 as uint32_t);
    put_u32(buffer, 1 as uint32_t);
    put_u32(buffer, (*entry).args_count as uint32_t);
    put_u32(buffer, 1 as uint32_t);
    return offset;
}
unsafe extern "C" fn write_fx_2_state_assignment(
    mut var: *const hlsl_ir_var,
    mut entry: *mut hlsl_state_block_entry,
    mut fx: *mut fx_write_context,
) {
    let mut unstructured: *mut vkd3d_bytecode_buffer = &raw mut (*fx).unstructured;
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut (*fx).structured;
    let mut value: uint32_t = 0 as uint32_t;
    let mut r#type: uint32_t = 0 as uint32_t;
    let mut rhs_offset: uint32_t = 0;
    let mut type_offset: uint32_t = 0;
    let mut value_node: *mut hlsl_ir_node = (*(*entry).args).node;
    let mut ctx: *mut hlsl_ctx = (*fx).ctx;
    let mut c: *mut hlsl_ir_constant = ::core::ptr::null_mut::<hlsl_ir_constant>();
    put_u32(buffer, (*entry).name_id as uint32_t);
    put_u32(buffer, (*entry).lhs_index as uint32_t);
    type_offset = put_u32(buffer, 0 as uint32_t) as uint32_t;
    rhs_offset = put_u32(buffer, 0 as uint32_t) as uint32_t;
    match (*value_node).r#type {
        hlsl_ir_node_type::HLSL_IR_CONSTANT => {
            r#type = write_fx_2_state_type(entry, fx);
            value = (*unstructured).size as uint32_t;
            let mut i: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            while (i as ::core::ffi::c_uint) < (*entry).args_count {
                c = hlsl_ir_constant((*(*entry).args.offset(i as isize)).node);
                put_u32(unstructured, (*c).value.u[0usize].u);
                i += 1;
            }
        }
        _ => {
            hlsl_fixme_(
                ctx,
                &raw const (*var).loc,
                b"write_fx_2_state_assignment\0".as_ptr() as *const ::core::ffi::c_char,
                b"Unsupported assignment type for state %s.\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*entry).name) as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
    }
    set_u32(buffer, type_offset as size_t, r#type);
    set_u32(buffer, rhs_offset as size_t, value);
}
static mut fx_2_ops: fx_write_context_ops = fx_write_context_ops {
    write_string: Some(
        write_fx_2_string
            as unsafe extern "C" fn(
                *const ::core::ffi::c_char,
                *mut fx_write_context,
            ) -> uint32_t,
    ),
    write_technique: Some(
        write_fx_2_technique
            as unsafe extern "C" fn(*mut hlsl_ir_var, *mut fx_write_context) -> (),
    ),
    write_pass: Some(
        write_fx_2_pass
            as unsafe extern "C" fn(*mut hlsl_ir_var, *mut fx_write_context) -> (),
    ),
    write_annotation: Some(
        write_fx_2_annotation
            as unsafe extern "C" fn(*mut hlsl_ir_var, *mut fx_write_context) -> (),
    ),
    write_state_assignment: Some(
        write_fx_2_state_assignment
            as unsafe extern "C" fn(
                *const hlsl_ir_var,
                *mut hlsl_state_block_entry,
                *mut fx_write_context,
            ) -> (),
    ),
    resolve_state_block_values: Some(
        resolve_fx_2_state_block_values
            as unsafe extern "C" fn(
                *mut hlsl_ir_var,
                *mut hlsl_state_block_entry,
                *mut fx_write_context,
            ) -> (),
    ),
    are_child_effects_supported: false,
};
unsafe extern "C" fn hlsl_fx_2_write(
    mut ctx: *mut hlsl_ctx,
    mut out: *mut vkd3d_shader_code,
) -> ::core::ffi::c_int {
    let mut offset: uint32_t = 0;
    let mut size: uint32_t = 0;
    let mut technique_count: uint32_t = 0;
    let mut shader_count: uint32_t = 0;
    let mut parameter_count: uint32_t = 0;
    let mut object_count: uint32_t = 0;
    let mut buffer: vkd3d_bytecode_buffer = vkd3d_bytecode_buffer {
        data: ::core::ptr::null_mut::<uint8_t>(),
        size: 0,
        capacity: 0,
        status: 0,
    };
    let mut structured: *mut vkd3d_bytecode_buffer = ::core::ptr::null_mut::<
        vkd3d_bytecode_buffer,
    >();
    let mut fx: fx_write_context = fx_write_context {
        ctx: ::core::ptr::null_mut::<hlsl_ctx>(),
        unstructured: vkd3d_bytecode_buffer {
            data: ::core::ptr::null_mut::<uint8_t>(),
            size: 0,
            capacity: 0,
            status: 0,
        },
        structured: vkd3d_bytecode_buffer {
            data: ::core::ptr::null_mut::<uint8_t>(),
            size: 0,
            capacity: 0,
            status: 0,
        },
        objects: vkd3d_bytecode_buffer {
            data: ::core::ptr::null_mut::<uint8_t>(),
            size: 0,
            capacity: 0,
            status: 0,
        },
        strings: rb_tree {
            compare: None,
            root: ::core::ptr::null_mut::<rb_entry>(),
        },
        types: list {
            next: ::core::ptr::null_mut::<list>(),
            prev: ::core::ptr::null_mut::<list>(),
        },
        min_technique_version: 0,
        max_technique_version: 0,
        technique_count: 0,
        group_count: 0,
        buffer_count: 0,
        shared_buffer_count: 0,
        numeric_variable_count: 0,
        shared_numeric_variable_count: 0,
        object_variable_count: 0,
        shared_object_count: 0,
        shader_count: 0,
        parameter_count: 0,
        dsv_count: 0,
        rtv_count: 0,
        texture_count: 0,
        uav_count: 0,
        sampler_state_count: 0,
        depth_stencil_state_count: 0,
        rasterizer_state_count: 0,
        blend_state_count: 0,
        string_count: 0,
        inline_shader_count: 0,
        status: 0,
        child_effect: false,
        include_empty_buffers: false,
        ops: ::core::ptr::null::<fx_write_context_ops>(),
    };
    fx_write_context_init(ctx, &raw const fx_2_ops, &raw mut fx);
    fx.object_variable_count = 1 as uint32_t;
    structured = &raw mut fx.structured;
    put_u32(&raw mut fx.unstructured, 0 as uint32_t);
    put_u32(&raw mut buffer, 0xfeff0901 as uint32_t);
    offset = put_u32(&raw mut buffer, 0 as uint32_t) as uint32_t;
    parameter_count = put_u32(structured, 0 as uint32_t) as uint32_t;
    technique_count = put_u32(structured, 0 as uint32_t) as uint32_t;
    shader_count = put_u32(structured, 0 as uint32_t) as uint32_t;
    object_count = put_u32(structured, 0 as uint32_t) as uint32_t;
    write_fx_2_parameters(&raw mut fx);
    write_techniques((*ctx).globals, &raw mut fx);
    put_u32(structured, fx.object_variable_count.wrapping_sub(1 as uint32_t));
    put_u32(structured, 0 as uint32_t);
    bytecode_put_bytes(
        structured,
        fx.objects.data as *const ::core::ffi::c_void,
        fx.objects.size,
    );
    set_u32(structured, parameter_count as size_t, fx.parameter_count);
    set_u32(structured, object_count as size_t, fx.object_variable_count);
    set_u32(structured, technique_count as size_t, fx.technique_count);
    set_u32(structured, shader_count as size_t, fx.shader_count);
    size = align(fx.unstructured.size as uint64_t, 4 as size_t) as uint32_t;
    set_u32(&raw mut buffer, offset as size_t, size);
    bytecode_put_bytes(
        &raw mut buffer,
        fx.unstructured.data as *const ::core::ffi::c_void,
        fx.unstructured.size,
    );
    bytecode_put_bytes(
        &raw mut buffer,
        fx.structured.data as *const ::core::ffi::c_void,
        fx.structured.size,
    );
    vkd3d_free(fx.unstructured.data as *mut ::core::ffi::c_void);
    vkd3d_free(fx.structured.data as *mut ::core::ffi::c_void);
    vkd3d_free(fx.objects.data as *mut ::core::ffi::c_void);
    if fx.technique_count == 0 {
        hlsl_error_(
            ctx,
            &raw mut (*ctx).location,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_MISSING_TECHNIQUE,
            b"hlsl_fx_2_write\0".as_ptr() as *const ::core::ffi::c_char,
            b"No techniques found.\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    if fx.status < 0 as ::core::ffi::c_int {
        (*ctx).result = fx.status;
    }
    if (*ctx).result == 0 {
        vkd3d_shader_code_from_bytecode_buffer(out, &raw mut buffer);
    }
    vkd3d_bytecode_buffer_cleanup(&raw mut buffer);
    return fx_write_context_cleanup(&raw mut fx);
}
static mut fx_4_ops: fx_write_context_ops = fx_write_context_ops {
    write_string: Some(
        write_fx_4_string
            as unsafe extern "C" fn(
                *const ::core::ffi::c_char,
                *mut fx_write_context,
            ) -> uint32_t,
    ),
    write_technique: Some(
        write_fx_4_technique
            as unsafe extern "C" fn(*mut hlsl_ir_var, *mut fx_write_context) -> (),
    ),
    write_pass: Some(
        write_fx_4_pass
            as unsafe extern "C" fn(*mut hlsl_ir_var, *mut fx_write_context) -> (),
    ),
    write_annotation: Some(
        write_fx_4_annotation
            as unsafe extern "C" fn(*mut hlsl_ir_var, *mut fx_write_context) -> (),
    ),
    write_state_assignment: Some(
        write_fx_4_state_assignment
            as unsafe extern "C" fn(
                *const hlsl_ir_var,
                *mut hlsl_state_block_entry,
                *mut fx_write_context,
            ) -> (),
    ),
    resolve_state_block_values: Some(
        resolve_fx_4_state_block_values
            as unsafe extern "C" fn(
                *mut hlsl_ir_var,
                *mut hlsl_state_block_entry,
                *mut fx_write_context,
            ) -> (),
    ),
    are_child_effects_supported: r#true != 0,
};
unsafe extern "C" fn write_fx_4_default_value(
    mut value_type: *mut hlsl_type,
    mut value: *mut hlsl_default_value,
    mut fx: *mut fx_write_context,
) -> uint32_t {
    let mut r#type: *const hlsl_type = hlsl_get_multiarray_element_type(value_type);
    let mut elements_count: uint32_t = hlsl_get_multiarray_size(value_type) as uint32_t;
    let mut i: uint32_t = 0;
    let mut j: uint32_t = 0;
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut (*fx).unstructured;
    let mut ctx: *mut hlsl_ctx = (*fx).ctx;
    let mut offset: uint32_t = (*buffer).size as uint32_t;
    let mut comp_count: ::core::ffi::c_uint = 0;
    if value.is_null() {
        return 0 as uint32_t;
    }
    comp_count = hlsl_type_component_count(r#type);
    i = 0 as uint32_t;
    while i < elements_count {
        match (*r#type).class {
            hlsl_type_class::HLSL_CLASS_SCALAR
            | hlsl_type_class::HLSL_CLASS_VECTOR
            | hlsl_type_class::HLSL_CLASS_MATRIX => {
                match (*r#type).e.numeric.r#type {
                    hlsl_base_type::HLSL_TYPE_FLOAT
                    | hlsl_base_type::HLSL_TYPE_HALF
                    | hlsl_base_type::HLSL_TYPE_INT
                    | hlsl_base_type::HLSL_TYPE_UINT
                    | hlsl_base_type::HLSL_TYPE_BOOL => {
                        j = 0 as uint32_t;
                        while j < comp_count as uint32_t {
                            put_u32_unaligned(
                                buffer,
                                get_fx_default_numeric_value(r#type, (*value).number.u),
                            );
                            value = value.offset(1);
                            j = j.wrapping_add(1);
                        }
                    }
                    _ => {
                        hlsl_fixme_(
                            ctx,
                            &raw mut (*ctx).location,
                            b"write_fx_4_default_value\0".as_ptr()
                                as *const ::core::ffi::c_char,
                            b"Writing default values for numeric type %u is not implemented.\0"
                                .as_ptr() as *const ::core::ffi::c_char,
                            [
                                crate::c2rust_stable_varargs::Slot {
                                    integer: ((*r#type).e.numeric.r#type.0) as u32 as u64,
                                },
                            ]
                                .as_ptr(),
                        );
                    }
                }
            }
            hlsl_type_class::HLSL_CLASS_STRUCT => {
                let mut fields: *mut hlsl_struct_field = (*r#type).e.record.fields;
                j = 0 as uint32_t;
                while (j as size_t) < (*r#type).e.record.field_count {
                    write_fx_4_default_value(
                        (*fields.offset(j as isize)).r#type,
                        value,
                        fx,
                    );
                    value = value
                        .offset(
                            hlsl_type_component_count(
                                (*fields.offset(j as isize)).r#type,
                            ) as isize,
                        );
                    j = j.wrapping_add(1);
                }
            }
            _ => {
                hlsl_fixme_(
                    ctx,
                    &raw mut (*ctx).location,
                    b"write_fx_4_default_value\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Writing default values for class %u is not implemented.\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*r#type).class.0) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
            }
        }
        i = i.wrapping_add(1);
    }
    return offset;
}
unsafe extern "C" fn write_fx_4_string_initializer(
    mut var: *mut hlsl_ir_var,
    mut fx: *mut fx_write_context,
) {
    let mut elements_count: uint32_t = hlsl_get_multiarray_size((*var).data_type)
        as uint32_t;
    let mut i: uint32_t = 0;
    let mut value: *const hlsl_default_value = (*var).default_values;
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut (*fx).structured;
    let mut ctx: *mut hlsl_ctx = (*fx).ctx;
    let mut offset: uint32_t = 0;
    if value.is_null() {
        hlsl_error_(
            ctx,
            &raw mut (*var).loc,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_INVALID_SYNTAX,
            b"write_fx_4_string_initializer\0".as_ptr() as *const ::core::ffi::c_char,
            b"String objects have to be initialized.\0".as_ptr()
                as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        return;
    }
    i = 0 as uint32_t;
    while i < elements_count {
        offset = write_fx_4_string((*value).string, fx);
        put_u32(buffer, offset);
        i = i.wrapping_add(1);
        value = value.offset(1);
    }
}
unsafe extern "C" fn write_fx_4_numeric_variable(
    mut var: *mut hlsl_ir_var,
    mut shared: bool,
    mut fx: *mut fx_write_context,
) {
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut (*fx).structured;
    let mut name_offset: uint32_t = 0;
    let mut type_offset: uint32_t = 0;
    let mut value_offset: uint32_t = 0;
    let mut semantic_offset: uint32_t = 0;
    let mut flags: uint32_t = 0 as uint32_t;
    if (*var).has_explicit_bind_point() != 0 {
        flags
            |= fx_4_type_constants::FX_4_HAS_EXPLICIT_BIND_POINT.0 as ::core::ffi::c_int
                as uint32_t;
    }
    type_offset = write_var_type(var, fx);
    name_offset = write_string((*var).name, fx);
    semantic_offset = write_string((*var).semantic.raw_name, fx);
    put_u32(buffer, name_offset);
    put_u32(buffer, type_offset);
    semantic_offset = put_u32(buffer, semantic_offset) as uint32_t;
    put_u32(buffer, ((*var).buffer_offset as uint32_t).wrapping_mul(4 as uint32_t));
    value_offset = put_u32(buffer, 0 as uint32_t) as uint32_t;
    put_u32(buffer, flags);
    if shared {
        (*fx).shared_numeric_variable_count = (*fx)
            .shared_numeric_variable_count
            .wrapping_add(1);
    } else {
        let mut offset: uint32_t = write_fx_4_default_value(
            (*var).data_type,
            (*var).default_values,
            fx,
        );
        set_u32(buffer, value_offset as size_t, offset);
        write_fx_4_annotations((*var).annotations, fx);
        (*fx).numeric_variable_count = (*fx).numeric_variable_count.wrapping_add(1);
    };
}
unsafe extern "C" fn write_fx_4_annotation(
    mut var: *mut hlsl_ir_var,
    mut fx: *mut fx_write_context,
) {
    let mut r#type: *const hlsl_type = hlsl_get_multiarray_element_type(
        (*var).data_type,
    );
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut (*fx).structured;
    let mut name_offset: uint32_t = 0;
    let mut type_offset: uint32_t = 0;
    let mut offset: uint32_t = 0;
    let mut ctx: *mut hlsl_ctx = (*fx).ctx;
    name_offset = write_string((*var).name, fx);
    type_offset = write_var_type(var, fx);
    put_u32(buffer, name_offset);
    put_u32(buffer, type_offset);
    if hlsl_is_numeric_type(r#type) {
        offset = write_fx_4_default_value((*var).data_type, (*var).default_values, fx);
        put_u32(buffer, offset);
    } else if (*r#type).class.0 == hlsl_type_class::HLSL_CLASS_STRING.0 {
        write_fx_4_string_initializer(var, fx);
    } else {
        hlsl_fixme_(
            ctx,
            &raw mut (*var).loc,
            b"write_fx_4_annotation\0".as_ptr() as *const ::core::ffi::c_char,
            b"Writing annotations for type class %u is not implemented.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*r#type).class.0) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    };
}
unsafe extern "C" fn get_fx_4_state_enum_value(
    mut pairs: *const rhs_named_value,
    mut name: *const ::core::ffi::c_char,
    mut value: *mut ::core::ffi::c_uint,
) -> bool {
    while !(*pairs).name.is_null() {
        if ascii_strcasecmp((*pairs).name, name) == 0 {
            *value = (*pairs).value;
            return r#true != 0;
        }
        pairs = pairs.offset(1);
    }
    return r#false != 0;
}
unsafe extern "C" fn write_fx_4_state_numeric_value(
    mut value: *mut hlsl_ir_constant,
    mut fx: *mut fx_write_context,
) -> uint32_t {
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut (*fx).unstructured;
    let mut data_type: *mut hlsl_type = (*value).node.data_type;
    let mut ctx: *mut hlsl_ctx = (*fx).ctx;
    let mut i: uint32_t = 0;
    let mut r#type: uint32_t = 0;
    let mut offset: uint32_t = 0;
    let mut count: ::core::ffi::c_uint = hlsl_type_component_count(data_type);
    offset = put_u32_unaligned(buffer, count as uint32_t) as uint32_t;
    i = 0 as uint32_t;
    while i < count as uint32_t {
        match (*data_type).e.numeric.r#type {
            hlsl_base_type::HLSL_TYPE_FLOAT
            | hlsl_base_type::HLSL_TYPE_INT
            | hlsl_base_type::HLSL_TYPE_UINT
            | hlsl_base_type::HLSL_TYPE_BOOL => {
                r#type = fx_4_numeric_base_types[(*data_type).e.numeric.r#type.0
                    as usize];
            }
            _ => {
                r#type = 0 as uint32_t;
                hlsl_fixme_(
                    ctx,
                    &raw mut (*ctx).location,
                    b"write_fx_4_state_numeric_value\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Unsupported numeric state value type %u.\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*data_type).e.numeric.r#type.0) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
            }
        }
        put_u32_unaligned(buffer, r#type);
        put_u32_unaligned(
            buffer,
            get_fx_default_numeric_value(data_type, (*value).value.u[i as usize].u),
        );
        i = i.wrapping_add(1);
    }
    return offset;
}
unsafe extern "C" fn write_shader_blob(
    mut compile: *const hlsl_ir_compile,
    mut fx: *mut fx_write_context,
) -> uint32_t {
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut (*fx).unstructured;
    let mut code: vkd3d_shader_code = vkd3d_shader_code {
        code: ::core::ptr::null::<::core::ffi::c_void>(),
        size: 0,
    };
    let mut offset: uint32_t = 0;
    if !compile_shader(compile, fx, &raw mut code) {
        return 0 as uint32_t;
    }
    offset = put_u32(buffer, code.size as uint32_t) as uint32_t;
    bytecode_put_bytes_unaligned(buffer, code.code, code.size);
    vkd3d_shader_free_shader_code(&raw mut code);
    return offset;
}
unsafe extern "C" fn write_fx_4_shader(
    mut r#type: fx_shader_type,
    mut compile: *const hlsl_ir_compile,
    mut buffer: *mut vkd3d_bytecode_buffer,
    mut fx: *mut fx_write_context,
) -> uint32_t {
    let mut shader: fx_5_shader = fx_5_shader {
        offset: 0 as uint32_t,
        sodecl: [0; 4],
        sodecl_count: 0,
        rast_stream: 0,
        iface_bindings_count: 0,
        iface_bindings: 0,
    };
    let mut ret: uint32_t = 0;
    if !compile.is_null() {
        shader = fx_5_shader {
            offset: write_shader_blob(compile, fx),
            sodecl: [0; 4],
            sodecl_count: (if (*crate::required(compile)).output.count > 1 as ::core::ffi::c_uint {
                4 as ::core::ffi::c_int
            } else {
                0 as ::core::ffi::c_int
            }) as uint32_t,
            rast_stream: (*crate::required(compile)).output.stream,
            iface_bindings_count: 0,
            iface_bindings: 0,
        };
        let mut i: size_t = 0 as size_t;
        while i < (*crate::required(compile)).output.count as size_t {
            shader.sodecl[i] = write_string((*crate::required(compile)).output.decls[i], fx);
            i = i.wrapping_add(1);
        }
    }
    match r#type {
        fx_shader_type::FX4_SHADER => {
            ret = put_u32(buffer, shader.offset) as uint32_t;
        }
        fx_shader_type::FX4_SHADER_SO => {
            ret = put_u32(buffer, shader.offset) as uint32_t;
            put_u32(buffer, shader.sodecl[0usize]);
        }
        fx_shader_type::FX5_SHADER => {
            ret = bytecode_put_bytes(
                buffer,
                &raw mut shader as *const ::core::ffi::c_void,
                ::core::mem::size_of::<fx_5_shader>(),
            ) as uint32_t;
        }
        _ => {
            ret = 0 as uint32_t;
        }
    }
    return ret;
}
unsafe extern "C" fn write_fx_4_state_assignment(
    mut var: *const hlsl_ir_var,
    mut entry: *mut hlsl_state_block_entry,
    mut fx: *mut fx_write_context,
) {
    let mut value_offset: uint32_t = 0 as uint32_t;
    let mut assignment_type: uint32_t = 0 as uint32_t;
    let mut rhs_offset: uint32_t = 0;
    let mut type_offset: uint32_t = 0;
    let mut offset: uint32_t = 0;
    let mut unstructured: *mut vkd3d_bytecode_buffer = &raw mut (*fx).unstructured;
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut (*fx).structured;
    let mut value: *mut hlsl_ir_node = (*(*entry).args).node;
    let mut ctx: *mut hlsl_ctx = (*fx).ctx;
    let mut index_var: *mut hlsl_ir_var = ::core::ptr::null_mut::<hlsl_ir_var>();
    let mut c: *mut hlsl_ir_constant = ::core::ptr::null_mut::<hlsl_ir_constant>();
    let mut load: *mut hlsl_ir_load = ::core::ptr::null_mut::<hlsl_ir_load>();
    put_u32(buffer, (*entry).name_id as uint32_t);
    put_u32(buffer, (*entry).lhs_index as uint32_t);
    type_offset = put_u32(buffer, 0 as uint32_t) as uint32_t;
    rhs_offset = put_u32(buffer, 0 as uint32_t) as uint32_t;
    match (*value).r#type {
        hlsl_ir_node_type::HLSL_IR_CONSTANT => {
            c = hlsl_ir_constant(value);
            value_offset = write_fx_4_state_numeric_value(c, fx);
            assignment_type = fx_4_type_constants::FX_4_ASSIGNMENT_CONSTANT.0
                as ::core::ffi::c_int as uint32_t;
        }
        hlsl_ir_node_type::HLSL_IR_LOAD => {
            load = hlsl_ir_load(value);
            if (*load).src.path_len != 0 {
                hlsl_fixme_(
                    ctx,
                    &raw const (*var).loc,
                    b"write_fx_4_state_assignment\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Indexed access in RHS values is not implemented.\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
            }
            value_offset = write_fx_4_string((*(*load).src.var).name, fx);
            assignment_type = fx_4_type_constants::FX_4_ASSIGNMENT_VARIABLE.0
                as ::core::ffi::c_int as uint32_t;
        }
        hlsl_ir_node_type::HLSL_IR_INDEX => {
            let mut index: *mut hlsl_ir_index = hlsl_ir_index(value);
            let mut val: *mut hlsl_ir_node = (*index).val.node;
            let mut idx: *mut hlsl_ir_node = (*index).idx.node;
            let mut r#type: *mut hlsl_type = ::core::ptr::null_mut::<hlsl_type>();
            if (*val).r#type.0 != hlsl_ir_node_type::HLSL_IR_LOAD.0 {
                hlsl_fixme_(
                    ctx,
                    &raw const (*var).loc,
                    b"write_fx_4_state_assignment\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Unexpected indexed RHS value type.\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
            } else {
                load = hlsl_ir_load(val);
                value_offset = write_fx_4_string((*(*load).src.var).name, fx);
                r#type = (*(*load).src.var).data_type;
                's_161: {
                    match (*idx).r#type {
                        hlsl_ir_node_type::HLSL_IR_CONSTANT => {
                            c = hlsl_ir_constant(idx);
                            value_offset = put_u32(unstructured, value_offset)
                                as uint32_t;
                            put_u32(unstructured, (*c).value.u[0usize].u);
                            assignment_type = fx_4_type_constants::FX_4_ASSIGNMENT_ARRAY_CONSTANT_INDEX
                                .0 as ::core::ffi::c_int as uint32_t;
                            if (*c).value.u[0usize].u
                                >= (*r#type).e.array.elements_count as uint32_t
                            {
                                hlsl_error_(
                                    ctx,
                                    &raw const (*var).loc,
                                    vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_OFFSET_OUT_OF_BOUNDS,
                                    b"write_fx_4_state_assignment\0".as_ptr()
                                        as *const ::core::ffi::c_char,
                                    b"Array index %u exceeds array size %u.\0".as_ptr()
                                        as *const ::core::ffi::c_char,
                                    [
                                        crate::c2rust_stable_varargs::Slot {
                                            integer: ((*c).value.u[0usize].u) as u32 as u64,
                                        },
                                        crate::c2rust_stable_varargs::Slot {
                                            integer: ((*r#type).e.array.elements_count) as u32 as u64,
                                        },
                                    ]
                                        .as_ptr(),
                                );
                            }
                            break 's_161;
                        }
                        hlsl_ir_node_type::HLSL_IR_LOAD => {
                            load = hlsl_ir_load(idx);
                            index_var = (*load).src.var;
                            if hlsl_types_are_equal(
                                (*index_var).data_type,
                                hlsl_get_scalar_type(ctx, hlsl_base_type::HLSL_TYPE_UINT),
                            ) as ::core::ffi::c_int != 0 && (*load).src.path_len == 0
                            {
                                offset = write_fx_4_string((*index_var).name, fx);
                                value_offset = put_u32(unstructured, value_offset)
                                    as uint32_t;
                                put_u32(unstructured, offset);
                                assignment_type = fx_4_type_constants::FX_4_ASSIGNMENT_ARRAY_VARIABLE_INDEX
                                    .0 as ::core::ffi::c_int as uint32_t;
                                break 's_161;
                            }
                        }
                        _ => {}
                    }
                    hlsl_fixme_(
                        ctx,
                        &raw const (*var).loc,
                        b"write_fx_4_state_assignment\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Complex array index expressions in RHS values are not implemented.\0"
                            .as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
            }
        }
        hlsl_ir_node_type::HLSL_IR_COMPILE => {
            let mut shader_type: fx_shader_type = fx_shader_type::FX_SHADER_NONE;
            if hlsl_version_lt(ctx, 5 as ::core::ffi::c_uint, 0 as ::core::ffi::c_uint) {
                assignment_type = fx_4_type_constants::FX_4_ASSIGNMENT_INLINE_SHADER.0
                    as ::core::ffi::c_int as uint32_t;
                shader_type = fx_shader_type::FX4_SHADER_SO;
            } else {
                assignment_type = fx_4_type_constants::FX_5_ASSIGNMENT_INLINE_SHADER.0
                    as ::core::ffi::c_int as uint32_t;
                shader_type = fx_shader_type::FX5_SHADER;
            }
            value_offset = write_fx_4_shader(
                shader_type,
                hlsl_ir_compile(value),
                unstructured,
                fx,
            );
            (*fx).inline_shader_count = (*fx).inline_shader_count.wrapping_add(1);
            (*fx).shader_count = (*fx).shader_count.wrapping_add(1);
        }
        _ => {
            hlsl_fixme_(
                ctx,
                &raw const (*var).loc,
                b"write_fx_4_state_assignment\0".as_ptr() as *const ::core::ffi::c_char,
                b"Unsupported assignment type for state %s.\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*entry).name) as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
    }
    set_u32(buffer, type_offset as size_t, assignment_type);
    set_u32(buffer, rhs_offset as size_t, value_offset);
}
unsafe extern "C" fn state_block_contains_state(
    mut entry: *const hlsl_state_block_entry,
    mut start_index: ::core::ffi::c_uint,
    mut block: *mut hlsl_state_block,
) -> bool {
    let mut i: ::core::ffi::c_uint = 0;
    i = start_index;
    while (i as size_t) < (*block).count {
        let mut cur: *const hlsl_state_block_entry = *(*block)
            .entries
            .offset(i as isize);
        if !(*cur).is_function_call {
            if ascii_strcasecmp((*cur).name, (*entry).name) == 0 {
                if (*cur).lhs_has_index as ::core::ffi::c_int
                    == (*entry).lhs_has_index as ::core::ffi::c_int
                {
                    if !((*cur).lhs_has_index as ::core::ffi::c_int != 0
                        && (*cur).lhs_index != (*entry).lhs_index)
                    {
                        return r#true != 0;
                    }
                }
            }
        }
        i = i.wrapping_add(1);
    }
    return r#false != 0;
}
unsafe extern "C" fn lower_null_constant(
    mut ctx: *mut hlsl_ctx,
    mut instr: *mut hlsl_ir_node,
    mut context: *mut ::core::ffi::c_void,
) -> bool {
    let mut c: *mut hlsl_ir_node = ::core::ptr::null_mut::<hlsl_ir_node>();
    if (*instr).r#type.0 != hlsl_ir_node_type::HLSL_IR_CONSTANT.0 {
        return r#false != 0;
    }
    if (*(*instr).data_type).class.0 != hlsl_type_class::HLSL_CLASS_NULL.0 {
        return r#false != 0;
    }
    c = hlsl_new_uint_constant(ctx, 0 as ::core::ffi::c_uint, &raw mut (*instr).loc);
    if c.is_null() {
        return r#false != 0;
    }
    list_add_before(&raw mut (*instr).entry, &raw mut (*c).entry);
    hlsl_replace_node(instr, c);
    return r#true != 0;
}
unsafe extern "C" fn replace_state_block_constant(
    mut ctx: *mut hlsl_ctx,
    mut instr: *mut hlsl_ir_node,
    mut context: *mut ::core::ffi::c_void,
) -> bool {
    let mut replace_context: *mut replace_state_context = context
        as *mut replace_state_context;
    let mut state_constant: *mut hlsl_ir_stateblock_constant = ::core::ptr::null_mut::<
        hlsl_ir_stateblock_constant,
    >();
    let mut c: *mut hlsl_ir_node = ::core::ptr::null_mut::<hlsl_ir_node>();
    let mut value: ::core::ffi::c_uint = 0;
    if (*replace_context).values.is_null() {
        return r#false != 0;
    }
    if (*instr).r#type.0 != hlsl_ir_node_type::HLSL_IR_STATEBLOCK_CONSTANT.0 {
        return r#false != 0;
    }
    state_constant = hlsl_ir_stateblock_constant(instr);
    if !get_fx_4_state_enum_value(
        (*replace_context).values,
        (*state_constant).name,
        &raw mut value,
    ) {
        hlsl_error_(
            ctx,
            &raw mut (*(*replace_context).var).loc,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_INVALID_SYNTAX,
            b"replace_state_block_constant\0".as_ptr() as *const ::core::ffi::c_char,
            b"Unrecognized state constant %s.\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*state_constant).name) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        return r#false != 0;
    }
    c = hlsl_new_uint_constant(ctx, value, &raw mut (*(*replace_context).var).loc);
    if c.is_null() {
        return r#false != 0;
    }
    list_add_before(&raw mut (*state_constant).node.entry, &raw mut (*c).entry);
    hlsl_replace_node(&raw mut (*state_constant).node, c);
    return r#true != 0;
}
#[inline]
unsafe extern "C" fn is_object_fx_type(
    mut r#type: state_property_component_type,
) -> bool {
    match r#type {
        state_property_component_type::FX_DEPTHSTENCIL
        | state_property_component_type::FX_RASTERIZER
        | state_property_component_type::FX_DOMAINSHADER
        | state_property_component_type::FX_HULLSHADER
        | state_property_component_type::FX_COMPUTESHADER
        | state_property_component_type::FX_TEXTURE
        | state_property_component_type::FX_RENDERTARGETVIEW
        | state_property_component_type::FX_DEPTHSTENCILVIEW
        | state_property_component_type::FX_BLEND
        | state_property_component_type::FX_VERTEXSHADER
        | state_property_component_type::FX_PIXELSHADER
        | state_property_component_type::FX_GEOMETRYSHADER => return r#true != 0,
        _ => return r#false != 0,
    };
}
#[inline]
unsafe extern "C" fn hlsl_type_class_from_fx_type(
    mut r#type: state_property_component_type,
) -> hlsl_type_class {
    match r#type {
        state_property_component_type::FX_DEPTHSTENCIL => {
            return hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_STATE;
        }
        state_property_component_type::FX_RASTERIZER => {
            return hlsl_type_class::HLSL_CLASS_RASTERIZER_STATE;
        }
        state_property_component_type::FX_DOMAINSHADER => {
            return hlsl_type_class::HLSL_CLASS_DOMAIN_SHADER;
        }
        state_property_component_type::FX_HULLSHADER => {
            return hlsl_type_class::HLSL_CLASS_HULL_SHADER;
        }
        state_property_component_type::FX_COMPUTESHADER => {
            return hlsl_type_class::HLSL_CLASS_COMPUTE_SHADER;
        }
        state_property_component_type::FX_TEXTURE => {
            return hlsl_type_class::HLSL_CLASS_TEXTURE;
        }
        state_property_component_type::FX_RENDERTARGETVIEW => {
            return hlsl_type_class::HLSL_CLASS_RENDER_TARGET_VIEW;
        }
        state_property_component_type::FX_DEPTHSTENCILVIEW => {
            return hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_VIEW;
        }
        state_property_component_type::FX_BLEND => {
            return hlsl_type_class::HLSL_CLASS_BLEND_STATE;
        }
        state_property_component_type::FX_VERTEXSHADER => {
            return hlsl_type_class::HLSL_CLASS_VERTEX_SHADER;
        }
        state_property_component_type::FX_PIXELSHADER => {
            return hlsl_type_class::HLSL_CLASS_PIXEL_SHADER;
        }
        state_property_component_type::FX_GEOMETRYSHADER => {
            return hlsl_type_class::HLSL_CLASS_GEOMETRY_SHADER;
        }
        _ => {
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"hlsl_type_class_from_fx_type\0".as_ptr() as *const ::core::ffi::c_char,
                b"%s:%u: Unreachable code reached.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (b"/source/libs/vkd3d-shader/fx.c\0".as_ptr()
                            as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (2828 as ::core::ffi::c_int) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            unreachable!();
        }
    };
}
#[inline]
unsafe extern "C" fn hlsl_type_from_fx_type(
    mut r#type: state_property_component_type,
) -> hlsl_base_type {
    match r#type {
        state_property_component_type::FX_BOOL => return hlsl_base_type::HLSL_TYPE_BOOL,
        state_property_component_type::FX_FLOAT => return hlsl_base_type::HLSL_TYPE_FLOAT,
        state_property_component_type::FX_UINT
        | state_property_component_type::FX_UINT8 => {
            return hlsl_base_type::HLSL_TYPE_UINT;
        }
        _ => {
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"hlsl_type_from_fx_type\0".as_ptr() as *const ::core::ffi::c_char,
                b"%s:%u: Unreachable code reached.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (b"/source/libs/vkd3d-shader/fx.c\0".as_ptr()
                            as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (2844 as ::core::ffi::c_int) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            unreachable!();
        }
    };
}
#[inline]
unsafe extern "C" fn hlsl_type_state_compatible(
    mut lhs: *mut hlsl_type,
    mut rhs: hlsl_base_type,
) -> bool {
    if !hlsl_is_numeric_type(lhs) {
        return r#false != 0;
    }
    match (*lhs).e.numeric.r#type {
        hlsl_base_type::HLSL_TYPE_INT | hlsl_base_type::HLSL_TYPE_UINT => {
            return rhs.0 == hlsl_base_type::HLSL_TYPE_INT.0
                || rhs.0 == hlsl_base_type::HLSL_TYPE_UINT.0;
        }
        _ => return (*lhs).e.numeric.r#type.0 == rhs.0,
    };
}
static mut filter_values: [rhs_named_value; 19] = [
    rhs_named_value {
        name: b"MIN_MAG_MIP_POINT\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"MIN_MAG_POINT_MIP_LINEAR\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x1 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"MIN_POINT_MAG_LINEAR_MIP_POINT\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x4 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"MIN_POINT_MAG_MIP_LINEAR\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x5 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"MIN_LINEAR_MAG_MIP_POINT\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x10 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"MIN_LINEAR_MAG_POINT_MIP_LINEAR\0".as_ptr()
            as *const ::core::ffi::c_char,
        value: 0x11 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"MIN_MAG_LINEAR_MIP_POINT\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x14 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"MIN_MAG_MIP_LINEAR\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x15 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"ANISOTROPIC\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x55 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"COMPARISON_MIN_MAG_MIP_POINT\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x80 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"COMPARISON_MIN_MAG_POINT_MIP_LINEAR\0".as_ptr()
            as *const ::core::ffi::c_char,
        value: 0x81 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"COMPARISON_MIN_POINT_MAG_LINEAR_MIP_POINT\0".as_ptr()
            as *const ::core::ffi::c_char,
        value: 0x84 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"COMPARISON_MIN_POINT_MAG_MIP_LINEAR\0".as_ptr()
            as *const ::core::ffi::c_char,
        value: 0x85 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"COMPARISON_MIN_LINEAR_MAG_MIP_POINT\0".as_ptr()
            as *const ::core::ffi::c_char,
        value: 0x90 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"COMPARISON_MIN_LINEAR_MAG_POINT_MIP_LINEAR\0".as_ptr()
            as *const ::core::ffi::c_char,
        value: 0x91 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"COMPARISON_MIN_MAG_LINEAR_MIP_POINT\0".as_ptr()
            as *const ::core::ffi::c_char,
        value: 0x94 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"COMPARISON_MIN_MAG_MIP_LINEAR\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0x95 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"COMPARISON_ANISOTROPIC\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0xd5 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        value: 0,
    },
];
static mut address_values: [rhs_named_value; 6] = [
    rhs_named_value {
        name: b"WRAP\0".as_ptr() as *const ::core::ffi::c_char,
        value: 1 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"MIRROR\0".as_ptr() as *const ::core::ffi::c_char,
        value: 2 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"CLAMP\0".as_ptr() as *const ::core::ffi::c_char,
        value: 3 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"BORDER\0".as_ptr() as *const ::core::ffi::c_char,
        value: 4 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"MIRROR_ONCE\0".as_ptr() as *const ::core::ffi::c_char,
        value: 5 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        value: 0,
    },
];
static mut compare_func_values: [rhs_named_value; 9] = [
    rhs_named_value {
        name: b"NEVER\0".as_ptr() as *const ::core::ffi::c_char,
        value: 1 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"LESS\0".as_ptr() as *const ::core::ffi::c_char,
        value: 2 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"EQUAL\0".as_ptr() as *const ::core::ffi::c_char,
        value: 3 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"LESS_EQUAL\0".as_ptr() as *const ::core::ffi::c_char,
        value: 4 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"GREATER\0".as_ptr() as *const ::core::ffi::c_char,
        value: 5 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"NOT_EQUAL\0".as_ptr() as *const ::core::ffi::c_char,
        value: 6 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"GREATER_EQUAL\0".as_ptr() as *const ::core::ffi::c_char,
        value: 7 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"ALWAYS\0".as_ptr() as *const ::core::ffi::c_char,
        value: 8 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        value: 0,
    },
];
static mut depth_write_mask_values: [rhs_named_value; 3] = [
    rhs_named_value {
        name: b"ZERO\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"ALL\0".as_ptr() as *const ::core::ffi::c_char,
        value: 1 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        value: 0,
    },
];
static mut comparison_values: [rhs_named_value; 9] = [
    rhs_named_value {
        name: b"NEVER\0".as_ptr() as *const ::core::ffi::c_char,
        value: 1 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"LESS\0".as_ptr() as *const ::core::ffi::c_char,
        value: 2 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"EQUAL\0".as_ptr() as *const ::core::ffi::c_char,
        value: 3 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"LESS_EQUAL\0".as_ptr() as *const ::core::ffi::c_char,
        value: 4 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"GREATER\0".as_ptr() as *const ::core::ffi::c_char,
        value: 5 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"NOT_EQUAL\0".as_ptr() as *const ::core::ffi::c_char,
        value: 6 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"GREATER_EQUAL\0".as_ptr() as *const ::core::ffi::c_char,
        value: 7 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"ALWAYS\0".as_ptr() as *const ::core::ffi::c_char,
        value: 8 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        value: 0,
    },
];
static mut stencil_op_values: [rhs_named_value; 9] = [
    rhs_named_value {
        name: b"KEEP\0".as_ptr() as *const ::core::ffi::c_char,
        value: 1 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"ZERO\0".as_ptr() as *const ::core::ffi::c_char,
        value: 2 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"REPLACE\0".as_ptr() as *const ::core::ffi::c_char,
        value: 3 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"INCR_SAT\0".as_ptr() as *const ::core::ffi::c_char,
        value: 4 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"DECR_SAT\0".as_ptr() as *const ::core::ffi::c_char,
        value: 5 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"INVERT\0".as_ptr() as *const ::core::ffi::c_char,
        value: 6 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"INCR\0".as_ptr() as *const ::core::ffi::c_char,
        value: 7 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"DECR\0".as_ptr() as *const ::core::ffi::c_char,
        value: 8 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        value: 0,
    },
];
static mut fill_values: [rhs_named_value; 3] = [
    rhs_named_value {
        name: b"WIREFRAME\0".as_ptr() as *const ::core::ffi::c_char,
        value: 2 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"SOLID\0".as_ptr() as *const ::core::ffi::c_char,
        value: 3 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        value: 0,
    },
];
static mut cull_values: [rhs_named_value; 4] = [
    rhs_named_value {
        name: b"NONE\0".as_ptr() as *const ::core::ffi::c_char,
        value: 1 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"FRONT\0".as_ptr() as *const ::core::ffi::c_char,
        value: 2 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"BACK\0".as_ptr() as *const ::core::ffi::c_char,
        value: 3 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        value: 0,
    },
];
static mut blend_values: [rhs_named_value; 18] = [
    rhs_named_value {
        name: b"ZERO\0".as_ptr() as *const ::core::ffi::c_char,
        value: 1 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"ONE\0".as_ptr() as *const ::core::ffi::c_char,
        value: 2 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"SRC_COLOR\0".as_ptr() as *const ::core::ffi::c_char,
        value: 3 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"INV_SRC_COLOR\0".as_ptr() as *const ::core::ffi::c_char,
        value: 4 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"SRC_ALPHA\0".as_ptr() as *const ::core::ffi::c_char,
        value: 5 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"INV_SRC_ALPHA\0".as_ptr() as *const ::core::ffi::c_char,
        value: 6 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"DEST_ALPHA\0".as_ptr() as *const ::core::ffi::c_char,
        value: 7 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"INV_DEST_ALPHA\0".as_ptr() as *const ::core::ffi::c_char,
        value: 8 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"DEST_COLOR\0".as_ptr() as *const ::core::ffi::c_char,
        value: 9 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"INV_DEST_COLOR\0".as_ptr() as *const ::core::ffi::c_char,
        value: 10 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"SRC_ALPHA_SAT\0".as_ptr() as *const ::core::ffi::c_char,
        value: 11 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"BLEND_FACTOR\0".as_ptr() as *const ::core::ffi::c_char,
        value: 14 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"INV_BLEND_FACTOR\0".as_ptr() as *const ::core::ffi::c_char,
        value: 15 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"SRC1_COLOR\0".as_ptr() as *const ::core::ffi::c_char,
        value: 16 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"INV_SRC1_COLOR\0".as_ptr() as *const ::core::ffi::c_char,
        value: 17 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"SRC1_ALPHA\0".as_ptr() as *const ::core::ffi::c_char,
        value: 18 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"INV_SRC1_ALPHA\0".as_ptr() as *const ::core::ffi::c_char,
        value: 19 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        value: 0,
    },
];
static mut blendop_values: [rhs_named_value; 6] = [
    rhs_named_value {
        name: b"ADD\0".as_ptr() as *const ::core::ffi::c_char,
        value: 1 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"SUBTRACT\0".as_ptr() as *const ::core::ffi::c_char,
        value: 2 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"REV_SUBTRACT\0".as_ptr() as *const ::core::ffi::c_char,
        value: 3 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"MIN\0".as_ptr() as *const ::core::ffi::c_char,
        value: 4 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"MAX\0".as_ptr() as *const ::core::ffi::c_char,
        value: 5 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        value: 0,
    },
];
static mut bool_values: [rhs_named_value; 3] = [
    rhs_named_value {
        name: b"FALSE\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: b"TRUE\0".as_ptr() as *const ::core::ffi::c_char,
        value: 1 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        value: 0,
    },
];
static mut null_values: [rhs_named_value; 2] = [
    rhs_named_value {
        name: b"NULL\0".as_ptr() as *const ::core::ffi::c_char,
        value: 0 as ::core::ffi::c_uint,
    },
    rhs_named_value {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        value: 0,
    },
];
static mut fx_4_states: [fx_state; 58] = [
    fx_state {
        name: b"RasterizerState\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_RASTERIZER,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 0 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"DepthStencilState\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_DEPTHSTENCIL,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 1 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"BlendState\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_BLEND,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 2 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"RenderTargetView\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_RENDERTARGETVIEW,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 8 as uint32_t,
        id: 3 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"DepthStencilView\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_DEPTHSTENCILVIEW,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 4 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"VertexShader\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_VERTEXSHADER,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 6 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"PixelShader\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_PIXELSHADER,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 7 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"GeometryShader\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_GEOMETRYSHADER,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 8 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"DS_StencilRef\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 9 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"AB_BlendFactor\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_VECTOR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 4 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 10 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"AB_SampleMask\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 11 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"FillMode\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_RASTERIZER_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 12 as uint32_t,
        values: &raw const fill_values as *const rhs_named_value,
    },
    fx_state {
        name: b"CullMode\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_RASTERIZER_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 13 as uint32_t,
        values: &raw const cull_values as *const rhs_named_value,
    },
    fx_state {
        name: b"FrontCounterClockwise\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_RASTERIZER_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_BOOL,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 14 as uint32_t,
        values: &raw const bool_values as *const rhs_named_value,
    },
    fx_state {
        name: b"DepthBias\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_RASTERIZER_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 15 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"DepthBiasClamp\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_RASTERIZER_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 16 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"SlopeScaledDepthBias\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_RASTERIZER_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 17 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"DepthClipEnable\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_RASTERIZER_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_BOOL,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 18 as uint32_t,
        values: &raw const bool_values as *const rhs_named_value,
    },
    fx_state {
        name: b"ScissorEnable\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_RASTERIZER_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_BOOL,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 19 as uint32_t,
        values: &raw const bool_values as *const rhs_named_value,
    },
    fx_state {
        name: b"MultisampleEnable\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_RASTERIZER_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_BOOL,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 20 as uint32_t,
        values: &raw const bool_values as *const rhs_named_value,
    },
    fx_state {
        name: b"AntializedLineEnable\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_RASTERIZER_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_BOOL,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 21 as uint32_t,
        values: &raw const bool_values as *const rhs_named_value,
    },
    fx_state {
        name: b"DepthEnable\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_BOOL,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 22 as uint32_t,
        values: &raw const bool_values as *const rhs_named_value,
    },
    fx_state {
        name: b"DepthWriteMask\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 23 as uint32_t,
        values: &raw const depth_write_mask_values as *const rhs_named_value,
    },
    fx_state {
        name: b"DepthFunc\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 24 as uint32_t,
        values: &raw const comparison_values as *const rhs_named_value,
    },
    fx_state {
        name: b"StencilEnable\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_BOOL,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 25 as uint32_t,
        values: &raw const bool_values as *const rhs_named_value,
    },
    fx_state {
        name: b"StencilReadMask\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT8,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 26 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"StencilWriteMask\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT8,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 27 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"FrontFaceStencilFail\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 28 as uint32_t,
        values: &raw const stencil_op_values as *const rhs_named_value,
    },
    fx_state {
        name: b"FrontFaceStencilDepthFail\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 29 as uint32_t,
        values: &raw const stencil_op_values as *const rhs_named_value,
    },
    fx_state {
        name: b"FrontFaceStencilPass\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 30 as uint32_t,
        values: &raw const stencil_op_values as *const rhs_named_value,
    },
    fx_state {
        name: b"FrontFaceStencilFunc\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 31 as uint32_t,
        values: &raw const comparison_values as *const rhs_named_value,
    },
    fx_state {
        name: b"BackFaceStencilFail\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 32 as uint32_t,
        values: &raw const stencil_op_values as *const rhs_named_value,
    },
    fx_state {
        name: b"BackFaceStencilDepthFail\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 33 as uint32_t,
        values: &raw const stencil_op_values as *const rhs_named_value,
    },
    fx_state {
        name: b"BackFaceStencilPass\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 34 as uint32_t,
        values: &raw const stencil_op_values as *const rhs_named_value,
    },
    fx_state {
        name: b"BackFaceStencilFunc\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 35 as uint32_t,
        values: &raw const comparison_values as *const rhs_named_value,
    },
    fx_state {
        name: b"AlphaToCoverageEnable\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_BLEND_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_BOOL,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 36 as uint32_t,
        values: &raw const bool_values as *const rhs_named_value,
    },
    fx_state {
        name: b"BlendEnable\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_BLEND_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_BOOL,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 8 as uint32_t,
        id: 37 as uint32_t,
        values: &raw const bool_values as *const rhs_named_value,
    },
    fx_state {
        name: b"SrcBlend\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_BLEND_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 38 as uint32_t,
        values: &raw const blend_values as *const rhs_named_value,
    },
    fx_state {
        name: b"DestBlend\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_BLEND_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 39 as uint32_t,
        values: &raw const blend_values as *const rhs_named_value,
    },
    fx_state {
        name: b"BlendOp\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_BLEND_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 40 as uint32_t,
        values: &raw const blendop_values as *const rhs_named_value,
    },
    fx_state {
        name: b"SrcBlendAlpha\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_BLEND_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 41 as uint32_t,
        values: &raw const blend_values as *const rhs_named_value,
    },
    fx_state {
        name: b"DestBlendAlpha\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_BLEND_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 42 as uint32_t,
        values: &raw const blend_values as *const rhs_named_value,
    },
    fx_state {
        name: b"BlendOpAlpha\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_BLEND_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 43 as uint32_t,
        values: &raw const blendop_values as *const rhs_named_value,
    },
    fx_state {
        name: b"RenderTargetWriteMask\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_BLEND_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT8,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 8 as uint32_t,
        id: 44 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"Filter\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_SAMPLER,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 45 as uint32_t,
        values: &raw const filter_values as *const rhs_named_value,
    },
    fx_state {
        name: b"AddressU\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_SAMPLER,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 46 as uint32_t,
        values: &raw const address_values as *const rhs_named_value,
    },
    fx_state {
        name: b"AddressV\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_SAMPLER,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 47 as uint32_t,
        values: &raw const address_values as *const rhs_named_value,
    },
    fx_state {
        name: b"AddressW\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_SAMPLER,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 48 as uint32_t,
        values: &raw const address_values as *const rhs_named_value,
    },
    fx_state {
        name: b"MipLODBias\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_SAMPLER,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 49 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"MaxAnisotropy\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_SAMPLER,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 50 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"ComparisonFunc\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_SAMPLER,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 51 as uint32_t,
        values: &raw const compare_func_values as *const rhs_named_value,
    },
    fx_state {
        name: b"BorderColor\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_SAMPLER,
        class: hlsl_type_class::HLSL_CLASS_VECTOR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 4 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 52 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"MinLOD\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_SAMPLER,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 53 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"MaxLOD\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_SAMPLER,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_FLOAT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 54 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"Texture\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_SAMPLER,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_TEXTURE,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 55 as uint32_t,
        values: &raw const null_values as *const rhs_named_value,
    },
    fx_state {
        name: b"HullShader\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_HULLSHADER,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 56 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"DomainShader\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_DOMAINSHADER,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 57 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
    fx_state {
        name: b"ComputeShader\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_PASS,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_COMPUTESHADER,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 58 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
];
static mut fx_5_blend_states: [fx_state; 9] = [
    fx_state {
        name: b"AlphaToCoverageEnable\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_BLEND_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_BOOL,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 1 as uint32_t,
        id: 36 as uint32_t,
        values: &raw const bool_values as *const rhs_named_value,
    },
    fx_state {
        name: b"BlendEnable\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_BLEND_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_BOOL,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 8 as uint32_t,
        id: 37 as uint32_t,
        values: &raw const bool_values as *const rhs_named_value,
    },
    fx_state {
        name: b"SrcBlend\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_BLEND_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 8 as uint32_t,
        id: 38 as uint32_t,
        values: &raw const blend_values as *const rhs_named_value,
    },
    fx_state {
        name: b"DestBlend\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_BLEND_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 8 as uint32_t,
        id: 39 as uint32_t,
        values: &raw const blend_values as *const rhs_named_value,
    },
    fx_state {
        name: b"BlendOp\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_BLEND_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 8 as uint32_t,
        id: 40 as uint32_t,
        values: &raw const blendop_values as *const rhs_named_value,
    },
    fx_state {
        name: b"SrcBlendAlpha\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_BLEND_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 8 as uint32_t,
        id: 41 as uint32_t,
        values: &raw const blend_values as *const rhs_named_value,
    },
    fx_state {
        name: b"DestBlendAlpha\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_BLEND_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 8 as uint32_t,
        id: 42 as uint32_t,
        values: &raw const blend_values as *const rhs_named_value,
    },
    fx_state {
        name: b"BlendOpAlpha\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_BLEND_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 8 as uint32_t,
        id: 43 as uint32_t,
        values: &raw const blendop_values as *const rhs_named_value,
    },
    fx_state {
        name: b"RenderTargetWriteMask\0".as_ptr() as *const ::core::ffi::c_char,
        container: hlsl_type_class::HLSL_CLASS_BLEND_STATE,
        class: hlsl_type_class::HLSL_CLASS_SCALAR,
        r#type: state_property_component_type::FX_UINT8,
        dimx: 1 as ::core::ffi::c_uint,
        array_size: 8 as uint32_t,
        id: 44 as uint32_t,
        values: ::core::ptr::null::<rhs_named_value>(),
    },
];
unsafe extern "C" fn fx_get_state_table(
    mut type_class: hlsl_type_class,
    mut major: ::core::ffi::c_uint,
    mut minor: ::core::ffi::c_uint,
) -> fx_state_table {
    let mut table: fx_state_table = fx_state_table {
        ptr: ::core::ptr::null::<fx_state>(),
        count: 0,
    };
    if major == 2 as ::core::ffi::c_uint {
        if type_class.0 == hlsl_type_class::HLSL_CLASS_PASS.0 {
            table.ptr = &raw const fx_2_pass_states as *const fx_state;
            table.count = ::core::mem::size_of::<[fx_state; 177]>()
                .wrapping_div(::core::mem::size_of::<fx_state>()) as ::core::ffi::c_uint;
        } else {
            table.ptr = &raw const fx_2_sampler_states as *const fx_state;
            table.count = ::core::mem::size_of::<[fx_state; 13]>()
                .wrapping_div(::core::mem::size_of::<fx_state>()) as ::core::ffi::c_uint;
        }
    } else if type_class.0 == hlsl_type_class::HLSL_CLASS_BLEND_STATE.0
        && (major == 5 as ::core::ffi::c_uint
            || major == 4 as ::core::ffi::c_uint && minor == 1 as ::core::ffi::c_uint)
    {
        table.ptr = &raw const fx_5_blend_states as *const fx_state;
        table.count = ::core::mem::size_of::<[fx_state; 9]>()
            .wrapping_div(::core::mem::size_of::<fx_state>()) as ::core::ffi::c_uint;
    } else {
        table.ptr = &raw const fx_4_states as *const fx_state;
        table.count = ::core::mem::size_of::<[fx_state; 58]>()
            .wrapping_div(::core::mem::size_of::<fx_state>()) as ::core::ffi::c_uint;
    }
    return table;
}
unsafe extern "C" fn resolve_fx_2_state_block_values(
    mut var: *mut hlsl_ir_var,
    mut entry: *mut hlsl_state_block_entry,
    mut fx: *mut fx_write_context,
) {
    let mut r#type: *const hlsl_type = hlsl_get_multiarray_element_type(
        (*var).data_type,
    );
    let mut replace_context: replace_state_context = replace_state_context {
        values: ::core::ptr::null::<rhs_named_value>(),
        var: ::core::ptr::null_mut::<hlsl_ir_var>(),
    };
    let mut state: *const fx_state = ::core::ptr::null::<fx_state>();
    let mut state_type: *mut hlsl_type = ::core::ptr::null_mut::<hlsl_type>();
    let mut ctx: *mut hlsl_ctx = (*fx).ctx;
    let mut base_type: hlsl_base_type = hlsl_base_type::HLSL_TYPE_FLOAT;
    let mut table: fx_state_table = fx_state_table {
        ptr: ::core::ptr::null::<fx_state>(),
        count: 0,
    };
    let mut node: *mut hlsl_ir_node = ::core::ptr::null_mut::<hlsl_ir_node>();
    let mut i: ::core::ffi::c_uint = 0;
    table = fx_get_state_table(
        (*r#type).class,
        (*(*ctx).profile).major_version,
        (*(*ctx).profile).minor_version,
    );
    i = 0 as ::core::ffi::c_uint;
    while i < table.count {
        if (*r#type).class.0 == (*table.ptr.offset(i as isize)).container.0
            && ascii_strcasecmp((*entry).name, (*table.ptr.offset(i as isize)).name) == 0
        {
            state = table.ptr.offset(i as isize);
            break;
        } else {
            i = i.wrapping_add(1);
        }
    }
    if state.is_null() {
        hlsl_error_(
            ctx,
            &raw mut (*var).loc,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_INVALID_SYNTAX,
            b"resolve_fx_2_state_block_values\0".as_ptr() as *const ::core::ffi::c_char,
            b"Unrecognized state name %s.\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*entry).name) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        return;
    }
    if (*crate::required(state)).class.0 == hlsl_type_class::HLSL_CLASS_SCALAR.0
        && !((*entry).args_count == 1 as ::core::ffi::c_uint
            || (*entry).args_count == 4 as ::core::ffi::c_uint)
    {
        hlsl_error_(
            ctx,
            &raw mut (*var).loc,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_INVALID_SYNTAX,
            b"resolve_fx_2_state_block_values\0".as_ptr() as *const ::core::ffi::c_char,
            b"Unrecognized initializer for the state %s.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*entry).name) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        return;
    }
    if (*entry).lhs_has_index as ::core::ffi::c_int != 0
        && (*crate::required(state)).array_size == 1 as uint32_t
    {
        hlsl_error_(
            ctx,
            &raw mut (*var).loc,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_INVALID_SYNTAX,
            b"resolve_fx_2_state_block_values\0".as_ptr() as *const ::core::ffi::c_char,
            b"Can't use array-style access for non-array state %s.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*entry).name) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        return;
    }
    if !(*entry).lhs_has_index && (*crate::required(state)).array_size > 1 as uint32_t {
        hlsl_error_(
            ctx,
            &raw mut (*var).loc,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_INVALID_SYNTAX,
            b"resolve_fx_2_state_block_values\0".as_ptr() as *const ::core::ffi::c_char,
            b"Expected array index for array state %s.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*entry).name) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        return;
    }
    if (*entry).lhs_has_index as ::core::ffi::c_int != 0
        && (*crate::required(state)).array_size <= (*entry).lhs_index as uint32_t
    {
        hlsl_error_(
            ctx,
            &raw mut (*var).loc,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_INVALID_SYNTAX,
            b"resolve_fx_2_state_block_values\0".as_ptr() as *const ::core::ffi::c_char,
            b"Invalid element index %u for the state %s[%u].\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*entry).lhs_index) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*crate::required(state)).name) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*crate::required(state)).array_size) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return;
    }
    (*entry).name_id = (*crate::required(state)).id as ::core::ffi::c_uint;
    replace_context.values = (*crate::required(state)).values;
    replace_context.var = var;
    hlsl_transform_ir(
        ctx,
        Some(
            lower_null_constant
                as unsafe extern "C" fn(
                    *mut hlsl_ctx,
                    *mut hlsl_ir_node,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        (*entry).instrs,
        NULL,
    );
    hlsl_transform_ir(
        ctx,
        Some(
            replace_state_block_constant
                as unsafe extern "C" fn(
                    *mut hlsl_ctx,
                    *mut hlsl_ir_node,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        (*entry).instrs,
        &raw mut replace_context as *mut ::core::ffi::c_void,
    );
    hlsl_run_const_passes(ctx, (*entry).instrs);
    if is_object_fx_type((*crate::required(state)).r#type) {
        node = (*(*entry).args).node;
        match (*node).r#type {
            hlsl_ir_node_type::HLSL_IR_LOAD => {
                let mut load: *mut hlsl_ir_load = hlsl_ir_load(node);
                if (*load).src.path_len != 0 {
                    hlsl_fixme_(
                        ctx,
                        &raw mut (*ctx).location,
                        b"resolve_fx_2_state_block_values\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Arrays are not supported for RHS.\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
                if (*(*(*load).src.var).data_type).class.0
                    != hlsl_type_class_from_fx_type((*crate::required(state)).r#type).0
                {
                    hlsl_error_(
                        ctx,
                        &raw mut (*ctx).location,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_INVALID_SYNTAX,
                        b"resolve_fx_2_state_block_values\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Type mismatch for the %s state value\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                pointer: ((*entry).name) as *const ::core::ffi::c_void,
                            },
                        ]
                            .as_ptr(),
                    );
                }
            }
            hlsl_ir_node_type::HLSL_IR_CONSTANT => {
                let mut c: *mut hlsl_ir_constant = hlsl_ir_constant(node);
                let mut data_type: *mut hlsl_type = (*c).node.data_type;
                if (*data_type).class.0 == hlsl_type_class::HLSL_CLASS_SCALAR.0
                    && ((*data_type).e.numeric.r#type.0
                        == hlsl_base_type::HLSL_TYPE_INT.0
                        || (*data_type).e.numeric.r#type.0
                            == hlsl_base_type::HLSL_TYPE_UINT.0)
                {
                    if (*c).value.u[0usize].u != 0 as uint32_t {
                        hlsl_error_(
                            ctx,
                            &raw mut (*ctx).location,
                            vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_INVALID_SYNTAX,
                            b"resolve_fx_2_state_block_values\0".as_ptr()
                                as *const ::core::ffi::c_char,
                            b"Only 0 integer constants are allowed for object-typed fields.\0"
                                .as_ptr() as *const ::core::ffi::c_char,
                            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                        );
                    }
                } else {
                    hlsl_error_(
                        ctx,
                        &raw mut (*ctx).location,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_INVALID_SYNTAX,
                        b"resolve_fx_2_state_block_values\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Unexpected constant used for object-typed field.\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
            }
            hlsl_ir_node_type::HLSL_IR_COMPILE | hlsl_ir_node_type::HLSL_IR_INDEX => {}
            _ => {
                hlsl_fixme_(
                    ctx,
                    &raw mut (*ctx).location,
                    b"resolve_fx_2_state_block_values\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Unhandled node type for object-typed field.\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
            }
        }
        return;
    }
    base_type = hlsl_type_from_fx_type((*crate::required(state)).r#type);
    match (*crate::required(state)).class {
        hlsl_type_class::HLSL_CLASS_VECTOR => {
            state_type = hlsl_get_vector_type(ctx, base_type, (*crate::required(state)).dimx);
        }
        hlsl_type_class::HLSL_CLASS_SCALAR => {
            state_type = hlsl_get_scalar_type(ctx, base_type);
        }
        hlsl_type_class::HLSL_CLASS_TEXTURE => {
            hlsl_fixme_(
                ctx,
                &raw mut (*ctx).location,
                b"resolve_fx_2_state_block_values\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Object type fields are not supported.\0".as_ptr()
                    as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        _ => {}
    }
    if !state_type.is_null() {
        node = (*(*entry).args).node;
        if !hlsl_type_state_compatible((*node).data_type, base_type) {
            let mut cast: *mut hlsl_ir_node = ::core::ptr::null_mut::<hlsl_ir_node>();
            cast = hlsl_new_cast(ctx, node, state_type, &raw mut (*var).loc);
            if cast.is_null() {
                return;
            }
            list_add_after(&raw mut (*node).entry, &raw mut (*cast).entry);
            node = cast;
        }
        if node != (*(*entry).args).node {
            hlsl_src_remove((*entry).args);
            hlsl_src_from_node((*entry).args, node);
        }
        hlsl_run_const_passes(ctx, (*entry).instrs);
    }
}
unsafe extern "C" fn resolve_fx_4_state_block_values(
    mut var: *mut hlsl_ir_var,
    mut entry: *mut hlsl_state_block_entry,
    mut fx: *mut fx_write_context,
) {
    let mut r#type: *const hlsl_type = hlsl_get_multiarray_element_type(
        (*var).data_type,
    );
    let mut replace_context: replace_state_context = replace_state_context {
        values: ::core::ptr::null::<rhs_named_value>(),
        var: ::core::ptr::null_mut::<hlsl_ir_var>(),
    };
    let mut state: *const fx_state = ::core::ptr::null::<fx_state>();
    let mut state_type: *mut hlsl_type = ::core::ptr::null_mut::<hlsl_type>();
    let mut ctx: *mut hlsl_ctx = (*fx).ctx;
    let mut base_type: hlsl_base_type = hlsl_base_type::HLSL_TYPE_FLOAT;
    let mut table: fx_state_table = fx_state_table {
        ptr: ::core::ptr::null::<fx_state>(),
        count: 0,
    };
    let mut node: *mut hlsl_ir_node = ::core::ptr::null_mut::<hlsl_ir_node>();
    let mut i: ::core::ffi::c_uint = 0;
    table = fx_get_state_table(
        (*r#type).class,
        (*(*ctx).profile).major_version,
        (*(*ctx).profile).minor_version,
    );
    i = 0 as ::core::ffi::c_uint;
    while i < table.count {
        if (*r#type).class.0 == (*table.ptr.offset(i as isize)).container.0
            && ascii_strcasecmp((*entry).name, (*table.ptr.offset(i as isize)).name) == 0
        {
            state = table.ptr.offset(i as isize);
            break;
        } else {
            i = i.wrapping_add(1);
        }
    }
    if state.is_null() {
        hlsl_error_(
            ctx,
            &raw mut (*var).loc,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_INVALID_SYNTAX,
            b"resolve_fx_4_state_block_values\0".as_ptr() as *const ::core::ffi::c_char,
            b"Unrecognized state name %s.\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*entry).name) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        return;
    }
    if (*entry).args_count != 1 as ::core::ffi::c_uint {
        hlsl_error_(
            ctx,
            &raw mut (*var).loc,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_INVALID_SYNTAX,
            b"resolve_fx_4_state_block_values\0".as_ptr() as *const ::core::ffi::c_char,
            b"Unrecognized initializer for the state %s.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*entry).name) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        return;
    }
    if (*entry).lhs_has_index as ::core::ffi::c_int != 0
        && (*crate::required(state)).array_size == 1 as uint32_t
    {
        hlsl_error_(
            ctx,
            &raw mut (*var).loc,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_INVALID_SYNTAX,
            b"resolve_fx_4_state_block_values\0".as_ptr() as *const ::core::ffi::c_char,
            b"Can't use array-style access for non-array state %s.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*entry).name) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        return;
    }
    if !(*entry).lhs_has_index && (*crate::required(state)).array_size > 1 as uint32_t {
        hlsl_error_(
            ctx,
            &raw mut (*var).loc,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_INVALID_SYNTAX,
            b"resolve_fx_4_state_block_values\0".as_ptr() as *const ::core::ffi::c_char,
            b"Expected array index for array state %s.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*entry).name) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        return;
    }
    if (*entry).lhs_has_index as ::core::ffi::c_int != 0
        && (*crate::required(state)).array_size <= (*entry).lhs_index as uint32_t
    {
        hlsl_error_(
            ctx,
            &raw mut (*var).loc,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_INVALID_SYNTAX,
            b"resolve_fx_4_state_block_values\0".as_ptr() as *const ::core::ffi::c_char,
            b"Invalid element index %u for the state %s[%u].\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*entry).lhs_index) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*crate::required(state)).name) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*crate::required(state)).array_size) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return;
    }
    (*entry).name_id = (*crate::required(state)).id as ::core::ffi::c_uint;
    replace_context.values = (*crate::required(state)).values;
    replace_context.var = var;
    hlsl_transform_ir(
        ctx,
        Some(
            lower_null_constant
                as unsafe extern "C" fn(
                    *mut hlsl_ctx,
                    *mut hlsl_ir_node,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        (*entry).instrs,
        NULL,
    );
    hlsl_transform_ir(
        ctx,
        Some(
            replace_state_block_constant
                as unsafe extern "C" fn(
                    *mut hlsl_ctx,
                    *mut hlsl_ir_node,
                    *mut ::core::ffi::c_void,
                ) -> bool,
        ),
        (*entry).instrs,
        &raw mut replace_context as *mut ::core::ffi::c_void,
    );
    hlsl_run_const_passes(ctx, (*entry).instrs);
    if is_object_fx_type((*crate::required(state)).r#type) {
        node = (*(*entry).args).node;
        match (*node).r#type {
            hlsl_ir_node_type::HLSL_IR_LOAD => {
                let mut load: *mut hlsl_ir_load = hlsl_ir_load(node);
                if (*load).src.path_len != 0 {
                    hlsl_fixme_(
                        ctx,
                        &raw mut (*ctx).location,
                        b"resolve_fx_4_state_block_values\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Arrays are not supported for RHS.\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
                if (*(*(*load).src.var).data_type).class.0
                    != hlsl_type_class_from_fx_type((*crate::required(state)).r#type).0
                {
                    hlsl_error_(
                        ctx,
                        &raw mut (*ctx).location,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_INVALID_SYNTAX,
                        b"resolve_fx_4_state_block_values\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Type mismatch for the %s state value\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                pointer: ((*entry).name) as *const ::core::ffi::c_void,
                            },
                        ]
                            .as_ptr(),
                    );
                }
            }
            hlsl_ir_node_type::HLSL_IR_CONSTANT => {
                let mut c: *mut hlsl_ir_constant = hlsl_ir_constant(node);
                let mut data_type: *mut hlsl_type = (*c).node.data_type;
                if (*data_type).class.0 == hlsl_type_class::HLSL_CLASS_SCALAR.0
                    && ((*data_type).e.numeric.r#type.0
                        == hlsl_base_type::HLSL_TYPE_INT.0
                        || (*data_type).e.numeric.r#type.0
                            == hlsl_base_type::HLSL_TYPE_UINT.0)
                {
                    if (*c).value.u[0usize].u != 0 as uint32_t {
                        hlsl_error_(
                            ctx,
                            &raw mut (*ctx).location,
                            vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_INVALID_SYNTAX,
                            b"resolve_fx_4_state_block_values\0".as_ptr()
                                as *const ::core::ffi::c_char,
                            b"Only 0 integer constants are allowed for object-typed fields.\0"
                                .as_ptr() as *const ::core::ffi::c_char,
                            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                        );
                    }
                } else {
                    hlsl_error_(
                        ctx,
                        &raw mut (*ctx).location,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_INVALID_SYNTAX,
                        b"resolve_fx_4_state_block_values\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Unexpected constant used for object-typed field.\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
            }
            hlsl_ir_node_type::HLSL_IR_COMPILE | hlsl_ir_node_type::HLSL_IR_INDEX => {}
            _ => {
                hlsl_fixme_(
                    ctx,
                    &raw mut (*ctx).location,
                    b"resolve_fx_4_state_block_values\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Unhandled node type for object-typed field.\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
            }
        }
        return;
    }
    base_type = hlsl_type_from_fx_type((*crate::required(state)).r#type);
    match (*crate::required(state)).class {
        hlsl_type_class::HLSL_CLASS_VECTOR => {
            state_type = hlsl_get_vector_type(ctx, base_type, (*crate::required(state)).dimx);
        }
        hlsl_type_class::HLSL_CLASS_SCALAR => {
            state_type = hlsl_get_scalar_type(ctx, base_type);
        }
        hlsl_type_class::HLSL_CLASS_TEXTURE => {
            hlsl_fixme_(
                ctx,
                &raw mut (*ctx).location,
                b"resolve_fx_4_state_block_values\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Object type fields are not supported.\0".as_ptr()
                    as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        _ => {}
    }
    if !state_type.is_null() {
        node = (*(*entry).args).node;
        if (*crate::required(state)).r#type.0 == state_property_component_type::FX_UINT8.0
            || !hlsl_type_state_compatible((*node).data_type, base_type)
        {
            let mut cast: *mut hlsl_ir_node = ::core::ptr::null_mut::<hlsl_ir_node>();
            cast = hlsl_new_cast(ctx, node, state_type, &raw mut (*var).loc);
            if cast.is_null() {
                return;
            }
            list_add_after(&raw mut (*node).entry, &raw mut (*cast).entry);
            node = cast;
        }
        if (*crate::required(state)).r#type.0 == state_property_component_type::FX_UINT8.0 {
            let mut mask: *mut hlsl_ir_node = ::core::ptr::null_mut::<hlsl_ir_node>();
            mask = hlsl_new_uint_constant(
                ctx,
                0xff as ::core::ffi::c_uint,
                &raw mut (*var).loc,
            );
            if mask.is_null() {
                return;
            }
            list_add_after(&raw mut (*node).entry, &raw mut (*mask).entry);
            node = hlsl_new_binary_expr(
                ctx,
                hlsl_ir_expr_op::HLSL_OP2_BIT_AND,
                node,
                mask,
            );
            if node.is_null() {
                return;
            }
            list_add_after(&raw mut (*mask).entry, &raw mut (*node).entry);
        }
        if node != (*(*entry).args).node {
            hlsl_src_remove((*entry).args);
            hlsl_src_from_node((*entry).args, node);
        }
        hlsl_run_const_passes(ctx, (*entry).instrs);
    }
}
unsafe extern "C" fn decompose_fx_4_state_add_entries(
    mut block: *mut hlsl_state_block,
    mut entry_index: ::core::ffi::c_uint,
    mut count: ::core::ffi::c_uint,
) -> bool {
    if !vkd3d_array_reserve(
        &raw mut (*block).entries as *mut *mut ::core::ffi::c_void,
        &raw mut (*block).capacity,
        (*block).count.wrapping_add(count as size_t),
        ::core::mem::size_of::<*mut hlsl_state_block_entry>(),
    ) {
        return r#false != 0;
    }
    if entry_index as size_t != (*block).count.wrapping_sub(1 as size_t) {
        memmove(
            (*block)
                .entries
                .offset(
                    entry_index
                        .wrapping_add(count)
                        .wrapping_add(1 as ::core::ffi::c_uint) as isize,
                ) as *mut ::core::ffi::c_void,
            (*block)
                .entries
                .offset(entry_index.wrapping_add(1 as ::core::ffi::c_uint) as isize)
                as *const ::core::ffi::c_void,
            (*block)
                .count
                .wrapping_sub(entry_index as size_t)
                .wrapping_sub(1 as size_t)
                .wrapping_mul(::core::mem::size_of::<*mut hlsl_state_block_entry>()),
        );
    }
    (*block).count = (*block).count.wrapping_add(count as size_t);
    return r#true != 0;
}
unsafe extern "C" fn decompose_fx_4_state_function_call(
    mut var: *mut hlsl_ir_var,
    mut block: *mut hlsl_state_block,
    mut entry_index: ::core::ffi::c_uint,
    mut fx: *mut fx_write_context,
) -> ::core::ffi::c_uint {
    let mut entry: *mut hlsl_state_block_entry = *(*block)
        .entries
        .offset(entry_index as isize);
    let mut info: *const state_block_function_info = ::core::ptr::null::<
        state_block_function_info,
    >();
    let mut components: [function_component; 9] = [function_component {
        name: ::core::ptr::null::<::core::ffi::c_char>(),
        lhs_has_index: false,
        lhs_index: 0,
    }; 9];
    let mut ctx: *mut hlsl_ctx = (*fx).ctx;
    let mut i: ::core::ffi::c_uint = 0;
    let mut count: ::core::ffi::c_uint = 0;
    if !(*entry).is_function_call {
        return 1 as ::core::ffi::c_uint;
    }
    info = get_state_block_function_info((*entry).name);
    if info.is_null() {
        return 1 as ::core::ffi::c_uint;
    }
    if (*crate::required(info)).min_profile > (*(*ctx).profile).major_version {
        hlsl_error_(
            ctx,
            &raw mut (*var).loc,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_INVALID_STATE_BLOCK_ENTRY,
            b"decompose_fx_4_state_function_call\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"State %s is not supported for this profile.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*entry).name) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        return 1 as ::core::ffi::c_uint;
    }
    if (*crate::required(info)).min_args == (*crate::required(info)).max_args
        && (*crate::required(info)).min_args == 1 as ::core::ffi::c_uint
    {
        vkd3d_free((*entry).name as *mut ::core::ffi::c_void);
        (*entry).name = hlsl_strdup(ctx, (*crate::required(info)).components[0usize].name);
        return 1 as ::core::ffi::c_uint;
    }
    if !decompose_fx_4_state_add_entries(
        block,
        entry_index,
        (*entry).args_count.wrapping_sub(1 as ::core::ffi::c_uint),
    ) {
        return 1 as ::core::ffi::c_uint;
    }
    get_state_block_function_components(
        info,
        &raw mut components as *mut function_component,
        (*entry).args_count,
    );
    i = 0 as ::core::ffi::c_uint;
    count = (*entry).args_count;
    while i < count {
        let mut comp: *const function_component = (&raw mut components
            as *mut function_component)
            .offset(i as isize);
        let mut arg_index: ::core::ffi::c_uint = i
            .wrapping_add(1 as ::core::ffi::c_uint)
            .wrapping_rem(count);
        *(*block).entries.offset(entry_index.wrapping_add(i) as isize) = clone_stateblock_entry(
            ctx,
            entry,
            (*comp).name,
            (*comp).lhs_has_index,
            (*comp).lhs_index,
            r#true != 0,
            arg_index,
        );
        i = i.wrapping_add(1);
    }
    hlsl_free_state_block_entry(entry);
    return count;
}
unsafe extern "C" fn decompose_fx_4_state_block_expand_array(
    mut var: *mut hlsl_ir_var,
    mut block: *mut hlsl_state_block,
    mut entry_index: ::core::ffi::c_uint,
    mut fx: *mut fx_write_context,
) -> ::core::ffi::c_uint {
    static mut states: [*const ::core::ffi::c_char; 6] = [
        b"SrcBlend\0".as_ptr() as *const ::core::ffi::c_char,
        b"DestBlend\0".as_ptr() as *const ::core::ffi::c_char,
        b"BlendOp\0".as_ptr() as *const ::core::ffi::c_char,
        b"SrcBlendAlpha\0".as_ptr() as *const ::core::ffi::c_char,
        b"DestBlendAlpha\0".as_ptr() as *const ::core::ffi::c_char,
        b"BlendOpAlpha\0".as_ptr() as *const ::core::ffi::c_char,
    ];
    let mut r#type: *const hlsl_type = hlsl_get_multiarray_element_type(
        (*var).data_type,
    );
    let mut entry: *mut hlsl_state_block_entry = *(*block)
        .entries
        .offset(entry_index as isize);
    static mut array_size: ::core::ffi::c_uint = 8 as ::core::ffi::c_uint;
    let mut ctx: *mut hlsl_ctx = (*fx).ctx;
    let mut found: bool = r#false != 0;
    let mut i: ::core::ffi::c_uint = 0;
    if (*r#type).class.0 != hlsl_type_class::HLSL_CLASS_BLEND_STATE.0 {
        return 1 as ::core::ffi::c_uint;
    }
    if hlsl_version_lt(ctx, 4 as ::core::ffi::c_uint, 1 as ::core::ffi::c_uint) {
        return 1 as ::core::ffi::c_uint;
    }
    if (*entry).lhs_has_index {
        return 1 as ::core::ffi::c_uint;
    }
    i = 0 as ::core::ffi::c_uint;
    while (i as usize)
        < ::core::mem::size_of::<[*const ::core::ffi::c_char; 6]>()
            .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>())
    {
        if ascii_strcasecmp((*entry).name, states[i as usize]) == 0 {
            found = r#true != 0;
            break;
        } else {
            i = i.wrapping_add(1);
        }
    }
    if !found {
        return 1 as ::core::ffi::c_uint;
    }
    if !decompose_fx_4_state_add_entries(
        block,
        entry_index,
        array_size.wrapping_sub(1 as ::core::ffi::c_uint),
    ) {
        return 1 as ::core::ffi::c_uint;
    }
    (**(*block).entries.offset(entry_index as isize)).lhs_has_index = r#true != 0;
    i = 1 as ::core::ffi::c_uint;
    while i < array_size {
        *(*block).entries.offset(entry_index.wrapping_add(i) as isize) = clone_stateblock_entry(
            ctx,
            entry,
            (*entry).name,
            r#true != 0,
            i,
            r#true != 0,
            0 as ::core::ffi::c_uint,
        );
        i = i.wrapping_add(1);
    }
    return array_size;
}
unsafe extern "C" fn decompose_fx_4_state_block(
    mut var: *mut hlsl_ir_var,
    mut block: *mut hlsl_state_block,
    mut entry_index: ::core::ffi::c_uint,
    mut fx: *mut fx_write_context,
) -> ::core::ffi::c_uint {
    let mut entry: *mut hlsl_state_block_entry = *(*block)
        .entries
        .offset(entry_index as isize);
    if (*entry).is_function_call {
        return decompose_fx_4_state_function_call(var, block, entry_index, fx);
    }
    return decompose_fx_4_state_block_expand_array(var, block, entry_index, fx);
}
unsafe extern "C" fn fx_4_decompose_state_blocks(
    mut var: *mut hlsl_ir_var,
    mut fx: *mut fx_write_context,
) {
    let mut block_count: ::core::ffi::c_uint = hlsl_get_multiarray_size(
        (*var).data_type,
    );
    let mut block: *mut hlsl_state_block = ::core::ptr::null_mut::<hlsl_state_block>();
    if (*var).state_blocks.is_null() {
        return;
    }
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while i < block_count {
        block = *(*var).state_blocks.offset(i as isize) as *mut hlsl_state_block;
        let mut j: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
        while (j as size_t) < (*block).count {
            j = j.wrapping_add(decompose_fx_4_state_block(var, block, j, fx));
        }
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn write_state_block(
    mut var: *mut hlsl_ir_var,
    mut block_index: ::core::ffi::c_uint,
    mut fx: *mut fx_write_context,
) -> uint32_t {
    let mut block: *mut hlsl_state_block = ::core::ptr::null_mut::<hlsl_state_block>();
    let mut i: uint32_t = 0;
    let mut count: uint32_t = 0 as uint32_t;
    if !(*var).state_blocks.is_null() {
        block = *(*var).state_blocks.offset(block_index as isize)
            as *mut hlsl_state_block;
        i = 0 as uint32_t;
        while (i as size_t) < (*block).count {
            let mut entry: *mut hlsl_state_block_entry = *(*block)
                .entries
                .offset(i as isize);
            if !state_block_contains_state(
                entry,
                (i as ::core::ffi::c_uint).wrapping_add(1 as ::core::ffi::c_uint),
                block,
            ) {
                resolve_state_block_values(var, entry, fx);
                write_state_assignment(var, entry, fx);
                count = count.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    return count;
}
unsafe extern "C" fn write_fx_4_state_object_initializer(
    mut var: *mut hlsl_ir_var,
    mut fx: *mut fx_write_context,
) {
    let mut elements_count: uint32_t = hlsl_get_multiarray_size((*var).data_type)
        as uint32_t;
    let mut i: uint32_t = 0;
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut (*fx).structured;
    let mut count_offset: uint32_t = 0;
    let mut count: uint32_t = 0;
    fx_4_decompose_state_blocks(var, fx);
    i = 0 as uint32_t;
    while i < elements_count {
        count_offset = put_u32(buffer, 0 as uint32_t) as uint32_t;
        count = write_state_block(var, i as ::core::ffi::c_uint, fx);
        set_u32(buffer, count_offset as size_t, count);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn write_fx_4_shader_initializer(
    mut var: *mut hlsl_ir_var,
    mut fx: *mut fx_write_context,
) {
    let mut elements_count: uint32_t = hlsl_get_multiarray_size((*var).data_type)
        as uint32_t;
    let mut shader_type: fx_shader_type = get_shader_type(var, fx);
    let mut i: size_t = 0 as size_t;
    while i < elements_count as size_t {
        write_fx_4_shader(
            shader_type,
            if !(*var).default_values.is_null() {
                (*(*var).default_values.offset(i as isize)).shader
            } else {
                ::core::ptr::null_mut::<hlsl_ir_compile>()
            },
            &raw mut (*fx).structured,
            fx,
        );
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn write_fx_4_object_variable(
    mut var: *mut hlsl_ir_var,
    mut fx: *mut fx_write_context,
) {
    let mut r#type: *const hlsl_type = hlsl_get_multiarray_element_type(
        (*var).data_type,
    );
    let mut elements_count: uint32_t = hlsl_get_multiarray_size((*var).data_type)
        as uint32_t;
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut (*fx).structured;
    let mut semantic_offset: uint32_t = 0;
    let mut bind_point: uint32_t = !(0 as uint32_t);
    let mut name_offset: uint32_t = 0;
    let mut type_offset: uint32_t = 0;
    let mut ctx: *mut hlsl_ctx = (*fx).ctx;
    if (*var).reg_reservation.reg_type != 0 {
        bind_point = (*var).reg_reservation.reg_index as uint32_t;
    }
    type_offset = write_var_type(var, fx);
    name_offset = write_string((*var).name, fx);
    semantic_offset = write_string((*var).semantic.raw_name, fx);
    put_u32(buffer, name_offset);
    put_u32(buffer, type_offset);
    semantic_offset = put_u32(buffer, semantic_offset) as uint32_t;
    put_u32(buffer, bind_point);
    if (*fx).child_effect as ::core::ffi::c_int != 0
        && (*var).storage_modifiers & HLSL_STORAGE_SHARED as uint32_t != 0
    {
        (*fx).shared_object_count = (*fx).shared_object_count.wrapping_add(1);
        return;
    }
    match (*r#type).class {
        hlsl_type_class::HLSL_CLASS_RENDER_TARGET_VIEW => {
            (*fx).rtv_count = (*fx).rtv_count.wrapping_add(elements_count);
        }
        hlsl_type_class::HLSL_CLASS_TEXTURE => {
            (*fx).texture_count = (*fx).texture_count.wrapping_add(elements_count);
        }
        hlsl_type_class::HLSL_CLASS_UAV => {
            (*fx).uav_count = (*fx).uav_count.wrapping_add(elements_count);
        }
        hlsl_type_class::HLSL_CLASS_PIXEL_SHADER
        | hlsl_type_class::HLSL_CLASS_VERTEX_SHADER
        | hlsl_type_class::HLSL_CLASS_HULL_SHADER
        | hlsl_type_class::HLSL_CLASS_COMPUTE_SHADER
        | hlsl_type_class::HLSL_CLASS_DOMAIN_SHADER
        | hlsl_type_class::HLSL_CLASS_GEOMETRY_SHADER => {
            write_fx_4_shader_initializer(var, fx);
            (*fx).shader_count = (*fx).shader_count.wrapping_add(elements_count);
        }
        hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_VIEW => {
            (*fx).dsv_count = (*fx).dsv_count.wrapping_add(elements_count);
        }
        hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_STATE => {
            write_fx_4_state_object_initializer(var, fx);
            (*fx).depth_stencil_state_count = (*fx)
                .depth_stencil_state_count
                .wrapping_add(elements_count);
        }
        hlsl_type_class::HLSL_CLASS_SAMPLER => {
            write_fx_4_state_object_initializer(var, fx);
            (*fx).sampler_state_count = (*fx)
                .sampler_state_count
                .wrapping_add(elements_count);
        }
        hlsl_type_class::HLSL_CLASS_RASTERIZER_STATE => {
            write_fx_4_state_object_initializer(var, fx);
            (*fx).rasterizer_state_count = (*fx)
                .rasterizer_state_count
                .wrapping_add(elements_count);
        }
        hlsl_type_class::HLSL_CLASS_BLEND_STATE => {
            write_fx_4_state_object_initializer(var, fx);
            (*fx).blend_state_count = (*fx)
                .blend_state_count
                .wrapping_add(elements_count);
        }
        hlsl_type_class::HLSL_CLASS_STRING => {
            write_fx_4_string_initializer(var, fx);
            (*fx).string_count = (*fx).string_count.wrapping_add(elements_count);
        }
        _ => {
            hlsl_fixme_(
                ctx,
                &raw mut (*ctx).location,
                b"write_fx_4_object_variable\0".as_ptr() as *const ::core::ffi::c_char,
                b"Writing initializer for object class %u is not implemented.\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*r#type).class.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
    }
    write_fx_4_annotations((*var).annotations, fx);
    (*fx).object_variable_count = (*fx).object_variable_count.wrapping_add(1);
}
unsafe extern "C" fn write_fx_4_buffer(
    mut b: *mut hlsl_buffer,
    mut fx: *mut fx_write_context,
) {
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut (*fx).structured;
    let mut count: uint32_t = 0 as uint32_t;
    let mut bind_point: uint32_t = !(0 as uint32_t);
    let mut flags: uint32_t = 0 as uint32_t;
    let mut size: uint32_t = 0;
    let mut name_offset: uint32_t = 0;
    let mut size_offset: uint32_t = 0;
    let mut ctx: *mut hlsl_ctx = (*fx).ctx;
    let mut var: *mut hlsl_ir_var = ::core::ptr::null_mut::<hlsl_ir_var>();
    let mut count_offset: uint32_t = 0;
    let mut shared: bool = false;
    shared = (*fx).child_effect as ::core::ffi::c_int != 0
        && (*b).modifiers & HLSL_STORAGE_SHARED as uint32_t != 0;
    if (*b).reservation.reg_type != 0 {
        bind_point = (*b).reservation.reg_index as uint32_t;
    }
    if (*b).r#type.0 == hlsl_buffer_type::HLSL_BUFFER_TEXTURE.0 {
        flags |= fx_4_buffer_flags::IS_TBUFFER.0 as ::core::ffi::c_int as uint32_t;
    }
    if (*(*ctx).profile).major_version == 5 as ::core::ffi::c_uint
        && (*b).modifiers & HLSL_MODIFIER_SINGLE as uint32_t != 0
    {
        flags |= fx_4_buffer_flags::IS_SINGLE.0 as ::core::ffi::c_int as uint32_t;
    }
    name_offset = write_string((*b).name, fx);
    put_u32(buffer, name_offset);
    size_offset = put_u32(buffer, 0 as uint32_t) as uint32_t;
    put_u32(buffer, flags);
    count_offset = put_u32(buffer, 0 as uint32_t) as uint32_t;
    put_u32(buffer, bind_point);
    if shared {
        (*fx).shared_buffer_count = (*fx).shared_buffer_count.wrapping_add(1);
    } else {
        write_fx_4_annotations((*b).annotations, fx);
        (*fx).buffer_count = (*fx).buffer_count.wrapping_add(1);
    }
    count = 0 as uint32_t;
    size = 0 as uint32_t;
    var = ((*(*ctx).globals).vars.next as *mut ::core::ffi::c_char)
        .offset(-(112 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_var;
    while &raw mut (*var).scope_entry != &raw mut (*(*ctx).globals).vars {
        let mut unpacked_size: uint32_t = 0;
        if is_numeric_fx_4_type((*var).data_type) {
            if (*var).buffer == b {
                write_fx_4_numeric_variable(var, shared, fx);
                unpacked_size = ((*(*var).data_type)
                    .reg_size[hlsl_regset::HLSL_REGSET_NUMERIC.0 as ::core::ffi::c_int
                    as usize] as usize)
                    .wrapping_mul(::core::mem::size_of::<::core::ffi::c_float>())
                    as uint32_t;
                size = if size
                    >= unpacked_size
                        .wrapping_add(
                            ((*var).buffer_offset as uint32_t)
                                .wrapping_mul(4 as uint32_t),
                        )
                {
                    size
                } else {
                    unpacked_size
                        .wrapping_add(
                            ((*var).buffer_offset as uint32_t)
                                .wrapping_mul(4 as uint32_t),
                        )
                };
                count = count.wrapping_add(1);
            }
        }
        var = ((*var).scope_entry.next as *mut ::core::ffi::c_char)
            .offset(-(112 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_var;
    }
    set_u32(buffer, count_offset as size_t, count);
    set_u32(
        buffer,
        size_offset as size_t,
        align(size as uint64_t, 16 as size_t) as uint32_t,
    );
}
unsafe extern "C" fn write_buffers(mut fx: *mut fx_write_context, mut shared: bool) {
    let mut buffer: *mut hlsl_buffer = ::core::ptr::null_mut::<hlsl_buffer>();
    if shared as ::core::ffi::c_int != 0 && !(*fx).child_effect {
        return;
    }
    buffer = ((*(*fx).ctx).buffers.next as *mut ::core::ffi::c_char)
        .offset(-(64 as ::core::ffi::c_ulong as isize)) as *mut hlsl_buffer;
    while &raw mut (*buffer).entry != &raw mut (*(*fx).ctx).buffers {
        if !((*buffer).size == 0 && !(*fx).include_empty_buffers) {
            if strcmp(
                (*buffer).name,
                b"$Params\0".as_ptr() as *const ::core::ffi::c_char,
            ) != 0
            {
                if !((*fx).child_effect as ::core::ffi::c_int != 0
                    && shared as ::core::ffi::c_int
                        != ((*buffer).modifiers & HLSL_STORAGE_SHARED as uint32_t != 0)
                            as ::core::ffi::c_int)
                {
                    write_fx_4_buffer(buffer, fx);
                }
            }
        }
        buffer = ((*buffer).entry.next as *mut ::core::ffi::c_char)
            .offset(-(64 as ::core::ffi::c_ulong as isize)) as *mut hlsl_buffer;
    }
}
unsafe extern "C" fn is_supported_object_variable(
    mut ctx: *const hlsl_ctx,
    mut var: *const hlsl_ir_var,
) -> bool {
    let mut r#type: *const hlsl_type = hlsl_get_multiarray_element_type(
        (*var).data_type,
    );
    match (*r#type).class {
        hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_STATE
        | hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_VIEW
        | hlsl_type_class::HLSL_CLASS_PIXEL_SHADER
        | hlsl_type_class::HLSL_CLASS_RASTERIZER_STATE
        | hlsl_type_class::HLSL_CLASS_RENDER_TARGET_VIEW
        | hlsl_type_class::HLSL_CLASS_SAMPLER
        | hlsl_type_class::HLSL_CLASS_BLEND_STATE
        | hlsl_type_class::HLSL_CLASS_VERTEX_SHADER
        | hlsl_type_class::HLSL_CLASS_GEOMETRY_SHADER
        | hlsl_type_class::HLSL_CLASS_STRING => return r#true != 0,
        hlsl_type_class::HLSL_CLASS_COMPUTE_SHADER
        | hlsl_type_class::HLSL_CLASS_DOMAIN_SHADER
        | hlsl_type_class::HLSL_CLASS_HULL_SHADER => {
            if (*(*ctx).profile).major_version < 5 as ::core::ffi::c_uint {
                return r#false != 0;
            }
            return r#true != 0;
        }
        hlsl_type_class::HLSL_CLASS_TEXTURE => {
            if (*(*ctx).profile).major_version >= 5 as ::core::ffi::c_uint {
                return r#true != 0;
            }
            if (*r#type).sampler_dim.0
                == hlsl_sampler_dim::HLSL_SAMPLER_DIM_STRUCTURED_BUFFER.0
                || (*r#type).sampler_dim.0
                    == hlsl_sampler_dim::HLSL_SAMPLER_DIM_RAW_BUFFER.0
            {
                return r#false != 0;
            }
            return r#true != 0;
        }
        hlsl_type_class::HLSL_CLASS_UAV => {
            if (*(*ctx).profile).major_version < 5 as ::core::ffi::c_uint {
                return r#false != 0;
            }
            if (*r#type).e.resource.rasteriser_ordered {
                return r#false != 0;
            }
            return r#true != 0;
        }
        _ => return r#false != 0,
    };
}
unsafe extern "C" fn write_objects(mut fx: *mut fx_write_context, mut shared: bool) {
    let mut ctx: *mut hlsl_ctx = (*fx).ctx;
    let mut var: *mut hlsl_ir_var = ::core::ptr::null_mut::<hlsl_ir_var>();
    if shared as ::core::ffi::c_int != 0 && !(*fx).child_effect {
        return;
    }
    var = ((*(*ctx).globals).vars.next as *mut ::core::ffi::c_char)
        .offset(-(112 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_var;
    while &raw mut (*var).scope_entry != &raw mut (*(*ctx).globals).vars {
        if is_supported_object_variable(ctx, var) {
            if !((*fx).child_effect as ::core::ffi::c_int != 0
                && shared as ::core::ffi::c_int
                    != ((*var).storage_modifiers & HLSL_STORAGE_SHARED as uint32_t != 0)
                        as ::core::ffi::c_int)
            {
                write_fx_4_object_variable(var, fx);
            }
        }
        var = ((*var).scope_entry.next as *mut ::core::ffi::c_char)
            .offset(-(112 as ::core::ffi::c_ulong as isize)) as *mut hlsl_ir_var;
    }
}
unsafe extern "C" fn hlsl_fx_4_write(
    mut ctx: *mut hlsl_ctx,
    mut out: *mut vkd3d_shader_code,
) -> ::core::ffi::c_int {
    let mut buffer: vkd3d_bytecode_buffer = vkd3d_bytecode_buffer {
        data: ::core::ptr::null_mut::<uint8_t>(),
        size: 0,
        capacity: 0,
        status: 0,
    };
    let mut fx: fx_write_context = fx_write_context {
        ctx: ::core::ptr::null_mut::<hlsl_ctx>(),
        unstructured: vkd3d_bytecode_buffer {
            data: ::core::ptr::null_mut::<uint8_t>(),
            size: 0,
            capacity: 0,
            status: 0,
        },
        structured: vkd3d_bytecode_buffer {
            data: ::core::ptr::null_mut::<uint8_t>(),
            size: 0,
            capacity: 0,
            status: 0,
        },
        objects: vkd3d_bytecode_buffer {
            data: ::core::ptr::null_mut::<uint8_t>(),
            size: 0,
            capacity: 0,
            status: 0,
        },
        strings: rb_tree {
            compare: None,
            root: ::core::ptr::null_mut::<rb_entry>(),
        },
        types: list {
            next: ::core::ptr::null_mut::<list>(),
            prev: ::core::ptr::null_mut::<list>(),
        },
        min_technique_version: 0,
        max_technique_version: 0,
        technique_count: 0,
        group_count: 0,
        buffer_count: 0,
        shared_buffer_count: 0,
        numeric_variable_count: 0,
        shared_numeric_variable_count: 0,
        object_variable_count: 0,
        shared_object_count: 0,
        shader_count: 0,
        parameter_count: 0,
        dsv_count: 0,
        rtv_count: 0,
        texture_count: 0,
        uav_count: 0,
        sampler_state_count: 0,
        depth_stencil_state_count: 0,
        rasterizer_state_count: 0,
        blend_state_count: 0,
        string_count: 0,
        inline_shader_count: 0,
        status: 0,
        child_effect: false,
        include_empty_buffers: false,
        ops: ::core::ptr::null::<fx_write_context_ops>(),
    };
    let mut size_offset: uint32_t = 0;
    fx_write_context_init(ctx, &raw const fx_4_ops, &raw mut fx);
    put_u32(&raw mut fx.unstructured, 0 as uint32_t);
    write_buffers(&raw mut fx, r#false != 0);
    write_objects(&raw mut fx, r#false != 0);
    write_buffers(&raw mut fx, r#true != 0);
    write_objects(&raw mut fx, r#true != 0);
    write_techniques((*ctx).globals, &raw mut fx);
    put_u32(
        &raw mut buffer,
        if (*(*ctx).profile).minor_version == 0 as ::core::ffi::c_uint {
            0xfeff1001 as uint32_t
        } else {
            0xfeff1011 as uint32_t
        },
    );
    put_u32(&raw mut buffer, fx.buffer_count);
    put_u32(&raw mut buffer, fx.numeric_variable_count);
    put_u32(&raw mut buffer, fx.object_variable_count);
    put_u32(&raw mut buffer, fx.shared_buffer_count);
    put_u32(&raw mut buffer, fx.shared_numeric_variable_count);
    put_u32(&raw mut buffer, fx.shared_object_count);
    put_u32(&raw mut buffer, fx.technique_count);
    size_offset = put_u32(&raw mut buffer, 0 as uint32_t) as uint32_t;
    put_u32(&raw mut buffer, fx.string_count);
    put_u32(&raw mut buffer, fx.texture_count);
    put_u32(&raw mut buffer, fx.depth_stencil_state_count);
    put_u32(&raw mut buffer, fx.blend_state_count);
    put_u32(&raw mut buffer, fx.rasterizer_state_count);
    put_u32(&raw mut buffer, fx.sampler_state_count);
    put_u32(&raw mut buffer, fx.rtv_count);
    put_u32(&raw mut buffer, fx.dsv_count);
    put_u32(&raw mut buffer, fx.shader_count);
    put_u32(&raw mut buffer, fx.inline_shader_count);
    set_u32(&raw mut buffer, size_offset as size_t, fx.unstructured.size as uint32_t);
    bytecode_put_bytes(
        &raw mut buffer,
        fx.unstructured.data as *const ::core::ffi::c_void,
        fx.unstructured.size,
    );
    bytecode_put_bytes_unaligned(
        &raw mut buffer,
        fx.structured.data as *const ::core::ffi::c_void,
        fx.structured.size,
    );
    vkd3d_free(fx.unstructured.data as *mut ::core::ffi::c_void);
    vkd3d_free(fx.structured.data as *mut ::core::ffi::c_void);
    set_status(&raw mut fx, buffer.status);
    if fx.status < 0 as ::core::ffi::c_int {
        (*ctx).result = fx.status;
    }
    if (*ctx).result == 0 {
        vkd3d_shader_code_from_bytecode_buffer(out, &raw mut buffer);
    }
    vkd3d_bytecode_buffer_cleanup(&raw mut buffer);
    return fx_write_context_cleanup(&raw mut fx);
}
unsafe extern "C" fn hlsl_fx_5_write(
    mut ctx: *mut hlsl_ctx,
    mut out: *mut vkd3d_shader_code,
) -> ::core::ffi::c_int {
    let mut buffer: vkd3d_bytecode_buffer = vkd3d_bytecode_buffer {
        data: ::core::ptr::null_mut::<uint8_t>(),
        size: 0,
        capacity: 0,
        status: 0,
    };
    let mut fx: fx_write_context = fx_write_context {
        ctx: ::core::ptr::null_mut::<hlsl_ctx>(),
        unstructured: vkd3d_bytecode_buffer {
            data: ::core::ptr::null_mut::<uint8_t>(),
            size: 0,
            capacity: 0,
            status: 0,
        },
        structured: vkd3d_bytecode_buffer {
            data: ::core::ptr::null_mut::<uint8_t>(),
            size: 0,
            capacity: 0,
            status: 0,
        },
        objects: vkd3d_bytecode_buffer {
            data: ::core::ptr::null_mut::<uint8_t>(),
            size: 0,
            capacity: 0,
            status: 0,
        },
        strings: rb_tree {
            compare: None,
            root: ::core::ptr::null_mut::<rb_entry>(),
        },
        types: list {
            next: ::core::ptr::null_mut::<list>(),
            prev: ::core::ptr::null_mut::<list>(),
        },
        min_technique_version: 0,
        max_technique_version: 0,
        technique_count: 0,
        group_count: 0,
        buffer_count: 0,
        shared_buffer_count: 0,
        numeric_variable_count: 0,
        shared_numeric_variable_count: 0,
        object_variable_count: 0,
        shared_object_count: 0,
        shader_count: 0,
        parameter_count: 0,
        dsv_count: 0,
        rtv_count: 0,
        texture_count: 0,
        uav_count: 0,
        sampler_state_count: 0,
        depth_stencil_state_count: 0,
        rasterizer_state_count: 0,
        blend_state_count: 0,
        string_count: 0,
        inline_shader_count: 0,
        status: 0,
        child_effect: false,
        include_empty_buffers: false,
        ops: ::core::ptr::null::<fx_write_context_ops>(),
    };
    let mut size_offset: uint32_t = 0;
    fx_write_context_init(ctx, &raw const fx_4_ops, &raw mut fx);
    put_u32(&raw mut fx.unstructured, 0 as uint32_t);
    write_buffers(&raw mut fx, r#false != 0);
    write_objects(&raw mut fx, r#false != 0);
    write_groups(&raw mut fx);
    put_u32(&raw mut buffer, 0xfeff2001 as uint32_t);
    put_u32(&raw mut buffer, fx.buffer_count);
    put_u32(&raw mut buffer, fx.numeric_variable_count);
    put_u32(&raw mut buffer, fx.object_variable_count);
    put_u32(&raw mut buffer, fx.shared_buffer_count);
    put_u32(&raw mut buffer, fx.shared_numeric_variable_count);
    put_u32(&raw mut buffer, fx.shared_object_count);
    put_u32(&raw mut buffer, fx.technique_count);
    size_offset = put_u32(&raw mut buffer, 0 as uint32_t) as uint32_t;
    put_u32(&raw mut buffer, fx.string_count);
    put_u32(&raw mut buffer, fx.texture_count);
    put_u32(&raw mut buffer, fx.depth_stencil_state_count);
    put_u32(&raw mut buffer, fx.blend_state_count);
    put_u32(&raw mut buffer, fx.rasterizer_state_count);
    put_u32(&raw mut buffer, fx.sampler_state_count);
    put_u32(&raw mut buffer, fx.rtv_count);
    put_u32(&raw mut buffer, fx.dsv_count);
    put_u32(&raw mut buffer, fx.shader_count);
    put_u32(&raw mut buffer, fx.inline_shader_count);
    put_u32(&raw mut buffer, fx.group_count);
    put_u32(&raw mut buffer, fx.uav_count);
    put_u32(&raw mut buffer, 0 as uint32_t);
    put_u32(&raw mut buffer, 0 as uint32_t);
    put_u32(&raw mut buffer, 0 as uint32_t);
    set_u32(&raw mut buffer, size_offset as size_t, fx.unstructured.size as uint32_t);
    bytecode_put_bytes(
        &raw mut buffer,
        fx.unstructured.data as *const ::core::ffi::c_void,
        fx.unstructured.size,
    );
    bytecode_put_bytes_unaligned(
        &raw mut buffer,
        fx.structured.data as *const ::core::ffi::c_void,
        fx.structured.size,
    );
    vkd3d_free(fx.unstructured.data as *mut ::core::ffi::c_void);
    vkd3d_free(fx.structured.data as *mut ::core::ffi::c_void);
    set_status(&raw mut fx, buffer.status);
    if fx.status < 0 as ::core::ffi::c_int {
        (*ctx).result = fx.status;
    }
    if (*ctx).result == 0 {
        vkd3d_shader_code_from_bytecode_buffer(out, &raw mut buffer);
    }
    vkd3d_bytecode_buffer_cleanup(&raw mut buffer);
    return fx_write_context_cleanup(&raw mut fx);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_emit_effect_binary(
    mut ctx: *mut hlsl_ctx,
    mut out: *mut vkd3d_shader_code,
) -> ::core::ffi::c_int {
    if (*(*ctx).profile).major_version == 2 as ::core::ffi::c_uint {
        return hlsl_fx_2_write(ctx, out)
    } else if (*(*ctx).profile).major_version == 4 as ::core::ffi::c_uint {
        return hlsl_fx_4_write(ctx, out)
    } else if (*(*ctx).profile).major_version == 5 as ::core::ffi::c_uint {
        return hlsl_fx_5_write(ctx, out)
    } else {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"hlsl_emit_effect_binary\0".as_ptr() as *const ::core::ffi::c_char,
            b"%s:%u: Unreachable code reached.\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"/source/libs/vkd3d-shader/fx.c\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (4032 as ::core::ffi::c_int) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        unreachable!();
    };
}
unsafe extern "C" fn fx_parser_read_u32(mut parser: *mut fx_parser) -> uint32_t {
    let mut ret: uint32_t = 0;
    if ((*parser).end.offset_from((*parser).ptr) as usize)
        < ::core::mem::size_of::<uint32_t>()
    {
        (*parser).failed = r#true != 0;
        return 0 as uint32_t;
    }
    ret = *((*parser).ptr as *mut uint32_t);
    (*parser).ptr = (*parser).ptr.offset(::core::mem::size_of::<uint32_t>() as isize);
    return ret;
}
unsafe extern "C" fn fx_parser_read_u32s(
    mut parser: *mut fx_parser,
    mut dst: *mut ::core::ffi::c_void,
    mut size: size_t,
) {
    let mut ptr: *mut uint32_t = dst as *mut uint32_t;
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i < size.wrapping_div(::core::mem::size_of::<uint32_t>()) {
        *ptr.offset(i as isize) = fx_parser_read_u32(parser);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn fx_parser_skip(mut parser: *mut fx_parser, mut size: size_t) {
    if ((*parser).end.offset_from((*parser).ptr) as size_t) < size {
        (*parser).ptr = (*parser).end;
        (*parser).failed = r#true != 0;
        return;
    }
    (*parser).ptr = (*parser).ptr.offset(size as isize);
}
unsafe extern "C" fn fx_parser_error_(
    mut parser: *mut fx_parser,
    mut error: vkd3d_shader_error,
    mut function: *const ::core::ffi::c_char,
    mut format: *const ::core::ffi::c_char,
    c2rust_args: *const crate::c2rust_stable_varargs::Slot,
) {
    let mut args: crate::c2rust_stable_varargs::Cursor;
    args = crate::c2rust_stable_varargs::Cursor::start(c2rust_args);
    let args = args.as_arg();
    vkd3d_shader_verror(
        (*parser).message_context,
        ::core::ptr::null::<vkd3d_shader_location>(),
        error,
        function,
        format,
        args,
    );
    (*parser).failed = r#true != 0;
}
unsafe extern "C" fn fx_parser_get_unstructured_ptr(
    mut parser: *mut fx_parser,
    mut offset: uint32_t,
    mut size: size_t,
) -> *const ::core::ffi::c_void {
    let mut ptr: *const uint8_t = (*parser).unstructured.ptr;
    if offset >= (*parser).unstructured.size
        || size > (*parser).unstructured.size.wrapping_sub(offset) as size_t
    {
        (*parser).failed = r#true != 0;
        return ::core::ptr::null::<::core::ffi::c_void>();
    }
    return ptr.offset(offset as isize) as *const ::core::ffi::c_void;
}
unsafe extern "C" fn fx_parser_get_ptr(
    mut parser: *mut fx_parser,
    mut size: size_t,
) -> *const ::core::ffi::c_void {
    if ((*parser).end.offset_from((*parser).ptr) as size_t) < size {
        (*parser).failed = r#true != 0;
        return ::core::ptr::null::<::core::ffi::c_void>();
    }
    return (*parser).ptr as *const ::core::ffi::c_void;
}
unsafe extern "C" fn fx_parser_read_unstructured(
    mut parser: *mut fx_parser,
    mut dst: *mut ::core::ffi::c_void,
    mut offset: uint32_t,
    mut size: size_t,
) -> uint32_t {
    let mut ptr: *const uint8_t = ::core::ptr::null::<uint8_t>();
    memset(dst, 0 as ::core::ffi::c_int, size);
    ptr = fx_parser_get_unstructured_ptr(parser, offset, size) as *const uint8_t;
    if ptr.is_null() {
        return offset;
    }
    memcpy(dst, ptr as *const ::core::ffi::c_void, size);
    return (offset as size_t).wrapping_add(size) as uint32_t;
}
unsafe extern "C" fn parse_fx_start_indent(mut parser: *mut fx_parser) {
    (*parser).indent = (*parser).indent.wrapping_add(1);
}
unsafe extern "C" fn parse_fx_end_indent(mut parser: *mut fx_parser) {
    (*parser).indent = (*parser).indent.wrapping_sub(1);
}
unsafe extern "C" fn parse_fx_print_indent(mut parser: *mut fx_parser) {
    vkd3d_string_buffer_printf(
        &raw mut (*parser).buffer,
        b"%*s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: ((4 as ::core::ffi::c_uint).wrapping_mul((*parser).indent))
                    as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (b"\0".as_ptr() as *const ::core::ffi::c_char)
                    as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn fx_2_print_string_literal(
    mut parser: *mut fx_parser,
    mut prefix: *const ::core::ffi::c_char,
    mut s: *const ::core::ffi::c_char,
    mut max_len: uint32_t,
    mut suffix: *const ::core::ffi::c_char,
) {
    let mut len: uint32_t = 0;
    if !s.is_null() {
        len = strnlen(s, max_len as size_t) as uint32_t;
    }
    if s.is_null() || len == max_len {
        fx_parser_error_(
            parser,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_FX_INVALID_DATA,
            b"fx_2_print_string_literal\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed to parse a string entry.\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        return;
    }
    vkd3d_string_buffer_printf(
        &raw mut (*parser).buffer,
        b"%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (prefix) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    vkd3d_string_buffer_print_string_escaped(
        &raw mut (*parser).buffer,
        s,
        len as size_t,
    );
    vkd3d_string_buffer_printf(
        &raw mut (*parser).buffer,
        b"%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (suffix) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn fx_2_parse_string_literal(
    mut parser: *mut fx_parser,
    mut offset: uint32_t,
    mut unstructured: bool,
    mut prefix: *const ::core::ffi::c_char,
    mut suffix: *const ::core::ffi::c_char,
) {
    let mut max_len: uint32_t = 0;
    let mut s: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    if unstructured {
        fx_parser_read_unstructured(
            parser,
            &raw mut max_len as *mut ::core::ffi::c_void,
            offset,
            ::core::mem::size_of::<uint32_t>(),
        );
        s = fx_parser_get_unstructured_ptr(
            parser,
            offset.wrapping_add(4 as uint32_t),
            max_len as size_t,
        ) as *const ::core::ffi::c_char;
    } else {
        max_len = fx_parser_read_u32(parser);
        s = fx_parser_get_ptr(parser, max_len as size_t) as *const ::core::ffi::c_char;
        fx_parser_skip(parser, align(max_len as uint64_t, 4 as size_t) as size_t);
    }
    fx_2_print_string_literal(parser, prefix, s, max_len, suffix);
}
unsafe extern "C" fn fx_get_fx_2_type_size(
    mut parser: *mut fx_parser,
    mut offset: *mut uint32_t,
) -> ::core::ffi::c_uint {
    let mut element_count: uint32_t = 0;
    let mut member_count: uint32_t = 0;
    let mut class: uint32_t = 0;
    let mut columns: uint32_t = 0;
    let mut rows: uint32_t = 0;
    let mut size: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    fx_parser_read_unstructured(
        parser,
        &raw mut class as *mut ::core::ffi::c_void,
        (*offset).wrapping_add(4 as uint32_t),
        ::core::mem::size_of::<uint32_t>(),
    );
    fx_parser_read_unstructured(
        parser,
        &raw mut element_count as *mut ::core::ffi::c_void,
        (*offset).wrapping_add(16 as uint32_t),
        ::core::mem::size_of::<uint32_t>(),
    );
    if class == D3DXPARAMETER_CLASS::D3DXPC_STRUCT.0 as ::core::ffi::c_int as uint32_t {
        *offset = fx_parser_read_unstructured(
            parser,
            &raw mut member_count as *mut ::core::ffi::c_void,
            (*offset).wrapping_add(20 as uint32_t),
            ::core::mem::size_of::<uint32_t>(),
        );
        let mut i: uint32_t = 0 as uint32_t;
        while i < member_count {
            size = size.wrapping_add(fx_get_fx_2_type_size(parser, offset));
            i = i.wrapping_add(1);
        }
    } else if class
        == D3DXPARAMETER_CLASS::D3DXPC_VECTOR.0 as ::core::ffi::c_int as uint32_t
    {
        fx_parser_read_unstructured(
            parser,
            &raw mut columns as *mut ::core::ffi::c_void,
            (*offset).wrapping_add(20 as uint32_t),
            ::core::mem::size_of::<uint32_t>(),
        );
        *offset = fx_parser_read_unstructured(
            parser,
            &raw mut rows as *mut ::core::ffi::c_void,
            (*offset).wrapping_add(24 as uint32_t),
            ::core::mem::size_of::<uint32_t>(),
        );
        size = (rows.wrapping_mul(columns) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_float>())
            as ::core::ffi::c_uint;
    } else if class
        == D3DXPARAMETER_CLASS::D3DXPC_MATRIX_ROWS.0 as ::core::ffi::c_int as uint32_t
        || class
            == D3DXPARAMETER_CLASS::D3DXPC_MATRIX_COLUMNS.0 as ::core::ffi::c_int
                as uint32_t
        || class
            == D3DXPARAMETER_CLASS::D3DXPC_SCALAR.0 as ::core::ffi::c_int as uint32_t
    {
        fx_parser_read_unstructured(
            parser,
            &raw mut rows as *mut ::core::ffi::c_void,
            (*offset).wrapping_add(20 as uint32_t),
            ::core::mem::size_of::<uint32_t>(),
        );
        *offset = fx_parser_read_unstructured(
            parser,
            &raw mut columns as *mut ::core::ffi::c_void,
            (*offset).wrapping_add(24 as uint32_t),
            ::core::mem::size_of::<uint32_t>(),
        );
        size = (rows.wrapping_mul(columns) as usize)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_float>())
            as ::core::ffi::c_uint;
    } else {
        *offset = (*offset).wrapping_add(20 as uint32_t);
    }
    if element_count != 0 {
        size = size.wrapping_mul(element_count as ::core::ffi::c_uint);
    }
    return size;
}
static mut fx_2_types: [*const ::core::ffi::c_char; 20] = [
    b"void\0".as_ptr() as *const ::core::ffi::c_char,
    b"bool\0".as_ptr() as *const ::core::ffi::c_char,
    b"int\0".as_ptr() as *const ::core::ffi::c_char,
    b"float\0".as_ptr() as *const ::core::ffi::c_char,
    b"string\0".as_ptr() as *const ::core::ffi::c_char,
    b"texture\0".as_ptr() as *const ::core::ffi::c_char,
    b"texture1D\0".as_ptr() as *const ::core::ffi::c_char,
    b"texture2D\0".as_ptr() as *const ::core::ffi::c_char,
    b"texture3D\0".as_ptr() as *const ::core::ffi::c_char,
    b"textureCUBE\0".as_ptr() as *const ::core::ffi::c_char,
    b"sampler\0".as_ptr() as *const ::core::ffi::c_char,
    b"sampler1D\0".as_ptr() as *const ::core::ffi::c_char,
    b"sampler2D\0".as_ptr() as *const ::core::ffi::c_char,
    b"sampler3D\0".as_ptr() as *const ::core::ffi::c_char,
    b"samplerCUBE\0".as_ptr() as *const ::core::ffi::c_char,
    b"PixelShader\0".as_ptr() as *const ::core::ffi::c_char,
    b"VertexShader\0".as_ptr() as *const ::core::ffi::c_char,
    b"<pixel-fragment>\0".as_ptr() as *const ::core::ffi::c_char,
    b"<vertex-fragment>\0".as_ptr() as *const ::core::ffi::c_char,
    b"<unsupported>\0".as_ptr() as *const ::core::ffi::c_char,
];
unsafe extern "C" fn fx_parse_fx_2_type(
    mut parser: *mut fx_parser,
    mut offset: uint32_t,
) {
    let mut r#type: uint32_t = 0;
    let mut class: uint32_t = 0;
    let mut rows: uint32_t = 0;
    let mut columns: uint32_t = 0;
    let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    fx_parser_read_unstructured(
        parser,
        &raw mut r#type as *mut ::core::ffi::c_void,
        offset,
        ::core::mem::size_of::<uint32_t>(),
    );
    fx_parser_read_unstructured(
        parser,
        &raw mut class as *mut ::core::ffi::c_void,
        offset.wrapping_add(4 as uint32_t),
        ::core::mem::size_of::<uint32_t>(),
    );
    if class == D3DXPARAMETER_CLASS::D3DXPC_STRUCT.0 as ::core::ffi::c_int as uint32_t {
        name = b"struct\0".as_ptr() as *const ::core::ffi::c_char;
    } else {
        name = if (r#type as usize)
            < ::core::mem::size_of::<[*const ::core::ffi::c_char; 20]>()
                .wrapping_div(::core::mem::size_of::<*const ::core::ffi::c_char>())
        {
            fx_2_types[r#type as usize]
        } else {
            b"<unknown>\0".as_ptr() as *const ::core::ffi::c_char
        };
    }
    vkd3d_string_buffer_printf(
        &raw mut (*parser).buffer,
        b"%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (name) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    if class == D3DXPARAMETER_CLASS::D3DXPC_VECTOR.0 as ::core::ffi::c_int as uint32_t {
        fx_parser_read_unstructured(
            parser,
            &raw mut columns as *mut ::core::ffi::c_void,
            offset.wrapping_add(20 as uint32_t),
            ::core::mem::size_of::<uint32_t>(),
        );
        fx_parser_read_unstructured(
            parser,
            &raw mut rows as *mut ::core::ffi::c_void,
            offset.wrapping_add(24 as uint32_t),
            ::core::mem::size_of::<uint32_t>(),
        );
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"%u\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (columns) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    } else if class
        == D3DXPARAMETER_CLASS::D3DXPC_MATRIX_ROWS.0 as ::core::ffi::c_int as uint32_t
        || class
            == D3DXPARAMETER_CLASS::D3DXPC_MATRIX_COLUMNS.0 as ::core::ffi::c_int
                as uint32_t
    {
        fx_parser_read_unstructured(
            parser,
            &raw mut rows as *mut ::core::ffi::c_void,
            offset.wrapping_add(20 as uint32_t),
            ::core::mem::size_of::<uint32_t>(),
        );
        fx_parser_read_unstructured(
            parser,
            &raw mut columns as *mut ::core::ffi::c_void,
            offset.wrapping_add(24 as uint32_t),
            ::core::mem::size_of::<uint32_t>(),
        );
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"%ux%u\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (rows) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (columns) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    }
}
unsafe extern "C" fn parse_fx_2_object_value(
    mut parser: *mut fx_parser,
    mut element_count: uint32_t,
    mut r#type: uint32_t,
    mut offset: uint32_t,
) {
    let mut id: uint32_t = 0;
    element_count = if element_count >= 1 as uint32_t {
        element_count
    } else {
        1 as uint32_t
    };
    let mut i: uint32_t = 0 as uint32_t;
    while i < element_count {
        fx_parser_read_unstructured(
            parser,
            &raw mut id as *mut ::core::ffi::c_void,
            offset,
            ::core::mem::size_of::<uint32_t>(),
        );
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"<object id %u>\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (id) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        if element_count > 1 as uint32_t {
            vkd3d_string_buffer_printf(
                &raw mut (*parser).buffer,
                b", \0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        if id < (*parser).objects.count {
            *(*parser).objects.types.offset(id as isize) = r#type;
        } else {
            fx_parser_error_(
                parser,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_FX_INVALID_DATA,
                b"parse_fx_2_object_value\0".as_ptr() as *const ::core::ffi::c_char,
                b"Initializer object id exceeds the number of objects in the effect.\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        i = i.wrapping_add(1);
        offset = offset.wrapping_add(4 as uint32_t);
    }
}
unsafe extern "C" fn parse_fx_2_numeric_value(
    mut parser: *mut fx_parser,
    mut offset: uint32_t,
    mut size: ::core::ffi::c_uint,
    mut base_type: uint32_t,
) {
    let mut i: ::core::ffi::c_uint = 0;
    let mut comp_count: ::core::ffi::c_uint = 0;
    comp_count = (size as usize).wrapping_div(::core::mem::size_of::<uint32_t>())
        as ::core::ffi::c_uint;
    if comp_count > 1 as ::core::ffi::c_uint {
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"{\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    i = 0 as ::core::ffi::c_uint;
    while i < comp_count {
        let mut value: hlsl_constant_value_component = hlsl_constant_value_component {
            u: 0,
        };
        fx_parser_read_unstructured(
            parser,
            &raw mut value as *mut ::core::ffi::c_void,
            offset,
            ::core::mem::size_of::<uint32_t>(),
        );
        if base_type
            == D3DXPARAMETER_TYPE::D3DXPT_INT.0 as ::core::ffi::c_int as uint32_t
        {
            vkd3d_string_buffer_printf(
                &raw mut (*parser).buffer,
                b"%d\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (value.i) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        } else if base_type
            == D3DXPARAMETER_TYPE::D3DXPT_BOOL.0 as ::core::ffi::c_int as uint32_t
        {
            vkd3d_string_buffer_printf(
                &raw mut (*parser).buffer,
                b"%s\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (if value.u != 0 {
                            b"true\0".as_ptr() as *const ::core::ffi::c_char
                        } else {
                            b"false\0".as_ptr() as *const ::core::ffi::c_char
                        }) as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        } else {
            vkd3d_string_buffer_print_f32(&raw mut (*parser).buffer, value.f);
        }
        if i < comp_count.wrapping_sub(1 as ::core::ffi::c_uint) {
            vkd3d_string_buffer_printf(
                &raw mut (*parser).buffer,
                b", \0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        offset = (offset as ::core::ffi::c_ulong)
            .wrapping_add(::core::mem::size_of::<uint32_t>() as ::core::ffi::c_ulong)
            as uint32_t;
        i = i.wrapping_add(1);
    }
    if comp_count > 1 as ::core::ffi::c_uint {
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"}\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
}
unsafe extern "C" fn fx_parse_fx_2_parameter(
    mut parser: *mut fx_parser,
    mut offset: uint32_t,
) {
    let mut var: fx_2_var_0 = fx_2_var_0 {
        r#type: 0,
        class: 0,
        name: 0,
        semantic: 0,
        element_count: 0,
    };
    fx_parser_read_unstructured(
        parser,
        &raw mut var as *mut ::core::ffi::c_void,
        offset,
        ::core::mem::size_of::<fx_2_var_0>(),
    );
    fx_parse_fx_2_type(parser, offset);
    fx_2_parse_string_literal(
        parser,
        var.name,
        r#true != 0,
        b" \0".as_ptr() as *const ::core::ffi::c_char,
        b"\0".as_ptr() as *const ::core::ffi::c_char,
    );
    if var.element_count != 0 {
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"[%u]\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (var.element_count) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    }
}
unsafe extern "C" fn is_fx_2_sampler(mut r#type: uint32_t) -> bool {
    return r#type
        == D3DXPARAMETER_TYPE::D3DXPT_SAMPLER.0 as ::core::ffi::c_int as uint32_t
        || r#type
            == D3DXPARAMETER_TYPE::D3DXPT_SAMPLER1D.0 as ::core::ffi::c_int as uint32_t
        || r#type
            == D3DXPARAMETER_TYPE::D3DXPT_SAMPLER2D.0 as ::core::ffi::c_int as uint32_t
        || r#type
            == D3DXPARAMETER_TYPE::D3DXPT_SAMPLER3D.0 as ::core::ffi::c_int as uint32_t
        || r#type
            == D3DXPARAMETER_TYPE::D3DXPT_SAMPLERCUBE.0 as ::core::ffi::c_int
                as uint32_t;
}
unsafe extern "C" fn parse_fx_2_sampler(
    mut parser: *mut fx_parser,
    mut element_count: uint32_t,
    mut offset: uint32_t,
) {
    let mut entry: fx_assignment = fx_assignment {
        id: 0,
        lhs_index: 0,
        r#type: 0,
        value: 0,
    };
    let mut count: uint32_t = 0;
    element_count = if element_count >= 1 as uint32_t {
        element_count
    } else {
        1 as uint32_t
    };
    vkd3d_string_buffer_printf(
        &raw mut (*parser).buffer,
        b"\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    let mut i: uint32_t = 0 as uint32_t;
    while i < element_count {
        fx_parser_read_unstructured(
            parser,
            &raw mut count as *mut ::core::ffi::c_void,
            offset,
            ::core::mem::size_of::<uint32_t>(),
        );
        offset = (offset as ::core::ffi::c_ulong)
            .wrapping_add(::core::mem::size_of::<uint32_t>() as ::core::ffi::c_ulong)
            as uint32_t;
        parse_fx_start_indent(parser);
        parse_fx_print_indent(parser);
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"{\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        parse_fx_start_indent(parser);
        let mut j: uint32_t = 0 as uint32_t;
        while j < count {
            fx_parser_read_unstructured(
                parser,
                &raw mut entry as *mut ::core::ffi::c_void,
                offset,
                ::core::mem::size_of::<fx_assignment>(),
            );
            parse_fx_print_indent(parser);
            fx_parse_fx_2_assignment(
                parser,
                hlsl_type_class::HLSL_CLASS_SAMPLER,
                &raw mut entry,
            );
            j = j.wrapping_add(1);
            offset = (offset as ::core::ffi::c_ulong)
                .wrapping_add(
                    ::core::mem::size_of::<fx_assignment>() as ::core::ffi::c_ulong,
                ) as uint32_t;
        }
        parse_fx_end_indent(parser);
        parse_fx_print_indent(parser);
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"},\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        parse_fx_end_indent(parser);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn fx_parse_fx_2_initial_value(
    mut parser: *mut fx_parser,
    mut param: uint32_t,
    mut value: uint32_t,
) {
    let mut var: fx_2_var = fx_2_var {
        r#type: 0,
        class: 0,
        name: 0,
        semantic: 0,
        element_count: 0,
    };
    let mut size: ::core::ffi::c_uint = 0;
    let mut offset: uint32_t = 0;
    if value == 0 {
        return;
    }
    fx_parser_read_unstructured(
        parser,
        &raw mut var as *mut ::core::ffi::c_void,
        param,
        ::core::mem::size_of::<fx_2_var>(),
    );
    offset = param;
    size = fx_get_fx_2_type_size(parser, &raw mut offset);
    vkd3d_string_buffer_printf(
        &raw mut (*parser).buffer,
        b" = \0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    if var.element_count != 0 {
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"{ \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    if var.class
        == D3DXPARAMETER_CLASS::D3DXPC_OBJECT.0 as ::core::ffi::c_int as uint32_t
    {
        if is_fx_2_sampler(var.r#type) {
            parse_fx_2_sampler(parser, var.element_count, value);
        } else {
            parse_fx_2_object_value(parser, var.element_count, var.r#type, value);
        }
    } else {
        parse_fx_2_numeric_value(parser, value, size, var.r#type);
    }
    if var.element_count != 0 {
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b" }\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
}
unsafe extern "C" fn fx_parse_fx_2_annotations(
    mut parser: *mut fx_parser,
    mut count: uint32_t,
) {
    let mut param: uint32_t = 0;
    let mut value: uint32_t = 0;
    if (*parser).failed as ::core::ffi::c_int != 0 || count == 0 {
        return;
    }
    vkd3d_string_buffer_printf(
        &raw mut (*parser).buffer,
        b"\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    parse_fx_print_indent(parser);
    vkd3d_string_buffer_printf(
        &raw mut (*parser).buffer,
        b"<\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    parse_fx_start_indent(parser);
    let mut i: uint32_t = 0 as uint32_t;
    while i < count {
        param = fx_parser_read_u32(parser);
        value = fx_parser_read_u32(parser);
        parse_fx_print_indent(parser);
        fx_parse_fx_2_parameter(parser, param);
        fx_parse_fx_2_initial_value(parser, param, value);
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b";\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        i = i.wrapping_add(1);
    }
    parse_fx_end_indent(parser);
    parse_fx_print_indent(parser);
    vkd3d_string_buffer_printf(
        &raw mut (*parser).buffer,
        b">\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
}
unsafe extern "C" fn fx_2_get_state_by_id(
    mut container: hlsl_type_class,
    mut id: uint32_t,
) -> *const fx_state {
    let mut table: fx_state_table = fx_get_state_table(
        container,
        2 as ::core::ffi::c_uint,
        0 as ::core::ffi::c_uint,
    );
    if id >= (*table.ptr.offset(0isize)).id
        && id
            <= (*table
                .ptr
                .offset(table.count.wrapping_sub(1 as ::core::ffi::c_uint) as isize))
                .id
    {
        return table
            .ptr
            .offset(id.wrapping_sub((*table.ptr.offset(0isize)).id) as isize);
    }
    return ::core::ptr::null::<fx_state>();
}
unsafe extern "C" fn fx_parse_fx_2_assignment(
    mut parser: *mut fx_parser,
    mut container: hlsl_type_class,
    mut entry: *const fx_assignment,
) {
    let mut named_value: *const rhs_named_value = ::core::ptr::null::<rhs_named_value>();
    let mut state: *const fx_state = ::core::ptr::null::<fx_state>();
    state = fx_2_get_state_by_id(container, (*entry).id);
    if !state.is_null() {
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"%s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*crate::required(state)).name) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        if (*crate::required(state)).array_size > 1 as uint32_t {
            vkd3d_string_buffer_printf(
                &raw mut (*parser).buffer,
                b"[%u]\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*entry).lhs_index) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
    } else {
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"<unrecognized state %u>\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*entry).id) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    }
    vkd3d_string_buffer_printf(
        &raw mut (*parser).buffer,
        b" = \0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    if !state.is_null() && (*crate::required(state)).r#type.0 == state_property_component_type::FX_UINT.0
        && !(*crate::required(state)).values.is_null()
    {
        let mut ptr: *const rhs_named_value = (*crate::required(state)).values;
        let mut value: uint32_t = 0;
        fx_parser_read_unstructured(
            parser,
            &raw mut value as *mut ::core::ffi::c_void,
            (*entry).value,
            ::core::mem::size_of::<uint32_t>(),
        );
        while !(*ptr).name.is_null() {
            if value == (*ptr).value as uint32_t {
                named_value = ptr;
                break;
            } else {
                ptr = ptr.offset(1);
            }
        }
    }
    if !named_value.is_null() {
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"%s /* %u */\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((*crate::required(named_value)).name) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*crate::required(named_value)).value) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    } else if !state.is_null() {
        if (*crate::required(state)).r#type.0 == state_property_component_type::FX_UINT.0
            || (*crate::required(state)).r#type.0 == state_property_component_type::FX_FLOAT.0
            || (*crate::required(state)).r#type.0 == state_property_component_type::FX_BOOL.0
        {
            let mut offset: uint32_t = (*entry).r#type;
            let mut base_type: uint32_t = 0;
            let mut size: ::core::ffi::c_uint = 0;
            size = fx_get_fx_2_type_size(parser, &raw mut offset);
            fx_parser_read_unstructured(
                parser,
                &raw mut base_type as *mut ::core::ffi::c_void,
                (*entry).r#type,
                ::core::mem::size_of::<uint32_t>(),
            );
            parse_fx_2_numeric_value(parser, (*entry).value, size, base_type);
        } else if (*crate::required(state)).r#type.0 == state_property_component_type::FX_VERTEXSHADER.0
            || (*crate::required(state)).r#type.0 == state_property_component_type::FX_PIXELSHADER.0
        {
            let mut id: uint32_t = 0;
            fx_parser_read_unstructured(
                parser,
                &raw mut id as *mut ::core::ffi::c_void,
                (*entry).value,
                ::core::mem::size_of::<uint32_t>(),
            );
            vkd3d_string_buffer_printf(
                &raw mut (*parser).buffer,
                b"<object id %u>\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (id) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        } else {
            vkd3d_string_buffer_printf(
                &raw mut (*parser).buffer,
                b"<ignored>\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
    } else {
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"<ignored>\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    vkd3d_string_buffer_printf(
        &raw mut (*parser).buffer,
        b";\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
}
unsafe extern "C" fn fx_parse_fx_2_technique(mut parser: *mut fx_parser) {
    let mut technique: fx_technique_0 = fx_technique_0 {
        name: 0,
        annotation_count: 0,
        pass_count: 0,
    };
    let mut pass: fx_pass_0 = fx_pass_0 {
        name: 0,
        annotation_count: 0,
        assignment_count: 0,
    };
    if (*parser).failed {
        return;
    }
    fx_parser_read_u32s(
        parser,
        &raw mut technique as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<fx_technique_0>(),
    );
    parse_fx_print_indent(parser);
    fx_2_parse_string_literal(
        parser,
        technique.name,
        r#true != 0,
        b"technique \0".as_ptr() as *const ::core::ffi::c_char,
        b"\0".as_ptr() as *const ::core::ffi::c_char,
    );
    fx_parse_fx_2_annotations(parser, technique.annotation_count);
    vkd3d_string_buffer_printf(
        &raw mut (*parser).buffer,
        b"\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    parse_fx_print_indent(parser);
    vkd3d_string_buffer_printf(
        &raw mut (*parser).buffer,
        b"{\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    parse_fx_start_indent(parser);
    let mut i: uint32_t = 0 as uint32_t;
    while i < technique.pass_count {
        fx_parser_read_u32s(
            parser,
            &raw mut pass as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<fx_pass_0>(),
        );
        parse_fx_print_indent(parser);
        fx_2_parse_string_literal(
            parser,
            pass.name,
            r#true != 0,
            b"pass \0".as_ptr() as *const ::core::ffi::c_char,
            b"\0".as_ptr() as *const ::core::ffi::c_char,
        );
        fx_parse_fx_2_annotations(parser, pass.annotation_count);
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        parse_fx_print_indent(parser);
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"{\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        parse_fx_start_indent(parser);
        let mut j: uint32_t = 0 as uint32_t;
        while j < pass.assignment_count {
            let mut entry: fx_assignment = fx_assignment {
                id: 0,
                lhs_index: 0,
                r#type: 0,
                value: 0,
            };
            parse_fx_print_indent(parser);
            fx_parser_read_u32s(
                parser,
                &raw mut entry as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<fx_assignment>(),
            );
            fx_parse_fx_2_assignment(
                parser,
                hlsl_type_class::HLSL_CLASS_PASS,
                &raw mut entry,
            );
            j = j.wrapping_add(1);
        }
        parse_fx_end_indent(parser);
        parse_fx_print_indent(parser);
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"}\n\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        i = i.wrapping_add(1);
    }
    parse_fx_end_indent(parser);
    parse_fx_print_indent(parser);
    vkd3d_string_buffer_printf(
        &raw mut (*parser).buffer,
        b"}\n\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
}
unsafe extern "C" fn fx_2_parse_parameters(
    mut parser: *mut fx_parser,
    mut count: uint32_t,
) {
    let mut param: fx_2_parameter = fx_2_parameter {
        r#type: 0,
        value: 0,
        flags: 0,
        annotation_count: 0,
    };
    let mut i: uint32_t = 0 as uint32_t;
    while i < count {
        fx_parser_read_u32s(
            parser,
            &raw mut param as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<fx_2_parameter>(),
        );
        fx_parse_fx_2_parameter(parser, param.r#type);
        fx_parse_fx_2_annotations(parser, param.annotation_count);
        fx_parse_fx_2_initial_value(parser, param.r#type, param.value);
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b";\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        i = i.wrapping_add(1);
    }
    if count != 0 {
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
}
unsafe extern "C" fn fx_parse_shader_blob(
    mut parser: *mut fx_parser,
    mut source_type: vkd3d_shader_source_type,
    mut data: *const ::core::ffi::c_void,
    mut data_size: uint32_t,
) {
    let mut info: vkd3d_shader_compile_info = vkd3d_shader_compile_info {
        r#type: vkd3d_shader_structure_type(
            0 as ::core::ffi::c_int as ::core::ffi::c_uint,
        ),
        next: ::core::ptr::null::<::core::ffi::c_void>(),
        source: vkd3d_shader_code {
            code: ::core::ptr::null::<::core::ffi::c_void>(),
            size: 0,
        },
        source_type: vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_NONE,
        target_type: vkd3d_shader_target_type::VKD3D_SHADER_TARGET_NONE,
        options: ::core::ptr::null::<vkd3d_shader_compile_option>(),
        option_count: 0,
        log_level: vkd3d_shader_log_level::VKD3D_SHADER_LOG_NONE,
        source_name: ::core::ptr::null::<::core::ffi::c_char>(),
    };
    let mut output: vkd3d_shader_code = vkd3d_shader_code {
        code: ::core::ptr::null::<::core::ffi::c_void>(),
        size: 0,
    };
    let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut q: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut end: *const ::core::ffi::c_char = ::core::ptr::null::<::core::ffi::c_char>();
    let mut ret: ::core::ffi::c_int = 0;
    static mut options: [vkd3d_shader_compile_option; 1] = [
        vkd3d_shader_compile_option {
            name: vkd3d_shader_compile_option_name::VKD3D_SHADER_COMPILE_OPTION_API_VERSION,
            value: vkd3d_shader_api_version::VKD3D_SHADER_API_VERSION_2_1.0,
        },
    ];
    info.r#type = vkd3d_shader_structure_type::VKD3D_SHADER_STRUCTURE_TYPE_COMPILE_INFO;
    info.source.code = data;
    info.source.size = data_size as size_t;
    info.source_type = source_type;
    info.target_type = vkd3d_shader_target_type::VKD3D_SHADER_TARGET_D3D_ASM;
    info.options = &raw const options as *const vkd3d_shader_compile_option;
    info.option_count = ::core::mem::size_of::<[vkd3d_shader_compile_option; 1]>()
        .wrapping_div(::core::mem::size_of::<vkd3d_shader_compile_option>())
        as ::core::ffi::c_uint;
    info.log_level = vkd3d_shader_log_level::VKD3D_SHADER_LOG_INFO;
    ret = vkd3d_shader_compile(
        &raw mut info,
        &raw mut output,
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
    );
    if ret < 0 as ::core::ffi::c_int {
        fx_parser_error_(
            parser,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_FX_INVALID_DATA,
            b"fx_parse_shader_blob\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed to disassemble shader blob.\0".as_ptr()
                as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        return;
    }
    parse_fx_print_indent(parser);
    vkd3d_string_buffer_printf(
        &raw mut (*parser).buffer,
        b"asm {\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    parse_fx_start_indent(parser);
    end = (output.code as *const ::core::ffi::c_char).offset(output.size as isize);
    p = output.code as *const ::core::ffi::c_char;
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
        parse_fx_print_indent(parser);
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"%.*s\0".as_ptr() as *const ::core::ffi::c_char,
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
    parse_fx_end_indent(parser);
    parse_fx_print_indent(parser);
    vkd3d_string_buffer_printf(
        &raw mut (*parser).buffer,
        b"}\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    vkd3d_shader_free_shader_code(&raw mut output);
}
unsafe extern "C" fn fx_parse_fx_2_data_blob(mut parser: *mut fx_parser) {
    let mut id: uint32_t = 0;
    let mut size: uint32_t = 0;
    let mut data: *const ::core::ffi::c_void = ::core::ptr::null::<
        ::core::ffi::c_void,
    >();
    id = fx_parser_read_u32(parser);
    size = fx_parser_read_u32(parser);
    parse_fx_print_indent(parser);
    if id < (*parser).objects.count {
        let mut r#type: uint32_t = *(*parser).objects.types.offset(id as isize);
        match r#type {
            4 | 5 | 6 | 7 | 8 | 9 | 15 | 16 => {
                vkd3d_string_buffer_printf(
                    &raw mut (*parser).buffer,
                    b"%s object %u size %u bytes%s\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (fx_2_types[r#type as usize])
                                as *const ::core::ffi::c_void,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            integer: (id) as u32 as u64,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            integer: (size) as u32 as u64,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (if size != 0 {
                                b":\0".as_ptr() as *const ::core::ffi::c_char
                            } else {
                                b",\0".as_ptr() as *const ::core::ffi::c_char
                            }) as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                if size != 0 {
                    data = fx_parser_get_ptr(parser, size as size_t);
                    if r#type
                        == D3DXPARAMETER_TYPE::D3DXPT_STRING.0 as ::core::ffi::c_int
                            as uint32_t
                    {
                        parse_fx_start_indent(parser);
                        parse_fx_print_indent(parser);
                        fx_2_print_string_literal(
                            parser,
                            b"\"\0".as_ptr() as *const ::core::ffi::c_char,
                            data as *const ::core::ffi::c_char,
                            size,
                            b"\"\0".as_ptr() as *const ::core::ffi::c_char,
                        );
                        parse_fx_end_indent(parser);
                    } else if r#type
                        == D3DXPARAMETER_TYPE::D3DXPT_PIXELSHADER.0 as ::core::ffi::c_int
                            as uint32_t
                        || r#type
                            == D3DXPARAMETER_TYPE::D3DXPT_VERTEXSHADER.0
                                as ::core::ffi::c_int as uint32_t
                    {
                        fx_parse_shader_blob(
                            parser,
                            vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_D3D_BYTECODE,
                            data,
                            size,
                        );
                    }
                    vkd3d_string_buffer_printf(
                        &raw mut (*parser).buffer,
                        b"\n\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
            }
            _ => {
                vkd3d_string_buffer_printf(
                    &raw mut (*parser).buffer,
                    b"<type%u> object %u size %u bytes\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: (r#type) as u32 as u64,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            integer: (id) as u32 as u64,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            integer: (size) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
            }
        }
    } else {
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"object %u - out-of-range id\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (id) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    }
    fx_parser_skip(parser, align(size as uint64_t, 4 as size_t) as size_t);
}
unsafe extern "C" fn fx_parse_fx_2_array_selector(mut parser: *mut fx_parser) {
    let mut size: uint32_t = 0;
    let mut blob_size: uint32_t = 0 as uint32_t;
    let mut blob: *const ::core::ffi::c_void = ::core::ptr::null::<
        ::core::ffi::c_void,
    >();
    let mut end: *const uint8_t = ::core::ptr::null::<uint8_t>();
    size = fx_parser_read_u32(parser);
    end = (*parser).ptr.offset(size as isize);
    fx_2_parse_string_literal(
        parser,
        0 as uint32_t,
        r#false != 0,
        b"array \"\0".as_ptr() as *const ::core::ffi::c_char,
        b"\"\n\0".as_ptr() as *const ::core::ffi::c_char,
    );
    if (*parser).ptr <= end {
        blob_size = end.offset_from((*parser).ptr) as uint32_t;
        blob = fx_parser_get_ptr(parser, blob_size as size_t);
        fx_parser_skip(parser, blob_size as size_t);
    } else {
        fx_parser_error_(
            parser,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_FX_INVALID_DATA,
            b"fx_parse_fx_2_array_selector\0".as_ptr() as *const ::core::ffi::c_char,
            b"Malformed blob entry in the array selector.\0".as_ptr()
                as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    if !blob.is_null() {
        parse_fx_print_indent(parser);
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"selector blob size %u\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (blob_size) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        fx_2_parse_fxlvm_expression(parser, blob as *const uint32_t, blob_size);
    }
}
unsafe extern "C" fn fx_2_parse_code_blob(
    mut parser: *mut fx_parser,
    mut blob: *const uint32_t,
    mut size: uint32_t,
) {
    let mut tag: uint32_t = 0;
    if (size as usize) < ::core::mem::size_of::<uint32_t>() {
        return;
    }
    tag = *crate::required(blob);
    if tag == TAG_FX20 as uint32_t {
        fx_2_parse_fxlvm_expression(parser, blob, size);
        return;
    }
    tag >>= 16 as ::core::ffi::c_int;
    if tag == 0xfffe as uint32_t || tag == 0xffff as uint32_t {
        fx_parse_shader_blob(
            parser,
            vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_D3D_BYTECODE,
            blob as *const ::core::ffi::c_void,
            size,
        );
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        return;
    }
    fx_parser_error_(
        parser,
        vkd3d_shader_error::VKD3D_SHADER_ERROR_FX_INVALID_DATA,
        b"fx_2_parse_code_blob\0".as_ptr() as *const ::core::ffi::c_char,
        b"Unrecognized code blob type, tag 0x%08x.\0".as_ptr()
            as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: (*crate::required(blob)) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn fx_parse_fx_2_complex_state(mut parser: *mut fx_parser) {
    let mut state: C2Rust_Unnamed_10 = C2Rust_Unnamed_10 {
        technique: 0,
        index: 0,
        element: 0,
        state: 0,
        assignment_type: 0,
    };
    let mut data: *const uint32_t = ::core::ptr::null::<uint32_t>();
    let mut size: uint32_t = 0;
    fx_parser_read_u32s(
        parser,
        &raw mut state as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<C2Rust_Unnamed_10>(),
    );
    if state.technique == !(0 as uint32_t) {
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"parameter %u[%u], state %u =\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (state.index) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (state.element) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (state.state) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    } else {
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"technique %u, pass %u, state %u =\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (state.technique) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (state.index) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (state.state) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    }
    parse_fx_print_indent(parser);
    if state.assignment_type
        == fx_2_type_constants::FX_2_ASSIGNMENT_PARAMETER.0 as ::core::ffi::c_int
            as uint32_t
    {
        fx_2_parse_string_literal(
            parser,
            0 as uint32_t,
            r#false != 0,
            b"parameter \"\0".as_ptr() as *const ::core::ffi::c_char,
            b"\"\n\0".as_ptr() as *const ::core::ffi::c_char,
        );
    } else if state.assignment_type
        == fx_2_type_constants::FX_2_ASSIGNMENT_ARRAY_SELECTOR.0 as ::core::ffi::c_int
            as uint32_t
    {
        fx_parse_fx_2_array_selector(parser);
    } else if state.assignment_type
        == fx_2_type_constants::FX_2_ASSIGNMENT_CODE_BLOB.0 as ::core::ffi::c_int
            as uint32_t
    {
        size = fx_parser_read_u32(parser);
        data = fx_parser_get_ptr(parser, size as size_t) as *const uint32_t;
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"blob size %u\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (size) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        fx_2_parse_code_blob(parser, data, size);
        fx_parser_skip(parser, align(size as uint64_t, 4 as size_t) as size_t);
    } else {
        fx_parser_error_(
            parser,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_FX_INVALID_DATA,
            b"fx_parse_fx_2_complex_state\0".as_ptr() as *const ::core::ffi::c_char,
            b"Unknown state assignment type %u.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (state.assignment_type) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    };
}
unsafe extern "C" fn fx_2_parse(mut parser: *mut fx_parser) {
    let mut i: uint32_t = 0;
    let mut size: uint32_t = 0;
    let mut parameter_count: uint32_t = 0;
    let mut technique_count: uint32_t = 0;
    let mut blob_count: uint32_t = 0;
    let mut state_count: uint32_t = 0;
    fx_parser_skip(parser, ::core::mem::size_of::<uint32_t>());
    size = fx_parser_read_u32(parser);
    (*parser).unstructured.ptr = (*parser).ptr;
    (*parser).unstructured.end = (*parser).ptr.offset(size as isize);
    (*parser).unstructured.size = size;
    fx_parser_skip(parser, size as size_t);
    parameter_count = fx_parser_read_u32(parser);
    technique_count = fx_parser_read_u32(parser);
    fx_parser_read_u32(parser);
    (*parser).objects.count = fx_parser_read_u32(parser);
    (*parser).objects.types = calloc(
        (*parser).objects.count as size_t,
        ::core::mem::size_of::<uint32_t>(),
    ) as *mut uint32_t;
    if (*parser).objects.types.is_null() {
        fx_parser_error_(
            parser,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_FX_OUT_OF_MEMORY,
            b"fx_2_parse\0".as_ptr() as *const ::core::ffi::c_char,
            b"Out of memory.\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        return;
    }
    fx_2_parse_parameters(parser, parameter_count);
    i = 0 as uint32_t;
    while i < technique_count {
        fx_parse_fx_2_technique(parser);
        i = i.wrapping_add(1);
    }
    blob_count = fx_parser_read_u32(parser);
    state_count = fx_parser_read_u32(parser);
    vkd3d_string_buffer_printf(
        &raw mut (*parser).buffer,
        b"object data {\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    parse_fx_start_indent(parser);
    i = 0 as uint32_t;
    while i < blob_count {
        fx_parse_fx_2_data_blob(parser);
        i = i.wrapping_add(1);
    }
    parse_fx_end_indent(parser);
    vkd3d_string_buffer_printf(
        &raw mut (*parser).buffer,
        b"}\n\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    vkd3d_string_buffer_printf(
        &raw mut (*parser).buffer,
        b"state data {\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    parse_fx_start_indent(parser);
    i = 0 as uint32_t;
    while i < state_count {
        fx_parse_fx_2_complex_state(parser);
        i = i.wrapping_add(1);
    }
    parse_fx_end_indent(parser);
    vkd3d_string_buffer_printf(
        &raw mut (*parser).buffer,
        b"}\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
}
unsafe extern "C" fn fx_4_get_string(
    mut parser: *mut fx_parser,
    mut offset: uint32_t,
) -> *const ::core::ffi::c_char {
    let mut ptr: *const uint8_t = (*parser).unstructured.ptr;
    let mut end: *const uint8_t = (*parser).unstructured.end;
    if offset >= (*parser).unstructured.size {
        (*parser).failed = r#true != 0;
        return b"<invalid>\0".as_ptr() as *const ::core::ffi::c_char;
    }
    ptr = ptr.offset(offset as isize);
    while ptr < end && *ptr as ::core::ffi::c_int != 0 {
        ptr = ptr.offset(1);
    }
    if *ptr != 0 {
        (*parser).failed = r#true != 0;
        return b"<invalid>\0".as_ptr() as *const ::core::ffi::c_char;
    }
    return (*parser).unstructured.ptr.offset(offset as isize)
        as *const ::core::ffi::c_char;
}
unsafe extern "C" fn parse_fx_4_numeric_value(
    mut parser: *mut fx_parser,
    mut offset: uint32_t,
    mut r#type: *const fx_4_binary_type,
) {
    let mut base_type: ::core::ffi::c_uint = 0;
    let mut comp_count: ::core::ffi::c_uint = 0;
    let mut i: size_t = 0;
    base_type = ((*r#type).typeinfo
        >> fx_4_type_constants::FX_4_NUMERIC_BASE_TYPE_SHIFT.0 as ::core::ffi::c_int
        & 0xf as uint32_t) as ::core::ffi::c_uint;
    comp_count = ((*r#type).packed_size as usize)
        .wrapping_div(::core::mem::size_of::<uint32_t>()) as ::core::ffi::c_uint;
    i = 0 as size_t;
    while i < comp_count as size_t {
        let mut value: hlsl_constant_value_component = hlsl_constant_value_component {
            u: 0,
        };
        fx_parser_read_unstructured(
            parser,
            &raw mut value as *mut ::core::ffi::c_void,
            offset,
            ::core::mem::size_of::<uint32_t>(),
        );
        if base_type == fx_4_type_constants::FX_4_NUMERIC_TYPE_FLOAT.0 {
            vkd3d_string_buffer_print_f32(&raw mut (*parser).buffer, value.f);
        } else if base_type == fx_4_type_constants::FX_4_NUMERIC_TYPE_INT.0 {
            vkd3d_string_buffer_printf(
                &raw mut (*parser).buffer,
                b"%d\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (value.i) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        } else if base_type == fx_4_type_constants::FX_4_NUMERIC_TYPE_UINT.0 {
            vkd3d_string_buffer_printf(
                &raw mut (*parser).buffer,
                b"%u\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (value.u) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        } else if base_type == fx_4_type_constants::FX_4_NUMERIC_TYPE_BOOL.0 {
            vkd3d_string_buffer_printf(
                &raw mut (*parser).buffer,
                b"%s\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (if value.u != 0 {
                            b"true\0".as_ptr() as *const ::core::ffi::c_char
                        } else {
                            b"false\0".as_ptr() as *const ::core::ffi::c_char
                        }) as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        } else {
            vkd3d_string_buffer_printf(
                &raw mut (*parser).buffer,
                b"%#x\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (value.u) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
        if i < comp_count.wrapping_sub(1 as ::core::ffi::c_uint) as size_t {
            vkd3d_string_buffer_printf(
                &raw mut (*parser).buffer,
                b", \0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        offset = (offset as ::core::ffi::c_ulong)
            .wrapping_add(::core::mem::size_of::<uint32_t>() as ::core::ffi::c_ulong)
            as uint32_t;
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn fx_4_parse_string_initializer(
    mut parser: *mut fx_parser,
    mut offset: uint32_t,
) {
    let mut str: *const ::core::ffi::c_char = fx_4_get_string(parser, offset);
    vkd3d_string_buffer_printf(
        &raw mut (*parser).buffer,
        b"\"%s\"\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (str) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn fx_parse_fx_4_annotations(mut parser: *mut fx_parser) {
    let mut var: fx_4_annotation = fx_4_annotation {
        name: 0,
        r#type: 0,
    };
    let mut r#type: fx_4_binary_type = fx_4_binary_type {
        name: 0,
        class: 0,
        element_count: 0,
        unpacked_size: 0,
        stride: 0,
        packed_size: 0,
        typeinfo: 0,
    };
    let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut type_name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut count: uint32_t = 0;
    let mut i: uint32_t = 0;
    let mut value: uint32_t = 0;
    if (*parser).failed {
        return;
    }
    count = fx_parser_read_u32(parser);
    if count == 0 {
        return;
    }
    vkd3d_string_buffer_printf(
        &raw mut (*parser).buffer,
        b"\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    parse_fx_print_indent(parser);
    vkd3d_string_buffer_printf(
        &raw mut (*parser).buffer,
        b"<\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    parse_fx_start_indent(parser);
    i = 0 as uint32_t;
    while i < count {
        fx_parser_read_u32s(
            parser,
            &raw mut var as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<fx_4_annotation>(),
        );
        fx_parser_read_unstructured(
            parser,
            &raw mut r#type as *mut ::core::ffi::c_void,
            var.r#type,
            ::core::mem::size_of::<fx_4_binary_type>(),
        );
        name = fx_4_get_string(parser, var.name);
        type_name = fx_4_get_string(parser, r#type.name);
        parse_fx_print_indent(parser);
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"%s %s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (type_name) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (name) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        if r#type.element_count != 0 {
            vkd3d_string_buffer_printf(
                &raw mut (*parser).buffer,
                b"[%u]\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (r#type.element_count) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b" = \0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        if r#type.element_count != 0 {
            vkd3d_string_buffer_printf(
                &raw mut (*parser).buffer,
                b"{ \0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        if r#type.class
            == fx_4_type_constants::FX_4_TYPE_CLASS_NUMERIC.0 as ::core::ffi::c_int
                as uint32_t
        {
            value = fx_parser_read_u32(parser);
            parse_fx_4_numeric_value(parser, value, &raw mut r#type);
        } else if r#type.class
            == fx_4_type_constants::FX_4_TYPE_CLASS_OBJECT.0 as ::core::ffi::c_int
                as uint32_t
            && r#type.typeinfo
                == fx_4_type_constants::FX_4_OBJECT_TYPE_STRING.0 as ::core::ffi::c_int
                    as uint32_t
        {
            let mut element_count: uint32_t = if r#type.element_count >= 1 as uint32_t {
                r#type.element_count
            } else {
                1 as uint32_t
            };
            let mut j: uint32_t = 0 as uint32_t;
            while j < element_count {
                value = fx_parser_read_u32(parser);
                fx_4_parse_string_initializer(parser, value);
                if j < element_count.wrapping_sub(1 as uint32_t) {
                    vkd3d_string_buffer_printf(
                        &raw mut (*parser).buffer,
                        b", \0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
                j = j.wrapping_add(1);
            }
        } else {
            fx_parser_error_(
                parser,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_FX_INVALID_DATA,
                b"fx_parse_fx_4_annotations\0".as_ptr() as *const ::core::ffi::c_char,
                b"Only numeric and string types are supported in annotations.\0".as_ptr()
                    as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        if r#type.element_count != 0 {
            vkd3d_string_buffer_printf(
                &raw mut (*parser).buffer,
                b" }\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b";\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        i = i.wrapping_add(1);
    }
    parse_fx_end_indent(parser);
    parse_fx_print_indent(parser);
    vkd3d_string_buffer_printf(
        &raw mut (*parser).buffer,
        b">\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
}
unsafe extern "C" fn fx_parse_fx_4_numeric_variables(
    mut parser: *mut fx_parser,
    mut count: uint32_t,
) {
    let mut var: fx_4_numeric_variable = fx_4_numeric_variable {
        name: 0,
        r#type: 0,
        semantic: 0,
        offset: 0,
        value: 0,
        flags: 0,
    };
    let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut semantic: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut type_name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut r#type: fx_4_binary_type = fx_4_binary_type {
        name: 0,
        class: 0,
        element_count: 0,
        unpacked_size: 0,
        stride: 0,
        packed_size: 0,
        typeinfo: 0,
    };
    let mut i: uint32_t = 0;
    i = 0 as uint32_t;
    while i < count {
        fx_parser_read_u32s(
            parser,
            &raw mut var as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<fx_4_numeric_variable>(),
        );
        fx_parser_read_unstructured(
            parser,
            &raw mut r#type as *mut ::core::ffi::c_void,
            var.r#type,
            ::core::mem::size_of::<fx_4_binary_type>(),
        );
        name = fx_4_get_string(parser, var.name);
        type_name = fx_4_get_string(parser, r#type.name);
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"    %s %s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (type_name) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (name) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        if r#type.element_count != 0 {
            vkd3d_string_buffer_printf(
                &raw mut (*parser).buffer,
                b"[%u]\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (r#type.element_count) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
        if var.semantic != 0 {
            semantic = fx_4_get_string(parser, var.semantic);
            vkd3d_string_buffer_printf(
                &raw mut (*parser).buffer,
                b" : %s\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (semantic) as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
        if var.flags
            & fx_4_type_constants::FX_4_HAS_EXPLICIT_BIND_POINT.0 as ::core::ffi::c_int
                as uint32_t != 0
        {
            vkd3d_string_buffer_printf(
                &raw mut (*parser).buffer,
                b" : packoffset(c%u.%c)\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (var.offset.wrapping_div(16 as uint32_t)) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (::core::mem::transmute::<
                            [u8; 5],
                            [::core::ffi::c_char; 5],
                        >(
                            *b"xyzw\0",
                        )[var
                            .offset
                            .wrapping_rem(16 as uint32_t)
                            .wrapping_div(4 as uint32_t) as usize] as ::core::ffi::c_int)
                            as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
        fx_parse_fx_4_annotations(parser);
        if var.value != 0 {
            vkd3d_string_buffer_printf(
                &raw mut (*parser).buffer,
                b" = { \0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            parse_fx_4_numeric_value(parser, var.value, &raw mut r#type);
            vkd3d_string_buffer_printf(
                &raw mut (*parser).buffer,
                b" }\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b";    // Offset: %u, size %u.\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (var.offset) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (r#type.unpacked_size) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn fx_parse_buffers(mut parser: *mut fx_parser) {
    let mut buffer: fx_buffer = fx_buffer {
        name: 0,
        size: 0,
        flags: 0,
        count: 0,
        bind_point: 0,
    };
    let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut i: uint32_t = 0;
    if (*parser).failed {
        return;
    }
    i = 0 as uint32_t;
    while i < (*parser).buffer_count {
        fx_parser_read_u32s(
            parser,
            &raw mut buffer as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<fx_buffer>(),
        );
        name = fx_4_get_string(parser, buffer.name);
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"cbuffer %s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (name) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        if buffer.bind_point != !(0 as uint32_t) {
            vkd3d_string_buffer_printf(
                &raw mut (*parser).buffer,
                b" : register(b%u)\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (buffer.bind_point) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
        fx_parse_fx_4_annotations(parser);
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"\n{\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        parse_fx_start_indent(parser);
        fx_parse_fx_4_numeric_variables(parser, buffer.count);
        parse_fx_end_indent(parser);
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"}\n\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn fx_4_parse_shader_blob(
    mut parser: *mut fx_parser,
    mut object_type: ::core::ffi::c_uint,
    mut shader: *const fx_5_shader,
) {
    let mut data: *const ::core::ffi::c_void = ::core::ptr::null::<
        ::core::ffi::c_void,
    >();
    let mut data_size: uint32_t = 0;
    if (*shader).offset == 0 {
        parse_fx_print_indent(parser);
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"NULL\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        return;
    }
    fx_parser_read_unstructured(
        parser,
        &raw mut data_size as *mut ::core::ffi::c_void,
        (*shader).offset,
        ::core::mem::size_of::<uint32_t>(),
    );
    if data_size != 0 {
        data = fx_parser_get_unstructured_ptr(
            parser,
            (*shader).offset.wrapping_add(4 as uint32_t),
            data_size as size_t,
        );
    }
    if data.is_null() {
        return;
    }
    fx_parse_shader_blob(
        parser,
        vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_DXBC_TPF,
        data,
        data_size,
    );
    if object_type == fx_4_type_constants::FX_4_OBJECT_TYPE_GEOMETRY_SHADER_SO.0
        && (*shader).sodecl[0usize] != 0
    {
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"\n/* Stream output declaration: \"%s\" */\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (fx_4_get_string(parser, (*shader).sodecl[0usize]))
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    } else if object_type == fx_4_type_constants::FX_5_OBJECT_TYPE_GEOMETRY_SHADER.0 {
        let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
        while (i as usize)
            < ::core::mem::size_of::<[uint32_t; 4]>()
                .wrapping_div(::core::mem::size_of::<uint32_t>())
        {
            if (*shader).sodecl[i as usize] != 0 {
                vkd3d_string_buffer_printf(
                    &raw mut (*parser).buffer,
                    b"\n/* Stream output %u declaration: \"%s\" */\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: (i) as u32 as u64,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (fx_4_get_string(
                                parser,
                                (*shader).sodecl[i as usize],
                            )) as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
            }
            i = i.wrapping_add(1);
        }
        if (*shader).sodecl_count != 0 {
            vkd3d_string_buffer_printf(
                &raw mut (*parser).buffer,
                b"\n/* Rasterized stream %u */\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*shader).rast_stream) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
    }
}
unsafe extern "C" fn fx_4_parse_shader_initializer(
    mut parser: *mut fx_parser,
    mut object_type: ::core::ffi::c_uint,
) {
    let mut shader: fx_5_shader = fx_5_shader {
        offset: 0 as uint32_t,
        sodecl: [0; 4],
        sodecl_count: 0,
        rast_stream: 0,
        iface_bindings_count: 0,
        iface_bindings: 0,
    };
    match object_type {
        5 | 6 | 7 => {
            shader.offset = fx_parser_read_u32(parser);
        }
        8 => {
            shader.offset = fx_parser_read_u32(parser);
            shader.sodecl[0usize] = fx_parser_read_u32(parser);
        }
        27 | 28 | 29 | 30 => {
            fx_parser_read_u32s(
                parser,
                &raw mut shader as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<fx_5_shader>(),
            );
        }
        _ => {
            (*parser).failed = r#true != 0;
            return;
        }
    }
    fx_4_parse_shader_blob(parser, object_type, &raw mut shader);
}
unsafe extern "C" fn fx_4_object_has_initializer(
    mut r#type: *const fx_4_binary_type,
) -> bool {
    match (*r#type).typeinfo {
        1 | 2 | 3 | 4 | 21 | 5 | 6 | 7 | 8 | 27 | 28 | 29 | 30 => return r#true != 0,
        _ => return r#false != 0,
    };
}
unsafe extern "C" fn fx_4_state_id_compare(
    mut a: *const ::core::ffi::c_void,
    mut b: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut state: *const fx_state = b as *const fx_state;
    let mut id: ::core::ffi::c_int = *(a as *mut ::core::ffi::c_int);
    return (id as uint32_t).wrapping_sub((*state).id) as ::core::ffi::c_int;
}
static mut fxlc_opcodes: [C2Rust_Unnamed_6; 54] = [
    C2Rust_Unnamed_6 {
        opcode: 0x100 as uint32_t,
        name: b"mov\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x101 as uint32_t,
        name: b"neg\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x103 as uint32_t,
        name: b"rcp\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x104 as uint32_t,
        name: b"frc\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x105 as uint32_t,
        name: b"exp\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x106 as uint32_t,
        name: b"log\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x107 as uint32_t,
        name: b"rsq\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x108 as uint32_t,
        name: b"sin\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x109 as uint32_t,
        name: b"cos\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x10a as uint32_t,
        name: b"asin\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x10b as uint32_t,
        name: b"acos\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x10c as uint32_t,
        name: b"atan\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x112 as uint32_t,
        name: b"sqrt\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x120 as uint32_t,
        name: b"ineg\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x121 as uint32_t,
        name: b"not\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x130 as uint32_t,
        name: b"itof\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x131 as uint32_t,
        name: b"utof\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x133 as uint32_t,
        name: b"ftou\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x137 as uint32_t,
        name: b"ftob\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x139 as uint32_t,
        name: b"floor\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x13a as uint32_t,
        name: b"ceil\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x200 as uint32_t,
        name: b"min\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x201 as uint32_t,
        name: b"max\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x202 as uint32_t,
        name: b"lt\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x203 as uint32_t,
        name: b"ge\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x204 as uint32_t,
        name: b"add\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x205 as uint32_t,
        name: b"mul\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x206 as uint32_t,
        name: b"atan2\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x208 as uint32_t,
        name: b"div\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x210 as uint32_t,
        name: b"bilt\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x211 as uint32_t,
        name: b"bige\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x212 as uint32_t,
        name: b"bieq\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x213 as uint32_t,
        name: b"bine\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x214 as uint32_t,
        name: b"buge\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x215 as uint32_t,
        name: b"bult\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x216 as uint32_t,
        name: b"iadd\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x219 as uint32_t,
        name: b"imul\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x21a as uint32_t,
        name: b"udiv\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x21b as uint32_t,
        name: b"umod\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x21d as uint32_t,
        name: b"imin\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x21e as uint32_t,
        name: b"imax\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x21f as uint32_t,
        name: b"umin\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x220 as uint32_t,
        name: b"umax\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x230 as uint32_t,
        name: b"and\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x231 as uint32_t,
        name: b"or\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x233 as uint32_t,
        name: b"xor\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x234 as uint32_t,
        name: b"ishl\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x235 as uint32_t,
        name: b"ishr\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x236 as uint32_t,
        name: b"ushr\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x301 as uint32_t,
        name: b"movc\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x500 as uint32_t,
        name: b"dot\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x502 as uint32_t,
        name: b"noise\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x70e as uint32_t,
        name: b"d3ds_dotswiz\0".as_ptr() as *const ::core::ffi::c_char,
    },
    C2Rust_Unnamed_6 {
        opcode: 0x711 as uint32_t,
        name: b"d3ds_noiseswiz\0".as_ptr() as *const ::core::ffi::c_char,
    },
];
unsafe extern "C" fn get_fxlc_opcode_name(
    mut opcode: uint32_t,
) -> *const ::core::ffi::c_char {
    let mut i: size_t = 0;
    i = 0 as size_t;
    while i
        < ::core::mem::size_of::<[C2Rust_Unnamed_6; 54]>()
            .wrapping_div(::core::mem::size_of::<C2Rust_Unnamed_6>())
    {
        if fxlc_opcodes[i].opcode == opcode {
            return fxlc_opcodes[i].name;
        }
        i = i.wrapping_add(1);
    }
    return b"<unrecognized>\0".as_ptr() as *const ::core::ffi::c_char;
}
unsafe extern "C" fn fxlvm_read_u32(mut code: *mut fxlvm_code) -> uint32_t {
    if (*code).pos >= (*code).size {
        (*code).failed = r#true != 0;
        return 0 as uint32_t;
    }
    let c2rust_fresh3 = (*code).pos;
    (*code).pos = (*code).pos.wrapping_add(1);
    return *(*code).code.offset(c2rust_fresh3 as isize);
}
unsafe extern "C" fn fxlvm_skip(mut code: *mut fxlvm_code, mut count: size_t) -> bool {
    if (*code).size.wrapping_sub((*code).pos) < count {
        (*code).pos = (*code).size;
        (*code).failed = r#true != 0;
        return r#false != 0;
    }
    (*code).pos = (*code).pos.wrapping_add(count);
    return r#true != 0;
}
unsafe extern "C" fn fxlvm_read_argument(mut code: *mut fxlvm_code) -> *const fxlc_arg {
    let mut ptr: *const ::core::ffi::c_void = (*code).code.offset((*code).pos as isize)
        as *const ::core::ffi::c_void;
    let mut indices: size_t = 0;
    indices = fxlvm_read_u32(code).wrapping_add(1 as uint32_t) as size_t;
    return (if fxlvm_skip(code, indices.wrapping_mul(2 as size_t)) as ::core::ffi::c_int
        != 0
    {
        ptr
    } else {
        ::core::ptr::null::<::core::ffi::c_void>()
    }) as *const fxlc_arg;
}
unsafe extern "C" fn find_d3dbc_section(
    mut ptr: *const uint32_t,
    mut count: uint32_t,
    mut tag: uint32_t,
    mut size: *mut uint32_t,
) -> *const uint32_t {
    if count == 0 {
        return ::core::ptr::null::<uint32_t>();
    }
    ptr = ptr.offset(1);
    count = count.wrapping_sub(1);
    while count > 2 as uint32_t && *ptr & 0xffff as uint32_t == 0xfffe as uint32_t {
        let mut section_size: ::core::ffi::c_uint = 0;
        section_size = (*ptr >> 16 as ::core::ffi::c_int) as ::core::ffi::c_uint;
        if section_size == 0
            || (section_size as uint32_t).wrapping_add(1 as uint32_t) > count
        {
            break;
        }
        if *ptr.offset(1 as ::core::ffi::c_int as isize) == tag {
            *size = section_size as uint32_t;
            return ptr.offset(2 as ::core::ffi::c_int as isize);
        }
        count = (count as ::core::ffi::c_uint)
            .wrapping_sub(section_size.wrapping_add(1 as ::core::ffi::c_uint))
            as uint32_t;
        ptr = ptr.offset(section_size.wrapping_add(1 as ::core::ffi::c_uint) as isize);
    }
    return ::core::ptr::null::<uint32_t>();
}
unsafe extern "C" fn fx_parse_print_swizzle(
    mut parser: *mut fx_parser,
    mut code: *const fxlvm_code,
    mut addr: ::core::ffi::c_uint,
) {
    let mut comp_count: ::core::ffi::c_uint = if (*code).scalar as ::core::ffi::c_int
        != 0
    {
        1 as ::core::ffi::c_uint
    } else {
        (*code).comp_count
    };
    static mut comp: [::core::ffi::c_char; 5] = unsafe {
        ::core::mem::transmute::<[u8; 5], [::core::ffi::c_char; 5]>(*b"xyzw\0")
    };
    if comp_count < 4 as ::core::ffi::c_uint {
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b".%.*s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (comp_count) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: ((&raw const comp as *const ::core::ffi::c_char)
                        .offset(addr.wrapping_rem(4 as ::core::ffi::c_uint) as isize))
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
}
unsafe extern "C" fn fx_print_fxlc_register(
    mut parser: *mut fx_parser,
    mut reg: *const fxlc_register,
    mut code: *mut fxlvm_code,
) {
    static mut table_names: [*const ::core::ffi::c_char; 8] = [
        ::core::ptr::null::<::core::ffi::c_char>(),
        b"imm\0".as_ptr() as *const ::core::ffi::c_char,
        b"c\0".as_ptr() as *const ::core::ffi::c_char,
        b"i\0".as_ptr() as *const ::core::ffi::c_char,
        b"expr\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
        ::core::ptr::null::<::core::ffi::c_char>(),
        b"r\0".as_ptr() as *const ::core::ffi::c_char,
    ];
    let mut reg_index: uint32_t = (*reg).address.wrapping_div(4 as uint32_t);
    if (*parser).source_type.0 == vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_TX.0
        && ((*reg).r#type
            == fxlvm_constants::FX_FXLC_REG_INPUT.0 as ::core::ffi::c_int as uint32_t
            || (*reg).r#type
                == fxlvm_constants::FX_FXLC_REG_OUTPUT.0 as ::core::ffi::c_int
                    as uint32_t)
    {
        if (*reg).r#type
            == fxlvm_constants::FX_FXLC_REG_INPUT.0 as ::core::ffi::c_int as uint32_t
        {
            if reg_index == 0 as uint32_t {
                vkd3d_string_buffer_printf(
                    &raw mut (*parser).buffer,
                    b"vPos\0".as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
            } else if reg_index == 1 as uint32_t {
                vkd3d_string_buffer_printf(
                    &raw mut (*parser).buffer,
                    b"vPSize\0".as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
            }
        } else {
            vkd3d_string_buffer_printf(
                &raw mut (*parser).buffer,
                b"oC%u\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (reg_index) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
    } else {
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"%s%u\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (table_names[(*reg).r#type as usize])
                        as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (reg_index) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    };
}
unsafe extern "C" fn find_register_entry(
    mut code: *const fxlvm_code,
    mut register_index: uint32_t,
) -> *const fx_4_ctab_entry {
    if (*code).ctab.is_null() {
        return ::core::ptr::null::<fx_4_ctab_entry>();
    }
    let mut i: size_t = 0 as size_t;
    while i < (*code).ctab_count as size_t {
        let mut entry: *const fx_4_ctab_entry = (*code).constants.offset(i as isize);
        if register_index >= (*entry).register_index as uint32_t {
            if register_index
                < ((*entry).register_index as ::core::ffi::c_int
                    + (*entry).register_count as ::core::ffi::c_int) as uint32_t
            {
                return entry;
            }
        }
        i = i.wrapping_add(1);
    }
    return ::core::ptr::null::<fx_4_ctab_entry>();
}
unsafe extern "C" fn fx_print_fxlc_literal(
    mut parser: *mut fx_parser,
    mut address: uint32_t,
    mut code: *mut fxlvm_code,
) {
    if (*parser).version.major >= 4 as ::core::ffi::c_uint {
        vkd3d_string_buffer_print_f32(
            &raw mut (*parser).buffer,
            *(*code).cli._4.offset(address as isize),
        );
    } else {
        vkd3d_string_buffer_print_f64(
            &raw mut (*parser).buffer,
            *(*code).cli._8.offset(address as isize),
        );
    };
}
unsafe extern "C" fn fx_print_fxlc_argument(
    mut parser: *mut fx_parser,
    mut arg: *const fxlc_arg,
    mut code: *mut fxlvm_code,
) {
    let mut pending_brace: bool = r#false != 0;
    let mut index_level: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut i: size_t = 0 as size_t;
    while i <= (*crate::required(arg)).index_count as size_t {
        let mut reg: *const fxlc_register = (&raw const (*crate::required(arg)).registers
            as *const fxlc_register)
            .offset(((*crate::required(arg)).index_count as size_t).wrapping_sub(i) as isize);
        if (*reg).r#type
            > fxlvm_constants::FX_FXLC_REG_MAX.0 as ::core::ffi::c_int as uint32_t
        {
            fx_parser_error_(
                parser,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_FX_INVALID_DATA,
                b"fx_print_fxlc_argument\0".as_ptr() as *const ::core::ffi::c_char,
                b"Unexpected register type %u.\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*reg).r#type) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            return;
        }
        let c2rust_fresh2 = index_level;
        index_level = index_level.wrapping_add(1);
        if c2rust_fresh2 != 0 {
            vkd3d_string_buffer_printf(
                &raw mut (*parser).buffer,
                if pending_brace as ::core::ffi::c_int != 0 {
                    b" + \0".as_ptr() as *const ::core::ffi::c_char
                } else {
                    b"[\0".as_ptr() as *const ::core::ffi::c_char
                },
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            pending_brace = r#false != 0;
        }
        match (*reg).r#type {
            1 => {
                let mut count: uint32_t = if (*code).scalar as ::core::ffi::c_int != 0 {
                    1 as uint32_t
                } else {
                    (*code).comp_count as uint32_t
                };
                if (*reg).address >= (*code).cli_count
                    || count > (*code).cli_count.wrapping_sub((*reg).address)
                {
                    vkd3d_string_buffer_printf(
                        &raw mut (*parser).buffer,
                        b"(<out-of-bounds>)\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                    (*parser).failed = r#true != 0;
                } else {
                    vkd3d_string_buffer_printf(
                        &raw mut (*parser).buffer,
                        b"(\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                    fx_print_fxlc_literal(parser, (*reg).address, code);
                    let mut j: ::core::ffi::c_uint = 1 as ::core::ffi::c_uint;
                    while j < (*code).comp_count {
                        vkd3d_string_buffer_printf(
                            &raw mut (*parser).buffer,
                            b", \0".as_ptr() as *const ::core::ffi::c_char,
                            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                        );
                        fx_print_fxlc_literal(
                            parser,
                            (*reg)
                                .address
                                .wrapping_add(
                                    if (*code).scalar as ::core::ffi::c_int != 0 {
                                        0 as uint32_t
                                    } else {
                                        j as uint32_t
                                    },
                                ),
                            code,
                        );
                        j = j.wrapping_add(1);
                    }
                    vkd3d_string_buffer_printf(
                        &raw mut (*parser).buffer,
                        b")\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
            }
            2 => {
                let mut register_index: uint32_t = (*reg)
                    .address
                    .wrapping_div(4 as uint32_t);
                let mut entry: *const fx_4_ctab_entry = ::core::ptr::null::<
                    fx_4_ctab_entry,
                >();
                entry = find_register_entry(code, register_index);
                if entry.is_null() {
                    vkd3d_string_buffer_printf(
                        &raw mut (*parser).buffer,
                        b"c%u\0".as_ptr() as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                integer: (register_index) as u32 as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                } else {
                    vkd3d_string_buffer_printf(
                        &raw mut (*parser).buffer,
                        b"%s\0".as_ptr() as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                pointer: ((*code).ctab.offset((*crate::required(entry)).name as isize))
                                    as *const ::core::ffi::c_void,
                            },
                        ]
                            .as_ptr(),
                    );
                    register_index = register_index
                        .wrapping_sub((*crate::required(entry)).register_index as uint32_t);
                    if register_index != 0 {
                        vkd3d_string_buffer_printf(
                            &raw mut (*parser).buffer,
                            b"[%d\0".as_ptr() as *const ::core::ffi::c_char,
                            [
                                crate::c2rust_stable_varargs::Slot {
                                    integer: (register_index) as u32 as u64,
                                },
                            ]
                                .as_ptr(),
                        );
                        pending_brace = r#true != 0;
                    }
                }
            }
            4 => {
                vkd3d_string_buffer_printf(
                    &raw mut (*parser).buffer,
                    b"expr\0".as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
            }
            3 | 7 => {
                fx_print_fxlc_register(parser, reg, code);
            }
            _ => {
                vkd3d_string_buffer_printf(
                    &raw mut (*parser).buffer,
                    b"<unknown register %u>\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*reg).r#type) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
            }
        }
        i = i.wrapping_add(1);
    }
    let mut i_0: size_t = 0 as size_t;
    while i_0 <= (*crate::required(arg)).index_count as size_t {
        let mut reg_0: *const fxlc_register = (&raw const (*crate::required(arg)).registers
            as *const fxlc_register)
            .offset(i_0 as isize);
        if pending_brace {
            vkd3d_string_buffer_printf(
                &raw mut (*parser).buffer,
                b"]\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            pending_brace = r#false != 0;
        }
        's_219: {
            match (*reg_0).r#type {
                1 => {
                    break 's_219;
                }
                2 => {
                    let mut entry_0: *const fx_4_ctab_entry = ::core::ptr::null::<
                        fx_4_ctab_entry,
                    >();
                    entry_0 = find_register_entry(
                        code,
                        (*reg_0).address.wrapping_div(4 as uint32_t),
                    );
                    if !entry_0.is_null() {
                        fx_parse_print_swizzle(
                            parser,
                            code,
                            ((*reg_0).address as ::core::ffi::c_uint)
                                .wrapping_sub(
                                    ((*crate::required(entry_0)).register_index as ::core::ffi::c_int
                                        * 4 as ::core::ffi::c_int) as ::core::ffi::c_uint,
                                ),
                        );
                        break 's_219;
                    }
                }
                _ => {}
            }
            fx_parse_print_swizzle(
                parser,
                code,
                (*reg_0).address as ::core::ffi::c_uint,
            );
        }
        index_level = index_level.wrapping_sub(1);
        if index_level != 0 {
            vkd3d_string_buffer_printf(
                &raw mut (*parser).buffer,
                b"]\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            pending_brace = r#false != 0;
        }
        i_0 = i_0.wrapping_add(1);
    }
}
unsafe extern "C" fn fx_parse_fxlvm_expression(
    mut parser: *mut fx_parser,
    mut code: *mut fxlvm_code,
) {
    let mut args: [*const fxlc_arg; 9] = [::core::ptr::null::<fxlc_arg>(); 9];
    let mut ins_count: uint32_t = 0;
    let mut i: size_t = 0;
    let mut j: size_t = 0;
    parse_fx_start_indent(parser);
    if (*parser).source_type.0 == vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_TX.0 {
        parse_fx_print_indent(parser);
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"tx_1_0\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
    ins_count = fxlvm_read_u32(code);
    i = 0 as size_t;
    while i < ins_count as size_t {
        let mut instr: uint32_t = 0;
        let mut opcode: uint32_t = 0;
        let mut src_count: uint32_t = 0;
        instr = fxlvm_read_u32(code);
        src_count = fxlvm_read_u32(code);
        if src_count as usize
            >= ::core::mem::size_of::<[*const fxlc_arg; 9]>()
                .wrapping_div(::core::mem::size_of::<*const fxlc_arg>())
        {
            fx_parser_error_(
                parser,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_FX_INVALID_DATA,
                b"fx_parse_fxlvm_expression\0".as_ptr() as *const ::core::ffi::c_char,
                b"Unexpected instruction source count %u.\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (src_count) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            break;
        } else {
            j = 0 as size_t;
            while j <= src_count as size_t {
                args[j] = fxlvm_read_argument(code);
                j = j.wrapping_add(1);
            }
            opcode = instr
                >> fxlvm_constants::FX_FXLC_OPCODE_SHIFT.0 as ::core::ffi::c_int
                & fxlvm_constants::FX_FXLC_OPCODE_MASK.0 as ::core::ffi::c_int
                    as uint32_t;
            (*code).comp_count = (instr
                & fxlvm_constants::FX_FXLC_COMP_COUNT_MASK.0 as ::core::ffi::c_int
                    as uint32_t) as ::core::ffi::c_uint;
            parse_fx_print_indent(parser);
            vkd3d_string_buffer_printf(
                &raw mut (*parser).buffer,
                b"%s \0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (get_fxlc_opcode_name(opcode))
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
            (*code).scalar = r#false != 0;
            fx_print_fxlc_argument(parser, args[src_count as usize], code);
            vkd3d_string_buffer_printf(
                &raw mut (*parser).buffer,
                b", \0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            j = 0 as size_t;
            while j < src_count as size_t {
                (*code).scalar = j == 0 as size_t
                    && instr & fxlvm_constants::FX_FXLC_IS_SCALAR_MASK.0 as uint32_t
                        != 0;
                fx_print_fxlc_argument(parser, args[j], code);
                if j < src_count.wrapping_sub(1 as uint32_t) as size_t {
                    vkd3d_string_buffer_printf(
                        &raw mut (*parser).buffer,
                        b", \0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
                j = j.wrapping_add(1);
            }
            vkd3d_string_buffer_printf(
                &raw mut (*parser).buffer,
                b"\n\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            i = i.wrapping_add(1);
        }
    }
    parse_fx_end_indent(parser);
}
unsafe extern "C" fn fx_2_parse_fxlvm_expression(
    mut parser: *mut fx_parser,
    mut blob: *const uint32_t,
    mut size: uint32_t,
) {
    let mut count: uint32_t = (size as usize)
        .wrapping_div(::core::mem::size_of::<uint32_t>()) as uint32_t;
    let mut code: fxlvm_code = fxlvm_code {
        code: ::core::ptr::null::<uint32_t>(),
        pos: 0,
        size: 0,
        failed: false,
        cli: C2Rust_Unnamed_5 {
            _4: ::core::ptr::null::<::core::ffi::c_float>(),
        },
        cli_count: 0,
        constants: ::core::ptr::null::<fx_4_ctab_entry>(),
        ctab_offset: 0,
        ctab_count: 0,
        ctab: ::core::ptr::null::<::core::ffi::c_char>(),
        comp_count: 0,
        scalar: false,
    };
    let mut section_size: uint32_t = 0;
    let mut data: *const uint32_t = ::core::ptr::null::<uint32_t>();
    if blob.is_null() {
        return;
    }
    data = find_d3dbc_section(blob, count, TAG_CLIT, &raw mut section_size);
    if !data.is_null() {
        let c2rust_fresh4 = data;
        data = data.offset(1);
        code.cli_count = *crate::required(c2rust_fresh4);
        code.cli._8 = data as *const ::core::ffi::c_double;
    }
    code.code = find_d3dbc_section(blob, count, TAG_FXLC, &raw mut count);
    code.size = count as size_t;
    if code.code.is_null() {
        fx_parser_error_(
            parser,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_FX_INVALID_DATA,
            b"fx_2_parse_fxlvm_expression\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed to locate expression code section.\0".as_ptr()
                as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        return;
    }
    fx_parse_fxlvm_expression(parser, &raw mut code);
}
unsafe extern "C" fn fx_4_parse_fxlvm_expression(
    mut parser: *mut fx_parser,
    mut offset: uint32_t,
) {
    let mut section: *mut vkd3d_shader_dxbc_section_desc = ::core::ptr::null_mut::<
        vkd3d_shader_dxbc_section_desc,
    >();
    let mut fxlc: vkd3d_shader_dxbc_section_desc = vkd3d_shader_dxbc_section_desc {
        tag: 0,
        data: vkd3d_shader_code {
            code: ::core::ptr::null::<::core::ffi::c_void>(),
            size: 0,
        },
    };
    let mut cli4: vkd3d_shader_dxbc_section_desc = vkd3d_shader_dxbc_section_desc {
        tag: 0,
        data: vkd3d_shader_code {
            code: ::core::ptr::null::<::core::ffi::c_void>(),
            size: 0,
        },
    };
    let mut ctab: vkd3d_shader_dxbc_section_desc = vkd3d_shader_dxbc_section_desc {
        tag: 0,
        data: vkd3d_shader_code {
            code: ::core::ptr::null::<::core::ffi::c_void>(),
            size: 0,
        },
    };
    let mut dxbc_desc: vkd3d_shader_dxbc_desc = vkd3d_shader_dxbc_desc {
        tag: 0,
        checksum: [0; 4],
        version: 0,
        size: 0,
        section_count: 0,
        sections: ::core::ptr::null_mut::<vkd3d_shader_dxbc_section_desc>(),
    };
    let mut code: fxlvm_code = fxlvm_code {
        code: ::core::ptr::null::<uint32_t>(),
        pos: 0,
        size: 0,
        failed: false,
        cli: C2Rust_Unnamed_5 {
            _4: ::core::ptr::null::<::core::ffi::c_float>(),
        },
        cli_count: 0,
        constants: ::core::ptr::null::<fx_4_ctab_entry>(),
        ctab_offset: 0,
        ctab_count: 0,
        ctab: ::core::ptr::null::<::core::ffi::c_char>(),
        comp_count: 0,
        scalar: false,
    };
    let mut dxbc: vkd3d_shader_code = vkd3d_shader_code {
        code: ::core::ptr::null::<::core::ffi::c_void>(),
        size: 0,
    };
    let mut size: uint32_t = 0;
    let mut i: size_t = 0;
    offset = fx_parser_read_unstructured(
        parser,
        &raw mut size as *mut ::core::ffi::c_void,
        offset,
        ::core::mem::size_of::<uint32_t>(),
    );
    dxbc.size = size as size_t;
    dxbc.code = fx_parser_get_unstructured_ptr(parser, offset, size as size_t);
    if dxbc.code.is_null() {
        return;
    }
    if vkd3d_shader_parse_dxbc(
        &raw mut dxbc,
        0 as uint32_t,
        &raw mut dxbc_desc,
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
    ) < 0 as ::core::ffi::c_int
    {
        (*parser).failed = r#true != 0;
        return;
    }
    memset(
        &raw mut fxlc as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<vkd3d_shader_dxbc_section_desc>(),
    );
    memset(
        &raw mut cli4 as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<vkd3d_shader_dxbc_section_desc>(),
    );
    memset(
        &raw mut ctab as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<vkd3d_shader_dxbc_section_desc>(),
    );
    i = 0 as size_t;
    while i < dxbc_desc.section_count {
        section = dxbc_desc.sections.offset(i as isize);
        if (*section).tag == TAG_FXLC {
            fxlc = *section;
        } else if (*section).tag == TAG_CLI4 {
            cli4 = *section;
        } else if (*section).tag == TAG_CTAB {
            ctab = *section;
        }
        i = i.wrapping_add(1);
    }
    vkd3d_shader_free_dxbc(&raw mut dxbc_desc);
    if !cli4.data.code.is_null() {
        let mut cli4_offset: uint32_t = (offset as size_t)
            .wrapping_add(cli4.data.code.expose_provenance() as size_t)
            .wrapping_sub(dxbc.code.expose_provenance() as size_t) as uint32_t;
        fx_parser_read_unstructured(
            parser,
            &raw mut code.cli_count as *mut ::core::ffi::c_void,
            cli4_offset,
            ::core::mem::size_of::<uint32_t>(),
        );
        code.cli._4 = fx_parser_get_unstructured_ptr(
            parser,
            cli4_offset.wrapping_add(4 as uint32_t),
            (code.cli_count as size_t)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_float>()),
        ) as *const ::core::ffi::c_float;
    }
    if !ctab.data.code.is_null() {
        let mut ctab_offset: uint32_t = (offset as size_t)
            .wrapping_add(ctab.data.code.expose_provenance() as size_t)
            .wrapping_sub(dxbc.code.expose_provenance() as size_t) as uint32_t;
        let mut consts_offset: uint32_t = 0;
        fx_parser_read_unstructured(
            parser,
            &raw mut code.ctab_count as *mut ::core::ffi::c_void,
            ctab_offset.wrapping_add(12 as uint32_t),
            ::core::mem::size_of::<uint32_t>(),
        );
        fx_parser_read_unstructured(
            parser,
            &raw mut consts_offset as *mut ::core::ffi::c_void,
            ctab_offset.wrapping_add(16 as uint32_t),
            ::core::mem::size_of::<uint32_t>(),
        );
        code.ctab = ctab.data.code as *const ::core::ffi::c_char;
        code.constants = fx_parser_get_unstructured_ptr(
            parser,
            ctab_offset.wrapping_add(consts_offset),
            (code.ctab_count as size_t)
                .wrapping_mul(::core::mem::size_of::<fx_4_ctab_entry>()),
        ) as *const fx_4_ctab_entry;
    }
    code.code = fxlc.data.code as *const uint32_t;
    code.size = fxlc.data.size.wrapping_div(::core::mem::size_of::<uint32_t>());
    fx_parse_fxlvm_expression(parser, &raw mut code);
}
unsafe extern "C" fn fx_4_parse_state_object_initializer(
    mut parser: *mut fx_parser,
    mut count: uint32_t,
    mut type_class: hlsl_type_class,
) {
    let mut named_value: *const rhs_named_value = ::core::ptr::null::<rhs_named_value>();
    let mut shader: fx_5_shader = fx_5_shader {
        offset: 0 as uint32_t,
        sodecl: [0; 4],
        sodecl_count: 0,
        rast_stream: 0,
        iface_bindings_count: 0,
        iface_bindings: 0,
    };
    let mut state: *const fx_state = ::core::ptr::null::<fx_state>();
    let mut shader_type: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut table: fx_state_table = fx_state_table {
        ptr: ::core::ptr::null::<fx_state>(),
        count: 0,
    };
    let mut entry: fx_assignment = fx_assignment {
        id: 0,
        lhs_index: 0,
        r#type: 0,
        value: 0,
    };
    let mut i: uint32_t = 0;
    let mut j: uint32_t = 0;
    let mut comp_count: uint32_t = 0;
    let mut index: C2Rust_Unnamed_7 = C2Rust_Unnamed_7 {
        name: 0,
        index: 0,
    };
    let mut value: C2Rust_Unnamed_9 = C2Rust_Unnamed_9 {
        r#type: 0,
        c2rust_unnamed: C2Rust_Unnamed_8 { u: 0 },
    };
    static mut value_types: [*const ::core::ffi::c_char; 16] = [
        b"bool\0".as_ptr() as *const ::core::ffi::c_char,
        b"float\0".as_ptr() as *const ::core::ffi::c_char,
        b"uint\0".as_ptr() as *const ::core::ffi::c_char,
        b"byte\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<::core::ffi::c_char>(),
        ::core::ptr::null::<::core::ffi::c_char>(),
        ::core::ptr::null::<::core::ffi::c_char>(),
        ::core::ptr::null::<::core::ffi::c_char>(),
        ::core::ptr::null::<::core::ffi::c_char>(),
        ::core::ptr::null::<::core::ffi::c_char>(),
        ::core::ptr::null::<::core::ffi::c_char>(),
        ::core::ptr::null::<::core::ffi::c_char>(),
        ::core::ptr::null::<::core::ffi::c_char>(),
        ::core::ptr::null::<::core::ffi::c_char>(),
        ::core::ptr::null::<::core::ffi::c_char>(),
        ::core::ptr::null::<::core::ffi::c_char>(),
    ];
    table = fx_get_state_table(
        type_class,
        (*parser).version.major,
        (*parser).version.minor,
    );
    i = 0 as uint32_t;
    while i < count {
        fx_parser_read_u32s(
            parser,
            &raw mut entry as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<fx_assignment>(),
        );
        state = bsearch(
            &raw mut entry.id as *const ::core::ffi::c_void,
            table.ptr as *const ::core::ffi::c_void,
            table.count as size_t,
            ::core::mem::size_of::<fx_state>(),
            Some(
                fx_4_state_id_compare
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        *const ::core::ffi::c_void,
                    ) -> ::core::ffi::c_int,
            ),
        ) as *const fx_state;
        if state.is_null() {
            fx_parser_error_(
                parser,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_FX_INVALID_DATA,
                b"fx_4_parse_state_object_initializer\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Unrecognized state id %#x.\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (entry.id) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            break;
        } else if (*state).container.0 != type_class.0 {
            fx_parser_error_(
                parser,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_FX_INVALID_DATA,
                b"fx_4_parse_state_object_initializer\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"State '%s' does not belong to object type class %#x.\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*state).name) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (type_class.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            break;
        } else {
            parse_fx_print_indent(parser);
            vkd3d_string_buffer_printf(
                &raw mut (*parser).buffer,
                b"%s\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: ((*state).name) as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
            if (*state).array_size > 1 as uint32_t {
                vkd3d_string_buffer_printf(
                    &raw mut (*parser).buffer,
                    b"[%u]\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: (entry.lhs_index) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
            }
            vkd3d_string_buffer_printf(
                &raw mut (*parser).buffer,
                b" = \0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            match entry.r#type {
                1 => {
                    if !value_types[(*state).r#type.0 as usize].is_null() {
                        vkd3d_string_buffer_printf(
                            &raw mut (*parser).buffer,
                            b"%s\0".as_ptr() as *const ::core::ffi::c_char,
                            [
                                crate::c2rust_stable_varargs::Slot {
                                    pointer: (value_types[(*state).r#type.0 as usize])
                                        as *const ::core::ffi::c_void,
                                },
                            ]
                                .as_ptr(),
                        );
                    }
                    if (*state).dimx > 1 as ::core::ffi::c_uint {
                        vkd3d_string_buffer_printf(
                            &raw mut (*parser).buffer,
                            b"%u\0".as_ptr() as *const ::core::ffi::c_char,
                            [
                                crate::c2rust_stable_varargs::Slot {
                                    integer: ((*state).dimx) as u32 as u64,
                                },
                            ]
                                .as_ptr(),
                        );
                    }
                    vkd3d_string_buffer_printf(
                        &raw mut (*parser).buffer,
                        b"(\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                    fx_parser_read_unstructured(
                        parser,
                        &raw mut comp_count as *mut ::core::ffi::c_void,
                        entry.value,
                        ::core::mem::size_of::<uint32_t>(),
                    );
                    named_value = ::core::ptr::null::<rhs_named_value>();
                    if comp_count == 1 as uint32_t && !(*state).values.is_null()
                        && ((*state).r#type.0 == state_property_component_type::FX_UINT.0
                            || (*state).r#type.0
                                == state_property_component_type::FX_BOOL.0)
                    {
                        let mut ptr: *const rhs_named_value = (*state).values;
                        fx_parser_read_unstructured(
                            parser,
                            &raw mut value as *mut ::core::ffi::c_void,
                            entry.value.wrapping_add(4 as uint32_t),
                            ::core::mem::size_of::<C2Rust_Unnamed_9>(),
                        );
                        while !(*ptr).name.is_null() {
                            if value.c2rust_unnamed.u == (*ptr).value as uint32_t {
                                named_value = ptr;
                                break;
                            } else {
                                ptr = ptr.offset(1);
                            }
                        }
                    }
                    if !named_value.is_null() {
                        vkd3d_string_buffer_printf(
                            &raw mut (*parser).buffer,
                            b"%s /* %u */\0".as_ptr() as *const ::core::ffi::c_char,
                            [
                                crate::c2rust_stable_varargs::Slot {
                                    pointer: ((*crate::required(named_value)).name) as *const ::core::ffi::c_void,
                                },
                                crate::c2rust_stable_varargs::Slot {
                                    integer: ((*crate::required(named_value)).value) as u32 as u64,
                                },
                            ]
                                .as_ptr(),
                        );
                    } else {
                        let mut offset: uint32_t = entry
                            .value
                            .wrapping_add(4 as uint32_t);
                        j = 0 as uint32_t;
                        while j < comp_count {
                            fx_parser_read_unstructured(
                                parser,
                                &raw mut value as *mut ::core::ffi::c_void,
                                offset,
                                ::core::mem::size_of::<C2Rust_Unnamed_9>(),
                            );
                            if (*state).r#type.0
                                == state_property_component_type::FX_UINT8.0
                            {
                                vkd3d_string_buffer_printf(
                                    &raw mut (*parser).buffer,
                                    b"0x%.2x\0".as_ptr() as *const ::core::ffi::c_char,
                                    [
                                        crate::c2rust_stable_varargs::Slot {
                                            integer: (value.c2rust_unnamed.u) as u32 as u64,
                                        },
                                    ]
                                        .as_ptr(),
                                );
                            } else if (*state).r#type.0
                                == state_property_component_type::FX_UINT.0
                            {
                                vkd3d_string_buffer_printf(
                                    &raw mut (*parser).buffer,
                                    b"%u\0".as_ptr() as *const ::core::ffi::c_char,
                                    [
                                        crate::c2rust_stable_varargs::Slot {
                                            integer: (value.c2rust_unnamed.u) as u32 as u64,
                                        },
                                    ]
                                        .as_ptr(),
                                );
                            } else if (*state).r#type.0
                                == state_property_component_type::FX_BOOL.0
                            {
                                vkd3d_string_buffer_printf(
                                    &raw mut (*parser).buffer,
                                    b"%s\0".as_ptr() as *const ::core::ffi::c_char,
                                    [
                                        crate::c2rust_stable_varargs::Slot {
                                            pointer: (if value.c2rust_unnamed.u != 0 {
                                                b"true\0".as_ptr() as *const ::core::ffi::c_char
                                            } else {
                                                b"false\0".as_ptr() as *const ::core::ffi::c_char
                                            }) as *const ::core::ffi::c_void,
                                        },
                                    ]
                                        .as_ptr(),
                                );
                            } else if (*state).r#type.0
                                == state_property_component_type::FX_FLOAT.0
                            {
                                vkd3d_string_buffer_printf(
                                    &raw mut (*parser).buffer,
                                    b"%g\0".as_ptr() as *const ::core::ffi::c_char,
                                    [
                                        crate::c2rust_stable_varargs::Slot {
                                            double: value.c2rust_unnamed.f as ::core::ffi::c_double,
                                        },
                                    ]
                                        .as_ptr(),
                                );
                            }
                            if comp_count > 1 as uint32_t
                                && j < comp_count.wrapping_sub(1 as uint32_t)
                            {
                                vkd3d_string_buffer_printf(
                                    &raw mut (*parser).buffer,
                                    b", \0".as_ptr() as *const ::core::ffi::c_char,
                                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                                );
                            }
                            j = j.wrapping_add(1);
                            offset = (offset as ::core::ffi::c_ulong)
                                .wrapping_add(
                                    ::core::mem::size_of::<C2Rust_Unnamed_9>()
                                        as ::core::ffi::c_ulong,
                                ) as uint32_t;
                        }
                    }
                    vkd3d_string_buffer_printf(
                        &raw mut (*parser).buffer,
                        b")\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
                2 => {
                    vkd3d_string_buffer_printf(
                        &raw mut (*parser).buffer,
                        b"%s\0".as_ptr() as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                pointer: (fx_4_get_string(parser, entry.value))
                                    as *const ::core::ffi::c_void,
                            },
                        ]
                            .as_ptr(),
                    );
                }
                3 => {
                    fx_parser_read_unstructured(
                        parser,
                        &raw mut index as *mut ::core::ffi::c_void,
                        entry.value,
                        ::core::mem::size_of::<C2Rust_Unnamed_7>(),
                    );
                    vkd3d_string_buffer_printf(
                        &raw mut (*parser).buffer,
                        b"%s[%u]\0".as_ptr() as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                pointer: (fx_4_get_string(parser, index.name))
                                    as *const ::core::ffi::c_void,
                            },
                            crate::c2rust_stable_varargs::Slot {
                                integer: (index.index) as u32 as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                }
                4 => {
                    fx_parser_read_unstructured(
                        parser,
                        &raw mut index as *mut ::core::ffi::c_void,
                        entry.value,
                        ::core::mem::size_of::<C2Rust_Unnamed_7>(),
                    );
                    vkd3d_string_buffer_printf(
                        &raw mut (*parser).buffer,
                        b"%s[%s]\0".as_ptr() as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                pointer: (fx_4_get_string(parser, index.name))
                                    as *const ::core::ffi::c_void,
                            },
                            crate::c2rust_stable_varargs::Slot {
                                pointer: (fx_4_get_string(parser, index.index))
                                    as *const ::core::ffi::c_void,
                            },
                        ]
                            .as_ptr(),
                    );
                }
                5 => {
                    fx_parser_read_unstructured(
                        parser,
                        &raw mut index as *mut ::core::ffi::c_void,
                        entry.value,
                        ::core::mem::size_of::<C2Rust_Unnamed_7>(),
                    );
                    vkd3d_string_buffer_printf(
                        &raw mut (*parser).buffer,
                        b"%s[eval(\n\0".as_ptr() as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                pointer: (fx_4_get_string(parser, index.name))
                                    as *const ::core::ffi::c_void,
                            },
                        ]
                            .as_ptr(),
                    );
                    fx_4_parse_fxlvm_expression(parser, index.index);
                    parse_fx_print_indent(parser);
                    vkd3d_string_buffer_printf(
                        &raw mut (*parser).buffer,
                        b")]\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
                6 => {
                    vkd3d_string_buffer_printf(
                        &raw mut (*parser).buffer,
                        b"eval(\n\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                    fx_4_parse_fxlvm_expression(parser, entry.value);
                    parse_fx_print_indent(parser);
                    vkd3d_string_buffer_printf(
                        &raw mut (*parser).buffer,
                        b")\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
                7 | 8 => {
                    let mut shader5: bool = entry.r#type
                        == fx_4_type_constants::FX_5_ASSIGNMENT_INLINE_SHADER.0
                            as ::core::ffi::c_int as uint32_t;
                    if shader5 {
                        fx_parser_read_unstructured(
                            parser,
                            &raw mut shader as *mut ::core::ffi::c_void,
                            entry.value,
                            ::core::mem::size_of::<fx_5_shader>(),
                        );
                    } else {
                        fx_parser_read_unstructured(
                            parser,
                            &raw mut shader as *mut ::core::ffi::c_void,
                            entry.value,
                            (2 as size_t)
                                .wrapping_mul(::core::mem::size_of::<uint32_t>()),
                        );
                    }
                    if (*state).r#type.0
                        == state_property_component_type::FX_PIXELSHADER.0
                    {
                        shader_type = fx_4_type_constants::FX_4_OBJECT_TYPE_PIXEL_SHADER
                            .0;
                    } else if (*state).r#type.0
                        == state_property_component_type::FX_VERTEXSHADER.0
                    {
                        shader_type = fx_4_type_constants::FX_4_OBJECT_TYPE_VERTEX_SHADER
                            .0;
                    } else if (*state).r#type.0
                        == state_property_component_type::FX_GEOMETRYSHADER.0
                    {
                        shader_type = (if shader5 as ::core::ffi::c_int != 0 {
                            fx_4_type_constants::FX_5_OBJECT_TYPE_GEOMETRY_SHADER.0
                                as ::core::ffi::c_int
                        } else {
                            fx_4_type_constants::FX_4_OBJECT_TYPE_GEOMETRY_SHADER_SO.0
                                as ::core::ffi::c_int
                        }) as ::core::ffi::c_uint;
                    } else if (*state).r#type.0
                        == state_property_component_type::FX_HULLSHADER.0
                    {
                        shader_type = fx_4_type_constants::FX_5_OBJECT_TYPE_HULL_SHADER
                            .0;
                    } else if (*state).r#type.0
                        == state_property_component_type::FX_DOMAINSHADER.0
                    {
                        shader_type = fx_4_type_constants::FX_5_OBJECT_TYPE_DOMAIN_SHADER
                            .0;
                    } else if (*state).r#type.0
                        == state_property_component_type::FX_COMPUTESHADER.0
                    {
                        shader_type = fx_4_type_constants::FX_5_OBJECT_TYPE_COMPUTE_SHADER
                            .0;
                    }
                    vkd3d_string_buffer_printf(
                        &raw mut (*parser).buffer,
                        b"\n\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                    parse_fx_start_indent(parser);
                    fx_4_parse_shader_blob(parser, shader_type, &raw mut shader);
                    parse_fx_end_indent(parser);
                }
                _ => {
                    fx_parser_error_(
                        parser,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_FX_NOT_IMPLEMENTED,
                        b"fx_4_parse_state_object_initializer\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Unsupported assignment type %u.\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                integer: (entry.r#type) as u32 as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                }
            }
            vkd3d_string_buffer_printf(
                &raw mut (*parser).buffer,
                b";\n\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            i = i.wrapping_add(1);
        }
    }
}
unsafe extern "C" fn fx_4_parse_object_initializer(
    mut parser: *mut fx_parser,
    mut r#type: *const fx_4_binary_type,
) {
    static mut type_classes: [hlsl_type_class; 22] = [
        hlsl_type_class::HLSL_CLASS_SCALAR,
        hlsl_type_class::HLSL_CLASS_SCALAR,
        hlsl_type_class::HLSL_CLASS_BLEND_STATE,
        hlsl_type_class::HLSL_CLASS_DEPTH_STENCIL_STATE,
        hlsl_type_class::HLSL_CLASS_RASTERIZER_STATE,
        hlsl_type_class::HLSL_CLASS_SCALAR,
        hlsl_type_class::HLSL_CLASS_SCALAR,
        hlsl_type_class::HLSL_CLASS_SCALAR,
        hlsl_type_class::HLSL_CLASS_SCALAR,
        hlsl_type_class::HLSL_CLASS_SCALAR,
        hlsl_type_class::HLSL_CLASS_SCALAR,
        hlsl_type_class::HLSL_CLASS_SCALAR,
        hlsl_type_class::HLSL_CLASS_SCALAR,
        hlsl_type_class::HLSL_CLASS_SCALAR,
        hlsl_type_class::HLSL_CLASS_SCALAR,
        hlsl_type_class::HLSL_CLASS_SCALAR,
        hlsl_type_class::HLSL_CLASS_SCALAR,
        hlsl_type_class::HLSL_CLASS_SCALAR,
        hlsl_type_class::HLSL_CLASS_SCALAR,
        hlsl_type_class::HLSL_CLASS_SCALAR,
        hlsl_type_class::HLSL_CLASS_SCALAR,
        hlsl_type_class::HLSL_CLASS_SAMPLER,
    ];
    let mut i: ::core::ffi::c_uint = 0;
    let mut element_count: ::core::ffi::c_uint = 0;
    let mut count: ::core::ffi::c_uint = 0;
    let mut value: uint32_t = 0;
    let mut is_array: bool = false;
    if !fx_4_object_has_initializer(r#type) {
        return;
    }
    vkd3d_string_buffer_printf(
        &raw mut (*parser).buffer,
        b" = {\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    element_count = (if (*r#type).element_count >= 1 as uint32_t {
        (*r#type).element_count
    } else {
        1 as uint32_t
    }) as ::core::ffi::c_uint;
    is_array = element_count > 1 as ::core::ffi::c_uint;
    i = 0 as ::core::ffi::c_uint;
    while i < element_count {
        match (*r#type).typeinfo {
            1 => {
                vkd3d_string_buffer_printf(
                    &raw mut (*parser).buffer,
                    b"    \0".as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
                value = fx_parser_read_u32(parser);
                fx_4_parse_string_initializer(parser, value);
            }
            2 | 3 | 4 | 21 => {
                count = fx_parser_read_u32(parser) as ::core::ffi::c_uint;
                if is_array {
                    parse_fx_start_indent(parser);
                    parse_fx_print_indent(parser);
                    vkd3d_string_buffer_printf(
                        &raw mut (*parser).buffer,
                        b"{\n\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
                parse_fx_start_indent(parser);
                fx_4_parse_state_object_initializer(
                    parser,
                    count as uint32_t,
                    type_classes[(*r#type).typeinfo as usize],
                );
                parse_fx_end_indent(parser);
                if is_array {
                    parse_fx_print_indent(parser);
                    vkd3d_string_buffer_printf(
                        &raw mut (*parser).buffer,
                        b"}\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                    parse_fx_end_indent(parser);
                }
            }
            5 | 6 | 7 | 8 | 27 | 28 | 29 | 30 => {
                parse_fx_start_indent(parser);
                fx_4_parse_shader_initializer(
                    parser,
                    (*r#type).typeinfo as ::core::ffi::c_uint,
                );
                parse_fx_end_indent(parser);
            }
            _ => {
                fx_parser_error_(
                    parser,
                    vkd3d_shader_error::VKD3D_SHADER_ERROR_FX_NOT_IMPLEMENTED,
                    b"fx_4_parse_object_initializer\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Parsing object type %u is not implemented.\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*r#type).typeinfo) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
                return;
            }
        }
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            if is_array as ::core::ffi::c_int != 0 {
                b",\n\0".as_ptr() as *const ::core::ffi::c_char
            } else {
                b"\n\0".as_ptr() as *const ::core::ffi::c_char
            },
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        i = i.wrapping_add(1);
    }
    vkd3d_string_buffer_printf(
        &raw mut (*parser).buffer,
        b"}\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
}
unsafe extern "C" fn fx_4_parse_objects(mut parser: *mut fx_parser) {
    let mut var: fx_4_object_variable = fx_4_object_variable {
        name: 0,
        r#type: 0,
        semantic: 0,
        bind_point: 0,
    };
    let mut r#type: fx_4_binary_type = fx_4_binary_type {
        name: 0,
        class: 0,
        element_count: 0,
        unpacked_size: 0,
        stride: 0,
        packed_size: 0,
        typeinfo: 0,
    };
    let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut type_name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut i: uint32_t = 0;
    if (*parser).failed {
        return;
    }
    i = 0 as uint32_t;
    while i < (*parser).object_count {
        if (*parser).failed {
            return;
        }
        fx_parser_read_u32s(
            parser,
            &raw mut var as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<fx_4_object_variable>(),
        );
        fx_parser_read_unstructured(
            parser,
            &raw mut r#type as *mut ::core::ffi::c_void,
            var.r#type,
            ::core::mem::size_of::<fx_4_binary_type>(),
        );
        name = fx_4_get_string(parser, var.name);
        type_name = fx_4_get_string(parser, r#type.name);
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"%s %s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (type_name) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (name) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        if r#type.element_count != 0 {
            vkd3d_string_buffer_printf(
                &raw mut (*parser).buffer,
                b"[%u]\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (r#type.element_count) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
        fx_4_parse_object_initializer(parser, &raw mut r#type);
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b";\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        fx_parse_fx_4_annotations(parser);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn fx_parse_fx_4_technique(mut parser: *mut fx_parser) {
    let mut technique: fx_technique = fx_technique { name: 0, count: 0 };
    let mut pass: fx_pass = fx_pass { name: 0, count: 0 };
    let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut i: uint32_t = 0;
    if (*parser).failed {
        return;
    }
    fx_parser_read_u32s(
        parser,
        &raw mut technique as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<fx_technique>(),
    );
    name = fx_4_get_string(parser, technique.name);
    parse_fx_print_indent(parser);
    vkd3d_string_buffer_printf(
        &raw mut (*parser).buffer,
        b"technique%u %s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: (if (*parser).version.major == 4 as ::core::ffi::c_uint {
                    10 as ::core::ffi::c_int
                } else {
                    11 as ::core::ffi::c_int
                }) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (name) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    fx_parse_fx_4_annotations(parser);
    vkd3d_string_buffer_printf(
        &raw mut (*parser).buffer,
        b"\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    parse_fx_print_indent(parser);
    vkd3d_string_buffer_printf(
        &raw mut (*parser).buffer,
        b"{\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    parse_fx_start_indent(parser);
    i = 0 as uint32_t;
    while i < technique.count {
        fx_parser_read_u32s(
            parser,
            &raw mut pass as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<fx_pass>(),
        );
        name = fx_4_get_string(parser, pass.name);
        parse_fx_print_indent(parser);
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"pass %s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (name) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        fx_parse_fx_4_annotations(parser);
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        parse_fx_print_indent(parser);
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"{\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        parse_fx_start_indent(parser);
        fx_4_parse_state_object_initializer(
            parser,
            pass.count,
            hlsl_type_class::HLSL_CLASS_PASS,
        );
        parse_fx_end_indent(parser);
        parse_fx_print_indent(parser);
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"}\n\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        i = i.wrapping_add(1);
    }
    parse_fx_end_indent(parser);
    parse_fx_print_indent(parser);
    vkd3d_string_buffer_printf(
        &raw mut (*parser).buffer,
        b"}\n\n\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
}
unsafe extern "C" fn fx_parse_groups(mut parser: *mut fx_parser) {
    let mut group: fx_group = fx_group { name: 0, count: 0 };
    let mut name: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut i: uint32_t = 0;
    let mut j: uint32_t = 0;
    if (*parser).failed {
        return;
    }
    i = 0 as uint32_t;
    while i < (*parser).group_count {
        fx_parser_read_u32s(
            parser,
            &raw mut group as *mut ::core::ffi::c_void,
            ::core::mem::size_of::<fx_group>(),
        );
        name = fx_4_get_string(parser, group.name);
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"fxgroup %s\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (name) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        fx_parse_fx_4_annotations(parser);
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"\n{\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        parse_fx_start_indent(parser);
        j = 0 as uint32_t;
        while j < group.count {
            fx_parse_fx_4_technique(parser);
            j = j.wrapping_add(1);
        }
        parse_fx_end_indent(parser);
        vkd3d_string_buffer_printf(
            &raw mut (*parser).buffer,
            b"}\n\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn fx_4_parse(mut parser: *mut fx_parser) {
    let mut header: fx_4_header = fx_4_header {
        version: 0,
        buffer_count: 0,
        numeric_variable_count: 0,
        object_count: 0,
        shared_buffer_count: 0,
        shared_numeric_variable_count: 0,
        shared_object_count: 0,
        technique_count: 0,
        unstructured_size: 0,
        string_count: 0,
        texture_count: 0,
        depth_stencil_state_count: 0,
        blend_state_count: 0,
        rasterizer_state_count: 0,
        sampler_state_count: 0,
        rtv_count: 0,
        dsv_count: 0,
        shader_count: 0,
        inline_shader_count: 0,
    };
    let mut i: uint32_t = 0;
    fx_parser_read_u32s(
        parser,
        &raw mut header as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<fx_4_header>(),
    );
    (*parser).buffer_count = header.buffer_count;
    (*parser).object_count = header.object_count;
    if (*parser).end.offset_from((*parser).ptr) < header.unstructured_size as isize {
        fx_parser_error_(
            parser,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_FX_INVALID_SIZE,
            b"fx_4_parse\0".as_ptr() as *const ::core::ffi::c_char,
            b"Invalid unstructured data size %u.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (header.unstructured_size) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return;
    }
    (*parser).unstructured.ptr = (*parser).ptr;
    (*parser).unstructured.end = (*parser).ptr.offset(header.unstructured_size as isize);
    (*parser).unstructured.size = header.unstructured_size;
    fx_parser_skip(parser, header.unstructured_size as size_t);
    fx_parse_buffers(parser);
    fx_4_parse_objects(parser);
    i = 0 as uint32_t;
    while i < header.technique_count {
        fx_parse_fx_4_technique(parser);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn fx_5_parse(mut parser: *mut fx_parser) {
    let mut header: fx_5_header = fx_5_header {
        version: 0,
        buffer_count: 0,
        numeric_variable_count: 0,
        object_count: 0,
        shared_buffer_count: 0,
        shared_numeric_variable_count: 0,
        shared_object_count: 0,
        technique_count: 0,
        unstructured_size: 0,
        string_count: 0,
        texture_count: 0,
        depth_stencil_state_count: 0,
        blend_state_count: 0,
        rasterizer_state_count: 0,
        sampler_state_count: 0,
        rtv_count: 0,
        dsv_count: 0,
        shader_count: 0,
        inline_shader_count: 0,
        group_count: 0,
        uav_count: 0,
        interface_variable_count: 0,
        interface_variable_element_count: 0,
        class_instance_element_count: 0,
    };
    fx_parser_read_u32s(
        parser,
        &raw mut header as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<fx_5_header>(),
    );
    (*parser).buffer_count = header.buffer_count;
    (*parser).object_count = header.object_count;
    (*parser).group_count = header.group_count;
    if (*parser).end.offset_from((*parser).ptr) < header.unstructured_size as isize {
        fx_parser_error_(
            parser,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_FX_INVALID_SIZE,
            b"fx_5_parse\0".as_ptr() as *const ::core::ffi::c_char,
            b"Invalid unstructured data size %u.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (header.unstructured_size) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return;
    }
    (*parser).unstructured.ptr = (*parser).ptr;
    (*parser).unstructured.end = (*parser).ptr.offset(header.unstructured_size as isize);
    (*parser).unstructured.size = header.unstructured_size;
    fx_parser_skip(parser, header.unstructured_size as size_t);
    fx_parse_buffers(parser);
    fx_4_parse_objects(parser);
    fx_parse_groups(parser);
}
unsafe extern "C" fn fx_parser_init(
    mut parser: *mut fx_parser,
    mut compile_info: *const vkd3d_shader_compile_info,
    mut message_context: *mut vkd3d_shader_message_context,
) {
    memset(
        parser as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<fx_parser>(),
    );
    (*parser).source_type = (*compile_info).source_type;
    (*parser).start = (*compile_info).source.code as *const uint8_t;
    (*parser).ptr = (*compile_info).source.code as *const uint8_t;
    (*parser).end = ((*compile_info).source.code as *mut uint8_t)
        .offset((*compile_info).source.size as isize);
    (*parser).message_context = message_context;
    vkd3d_string_buffer_init(&raw mut (*parser).buffer);
}
unsafe extern "C" fn fx_parser_cleanup(mut parser: *mut fx_parser) {
    free((*parser).objects.types as *mut ::core::ffi::c_void);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fx_parse(
    mut compile_info: *const vkd3d_shader_compile_info,
    mut out: *mut vkd3d_shader_code,
    mut message_context: *mut vkd3d_shader_message_context,
) -> ::core::ffi::c_int {
    let mut parser: fx_parser = fx_parser {
        source_type: vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_NONE,
        ptr: ::core::ptr::null::<uint8_t>(),
        start: ::core::ptr::null::<uint8_t>(),
        end: ::core::ptr::null::<uint8_t>(),
        message_context: ::core::ptr::null_mut::<vkd3d_shader_message_context>(),
        buffer: vkd3d_string_buffer {
            buffer: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            buffer_size: 0,
            content_size: 0,
        },
        indent: 0,
        version: C2Rust_Unnamed_4 {
            major: 0,
            minor: 0,
        },
        unstructured: C2Rust_Unnamed_3 {
            ptr: ::core::ptr::null::<uint8_t>(),
            end: ::core::ptr::null::<uint8_t>(),
            size: 0,
        },
        buffer_count: 0,
        object_count: 0,
        group_count: 0,
        objects: C2Rust_Unnamed_2 {
            count: 0,
            types: ::core::ptr::null_mut::<uint32_t>(),
        },
        failed: false,
    };
    let mut version: uint32_t = 0;
    if compile_info.is_null() || (*compile_info).source.code.is_null()
        || (*compile_info).source.size > isize::MAX as size_t
    {
        return vkd3d_result::VKD3D_ERROR_INVALID_SHADER.0;
    }
    fx_parser_init(&raw mut parser, compile_info, message_context);
    if (*compile_info).source.size < ::core::mem::size_of::<uint32_t>() as size_t
    {
        fx_parser_error_(
            &raw mut parser,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_FX_INVALID_SIZE,
            b"fx_parse\0".as_ptr() as *const ::core::ffi::c_char,
            b"Source size %zu is smaller than the FX header size.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*compile_info).source.size) as u64,
                },
            ]
                .as_ptr(),
        );
        return vkd3d_result::VKD3D_ERROR_INVALID_SHADER.0;
    }
    version = crate::required(parser.ptr).cast::<uint32_t>().read_unaligned();
    match version {
        0xfeff0901 => {
            parser.version.major = 3 as ::core::ffi::c_uint;
            fx_2_parse(&raw mut parser);
        }
        0xfeff1001 => {
            parser.version.major = 4 as ::core::ffi::c_uint;
            fx_4_parse(&raw mut parser);
        }
        0xfeff1011 => {
            parser.version.major = 4 as ::core::ffi::c_uint;
            parser.version.minor = 1 as ::core::ffi::c_uint;
            fx_4_parse(&raw mut parser);
        }
        0xfeff2001 => {
            parser.version.major = 5 as ::core::ffi::c_uint;
            fx_5_parse(&raw mut parser);
        }
        _ => {
            fx_parser_error_(
                &raw mut parser,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_FX_INVALID_VERSION,
                b"fx_parse\0".as_ptr() as *const ::core::ffi::c_char,
                b"Invalid effect binary version value 0x%08x.\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (version) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
    }
    vkd3d_shader_code_from_string_buffer(out, &raw mut parser.buffer);
    fx_parser_cleanup(&raw mut parser);
    if parser.failed {
        return vkd3d_result::VKD3D_ERROR_INVALID_SHADER.0;
    }
    return vkd3d_result::VKD3D_OK.0;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tx_parse(
    mut compile_info: *const vkd3d_shader_compile_info,
    mut out: *mut vkd3d_shader_code,
    mut message_context: *mut vkd3d_shader_message_context,
) -> ::core::ffi::c_int {
    let mut parser: fx_parser = fx_parser {
        source_type: vkd3d_shader_source_type::VKD3D_SHADER_SOURCE_NONE,
        ptr: ::core::ptr::null::<uint8_t>(),
        start: ::core::ptr::null::<uint8_t>(),
        end: ::core::ptr::null::<uint8_t>(),
        message_context: ::core::ptr::null_mut::<vkd3d_shader_message_context>(),
        buffer: vkd3d_string_buffer {
            buffer: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            buffer_size: 0,
            content_size: 0,
        },
        indent: 0,
        version: C2Rust_Unnamed_4 {
            major: 0,
            minor: 0,
        },
        unstructured: C2Rust_Unnamed_3 {
            ptr: ::core::ptr::null::<uint8_t>(),
            end: ::core::ptr::null::<uint8_t>(),
            size: 0,
        },
        buffer_count: 0,
        object_count: 0,
        group_count: 0,
        objects: C2Rust_Unnamed_2 {
            count: 0,
            types: ::core::ptr::null_mut::<uint32_t>(),
        },
        failed: false,
    };
    let mut version: uint32_t = 0;
    if compile_info.is_null() || (*compile_info).source.code.is_null()
        || (*compile_info).source.size > isize::MAX as size_t
    {
        return vkd3d_result::VKD3D_ERROR_INVALID_SHADER.0;
    }
    fx_parser_init(&raw mut parser, compile_info, message_context);
    if (*compile_info).source.size < ::core::mem::size_of::<uint32_t>() as size_t
    {
        fx_parser_error_(
            &raw mut parser,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_FX_INVALID_SIZE,
            b"tx_parse\0".as_ptr() as *const ::core::ffi::c_char,
            b"Source size %zu is smaller than the TX header size.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*compile_info).source.size) as u64,
                },
            ]
                .as_ptr(),
        );
        return vkd3d_result::VKD3D_ERROR_INVALID_SHADER.0;
    }
    version = crate::required(parser.ptr).cast::<uint32_t>().read_unaligned();
    match version {
        0x54580100 => {
            fx_2_parse_fxlvm_expression(
                &raw mut parser,
                parser.ptr as *const uint32_t,
                parser.end.offset_from(parser.ptr) as uint32_t,
            );
        }
        _ => {
            fx_parser_error_(
                &raw mut parser,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_FX_INVALID_VERSION,
                b"tx_parse\0".as_ptr() as *const ::core::ffi::c_char,
                b"Invalid texture shader binary version value 0x%08x.\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (version) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
    }
    vkd3d_shader_code_from_string_buffer(out, &raw mut parser.buffer);
    fx_parser_cleanup(&raw mut parser);
    if parser.failed {
        return vkd3d_result::VKD3D_ERROR_INVALID_SHADER.0;
    }
    return vkd3d_result::VKD3D_OK.0;
}
