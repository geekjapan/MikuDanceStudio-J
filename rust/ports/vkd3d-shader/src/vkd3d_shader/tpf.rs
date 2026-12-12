use ::c2rust_bitfields;
unsafe extern "C" {
    unsafe fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    unsafe fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
    unsafe fn free(__ptr: *mut ::core::ffi::c_void);
    unsafe fn qsort(
        __base: *mut ::core::ffi::c_void,
        __nmemb: size_t,
        __size: size_t,
        __compar: __compar_fn_t,
    );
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
    unsafe fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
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
    unsafe fn vkd3d_shader_free_shader_code(code: *mut vkd3d_shader_code);
    unsafe fn vsir_opcode_get_name(
        op: vkd3d_shader_opcode,
        error: *const ::core::ffi::c_char,
    ) -> *const ::core::ffi::c_char;
    unsafe fn vsir_operand_init(
        operand: *mut vsir_operand,
        reg_type: vsir_register_type,
        data_type: vsir_data_type,
        idx_count: ::core::ffi::c_uint,
    );
    unsafe fn vsir_signature_cleanup(signature: *mut vsir_signature);
    unsafe fn vsir_signature_find_element_for_reg(
        signature: *const vsir_signature,
        reg_idx: ::core::ffi::c_uint,
        write_mask: ::core::ffi::c_uint,
    ) -> *mut vsir_signature_element;
    unsafe fn vsir_instruction_init(
        ins: *mut vkd3d_shader_instruction,
        location: *const vkd3d_shader_location,
        opcode: vkd3d_shader_opcode,
    );
    unsafe fn shader_param_allocator_get(
        allocator: *mut vkd3d_shader_param_allocator,
        count: size_t,
    ) -> *mut ::core::ffi::c_void;
    unsafe fn shader_instruction_array_append(
        array: *mut vkd3d_shader_instruction_array,
    ) -> *mut vkd3d_shader_instruction;
    unsafe fn vsir_program_add_icb(
        program: *mut vsir_program,
        icb: *mut vkd3d_shader_immediate_constant_buffer,
    ) -> bool;
    unsafe fn vsir_program_add_tgsm(
        program: *mut vsir_program,
        register_id: ::core::ffi::c_uint,
        byte_count: size_t,
        stride: size_t,
    ) -> *mut vsir_tgsm;
    unsafe fn vsir_program_allocate_temp_registers(
        program: *mut vsir_program,
        config_flags: uint64_t,
        compile_info: *const vkd3d_shader_compile_info,
        message_context: *mut vkd3d_shader_message_context,
    ) -> vkd3d_result;
    unsafe fn vsir_program_cleanup(program: *mut vsir_program);
    unsafe fn vsir_program_clone_src_operands(
        program: *mut vsir_program,
        operands: *const vsir_src_operand,
        count: size_t,
    ) -> *mut vsir_src_operand;
    unsafe fn vsir_program_init(
        program: *mut vsir_program,
        compile_info: *const vkd3d_shader_compile_info,
        version: *const vkd3d_shader_version,
        reserve: ::core::ffi::c_uint,
        cf_type: vsir_control_flow_type,
        normalisation_level: vsir_normalisation_level,
    ) -> bool;
    unsafe fn vsir_program_optimize(
        program: *mut vsir_program,
        config_flags: uint64_t,
        compile_info: *const vkd3d_shader_compile_info,
        message_context: *mut vkd3d_shader_message_context,
    ) -> vkd3d_result;
    #[link_name = "c2rust_internal_varargs_vkd3d_shader_parser_error_"]
    unsafe fn vkd3d_shader_parser_error_(
        parser: *mut vkd3d_shader_parser,
        error: vkd3d_shader_error,
        function: *const ::core::ffi::c_char,
        format: *const ::core::ffi::c_char,
        _: *const crate::c2rust_stable_varargs::Slot,
    );
    unsafe fn vkd3d_shader_parser_init(
        parser: *mut vkd3d_shader_parser,
        message_context: *mut vkd3d_shader_message_context,
        source_name: *const ::core::ffi::c_char,
    );
    #[link_name = "c2rust_internal_varargs_vkd3d_shader_parser_warning_"]
    unsafe fn vkd3d_shader_parser_warning_(
        parser: *mut vkd3d_shader_parser,
        error: vkd3d_shader_error,
        function: *const ::core::ffi::c_char,
        format: *const ::core::ffi::c_char,
        _: *const crate::c2rust_stable_varargs::Slot,
    );
    unsafe fn bytecode_align(buffer: *mut vkd3d_bytecode_buffer) -> size_t;
    unsafe fn bytecode_put_bytes(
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
    unsafe fn vkd3d_shader_verror(
        context: *mut vkd3d_shader_message_context,
        location: *const vkd3d_shader_location,
        error: vkd3d_shader_error,
        function: *const ::core::ffi::c_char,
        format: *const ::core::ffi::c_char,
        args: crate::c2rust_stable_varargs::Arg,
    );
    unsafe fn free_dxbc_shader_desc(desc: *mut dxbc_shader_desc);
    unsafe fn shader_extract_from_dxbc(
        dxbc: *const vkd3d_shader_code,
        message_context: *mut vkd3d_shader_message_context,
        source_name: *const ::core::ffi::c_char,
        desc: *mut dxbc_shader_desc,
    ) -> ::core::ffi::c_int;
    unsafe fn dxbc_writer_add_section(
        dxbc: *mut dxbc_writer,
        tag: uint32_t,
        data: *const ::core::ffi::c_void,
        size: size_t,
    );
    unsafe fn dxbc_writer_init(dxbc: *mut dxbc_writer);
    unsafe fn dxbc_writer_write(
        dxbc: *mut dxbc_writer,
        code: *mut vkd3d_shader_code,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_dxbc_section_desc {
    pub tag: uint32_t,
    pub data: vkd3d_shader_code,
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
pub struct dxbc_shader_desc {
    pub byte_code: *const uint32_t,
    pub byte_code_size: size_t,
    pub is_dxil: bool,
    pub input_signature: vsir_signature,
    pub output_signature: vsir_signature,
    pub patch_constant_signature: vsir_signature,
    pub features: vsir_features,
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
pub struct vkd3d_shader_parser {
    pub message_context: *mut vkd3d_shader_message_context,
    pub location: vkd3d_shader_location,
    pub status: vkd3d_result,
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
pub struct C2Rust_Unnamed_2 {
    pub semantic: *const ::core::ffi::c_char,
    pub output: bool,
    pub shader_type: vkd3d_shader_type,
    pub r#type: vsir_register_type,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_3 {
    pub name: *const ::core::ffi::c_char,
    pub output: bool,
    pub shader_type: vkd3d_shader_type,
    pub semantic: vkd3d_shader_sysval_semantic,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_sm4_parser {
    pub start: *const uint32_t,
    pub end: *const uint32_t,
    pub ptr: *const uint32_t,
    pub program: *mut vsir_program,
    pub phase: vkd3d_shader_opcode,
    pub has_control_point_phase: bool,
    pub input_register_masks: [::core::ffi::c_uint; 32],
    pub output_register_masks: [::core::ffi::c_uint; 32],
    pub patch_constant_register_masks: [::core::ffi::c_uint; 32],
    pub input_index_ranges: sm4_index_range_array,
    pub output_index_ranges: sm4_index_range_array,
    pub patch_constant_index_ranges: sm4_index_range_array,
    pub lookup: vkd3d_sm4_lookup_tables,
    pub p: vkd3d_shader_parser,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_sm4_lookup_tables {
    pub opcode_info_from_sm4: [*const vkd3d_sm4_opcode_info; 235],
    pub opcode_info_from_vsir: [*const vkd3d_sm4_opcode_info; 337],
    pub register_type_info_from_sm4: [*const vkd3d_sm4_register_type_info; 42],
    pub register_type_info_from_vsir: [*const vkd3d_sm4_register_type_info; 58],
    pub stat_field_from_sm4: [*const vkd3d_sm4_stat_field_info; 235],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_sm4_stat_field_info {
    pub opcode: vkd3d_sm4_opcode,
    pub field: vkd3d_sm4_stat_field,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_sm4_stat_field(pub ::core::ffi::c_uint);
impl vkd3d_sm4_stat_field {
    pub const VKD3D_STAT_UNUSED: Self = Self(0);
    pub const VKD3D_STAT_INSTR_COUNT: Self = Self(1);
    pub const VKD3D_STAT_MOV: Self = Self(2);
    pub const VKD3D_STAT_MOVC: Self = Self(3);
    pub const VKD3D_STAT_CONV: Self = Self(4);
    pub const VKD3D_STAT_FLOAT: Self = Self(5);
    pub const VKD3D_STAT_INT: Self = Self(6);
    pub const VKD3D_STAT_UINT: Self = Self(7);
    pub const VKD3D_STAT_EMIT: Self = Self(8);
    pub const VKD3D_STAT_CUT: Self = Self(9);
    pub const VKD3D_STAT_SAMPLE: Self = Self(10);
    pub const VKD3D_STAT_SAMPLE_C: Self = Self(11);
    pub const VKD3D_STAT_SAMPLE_GRAD: Self = Self(12);
    pub const VKD3D_STAT_SAMPLE_BIAS: Self = Self(13);
    pub const VKD3D_STAT_LOAD: Self = Self(14);
    pub const VKD3D_STAT_STORE: Self = Self(15);
    pub const VKD3D_STAT_DCL_VERTICES_OUT: Self = Self(16);
    pub const VKD3D_STAT_DCL_INPUT_PRIMITIVE: Self = Self(17);
    pub const VKD3D_STAT_DCL_OUTPUT_TOPOLOGY: Self = Self(18);
    pub const VKD3D_STAT_DCL_GS_INSTANCES: Self = Self(19);
    pub const VKD3D_STAT_BITWISE: Self = Self(20);
    pub const VKD3D_STAT_ATOMIC: Self = Self(21);
    pub const VKD3D_STAT_TESS_DOMAIN: Self = Self(22);
    pub const VKD3D_STAT_TESS_PARTITIONING: Self = Self(23);
    pub const VKD3D_STAT_TESS_OUTPUT_PRIMITIVE: Self = Self(24);
    pub const VKD3D_STAT_TESS_CONTROL_POINT_COUNT: Self = Self(25);
    pub const VKD3D_STAT_BARRIER: Self = Self(26);
    pub const VKD3D_STAT_LOD: Self = Self(27);
    pub const VKD3D_STAT_GATHER: Self = Self(28);
    pub const VKD3D_STAT_TEMPS: Self = Self(29);
    pub const VKD3D_STAT_COUNT: Self = Self(30);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_sm4_opcode(pub ::core::ffi::c_uint);
impl vkd3d_sm4_opcode {
    pub const VKD3D_SM4_OP_ADD: Self = Self(0);
    pub const VKD3D_SM4_OP_AND: Self = Self(1);
    pub const VKD3D_SM4_OP_BREAK: Self = Self(2);
    pub const VKD3D_SM4_OP_BREAKC: Self = Self(3);
    pub const VKD3D_SM4_OP_CASE: Self = Self(6);
    pub const VKD3D_SM4_OP_CONTINUE: Self = Self(7);
    pub const VKD3D_SM4_OP_CONTINUEC: Self = Self(8);
    pub const VKD3D_SM4_OP_CUT: Self = Self(9);
    pub const VKD3D_SM4_OP_DEFAULT: Self = Self(10);
    pub const VKD3D_SM4_OP_DERIV_RTX: Self = Self(11);
    pub const VKD3D_SM4_OP_DERIV_RTY: Self = Self(12);
    pub const VKD3D_SM4_OP_DISCARD: Self = Self(13);
    pub const VKD3D_SM4_OP_DIV: Self = Self(14);
    pub const VKD3D_SM4_OP_DP2: Self = Self(15);
    pub const VKD3D_SM4_OP_DP3: Self = Self(16);
    pub const VKD3D_SM4_OP_DP4: Self = Self(17);
    pub const VKD3D_SM4_OP_ELSE: Self = Self(18);
    pub const VKD3D_SM4_OP_EMIT: Self = Self(19);
    pub const VKD3D_SM4_OP_ENDIF: Self = Self(21);
    pub const VKD3D_SM4_OP_ENDLOOP: Self = Self(22);
    pub const VKD3D_SM4_OP_ENDSWITCH: Self = Self(23);
    pub const VKD3D_SM4_OP_EQ: Self = Self(24);
    pub const VKD3D_SM4_OP_EXP: Self = Self(25);
    pub const VKD3D_SM4_OP_FRC: Self = Self(26);
    pub const VKD3D_SM4_OP_FTOI: Self = Self(27);
    pub const VKD3D_SM4_OP_FTOU: Self = Self(28);
    pub const VKD3D_SM4_OP_GE: Self = Self(29);
    pub const VKD3D_SM4_OP_IADD: Self = Self(30);
    pub const VKD3D_SM4_OP_IF: Self = Self(31);
    pub const VKD3D_SM4_OP_IEQ: Self = Self(32);
    pub const VKD3D_SM4_OP_IGE: Self = Self(33);
    pub const VKD3D_SM4_OP_ILT: Self = Self(34);
    pub const VKD3D_SM4_OP_IMAD: Self = Self(35);
    pub const VKD3D_SM4_OP_IMAX: Self = Self(36);
    pub const VKD3D_SM4_OP_IMIN: Self = Self(37);
    pub const VKD3D_SM4_OP_IMUL: Self = Self(38);
    pub const VKD3D_SM4_OP_INE: Self = Self(39);
    pub const VKD3D_SM4_OP_INEG: Self = Self(40);
    pub const VKD3D_SM4_OP_ISHL: Self = Self(41);
    pub const VKD3D_SM4_OP_ISHR: Self = Self(42);
    pub const VKD3D_SM4_OP_ITOF: Self = Self(43);
    pub const VKD3D_SM4_OP_LABEL: Self = Self(44);
    pub const VKD3D_SM4_OP_LD: Self = Self(45);
    pub const VKD3D_SM4_OP_LD2DMS: Self = Self(46);
    pub const VKD3D_SM4_OP_LOG: Self = Self(47);
    pub const VKD3D_SM4_OP_LOOP: Self = Self(48);
    pub const VKD3D_SM4_OP_LT: Self = Self(49);
    pub const VKD3D_SM4_OP_MAD: Self = Self(50);
    pub const VKD3D_SM4_OP_MIN: Self = Self(51);
    pub const VKD3D_SM4_OP_MAX: Self = Self(52);
    pub const VKD3D_SM4_OP_SHADER_DATA: Self = Self(53);
    pub const VKD3D_SM4_OP_MOV: Self = Self(54);
    pub const VKD3D_SM4_OP_MOVC: Self = Self(55);
    pub const VKD3D_SM4_OP_MUL: Self = Self(56);
    pub const VKD3D_SM4_OP_NE: Self = Self(57);
    pub const VKD3D_SM4_OP_NOP: Self = Self(58);
    pub const VKD3D_SM4_OP_NOT: Self = Self(59);
    pub const VKD3D_SM4_OP_OR: Self = Self(60);
    pub const VKD3D_SM4_OP_RESINFO: Self = Self(61);
    pub const VKD3D_SM4_OP_RET: Self = Self(62);
    pub const VKD3D_SM4_OP_RETC: Self = Self(63);
    pub const VKD3D_SM4_OP_ROUND_NE: Self = Self(64);
    pub const VKD3D_SM4_OP_ROUND_NI: Self = Self(65);
    pub const VKD3D_SM4_OP_ROUND_PI: Self = Self(66);
    pub const VKD3D_SM4_OP_ROUND_Z: Self = Self(67);
    pub const VKD3D_SM4_OP_RSQ: Self = Self(68);
    pub const VKD3D_SM4_OP_SAMPLE: Self = Self(69);
    pub const VKD3D_SM4_OP_SAMPLE_C: Self = Self(70);
    pub const VKD3D_SM4_OP_SAMPLE_C_LZ: Self = Self(71);
    pub const VKD3D_SM4_OP_SAMPLE_LOD: Self = Self(72);
    pub const VKD3D_SM4_OP_SAMPLE_GRAD: Self = Self(73);
    pub const VKD3D_SM4_OP_SAMPLE_B: Self = Self(74);
    pub const VKD3D_SM4_OP_SQRT: Self = Self(75);
    pub const VKD3D_SM4_OP_SWITCH: Self = Self(76);
    pub const VKD3D_SM4_OP_SINCOS: Self = Self(77);
    pub const VKD3D_SM4_OP_UDIV: Self = Self(78);
    pub const VKD3D_SM4_OP_ULT: Self = Self(79);
    pub const VKD3D_SM4_OP_UGE: Self = Self(80);
    pub const VKD3D_SM4_OP_UMUL: Self = Self(81);
    pub const VKD3D_SM4_OP_UMAX: Self = Self(83);
    pub const VKD3D_SM4_OP_UMIN: Self = Self(84);
    pub const VKD3D_SM4_OP_USHR: Self = Self(85);
    pub const VKD3D_SM4_OP_UTOF: Self = Self(86);
    pub const VKD3D_SM4_OP_XOR: Self = Self(87);
    pub const VKD3D_SM4_OP_DCL_RESOURCE: Self = Self(88);
    pub const VKD3D_SM4_OP_DCL_CONSTANT_BUFFER: Self = Self(89);
    pub const VKD3D_SM4_OP_DCL_SAMPLER: Self = Self(90);
    pub const VKD3D_SM4_OP_DCL_INDEX_RANGE: Self = Self(91);
    pub const VKD3D_SM4_OP_DCL_OUTPUT_TOPOLOGY: Self = Self(92);
    pub const VKD3D_SM4_OP_DCL_INPUT_PRIMITIVE: Self = Self(93);
    pub const VKD3D_SM4_OP_DCL_VERTICES_OUT: Self = Self(94);
    pub const VKD3D_SM4_OP_DCL_INPUT: Self = Self(95);
    pub const VKD3D_SM4_OP_DCL_INPUT_SGV: Self = Self(96);
    pub const VKD3D_SM4_OP_DCL_INPUT_SIV: Self = Self(97);
    pub const VKD3D_SM4_OP_DCL_INPUT_PS: Self = Self(98);
    pub const VKD3D_SM4_OP_DCL_INPUT_PS_SGV: Self = Self(99);
    pub const VKD3D_SM4_OP_DCL_INPUT_PS_SIV: Self = Self(100);
    pub const VKD3D_SM4_OP_DCL_OUTPUT: Self = Self(101);
    pub const VKD3D_SM4_OP_DCL_OUTPUT_SGV: Self = Self(102);
    pub const VKD3D_SM4_OP_DCL_OUTPUT_SIV: Self = Self(103);
    pub const VKD3D_SM4_OP_DCL_TEMPS: Self = Self(104);
    pub const VKD3D_SM4_OP_DCL_INDEXABLE_TEMP: Self = Self(105);
    pub const VKD3D_SM4_OP_DCL_GLOBAL_FLAGS: Self = Self(106);
    pub const VKD3D_SM4_OP_LOD: Self = Self(108);
    pub const VKD3D_SM4_OP_GATHER4: Self = Self(109);
    pub const VKD3D_SM4_OP_SAMPLE_POS: Self = Self(110);
    pub const VKD3D_SM4_OP_SAMPLE_INFO: Self = Self(111);
    pub const VKD3D_SM5_OP_HS_DECLS: Self = Self(113);
    pub const VKD3D_SM5_OP_HS_CONTROL_POINT_PHASE: Self = Self(114);
    pub const VKD3D_SM5_OP_HS_FORK_PHASE: Self = Self(115);
    pub const VKD3D_SM5_OP_HS_JOIN_PHASE: Self = Self(116);
    pub const VKD3D_SM5_OP_EMIT_STREAM: Self = Self(117);
    pub const VKD3D_SM5_OP_CUT_STREAM: Self = Self(118);
    pub const VKD3D_SM5_OP_FCALL: Self = Self(120);
    pub const VKD3D_SM5_OP_BUFINFO: Self = Self(121);
    pub const VKD3D_SM5_OP_DERIV_RTX_COARSE: Self = Self(122);
    pub const VKD3D_SM5_OP_DERIV_RTX_FINE: Self = Self(123);
    pub const VKD3D_SM5_OP_DERIV_RTY_COARSE: Self = Self(124);
    pub const VKD3D_SM5_OP_DERIV_RTY_FINE: Self = Self(125);
    pub const VKD3D_SM5_OP_GATHER4_C: Self = Self(126);
    pub const VKD3D_SM5_OP_GATHER4_PO: Self = Self(127);
    pub const VKD3D_SM5_OP_GATHER4_PO_C: Self = Self(128);
    pub const VKD3D_SM5_OP_RCP: Self = Self(129);
    pub const VKD3D_SM5_OP_F32TOF16: Self = Self(130);
    pub const VKD3D_SM5_OP_F16TOF32: Self = Self(131);
    pub const VKD3D_SM5_OP_COUNTBITS: Self = Self(134);
    pub const VKD3D_SM5_OP_FIRSTBIT_HI: Self = Self(135);
    pub const VKD3D_SM5_OP_FIRSTBIT_LO: Self = Self(136);
    pub const VKD3D_SM5_OP_FIRSTBIT_SHI: Self = Self(137);
    pub const VKD3D_SM5_OP_UBFE: Self = Self(138);
    pub const VKD3D_SM5_OP_IBFE: Self = Self(139);
    pub const VKD3D_SM5_OP_BFI: Self = Self(140);
    pub const VKD3D_SM5_OP_BFREV: Self = Self(141);
    pub const VKD3D_SM5_OP_SWAPC: Self = Self(142);
    pub const VKD3D_SM5_OP_DCL_STREAM: Self = Self(143);
    pub const VKD3D_SM5_OP_DCL_FUNCTION_BODY: Self = Self(144);
    pub const VKD3D_SM5_OP_DCL_FUNCTION_TABLE: Self = Self(145);
    pub const VKD3D_SM5_OP_DCL_INTERFACE: Self = Self(146);
    pub const VKD3D_SM5_OP_DCL_INPUT_CONTROL_POINT_COUNT: Self = Self(147);
    pub const VKD3D_SM5_OP_DCL_OUTPUT_CONTROL_POINT_COUNT: Self = Self(148);
    pub const VKD3D_SM5_OP_DCL_TESSELLATOR_DOMAIN: Self = Self(149);
    pub const VKD3D_SM5_OP_DCL_TESSELLATOR_PARTITIONING: Self = Self(150);
    pub const VKD3D_SM5_OP_DCL_TESSELLATOR_OUTPUT_PRIMITIVE: Self = Self(151);
    pub const VKD3D_SM5_OP_DCL_HS_MAX_TESSFACTOR: Self = Self(152);
    pub const VKD3D_SM5_OP_DCL_HS_FORK_PHASE_INSTANCE_COUNT: Self = Self(153);
    pub const VKD3D_SM5_OP_DCL_HS_JOIN_PHASE_INSTANCE_COUNT: Self = Self(154);
    pub const VKD3D_SM5_OP_DCL_THREAD_GROUP: Self = Self(155);
    pub const VKD3D_SM5_OP_DCL_UAV_TYPED: Self = Self(156);
    pub const VKD3D_SM5_OP_DCL_UAV_RAW: Self = Self(157);
    pub const VKD3D_SM5_OP_DCL_UAV_STRUCTURED: Self = Self(158);
    pub const VKD3D_SM5_OP_DCL_TGSM_RAW: Self = Self(159);
    pub const VKD3D_SM5_OP_DCL_TGSM_STRUCTURED: Self = Self(160);
    pub const VKD3D_SM5_OP_DCL_RESOURCE_RAW: Self = Self(161);
    pub const VKD3D_SM5_OP_DCL_RESOURCE_STRUCTURED: Self = Self(162);
    pub const VKD3D_SM5_OP_LD_UAV_TYPED: Self = Self(163);
    pub const VKD3D_SM5_OP_STORE_UAV_TYPED: Self = Self(164);
    pub const VKD3D_SM5_OP_LD_RAW: Self = Self(165);
    pub const VKD3D_SM5_OP_STORE_RAW: Self = Self(166);
    pub const VKD3D_SM5_OP_LD_STRUCTURED: Self = Self(167);
    pub const VKD3D_SM5_OP_STORE_STRUCTURED: Self = Self(168);
    pub const VKD3D_SM5_OP_ATOMIC_AND: Self = Self(169);
    pub const VKD3D_SM5_OP_ATOMIC_OR: Self = Self(170);
    pub const VKD3D_SM5_OP_ATOMIC_XOR: Self = Self(171);
    pub const VKD3D_SM5_OP_ATOMIC_CMP_STORE: Self = Self(172);
    pub const VKD3D_SM5_OP_ATOMIC_IADD: Self = Self(173);
    pub const VKD3D_SM5_OP_ATOMIC_IMAX: Self = Self(174);
    pub const VKD3D_SM5_OP_ATOMIC_IMIN: Self = Self(175);
    pub const VKD3D_SM5_OP_ATOMIC_UMAX: Self = Self(176);
    pub const VKD3D_SM5_OP_ATOMIC_UMIN: Self = Self(177);
    pub const VKD3D_SM5_OP_IMM_ATOMIC_ALLOC: Self = Self(178);
    pub const VKD3D_SM5_OP_IMM_ATOMIC_CONSUME: Self = Self(179);
    pub const VKD3D_SM5_OP_IMM_ATOMIC_IADD: Self = Self(180);
    pub const VKD3D_SM5_OP_IMM_ATOMIC_AND: Self = Self(181);
    pub const VKD3D_SM5_OP_IMM_ATOMIC_OR: Self = Self(182);
    pub const VKD3D_SM5_OP_IMM_ATOMIC_XOR: Self = Self(183);
    pub const VKD3D_SM5_OP_IMM_ATOMIC_EXCH: Self = Self(184);
    pub const VKD3D_SM5_OP_IMM_ATOMIC_CMP_EXCH: Self = Self(185);
    pub const VKD3D_SM5_OP_IMM_ATOMIC_IMAX: Self = Self(186);
    pub const VKD3D_SM5_OP_IMM_ATOMIC_IMIN: Self = Self(187);
    pub const VKD3D_SM5_OP_IMM_ATOMIC_UMAX: Self = Self(188);
    pub const VKD3D_SM5_OP_IMM_ATOMIC_UMIN: Self = Self(189);
    pub const VKD3D_SM5_OP_SYNC: Self = Self(190);
    pub const VKD3D_SM5_OP_DADD: Self = Self(191);
    pub const VKD3D_SM5_OP_DMAX: Self = Self(192);
    pub const VKD3D_SM5_OP_DMIN: Self = Self(193);
    pub const VKD3D_SM5_OP_DMUL: Self = Self(194);
    pub const VKD3D_SM5_OP_DEQ: Self = Self(195);
    pub const VKD3D_SM5_OP_DGE: Self = Self(196);
    pub const VKD3D_SM5_OP_DLT: Self = Self(197);
    pub const VKD3D_SM5_OP_DNE: Self = Self(198);
    pub const VKD3D_SM5_OP_DMOV: Self = Self(199);
    pub const VKD3D_SM5_OP_DMOVC: Self = Self(200);
    pub const VKD3D_SM5_OP_DTOF: Self = Self(201);
    pub const VKD3D_SM5_OP_FTOD: Self = Self(202);
    pub const VKD3D_SM5_OP_EVAL_SAMPLE_INDEX: Self = Self(204);
    pub const VKD3D_SM5_OP_EVAL_CENTROID: Self = Self(205);
    pub const VKD3D_SM5_OP_DCL_GS_INSTANCES: Self = Self(206);
    pub const VKD3D_SM5_OP_DDIV: Self = Self(210);
    pub const VKD3D_SM5_OP_DFMA: Self = Self(211);
    pub const VKD3D_SM5_OP_DRCP: Self = Self(212);
    pub const VKD3D_SM5_OP_MSAD: Self = Self(213);
    pub const VKD3D_SM5_OP_DTOI: Self = Self(214);
    pub const VKD3D_SM5_OP_DTOU: Self = Self(215);
    pub const VKD3D_SM5_OP_ITOD: Self = Self(216);
    pub const VKD3D_SM5_OP_UTOD: Self = Self(217);
    pub const VKD3D_SM5_OP_GATHER4_S: Self = Self(219);
    pub const VKD3D_SM5_OP_GATHER4_C_S: Self = Self(220);
    pub const VKD3D_SM5_OP_GATHER4_PO_S: Self = Self(221);
    pub const VKD3D_SM5_OP_GATHER4_PO_C_S: Self = Self(222);
    pub const VKD3D_SM5_OP_LD_S: Self = Self(223);
    pub const VKD3D_SM5_OP_LD2DMS_S: Self = Self(224);
    pub const VKD3D_SM5_OP_LD_UAV_TYPED_S: Self = Self(225);
    pub const VKD3D_SM5_OP_LD_RAW_S: Self = Self(226);
    pub const VKD3D_SM5_OP_LD_STRUCTURED_S: Self = Self(227);
    pub const VKD3D_SM5_OP_SAMPLE_LOD_S: Self = Self(228);
    pub const VKD3D_SM5_OP_SAMPLE_C_LZ_S: Self = Self(229);
    pub const VKD3D_SM5_OP_SAMPLE_CL_S: Self = Self(230);
    pub const VKD3D_SM5_OP_SAMPLE_B_CL_S: Self = Self(231);
    pub const VKD3D_SM5_OP_SAMPLE_GRAD_CL_S: Self = Self(232);
    pub const VKD3D_SM5_OP_SAMPLE_C_CL_S: Self = Self(233);
    pub const VKD3D_SM5_OP_CHECK_ACCESS_FULLY_MAPPED: Self = Self(234);
    pub const VKD3D_SM4_OP_COUNT: Self = Self(235);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_sm4_register_type_info {
    pub sm4_type: vkd3d_sm4_register_type,
    pub vsir_type: vsir_register_type,
    pub default_src_swizzle_type: vkd3d_sm4_swizzle_type,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_sm4_swizzle_type(pub ::core::ffi::c_uint);
impl vkd3d_sm4_swizzle_type {
    pub const VKD3D_SM4_SWIZZLE_NONE: Self = Self(0);
    pub const VKD3D_SM4_SWIZZLE_VEC4: Self = Self(1);
    pub const VKD3D_SM4_SWIZZLE_SCALAR: Self = Self(2);
    pub const VKD3D_SM4_SWIZZLE_DEFAULT: Self = Self(4294967294);
    pub const VKD3D_SM4_SWIZZLE_INVALID: Self = Self(4294967295);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_sm4_register_type(pub ::core::ffi::c_uint);
impl vkd3d_sm4_register_type {
    pub const VKD3D_SM4_RT_TEMP: Self = Self(0);
    pub const VKD3D_SM4_RT_INPUT: Self = Self(1);
    pub const VKD3D_SM4_RT_OUTPUT: Self = Self(2);
    pub const VKD3D_SM4_RT_INDEXABLE_TEMP: Self = Self(3);
    pub const VKD3D_SM4_RT_IMMCONST: Self = Self(4);
    pub const VKD3D_SM4_RT_IMMCONST64: Self = Self(5);
    pub const VKD3D_SM4_RT_SAMPLER: Self = Self(6);
    pub const VKD3D_SM4_RT_RESOURCE: Self = Self(7);
    pub const VKD3D_SM4_RT_CONSTBUFFER: Self = Self(8);
    pub const VKD3D_SM4_RT_IMMCONSTBUFFER: Self = Self(9);
    pub const VKD3D_SM4_RT_PRIMID: Self = Self(11);
    pub const VKD3D_SM4_RT_DEPTHOUT: Self = Self(12);
    pub const VKD3D_SM4_RT_NULL: Self = Self(13);
    pub const VKD3D_SM4_RT_RASTERIZER: Self = Self(14);
    pub const VKD3D_SM4_RT_OMASK: Self = Self(15);
    pub const VKD3D_SM5_RT_STREAM: Self = Self(16);
    pub const VKD3D_SM5_RT_FUNCTION_BODY: Self = Self(17);
    pub const VKD3D_SM5_RT_FUNCTION_POINTER: Self = Self(19);
    pub const VKD3D_SM5_RT_OUTPUT_CONTROL_POINT_ID: Self = Self(22);
    pub const VKD3D_SM5_RT_FORK_INSTANCE_ID: Self = Self(23);
    pub const VKD3D_SM5_RT_JOIN_INSTANCE_ID: Self = Self(24);
    pub const VKD3D_SM5_RT_INPUT_CONTROL_POINT: Self = Self(25);
    pub const VKD3D_SM5_RT_OUTPUT_CONTROL_POINT: Self = Self(26);
    pub const VKD3D_SM5_RT_PATCH_CONSTANT_DATA: Self = Self(27);
    pub const VKD3D_SM5_RT_DOMAIN_LOCATION: Self = Self(28);
    pub const VKD3D_SM5_RT_UAV: Self = Self(30);
    pub const VKD3D_SM5_RT_SHARED_MEMORY: Self = Self(31);
    pub const VKD3D_SM5_RT_THREAD_ID: Self = Self(32);
    pub const VKD3D_SM5_RT_THREAD_GROUP_ID: Self = Self(33);
    pub const VKD3D_SM5_RT_LOCAL_THREAD_ID: Self = Self(34);
    pub const VKD3D_SM5_RT_COVERAGE: Self = Self(35);
    pub const VKD3D_SM5_RT_LOCAL_THREAD_INDEX: Self = Self(36);
    pub const VKD3D_SM5_RT_GS_INSTANCE_ID: Self = Self(37);
    pub const VKD3D_SM5_RT_DEPTHOUT_GREATER_EQUAL: Self = Self(38);
    pub const VKD3D_SM5_RT_DEPTHOUT_LESS_EQUAL: Self = Self(39);
    pub const VKD3D_SM5_RT_OUTPUT_STENCIL_REF: Self = Self(41);
    pub const VKD3D_SM4_REGISTER_TYPE_COUNT: Self = Self(42);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_sm4_opcode_info {
    pub opcode: vkd3d_sm4_opcode,
    pub handler_idx: vkd3d_shader_opcode,
    pub dst_info: [::core::ffi::c_char; 2],
    pub src_info: [::core::ffi::c_char; 6],
    pub read_opcode_func: Option<
        unsafe extern "C" fn(
            *mut vkd3d_shader_instruction,
            uint32_t,
            uint32_t,
            *const uint32_t,
            ::core::ffi::c_uint,
            *mut vkd3d_shader_sm4_parser,
        ) -> (),
    >,
    pub is_conditional_op: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sm4_index_range_array {
    pub count: ::core::ffi::c_uint,
    pub ranges: [sm4_index_range; 64],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sm4_index_range {
    pub index: ::core::ffi::c_uint,
    pub count: ::core::ffi::c_uint,
    pub mask: ::core::ffi::c_uint,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_sm4_dimension(pub ::core::ffi::c_uint);
impl vkd3d_sm4_dimension {
    pub const VKD3D_SM4_DIMENSION_NONE: Self = Self(0);
    pub const VKD3D_SM4_DIMENSION_SCALAR: Self = Self(1);
    pub const VKD3D_SM4_DIMENSION_VEC4: Self = Self(2);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_sm4_extended_operand_type(pub ::core::ffi::c_uint);
impl vkd3d_sm4_extended_operand_type {
    pub const VKD3D_SM4_EXTENDED_OPERAND_NONE: Self = Self(0);
    pub const VKD3D_SM4_EXTENDED_OPERAND_MODIFIER: Self = Self(1);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_sm4_register_precision(pub ::core::ffi::c_uint);
impl vkd3d_sm4_register_precision {
    pub const VKD3D_SM4_REGISTER_PRECISION_DEFAULT: Self = Self(0);
    pub const VKD3D_SM4_REGISTER_PRECISION_MIN_FLOAT_16: Self = Self(1);
    pub const VKD3D_SM4_REGISTER_PRECISION_MIN_FLOAT_10: Self = Self(2);
    pub const VKD3D_SM4_REGISTER_PRECISION_MIN_INT_16: Self = Self(4);
    pub const VKD3D_SM4_REGISTER_PRECISION_MIN_UINT_16: Self = Self(5);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_sm4_register_modifier(pub ::core::ffi::c_uint);
impl vkd3d_sm4_register_modifier {
    pub const VKD3D_SM4_REGISTER_MODIFIER_NONE: Self = Self(0);
    pub const VKD3D_SM4_REGISTER_MODIFIER_NEGATE: Self = Self(1);
    pub const VKD3D_SM4_REGISTER_MODIFIER_ABS: Self = Self(2);
    pub const VKD3D_SM4_REGISTER_MODIFIER_ABS_NEGATE: Self = Self(3);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_sm4_resource_type(pub ::core::ffi::c_uint);
impl vkd3d_sm4_resource_type {
    pub const VKD3D_SM4_RESOURCE_BUFFER: Self = Self(1);
    pub const VKD3D_SM4_RESOURCE_TEXTURE_1D: Self = Self(2);
    pub const VKD3D_SM4_RESOURCE_TEXTURE_2D: Self = Self(3);
    pub const VKD3D_SM4_RESOURCE_TEXTURE_2DMS: Self = Self(4);
    pub const VKD3D_SM4_RESOURCE_TEXTURE_3D: Self = Self(5);
    pub const VKD3D_SM4_RESOURCE_TEXTURE_CUBE: Self = Self(6);
    pub const VKD3D_SM4_RESOURCE_TEXTURE_1DARRAY: Self = Self(7);
    pub const VKD3D_SM4_RESOURCE_TEXTURE_2DARRAY: Self = Self(8);
    pub const VKD3D_SM4_RESOURCE_TEXTURE_2DMSARRAY: Self = Self(9);
    pub const VKD3D_SM4_RESOURCE_TEXTURE_CUBEARRAY: Self = Self(10);
    pub const VKD3D_SM4_RESOURCE_RAW_BUFFER: Self = Self(11);
    pub const VKD3D_SM4_RESOURCE_STRUCTURED_BUFFER: Self = Self(12);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_sm4_data_type(pub ::core::ffi::c_uint);
impl vkd3d_sm4_data_type {
    pub const VKD3D_SM4_DATA_UNORM: Self = Self(1);
    pub const VKD3D_SM4_DATA_SNORM: Self = Self(2);
    pub const VKD3D_SM4_DATA_INT: Self = Self(3);
    pub const VKD3D_SM4_DATA_UINT: Self = Self(4);
    pub const VKD3D_SM4_DATA_FLOAT: Self = Self(5);
    pub const VKD3D_SM4_DATA_MIXED: Self = Self(6);
    pub const VKD3D_SM4_DATA_DOUBLE: Self = Self(7);
    pub const VKD3D_SM4_DATA_CONTINUED: Self = Self(8);
    pub const VKD3D_SM4_DATA_UNUSED: Self = Self(9);
}
#[derive(Copy, Clone, ::c2rust_bitfields::BitfieldStruct)]
#[repr(C)]
pub struct C2Rust_Unnamed_4 {
    #[bitfield(name = "u", ty = "::core::ffi::c_int", bits = "0..=3")]
    #[bitfield(name = "v", ty = "::core::ffi::c_int", bits = "4..=7")]
    #[bitfield(name = "w", ty = "::core::ffi::c_int", bits = "8..=11")]
    pub u_v_w: [u8; 2],
    #[bitfield(padding)]
    pub c2rust_padding: [u8; 2],
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_sm4_instruction_modifier(pub ::core::ffi::c_uint);
impl vkd3d_sm4_instruction_modifier {
    pub const VKD3D_SM4_MODIFIER_AOFFIMMI: Self = Self(1);
    pub const VKD3D_SM5_MODIFIER_RESOURCE_TYPE: Self = Self(2);
    pub const VKD3D_SM5_MODIFIER_DATA_TYPE: Self = Self(3);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_sm4_input_primitive_type(pub ::core::ffi::c_uint);
impl vkd3d_sm4_input_primitive_type {
    pub const VKD3D_SM4_INPUT_PT_POINT: Self = Self(1);
    pub const VKD3D_SM4_INPUT_PT_LINE: Self = Self(2);
    pub const VKD3D_SM4_INPUT_PT_TRIANGLE: Self = Self(3);
    pub const VKD3D_SM4_INPUT_PT_LINEADJ: Self = Self(6);
    pub const VKD3D_SM4_INPUT_PT_TRIANGLEADJ: Self = Self(7);
    pub const VKD3D_SM5_INPUT_PT_PATCH1: Self = Self(8);
    pub const VKD3D_SM5_INPUT_PT_PATCH2: Self = Self(9);
    pub const VKD3D_SM5_INPUT_PT_PATCH3: Self = Self(10);
    pub const VKD3D_SM5_INPUT_PT_PATCH4: Self = Self(11);
    pub const VKD3D_SM5_INPUT_PT_PATCH5: Self = Self(12);
    pub const VKD3D_SM5_INPUT_PT_PATCH6: Self = Self(13);
    pub const VKD3D_SM5_INPUT_PT_PATCH7: Self = Self(14);
    pub const VKD3D_SM5_INPUT_PT_PATCH8: Self = Self(15);
    pub const VKD3D_SM5_INPUT_PT_PATCH9: Self = Self(16);
    pub const VKD3D_SM5_INPUT_PT_PATCH10: Self = Self(17);
    pub const VKD3D_SM5_INPUT_PT_PATCH11: Self = Self(18);
    pub const VKD3D_SM5_INPUT_PT_PATCH12: Self = Self(19);
    pub const VKD3D_SM5_INPUT_PT_PATCH13: Self = Self(20);
    pub const VKD3D_SM5_INPUT_PT_PATCH14: Self = Self(21);
    pub const VKD3D_SM5_INPUT_PT_PATCH15: Self = Self(22);
    pub const VKD3D_SM5_INPUT_PT_PATCH16: Self = Self(23);
    pub const VKD3D_SM5_INPUT_PT_PATCH17: Self = Self(24);
    pub const VKD3D_SM5_INPUT_PT_PATCH18: Self = Self(25);
    pub const VKD3D_SM5_INPUT_PT_PATCH19: Self = Self(26);
    pub const VKD3D_SM5_INPUT_PT_PATCH20: Self = Self(27);
    pub const VKD3D_SM5_INPUT_PT_PATCH21: Self = Self(28);
    pub const VKD3D_SM5_INPUT_PT_PATCH22: Self = Self(29);
    pub const VKD3D_SM5_INPUT_PT_PATCH23: Self = Self(30);
    pub const VKD3D_SM5_INPUT_PT_PATCH24: Self = Self(31);
    pub const VKD3D_SM5_INPUT_PT_PATCH25: Self = Self(32);
    pub const VKD3D_SM5_INPUT_PT_PATCH26: Self = Self(33);
    pub const VKD3D_SM5_INPUT_PT_PATCH27: Self = Self(34);
    pub const VKD3D_SM5_INPUT_PT_PATCH28: Self = Self(35);
    pub const VKD3D_SM5_INPUT_PT_PATCH29: Self = Self(36);
    pub const VKD3D_SM5_INPUT_PT_PATCH30: Self = Self(37);
    pub const VKD3D_SM5_INPUT_PT_PATCH31: Self = Self(38);
    pub const VKD3D_SM5_INPUT_PT_PATCH32: Self = Self(39);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_5 {
    pub control_point_count: ::core::ffi::c_uint,
    pub vkd3d_type: vkd3d_primitive_type,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_sm4_output_primitive_type(pub ::core::ffi::c_uint);
impl vkd3d_sm4_output_primitive_type {
    pub const VKD3D_SM4_OUTPUT_PT_POINTLIST: Self = Self(1);
    pub const VKD3D_SM4_OUTPUT_PT_LINESTRIP: Self = Self(3);
    pub const VKD3D_SM4_OUTPUT_PT_TRIANGLESTRIP: Self = Self(5);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_sm4_shader_data_type(pub ::core::ffi::c_uint);
impl vkd3d_sm4_shader_data_type {
    pub const VKD3D_SM4_SHADER_DATA_IMMEDIATE_CONSTANT_BUFFER: Self = Self(3);
    pub const VKD3D_SM4_SHADER_DATA_MESSAGE: Self = Self(4);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dxbc_writer {
    pub section_count: ::core::ffi::c_uint,
    pub sections: [vkd3d_shader_dxbc_section_desc; 7],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct tpf_compiler {
    pub program: *mut vsir_program,
    pub location: vkd3d_shader_location,
    pub message_context: *mut vkd3d_shader_message_context,
    pub first_error: vkd3d_shader_error,
    pub lookup: vkd3d_sm4_lookup_tables,
    pub stat: *mut sm4_stat,
    pub buffer: *mut vkd3d_bytecode_buffer,
    pub dxbc: dxbc_writer,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sm4_stat {
    pub fields: [uint32_t; 30],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sm4_instruction {
    pub opcode: vkd3d_sm4_opcode,
    pub extra_bits: uint32_t,
    pub modifiers: [sm4_instruction_modifier; 1],
    pub modifier_count: ::core::ffi::c_uint,
    pub dsts: [vsir_dst_operand; 2],
    pub dst_count: ::core::ffi::c_uint,
    pub srcs: [vsir_src_operand; 5],
    pub src_count: ::core::ffi::c_uint,
    pub byte_stride: ::core::ffi::c_uint,
    pub idx: [uint32_t; 3],
    pub idx_count: ::core::ffi::c_uint,
    pub idx_srcs: [vsir_src_operand; 7],
    pub idx_src_count: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sm4_instruction_modifier {
    pub r#type: vkd3d_sm4_instruction_modifier,
    pub u: C2Rust_Unnamed_6,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2Rust_Unnamed_6 {
    pub aoffimmi: C2Rust_Unnamed_7,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_7 {
    pub u: ::core::ffi::c_int,
    pub v: ::core::ffi::c_int,
    pub w: ::core::ffi::c_int,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_sm4_sampler_mode(pub ::core::ffi::c_uint);
impl vkd3d_sm4_sampler_mode {
    pub const VKD3D_SM4_SAMPLER_DEFAULT: Self = Self(0);
    pub const VKD3D_SM4_SAMPLER_COMPARISON: Self = Self(1);
}
pub const VKD3D_DEBUG_ENV_NAME: [::core::ffi::c_char; 19] = unsafe {
    ::core::mem::transmute::<
        [u8; 19],
        [::core::ffi::c_char; 19],
    >(*b"VKD3D_SHADER_DEBUG\0")
};
pub const SIZE_MAX: ::core::ffi::c_ulong = 18446744073709551615 as ::core::ffi::c_ulong;
pub const CHAR_BIT: ::core::ffi::c_int = __CHAR_BIT__;
pub const r#true: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const r#false: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
pub const TAG_ISG1: uint32_t = 'I' as ::core::ffi::c_int as uint32_t
    | ('S' as ::core::ffi::c_int as uint32_t) << 8 as ::core::ffi::c_int
    | ('G' as ::core::ffi::c_int as uint32_t) << 16 as ::core::ffi::c_int
    | ('1' as ::core::ffi::c_int as uint32_t) << 24 as ::core::ffi::c_int;
pub const TAG_ISGN: uint32_t = 'I' as ::core::ffi::c_int as uint32_t
    | ('S' as ::core::ffi::c_int as uint32_t) << 8 as ::core::ffi::c_int
    | ('G' as ::core::ffi::c_int as uint32_t) << 16 as ::core::ffi::c_int
    | ('N' as ::core::ffi::c_int as uint32_t) << 24 as ::core::ffi::c_int;
pub const TAG_OSG1: uint32_t = 'O' as ::core::ffi::c_int as uint32_t
    | ('S' as ::core::ffi::c_int as uint32_t) << 8 as ::core::ffi::c_int
    | ('G' as ::core::ffi::c_int as uint32_t) << 16 as ::core::ffi::c_int
    | ('1' as ::core::ffi::c_int as uint32_t) << 24 as ::core::ffi::c_int;
pub const TAG_OSG5: uint32_t = 'O' as ::core::ffi::c_int as uint32_t
    | ('S' as ::core::ffi::c_int as uint32_t) << 8 as ::core::ffi::c_int
    | ('G' as ::core::ffi::c_int as uint32_t) << 16 as ::core::ffi::c_int
    | ('5' as ::core::ffi::c_int as uint32_t) << 24 as ::core::ffi::c_int;
pub const TAG_OSGN: uint32_t = 'O' as ::core::ffi::c_int as uint32_t
    | ('S' as ::core::ffi::c_int as uint32_t) << 8 as ::core::ffi::c_int
    | ('G' as ::core::ffi::c_int as uint32_t) << 16 as ::core::ffi::c_int
    | ('N' as ::core::ffi::c_int as uint32_t) << 24 as ::core::ffi::c_int;
pub const TAG_PCSG: uint32_t = 'P' as ::core::ffi::c_int as uint32_t
    | ('C' as ::core::ffi::c_int as uint32_t) << 8 as ::core::ffi::c_int
    | ('S' as ::core::ffi::c_int as uint32_t) << 16 as ::core::ffi::c_int
    | ('G' as ::core::ffi::c_int as uint32_t) << 24 as ::core::ffi::c_int;
pub const TAG_PSG1: uint32_t = 'P' as ::core::ffi::c_int as uint32_t
    | ('S' as ::core::ffi::c_int as uint32_t) << 8 as ::core::ffi::c_int
    | ('G' as ::core::ffi::c_int as uint32_t) << 16 as ::core::ffi::c_int
    | ('1' as ::core::ffi::c_int as uint32_t) << 24 as ::core::ffi::c_int;
pub const TAG_RDEF: uint32_t = 'R' as ::core::ffi::c_int as uint32_t
    | ('D' as ::core::ffi::c_int as uint32_t) << 8 as ::core::ffi::c_int
    | ('E' as ::core::ffi::c_int as uint32_t) << 16 as ::core::ffi::c_int
    | ('F' as ::core::ffi::c_int as uint32_t) << 24 as ::core::ffi::c_int;
pub const TAG_SFI0: uint32_t = 'S' as ::core::ffi::c_int as uint32_t
    | ('F' as ::core::ffi::c_int as uint32_t) << 8 as ::core::ffi::c_int
    | ('I' as ::core::ffi::c_int as uint32_t) << 16 as ::core::ffi::c_int
    | ('0' as ::core::ffi::c_int as uint32_t) << 24 as ::core::ffi::c_int;
pub const TAG_SHDR: uint32_t = 'S' as ::core::ffi::c_int as uint32_t
    | ('H' as ::core::ffi::c_int as uint32_t) << 8 as ::core::ffi::c_int
    | ('D' as ::core::ffi::c_int as uint32_t) << 16 as ::core::ffi::c_int
    | ('R' as ::core::ffi::c_int as uint32_t) << 24 as ::core::ffi::c_int;
pub const TAG_STAT: uint32_t = 'S' as ::core::ffi::c_int as uint32_t
    | ('T' as ::core::ffi::c_int as uint32_t) << 8 as ::core::ffi::c_int
    | ('A' as ::core::ffi::c_int as uint32_t) << 16 as ::core::ffi::c_int
    | ('T' as ::core::ffi::c_int as uint32_t) << 24 as ::core::ffi::c_int;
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
unsafe extern "C" fn vkd3d_bitmask_is_contiguous(mut mask: ::core::ffi::c_uint) -> bool {
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    j = 0 as ::core::ffi::c_uint;
    while (i as usize)
        < ::core::mem::size_of::<::core::ffi::c_uint>().wrapping_mul(CHAR_BIT as usize)
    {
        if mask & (1 as ::core::ffi::c_uint) << i != 0 {
            j = j.wrapping_add(1);
        } else if j != 0 {
            break;
        }
        i = i.wrapping_add(1);
    }
    return vkd3d_popcount(mask) == j;
}
#[inline]
unsafe extern "C" fn vkd3d_make_u16(mut low: uint8_t, mut high: uint8_t) -> uint16_t {
    return (low as ::core::ffi::c_int
        | (high as uint16_t as ::core::ffi::c_int) << 8 as ::core::ffi::c_int)
        as uint16_t;
}
#[inline]
unsafe extern "C" fn vkd3d_make_u32(mut low: uint16_t, mut high: uint16_t) -> uint32_t {
    return low as uint32_t | (high as uint32_t) << 16 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn vkd3d_u32_compare(
    mut x: uint32_t,
    mut y: uint32_t,
) -> ::core::ffi::c_int {
    return (x > y) as ::core::ffi::c_int - (x < y) as ::core::ffi::c_int;
}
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
unsafe extern "C" fn ascii_strncasecmp(
    mut a: *const ::core::ffi::c_char,
    mut b: *const ::core::ffi::c_char,
    mut n: size_t,
) -> ::core::ffi::c_int {
    let mut c_a: ::core::ffi::c_int = 0;
    let mut c_b: ::core::ffi::c_int = 0;
    loop {
        let c2rust_fresh0 = n;
        n = n.wrapping_sub(1);
        if c2rust_fresh0 == 0 {
            break;
        }
        let c2rust_fresh1 = a;
        a = a.offset(1);
        c_a = ascii_tolower(*c2rust_fresh1 as ::core::ffi::c_int);
        let c2rust_fresh2 = b;
        b = b.offset(1);
        c_b = ascii_tolower(*c2rust_fresh2 as ::core::ffi::c_int);
        if c_a != c_b || c_a == 0 {
            return c_a - c_b;
        }
    }
    return 0 as ::core::ffi::c_int;
}
#[inline]
unsafe extern "C" fn ascii_strcasecmp(
    mut a: *const ::core::ffi::c_char,
    mut b: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut c_a: ::core::ffi::c_int = 0;
    let mut c_b: ::core::ffi::c_int = 0;
    loop {
        let c2rust_fresh3 = a;
        a = a.offset(1);
        c_a = ascii_tolower(*c2rust_fresh3 as ::core::ffi::c_int);
        let c2rust_fresh4 = b;
        b = b.offset(1);
        c_b = ascii_tolower(*c2rust_fresh4 as ::core::ffi::c_int);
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
pub const VKD3D_SHADER_SWIZZLE_MASK: ::core::ffi::c_uint = 0xff as ::core::ffi::c_uint;
#[inline]
unsafe extern "C" fn vkd3d_shader_create_swizzle(
    mut x: vkd3d_shader_swizzle_component,
    mut y: vkd3d_shader_swizzle_component,
    mut z: vkd3d_shader_swizzle_component,
    mut w: vkd3d_shader_swizzle_component,
) -> uint32_t {
    return (x.0 as uint32_t & VKD3D_SHADER_SWIZZLE_MASK as uint32_t)
        << (8 as ::core::ffi::c_uint).wrapping_mul(0 as ::core::ffi::c_uint)
        | (y.0 as uint32_t & VKD3D_SHADER_SWIZZLE_MASK as uint32_t)
            << (8 as ::core::ffi::c_uint).wrapping_mul(1 as ::core::ffi::c_uint)
        | (z.0 as uint32_t & VKD3D_SHADER_SWIZZLE_MASK as uint32_t)
            << (8 as ::core::ffi::c_uint).wrapping_mul(2 as ::core::ffi::c_uint)
        | (w.0 as uint32_t & VKD3D_SHADER_SWIZZLE_MASK as uint32_t)
            << (8 as ::core::ffi::c_uint).wrapping_mul(3 as ::core::ffi::c_uint);
}
pub const VKD3D_VEC4_SIZE: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn vkd3d_result_from_shader_error(
    mut e: vkd3d_shader_error,
) -> vkd3d_result {
    if e.0 == 0 {
        return vkd3d_result::VKD3D_OK;
    }
    match e {
        vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_OUT_OF_MEMORY => {
            return vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY;
        }
        vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_NOT_IMPLEMENTED => {
            return vkd3d_result::VKD3D_ERROR_NOT_IMPLEMENTED;
        }
        _ => return vkd3d_result::VKD3D_ERROR_INVALID_SHADER,
    };
}
#[inline]
unsafe extern "C" fn vsir_opcode_is_fork_or_join_phase(
    mut op: vkd3d_shader_opcode,
) -> bool {
    return op.0 == vkd3d_shader_opcode::VSIR_OP_HS_FORK_PHASE.0
        || op.0 == vkd3d_shader_opcode::VSIR_OP_HS_JOIN_PHASE.0;
}
#[inline]
unsafe extern "C" fn vsir_opcode_is_control_point_phase(
    mut op: vkd3d_shader_opcode,
) -> bool {
    return op.0 == vkd3d_shader_opcode::VSIR_OP_HS_CONTROL_POINT_PHASE.0;
}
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
pub const VKD3DSP_WRITEMASK_ALL: ::core::ffi::c_uint = 0xf as ::core::ffi::c_uint;
pub const VKD3DSI_INDEXED_DYNAMIC: ::core::ffi::c_int = 0x4 as ::core::ffi::c_int;
pub const VKD3DSI_RESINFO_UINT: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const VKD3DSI_SAMPLE_INFO_UINT: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const VKD3DSI_PRECISE_SHIFT: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const MAX_REG_OUTPUT: ::core::ffi::c_int = 32 as ::core::ffi::c_int;
#[inline]
unsafe extern "C" fn vsir_operand_is_descriptor(
    mut operand: *const vsir_operand,
) -> bool {
    match (*operand).r#type {
        vsir_register_type::VSIR_REGISTER_SAMPLER
        | vsir_register_type::VSIR_REGISTER_RESOURCE
        | vsir_register_type::VSIR_REGISTER_CONSTBUFFER
        | vsir_register_type::VSIR_REGISTER_UAV => return r#true != 0,
        _ => return r#false != 0,
    };
}
#[inline]
unsafe extern "C" fn vsir_operand_is_constant(mut operand: *const vsir_operand) -> bool {
    return (*operand).r#type.0 == vsir_register_type::VSIR_REGISTER_IMMCONST.0
        || (*operand).r#type.0 == vsir_register_type::VSIR_REGISTER_IMMCONST64.0;
}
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
unsafe extern "C" fn vsir_program_append(
    mut program: *mut vsir_program,
) -> *mut vkd3d_shader_instruction {
    return shader_instruction_array_append(&raw mut (*program).instructions);
}
#[inline]
unsafe extern "C" fn vsir_program_get_dst_operands(
    mut program: *mut vsir_program,
    mut count: ::core::ffi::c_uint,
) -> *mut vsir_dst_operand {
    let mut allocator: *mut vkd3d_shader_param_allocator = &raw mut (*program)
        .dst_operands;
    if !((*allocator).stride == ::core::mem::size_of::<vsir_dst_operand>()) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"vsir_program_get_dst_operands\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"allocator->stride == sizeof(struct vsir_dst_operand)\0"
                        .as_ptr() as *const ::core::ffi::c_char)
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    return shader_param_allocator_get(allocator, count as size_t)
        as *mut vsir_dst_operand;
}
#[inline]
unsafe extern "C" fn vsir_program_get_src_operands(
    mut program: *mut vsir_program,
    mut count: ::core::ffi::c_uint,
) -> *mut vsir_src_operand {
    let mut allocator: *mut vkd3d_shader_param_allocator = &raw mut (*program)
        .src_operands;
    if !((*allocator).stride == ::core::mem::size_of::<vsir_src_operand>()) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"vsir_program_get_src_operands\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"allocator->stride == sizeof(struct vsir_src_operand)\0"
                        .as_ptr() as *const ::core::ffi::c_char)
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    return shader_param_allocator_get(allocator, count as size_t)
        as *mut vsir_src_operand;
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
#[inline]
unsafe extern "C" fn put_string(
    mut buffer: *mut vkd3d_bytecode_buffer,
    mut string: *const ::core::ffi::c_char,
) -> size_t {
    return bytecode_put_bytes(
        buffer,
        string as *const ::core::ffi::c_void,
        strlen(string).wrapping_add(1 as size_t),
    );
}
#[inline]
unsafe extern "C" fn bytecode_get_size(
    mut buffer: *mut vkd3d_bytecode_buffer,
) -> size_t {
    return (*buffer).size;
}
#[inline]
unsafe extern "C" fn vsir_write_mask_64_from_32(mut write_mask32: uint32_t) -> uint32_t {
    match write_mask32 {
        3 => return VKD3DSP_WRITEMASK_0 as uint32_t,
        12 => return VKD3DSP_WRITEMASK_1 as uint32_t,
        15 => return VKD3DSP_WRITEMASK_0 as uint32_t | VKD3DSP_WRITEMASK_1 as uint32_t,
        _ => {
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"vsir_write_mask_64_from_32\0".as_ptr() as *const ::core::ffi::c_char,
                b"Invalid 32 bit writemask when converting to 64 bit: %#x.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (write_mask32) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            return VKD3DSP_WRITEMASK_0 as uint32_t;
        }
    };
}
#[inline]
unsafe extern "C" fn vsir_swizzle_64_from_32(mut swizzle32: uint32_t) -> uint32_t {
    match swizzle32 {
        16777472 => {
            return ((vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0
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
                as uint32_t;
        }
        50462976 => {
            return ((vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0
                as ::core::ffi::c_int)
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
                as uint32_t;
        }
        16777986 => {
            return ((vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Y.0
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
                as uint32_t;
        }
        50463490 => {
            return ((vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Y.0
                as ::core::ffi::c_int)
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
                as uint32_t;
        }
        _ => {
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"vsir_swizzle_64_from_32\0".as_ptr() as *const ::core::ffi::c_char,
                b"Invalid 32 bit swizzle when converting to 64 bit: %#x.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (swizzle32) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            return ((vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0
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
pub const DXBC_SFI0_REQUIRES_MINIMUM_PRECISION: ::core::ffi::c_uint = 0x10
    as ::core::ffi::c_uint;
pub const DXBC_SFI0_REQUIRES_STENCIL_REF: ::core::ffi::c_uint = 0x200
    as ::core::ffi::c_uint;
pub const DXBC_SFI0_REQUIRES_ROVS: ::core::ffi::c_uint = 0x1000 as ::core::ffi::c_uint;
pub const SM4_MAX_SRC_COUNT: ::core::ffi::c_int = 6 as ::core::ffi::c_int;
pub const SM4_MAX_DST_COUNT: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const VKD3D_SM4_PS: ::core::ffi::c_uint = 0;
pub const VKD3D_SM4_VS: ::core::ffi::c_uint = 1;
pub const VKD3D_SM4_GS: ::core::ffi::c_uint = 2;
pub const VKD3D_SM5_HS: ::core::ffi::c_uint = 3;
pub const VKD3D_SM5_DS: ::core::ffi::c_uint = 4;
pub const VKD3D_SM5_CS: ::core::ffi::c_uint = 5;
pub const VKD3D_SM4_LIB: ::core::ffi::c_uint = 0xfff0 as ::core::ffi::c_uint;
pub const VKD3D_SM4_INSTRUCTION_MODIFIER: ::core::ffi::c_uint = (0x1
    as ::core::ffi::c_uint) << 31 as ::core::ffi::c_int;
pub const VKD3D_SM4_MODIFIER_MASK: ::core::ffi::c_uint = 0x3f as ::core::ffi::c_uint;
pub const VKD3D_SM5_MODIFIER_DATA_TYPE_SHIFT: ::core::ffi::c_int = 6
    as ::core::ffi::c_int;
pub const VKD3D_SM5_MODIFIER_DATA_TYPE_MASK: ::core::ffi::c_uint = (0xffff
    as ::core::ffi::c_uint) << VKD3D_SM5_MODIFIER_DATA_TYPE_SHIFT;
pub const VKD3D_SM5_MODIFIER_RESOURCE_TYPE_SHIFT: ::core::ffi::c_int = 6
    as ::core::ffi::c_int;
pub const VKD3D_SM5_MODIFIER_RESOURCE_TYPE_MASK: ::core::ffi::c_uint = (0xf
    as ::core::ffi::c_uint) << VKD3D_SM5_MODIFIER_RESOURCE_TYPE_SHIFT;
pub const VKD3D_SM5_MODIFIER_RESOURCE_STRIDE_SHIFT: ::core::ffi::c_int = 11
    as ::core::ffi::c_int;
pub const VKD3D_SM5_MODIFIER_RESOURCE_STRIDE_MASK: ::core::ffi::c_uint = (0xfff
    as ::core::ffi::c_uint) << VKD3D_SM5_MODIFIER_RESOURCE_STRIDE_SHIFT;
pub const VKD3D_SM4_AOFFIMMI_U_SHIFT: ::core::ffi::c_int = 9 as ::core::ffi::c_int;
pub const VKD3D_SM4_AOFFIMMI_U_MASK: ::core::ffi::c_uint = (0xf as ::core::ffi::c_uint)
    << VKD3D_SM4_AOFFIMMI_U_SHIFT;
pub const VKD3D_SM4_AOFFIMMI_V_SHIFT: ::core::ffi::c_int = 13 as ::core::ffi::c_int;
pub const VKD3D_SM4_AOFFIMMI_V_MASK: ::core::ffi::c_uint = (0xf as ::core::ffi::c_uint)
    << VKD3D_SM4_AOFFIMMI_V_SHIFT;
pub const VKD3D_SM4_AOFFIMMI_W_SHIFT: ::core::ffi::c_int = 17 as ::core::ffi::c_int;
pub const VKD3D_SM4_AOFFIMMI_W_MASK: ::core::ffi::c_uint = (0xf as ::core::ffi::c_uint)
    << VKD3D_SM4_AOFFIMMI_W_SHIFT;
pub const VKD3D_SM4_INSTRUCTION_LENGTH_SHIFT: ::core::ffi::c_int = 24
    as ::core::ffi::c_int;
pub const VKD3D_SM4_INSTRUCTION_LENGTH_MASK: ::core::ffi::c_uint = (0x1f
    as ::core::ffi::c_uint) << VKD3D_SM4_INSTRUCTION_LENGTH_SHIFT;
pub const VKD3D_SM4_INSTRUCTION_FLAGS_SHIFT: ::core::ffi::c_int = 11
    as ::core::ffi::c_int;
pub const VKD3D_SM4_INSTRUCTION_FLAGS_MASK: ::core::ffi::c_uint = (0x7
    as ::core::ffi::c_uint) << VKD3D_SM4_INSTRUCTION_FLAGS_SHIFT;
pub const VKD3D_SM4_RESOURCE_TYPE_SHIFT: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const VKD3D_SM4_RESOURCE_TYPE_MASK: ::core::ffi::c_uint = (0xf
    as ::core::ffi::c_uint) << VKD3D_SM4_RESOURCE_TYPE_SHIFT;
pub const VKD3D_SM4_RESOURCE_SAMPLE_COUNT_SHIFT: ::core::ffi::c_int = 16
    as ::core::ffi::c_int;
pub const VKD3D_SM4_RESOURCE_SAMPLE_COUNT_MASK: ::core::ffi::c_uint = (0xf
    as ::core::ffi::c_uint) << VKD3D_SM4_RESOURCE_SAMPLE_COUNT_SHIFT;
pub const VKD3D_SM4_PRIMITIVE_TYPE_SHIFT: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const VKD3D_SM4_PRIMITIVE_TYPE_MASK: ::core::ffi::c_uint = (0x3f
    as ::core::ffi::c_uint) << VKD3D_SM4_PRIMITIVE_TYPE_SHIFT;
pub const VKD3D_SM4_INDEX_TYPE_SHIFT: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const VKD3D_SM4_INDEX_TYPE_MASK: ::core::ffi::c_uint = (0x1 as ::core::ffi::c_uint)
    << VKD3D_SM4_INDEX_TYPE_SHIFT;
pub const VKD3D_SM4_SAMPLER_MODE_SHIFT: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const VKD3D_SM4_SAMPLER_MODE_MASK: ::core::ffi::c_uint = (0xf as ::core::ffi::c_uint)
    << VKD3D_SM4_SAMPLER_MODE_SHIFT;
pub const VKD3D_SM4_SHADER_DATA_TYPE_SHIFT: ::core::ffi::c_int = 11
    as ::core::ffi::c_int;
pub const VKD3D_SM4_SHADER_DATA_TYPE_MASK: ::core::ffi::c_uint = (0xf
    as ::core::ffi::c_uint) << VKD3D_SM4_SHADER_DATA_TYPE_SHIFT;
pub const VKD3D_SM4_INTERPOLATION_MODE_SHIFT: ::core::ffi::c_int = 11
    as ::core::ffi::c_int;
pub const VKD3D_SM4_INTERPOLATION_MODE_MASK: ::core::ffi::c_uint = (0xf
    as ::core::ffi::c_uint) << VKD3D_SM4_INTERPOLATION_MODE_SHIFT;
pub const VKD3D_SM4_GLOBAL_FLAGS_SHIFT: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const VKD3D_SM4_GLOBAL_FLAGS_MASK: ::core::ffi::c_uint = (0x1ff
    as ::core::ffi::c_uint) << VKD3D_SM4_GLOBAL_FLAGS_SHIFT;
pub const VKD3D_SM5_PRECISE_SHIFT: ::core::ffi::c_int = 19 as ::core::ffi::c_int;
pub const VKD3D_SM5_PRECISE_MASK: ::core::ffi::c_uint = (0xf as ::core::ffi::c_uint)
    << VKD3D_SM5_PRECISE_SHIFT;
pub const VKD3D_SM5_CONTROL_POINT_COUNT_SHIFT: ::core::ffi::c_int = 11
    as ::core::ffi::c_int;
pub const VKD3D_SM5_CONTROL_POINT_COUNT_MASK: ::core::ffi::c_uint = (0xff
    as ::core::ffi::c_uint) << VKD3D_SM5_CONTROL_POINT_COUNT_SHIFT;
pub const VKD3D_SM5_FP_ARRAY_SIZE_SHIFT: ::core::ffi::c_int = 16 as ::core::ffi::c_int;
pub const VKD3D_SM5_FP_TABLE_COUNT_MASK: ::core::ffi::c_uint = 0xffff
    as ::core::ffi::c_uint;
pub const VKD3D_SM5_UAV_FLAGS_SHIFT: ::core::ffi::c_int = 15 as ::core::ffi::c_int;
pub const VKD3D_SM5_UAV_FLAGS_MASK: ::core::ffi::c_uint = (0x1ff as ::core::ffi::c_uint)
    << VKD3D_SM5_UAV_FLAGS_SHIFT;
pub const VKD3D_SM5_SYNC_FLAGS_SHIFT: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const VKD3D_SM5_SYNC_FLAGS_MASK: ::core::ffi::c_uint = (0xff as ::core::ffi::c_uint)
    << VKD3D_SM5_SYNC_FLAGS_SHIFT;
pub const VKD3D_SM5_TESSELLATOR_SHIFT: ::core::ffi::c_int = 11 as ::core::ffi::c_int;
pub const VKD3D_SM5_TESSELLATOR_MASK: ::core::ffi::c_uint = (0xf as ::core::ffi::c_uint)
    << VKD3D_SM5_TESSELLATOR_SHIFT;
pub const VKD3D_SM4_OPCODE_MASK: ::core::ffi::c_int = 0xff as ::core::ffi::c_int;
pub const VKD3D_SM4_EXTENDED_OPERAND: ::core::ffi::c_uint = (0x1 as ::core::ffi::c_uint)
    << 31 as ::core::ffi::c_int;
pub const VKD3D_SM4_EXTENDED_OPERAND_TYPE_MASK: ::core::ffi::c_uint = 0x3f
    as ::core::ffi::c_uint;
pub const VKD3D_SM4_REGISTER_MODIFIER_SHIFT: ::core::ffi::c_int = 6
    as ::core::ffi::c_int;
pub const VKD3D_SM4_REGISTER_MODIFIER_MASK: ::core::ffi::c_uint = (0xff
    as ::core::ffi::c_uint) << VKD3D_SM4_REGISTER_MODIFIER_SHIFT;
pub const VKD3D_SM4_REGISTER_PRECISION_SHIFT: ::core::ffi::c_int = 14
    as ::core::ffi::c_int;
pub const VKD3D_SM4_REGISTER_PRECISION_MASK: ::core::ffi::c_uint = (0x7
    as ::core::ffi::c_uint) << VKD3D_SM4_REGISTER_PRECISION_SHIFT;
pub const VKD3D_SM4_REGISTER_NON_UNIFORM_SHIFT: ::core::ffi::c_int = 17
    as ::core::ffi::c_int;
pub const VKD3D_SM4_REGISTER_NON_UNIFORM_MASK: ::core::ffi::c_uint = (0x1
    as ::core::ffi::c_uint) << VKD3D_SM4_REGISTER_NON_UNIFORM_SHIFT;
pub const VKD3D_SM4_ADDRESSING_SHIFT2: ::core::ffi::c_int = 28 as ::core::ffi::c_int;
pub const VKD3D_SM4_ADDRESSING_MASK2: ::core::ffi::c_uint = (0x3 as ::core::ffi::c_uint)
    << VKD3D_SM4_ADDRESSING_SHIFT2;
pub const VKD3D_SM4_ADDRESSING_SHIFT1: ::core::ffi::c_int = 25 as ::core::ffi::c_int;
pub const VKD3D_SM4_ADDRESSING_MASK1: ::core::ffi::c_uint = (0x3 as ::core::ffi::c_uint)
    << VKD3D_SM4_ADDRESSING_SHIFT1;
pub const VKD3D_SM4_ADDRESSING_SHIFT0: ::core::ffi::c_int = 22 as ::core::ffi::c_int;
pub const VKD3D_SM4_ADDRESSING_MASK0: ::core::ffi::c_uint = (0x3 as ::core::ffi::c_uint)
    << VKD3D_SM4_ADDRESSING_SHIFT0;
pub const VKD3D_SM4_REGISTER_ORDER_SHIFT: ::core::ffi::c_int = 20 as ::core::ffi::c_int;
pub const VKD3D_SM4_REGISTER_ORDER_MASK: ::core::ffi::c_uint = (0x3
    as ::core::ffi::c_uint) << VKD3D_SM4_REGISTER_ORDER_SHIFT;
pub const VKD3D_SM4_REGISTER_TYPE_SHIFT: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const VKD3D_SM4_REGISTER_TYPE_MASK: ::core::ffi::c_uint = (0xff
    as ::core::ffi::c_uint) << VKD3D_SM4_REGISTER_TYPE_SHIFT;
pub const VKD3D_SM4_SWIZZLE_TYPE_SHIFT: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const VKD3D_SM4_SWIZZLE_TYPE_MASK: ::core::ffi::c_uint = (0x3 as ::core::ffi::c_uint)
    << VKD3D_SM4_SWIZZLE_TYPE_SHIFT;
pub const VKD3D_SM4_DIMENSION_SHIFT: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const VKD3D_SM4_DIMENSION_MASK: ::core::ffi::c_uint = (0x3 as ::core::ffi::c_uint)
    << VKD3D_SM4_DIMENSION_SHIFT;
pub const VKD3D_SM4_WRITEMASK_SHIFT: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const VKD3D_SM4_WRITEMASK_MASK: ::core::ffi::c_uint = (0xf as ::core::ffi::c_uint)
    << VKD3D_SM4_WRITEMASK_SHIFT;
pub const VKD3D_SM4_SWIZZLE_SHIFT: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const VKD3D_SM4_SWIZZLE_MASK: ::core::ffi::c_uint = (0xff as ::core::ffi::c_uint)
    << VKD3D_SM4_SWIZZLE_SHIFT;
pub const VKD3D_SM4_SCALAR_DIM_SHIFT: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const VKD3D_SM4_SCALAR_DIM_MASK: ::core::ffi::c_uint = (0x3 as ::core::ffi::c_uint)
    << VKD3D_SM4_SCALAR_DIM_SHIFT;
pub const VKD3D_SM4_ADDRESSING_RELATIVE: ::core::ffi::c_int = 0x2 as ::core::ffi::c_int;
pub const VKD3D_SM4_ADDRESSING_OFFSET: ::core::ffi::c_int = 0x1 as ::core::ffi::c_int;
pub const VKD3D_SM4_INSTRUCTION_FLAG_SATURATE: ::core::ffi::c_int = 0x4
    as ::core::ffi::c_int;
pub const VKD3D_SM4_CONDITIONAL_NZ: ::core::ffi::c_uint = (0x1 as ::core::ffi::c_uint)
    << 18 as ::core::ffi::c_int;
unsafe extern "C" fn vsir_dimension_from_sm4_dimension(
    mut dim: vkd3d_sm4_dimension,
) -> vsir_dimension {
    match dim {
        vkd3d_sm4_dimension::VKD3D_SM4_DIMENSION_NONE => {
            return vsir_dimension::VSIR_DIMENSION_NONE;
        }
        vkd3d_sm4_dimension::VKD3D_SM4_DIMENSION_SCALAR => {
            return vsir_dimension::VSIR_DIMENSION_SCALAR;
        }
        vkd3d_sm4_dimension::VKD3D_SM4_DIMENSION_VEC4 => {
            return vsir_dimension::VSIR_DIMENSION_VEC4;
        }
        _ => {
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"vsir_dimension_from_sm4_dimension\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Unknown SM4 dimension %#x.\n\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (dim.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            return vsir_dimension::VSIR_DIMENSION_NONE;
        }
    };
}
unsafe extern "C" fn sm4_dimension_from_vsir_dimension(
    mut dim: vsir_dimension,
) -> vkd3d_sm4_dimension {
    match dim {
        vsir_dimension::VSIR_DIMENSION_NONE => {
            return vkd3d_sm4_dimension::VKD3D_SM4_DIMENSION_NONE;
        }
        vsir_dimension::VSIR_DIMENSION_SCALAR => {
            return vkd3d_sm4_dimension::VKD3D_SM4_DIMENSION_SCALAR;
        }
        vsir_dimension::VSIR_DIMENSION_VEC4 => {
            return vkd3d_sm4_dimension::VKD3D_SM4_DIMENSION_VEC4;
        }
        vsir_dimension::VSIR_DIMENSION_COUNT => {
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"sm4_dimension_from_vsir_dimension\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"%s:%u: Unreachable code reached.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (b"/source/libs/vkd3d-shader/tpf.c\0".as_ptr()
                            as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (555 as ::core::ffi::c_int) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            unreachable!();
        }
        _ => {}
    }
    let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
    let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel_0,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class_0,
        b"sm4_dimension_from_vsir_dimension\0".as_ptr() as *const ::core::ffi::c_char,
        b"%s:%u: Unreachable code reached.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (b"/source/libs/vkd3d-shader/tpf.c\0".as_ptr()
                    as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: (557 as ::core::ffi::c_int) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    unreachable!();
}
static mut output_primitive_type_table: [vkd3d_primitive_type; 6] = [
    vkd3d_primitive_type::VKD3D_PT_UNDEFINED,
    vkd3d_primitive_type::VKD3D_PT_POINTLIST,
    vkd3d_primitive_type::VKD3D_PT_UNDEFINED,
    vkd3d_primitive_type::VKD3D_PT_LINESTRIP,
    vkd3d_primitive_type::VKD3D_PT_UNDEFINED,
    vkd3d_primitive_type::VKD3D_PT_TRIANGLESTRIP,
];
static mut input_primitive_type_table: [C2Rust_Unnamed_5; 8] = [
    C2Rust_Unnamed_5 {
        control_point_count: 0,
        vkd3d_type: vkd3d_primitive_type::VKD3D_PT_UNDEFINED,
    },
    C2Rust_Unnamed_5 {
        control_point_count: 1 as ::core::ffi::c_uint,
        vkd3d_type: vkd3d_primitive_type::VKD3D_PT_POINTLIST,
    },
    C2Rust_Unnamed_5 {
        control_point_count: 2 as ::core::ffi::c_uint,
        vkd3d_type: vkd3d_primitive_type::VKD3D_PT_LINELIST,
    },
    C2Rust_Unnamed_5 {
        control_point_count: 3 as ::core::ffi::c_uint,
        vkd3d_type: vkd3d_primitive_type::VKD3D_PT_TRIANGLELIST,
    },
    C2Rust_Unnamed_5 {
        control_point_count: 0,
        vkd3d_type: vkd3d_primitive_type::VKD3D_PT_UNDEFINED,
    },
    C2Rust_Unnamed_5 {
        control_point_count: 0,
        vkd3d_type: vkd3d_primitive_type::VKD3D_PT_UNDEFINED,
    },
    C2Rust_Unnamed_5 {
        control_point_count: 4 as ::core::ffi::c_uint,
        vkd3d_type: vkd3d_primitive_type::VKD3D_PT_LINELIST_ADJ,
    },
    C2Rust_Unnamed_5 {
        control_point_count: 6 as ::core::ffi::c_uint,
        vkd3d_type: vkd3d_primitive_type::VKD3D_PT_TRIANGLELIST_ADJ,
    },
];
static mut sm4_input_primitive_type_table: [vkd3d_sm4_input_primitive_type; 13] = [
    vkd3d_sm4_input_primitive_type(0),
    vkd3d_sm4_input_primitive_type::VKD3D_SM4_INPUT_PT_POINT,
    vkd3d_sm4_input_primitive_type::VKD3D_SM4_INPUT_PT_LINE,
    vkd3d_sm4_input_primitive_type(0),
    vkd3d_sm4_input_primitive_type::VKD3D_SM4_INPUT_PT_TRIANGLE,
    vkd3d_sm4_input_primitive_type(0),
    vkd3d_sm4_input_primitive_type(0),
    vkd3d_sm4_input_primitive_type(0),
    vkd3d_sm4_input_primitive_type(0),
    vkd3d_sm4_input_primitive_type(0),
    vkd3d_sm4_input_primitive_type::VKD3D_SM4_INPUT_PT_LINEADJ,
    vkd3d_sm4_input_primitive_type(0),
    vkd3d_sm4_input_primitive_type::VKD3D_SM4_INPUT_PT_TRIANGLEADJ,
];
static mut sm4_output_primitive_type_table: [vkd3d_sm4_output_primitive_type; 6] = [
    vkd3d_sm4_output_primitive_type(0),
    vkd3d_sm4_output_primitive_type::VKD3D_SM4_OUTPUT_PT_POINTLIST,
    vkd3d_sm4_output_primitive_type(0),
    vkd3d_sm4_output_primitive_type::VKD3D_SM4_OUTPUT_PT_LINESTRIP,
    vkd3d_sm4_output_primitive_type(0),
    vkd3d_sm4_output_primitive_type::VKD3D_SM4_OUTPUT_PT_TRIANGLESTRIP,
];
static mut resource_type_table: [vkd3d_shader_resource_type; 13] = [
    vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_NONE,
    vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_BUFFER,
    vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_1D,
    vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_2D,
    vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_2DMS,
    vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_3D,
    vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_CUBE,
    vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_1DARRAY,
    vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_2DARRAY,
    vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_2DMSARRAY,
    vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_CUBEARRAY,
    vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_BUFFER,
    vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_BUFFER,
];
static mut data_type_table: [vsir_data_type; 10] = [
    vsir_data_type::VSIR_DATA_F32,
    vsir_data_type::VSIR_DATA_UNORM,
    vsir_data_type::VSIR_DATA_SNORM,
    vsir_data_type::VSIR_DATA_I32,
    vsir_data_type::VSIR_DATA_U32,
    vsir_data_type::VSIR_DATA_F32,
    vsir_data_type::VSIR_DATA_MIXED,
    vsir_data_type::VSIR_DATA_F64,
    vsir_data_type::VSIR_DATA_CONTINUED,
    vsir_data_type::VSIR_DATA_UNUSED,
];
unsafe extern "C" fn shader_is_sm_5_1(mut sm4: *const vkd3d_shader_sm4_parser) -> bool {
    let mut version: *const vkd3d_shader_version = &raw mut (*(*sm4).program)
        .shader_version;
    return (*version).major as ::core::ffi::c_int >= 5 as ::core::ffi::c_int
        && (*version).minor as ::core::ffi::c_int >= 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn shader_sm4_read_register_space(
    mut r#priv: *mut vkd3d_shader_sm4_parser,
    mut ptr: *mut *const uint32_t,
    mut end: *const uint32_t,
    mut register_space: *mut ::core::ffi::c_uint,
) -> bool {
    *register_space = 0 as ::core::ffi::c_uint;
    if !shader_is_sm_5_1(r#priv) {
        return r#true != 0;
    }
    if *ptr >= end {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"shader_sm4_read_register_space\0".as_ptr() as *const ::core::ffi::c_char,
            b"Invalid ptr %p >= end %p.\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (*ptr) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (end) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        return r#false != 0;
    }
    let c2rust_fresh12 = *ptr;
    *ptr = (*ptr).offset(1);
    *register_space = *c2rust_fresh12 as ::core::ffi::c_uint;
    return r#true != 0;
}
unsafe extern "C" fn shader_sm4_read_conditional_op(
    mut ins: *mut vkd3d_shader_instruction,
    mut opcode: uint32_t,
    mut opcode_token: uint32_t,
    mut tokens: *const uint32_t,
    mut token_count: ::core::ffi::c_uint,
    mut tpf: *mut vkd3d_shader_sm4_parser,
) {
    tpf_read_src_operand(
        tpf,
        &raw mut tokens,
        tokens.offset(token_count as isize),
        vsir_data_type::VSIR_DATA_U32,
        (*ins).src.offset(0isize),
    );
    (*ins).flags = (if opcode_token & VKD3D_SM4_CONDITIONAL_NZ as uint32_t != 0 {
        vkd3d_shader_conditional_op::VKD3D_SHADER_CONDITIONAL_OP_NZ.0
            as ::core::ffi::c_int
    } else {
        vkd3d_shader_conditional_op::VKD3D_SHADER_CONDITIONAL_OP_Z.0
            as ::core::ffi::c_int
    }) as uint32_t;
}
unsafe extern "C" fn shader_sm4_read_case_condition(
    mut ins: *mut vkd3d_shader_instruction,
    mut opcode: uint32_t,
    mut opcode_token: uint32_t,
    mut tokens: *const uint32_t,
    mut token_count: ::core::ffi::c_uint,
    mut tpf: *mut vkd3d_shader_sm4_parser,
) {
    tpf_read_src_operand(
        tpf,
        &raw mut tokens,
        tokens.offset(token_count as isize),
        vsir_data_type::VSIR_DATA_U32,
        (*ins).src.offset(0isize),
    );
    if (*(*ins).src.offset(0isize)).reg.r#type.0
        != vsir_register_type::VSIR_REGISTER_IMMCONST.0
    {
        vkd3d_shader_parser_error_(
            &raw mut (*tpf).p,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_INVALID_CASE_VALUE,
            b"shader_sm4_read_case_condition\0".as_ptr() as *const ::core::ffi::c_char,
            b"Switch case value is not a 32-bit immediate constant register.\0".as_ptr()
                as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
}
unsafe extern "C" fn shader_sm4_read_shader_data(
    mut ins: *mut vkd3d_shader_instruction,
    mut opcode: uint32_t,
    mut opcode_token: uint32_t,
    mut tokens: *const uint32_t,
    mut token_count: ::core::ffi::c_uint,
    mut r#priv: *mut vkd3d_shader_sm4_parser,
) {
    let mut icb: *mut vkd3d_shader_immediate_constant_buffer = ::core::ptr::null_mut::<
        vkd3d_shader_immediate_constant_buffer,
    >();
    let mut r#type: vkd3d_sm4_shader_data_type = vkd3d_sm4_shader_data_type(0);
    let mut icb_size: ::core::ffi::c_uint = 0;
    r#type = vkd3d_sm4_shader_data_type(
        ((opcode_token & VKD3D_SM4_SHADER_DATA_TYPE_MASK as uint32_t)
            >> VKD3D_SM4_SHADER_DATA_TYPE_SHIFT) as ::core::ffi::c_uint,
    );
    if r#type.0
        != vkd3d_sm4_shader_data_type::VKD3D_SM4_SHADER_DATA_IMMEDIATE_CONSTANT_BUFFER.0
    {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"shader_sm4_read_shader_data\0".as_ptr() as *const ::core::ffi::c_char,
            b"Ignoring shader data type %#x.\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (r#type.0) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        (*ins).opcode = vkd3d_shader_opcode::VSIR_OP_NOP;
        return;
    }
    tokens = tokens.offset(1);
    icb_size = token_count.wrapping_sub(1 as ::core::ffi::c_uint);
    if icb_size.wrapping_rem(4 as ::core::ffi::c_uint) != 0 {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"shader_sm4_read_shader_data\0".as_ptr() as *const ::core::ffi::c_char,
            b"Unexpected immediate constant buffer size %u.\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (icb_size) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        (*ins).opcode = vkd3d_shader_opcode::VSIR_OP_INVALID;
        return;
    }
    icb = vkd3d_malloc(
        ((::core::mem::offset_of!(vkd3d_shader_immediate_constant_buffer, data)
            as ::core::ffi::c_ulong)
            .wrapping_add(
                ((icb_size) as ::core::ffi::c_ulong)
                    .wrapping_mul(
                        ::core::mem::size_of::<uint32_t>() as ::core::ffi::c_ulong,
                    ),
            )) as size_t,
    ) as *mut vkd3d_shader_immediate_constant_buffer;
    if icb.is_null() {
        vkd3d_shader_parser_error_(
            &raw mut (*r#priv).p,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_OUT_OF_MEMORY,
            b"shader_sm4_read_shader_data\0".as_ptr() as *const ::core::ffi::c_char,
            b"Out of memory.\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        (*ins).opcode = vkd3d_shader_opcode::VSIR_OP_INVALID;
        return;
    }
    (*icb).register_idx = 0 as ::core::ffi::c_uint;
    (*icb).data_type = vsir_data_type::VSIR_DATA_F32;
    (*icb).component_count = VKD3D_VEC4_SIZE as ::core::ffi::c_uint;
    (*icb).element_count = icb_size.wrapping_div(VKD3D_VEC4_SIZE as ::core::ffi::c_uint);
    (*icb).is_null = r#false != 0;
    memcpy(
        &raw mut (*icb).data as *mut uint32_t as *mut ::core::ffi::c_void,
        tokens as *const ::core::ffi::c_void,
        ::core::mem::size_of::<uint32_t>().wrapping_mul(icb_size as size_t),
    );
    vsir_program_add_icb((*r#priv).program, icb);
    (*ins).declaration.icb = icb;
}
unsafe extern "C" fn shader_sm4_set_descriptor_register_range(
    mut sm4: *mut vkd3d_shader_sm4_parser,
    mut reg: *const vsir_operand,
    mut range: *mut vsir_register_range,
) {
    (*range).first = (*reg).idx[1usize].offset;
    (*range).last = (*reg)
        .idx[(if shader_is_sm_5_1(sm4) as ::core::ffi::c_int != 0 {
            2 as ::core::ffi::c_int
        } else {
            1 as ::core::ffi::c_int
        }) as usize]
        .offset;
    if (*range).last < (*range).first {
        vkd3d_shader_parser_error_(
            &raw mut (*sm4).p,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_INVALID_REGISTER_RANGE,
            b"shader_sm4_set_descriptor_register_range\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Last register %u must not be less than first register %u in range.\0"
                .as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*range).last) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*range).first) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    }
}
unsafe extern "C" fn shader_sm4_read_dcl_resource(
    mut ins: *mut vkd3d_shader_instruction,
    mut opcode: uint32_t,
    mut opcode_token: uint32_t,
    mut tokens: *const uint32_t,
    mut token_count: ::core::ffi::c_uint,
    mut tpf: *mut vkd3d_shader_sm4_parser,
) {
    let mut semantic: *mut vkd3d_shader_semantic = &raw mut (*ins).declaration.semantic;
    let mut resource_type: vkd3d_sm4_resource_type = vkd3d_sm4_resource_type(0);
    let mut end: *const uint32_t = tokens.offset(token_count as isize);
    let mut data_type: vkd3d_sm4_data_type = vkd3d_sm4_data_type(0);
    let mut reg_data_type: vsir_data_type = vsir_data_type::VSIR_DATA_BOOL;
    let mut components: uint32_t = 0;
    let mut i: ::core::ffi::c_uint = 0;
    resource_type = vkd3d_sm4_resource_type(
        ((opcode_token & VKD3D_SM4_RESOURCE_TYPE_MASK as uint32_t)
            >> VKD3D_SM4_RESOURCE_TYPE_SHIFT) as ::core::ffi::c_uint,
    );
    if resource_type.0 == 0
        || resource_type.0 as usize
            >= ::core::mem::size_of::<[vkd3d_shader_resource_type; 13]>()
                .wrapping_div(::core::mem::size_of::<vkd3d_shader_resource_type>())
    {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"shader_sm4_read_dcl_resource\0".as_ptr() as *const ::core::ffi::c_char,
            b"Unhandled resource type %#x.\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (resource_type.0) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        (*semantic).resource_type = vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_NONE;
    } else {
        (*semantic).resource_type = resource_type_table[resource_type.0 as usize];
    }
    if (*semantic).resource_type.0
        == vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_2DMS.0
        || (*semantic).resource_type.0
            == vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_2DMSARRAY.0
    {
        (*semantic).sample_count = ((opcode_token
            & VKD3D_SM4_RESOURCE_SAMPLE_COUNT_MASK as uint32_t)
            >> VKD3D_SM4_RESOURCE_SAMPLE_COUNT_SHIFT) as ::core::ffi::c_uint;
    }
    reg_data_type = vsir_data_type::VSIR_DATA_UNUSED;
    tpf_read_dst_operand(
        tpf,
        &raw mut tokens,
        end,
        reg_data_type,
        &raw mut (*semantic).resource.reg,
    );
    shader_sm4_set_descriptor_register_range(
        tpf,
        &raw mut (*semantic).resource.reg.reg,
        &raw mut (*semantic).resource.range,
    );
    let c2rust_fresh15 = tokens;
    tokens = tokens.offset(1);
    components = *c2rust_fresh15;
    i = 0 as ::core::ffi::c_uint;
    while i < VKD3D_VEC4_SIZE as ::core::ffi::c_uint {
        data_type = vkd3d_sm4_data_type(
            (components >> (4 as ::core::ffi::c_uint).wrapping_mul(i) & 0xf as uint32_t)
                as ::core::ffi::c_uint,
        );
        if data_type.0 == 0
            || data_type.0 as usize
                >= ::core::mem::size_of::<[vsir_data_type; 10]>()
                    .wrapping_div(::core::mem::size_of::<vsir_data_type>())
        {
            let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
            let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel_0,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class_0,
                b"shader_sm4_read_dcl_resource\0".as_ptr() as *const ::core::ffi::c_char,
                b"Unhandled data type %#x.\n\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (data_type.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            (*semantic).resource_data_type[i as usize] = vsir_data_type::VSIR_DATA_F32;
        } else {
            (*semantic).resource_data_type[i as usize] = data_type_table[data_type.0
                as usize];
        }
        i = i.wrapping_add(1);
    }
    if opcode
        != vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_RESOURCE.0 as ::core::ffi::c_int
            as uint32_t
    {
        (*ins).flags = (opcode_token & VKD3D_SM5_UAV_FLAGS_MASK as uint32_t)
            >> VKD3D_SM5_UAV_FLAGS_SHIFT;
    }
    shader_sm4_read_register_space(
        tpf,
        &raw mut tokens,
        end,
        &raw mut (*semantic).resource.range.space,
    );
}
unsafe extern "C" fn shader_sm4_read_dcl_constant_buffer(
    mut ins: *mut vkd3d_shader_instruction,
    mut opcode: uint32_t,
    mut opcode_token: uint32_t,
    mut tokens: *const uint32_t,
    mut token_count: ::core::ffi::c_uint,
    mut tpf: *mut vkd3d_shader_sm4_parser,
) {
    let mut end: *const uint32_t = tokens.offset(token_count as isize);
    tpf_read_src_operand(
        tpf,
        &raw mut tokens,
        end,
        vsir_data_type::VSIR_DATA_F32,
        &raw mut (*ins).declaration.cb.src,
    );
    shader_sm4_set_descriptor_register_range(
        tpf,
        &raw mut (*ins).declaration.cb.src.reg,
        &raw mut (*ins).declaration.cb.range,
    );
    if opcode_token & VKD3D_SM4_INDEX_TYPE_MASK as uint32_t != 0 {
        (*ins).flags |= VKD3DSI_INDEXED_DYNAMIC as uint32_t;
    }
    (*ins).declaration.cb.size = (*ins).declaration.cb.src.reg.idx[2usize].offset;
    (*ins).declaration.cb.range.space = 0 as ::core::ffi::c_uint;
    if shader_is_sm_5_1(tpf) {
        if tokens >= end {
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"shader_sm4_read_dcl_constant_buffer\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Invalid ptr %p >= end %p.\n\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (tokens) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (end) as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
            return;
        }
        let c2rust_fresh27 = tokens;
        tokens = tokens.offset(1);
        (*ins).declaration.cb.size = *c2rust_fresh27 as ::core::ffi::c_uint;
        shader_sm4_read_register_space(
            tpf,
            &raw mut tokens,
            end,
            &raw mut (*ins).declaration.cb.range.space,
        );
    }
    (*ins).declaration.cb.size = ((*ins).declaration.cb.size as ::core::ffi::c_ulong)
        .wrapping_mul(
            (VKD3D_VEC4_SIZE as usize)
                .wrapping_mul(::core::mem::size_of::<::core::ffi::c_float>())
                as ::core::ffi::c_ulong,
        ) as ::core::ffi::c_uint;
}
unsafe extern "C" fn shader_sm4_read_dcl_sampler(
    mut ins: *mut vkd3d_shader_instruction,
    mut opcode: uint32_t,
    mut opcode_token: uint32_t,
    mut tokens: *const uint32_t,
    mut token_count: ::core::ffi::c_uint,
    mut tpf: *mut vkd3d_shader_sm4_parser,
) {
    let mut end: *const uint32_t = tokens.offset(token_count as isize);
    (*ins).flags = (opcode_token & VKD3D_SM4_SAMPLER_MODE_MASK as uint32_t)
        >> VKD3D_SM4_SAMPLER_MODE_SHIFT;
    if (*ins).flags
        & !(vkd3d_sm4_sampler_mode::VKD3D_SM4_SAMPLER_COMPARISON.0 as ::core::ffi::c_int)
            as uint32_t != 0
    {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"shader_sm4_read_dcl_sampler\0".as_ptr() as *const ::core::ffi::c_char,
            b"Unhandled sampler mode %#x.\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*ins).flags) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    }
    tpf_read_src_operand(
        tpf,
        &raw mut tokens,
        end,
        vsir_data_type::VSIR_DATA_UNUSED,
        &raw mut (*ins).declaration.sampler.src,
    );
    shader_sm4_set_descriptor_register_range(
        tpf,
        &raw mut (*ins).declaration.sampler.src.reg,
        &raw mut (*ins).declaration.sampler.range,
    );
    shader_sm4_read_register_space(
        tpf,
        &raw mut tokens,
        end,
        &raw mut (*ins).declaration.sampler.range.space,
    );
}
unsafe extern "C" fn shader_sm4_read_dcl_index_range(
    mut ins: *mut vkd3d_shader_instruction,
    mut opcode: uint32_t,
    mut opcode_token: uint32_t,
    mut tokens: *const uint32_t,
    mut token_count: ::core::ffi::c_uint,
    mut r#priv: *mut vkd3d_shader_sm4_parser,
) {
    let mut index_range: *mut vkd3d_shader_index_range = &raw mut (*ins)
        .declaration
        .index_range;
    let mut program: *mut vsir_program = (*r#priv).program;
    let mut i: ::core::ffi::c_uint = 0;
    let mut register_idx: ::core::ffi::c_uint = 0;
    let mut register_count: ::core::ffi::c_uint = 0;
    let mut signature: *const vsir_signature = ::core::ptr::null::<vsir_signature>();
    let mut ranges: *mut sm4_index_range_array = ::core::ptr::null_mut::<
        sm4_index_range_array,
    >();
    let mut r#type: vsir_register_type = vsir_register_type::VSIR_REGISTER_TEMP;
    let mut io_masks: *mut ::core::ffi::c_uint = ::core::ptr::null_mut::<
        ::core::ffi::c_uint,
    >();
    let mut write_mask: uint32_t = 0;
    tpf_read_dst_operand(
        r#priv,
        &raw mut tokens,
        tokens.offset(token_count as isize),
        vsir_data_type::VSIR_DATA_OPAQUE,
        &raw mut (*index_range).dst,
    );
    (*index_range).register_count = *tokens as ::core::ffi::c_uint;
    register_idx = (*index_range)
        .dst
        .reg
        .idx[(*index_range).dst.reg.idx_count.wrapping_sub(1 as ::core::ffi::c_uint)
            as usize]
        .offset;
    register_count = (*index_range).register_count;
    write_mask = (*index_range).dst.write_mask;
    r#type = (*index_range).dst.reg.r#type;
    match r#type {
        vsir_register_type::VSIR_REGISTER_INPUT
        | vsir_register_type::VSIR_REGISTER_INCONTROLPOINT => {
            io_masks = &raw mut (*r#priv).input_register_masks
                as *mut ::core::ffi::c_uint;
            ranges = &raw mut (*r#priv).input_index_ranges;
            signature = &raw mut (*program).input_signature;
        }
        vsir_register_type::VSIR_REGISTER_OUTPUT => {
            if vsir_opcode_is_fork_or_join_phase((*r#priv).phase) {
                io_masks = &raw mut (*r#priv).patch_constant_register_masks
                    as *mut ::core::ffi::c_uint;
                ranges = &raw mut (*r#priv).patch_constant_index_ranges;
                signature = &raw mut (*program).patch_constant_signature;
            } else {
                io_masks = &raw mut (*r#priv).output_register_masks
                    as *mut ::core::ffi::c_uint;
                ranges = &raw mut (*r#priv).output_index_ranges;
                signature = &raw mut (*program).output_signature;
            }
        }
        vsir_register_type::VSIR_REGISTER_COLOROUT
        | vsir_register_type::VSIR_REGISTER_OUTCONTROLPOINT => {
            io_masks = &raw mut (*r#priv).output_register_masks
                as *mut ::core::ffi::c_uint;
            ranges = &raw mut (*r#priv).output_index_ranges;
            signature = &raw mut (*program).output_signature;
        }
        vsir_register_type::VSIR_REGISTER_PATCHCONST => {
            io_masks = &raw mut (*r#priv).patch_constant_register_masks
                as *mut ::core::ffi::c_uint;
            ranges = &raw mut (*r#priv).patch_constant_index_ranges;
            signature = &raw mut (*program).patch_constant_signature;
        }
        _ => {
            vkd3d_shader_parser_error_(
                &raw mut (*r#priv).p,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_INVALID_INDEX_RANGE_DCL,
                b"shader_sm4_read_dcl_index_range\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Invalid register type %#x for index range base %u, count %u, mask %#x.\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (r#type.0) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (register_idx) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (register_count) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (write_mask) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            return;
        }
    }
    i = 0 as ::core::ffi::c_uint;
    while i < (*ranges).count {
        let mut r: sm4_index_range = (*ranges).ranges[i as usize];
        if r.mask as uint32_t & write_mask != 0 {
            if register_idx != r.index {
                if r.index <= register_idx
                    && register_idx.wrapping_sub(r.index) < r.count
                    || register_idx < r.index
                        && r.index.wrapping_sub(register_idx) < register_count
                {
                    vkd3d_shader_parser_error_(
                        &raw mut (*r#priv).p,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_INVALID_INDEX_RANGE_DCL,
                        b"shader_sm4_read_dcl_index_range\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Register index range base %u, count %u, mask %#x collides with a previous declaration.\0"
                            .as_ptr() as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                integer: (register_idx) as u32 as u64,
                            },
                            crate::c2rust_stable_varargs::Slot {
                                integer: (register_count) as u32 as u64,
                            },
                            crate::c2rust_stable_varargs::Slot {
                                integer: (write_mask) as u32 as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                    return;
                }
            }
        }
        i = i.wrapping_add(1);
    }
    (*ranges).ranges[(*ranges).count as usize].index = register_idx;
    (*ranges).ranges[(*ranges).count as usize].count = register_count;
    let c2rust_fresh26 = (*ranges).count;
    (*ranges).count = (*ranges).count.wrapping_add(1);
    (*ranges).ranges[c2rust_fresh26 as usize].mask = write_mask as ::core::ffi::c_uint;
    i = 0 as ::core::ffi::c_uint;
    while i < register_count {
        let mut e: *const vsir_signature_element = ::core::ptr::null::<
            vsir_signature_element,
        >();
        e = vsir_signature_find_element_for_reg(
            signature,
            register_idx.wrapping_add(i),
            write_mask as ::core::ffi::c_uint,
        );
        if !e.is_null() && (*e).sysval_semantic.0 != 0
            && register_count > 1 as ::core::ffi::c_uint
            && !vsir_sysval_semantic_is_tess_factor((*e).sysval_semantic)
            && !vsir_sysval_semantic_is_clip_cull((*e).sysval_semantic)
        {
            vkd3d_shader_parser_error_(
                &raw mut (*r#priv).p,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_INVALID_INDEX_RANGE_DCL,
                b"shader_sm4_read_dcl_index_range\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Index range base %u, count %u, mask %#x contains sysval %u.\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (register_idx) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (register_count) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (write_mask) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*e).sysval_semantic.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            return;
        }
        if *io_masks.offset(register_idx.wrapping_add(i) as isize) as uint32_t
            & write_mask != write_mask
            && *io_masks.offset(register_idx.wrapping_add(i) as isize) as uint32_t
                & write_mask != 0 as uint32_t
        {
            vkd3d_shader_parser_error_(
                &raw mut (*r#priv).p,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_INVALID_INDEX_RANGE_DCL,
                b"shader_sm4_read_dcl_index_range\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Input/output registers matching index range base %u, count %u, mask %#x were not declared.\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (register_idx) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (register_count) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (write_mask) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            return;
        }
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn shader_sm4_read_dcl_output_topology(
    mut ins: *mut vkd3d_shader_instruction,
    mut opcode: uint32_t,
    mut opcode_token: uint32_t,
    mut tokens: *const uint32_t,
    mut token_count: ::core::ffi::c_uint,
    mut r#priv: *mut vkd3d_shader_sm4_parser,
) {
    let mut primitive_type: vkd3d_sm4_output_primitive_type = vkd3d_sm4_output_primitive_type(
        0,
    );
    primitive_type = vkd3d_sm4_output_primitive_type(
        ((opcode_token & VKD3D_SM4_PRIMITIVE_TYPE_MASK as uint32_t)
            >> VKD3D_SM4_PRIMITIVE_TYPE_SHIFT) as ::core::ffi::c_uint,
    );
    if primitive_type.0 as usize
        >= ::core::mem::size_of::<[vkd3d_primitive_type; 6]>()
            .wrapping_div(::core::mem::size_of::<vkd3d_primitive_type>())
    {
        (*ins).declaration.primitive_type.r#type = vkd3d_primitive_type::VKD3D_PT_UNDEFINED;
    } else {
        (*ins).declaration.primitive_type.r#type = output_primitive_type_table[primitive_type
            .0 as usize];
    }
    if (*ins).declaration.primitive_type.r#type.0
        == vkd3d_primitive_type::VKD3D_PT_UNDEFINED.0
    {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"shader_sm4_read_dcl_output_topology\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Unhandled output primitive type %#x.\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (primitive_type.0) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    }
    (*(*r#priv).program).output_topology = (*ins).declaration.primitive_type.r#type;
}
unsafe extern "C" fn shader_sm4_read_dcl_input_primitive(
    mut ins: *mut vkd3d_shader_instruction,
    mut opcode: uint32_t,
    mut opcode_token: uint32_t,
    mut tokens: *const uint32_t,
    mut token_count: ::core::ffi::c_uint,
    mut sm4: *mut vkd3d_shader_sm4_parser,
) {
    let mut primitive_type: vkd3d_sm4_input_primitive_type = vkd3d_sm4_input_primitive_type(
        0,
    );
    let mut program: *mut vsir_program = (*sm4).program;
    primitive_type = vkd3d_sm4_input_primitive_type(
        ((opcode_token & VKD3D_SM4_PRIMITIVE_TYPE_MASK as uint32_t)
            >> VKD3D_SM4_PRIMITIVE_TYPE_SHIFT) as ::core::ffi::c_uint,
    );
    if vkd3d_sm4_input_primitive_type::VKD3D_SM5_INPUT_PT_PATCH1.0 <= primitive_type.0
        && primitive_type.0
            <= vkd3d_sm4_input_primitive_type::VKD3D_SM5_INPUT_PT_PATCH32.0
    {
        (*ins).declaration.primitive_type.r#type = vkd3d_primitive_type::VKD3D_PT_PATCH;
        (*ins).declaration.primitive_type.patch_vertex_count = primitive_type
            .0
            .wrapping_sub(vkd3d_sm4_input_primitive_type::VKD3D_SM5_INPUT_PT_PATCH1.0)
            .wrapping_add(1 as ::core::ffi::c_uint);
        (*program).input_control_point_count = (*ins)
            .declaration
            .primitive_type
            .patch_vertex_count;
    } else if primitive_type.0 as usize
        >= ::core::mem::size_of::<[C2Rust_Unnamed_5; 8]>()
            .wrapping_div(::core::mem::size_of::<C2Rust_Unnamed_5>())
    {
        (*ins).declaration.primitive_type.r#type = vkd3d_primitive_type::VKD3D_PT_UNDEFINED;
    } else {
        (*ins).declaration.primitive_type.r#type = input_primitive_type_table[primitive_type
                .0 as usize]
            .vkd3d_type;
        (*program).input_control_point_count = input_primitive_type_table[primitive_type
                .0 as usize]
            .control_point_count;
    }
    if (*ins).declaration.primitive_type.r#type.0
        == vkd3d_primitive_type::VKD3D_PT_UNDEFINED.0
    {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"shader_sm4_read_dcl_input_primitive\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Unhandled input primitive type %#x.\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (primitive_type.0) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    }
    (*program).input_primitive = (*ins).declaration.primitive_type.r#type;
}
unsafe extern "C" fn shader_sm4_read_declaration_count(
    mut ins: *mut vkd3d_shader_instruction,
    mut opcode: uint32_t,
    mut opcode_token: uint32_t,
    mut tokens: *const uint32_t,
    mut token_count: ::core::ffi::c_uint,
    mut sm4: *mut vkd3d_shader_sm4_parser,
) {
    let mut program: *mut vsir_program = (*sm4).program;
    (*ins).declaration.count = *tokens as ::core::ffi::c_uint;
    if opcode
        == vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_TEMPS.0 as ::core::ffi::c_int as uint32_t
    {
        (*program).temp_count = (if (*program).temp_count as uint32_t >= *tokens {
            (*program).temp_count as uint32_t
        } else {
            *tokens
        }) as ::core::ffi::c_uint;
    } else if opcode
        == vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_VERTICES_OUT.0 as ::core::ffi::c_int
            as uint32_t
    {
        (*program).vertices_out_count = *tokens as ::core::ffi::c_uint;
    }
}
unsafe extern "C" fn shader_sm4_read_declaration_dst(
    mut ins: *mut vkd3d_shader_instruction,
    mut opcode: uint32_t,
    mut opcode_token: uint32_t,
    mut tokens: *const uint32_t,
    mut token_count: ::core::ffi::c_uint,
    mut tpf: *mut vkd3d_shader_sm4_parser,
) {
    tpf_read_dst_operand(
        tpf,
        &raw mut tokens,
        tokens.offset(token_count as isize),
        vsir_data_type::VSIR_DATA_F32,
        &raw mut (*ins).declaration.dst,
    );
}
unsafe extern "C" fn shader_sm4_read_declaration_register_semantic(
    mut ins: *mut vkd3d_shader_instruction,
    mut opcode: uint32_t,
    mut opcode_token: uint32_t,
    mut tokens: *const uint32_t,
    mut token_count: ::core::ffi::c_uint,
    mut tpf: *mut vkd3d_shader_sm4_parser,
) {
    tpf_read_dst_operand(
        tpf,
        &raw mut tokens,
        tokens.offset(token_count as isize),
        vsir_data_type::VSIR_DATA_F32,
        &raw mut (*ins).declaration.register_semantic.reg,
    );
    (*ins).declaration.register_semantic.sysval_semantic = vkd3d_shader_input_sysval_semantic(
        *tokens as ::core::ffi::c_uint,
    );
}
unsafe extern "C" fn shader_sm4_read_dcl_input_ps(
    mut ins: *mut vkd3d_shader_instruction,
    mut opcode: uint32_t,
    mut opcode_token: uint32_t,
    mut tokens: *const uint32_t,
    mut token_count: ::core::ffi::c_uint,
    mut tpf: *mut vkd3d_shader_sm4_parser,
) {
    let mut dst: *mut vsir_dst_operand = &raw mut (*ins).declaration.dst;
    let mut e: *mut vsir_signature_element = ::core::ptr::null_mut::<
        vsir_signature_element,
    >();
    (*ins).flags = (opcode_token & VKD3D_SM4_INTERPOLATION_MODE_MASK as uint32_t)
        >> VKD3D_SM4_INTERPOLATION_MODE_SHIFT;
    if tpf_read_dst_operand(
        tpf,
        &raw mut tokens,
        tokens.offset(token_count as isize),
        vsir_data_type::VSIR_DATA_F32,
        dst,
    ) {
        e = vsir_signature_find_element_for_reg(
            &raw mut (*(*tpf).program).input_signature,
            (*dst)
                .reg
                .idx[(*dst).reg.idx_count.wrapping_sub(1 as ::core::ffi::c_uint)
                    as usize]
                .offset,
            (*dst).write_mask as ::core::ffi::c_uint,
        );
        if e.is_null() {
            vkd3d_shader_parser_error_(
                &raw mut (*tpf).p,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_INVALID_REGISTER_DCL,
                b"shader_sm4_read_dcl_input_ps\0".as_ptr() as *const ::core::ffi::c_char,
                b"No matching signature element for input register %u with mask %#x.\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*dst)
                            .reg
                            .idx[(*dst)
                                .reg
                                .idx_count
                                .wrapping_sub(1 as ::core::ffi::c_uint) as usize]
                            .offset) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*dst).write_mask) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        } else {
            (*e).interpolation_mode = vkd3d_shader_interpolation_mode(
                (*ins).flags as ::core::ffi::c_uint,
            );
        }
    }
}
unsafe extern "C" fn shader_sm4_read_dcl_input_ps_siv(
    mut ins: *mut vkd3d_shader_instruction,
    mut opcode: uint32_t,
    mut opcode_token: uint32_t,
    mut tokens: *const uint32_t,
    mut token_count: ::core::ffi::c_uint,
    mut tpf: *mut vkd3d_shader_sm4_parser,
) {
    let mut dst: *mut vsir_dst_operand = &raw mut (*ins)
        .declaration
        .register_semantic
        .reg;
    let mut e: *mut vsir_signature_element = ::core::ptr::null_mut::<
        vsir_signature_element,
    >();
    (*ins).flags = (opcode_token & VKD3D_SM4_INTERPOLATION_MODE_MASK as uint32_t)
        >> VKD3D_SM4_INTERPOLATION_MODE_SHIFT;
    if tpf_read_dst_operand(
        tpf,
        &raw mut tokens,
        tokens.offset(token_count as isize),
        vsir_data_type::VSIR_DATA_F32,
        dst,
    ) {
        e = vsir_signature_find_element_for_reg(
            &raw mut (*(*tpf).program).input_signature,
            (*dst)
                .reg
                .idx[(*dst).reg.idx_count.wrapping_sub(1 as ::core::ffi::c_uint)
                    as usize]
                .offset,
            (*dst).write_mask as ::core::ffi::c_uint,
        );
        if e.is_null() {
            vkd3d_shader_parser_error_(
                &raw mut (*tpf).p,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_INVALID_REGISTER_DCL,
                b"shader_sm4_read_dcl_input_ps_siv\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"No matching signature element for input register %u with mask %#x.\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*dst)
                            .reg
                            .idx[(*dst)
                                .reg
                                .idx_count
                                .wrapping_sub(1 as ::core::ffi::c_uint) as usize]
                            .offset) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*dst).write_mask) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        } else {
            (*e).interpolation_mode = vkd3d_shader_interpolation_mode(
                (*ins).flags as ::core::ffi::c_uint,
            );
        }
    }
    (*ins).declaration.register_semantic.sysval_semantic = vkd3d_shader_input_sysval_semantic(
        *tokens as ::core::ffi::c_uint,
    );
}
unsafe extern "C" fn shader_sm4_read_dcl_indexable_temp(
    mut ins: *mut vkd3d_shader_instruction,
    mut opcode: uint32_t,
    mut opcode_token: uint32_t,
    mut tokens: *const uint32_t,
    mut token_count: ::core::ffi::c_uint,
    mut r#priv: *mut vkd3d_shader_sm4_parser,
) {
    let c2rust_fresh24 = tokens;
    tokens = tokens.offset(1);
    (*ins).declaration.indexable_temp.register_idx = *c2rust_fresh24
        as ::core::ffi::c_uint;
    let c2rust_fresh25 = tokens;
    tokens = tokens.offset(1);
    (*ins).declaration.indexable_temp.register_size = *c2rust_fresh25
        as ::core::ffi::c_uint;
    (*ins).declaration.indexable_temp.alignment = 0 as ::core::ffi::c_uint;
    (*ins).declaration.indexable_temp.data_type = vsir_data_type::VSIR_DATA_F32;
    (*ins).declaration.indexable_temp.component_count = *tokens as ::core::ffi::c_uint;
    (*ins).declaration.indexable_temp.has_function_scope = r#false != 0;
}
unsafe extern "C" fn shader_sm4_read_dcl_global_flags(
    mut ins: *mut vkd3d_shader_instruction,
    mut opcode: uint32_t,
    mut opcode_token: uint32_t,
    mut tokens: *const uint32_t,
    mut token_count: ::core::ffi::c_uint,
    mut sm4: *mut vkd3d_shader_sm4_parser,
) {
    (*ins).declaration.global_flags = vsir_global_flags(
        ((opcode_token & VKD3D_SM4_GLOBAL_FLAGS_MASK as uint32_t)
            >> VKD3D_SM4_GLOBAL_FLAGS_SHIFT) as ::core::ffi::c_ulong,
    );
    (*(*sm4).program).global_flags = (*ins).declaration.global_flags;
    if (*(*sm4).program).global_flags.0
        & (vsir_global_flags::VKD3DSGF_ENABLE_DOUBLE_PRECISION_FLOAT_OPS.0
            as ::core::ffi::c_int
            | vsir_global_flags::VKD3DSGF_ENABLE_11_1_DOUBLE_EXTENSIONS.0
                as ::core::ffi::c_int) as ::core::ffi::c_ulong != 0
    {
        (*(*sm4).program).f64_denormal_mode = vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_PRESERVE;
    }
}
unsafe extern "C" fn shader_sm5_read_fcall(
    mut ins: *mut vkd3d_shader_instruction,
    mut opcode: uint32_t,
    mut opcode_token: uint32_t,
    mut tokens: *const uint32_t,
    mut token_count: ::core::ffi::c_uint,
    mut tpf: *mut vkd3d_shader_sm4_parser,
) {
    let c2rust_fresh23 = tokens;
    tokens = tokens.offset(1);
    (*(*ins).src.offset(0isize)).reg.u.fp_body_idx = *c2rust_fresh23
        as ::core::ffi::c_uint;
    tpf_read_src_operand(
        tpf,
        &raw mut tokens,
        tokens.offset(token_count as isize),
        vsir_data_type::VSIR_DATA_OPAQUE,
        (*ins).src.offset(0isize),
    );
}
unsafe extern "C" fn shader_sm5_read_dcl_function_body(
    mut ins: *mut vkd3d_shader_instruction,
    mut opcode: uint32_t,
    mut opcode_token: uint32_t,
    mut tokens: *const uint32_t,
    mut token_count: ::core::ffi::c_uint,
    mut r#priv: *mut vkd3d_shader_sm4_parser,
) {
    (*ins).declaration.index = *tokens as ::core::ffi::c_uint;
}
unsafe extern "C" fn shader_sm5_read_dcl_function_table(
    mut ins: *mut vkd3d_shader_instruction,
    mut opcode: uint32_t,
    mut opcode_token: uint32_t,
    mut tokens: *const uint32_t,
    mut token_count: ::core::ffi::c_uint,
    mut r#priv: *mut vkd3d_shader_sm4_parser,
) {
    let c2rust_fresh22 = tokens;
    tokens = tokens.offset(1);
    (*ins).declaration.index = *c2rust_fresh22 as ::core::ffi::c_uint;
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"shader_sm5_read_dcl_function_table\0".as_ptr() as *const ::core::ffi::c_char,
        b"Ignoring set of function bodies (count %u).\n\0".as_ptr()
            as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: (*tokens) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn shader_sm5_read_dcl_interface(
    mut ins: *mut vkd3d_shader_instruction,
    mut opcode: uint32_t,
    mut opcode_token: uint32_t,
    mut tokens: *const uint32_t,
    mut token_count: ::core::ffi::c_uint,
    mut r#priv: *mut vkd3d_shader_sm4_parser,
) {
    let c2rust_fresh19 = tokens;
    tokens = tokens.offset(1);
    (*ins).declaration.fp.index = *c2rust_fresh19 as ::core::ffi::c_uint;
    let c2rust_fresh20 = tokens;
    tokens = tokens.offset(1);
    (*ins).declaration.fp.body_count = *c2rust_fresh20 as ::core::ffi::c_uint;
    (*ins).declaration.fp.array_size = (*tokens >> VKD3D_SM5_FP_ARRAY_SIZE_SHIFT)
        as ::core::ffi::c_uint;
    let c2rust_fresh21 = tokens;
    tokens = tokens.offset(1);
    (*ins).declaration.fp.table_count = (*c2rust_fresh21
        & VKD3D_SM5_FP_TABLE_COUNT_MASK as uint32_t) as ::core::ffi::c_uint;
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"shader_sm5_read_dcl_interface\0".as_ptr() as *const ::core::ffi::c_char,
        b"Ignoring set of function tables (count %u).\n\0".as_ptr()
            as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: ((*ins).declaration.fp.table_count) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn shader_sm5_read_control_point_count(
    mut ins: *mut vkd3d_shader_instruction,
    mut opcode: uint32_t,
    mut opcode_token: uint32_t,
    mut tokens: *const uint32_t,
    mut token_count: ::core::ffi::c_uint,
    mut sm4: *mut vkd3d_shader_sm4_parser,
) {
    let mut program: *mut vsir_program = (*sm4).program;
    (*ins).declaration.count = ((opcode_token
        & VKD3D_SM5_CONTROL_POINT_COUNT_MASK as uint32_t)
        >> VKD3D_SM5_CONTROL_POINT_COUNT_SHIFT) as ::core::ffi::c_uint;
    if opcode
        == vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_INPUT_CONTROL_POINT_COUNT.0
            as ::core::ffi::c_int as uint32_t
    {
        (*program).input_control_point_count = (*ins).declaration.count;
    } else {
        (*program).output_control_point_count = (*ins).declaration.count;
    };
}
unsafe extern "C" fn shader_sm5_read_dcl_tessellator_domain(
    mut ins: *mut vkd3d_shader_instruction,
    mut opcode: uint32_t,
    mut opcode_token: uint32_t,
    mut tokens: *const uint32_t,
    mut token_count: ::core::ffi::c_uint,
    mut r#priv: *mut vkd3d_shader_sm4_parser,
) {
    (*ins).declaration.tessellator_domain = vkd3d_tessellator_domain(
        ((opcode_token & VKD3D_SM5_TESSELLATOR_MASK as uint32_t)
            >> VKD3D_SM5_TESSELLATOR_SHIFT) as ::core::ffi::c_uint,
    );
    (*(*r#priv).program).tess_domain = (*ins).declaration.tessellator_domain;
}
unsafe extern "C" fn shader_sm5_read_dcl_tessellator_partitioning(
    mut ins: *mut vkd3d_shader_instruction,
    mut opcode: uint32_t,
    mut opcode_token: uint32_t,
    mut tokens: *const uint32_t,
    mut token_count: ::core::ffi::c_uint,
    mut r#priv: *mut vkd3d_shader_sm4_parser,
) {
    (*ins).declaration.tessellator_partitioning = vkd3d_shader_tessellator_partitioning(
        ((opcode_token & VKD3D_SM5_TESSELLATOR_MASK as uint32_t)
            >> VKD3D_SM5_TESSELLATOR_SHIFT) as ::core::ffi::c_uint,
    );
    (*(*r#priv).program).tess_partitioning = (*ins).declaration.tessellator_partitioning;
}
unsafe extern "C" fn shader_sm5_read_dcl_tessellator_output_primitive(
    mut ins: *mut vkd3d_shader_instruction,
    mut opcode: uint32_t,
    mut opcode_token: uint32_t,
    mut tokens: *const uint32_t,
    mut token_count: ::core::ffi::c_uint,
    mut r#priv: *mut vkd3d_shader_sm4_parser,
) {
    (*ins).declaration.tessellator_output_primitive = vkd3d_shader_tessellator_output_primitive(
        ((opcode_token & VKD3D_SM5_TESSELLATOR_MASK as uint32_t)
            >> VKD3D_SM5_TESSELLATOR_SHIFT) as ::core::ffi::c_uint,
    );
    (*(*r#priv).program).tess_output_primitive = (*ins)
        .declaration
        .tessellator_output_primitive;
}
unsafe extern "C" fn shader_sm5_read_dcl_hs_max_tessfactor(
    mut ins: *mut vkd3d_shader_instruction,
    mut opcode: uint32_t,
    mut opcode_token: uint32_t,
    mut tokens: *const uint32_t,
    mut token_count: ::core::ffi::c_uint,
    mut r#priv: *mut vkd3d_shader_sm4_parser,
) {
    (*ins).declaration.max_tessellation_factor = *(tokens as *mut ::core::ffi::c_float);
}
unsafe extern "C" fn shader_sm5_read_dcl_thread_group(
    mut ins: *mut vkd3d_shader_instruction,
    mut opcode: uint32_t,
    mut opcode_token: uint32_t,
    mut tokens: *const uint32_t,
    mut token_count: ::core::ffi::c_uint,
    mut sm4: *mut vkd3d_shader_sm4_parser,
) {
    let mut program: *mut vsir_program = (*sm4).program;
    let c2rust_fresh16 = tokens;
    tokens = tokens.offset(1);
    (*ins).declaration.thread_group_size.x = *c2rust_fresh16 as ::core::ffi::c_uint;
    let c2rust_fresh17 = tokens;
    tokens = tokens.offset(1);
    (*ins).declaration.thread_group_size.y = *c2rust_fresh17 as ::core::ffi::c_uint;
    let c2rust_fresh18 = tokens;
    tokens = tokens.offset(1);
    (*ins).declaration.thread_group_size.z = *c2rust_fresh18 as ::core::ffi::c_uint;
    (*program).thread_group_size = (*ins).declaration.thread_group_size;
}
unsafe extern "C" fn shader_sm5_read_dcl_uav_raw(
    mut ins: *mut vkd3d_shader_instruction,
    mut opcode: uint32_t,
    mut opcode_token: uint32_t,
    mut tokens: *const uint32_t,
    mut token_count: ::core::ffi::c_uint,
    mut tpf: *mut vkd3d_shader_sm4_parser,
) {
    let mut resource: *mut vkd3d_shader_raw_resource = &raw mut (*ins)
        .declaration
        .raw_resource;
    let mut end: *const uint32_t = tokens.offset(token_count as isize);
    tpf_read_dst_operand(
        tpf,
        &raw mut tokens,
        end,
        vsir_data_type::VSIR_DATA_UNUSED,
        &raw mut (*resource).resource.reg,
    );
    shader_sm4_set_descriptor_register_range(
        tpf,
        &raw mut (*resource).resource.reg.reg,
        &raw mut (*resource).resource.range,
    );
    (*ins).flags = (opcode_token & VKD3D_SM5_UAV_FLAGS_MASK as uint32_t)
        >> VKD3D_SM5_UAV_FLAGS_SHIFT;
    shader_sm4_read_register_space(
        tpf,
        &raw mut tokens,
        end,
        &raw mut (*resource).resource.range.space,
    );
}
unsafe extern "C" fn shader_sm5_read_dcl_uav_structured(
    mut ins: *mut vkd3d_shader_instruction,
    mut opcode: uint32_t,
    mut opcode_token: uint32_t,
    mut tokens: *const uint32_t,
    mut token_count: ::core::ffi::c_uint,
    mut tpf: *mut vkd3d_shader_sm4_parser,
) {
    let mut resource: *mut vkd3d_shader_structured_resource = &raw mut (*ins)
        .declaration
        .structured_resource;
    let mut end: *const uint32_t = tokens.offset(token_count as isize);
    tpf_read_dst_operand(
        tpf,
        &raw mut tokens,
        end,
        vsir_data_type::VSIR_DATA_UNUSED,
        &raw mut (*resource).resource.reg,
    );
    shader_sm4_set_descriptor_register_range(
        tpf,
        &raw mut (*resource).resource.reg.reg,
        &raw mut (*resource).resource.range,
    );
    (*ins).flags = (opcode_token & VKD3D_SM5_UAV_FLAGS_MASK as uint32_t)
        >> VKD3D_SM5_UAV_FLAGS_SHIFT;
    let c2rust_fresh14 = tokens;
    tokens = tokens.offset(1);
    (*resource).byte_stride = *c2rust_fresh14 as ::core::ffi::c_uint;
    if (*resource).byte_stride.wrapping_rem(4 as ::core::ffi::c_uint) != 0 {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"shader_sm5_read_dcl_uav_structured\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Byte stride %u is not multiple of 4.\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*resource).byte_stride) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    }
    shader_sm4_read_register_space(
        tpf,
        &raw mut tokens,
        end,
        &raw mut (*resource).resource.range.space,
    );
}
unsafe extern "C" fn shader_sm5_read_dcl_tgsm_raw(
    mut ins: *mut vkd3d_shader_instruction,
    mut opcode: uint32_t,
    mut opcode_token: uint32_t,
    mut tokens: *const uint32_t,
    mut token_count: ::core::ffi::c_uint,
    mut tpf: *mut vkd3d_shader_sm4_parser,
) {
    let mut tgsm: *mut vkd3d_shader_tgsm_raw = &raw mut (*ins).declaration.tgsm_raw;
    tpf_read_dst_operand(
        tpf,
        &raw mut tokens,
        tokens.offset(token_count as isize),
        vsir_data_type::VSIR_DATA_F32,
        &raw mut (*tgsm).reg,
    );
    (*tgsm).byte_count = *tokens as ::core::ffi::c_uint;
    if (*tgsm).byte_count.wrapping_rem(4 as ::core::ffi::c_uint) != 0 {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"shader_sm5_read_dcl_tgsm_raw\0".as_ptr() as *const ::core::ffi::c_char,
            b"Byte count %u is not multiple of 4.\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*tgsm).byte_count) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    }
    (*tgsm).zero_init = r#false != 0;
    if vsir_program_add_tgsm(
            (*tpf).program,
            (*tgsm).reg.reg.idx[0usize].offset,
            (*tgsm).byte_count as size_t,
            0 as size_t,
        )
        .is_null()
    {
        vkd3d_shader_parser_error_(
            &raw mut (*tpf).p,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_OUT_OF_MEMORY,
            b"shader_sm5_read_dcl_tgsm_raw\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed to add TGSM descriptor.\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
}
unsafe extern "C" fn shader_sm5_read_dcl_tgsm_structured(
    mut ins: *mut vkd3d_shader_instruction,
    mut opcode: uint32_t,
    mut opcode_token: uint32_t,
    mut tokens: *const uint32_t,
    mut token_count: ::core::ffi::c_uint,
    mut tpf: *mut vkd3d_shader_sm4_parser,
) {
    let mut tgsm: *mut vkd3d_shader_tgsm_structured = &raw mut (*ins)
        .declaration
        .tgsm_structured;
    tpf_read_dst_operand(
        tpf,
        &raw mut tokens,
        tokens.offset(token_count as isize),
        vsir_data_type::VSIR_DATA_F32,
        &raw mut (*tgsm).reg,
    );
    let c2rust_fresh13 = tokens;
    tokens = tokens.offset(1);
    (*tgsm).byte_stride = *c2rust_fresh13 as ::core::ffi::c_uint;
    (*tgsm).structure_count = *tokens as ::core::ffi::c_uint;
    if (*tgsm).byte_stride.wrapping_rem(4 as ::core::ffi::c_uint) != 0 {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"shader_sm5_read_dcl_tgsm_structured\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Byte stride %u is not multiple of 4.\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*tgsm).byte_stride) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    }
    (*tgsm).zero_init = r#false != 0;
    if vsir_program_add_tgsm(
            (*tpf).program,
            (*tgsm).reg.reg.idx[0usize].offset,
            (*tgsm).structure_count.wrapping_mul((*tgsm).byte_stride) as size_t,
            (*tgsm).byte_stride as size_t,
        )
        .is_null()
    {
        vkd3d_shader_parser_error_(
            &raw mut (*tpf).p,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_OUT_OF_MEMORY,
            b"shader_sm5_read_dcl_tgsm_structured\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Failed to add TGSM descriptor.\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
    }
}
unsafe extern "C" fn shader_sm5_read_dcl_resource_structured(
    mut ins: *mut vkd3d_shader_instruction,
    mut opcode: uint32_t,
    mut opcode_token: uint32_t,
    mut tokens: *const uint32_t,
    mut token_count: ::core::ffi::c_uint,
    mut tpf: *mut vkd3d_shader_sm4_parser,
) {
    let mut resource: *mut vkd3d_shader_structured_resource = &raw mut (*ins)
        .declaration
        .structured_resource;
    let mut end: *const uint32_t = tokens.offset(token_count as isize);
    tpf_read_dst_operand(
        tpf,
        &raw mut tokens,
        end,
        vsir_data_type::VSIR_DATA_UNUSED,
        &raw mut (*resource).resource.reg,
    );
    shader_sm4_set_descriptor_register_range(
        tpf,
        &raw mut (*resource).resource.reg.reg,
        &raw mut (*resource).resource.range,
    );
    let c2rust_fresh11 = tokens;
    tokens = tokens.offset(1);
    (*resource).byte_stride = *c2rust_fresh11 as ::core::ffi::c_uint;
    if (*resource).byte_stride.wrapping_rem(4 as ::core::ffi::c_uint) != 0 {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"shader_sm5_read_dcl_resource_structured\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Byte stride %u is not multiple of 4.\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*resource).byte_stride) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    }
    shader_sm4_read_register_space(
        tpf,
        &raw mut tokens,
        end,
        &raw mut (*resource).resource.range.space,
    );
}
unsafe extern "C" fn shader_sm5_read_dcl_resource_raw(
    mut ins: *mut vkd3d_shader_instruction,
    mut opcode: uint32_t,
    mut opcode_token: uint32_t,
    mut tokens: *const uint32_t,
    mut token_count: ::core::ffi::c_uint,
    mut tpf: *mut vkd3d_shader_sm4_parser,
) {
    let mut resource: *mut vkd3d_shader_raw_resource = &raw mut (*ins)
        .declaration
        .raw_resource;
    let mut end: *const uint32_t = tokens.offset(token_count as isize);
    tpf_read_dst_operand(
        tpf,
        &raw mut tokens,
        end,
        vsir_data_type::VSIR_DATA_UNUSED,
        &raw mut (*resource).resource.reg,
    );
    shader_sm4_set_descriptor_register_range(
        tpf,
        &raw mut (*resource).resource.reg.reg,
        &raw mut (*resource).resource.range,
    );
    shader_sm4_read_register_space(
        tpf,
        &raw mut tokens,
        end,
        &raw mut (*resource).resource.range.space,
    );
}
unsafe extern "C" fn shader_sm5_read_sync(
    mut ins: *mut vkd3d_shader_instruction,
    mut opcode: uint32_t,
    mut opcode_token: uint32_t,
    mut tokens: *const uint32_t,
    mut token_count: ::core::ffi::c_uint,
    mut r#priv: *mut vkd3d_shader_sm4_parser,
) {
    (*ins).flags = (opcode_token & VKD3D_SM5_SYNC_FLAGS_MASK as uint32_t)
        >> VKD3D_SM5_SYNC_FLAGS_SHIFT;
}
static mut register_precision_table: [vkd3d_shader_register_precision; 6] = [
    vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
    vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_MIN_FLOAT_16,
    vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_MIN_FLOAT_10,
    vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_INVALID,
    vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_MIN_INT_16,
    vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_MIN_UINT_16,
];
unsafe extern "C" fn tpf_compiler_error_(
    mut tpf: *mut tpf_compiler,
    mut error: vkd3d_shader_error,
    mut function: *const ::core::ffi::c_char,
    mut fmt: *const ::core::ffi::c_char,
    c2rust_args: *const crate::c2rust_stable_varargs::Slot,
) {
    let mut args: crate::c2rust_stable_varargs::Cursor;
    args = crate::c2rust_stable_varargs::Cursor::start(c2rust_args);
    let args = args.as_arg();
    vkd3d_shader_verror(
        (*tpf).message_context,
        &raw mut (*tpf).location,
        error,
        function,
        fmt,
        args,
    );
    if (*tpf).first_error.0 == 0 {
        (*tpf).first_error = error;
    }
}
unsafe extern "C" fn init_sm4_lookup_tables(mut lookup: *mut vkd3d_sm4_lookup_tables) {
    let mut i: ::core::ffi::c_uint = 0;
    static mut opcode_table: [vkd3d_sm4_opcode_info; 221] = unsafe {
        [
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_ADD,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_ADD,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"ff\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_AND,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_AND,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"uu\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_BREAK,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_BREAK,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_BREAKC,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_BREAKP,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"u\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm4_read_conditional_op
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: r#true != 0,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_CASE,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_CASE,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"u\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm4_read_case_condition
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_CONTINUE,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_CONTINUE,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_CONTINUEC,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_CONTINUEP,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"u\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm4_read_conditional_op
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: r#true != 0,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_CUT,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_CUT,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DEFAULT,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DEFAULT,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DERIV_RTX,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DSX,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DERIV_RTY,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DSY,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DISCARD,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DISCARD,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"u\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm4_read_conditional_op
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: r#true != 0,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DIV,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DIV,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"ff\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DP2,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DP2,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"ff\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DP3,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DP3,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"ff\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DP4,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DP4,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"ff\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_ELSE,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_ELSE,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_EMIT,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_EMIT,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_ENDIF,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_ENDIF,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_ENDLOOP,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_ENDLOOP,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_ENDSWITCH,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_ENDSWITCH,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_EQ,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_EQO,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"ff\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_EXP,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_EXP,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_FRC,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_FRC,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_FTOI,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_FTOI,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"i\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_FTOU,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_FTOU,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_GE,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_GEO,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"ff\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_IADD,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_IADD,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"i\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"ii\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_IF,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_IF,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"u\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm4_read_conditional_op
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: r#true != 0,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_IEQ,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_IEQ,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"ii\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_IGE,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_IGE,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"ii\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_ILT,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_ILT,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"ii\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_IMAD,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_IMAD,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"i\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"iii\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_IMAX,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_IMAX,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"i\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"ii\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_IMIN,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_IMIN,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"i\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"ii\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_IMUL,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_IMUL,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"ii"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"ii\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_INE,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_INE,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"ii\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_INEG,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_INEG,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"i\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"i\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_ISHL,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_ISHL,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"i\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"ii\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_ISHR,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_ISHR,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"i\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"ii\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_ITOF,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_ITOF,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"i\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_LABEL,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_LABEL,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"O\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_LD,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_LD,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"i*\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_LD2DMS,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_LD2DMS,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"i*i\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_LOG,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_LOG,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_LOOP,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_LOOP,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_LT,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_LTO,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"ff\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_MAD,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_MAD,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"fff\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_MIN,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_MIN,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"ff\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_MAX,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_MAX,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"ff\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_SHADER_DATA,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_IMMEDIATE_CONSTANT_BUFFER,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm4_read_shader_data
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_MOV,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_MOV,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_MOVC,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_MOVC,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"uff\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_MUL,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_MUL,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"ff\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_NE,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_NEU,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"ff\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_NOP,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_NOP,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_NOT,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_NOT,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"u\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_OR,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_OR,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"uu\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_RESINFO,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_RESINFO,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"i*\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_RET,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_RET,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_RETC,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_RETP,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"u\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm4_read_conditional_op
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: r#true != 0,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_ROUND_NE,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_ROUND_NE,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_ROUND_NI,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_ROUND_NI,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_ROUND_PI,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_ROUND_PI,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_ROUND_Z,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_ROUND_Z,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_RSQ,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_RSQ,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_SAMPLE,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_SAMPLE,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f**\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_SAMPLE_C,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_SAMPLE_C,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f**f\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_SAMPLE_C_LZ,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_SAMPLE_C_LZ,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f**f\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_SAMPLE_LOD,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_SAMPLE_LOD,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f**f\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_SAMPLE_GRAD,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_SAMPLE_GRAD,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f**ff\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_SAMPLE_B,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_SAMPLE_B,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f**f\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_SQRT,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_SQRT,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_SWITCH,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_SWITCH,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"i\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_SINCOS,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_SINCOS,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"ff"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_UDIV,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_UDIV,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"uu"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"uu\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_ULT,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_ULT,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"uu\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_UGE,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_UGE,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"uu\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_UMUL,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_UMUL,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"uu"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"uu\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_UMAX,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_UMAX,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"uu\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_UMIN,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_UMIN,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"uu\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_USHR,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_USHR,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"uu\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_UTOF,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_UTOF,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"u\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_XOR,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_XOR,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"uu\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_RESOURCE,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm4_read_dcl_resource
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_CONSTANT_BUFFER,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_CONSTANT_BUFFER,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm4_read_dcl_constant_buffer
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_SAMPLER,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_SAMPLER,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm4_read_dcl_sampler
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_INDEX_RANGE,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_INDEX_RANGE,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm4_read_dcl_index_range
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_OUTPUT_TOPOLOGY,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_OUTPUT_TOPOLOGY,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm4_read_dcl_output_topology
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_INPUT_PRIMITIVE,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_INPUT_PRIMITIVE,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm4_read_dcl_input_primitive
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_VERTICES_OUT,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_VERTICES_OUT,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm4_read_declaration_count
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_INPUT,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_INPUT,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm4_read_declaration_dst
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_INPUT_SGV,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_INPUT_SGV,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm4_read_declaration_register_semantic
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_INPUT_SIV,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_INPUT_SIV,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm4_read_declaration_register_semantic
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_INPUT_PS,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_INPUT_PS,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm4_read_dcl_input_ps
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_INPUT_PS_SGV,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_INPUT_PS_SGV,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm4_read_declaration_register_semantic
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_INPUT_PS_SIV,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_INPUT_PS_SIV,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm4_read_dcl_input_ps_siv
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_OUTPUT,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_OUTPUT,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm4_read_declaration_dst
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_OUTPUT_SGV,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_OUTPUT_SGV,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm4_read_declaration_register_semantic
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_OUTPUT_SIV,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_OUTPUT_SIV,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm4_read_declaration_register_semantic
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_TEMPS,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_TEMPS,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm4_read_declaration_count
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_INDEXABLE_TEMP,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_INDEXABLE_TEMP,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm4_read_dcl_indexable_temp
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_GLOBAL_FLAGS,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_GLOBAL_FLAGS,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm4_read_dcl_global_flags
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_LOD,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_LOD,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f**\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_GATHER4,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_GATHER4,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f**\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_SAMPLE_POS,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_SAMPLE_POS,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"*u\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_SAMPLE_INFO,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_SAMPLE_INFO,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"*\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_HS_DECLS,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_HS_DECLS,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_HS_CONTROL_POINT_PHASE,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_HS_CONTROL_POINT_PHASE,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_HS_FORK_PHASE,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_HS_FORK_PHASE,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_HS_JOIN_PHASE,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_HS_JOIN_PHASE,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_EMIT_STREAM,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_EMIT_STREAM,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"*\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_CUT_STREAM,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_CUT_STREAM,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"*\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_FCALL,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_FCALL,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"O\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm5_read_fcall
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_BUFINFO,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_BUFINFO,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"i\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"*\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DERIV_RTX_COARSE,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DSX_COARSE,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DERIV_RTX_FINE,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DSX_FINE,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DERIV_RTY_COARSE,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DSY_COARSE,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DERIV_RTY_FINE,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DSY_FINE,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_GATHER4_C,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_GATHER4_C,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f**f\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_GATHER4_PO,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_GATHER4_PO,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"fi**\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_GATHER4_PO_C,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_GATHER4_PO_C,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"fi**f\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_RCP,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_RCP,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_F32TOF16,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_F32TOF16,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_F16TOF32,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_F16TOF32,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"u\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_COUNTBITS,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_COUNTBITS,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"u\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_FIRSTBIT_HI,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_FIRSTBIT_HI,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"u\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_FIRSTBIT_LO,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_FIRSTBIT_LO,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"u\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_FIRSTBIT_SHI,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_FIRSTBIT_SHI,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"i\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_UBFE,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_UBFE,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"iiu\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_IBFE,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_IBFE,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"i\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"iii\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_BFI,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_BFI,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"iiuu\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_BFREV,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_BFREV,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"u\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_SWAPC,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_SWAPC,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"ff"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"uff\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_STREAM,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_STREAM,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"*\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_FUNCTION_BODY,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_FUNCTION_BODY,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm5_read_dcl_function_body
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_FUNCTION_TABLE,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_FUNCTION_TABLE,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm5_read_dcl_function_table
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_INTERFACE,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_INTERFACE,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm5_read_dcl_interface
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_INPUT_CONTROL_POINT_COUNT,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_INPUT_CONTROL_POINT_COUNT,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm5_read_control_point_count
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_OUTPUT_CONTROL_POINT_COUNT,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_OUTPUT_CONTROL_POINT_COUNT,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm5_read_control_point_count
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_TESSELLATOR_DOMAIN,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_TESSELLATOR_DOMAIN,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm5_read_dcl_tessellator_domain
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_TESSELLATOR_PARTITIONING,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_TESSELLATOR_PARTITIONING,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm5_read_dcl_tessellator_partitioning
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_TESSELLATOR_OUTPUT_PRIMITIVE,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_TESSELLATOR_OUTPUT_PRIMITIVE,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm5_read_dcl_tessellator_output_primitive
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_HS_MAX_TESSFACTOR,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_HS_MAX_TESSFACTOR,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm5_read_dcl_hs_max_tessfactor
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_HS_FORK_PHASE_INSTANCE_COUNT,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_HS_FORK_PHASE_INSTANCE_COUNT,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm4_read_declaration_count
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_HS_JOIN_PHASE_INSTANCE_COUNT,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_HS_JOIN_PHASE_INSTANCE_COUNT,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm4_read_declaration_count
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_THREAD_GROUP,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_THREAD_GROUP,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm5_read_dcl_thread_group
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_UAV_TYPED,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_UAV_TYPED,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm4_read_dcl_resource
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_UAV_RAW,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_UAV_RAW,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm5_read_dcl_uav_raw
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_UAV_STRUCTURED,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_UAV_STRUCTURED,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm5_read_dcl_uav_structured
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_TGSM_RAW,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_TGSM_RAW,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm5_read_dcl_tgsm_raw
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_TGSM_STRUCTURED,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_TGSM_STRUCTURED,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm5_read_dcl_tgsm_structured
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_RESOURCE_RAW,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_RESOURCE_RAW,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm5_read_dcl_resource_raw
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_RESOURCE_STRUCTURED,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_RESOURCE_STRUCTURED,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm5_read_dcl_resource_structured
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_LD_UAV_TYPED,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_LD_UAV_TYPED,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"i*\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_STORE_UAV_TYPED,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_STORE_UAV_TYPED,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"*\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"iu\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_LD_RAW,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_LD_RAW,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"i*\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_STORE_RAW,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_STORE_RAW,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"*\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"uu\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_LD_STRUCTURED,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_LD_STRUCTURED,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"ii*\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_STORE_STRUCTURED,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_STORE_STRUCTURED,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"*\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"iiu\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_ATOMIC_AND,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_ATOMIC_AND,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"*\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"iu\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_ATOMIC_OR,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_ATOMIC_OR,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"*\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"iu\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_ATOMIC_XOR,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_ATOMIC_XOR,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"*\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"iu\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_ATOMIC_CMP_STORE,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_ATOMIC_CMP_STORE,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"*\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"iuu\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_ATOMIC_IADD,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_ATOMIC_IADD,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"*\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"ii\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_ATOMIC_IMAX,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_ATOMIC_IMAX,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"*\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"ii\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_ATOMIC_IMIN,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_ATOMIC_IMIN,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"*\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"ii\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_ATOMIC_UMAX,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_ATOMIC_UMAX,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"*\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"iu\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_ATOMIC_UMIN,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_ATOMIC_UMIN,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"*\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"iu\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_IMM_ATOMIC_ALLOC,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_ALLOC,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"*\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_IMM_ATOMIC_CONSUME,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_CONSUME,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"*\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_IMM_ATOMIC_IADD,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_IADD,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u*"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"ii\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_IMM_ATOMIC_AND,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_AND,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u*"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"iu\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_IMM_ATOMIC_OR,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_OR,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u*"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"iu\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_IMM_ATOMIC_XOR,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_XOR,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u*"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"iu\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_IMM_ATOMIC_EXCH,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_EXCH,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u*"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"iu\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_IMM_ATOMIC_CMP_EXCH,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_CMP_EXCH,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u*"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"iuu\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_IMM_ATOMIC_IMAX,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_IMAX,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"i*"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"ii\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_IMM_ATOMIC_IMIN,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_IMIN,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"i*"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"ii\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_IMM_ATOMIC_UMAX,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_UMAX,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u*"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"iu\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_IMM_ATOMIC_UMIN,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_UMIN,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u*"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"iu\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_SYNC,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_SYNC,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm5_read_sync
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DADD,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DADD,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"d\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"dd\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DMAX,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DMAX,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"d\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"dd\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DMIN,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DMIN,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"d\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"dd\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DMUL,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DMUL,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"d\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"dd\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DEQ,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DEQO,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"dd\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DGE,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DGEO,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"dd\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DLT,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DLT,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"dd\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DNE,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DNE,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"dd\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DMOV,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DMOV,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"d\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"d\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DMOVC,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DMOVC,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"d\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"udd\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DTOF,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DTOF,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"d\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_FTOD,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_FTOD,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"d\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_EVAL_SAMPLE_INDEX,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_EVAL_SAMPLE_INDEX,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"fi\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_EVAL_CENTROID,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_EVAL_CENTROID,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"f\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_GS_INSTANCES,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DCL_GS_INSTANCES,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"\0\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"\0\0\0\0\0\0"),
                read_opcode_func: Some(
                    shader_sm4_read_declaration_count
                        as unsafe extern "C" fn(
                            *mut vkd3d_shader_instruction,
                            uint32_t,
                            uint32_t,
                            *const uint32_t,
                            ::core::ffi::c_uint,
                            *mut vkd3d_shader_sm4_parser,
                        ) -> (),
                ),
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DDIV,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DDIV,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"d\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"dd\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DFMA,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DFMA,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"d\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"ddd\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DRCP,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DRCP,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"d\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"d\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_MSAD,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_MSAD,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"uuu\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DTOI,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DTOI,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"i\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"d\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DTOU,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_DTOU,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"d\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_ITOD,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_ITOD,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"d\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"i\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_UTOD,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_UTOD,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"d\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"u\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_GATHER4_S,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_GATHER4_S,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"uu"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f**\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_GATHER4_C_S,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_GATHER4_C_S,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"fu"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f**f\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_GATHER4_PO_S,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_GATHER4_PO_S,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"fu"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"fi**\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_GATHER4_PO_C_S,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_GATHER4_PO_C_S,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"fu"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"fi**f\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_LD_S,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_LD_S,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"uu"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"i*\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_LD2DMS_S,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_LD2DMS_S,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"uu"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"i*i\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_LD_UAV_TYPED_S,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_LD_UAV_TYPED_S,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"uu"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"iU\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_LD_RAW_S,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_LD_RAW_S,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"uu"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"iU\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_LD_STRUCTURED_S,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_LD_STRUCTURED_S,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"uu"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"ii*\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_SAMPLE_LOD_S,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_SAMPLE_LOD_S,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"uu"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f**f\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_SAMPLE_C_LZ_S,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_SAMPLE_C_LZ_S,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"fu"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f**f\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_SAMPLE_CL_S,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_SAMPLE_CL_S,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"uu"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f**f\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_SAMPLE_B_CL_S,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_SAMPLE_B_CL_S,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"uu"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f**ff\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_SAMPLE_GRAD_CL_S,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_SAMPLE_GRAD_CL_S,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"uu"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f**fff"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_SAMPLE_C_CL_S,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_SAMPLE_C_CL_S,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"fu"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"f**ff\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
            vkd3d_sm4_opcode_info {
                opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_CHECK_ACCESS_FULLY_MAPPED,
                handler_idx: vkd3d_shader_opcode::VSIR_OP_CHECK_ACCESS_FULLY_MAPPED,
                dst_info: ::core::mem::transmute::<
                    [u8; 2],
                    [::core::ffi::c_char; 2],
                >(*b"u\0"),
                src_info: ::core::mem::transmute::<
                    [u8; 6],
                    [::core::ffi::c_char; 6],
                >(*b"u\0\0\0\0\0"),
                read_opcode_func: None,
                is_conditional_op: false,
            },
        ]
    };
    static mut register_type_table: [vkd3d_sm4_register_type_info; 36] = [
        vkd3d_sm4_register_type_info {
            sm4_type: vkd3d_sm4_register_type::VKD3D_SM4_RT_TEMP,
            vsir_type: vsir_register_type::VSIR_REGISTER_TEMP,
            default_src_swizzle_type: vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_VEC4,
        },
        vkd3d_sm4_register_type_info {
            sm4_type: vkd3d_sm4_register_type::VKD3D_SM4_RT_INPUT,
            vsir_type: vsir_register_type::VSIR_REGISTER_INPUT,
            default_src_swizzle_type: vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_VEC4,
        },
        vkd3d_sm4_register_type_info {
            sm4_type: vkd3d_sm4_register_type::VKD3D_SM4_RT_OUTPUT,
            vsir_type: vsir_register_type::VSIR_REGISTER_OUTPUT,
            default_src_swizzle_type: vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_INVALID,
        },
        vkd3d_sm4_register_type_info {
            sm4_type: vkd3d_sm4_register_type::VKD3D_SM4_RT_INDEXABLE_TEMP,
            vsir_type: vsir_register_type::VSIR_REGISTER_IDXTEMP,
            default_src_swizzle_type: vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_VEC4,
        },
        vkd3d_sm4_register_type_info {
            sm4_type: vkd3d_sm4_register_type::VKD3D_SM4_RT_IMMCONST,
            vsir_type: vsir_register_type::VSIR_REGISTER_IMMCONST,
            default_src_swizzle_type: vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_NONE,
        },
        vkd3d_sm4_register_type_info {
            sm4_type: vkd3d_sm4_register_type::VKD3D_SM4_RT_IMMCONST64,
            vsir_type: vsir_register_type::VSIR_REGISTER_IMMCONST64,
            default_src_swizzle_type: vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_NONE,
        },
        vkd3d_sm4_register_type_info {
            sm4_type: vkd3d_sm4_register_type::VKD3D_SM4_RT_SAMPLER,
            vsir_type: vsir_register_type::VSIR_REGISTER_SAMPLER,
            default_src_swizzle_type: vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_SCALAR,
        },
        vkd3d_sm4_register_type_info {
            sm4_type: vkd3d_sm4_register_type::VKD3D_SM4_RT_RESOURCE,
            vsir_type: vsir_register_type::VSIR_REGISTER_RESOURCE,
            default_src_swizzle_type: vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_VEC4,
        },
        vkd3d_sm4_register_type_info {
            sm4_type: vkd3d_sm4_register_type::VKD3D_SM4_RT_CONSTBUFFER,
            vsir_type: vsir_register_type::VSIR_REGISTER_CONSTBUFFER,
            default_src_swizzle_type: vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_VEC4,
        },
        vkd3d_sm4_register_type_info {
            sm4_type: vkd3d_sm4_register_type::VKD3D_SM4_RT_IMMCONSTBUFFER,
            vsir_type: vsir_register_type::VSIR_REGISTER_IMMCONSTBUFFER,
            default_src_swizzle_type: vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_VEC4,
        },
        vkd3d_sm4_register_type_info {
            sm4_type: vkd3d_sm4_register_type::VKD3D_SM4_RT_PRIMID,
            vsir_type: vsir_register_type::VSIR_REGISTER_PRIMID,
            default_src_swizzle_type: vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_NONE,
        },
        vkd3d_sm4_register_type_info {
            sm4_type: vkd3d_sm4_register_type::VKD3D_SM4_RT_DEPTHOUT,
            vsir_type: vsir_register_type::VSIR_REGISTER_DEPTHOUT,
            default_src_swizzle_type: vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_VEC4,
        },
        vkd3d_sm4_register_type_info {
            sm4_type: vkd3d_sm4_register_type::VKD3D_SM4_RT_NULL,
            vsir_type: vsir_register_type::VSIR_REGISTER_NULL,
            default_src_swizzle_type: vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_INVALID,
        },
        vkd3d_sm4_register_type_info {
            sm4_type: vkd3d_sm4_register_type::VKD3D_SM4_RT_RASTERIZER,
            vsir_type: vsir_register_type::VSIR_REGISTER_RASTERIZER,
            default_src_swizzle_type: vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_SCALAR,
        },
        vkd3d_sm4_register_type_info {
            sm4_type: vkd3d_sm4_register_type::VKD3D_SM4_RT_OMASK,
            vsir_type: vsir_register_type::VSIR_REGISTER_SAMPLEMASK,
            default_src_swizzle_type: vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_VEC4,
        },
        vkd3d_sm4_register_type_info {
            sm4_type: vkd3d_sm4_register_type::VKD3D_SM5_RT_STREAM,
            vsir_type: vsir_register_type::VSIR_REGISTER_STREAM,
            default_src_swizzle_type: vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_VEC4,
        },
        vkd3d_sm4_register_type_info {
            sm4_type: vkd3d_sm4_register_type::VKD3D_SM5_RT_FUNCTION_BODY,
            vsir_type: vsir_register_type::VSIR_REGISTER_FUNCTIONBODY,
            default_src_swizzle_type: vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_VEC4,
        },
        vkd3d_sm4_register_type_info {
            sm4_type: vkd3d_sm4_register_type::VKD3D_SM5_RT_FUNCTION_POINTER,
            vsir_type: vsir_register_type::VSIR_REGISTER_FUNCTIONPOINTER,
            default_src_swizzle_type: vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_VEC4,
        },
        vkd3d_sm4_register_type_info {
            sm4_type: vkd3d_sm4_register_type::VKD3D_SM5_RT_OUTPUT_CONTROL_POINT_ID,
            vsir_type: vsir_register_type::VSIR_REGISTER_OUTPOINTID,
            default_src_swizzle_type: vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_VEC4,
        },
        vkd3d_sm4_register_type_info {
            sm4_type: vkd3d_sm4_register_type::VKD3D_SM5_RT_FORK_INSTANCE_ID,
            vsir_type: vsir_register_type::VSIR_REGISTER_FORKINSTID,
            default_src_swizzle_type: vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_VEC4,
        },
        vkd3d_sm4_register_type_info {
            sm4_type: vkd3d_sm4_register_type::VKD3D_SM5_RT_JOIN_INSTANCE_ID,
            vsir_type: vsir_register_type::VSIR_REGISTER_JOININSTID,
            default_src_swizzle_type: vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_VEC4,
        },
        vkd3d_sm4_register_type_info {
            sm4_type: vkd3d_sm4_register_type::VKD3D_SM5_RT_INPUT_CONTROL_POINT,
            vsir_type: vsir_register_type::VSIR_REGISTER_INCONTROLPOINT,
            default_src_swizzle_type: vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_VEC4,
        },
        vkd3d_sm4_register_type_info {
            sm4_type: vkd3d_sm4_register_type::VKD3D_SM5_RT_OUTPUT_CONTROL_POINT,
            vsir_type: vsir_register_type::VSIR_REGISTER_OUTCONTROLPOINT,
            default_src_swizzle_type: vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_VEC4,
        },
        vkd3d_sm4_register_type_info {
            sm4_type: vkd3d_sm4_register_type::VKD3D_SM5_RT_PATCH_CONSTANT_DATA,
            vsir_type: vsir_register_type::VSIR_REGISTER_PATCHCONST,
            default_src_swizzle_type: vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_VEC4,
        },
        vkd3d_sm4_register_type_info {
            sm4_type: vkd3d_sm4_register_type::VKD3D_SM5_RT_DOMAIN_LOCATION,
            vsir_type: vsir_register_type::VSIR_REGISTER_TESSCOORD,
            default_src_swizzle_type: vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_VEC4,
        },
        vkd3d_sm4_register_type_info {
            sm4_type: vkd3d_sm4_register_type::VKD3D_SM5_RT_UAV,
            vsir_type: vsir_register_type::VSIR_REGISTER_UAV,
            default_src_swizzle_type: vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_VEC4,
        },
        vkd3d_sm4_register_type_info {
            sm4_type: vkd3d_sm4_register_type::VKD3D_SM5_RT_SHARED_MEMORY,
            vsir_type: vsir_register_type::VSIR_REGISTER_GROUPSHAREDMEM,
            default_src_swizzle_type: vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_VEC4,
        },
        vkd3d_sm4_register_type_info {
            sm4_type: vkd3d_sm4_register_type::VKD3D_SM5_RT_THREAD_ID,
            vsir_type: vsir_register_type::VSIR_REGISTER_THREADID,
            default_src_swizzle_type: vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_VEC4,
        },
        vkd3d_sm4_register_type_info {
            sm4_type: vkd3d_sm4_register_type::VKD3D_SM5_RT_THREAD_GROUP_ID,
            vsir_type: vsir_register_type::VSIR_REGISTER_THREADGROUPID,
            default_src_swizzle_type: vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_VEC4,
        },
        vkd3d_sm4_register_type_info {
            sm4_type: vkd3d_sm4_register_type::VKD3D_SM5_RT_LOCAL_THREAD_ID,
            vsir_type: vsir_register_type::VSIR_REGISTER_LOCALTHREADID,
            default_src_swizzle_type: vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_VEC4,
        },
        vkd3d_sm4_register_type_info {
            sm4_type: vkd3d_sm4_register_type::VKD3D_SM5_RT_COVERAGE,
            vsir_type: vsir_register_type::VSIR_REGISTER_COVERAGE,
            default_src_swizzle_type: vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_VEC4,
        },
        vkd3d_sm4_register_type_info {
            sm4_type: vkd3d_sm4_register_type::VKD3D_SM5_RT_LOCAL_THREAD_INDEX,
            vsir_type: vsir_register_type::VSIR_REGISTER_LOCALTHREADINDEX,
            default_src_swizzle_type: vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_VEC4,
        },
        vkd3d_sm4_register_type_info {
            sm4_type: vkd3d_sm4_register_type::VKD3D_SM5_RT_GS_INSTANCE_ID,
            vsir_type: vsir_register_type::VSIR_REGISTER_GSINSTID,
            default_src_swizzle_type: vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_SCALAR,
        },
        vkd3d_sm4_register_type_info {
            sm4_type: vkd3d_sm4_register_type::VKD3D_SM5_RT_DEPTHOUT_GREATER_EQUAL,
            vsir_type: vsir_register_type::VSIR_REGISTER_DEPTHOUTGE,
            default_src_swizzle_type: vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_VEC4,
        },
        vkd3d_sm4_register_type_info {
            sm4_type: vkd3d_sm4_register_type::VKD3D_SM5_RT_DEPTHOUT_LESS_EQUAL,
            vsir_type: vsir_register_type::VSIR_REGISTER_DEPTHOUTLE,
            default_src_swizzle_type: vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_VEC4,
        },
        vkd3d_sm4_register_type_info {
            sm4_type: vkd3d_sm4_register_type::VKD3D_SM5_RT_OUTPUT_STENCIL_REF,
            vsir_type: vsir_register_type::VSIR_REGISTER_OUTSTENCILREF,
            default_src_swizzle_type: vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_VEC4,
        },
    ];
    static mut stat_field_table: [vkd3d_sm4_stat_field_info; 137] = [
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_MOV,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_MOV,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_MOVC,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_MOVC,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DMOV,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_MOV,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DMOVC,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_MOVC,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_ITOF,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_CONV,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_FTOI,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_CONV,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_FTOU,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_CONV,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_UTOF,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_CONV,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DTOU,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_CONV,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_UTOD,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_CONV,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DTOF,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_CONV,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_FTOD,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_CONV,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DTOI,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_CONV,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_ITOD,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_CONV,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_F32TOF16,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_CONV,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_F16TOF32,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_CONV,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_ADD,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_FLOAT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DIV,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_FLOAT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DP2,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_FLOAT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DP3,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_FLOAT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DP4,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_FLOAT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_EQ,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_FLOAT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_EXP,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_FLOAT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_FRC,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_FLOAT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_GE,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_FLOAT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_LT,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_FLOAT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_MAD,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_FLOAT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_MIN,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_FLOAT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_MAX,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_FLOAT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_MUL,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_FLOAT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_NE,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_FLOAT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_ROUND_NE,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_FLOAT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_ROUND_NI,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_FLOAT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_ROUND_PI,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_FLOAT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_ROUND_Z,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_FLOAT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_RSQ,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_FLOAT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_SQRT,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_FLOAT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_SINCOS,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_FLOAT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_RCP,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_FLOAT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DADD,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_FLOAT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DMAX,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_FLOAT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DMIN,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_FLOAT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DMUL,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_FLOAT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DEQ,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_FLOAT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DGE,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_FLOAT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DLT,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_FLOAT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DNE,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_FLOAT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DDIV,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_FLOAT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DFMA,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_FLOAT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DRCP,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_FLOAT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_IADD,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_INT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_IEQ,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_INT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_IGE,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_INT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_ILT,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_INT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_IMAD,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_INT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_IMAX,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_INT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_IMIN,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_INT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_IMUL,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_INT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_INE,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_INT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_INEG,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_INT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_ISHL,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_INT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_ISHR,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_INT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_ITOF,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_INT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_UDIV,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_UINT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_ULT,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_UINT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_UGE,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_UINT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_UMUL,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_UINT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_UMAX,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_UINT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_UMIN,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_UINT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_USHR,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_UINT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_EMIT,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_EMIT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_CUT,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_CUT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_EMIT_STREAM,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_EMIT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_CUT_STREAM,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_CUT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_SAMPLE,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_SAMPLE,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_SAMPLE_LOD,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_SAMPLE,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_SAMPLE_LOD_S,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_SAMPLE,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_SAMPLE_CL_S,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_SAMPLE,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_SAMPLE_C,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_SAMPLE_C,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_SAMPLE_C_LZ,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_SAMPLE_C,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_SAMPLE_C_LZ_S,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_SAMPLE_C,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_SAMPLE_C_CL_S,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_SAMPLE_C,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_SAMPLE_GRAD,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_SAMPLE_GRAD,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_SAMPLE_GRAD_CL_S,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_SAMPLE_GRAD,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_SAMPLE_B,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_SAMPLE_BIAS,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_GATHER4,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_GATHER,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_GATHER4_PO,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_GATHER,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_LOD,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_LOD,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_LD,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_LOAD,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_LD2DMS,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_LOAD,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_LD_UAV_TYPED,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_LOAD,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_LD_RAW,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_LOAD,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_LD_STRUCTURED,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_LOAD,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_LD_S,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_LOAD,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_LD2DMS_S,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_LOAD,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_LD_UAV_TYPED_S,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_LOAD,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_LD_RAW_S,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_LOAD,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_LD_STRUCTURED_S,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_LOAD,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_STORE_UAV_TYPED,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_STORE,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_STORE_RAW,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_STORE,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_STORE_STRUCTURED,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_STORE,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_VERTICES_OUT,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_DCL_VERTICES_OUT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_INPUT_PRIMITIVE,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_DCL_INPUT_PRIMITIVE,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_OUTPUT_TOPOLOGY,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_DCL_OUTPUT_TOPOLOGY,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_GS_INSTANCES,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_DCL_GS_INSTANCES,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_AND,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_BITWISE,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_NOT,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_BITWISE,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_OR,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_BITWISE,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_XOR,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_BITWISE,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_ATOMIC_AND,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_ATOMIC,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_ATOMIC_OR,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_ATOMIC,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_ATOMIC_XOR,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_ATOMIC,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_ATOMIC_CMP_STORE,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_ATOMIC,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_ATOMIC_IADD,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_ATOMIC,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_ATOMIC_IMAX,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_ATOMIC,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_ATOMIC_IMIN,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_ATOMIC,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_ATOMIC_UMAX,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_ATOMIC,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_ATOMIC_UMIN,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_ATOMIC,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_IMM_ATOMIC_ALLOC,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_ATOMIC,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_IMM_ATOMIC_CONSUME,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_ATOMIC,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_IMM_ATOMIC_IADD,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_ATOMIC,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_IMM_ATOMIC_AND,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_ATOMIC,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_IMM_ATOMIC_OR,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_ATOMIC,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_IMM_ATOMIC_XOR,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_ATOMIC,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_IMM_ATOMIC_EXCH,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_ATOMIC,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_IMM_ATOMIC_CMP_EXCH,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_ATOMIC,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_IMM_ATOMIC_IMAX,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_ATOMIC,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_IMM_ATOMIC_IMIN,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_ATOMIC,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_IMM_ATOMIC_UMAX,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_ATOMIC,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_IMM_ATOMIC_UMIN,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_ATOMIC,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_TESSELLATOR_DOMAIN,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_TESS_DOMAIN,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_TESSELLATOR_PARTITIONING,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_TESS_PARTITIONING,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_TESSELLATOR_OUTPUT_PRIMITIVE,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_TESS_OUTPUT_PRIMITIVE,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_INPUT_CONTROL_POINT_COUNT,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_TESS_CONTROL_POINT_COUNT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_OUTPUT_CONTROL_POINT_COUNT,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_TESS_CONTROL_POINT_COUNT,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_SYNC,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_BARRIER,
        },
        vkd3d_sm4_stat_field_info {
            opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_TEMPS,
            field: vkd3d_sm4_stat_field::VKD3D_STAT_TEMPS,
        },
    ];
    memset(
        lookup as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<vkd3d_sm4_lookup_tables>(),
    );
    i = 0 as ::core::ffi::c_uint;
    while (i as usize)
        < ::core::mem::size_of::<[vkd3d_sm4_opcode_info; 221]>()
            .wrapping_div(::core::mem::size_of::<vkd3d_sm4_opcode_info>())
    {
        let mut info: *const vkd3d_sm4_opcode_info = (&raw const opcode_table
            as *const vkd3d_sm4_opcode_info)
            .offset(i as isize);
        (*lookup).opcode_info_from_sm4[(*info).opcode.0 as usize] = info
            as *const vkd3d_sm4_opcode_info;
        (*lookup).opcode_info_from_vsir[(*info).handler_idx.0 as usize] = info;
        i = i.wrapping_add(1);
    }
    i = 0 as ::core::ffi::c_uint;
    while (i as usize)
        < ::core::mem::size_of::<[vkd3d_sm4_register_type_info; 36]>()
            .wrapping_div(::core::mem::size_of::<vkd3d_sm4_register_type_info>())
    {
        let mut info_0: *const vkd3d_sm4_register_type_info = (&raw const register_type_table
            as *const vkd3d_sm4_register_type_info)
            .offset(i as isize);
        (*lookup).register_type_info_from_sm4[(*info_0).sm4_type.0 as usize] = info_0
            as *const vkd3d_sm4_register_type_info;
        (*lookup).register_type_info_from_vsir[(*info_0).vsir_type.0 as usize] = info_0;
        i = i.wrapping_add(1);
    }
    i = 0 as ::core::ffi::c_uint;
    while (i as usize)
        < ::core::mem::size_of::<[vkd3d_sm4_stat_field_info; 137]>()
            .wrapping_div(::core::mem::size_of::<vkd3d_sm4_stat_field_info>())
    {
        let mut info_1: *const vkd3d_sm4_stat_field_info = (&raw const stat_field_table
            as *const vkd3d_sm4_stat_field_info)
            .offset(i as isize);
        (*lookup).stat_field_from_sm4[(*info_1).opcode.0 as usize] = info_1;
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn get_info_from_sm4_opcode(
    mut lookup: *const vkd3d_sm4_lookup_tables,
    mut sm4_opcode: vkd3d_sm4_opcode,
) -> *const vkd3d_sm4_opcode_info {
    if sm4_opcode.0 >= vkd3d_sm4_opcode::VKD3D_SM4_OP_COUNT.0 {
        return ::core::ptr::null::<vkd3d_sm4_opcode_info>();
    }
    return (*lookup).opcode_info_from_sm4[sm4_opcode.0 as usize];
}
unsafe extern "C" fn get_info_from_vsir_opcode(
    mut lookup: *const vkd3d_sm4_lookup_tables,
    mut vsir_opcode: vkd3d_shader_opcode,
) -> *const vkd3d_sm4_opcode_info {
    if vsir_opcode.0 >= vkd3d_shader_opcode::VSIR_OP_COUNT.0 {
        return ::core::ptr::null::<vkd3d_sm4_opcode_info>();
    }
    return (*lookup).opcode_info_from_vsir[vsir_opcode.0 as usize];
}
unsafe extern "C" fn opcode_info_get_dst_count(
    mut info: *const vkd3d_sm4_opcode_info,
) -> ::core::ffi::c_uint {
    return strnlen(
        &raw const (*crate::required(info)).dst_info as *const ::core::ffi::c_char,
        SM4_MAX_DST_COUNT as size_t,
    ) as ::core::ffi::c_uint;
}
unsafe extern "C" fn opcode_info_get_src_count(
    mut info: *const vkd3d_sm4_opcode_info,
) -> ::core::ffi::c_uint {
    return strnlen(
        &raw const (*crate::required(info)).src_info as *const ::core::ffi::c_char,
        SM4_MAX_SRC_COUNT as size_t,
    ) as ::core::ffi::c_uint;
}
unsafe extern "C" fn get_info_from_sm4_register_type(
    mut lookup: *const vkd3d_sm4_lookup_tables,
    mut sm4_type: vkd3d_sm4_register_type,
) -> *const vkd3d_sm4_register_type_info {
    if sm4_type.0 >= vkd3d_sm4_register_type::VKD3D_SM4_REGISTER_TYPE_COUNT.0 {
        return ::core::ptr::null::<vkd3d_sm4_register_type_info>();
    }
    return (*lookup).register_type_info_from_sm4[sm4_type.0 as usize];
}
unsafe extern "C" fn get_info_from_vsir_register_type(
    mut lookup: *const vkd3d_sm4_lookup_tables,
    mut vsir_type: vsir_register_type,
) -> *const vkd3d_sm4_register_type_info {
    if vsir_type.0 >= vsir_register_type::VSIR_REGISTER_TYPE_COUNT.0 {
        return ::core::ptr::null::<vkd3d_sm4_register_type_info>();
    }
    return (*lookup).register_type_info_from_vsir[vsir_type.0 as usize];
}
unsafe extern "C" fn get_stat_field_from_sm4_opcode(
    mut lookup: *const vkd3d_sm4_lookup_tables,
    mut sm4_opcode: vkd3d_sm4_opcode,
) -> vkd3d_sm4_stat_field {
    let mut field_info: *const vkd3d_sm4_stat_field_info = ::core::ptr::null::<
        vkd3d_sm4_stat_field_info,
    >();
    if sm4_opcode.0 >= vkd3d_sm4_opcode::VKD3D_SM4_OP_COUNT.0
        || {
            field_info = (*lookup).stat_field_from_sm4[sm4_opcode.0 as usize];
            field_info.is_null()
        }
    {
        return vkd3d_sm4_stat_field::VKD3D_STAT_UNUSED;
    }
    return (*field_info).field;
}
unsafe extern "C" fn map_data_type(mut t: ::core::ffi::c_char) -> vsir_data_type {
    match t as ::core::ffi::c_int {
        100 => return vsir_data_type::VSIR_DATA_F64,
        102 => return vsir_data_type::VSIR_DATA_F32,
        105 => return vsir_data_type::VSIR_DATA_I32,
        117 => return vsir_data_type::VSIR_DATA_U32,
        79 => return vsir_data_type::VSIR_DATA_OPAQUE,
        42 => return vsir_data_type::VSIR_DATA_UNUSED,
        _ => {
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"map_data_type\0".as_ptr() as *const ::core::ffi::c_char,
                b"Invalid data type '%c'.\n\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (t as ::core::ffi::c_int) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            return vsir_data_type::VSIR_DATA_F32;
        }
    };
}
unsafe extern "C" fn shader_sm4_read_reg_idx(
    mut tpf: *mut vkd3d_shader_sm4_parser,
    mut ptr: *mut *const uint32_t,
    mut end: *const uint32_t,
    mut addressing: uint32_t,
    mut reg_idx: *mut vsir_register_index,
) -> bool {
    if addressing & VKD3D_SM4_ADDRESSING_RELATIVE as uint32_t != 0 {
        let mut rel_addr: *mut vsir_src_operand = vsir_program_get_src_operands(
            (*tpf).program,
            1 as ::core::ffi::c_uint,
        );
        (*reg_idx).rel_addr = rel_addr as *mut vsir_src_operand;
        if (*reg_idx).rel_addr.is_null() {
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"shader_sm4_read_reg_idx\0".as_ptr() as *const ::core::ffi::c_char,
                b"Failed to get src param for relative addressing.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return r#false != 0;
        }
        if addressing & VKD3D_SM4_ADDRESSING_OFFSET as uint32_t != 0 {
            let c2rust_fresh9 = *ptr;
            *ptr = (*ptr).offset(1);
            (*reg_idx).offset = *c2rust_fresh9 as ::core::ffi::c_uint;
        } else {
            (*reg_idx).offset = 0 as ::core::ffi::c_uint;
        }
        tpf_read_src_operand(tpf, ptr, end, vsir_data_type::VSIR_DATA_I32, rel_addr);
    } else {
        (*reg_idx).rel_addr = ::core::ptr::null_mut::<vsir_src_operand>();
        let c2rust_fresh10 = *ptr;
        *ptr = (*ptr).offset(1);
        (*reg_idx).offset = *c2rust_fresh10 as ::core::ffi::c_uint;
    }
    return r#true != 0;
}
unsafe extern "C" fn shader_sm4_read_param(
    mut r#priv: *mut vkd3d_shader_sm4_parser,
    mut ptr: *mut *const uint32_t,
    mut end: *const uint32_t,
    mut data_type: vsir_data_type,
    mut param: *mut vsir_operand,
    mut modifier: *mut vkd3d_shader_src_modifier,
) -> bool {
    let mut register_type_info: *const vkd3d_sm4_register_type_info = ::core::ptr::null::<
        vkd3d_sm4_register_type_info,
    >();
    let mut precision: vkd3d_sm4_register_precision = vkd3d_sm4_register_precision::VKD3D_SM4_REGISTER_PRECISION_DEFAULT;
    let mut token: uint32_t = 0;
    let mut order: uint32_t = 0;
    let mut extended: uint32_t = 0;
    let mut addressing: uint32_t = 0;
    let mut register_type: vkd3d_sm4_register_type = vkd3d_sm4_register_type::VKD3D_SM4_RT_TEMP;
    let mut vsir_register_type_0: vsir_register_type = vsir_register_type::VSIR_REGISTER_TEMP;
    let mut r#type: vkd3d_sm4_extended_operand_type = vkd3d_sm4_extended_operand_type::VKD3D_SM4_EXTENDED_OPERAND_NONE;
    let mut sm4_dimension: vkd3d_sm4_dimension = vkd3d_sm4_dimension::VKD3D_SM4_DIMENSION_NONE;
    let mut m: vkd3d_sm4_register_modifier = vkd3d_sm4_register_modifier::VKD3D_SM4_REGISTER_MODIFIER_NONE;
    if *ptr >= end {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"shader_sm4_read_param\0".as_ptr() as *const ::core::ffi::c_char,
            b"Invalid ptr %p >= end %p.\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (*ptr) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (end) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        return r#false != 0;
    }
    let c2rust_fresh7 = *ptr;
    *ptr = (*ptr).offset(1);
    token = *c2rust_fresh7;
    register_type = vkd3d_sm4_register_type(
        ((token & VKD3D_SM4_REGISTER_TYPE_MASK as uint32_t)
            >> VKD3D_SM4_REGISTER_TYPE_SHIFT) as ::core::ffi::c_uint,
    );
    register_type_info = get_info_from_sm4_register_type(
        &raw mut (*r#priv).lookup,
        register_type,
    );
    if register_type_info.is_null() {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"shader_sm4_read_param\0".as_ptr() as *const ::core::ffi::c_char,
            b"Unhandled register type %#x.\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (register_type.0) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        vsir_register_type_0 = vsir_register_type::VSIR_REGISTER_TEMP;
    } else {
        vsir_register_type_0 = (*crate::required(register_type_info)).vsir_type;
    }
    order = (token & VKD3D_SM4_REGISTER_ORDER_MASK as uint32_t)
        >> VKD3D_SM4_REGISTER_ORDER_SHIFT;
    vsir_operand_init(
        param,
        vsir_register_type_0,
        data_type,
        order as ::core::ffi::c_uint,
    );
    (*param).precision = vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT;
    (*param).non_uniform = r#false != 0;
    *modifier = vkd3d_shader_src_modifier::VKD3DSPSM_NONE;
    if token & VKD3D_SM4_EXTENDED_OPERAND as uint32_t != 0 {
        if *ptr >= end {
            let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
            let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel_1,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class_1,
                b"shader_sm4_read_param\0".as_ptr() as *const ::core::ffi::c_char,
                b"Invalid ptr %p >= end %p.\n\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (*ptr) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (end) as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
            return r#false != 0;
        }
        let c2rust_fresh8 = *ptr;
        *ptr = (*ptr).offset(1);
        extended = *c2rust_fresh8;
        if extended & VKD3D_SM4_EXTENDED_OPERAND as uint32_t != 0 {
            let vkd3d_dbg_class_2: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
            let mut vkd3d_dbg_channel_2: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel_2,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class_2,
                b"shader_sm4_read_param\0".as_ptr() as *const ::core::ffi::c_char,
                b"Skipping second-order extended operand.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            *ptr = (*ptr).offset((*ptr < end) as ::core::ffi::c_int as isize);
        }
        r#type = vkd3d_sm4_extended_operand_type(
            (extended & VKD3D_SM4_EXTENDED_OPERAND_TYPE_MASK as uint32_t)
                as ::core::ffi::c_uint,
        );
        if r#type.0
            == vkd3d_sm4_extended_operand_type::VKD3D_SM4_EXTENDED_OPERAND_MODIFIER.0
        {
            m = vkd3d_sm4_register_modifier(
                ((extended & VKD3D_SM4_REGISTER_MODIFIER_MASK as uint32_t)
                    >> VKD3D_SM4_REGISTER_MODIFIER_SHIFT) as ::core::ffi::c_uint,
            );
            match m {
                vkd3d_sm4_register_modifier::VKD3D_SM4_REGISTER_MODIFIER_NEGATE => {
                    *modifier = vkd3d_shader_src_modifier::VKD3DSPSM_NEG;
                }
                vkd3d_sm4_register_modifier::VKD3D_SM4_REGISTER_MODIFIER_ABS => {
                    *modifier = vkd3d_shader_src_modifier::VKD3DSPSM_ABS;
                }
                vkd3d_sm4_register_modifier::VKD3D_SM4_REGISTER_MODIFIER_ABS_NEGATE => {
                    *modifier = vkd3d_shader_src_modifier::VKD3DSPSM_ABSNEG;
                }
                vkd3d_sm4_register_modifier::VKD3D_SM4_REGISTER_MODIFIER_NONE => {}
                _ => {
                    let vkd3d_dbg_class_3: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                    let mut vkd3d_dbg_channel_3: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                    vkd3d_debug_channel_printf(
                        vkd3d_dbg_channel_3,
                        VKD3D_DEBUG_ENV_NAME.as_ptr(),
                        vkd3d_dbg_class_3,
                        b"shader_sm4_read_param\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Unhandled register modifier %#x.\n\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                integer: (m.0) as u32 as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                }
            }
            precision = vkd3d_sm4_register_precision(
                ((extended & VKD3D_SM4_REGISTER_PRECISION_MASK as uint32_t)
                    >> VKD3D_SM4_REGISTER_PRECISION_SHIFT) as ::core::ffi::c_uint,
            );
            if precision.0 as usize
                >= ::core::mem::size_of::<[vkd3d_shader_register_precision; 6]>()
                    .wrapping_div(
                        ::core::mem::size_of::<vkd3d_shader_register_precision>(),
                    )
                || register_precision_table[precision.0 as usize].0
                    == vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_INVALID
                        .0
            {
                let vkd3d_dbg_class_4: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                let mut vkd3d_dbg_channel_4: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_4,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_4,
                    b"shader_sm4_read_param\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Unhandled register precision %#x.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: (precision.0) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
                (*param).precision = vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_INVALID;
            } else {
                (*param).precision = register_precision_table[precision.0 as usize];
            }
            if extended & VKD3D_SM4_REGISTER_NON_UNIFORM_MASK as uint32_t != 0 {
                (*param).non_uniform = r#true != 0;
            }
            extended = (extended as ::core::ffi::c_uint
                & !(VKD3D_SM4_EXTENDED_OPERAND_TYPE_MASK
                    | VKD3D_SM4_REGISTER_MODIFIER_MASK
                    | VKD3D_SM4_REGISTER_PRECISION_MASK
                    | VKD3D_SM4_REGISTER_NON_UNIFORM_MASK | VKD3D_SM4_EXTENDED_OPERAND))
                as uint32_t;
            if extended != 0 {
                let vkd3d_dbg_class_5: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                let mut vkd3d_dbg_channel_5: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_5,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_5,
                    b"shader_sm4_read_param\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Skipping unhandled extended operand bits 0x%08x.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: (extended) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
            }
        } else if r#type.0 != 0 {
            let vkd3d_dbg_class_6: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
            let mut vkd3d_dbg_channel_6: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel_6,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class_6,
                b"shader_sm4_read_param\0".as_ptr() as *const ::core::ffi::c_char,
                b"Skipping unhandled extended operand token 0x%08x (type %#x).\n\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (extended) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (r#type.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
    }
    if order >= 1 as uint32_t {
        addressing = (token & VKD3D_SM4_ADDRESSING_MASK0 as uint32_t)
            >> VKD3D_SM4_ADDRESSING_SHIFT0;
        if !shader_sm4_read_reg_idx(
            r#priv,
            ptr,
            end,
            addressing,
            (&raw mut (*param).idx as *mut vsir_register_index).offset(0isize),
        ) {
            let vkd3d_dbg_class_7: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel_7: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel_7,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class_7,
                b"shader_sm4_read_param\0".as_ptr() as *const ::core::ffi::c_char,
                b"Failed to read register index.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return r#false != 0;
        }
    }
    if order >= 2 as uint32_t {
        addressing = (token & VKD3D_SM4_ADDRESSING_MASK1 as uint32_t)
            >> VKD3D_SM4_ADDRESSING_SHIFT1;
        if !shader_sm4_read_reg_idx(
            r#priv,
            ptr,
            end,
            addressing,
            (&raw mut (*param).idx as *mut vsir_register_index).offset(1isize),
        ) {
            let vkd3d_dbg_class_8: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel_8: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel_8,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class_8,
                b"shader_sm4_read_param\0".as_ptr() as *const ::core::ffi::c_char,
                b"Failed to read register index.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return r#false != 0;
        }
    }
    if order >= 3 as uint32_t {
        addressing = (token & VKD3D_SM4_ADDRESSING_MASK2 as uint32_t)
            >> VKD3D_SM4_ADDRESSING_SHIFT2;
        if !shader_sm4_read_reg_idx(
            r#priv,
            ptr,
            end,
            addressing,
            (&raw mut (*param).idx as *mut vsir_register_index).offset(2isize),
        ) {
            let vkd3d_dbg_class_9: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel_9: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel_9,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class_9,
                b"shader_sm4_read_param\0".as_ptr() as *const ::core::ffi::c_char,
                b"Failed to read register index.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return r#false != 0;
        }
    }
    if order > 3 as uint32_t {
        let vkd3d_dbg_class_10: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
        let mut vkd3d_dbg_channel_10: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_10,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_10,
            b"shader_sm4_read_param\0".as_ptr() as *const ::core::ffi::c_char,
            b"Unhandled order %u.\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (order) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return r#false != 0;
    }
    sm4_dimension = vkd3d_sm4_dimension(
        ((token & VKD3D_SM4_DIMENSION_MASK as uint32_t) >> VKD3D_SM4_DIMENSION_SHIFT)
            as ::core::ffi::c_uint,
    );
    (*param).dimension = vsir_dimension_from_sm4_dimension(sm4_dimension);
    if register_type.0 == vkd3d_sm4_register_type::VKD3D_SM4_RT_IMMCONST.0
        || register_type.0 == vkd3d_sm4_register_type::VKD3D_SM4_RT_IMMCONST64.0
    {
        let mut u32_count: ::core::ffi::c_uint = 0;
        match (*param).dimension {
            vsir_dimension::VSIR_DIMENSION_SCALAR => {
                u32_count = (1 as ::core::ffi::c_int
                    + (register_type.0
                        == vkd3d_sm4_register_type::VKD3D_SM4_RT_IMMCONST64.0)
                        as ::core::ffi::c_int) as ::core::ffi::c_uint;
                if end.offset_from(*ptr) < u32_count as isize {
                    let vkd3d_dbg_class_11: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
                    let mut vkd3d_dbg_channel_11: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                    vkd3d_debug_channel_printf(
                        vkd3d_dbg_channel_11,
                        VKD3D_DEBUG_ENV_NAME.as_ptr(),
                        vkd3d_dbg_class_11,
                        b"shader_sm4_read_param\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Invalid ptr %p, end %p.\n\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                pointer: (*ptr) as *const ::core::ffi::c_void,
                            },
                            crate::c2rust_stable_varargs::Slot {
                                pointer: (end) as *const ::core::ffi::c_void,
                            },
                        ]
                            .as_ptr(),
                    );
                    return r#false != 0;
                }
                memcpy(
                    &raw mut (*param).u.immconst_u32 as *mut uint32_t
                        as *mut ::core::ffi::c_void,
                    *ptr as *const ::core::ffi::c_void,
                    (u32_count as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>()),
                );
                *ptr = (*ptr).offset(u32_count as isize);
            }
            vsir_dimension::VSIR_DIMENSION_VEC4 => {
                if end.offset_from(*ptr) < VKD3D_VEC4_SIZE as isize {
                    let vkd3d_dbg_class_12: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
                    let mut vkd3d_dbg_channel_12: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                    vkd3d_debug_channel_printf(
                        vkd3d_dbg_channel_12,
                        VKD3D_DEBUG_ENV_NAME.as_ptr(),
                        vkd3d_dbg_class_12,
                        b"shader_sm4_read_param\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Invalid ptr %p, end %p.\n\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                pointer: (*ptr) as *const ::core::ffi::c_void,
                            },
                            crate::c2rust_stable_varargs::Slot {
                                pointer: (end) as *const ::core::ffi::c_void,
                            },
                        ]
                            .as_ptr(),
                    );
                    return r#false != 0;
                }
                memcpy(
                    &raw mut (*param).u.immconst_u32 as *mut uint32_t
                        as *mut ::core::ffi::c_void,
                    *ptr as *const ::core::ffi::c_void,
                    (VKD3D_VEC4_SIZE as size_t)
                        .wrapping_mul(::core::mem::size_of::<uint32_t>()),
                );
                *ptr = (*ptr).offset(4 as ::core::ffi::c_int as isize);
            }
            _ => {
                let vkd3d_dbg_class_13: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                let mut vkd3d_dbg_channel_13: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_13,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_13,
                    b"shader_sm4_read_param\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Unhandled dimension %#x.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*param).dimension.0) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
            }
        }
    } else if register_type.0 == vkd3d_sm4_register_type::VKD3D_SM4_RT_IMMCONSTBUFFER.0 {
        if (*param).idx_count != 1 as ::core::ffi::c_uint {
            vkd3d_shader_parser_error_(
                &raw mut (*r#priv).p,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_INVALID_REGISTER_INDEX_COUNT,
                b"shader_sm4_read_param\0".as_ptr() as *const ::core::ffi::c_char,
                b"Invalid index count %u for immediate const buffer register; expected count 1.\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*param).idx_count) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
    } else if !shader_is_sm_5_1(r#priv)
        && vsir_operand_is_descriptor(param) as ::core::ffi::c_int != 0
    {
        (*param).idx[2usize] = (*param).idx[1usize];
        (*param).idx[1usize] = (*param).idx[0usize];
        if !(*param).idx[1usize].rel_addr.is_null()
            && {
                (*param).idx[1usize].rel_addr = vsir_program_clone_src_operands(
                    (*r#priv).program,
                    (*param).idx[1usize].rel_addr,
                    1 as size_t,
                ) as *mut vsir_src_operand;
                (*param).idx[1usize].rel_addr.is_null()
            }
        {
            return r#false != 0;
        }
        (*param).idx_count = (*param).idx_count.wrapping_add(1);
    }
    return r#true != 0;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn shader_sm4_is_scalar_register(
    mut operand: *const vsir_operand,
) -> bool {
    match (*operand).r#type {
        vsir_register_type::VSIR_REGISTER_DEPTHOUT
        | vsir_register_type::VSIR_REGISTER_DEPTHOUTGE
        | vsir_register_type::VSIR_REGISTER_DEPTHOUTLE
        | vsir_register_type::VSIR_REGISTER_OUTPOINTID
        | vsir_register_type::VSIR_REGISTER_PRIMID
        | vsir_register_type::VSIR_REGISTER_SAMPLEMASK
        | vsir_register_type::VSIR_REGISTER_OUTSTENCILREF => return r#true != 0,
        _ => return r#false != 0,
    };
}
unsafe extern "C" fn swizzle_from_sm4(mut s: uint32_t) -> uint32_t {
    return vkd3d_shader_create_swizzle(
        vkd3d_shader_swizzle_component((s & 0x3 as uint32_t) as ::core::ffi::c_uint),
        vkd3d_shader_swizzle_component(
            (s >> 2 as ::core::ffi::c_int & 0x3 as uint32_t) as ::core::ffi::c_uint,
        ),
        vkd3d_shader_swizzle_component(
            (s >> 4 as ::core::ffi::c_int & 0x3 as uint32_t) as ::core::ffi::c_uint,
        ),
        vkd3d_shader_swizzle_component(
            (s >> 6 as ::core::ffi::c_int & 0x3 as uint32_t) as ::core::ffi::c_uint,
        ),
    );
}
unsafe extern "C" fn swizzle_to_sm4(mut s: uint32_t) -> uint32_t {
    let mut ret: uint32_t = 0 as uint32_t;
    ret = (ret as ::core::ffi::c_uint
        | vsir_swizzle_get_component(s, 0 as ::core::ffi::c_uint)
            & 0x3 as ::core::ffi::c_uint) as uint32_t;
    ret = (ret as ::core::ffi::c_uint
        | (vsir_swizzle_get_component(s, 1 as ::core::ffi::c_uint)
            & 0x3 as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int) as uint32_t;
    ret = (ret as ::core::ffi::c_uint
        | (vsir_swizzle_get_component(s, 2 as ::core::ffi::c_uint)
            & 0x3 as ::core::ffi::c_uint) << 4 as ::core::ffi::c_int) as uint32_t;
    ret = (ret as ::core::ffi::c_uint
        | (vsir_swizzle_get_component(s, 3 as ::core::ffi::c_uint)
            & 0x3 as ::core::ffi::c_uint) << 6 as ::core::ffi::c_int) as uint32_t;
    return ret;
}
unsafe extern "C" fn register_is_input_output(mut operand: *const vsir_operand) -> bool {
    match (*operand).r#type {
        vsir_register_type::VSIR_REGISTER_INPUT
        | vsir_register_type::VSIR_REGISTER_OUTPUT
        | vsir_register_type::VSIR_REGISTER_COLOROUT
        | vsir_register_type::VSIR_REGISTER_INCONTROLPOINT
        | vsir_register_type::VSIR_REGISTER_OUTCONTROLPOINT
        | vsir_register_type::VSIR_REGISTER_PATCHCONST => return r#true != 0,
        _ => return r#false != 0,
    };
}
unsafe extern "C" fn register_is_control_point_input(
    mut reg: *const vsir_operand,
    mut r#priv: *const vkd3d_shader_sm4_parser,
) -> bool {
    return (*reg).r#type.0 == vsir_register_type::VSIR_REGISTER_INCONTROLPOINT.0
        || (*reg).r#type.0 == vsir_register_type::VSIR_REGISTER_OUTCONTROLPOINT.0
        || (*reg).r#type.0 == vsir_register_type::VSIR_REGISTER_INPUT.0
            && (vsir_opcode_is_control_point_phase((*r#priv).phase) as ::core::ffi::c_int
                != 0
                || (*(*r#priv).program).shader_version.r#type.0
                    == vkd3d_shader_type::VKD3D_SHADER_TYPE_GEOMETRY.0);
}
unsafe extern "C" fn mask_from_swizzle(mut swizzle: uint32_t) -> uint32_t {
    return (1 as uint32_t)
        << vsir_swizzle_get_component(swizzle, 0 as ::core::ffi::c_uint)
        | (1 as uint32_t)
            << vsir_swizzle_get_component(swizzle, 1 as ::core::ffi::c_uint)
        | (1 as uint32_t)
            << vsir_swizzle_get_component(swizzle, 2 as ::core::ffi::c_uint)
        | (1 as uint32_t)
            << vsir_swizzle_get_component(swizzle, 3 as ::core::ffi::c_uint);
}
unsafe extern "C" fn shader_sm4_validate_input_output_register(
    mut r#priv: *mut vkd3d_shader_sm4_parser,
    mut reg: *const vsir_operand,
    mut mask: ::core::ffi::c_uint,
) -> bool {
    let mut idx_count: ::core::ffi::c_uint = (1 as ::core::ffi::c_int
        + register_is_control_point_input(reg, r#priv) as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
    let mut masks: *const ::core::ffi::c_uint = ::core::ptr::null::<
        ::core::ffi::c_uint,
    >();
    let mut register_idx: ::core::ffi::c_uint = 0;
    if (*reg).idx_count != idx_count {
        vkd3d_shader_parser_error_(
            &raw mut (*r#priv).p,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_INVALID_REGISTER_INDEX_COUNT,
            b"shader_sm4_validate_input_output_register\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Invalid index count %u for register type %#x; expected count %u.\0"
                .as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*reg).idx_count) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*reg).r#type.0) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (idx_count) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return r#false != 0;
    }
    match (*reg).r#type {
        vsir_register_type::VSIR_REGISTER_INPUT
        | vsir_register_type::VSIR_REGISTER_INCONTROLPOINT => {
            masks = &raw mut (*r#priv).input_register_masks as *mut ::core::ffi::c_uint;
        }
        vsir_register_type::VSIR_REGISTER_OUTPUT => {
            masks = if vsir_opcode_is_fork_or_join_phase((*r#priv).phase)
                as ::core::ffi::c_int != 0
            {
                &raw mut (*r#priv).patch_constant_register_masks
                    as *mut ::core::ffi::c_uint
            } else {
                &raw mut (*r#priv).output_register_masks as *mut ::core::ffi::c_uint
            };
        }
        vsir_register_type::VSIR_REGISTER_COLOROUT
        | vsir_register_type::VSIR_REGISTER_OUTCONTROLPOINT => {
            masks = &raw mut (*r#priv).output_register_masks as *mut ::core::ffi::c_uint;
        }
        vsir_register_type::VSIR_REGISTER_PATCHCONST => {
            masks = &raw mut (*r#priv).patch_constant_register_masks
                as *mut ::core::ffi::c_uint;
        }
        _ => {
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"shader_sm4_validate_input_output_register\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"%s:%u: Unreachable code reached.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (b"/source/libs/vkd3d-shader/tpf.c\0".as_ptr()
                            as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (2338 as ::core::ffi::c_int) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            unreachable!();
        }
    }
    register_idx = (*reg)
        .idx[(*reg).idx_count.wrapping_sub(1 as ::core::ffi::c_uint) as usize]
        .offset;
    if register_idx >= MAX_REG_OUTPUT as ::core::ffi::c_uint
        || *masks.offset(register_idx as isize) & mask != mask
    {
        vkd3d_shader_parser_error_(
            &raw mut (*r#priv).p,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_INVALID_IO_REGISTER,
            b"shader_sm4_validate_input_output_register\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Could not find signature element matching register type %#x, index %u and mask %#x.\0"
                .as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*reg).r#type.0) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (register_idx) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (mask) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return r#false != 0;
    }
    return r#true != 0;
}
unsafe extern "C" fn tpf_read_src_operand(
    mut tpf: *mut vkd3d_shader_sm4_parser,
    mut ptr: *mut *const uint32_t,
    mut end: *const uint32_t,
    mut data_type: vsir_data_type,
    mut src: *mut vsir_src_operand,
) -> bool {
    let mut dimension: ::core::ffi::c_uint = 0;
    let mut mask: ::core::ffi::c_uint = 0;
    let mut token: uint32_t = 0;
    if *ptr >= end {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"tpf_read_src_operand\0".as_ptr() as *const ::core::ffi::c_char,
            b"Invalid ptr %p >= end %p.\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (*ptr) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (end) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        return r#false != 0;
    }
    token = **ptr;
    if !shader_sm4_read_param(
        tpf,
        ptr,
        end,
        data_type,
        &raw mut (*src).reg,
        &raw mut (*src).modifiers,
    ) {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"tpf_read_src_operand\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed to read parameter.\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        return r#false != 0;
    }
    dimension = ((token & VKD3D_SM4_DIMENSION_MASK as uint32_t)
        >> VKD3D_SM4_DIMENSION_SHIFT) as ::core::ffi::c_uint;
    match dimension {
        0 | 1 => {
            (*src).swizzle = ((vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0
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
                as uint32_t;
        }
        2 => {
            let mut swizzle_type: vkd3d_sm4_swizzle_type = vkd3d_sm4_swizzle_type(
                ((token & VKD3D_SM4_SWIZZLE_TYPE_MASK as uint32_t)
                    >> VKD3D_SM4_SWIZZLE_TYPE_SHIFT) as ::core::ffi::c_uint,
            );
            match swizzle_type {
                vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_NONE => {
                    (*src).swizzle = ((vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X
                        .0 as ::core::ffi::c_int)
                        << (8 as ::core::ffi::c_uint)
                            .wrapping_mul(0 as ::core::ffi::c_uint)
                        | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Y.0
                            as ::core::ffi::c_int)
                            << (8 as ::core::ffi::c_uint)
                                .wrapping_mul(1 as ::core::ffi::c_uint)
                        | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Z.0
                            as ::core::ffi::c_int)
                            << (8 as ::core::ffi::c_uint)
                                .wrapping_mul(2 as ::core::ffi::c_uint)
                        | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_W.0
                            as ::core::ffi::c_int)
                            << (8 as ::core::ffi::c_uint)
                                .wrapping_mul(3 as ::core::ffi::c_uint)) as uint32_t;
                    mask = ((token & VKD3D_SM4_WRITEMASK_MASK as uint32_t)
                        >> VKD3D_SM4_WRITEMASK_SHIFT) as ::core::ffi::c_uint;
                    if !vsir_operand_is_constant(&raw mut (*src).reg) {
                        vkd3d_shader_parser_warning_(
                            &raw mut (*tpf).p,
                            vkd3d_shader_error::VKD3D_SHADER_WARNING_TPF_UNHANDLED_REGISTER_MASK,
                            b"tpf_read_src_operand\0".as_ptr()
                                as *const ::core::ffi::c_char,
                            b"Unhandled mask %#x for a non-constant source register.\0"
                                .as_ptr() as *const ::core::ffi::c_char,
                            [
                                crate::c2rust_stable_varargs::Slot {
                                    integer: (mask) as u32 as u64,
                                },
                            ]
                                .as_ptr(),
                        );
                    } else if mask != 0 {
                        vkd3d_shader_parser_warning_(
                            &raw mut (*tpf).p,
                            vkd3d_shader_error::VKD3D_SHADER_WARNING_TPF_UNHANDLED_REGISTER_MASK,
                            b"tpf_read_src_operand\0".as_ptr()
                                as *const ::core::ffi::c_char,
                            b"Unhandled source register mask %#x.\0".as_ptr()
                                as *const ::core::ffi::c_char,
                            [
                                crate::c2rust_stable_varargs::Slot {
                                    integer: (mask) as u32 as u64,
                                },
                            ]
                                .as_ptr(),
                        );
                    }
                }
                vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_SCALAR => {
                    (*src).swizzle = (token & VKD3D_SM4_SWIZZLE_MASK as uint32_t)
                        >> VKD3D_SM4_SWIZZLE_SHIFT;
                    (*src).swizzle = ((*src).swizzle & 0x3 as uint32_t)
                        .wrapping_mul(0x1010101 as uint32_t);
                }
                vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_VEC4 => {
                    (*src).swizzle = swizzle_from_sm4(
                        (token & VKD3D_SM4_SWIZZLE_MASK as uint32_t)
                            >> VKD3D_SM4_SWIZZLE_SHIFT,
                    );
                }
                _ => {
                    vkd3d_shader_parser_error_(
                        &raw mut (*tpf).p,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_INVALID_REGISTER_SWIZZLE,
                        b"tpf_read_src_operand\0".as_ptr() as *const ::core::ffi::c_char,
                        b"Source register swizzle type %#x is invalid.\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                integer: (swizzle_type.0) as u32 as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                }
            }
        }
        _ => {
            vkd3d_shader_parser_error_(
                &raw mut (*tpf).p,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_INVALID_REGISTER_DIMENSION,
                b"tpf_read_src_operand\0".as_ptr() as *const ::core::ffi::c_char,
                b"Source register dimension %#x is invalid.\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (dimension) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
    }
    if data_type_is_64_bit(data_type) {
        (*src).swizzle = vsir_swizzle_64_from_32((*src).swizzle);
    }
    if register_is_input_output(&raw mut (*src).reg) as ::core::ffi::c_int != 0
        && !shader_sm4_validate_input_output_register(
            tpf,
            &raw mut (*src).reg,
            mask_from_swizzle((*src).swizzle) as ::core::ffi::c_uint,
        )
    {
        return r#false != 0;
    }
    return r#true != 0;
}
unsafe extern "C" fn tpf_read_dst_operand(
    mut tpf: *mut vkd3d_shader_sm4_parser,
    mut ptr: *mut *const uint32_t,
    mut end: *const uint32_t,
    mut data_type: vsir_data_type,
    mut dst: *mut vsir_dst_operand,
) -> bool {
    let mut swizzle_type: vkd3d_sm4_swizzle_type = vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_NONE;
    let mut modifier: vkd3d_shader_src_modifier = vkd3d_shader_src_modifier::VKD3DSPSM_NONE;
    let mut dimension: ::core::ffi::c_uint = 0;
    let mut swizzle: ::core::ffi::c_uint = 0;
    let mut token: uint32_t = 0;
    if *ptr >= end {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"tpf_read_dst_operand\0".as_ptr() as *const ::core::ffi::c_char,
            b"Invalid ptr %p >= end %p.\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (*ptr) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (end) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        return r#false != 0;
    }
    token = **ptr;
    if !shader_sm4_read_param(
        tpf,
        ptr,
        end,
        data_type,
        &raw mut (*dst).reg,
        &raw mut modifier,
    ) {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"tpf_read_dst_operand\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed to read parameter.\n\0".as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        return r#false != 0;
    }
    if modifier.0 != vkd3d_shader_src_modifier::VKD3DSPSM_NONE.0 {
        let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_1,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_1,
            b"tpf_read_dst_operand\0".as_ptr() as *const ::core::ffi::c_char,
            b"Invalid source modifier %#x on destination register.\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (modifier.0) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return r#false != 0;
    }
    dimension = ((token & VKD3D_SM4_DIMENSION_MASK as uint32_t)
        >> VKD3D_SM4_DIMENSION_SHIFT) as ::core::ffi::c_uint;
    match dimension {
        0 => {
            (*dst).write_mask = 0 as uint32_t;
        }
        1 => {
            (*dst).write_mask = VKD3DSP_WRITEMASK_0 as uint32_t;
        }
        2 => {
            swizzle_type = vkd3d_sm4_swizzle_type(
                ((token & VKD3D_SM4_SWIZZLE_TYPE_MASK as uint32_t)
                    >> VKD3D_SM4_SWIZZLE_TYPE_SHIFT) as ::core::ffi::c_uint,
            );
            match swizzle_type {
                vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_NONE => {
                    (*dst).write_mask = (token & VKD3D_SM4_WRITEMASK_MASK as uint32_t)
                        >> VKD3D_SM4_WRITEMASK_SHIFT;
                }
                vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_VEC4 => {
                    swizzle = swizzle_from_sm4(
                        (token & VKD3D_SM4_SWIZZLE_MASK as uint32_t)
                            >> VKD3D_SM4_SWIZZLE_SHIFT,
                    ) as ::core::ffi::c_uint;
                    if swizzle
                        != ((vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0
                            as ::core::ffi::c_int)
                            << (8 as ::core::ffi::c_uint)
                                .wrapping_mul(0 as ::core::ffi::c_uint)
                            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Y.0
                                as ::core::ffi::c_int)
                                << (8 as ::core::ffi::c_uint)
                                    .wrapping_mul(1 as ::core::ffi::c_uint)
                            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_Z.0
                                as ::core::ffi::c_int)
                                << (8 as ::core::ffi::c_uint)
                                    .wrapping_mul(2 as ::core::ffi::c_uint)
                            | (vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_W.0
                                as ::core::ffi::c_int)
                                << (8 as ::core::ffi::c_uint)
                                    .wrapping_mul(3 as ::core::ffi::c_uint))
                            as ::core::ffi::c_uint
                    {
                        vkd3d_shader_parser_warning_(
                            &raw mut (*tpf).p,
                            vkd3d_shader_error::VKD3D_SHADER_WARNING_TPF_UNHANDLED_REGISTER_SWIZZLE,
                            b"tpf_read_dst_operand\0".as_ptr()
                                as *const ::core::ffi::c_char,
                            b"Unhandled destination register swizzle %#x.\0".as_ptr()
                                as *const ::core::ffi::c_char,
                            [
                                crate::c2rust_stable_varargs::Slot {
                                    integer: (swizzle) as u32 as u64,
                                },
                            ]
                                .as_ptr(),
                        );
                    }
                    (*dst).write_mask = VKD3DSP_WRITEMASK_ALL as uint32_t;
                }
                _ => {
                    vkd3d_shader_parser_error_(
                        &raw mut (*tpf).p,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_INVALID_REGISTER_SWIZZLE,
                        b"tpf_read_dst_operand\0".as_ptr() as *const ::core::ffi::c_char,
                        b"Destination register swizzle type %#x is invalid.\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                integer: (swizzle_type.0) as u32 as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                }
            }
        }
        _ => {
            vkd3d_shader_parser_error_(
                &raw mut (*tpf).p,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_INVALID_REGISTER_DIMENSION,
                b"tpf_read_dst_operand\0".as_ptr() as *const ::core::ffi::c_char,
                b"Destination register dimension %#x is invalid.\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (dimension) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
    }
    if data_type.0 == vsir_data_type::VSIR_DATA_F64.0 {
        (*dst).write_mask = vsir_write_mask_64_from_32((*dst).write_mask);
    }
    if (*dst).write_mask == 0
        && shader_sm4_is_scalar_register(&raw mut (*dst).reg) as ::core::ffi::c_int != 0
    {
        (*dst).write_mask = VKD3DSP_WRITEMASK_0 as uint32_t;
    }
    (*dst).modifiers = 0 as uint32_t;
    (*dst).shift = 0 as ::core::ffi::c_uint;
    if register_is_input_output(&raw mut (*dst).reg) as ::core::ffi::c_int != 0
        && !shader_sm4_validate_input_output_register(
            tpf,
            &raw mut (*dst).reg,
            (*dst).write_mask as ::core::ffi::c_uint,
        )
    {
        return r#false != 0;
    }
    return r#true != 0;
}
unsafe extern "C" fn shader_sm4_read_instruction_modifier(
    mut modifier: uint32_t,
    mut ins: *mut vkd3d_shader_instruction,
) {
    let mut modifier_type: vkd3d_sm4_instruction_modifier = vkd3d_sm4_instruction_modifier(
        (modifier & VKD3D_SM4_MODIFIER_MASK as uint32_t) as ::core::ffi::c_uint,
    );
    match modifier_type {
        vkd3d_sm4_instruction_modifier::VKD3D_SM4_MODIFIER_AOFFIMMI => {
            static mut recognized_bits: uint32_t = VKD3D_SM4_INSTRUCTION_MODIFIER
                as uint32_t | VKD3D_SM4_MODIFIER_MASK as uint32_t
                | VKD3D_SM4_AOFFIMMI_U_MASK as uint32_t
                | VKD3D_SM4_AOFFIMMI_V_MASK as uint32_t
                | VKD3D_SM4_AOFFIMMI_W_MASK as uint32_t;
            let mut aoffimmi: C2Rust_Unnamed_4 = C2Rust_Unnamed_4 {
                u_v_w: [0; 2],
                c2rust_padding: [0; 2],
            };
            if modifier & !recognized_bits != 0 {
                let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class,
                    b"shader_sm4_read_instruction_modifier\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Unhandled instruction modifier %#x.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: (modifier) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
            }
            aoffimmi
                .set_u(
                    ((modifier & VKD3D_SM4_AOFFIMMI_U_MASK as uint32_t)
                        >> VKD3D_SM4_AOFFIMMI_U_SHIFT) as ::core::ffi::c_int
                        as ::core::ffi::c_int,
                );
            aoffimmi
                .set_v(
                    ((modifier & VKD3D_SM4_AOFFIMMI_V_MASK as uint32_t)
                        >> VKD3D_SM4_AOFFIMMI_V_SHIFT) as ::core::ffi::c_int
                        as ::core::ffi::c_int,
                );
            aoffimmi
                .set_w(
                    ((modifier & VKD3D_SM4_AOFFIMMI_W_MASK as uint32_t)
                        >> VKD3D_SM4_AOFFIMMI_W_SHIFT) as ::core::ffi::c_int
                        as ::core::ffi::c_int,
                );
            (*ins).texel_offset.u = aoffimmi.u() as ::core::ffi::c_schar;
            (*ins).texel_offset.v = aoffimmi.v() as ::core::ffi::c_schar;
            (*ins).texel_offset.w = aoffimmi.w() as ::core::ffi::c_schar;
        }
        vkd3d_sm4_instruction_modifier::VKD3D_SM5_MODIFIER_DATA_TYPE => {
            let mut components: uint32_t = (modifier
                & VKD3D_SM5_MODIFIER_DATA_TYPE_MASK as uint32_t)
                >> VKD3D_SM5_MODIFIER_DATA_TYPE_SHIFT;
            let mut i: ::core::ffi::c_uint = 0;
            i = 0 as ::core::ffi::c_uint;
            while i < VKD3D_VEC4_SIZE as ::core::ffi::c_uint {
                let mut data_type: vkd3d_sm4_data_type = vkd3d_sm4_data_type(
                    (components >> (4 as ::core::ffi::c_uint).wrapping_mul(i)
                        & 0xf as uint32_t) as ::core::ffi::c_uint,
                );
                if data_type.0 == 0
                    || data_type.0 as usize
                        >= ::core::mem::size_of::<[vsir_data_type; 10]>()
                            .wrapping_div(::core::mem::size_of::<vsir_data_type>())
                {
                    let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                    let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                    vkd3d_debug_channel_printf(
                        vkd3d_dbg_channel_0,
                        VKD3D_DEBUG_ENV_NAME.as_ptr(),
                        vkd3d_dbg_class_0,
                        b"shader_sm4_read_instruction_modifier\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Unhandled data type %#x.\n\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                integer: (data_type.0) as u32 as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                    (*ins).resource_data_type[i as usize] = vsir_data_type::VSIR_DATA_F32;
                } else {
                    (*ins).resource_data_type[i as usize] = data_type_table[data_type.0
                        as usize];
                }
                i = i.wrapping_add(1);
            }
        }
        vkd3d_sm4_instruction_modifier::VKD3D_SM5_MODIFIER_RESOURCE_TYPE => {
            let mut resource_type: vkd3d_sm4_resource_type = vkd3d_sm4_resource_type(
                ((modifier & VKD3D_SM5_MODIFIER_RESOURCE_TYPE_MASK as uint32_t)
                    >> VKD3D_SM5_MODIFIER_RESOURCE_TYPE_SHIFT) as ::core::ffi::c_uint,
            );
            if resource_type.0
                == vkd3d_sm4_resource_type::VKD3D_SM4_RESOURCE_RAW_BUFFER.0
            {
                (*ins).raw = r#true != 0;
            } else if resource_type.0
                == vkd3d_sm4_resource_type::VKD3D_SM4_RESOURCE_STRUCTURED_BUFFER.0
            {
                (*ins).structured = r#true != 0;
            }
            if (resource_type.0 as usize)
                < ::core::mem::size_of::<[vkd3d_shader_resource_type; 13]>()
                    .wrapping_div(::core::mem::size_of::<vkd3d_shader_resource_type>())
            {
                (*ins).resource_type = resource_type_table[resource_type.0 as usize];
            } else {
                let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_1,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_1,
                    b"shader_sm4_read_instruction_modifier\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Unhandled resource type %#x.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: (resource_type.0) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
                (*ins).resource_type = vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_NONE;
            }
            (*ins).resource_stride = ((modifier
                & VKD3D_SM5_MODIFIER_RESOURCE_STRIDE_MASK as uint32_t)
                >> VKD3D_SM5_MODIFIER_RESOURCE_STRIDE_SHIFT) as ::core::ffi::c_uint;
        }
        _ => {
            let vkd3d_dbg_class_2: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
            let mut vkd3d_dbg_channel_2: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel_2,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class_2,
                b"shader_sm4_read_instruction_modifier\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Unhandled instruction modifier %#x.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (modifier) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
    };
}
unsafe extern "C" fn shader_sm4_read_instruction(
    mut sm4: *mut vkd3d_shader_sm4_parser,
    mut ins: *mut vkd3d_shader_instruction,
) {
    let mut opcode_info: *const vkd3d_sm4_opcode_info = ::core::ptr::null::<
        vkd3d_sm4_opcode_info,
    >();
    let mut opcode_token: uint32_t = 0;
    let mut opcode: uint32_t = 0;
    let mut previous_token: uint32_t = 0;
    let mut program: *mut vsir_program = (*sm4).program;
    let mut ptr: *mut *const uint32_t = &raw mut (*sm4).ptr;
    let mut src: *mut vsir_src_operand = ::core::ptr::null_mut::<vsir_src_operand>();
    let mut dst: *mut vsir_dst_operand = ::core::ptr::null_mut::<vsir_dst_operand>();
    let mut i: ::core::ffi::c_uint = 0;
    let mut len: ::core::ffi::c_uint = 0;
    let mut p: *const uint32_t = ::core::ptr::null::<uint32_t>();
    let mut precise: uint32_t = 0;
    let mut remaining: size_t = 0;
    '_fail: {
        if *ptr >= (*sm4).end {
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"shader_sm4_read_instruction\0".as_ptr() as *const ::core::ffi::c_char,
                b"End of byte-code, failed to read opcode.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        } else {
            remaining = (*sm4).end.offset_from(*ptr) as size_t;
            (*sm4).p.location.line = (*sm4).p.location.line.wrapping_add(1);
            let c2rust_fresh5 = *ptr;
            *ptr = (*ptr).offset(1);
            opcode_token = *c2rust_fresh5;
            opcode = opcode_token & VKD3D_SM4_OPCODE_MASK as uint32_t;
            len = ((opcode_token & VKD3D_SM4_INSTRUCTION_LENGTH_MASK as uint32_t)
                >> VKD3D_SM4_INSTRUCTION_LENGTH_SHIFT) as ::core::ffi::c_uint;
            if len == 0 {
                if remaining < 2 as size_t {
                    let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
                    let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                    vkd3d_debug_channel_printf(
                        vkd3d_dbg_channel_0,
                        VKD3D_DEBUG_ENV_NAME.as_ptr(),
                        vkd3d_dbg_class_0,
                        b"shader_sm4_read_instruction\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"End of byte-code, failed to read length token.\n\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                    break '_fail;
                } else {
                    len = **ptr as ::core::ffi::c_uint;
                }
            }
            if len == 0 || remaining < len as size_t {
                let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
                let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_1,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_1,
                    b"shader_sm4_read_instruction\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Read invalid length %u (remaining %zu).\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: (len) as u32 as u64,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            integer: (remaining) as u64,
                        },
                    ]
                        .as_ptr(),
                );
            } else {
                len = len.wrapping_sub(1);
                opcode_info = get_info_from_sm4_opcode(
                    &raw mut (*sm4).lookup,
                    vkd3d_sm4_opcode(opcode as ::core::ffi::c_uint),
                );
                if opcode_info.is_null() {
                    let vkd3d_dbg_class_2: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                    let mut vkd3d_dbg_channel_2: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                    vkd3d_debug_channel_printf(
                        vkd3d_dbg_channel_2,
                        VKD3D_DEBUG_ENV_NAME.as_ptr(),
                        vkd3d_dbg_class_2,
                        b"shader_sm4_read_instruction\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Unrecognized opcode %#x, opcode_token 0x%08x.\n\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                integer: (opcode) as u32 as u64,
                            },
                            crate::c2rust_stable_varargs::Slot {
                                integer: (opcode_token) as u32 as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                    (*ins).opcode = vkd3d_shader_opcode::VSIR_OP_INVALID;
                    *ptr = (*ptr).offset(len as isize);
                    return;
                }
                vsir_instruction_init(
                    ins,
                    &raw mut (*sm4).p.location,
                    (*crate::required(opcode_info)).handler_idx,
                );
                if (*ins).opcode.0
                    == vkd3d_shader_opcode::VSIR_OP_HS_CONTROL_POINT_PHASE.0
                    || (*ins).opcode.0 == vkd3d_shader_opcode::VSIR_OP_HS_FORK_PHASE.0
                    || (*ins).opcode.0 == vkd3d_shader_opcode::VSIR_OP_HS_JOIN_PHASE.0
                {
                    (*sm4).phase = (*ins).opcode;
                }
                (*sm4).has_control_point_phase = (*sm4).has_control_point_phase
                    as ::core::ffi::c_int
                    | vsir_opcode_is_control_point_phase((*ins).opcode)
                        as ::core::ffi::c_int != 0;
                (*ins).flags = 0 as uint32_t;
                (*ins).coissue = r#false != 0;
                (*ins).raw = r#false != 0;
                (*ins).structured = r#false != 0;
                (*ins).predicate = ::core::ptr::null::<vsir_src_operand>();
                (*ins).dst_count = opcode_info_get_dst_count(opcode_info) as size_t;
                (*ins).src_count = opcode_info_get_src_count(opcode_info) as size_t;
                src = vsir_program_get_src_operands(
                    program,
                    (*ins).src_count as ::core::ffi::c_uint,
                );
                (*ins).src = src;
                if src.is_null() && (*ins).src_count != 0 {
                    vkd3d_shader_parser_error_(
                        &raw mut (*sm4).p,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_OUT_OF_MEMORY,
                        b"shader_sm4_read_instruction\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Out of memory.\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                    (*ins).opcode = vkd3d_shader_opcode::VSIR_OP_INVALID;
                    return;
                }
                (*ins).resource_type = vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_NONE;
                (*ins).resource_stride = 0 as ::core::ffi::c_uint;
                (*ins).resource_data_type[0usize] = vsir_data_type::VSIR_DATA_F32;
                (*ins).resource_data_type[1usize] = vsir_data_type::VSIR_DATA_F32;
                (*ins).resource_data_type[2usize] = vsir_data_type::VSIR_DATA_F32;
                (*ins).resource_data_type[3usize] = vsir_data_type::VSIR_DATA_F32;
                memset(
                    &raw mut (*ins).texel_offset as *mut ::core::ffi::c_void,
                    0 as ::core::ffi::c_int,
                    ::core::mem::size_of::<vkd3d_shader_texel_offset>(),
                );
                p = *ptr;
                *ptr = (*ptr).offset(len as isize);
                if { (*crate::required(opcode_info)).read_opcode_func }.is_some() {
                    (*ins).dst = ::core::ptr::null_mut::<vsir_dst_operand>();
                    (*ins).dst_count = 0 as size_t;
                    (*crate::required(opcode_info))
                        .read_opcode_func
                        .expect(
                            "non-null function pointer",
                        )(ins, opcode, opcode_token, p, len, sm4);
                } else {
                    let mut instruction_dst_modifier: vkd3d_shader_dst_modifier = vkd3d_shader_dst_modifier::VKD3DSPDM_NONE;
                    previous_token = opcode_token;
                    while previous_token & VKD3D_SM4_INSTRUCTION_MODIFIER as uint32_t
                        != 0 && p != *ptr
                    {
                        let c2rust_fresh6 = p;
                        p = p.offset(1);
                        previous_token = *c2rust_fresh6;
                        shader_sm4_read_instruction_modifier(previous_token, ins);
                    }
                    (*ins).flags = (opcode_token
                        & VKD3D_SM4_INSTRUCTION_FLAGS_MASK as uint32_t)
                        >> VKD3D_SM4_INSTRUCTION_FLAGS_SHIFT;
                    if (*ins).flags & VKD3D_SM4_INSTRUCTION_FLAG_SATURATE as uint32_t
                        != 0
                    {
                        (*ins).flags &= !VKD3D_SM4_INSTRUCTION_FLAG_SATURATE as uint32_t;
                        instruction_dst_modifier = vkd3d_shader_dst_modifier::VKD3DSPDM_SATURATE;
                    }
                    precise = (opcode_token & VKD3D_SM5_PRECISE_MASK as uint32_t)
                        >> VKD3D_SM5_PRECISE_SHIFT;
                    (*ins).flags |= precise << VKD3DSI_PRECISE_SHIFT;
                    dst = vsir_program_get_dst_operands(
                        program,
                        (*ins).dst_count as ::core::ffi::c_uint,
                    );
                    (*ins).dst = dst;
                    if dst.is_null() && (*ins).dst_count != 0 {
                        vkd3d_shader_parser_error_(
                            &raw mut (*sm4).p,
                            vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_OUT_OF_MEMORY,
                            b"shader_sm4_read_instruction\0".as_ptr()
                                as *const ::core::ffi::c_char,
                            b"Out of memory.\0".as_ptr() as *const ::core::ffi::c_char,
                            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                        );
                        (*ins).opcode = vkd3d_shader_opcode::VSIR_OP_INVALID;
                        return;
                    }
                    i = 0 as ::core::ffi::c_uint;
                    while (i as size_t) < (*ins).dst_count {
                        if !tpf_read_dst_operand(
                            sm4,
                            &raw mut p,
                            *ptr,
                            map_data_type((*crate::required(opcode_info)).dst_info[i as usize]),
                            dst.offset(i as isize),
                        ) {
                            (*ins).opcode = vkd3d_shader_opcode::VSIR_OP_INVALID;
                            return;
                        }
                        (*dst.offset(i as isize)).modifiers = ((*dst.offset(i as isize))
                            .modifiers as ::core::ffi::c_uint
                            | instruction_dst_modifier.0) as uint32_t;
                        i = i.wrapping_add(1);
                    }
                    i = 0 as ::core::ffi::c_uint;
                    while (i as size_t) < (*ins).src_count {
                        if !tpf_read_src_operand(
                            sm4,
                            &raw mut p,
                            *ptr,
                            map_data_type((*crate::required(opcode_info)).src_info[i as usize]),
                            src.offset(i as isize),
                        ) {
                            (*ins).opcode = vkd3d_shader_opcode::VSIR_OP_INVALID;
                            return;
                        }
                        i = i.wrapping_add(1);
                    }
                }
                if (*ins).opcode.0 == vkd3d_shader_opcode::VSIR_OP_SAMPLE_INFO.0
                    && (*ins).flags & VKD3DSI_SAMPLE_INFO_UINT as uint32_t != 0
                    || (*ins).opcode.0 == vkd3d_shader_opcode::VSIR_OP_RESINFO.0
                        && (*ins).flags & VKD3DSI_RESINFO_UINT as uint32_t != 0
                {
                    (*(*ins).dst.offset(0isize)).reg.data_type = vsir_data_type::VSIR_DATA_U32;
                }
                return;
            }
        }
    }
    *ptr = (*sm4).end;
    (*ins).opcode = vkd3d_shader_opcode::VSIR_OP_INVALID;
}
unsafe extern "C" fn shader_sm4_init(
    mut sm4: *mut vkd3d_shader_sm4_parser,
    mut program: *mut vsir_program,
    mut byte_code: *const uint32_t,
    mut byte_code_size: size_t,
    mut compile_info: *const vkd3d_shader_compile_info,
    mut message_context: *mut vkd3d_shader_message_context,
) -> bool {
    let mut version: vkd3d_shader_version = vkd3d_shader_version {
        r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
        major: 0,
        minor: 0,
    };
    let mut version_token: uint32_t = 0;
    let mut token_count: uint32_t = 0;
    if byte_code_size.wrapping_div(::core::mem::size_of::<uint32_t>()) < 2 as size_t {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"shader_sm4_init\0".as_ptr() as *const ::core::ffi::c_char,
            b"Invalid byte code size %lu.\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (byte_code_size as ::core::ffi::c_long) as u64,
                },
            ]
                .as_ptr(),
        );
        return r#false != 0;
    }
    version_token = *byte_code.offset(0isize);
    let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel_0,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class_0,
        b"shader_sm4_init\0".as_ptr() as *const ::core::ffi::c_char,
        b"Version: 0x%08x.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: (version_token) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    token_count = *byte_code.offset(1isize);
    let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel_1,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class_1,
        b"shader_sm4_init\0".as_ptr() as *const ::core::ffi::c_char,
        b"Token count: %u.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: (token_count) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    if token_count < 2 as uint32_t
        || byte_code_size.wrapping_div(::core::mem::size_of::<uint32_t>())
            < token_count as size_t
    {
        let vkd3d_dbg_class_2: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
        let mut vkd3d_dbg_channel_2: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_2,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_2,
            b"shader_sm4_init\0".as_ptr() as *const ::core::ffi::c_char,
            b"Invalid token count %u.\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (token_count) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return r#false != 0;
    }
    (*sm4).start = byte_code.offset(2isize);
    (*sm4).end = byte_code.offset(token_count as isize);
    match version_token >> 16 as ::core::ffi::c_int {
        VKD3D_SM4_PS => {
            version.r#type = vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL;
        }
        VKD3D_SM4_VS => {
            version.r#type = vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX;
        }
        VKD3D_SM4_GS => {
            version.r#type = vkd3d_shader_type::VKD3D_SHADER_TYPE_GEOMETRY;
        }
        VKD3D_SM5_HS => {
            version.r#type = vkd3d_shader_type::VKD3D_SHADER_TYPE_HULL;
        }
        VKD3D_SM5_DS => {
            version.r#type = vkd3d_shader_type::VKD3D_SHADER_TYPE_DOMAIN;
        }
        VKD3D_SM5_CS => {
            version.r#type = vkd3d_shader_type::VKD3D_SHADER_TYPE_COMPUTE;
        }
        _ => {
            let vkd3d_dbg_class_3: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
            let mut vkd3d_dbg_channel_3: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel_3,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class_3,
                b"shader_sm4_init\0".as_ptr() as *const ::core::ffi::c_char,
                b"Unrecognised shader type %#x.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (version_token >> 16 as ::core::ffi::c_int) as u32
                            as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
    }
    version.major = (version_token >> 4 as ::core::ffi::c_int & 0xf as uint32_t)
        as uint8_t;
    version.minor = (version_token >> 0 as ::core::ffi::c_int & 0xf as uint32_t)
        as uint8_t;
    if !vsir_program_init(
        program,
        compile_info,
        &raw mut version,
        (token_count as ::core::ffi::c_uint)
            .wrapping_div(7 as ::core::ffi::c_uint)
            .wrapping_add(20 as ::core::ffi::c_uint),
        vsir_control_flow_type::VSIR_CF_STRUCTURED,
        vsir_normalisation_level::VSIR_NORMALISED_SM4,
    ) {
        return r#false != 0;
    }
    (*program).f32_denormal_mode = vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_FLUSH_TO_ZERO;
    vkd3d_shader_parser_init(
        &raw mut (*sm4).p,
        message_context,
        (*compile_info).source_name,
    );
    (*sm4).ptr = (*sm4).start;
    (*sm4).program = program;
    init_sm4_lookup_tables(&raw mut (*sm4).lookup);
    return r#true != 0;
}
unsafe extern "C" fn uninvert_used_masks(mut signature: *mut vsir_signature) {
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while i < (*signature).element_count {
        let mut e: *mut vsir_signature_element = (*signature)
            .elements
            .offset(i as isize);
        (*e).used_mask = (*e).mask & !(*e).used_mask;
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn shader_sm4_parser_validate_signature(
    mut sm4: *mut vkd3d_shader_sm4_parser,
    mut signature: *const vsir_signature,
    mut masks: *mut ::core::ffi::c_uint,
    mut name: *const ::core::ffi::c_char,
) -> bool {
    let mut i: ::core::ffi::c_uint = 0;
    let mut register_idx: ::core::ffi::c_uint = 0;
    let mut register_count: ::core::ffi::c_uint = 0;
    let mut mask: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < (*signature).element_count {
        register_idx = (*(*signature).elements.offset(i as isize)).register_index;
        register_count = (*(*signature).elements.offset(i as isize)).register_count;
        if register_idx != !(0 as ::core::ffi::c_uint)
            && (register_idx >= MAX_REG_OUTPUT as ::core::ffi::c_uint
                || (MAX_REG_OUTPUT as ::core::ffi::c_uint).wrapping_sub(register_idx)
                    < register_count)
        {
            vkd3d_shader_parser_error_(
                &raw mut (*sm4).p,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_TOO_MANY_REGISTERS,
                b"shader_sm4_parser_validate_signature\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"%s signature element %u register index %u, count %u exceeds maximum index of %u.\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (name) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (i) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (register_idx) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (register_count) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (32 as ::core::ffi::c_int - 1 as ::core::ffi::c_int)
                            as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            return r#false != 0;
        }
        mask = (*(*signature).elements.offset(i as isize)).mask;
        if !vkd3d_bitmask_is_contiguous(mask) {
            vkd3d_shader_parser_warning_(
                &raw mut (*sm4).p,
                vkd3d_shader_error::VKD3D_SHADER_WARNING_TPF_MASK_NOT_CONTIGUOUS,
                b"shader_sm4_parser_validate_signature\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"%s signature element %u mask %#x is not contiguous.\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (name) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (i) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (mask) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
        if register_idx != !(0 as ::core::ffi::c_uint) {
            *masks.offset(register_idx as isize) |= mask;
        }
        i = i.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn index_range_compare(
    mut a: *const ::core::ffi::c_void,
    mut b: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    return memcmp(a, b, ::core::mem::size_of::<sm4_index_range>());
}
unsafe extern "C" fn shader_sm4_validate_default_phase_index_ranges(
    mut sm4: *mut vkd3d_shader_sm4_parser,
) {
    if (*sm4).input_index_ranges.count == 0 || (*sm4).output_index_ranges.count == 0 {
        return;
    }
    if (*sm4).input_index_ranges.count == (*sm4).output_index_ranges.count {
        qsort(
            &raw mut (*sm4).input_index_ranges.ranges as *mut sm4_index_range
                as *mut ::core::ffi::c_void,
            (*sm4).input_index_ranges.count as size_t,
            ::core::mem::size_of::<sm4_index_range>(),
            Some(
                index_range_compare
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        *const ::core::ffi::c_void,
                    ) -> ::core::ffi::c_int,
            ),
        );
        qsort(
            &raw mut (*sm4).output_index_ranges.ranges as *mut sm4_index_range
                as *mut ::core::ffi::c_void,
            (*sm4).output_index_ranges.count as size_t,
            ::core::mem::size_of::<sm4_index_range>(),
            Some(
                index_range_compare
                    as unsafe extern "C" fn(
                        *const ::core::ffi::c_void,
                        *const ::core::ffi::c_void,
                    ) -> ::core::ffi::c_int,
            ),
        );
        if memcmp(
            &raw mut (*sm4).input_index_ranges.ranges as *mut sm4_index_range
                as *const ::core::ffi::c_void,
            &raw mut (*sm4).output_index_ranges.ranges as *mut sm4_index_range
                as *const ::core::ffi::c_void,
            ((*sm4).input_index_ranges.count as size_t)
                .wrapping_mul(::core::mem::size_of::<sm4_index_range>()),
        ) == 0
        {
            return;
        }
    }
    vkd3d_shader_parser_error_(
        &raw mut (*sm4).p,
        vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_INVALID_INDEX_RANGE_DCL,
        b"shader_sm4_validate_default_phase_index_ranges\0".as_ptr()
            as *const ::core::ffi::c_char,
        b"Default control point phase input and output index range declarations are not identical.\0"
            .as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tpf_parse(
    mut compile_info: *const vkd3d_shader_compile_info,
    mut config_flags: uint64_t,
    mut message_context: *mut vkd3d_shader_message_context,
    mut program: *mut vsir_program,
) -> ::core::ffi::c_int {
    let mut sm4: vkd3d_shader_sm4_parser = vkd3d_shader_sm4_parser {
        start: ::core::ptr::null::<uint32_t>(),
        end: ::core::ptr::null::<uint32_t>(),
        ptr: ::core::ptr::null::<uint32_t>(),
        program: ::core::ptr::null_mut::<vsir_program>(),
        phase: vkd3d_shader_opcode::VSIR_OP_ABS,
        has_control_point_phase: false,
        input_register_masks: [0; 32],
        output_register_masks: [0; 32],
        patch_constant_register_masks: [0; 32],
        input_index_ranges: sm4_index_range_array {
            count: 0,
            ranges: [sm4_index_range {
                index: 0,
                count: 0,
                mask: 0,
            }; 64],
        },
        output_index_ranges: sm4_index_range_array {
            count: 0,
            ranges: [sm4_index_range {
                index: 0,
                count: 0,
                mask: 0,
            }; 64],
        },
        patch_constant_index_ranges: sm4_index_range_array {
            count: 0,
            ranges: [sm4_index_range {
                index: 0,
                count: 0,
                mask: 0,
            }; 64],
        },
        lookup: vkd3d_sm4_lookup_tables {
            opcode_info_from_sm4: [::core::ptr::null::<vkd3d_sm4_opcode_info>(); 235],
            opcode_info_from_vsir: [::core::ptr::null::<vkd3d_sm4_opcode_info>(); 337],
            register_type_info_from_sm4: [::core::ptr::null::<
                vkd3d_sm4_register_type_info,
            >(); 42],
            register_type_info_from_vsir: [::core::ptr::null::<
                vkd3d_sm4_register_type_info,
            >(); 58],
            stat_field_from_sm4: [::core::ptr::null::<vkd3d_sm4_stat_field_info>(); 235],
        },
        p: vkd3d_shader_parser {
            message_context: ::core::ptr::null_mut::<vkd3d_shader_message_context>(),
            location: vkd3d_shader_location {
                source_name: ::core::ptr::null::<::core::ffi::c_char>(),
                line: 0,
                column: 0,
            },
            status: vkd3d_result::VKD3D_OK,
        },
    };
    let mut dxbc_desc: dxbc_shader_desc = dxbc_shader_desc {
        byte_code: ::core::ptr::null::<uint32_t>(),
        byte_code_size: 0,
        is_dxil: false,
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
        features: vsir_features { rovs: false },
    };
    let mut ins: *mut vkd3d_shader_instruction = ::core::ptr::null_mut::<
        vkd3d_shader_instruction,
    >();
    let mut ret: ::core::ffi::c_int = 0;
    dxbc_desc.is_dxil = r#false != 0;
    ret = shader_extract_from_dxbc(
        &raw const (*compile_info).source,
        message_context,
        (*compile_info).source_name,
        &raw mut dxbc_desc,
    );
    if ret < 0 as ::core::ffi::c_int {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"tpf_parse\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed to extract shader, vkd3d result %d.\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (ret) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return ret;
    }
    if !shader_sm4_init(
        &raw mut sm4,
        program,
        dxbc_desc.byte_code,
        dxbc_desc.byte_code_size,
        compile_info,
        message_context,
    ) {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"tpf_parse\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed to initialise shader parser.\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        free_dxbc_shader_desc(&raw mut dxbc_desc);
        return vkd3d_result::VKD3D_ERROR_INVALID_ARGUMENT.0;
    }
    (*program).input_signature = dxbc_desc.input_signature;
    (*program).output_signature = dxbc_desc.output_signature;
    (*program).patch_constant_signature = dxbc_desc.patch_constant_signature;
    (*program).features = dxbc_desc.features;
    memset(
        &raw mut dxbc_desc as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<dxbc_shader_desc>(),
    );
    uninvert_used_masks(&raw mut (*program).output_signature);
    if (*program).shader_version.r#type.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_HULL.0
    {
        uninvert_used_masks(&raw mut (*program).patch_constant_signature);
    }
    match (*program).shader_version.r#type {
        vkd3d_shader_type::VKD3D_SHADER_TYPE_HULL
        | vkd3d_shader_type::VKD3D_SHADER_TYPE_DOMAIN => {}
        _ => {
            if (*program).patch_constant_signature.element_count
                != 0 as ::core::ffi::c_uint
            {
                let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
                let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_1,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_1,
                    b"tpf_parse\0".as_ptr() as *const ::core::ffi::c_char,
                    b"The patch constant signature only makes sense for Hull and Domain Shaders, ignoring it.\n\0"
                        .as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
                vsir_signature_cleanup(&raw mut (*program).patch_constant_signature);
            }
        }
    }
    if !shader_sm4_parser_validate_signature(
        &raw mut sm4,
        &raw mut (*program).input_signature,
        &raw mut sm4.input_register_masks as *mut ::core::ffi::c_uint,
        b"Input\0".as_ptr() as *const ::core::ffi::c_char,
    )
        || !shader_sm4_parser_validate_signature(
            &raw mut sm4,
            &raw mut (*program).output_signature,
            &raw mut sm4.output_register_masks as *mut ::core::ffi::c_uint,
            b"Output\0".as_ptr() as *const ::core::ffi::c_char,
        )
        || !shader_sm4_parser_validate_signature(
            &raw mut sm4,
            &raw mut (*program).patch_constant_signature,
            &raw mut sm4.patch_constant_register_masks as *mut ::core::ffi::c_uint,
            b"Patch constant\0".as_ptr() as *const ::core::ffi::c_char,
        )
    {
        vsir_program_cleanup(program);
        return vkd3d_result::VKD3D_ERROR_INVALID_SHADER.0;
    }
    while sm4.ptr != sm4.end {
        ins = vsir_program_append(program);
        if ins.is_null() {
            vkd3d_shader_parser_error_(
                &raw mut sm4.p,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_OUT_OF_MEMORY,
                b"tpf_parse\0".as_ptr() as *const ::core::ffi::c_char,
                b"Out of memory.\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            vsir_program_cleanup(program);
            return vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY.0;
        }
        shader_sm4_read_instruction(&raw mut sm4, ins);
        if (*ins).opcode.0 == vkd3d_shader_opcode::VSIR_OP_INVALID.0 {
            let vkd3d_dbg_class_2: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
            let mut vkd3d_dbg_channel_2: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel_2,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class_2,
                b"tpf_parse\0".as_ptr() as *const ::core::ffi::c_char,
                b"Encountered unrecognized or invalid instruction.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            vsir_program_cleanup(program);
            return vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY.0;
        }
    }
    if (*program).shader_version.r#type.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_HULL.0
        && !sm4.has_control_point_phase && sm4.p.status.0 >= 0 as ::core::ffi::c_int
    {
        shader_sm4_validate_default_phase_index_ranges(&raw mut sm4);
    }
    if sm4.p.status.0 < 0 as ::core::ffi::c_int {
        vsir_program_cleanup(program);
        return sm4.p.status.0;
    }
    return vkd3d_result::VKD3D_OK.0;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sm4_register_from_semantic_name(
    mut version: *const vkd3d_shader_version,
    mut semantic_name: *const ::core::ffi::c_char,
    mut output: bool,
    mut r#type: *mut vsir_register_type,
) -> bool {
    let mut i: ::core::ffi::c_uint = 0;
    static mut register_table: [C2Rust_Unnamed_2; 14] = [
        C2Rust_Unnamed_2 {
            semantic: b"sv_dispatchthreadid\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_COMPUTE,
            r#type: vsir_register_type::VSIR_REGISTER_THREADID,
        },
        C2Rust_Unnamed_2 {
            semantic: b"sv_groupid\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_COMPUTE,
            r#type: vsir_register_type::VSIR_REGISTER_THREADGROUPID,
        },
        C2Rust_Unnamed_2 {
            semantic: b"sv_groupindex\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_COMPUTE,
            r#type: vsir_register_type::VSIR_REGISTER_LOCALTHREADINDEX,
        },
        C2Rust_Unnamed_2 {
            semantic: b"sv_groupthreadid\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_COMPUTE,
            r#type: vsir_register_type::VSIR_REGISTER_LOCALTHREADID,
        },
        C2Rust_Unnamed_2 {
            semantic: b"sv_domainlocation\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_DOMAIN,
            r#type: vsir_register_type::VSIR_REGISTER_TESSCOORD,
        },
        C2Rust_Unnamed_2 {
            semantic: b"sv_primitiveid\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_DOMAIN,
            r#type: vsir_register_type::VSIR_REGISTER_PRIMID,
        },
        C2Rust_Unnamed_2 {
            semantic: b"sv_primitiveid\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_GEOMETRY,
            r#type: vsir_register_type::VSIR_REGISTER_PRIMID,
        },
        C2Rust_Unnamed_2 {
            semantic: b"sv_gsinstanceid\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_GEOMETRY,
            r#type: vsir_register_type::VSIR_REGISTER_GSINSTID,
        },
        C2Rust_Unnamed_2 {
            semantic: b"sv_outputcontrolpointid\0".as_ptr()
                as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_HULL,
            r#type: vsir_register_type::VSIR_REGISTER_OUTPOINTID,
        },
        C2Rust_Unnamed_2 {
            semantic: b"sv_primitiveid\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_HULL,
            r#type: vsir_register_type::VSIR_REGISTER_PRIMID,
        },
        C2Rust_Unnamed_2 {
            semantic: b"depth\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            r#type: vsir_register_type::VSIR_REGISTER_DEPTHOUT,
        },
        C2Rust_Unnamed_2 {
            semantic: b"sv_depth\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            r#type: vsir_register_type::VSIR_REGISTER_DEPTHOUT,
        },
        C2Rust_Unnamed_2 {
            semantic: b"sv_coverage\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            r#type: vsir_register_type::VSIR_REGISTER_SAMPLEMASK,
        },
        C2Rust_Unnamed_2 {
            semantic: b"sv_stencilref\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            r#type: vsir_register_type::VSIR_REGISTER_OUTSTENCILREF,
        },
    ];
    i = 0 as ::core::ffi::c_uint;
    while (i as usize)
        < ::core::mem::size_of::<[C2Rust_Unnamed_2; 14]>()
            .wrapping_div(::core::mem::size_of::<C2Rust_Unnamed_2>())
    {
        if ascii_strcasecmp(semantic_name, register_table[i as usize].semantic) == 0
            && output as ::core::ffi::c_int
                == register_table[i as usize].output as ::core::ffi::c_int
            && (*version).r#type.0 == register_table[i as usize].shader_type.0
        {
            if !r#type.is_null() {
                *r#type = register_table[i as usize].r#type;
            }
            return r#true != 0;
        }
        i = i.wrapping_add(1);
    }
    return r#false != 0;
}
unsafe extern "C" fn get_tessfactor_sysval_semantic(
    mut semantic: *mut vkd3d_shader_sysval_semantic,
    mut domain: vkd3d_tessellator_domain,
    mut index: uint32_t,
) -> bool {
    match domain {
        vkd3d_tessellator_domain::VKD3D_TESSELLATOR_DOMAIN_LINE => {
            if index == 0 as uint32_t {
                *semantic = vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_TESS_FACTOR_LINEDEN;
            } else if index == 1 as uint32_t {
                *semantic = vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_TESS_FACTOR_LINEDET;
            } else {
                return r#false != 0
            }
            return r#true != 0;
        }
        vkd3d_tessellator_domain::VKD3D_TESSELLATOR_DOMAIN_TRIANGLE => {
            *semantic = vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_TESS_FACTOR_TRIEDGE;
            return index < 3 as uint32_t;
        }
        vkd3d_tessellator_domain::VKD3D_TESSELLATOR_DOMAIN_QUAD => {
            *semantic = vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_TESS_FACTOR_QUADEDGE;
            return index < 4 as uint32_t;
        }
        _ => {
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"get_tessfactor_sysval_semantic\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"%s:%u: Unreachable code reached.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (b"/source/libs/vkd3d-shader/tpf.c\0".as_ptr()
                            as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (3047 as ::core::ffi::c_int) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            unreachable!();
        }
    };
}
unsafe extern "C" fn get_insidetessfactor_sysval_semantic(
    mut semantic: *mut vkd3d_shader_sysval_semantic,
    mut domain: vkd3d_tessellator_domain,
    mut index: uint32_t,
) -> bool {
    match domain {
        vkd3d_tessellator_domain::VKD3D_TESSELLATOR_DOMAIN_LINE => return r#false != 0,
        vkd3d_tessellator_domain::VKD3D_TESSELLATOR_DOMAIN_TRIANGLE => {
            *semantic = vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_TESS_FACTOR_TRIINT;
            return index == 0 as uint32_t;
        }
        vkd3d_tessellator_domain::VKD3D_TESSELLATOR_DOMAIN_QUAD => {
            *semantic = vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_TESS_FACTOR_QUADINT;
            return index < 2 as uint32_t;
        }
        _ => {
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"get_insidetessfactor_sysval_semantic\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"%s:%u: Unreachable code reached.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (b"/source/libs/vkd3d-shader/tpf.c\0".as_ptr()
                            as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (3068 as ::core::ffi::c_int) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            unreachable!();
        }
    };
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sm4_sysval_semantic_from_semantic_name(
    mut sysval_semantic: *mut vkd3d_shader_sysval_semantic,
    mut version: *const vkd3d_shader_version,
    mut semantic_compat_mapping: bool,
    mut domain: vkd3d_tessellator_domain,
    mut semantic_name: *const ::core::ffi::c_char,
    mut semantic_idx: ::core::ffi::c_uint,
    mut output: bool,
    mut is_patch_constant_func: bool,
    mut is_primitive: bool,
) -> bool {
    let mut i: ::core::ffi::c_uint = 0;
    static mut semantics: [C2Rust_Unnamed_3; 64] = [
        C2Rust_Unnamed_3 {
            name: b"sv_dispatchthreadid\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_COMPUTE,
            semantic: vkd3d_shader_sysval_semantic(!(0 as ::core::ffi::c_uint)),
        },
        C2Rust_Unnamed_3 {
            name: b"sv_groupid\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_COMPUTE,
            semantic: vkd3d_shader_sysval_semantic(!(0 as ::core::ffi::c_uint)),
        },
        C2Rust_Unnamed_3 {
            name: b"sv_groupindex\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_COMPUTE,
            semantic: vkd3d_shader_sysval_semantic(!(0 as ::core::ffi::c_uint)),
        },
        C2Rust_Unnamed_3 {
            name: b"sv_groupthreadid\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_COMPUTE,
            semantic: vkd3d_shader_sysval_semantic(!(0 as ::core::ffi::c_uint)),
        },
        C2Rust_Unnamed_3 {
            name: b"sv_clipdistance\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_DOMAIN,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_NONE,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_culldistance\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_DOMAIN,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_NONE,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_domainlocation\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_DOMAIN,
            semantic: vkd3d_shader_sysval_semantic(!(0 as ::core::ffi::c_uint)),
        },
        C2Rust_Unnamed_3 {
            name: b"sv_position\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_DOMAIN,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_NONE,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_primitiveid\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_DOMAIN,
            semantic: vkd3d_shader_sysval_semantic(!(0 as ::core::ffi::c_uint)),
        },
        C2Rust_Unnamed_3 {
            name: b"sv_rendertargetarrayindex\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_DOMAIN,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_NONE,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_viewportarrayindex\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_DOMAIN,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_NONE,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_clipdistance\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_DOMAIN,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_CLIP_DISTANCE,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_culldistance\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_DOMAIN,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_CULL_DISTANCE,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_position\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_DOMAIN,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_POSITION,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_rendertargetarrayindex\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_DOMAIN,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_RENDER_TARGET_ARRAY_INDEX,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_viewportarrayindex\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_DOMAIN,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_VIEWPORT_ARRAY_INDEX,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_clipdistance\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_GEOMETRY,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_CLIP_DISTANCE,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_culldistance\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_GEOMETRY,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_CULL_DISTANCE,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_gsinstanceid\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_GEOMETRY,
            semantic: vkd3d_shader_sysval_semantic(!(0 as ::core::ffi::c_uint)),
        },
        C2Rust_Unnamed_3 {
            name: b"sv_primitiveid\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_GEOMETRY,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_PRIMITIVE_ID,
        },
        C2Rust_Unnamed_3 {
            name: b"position\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_GEOMETRY,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_POSITION,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_clipdistance\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_GEOMETRY,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_CLIP_DISTANCE,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_culldistance\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_GEOMETRY,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_CULL_DISTANCE,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_isfrontface\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_GEOMETRY,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_IS_FRONT_FACE,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_position\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_GEOMETRY,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_POSITION,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_primitiveid\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_GEOMETRY,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_PRIMITIVE_ID,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_rendertargetarrayindex\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_GEOMETRY,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_RENDER_TARGET_ARRAY_INDEX,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_viewportarrayindex\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_GEOMETRY,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_VIEWPORT_ARRAY_INDEX,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_clipdistance\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_HULL,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_CLIP_DISTANCE,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_culldistance\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_HULL,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_CULL_DISTANCE,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_outputcontrolpointid\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_HULL,
            semantic: vkd3d_shader_sysval_semantic(!(0 as ::core::ffi::c_uint)),
        },
        C2Rust_Unnamed_3 {
            name: b"sv_position\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_HULL,
            semantic: vkd3d_shader_sysval_semantic(!(0 as ::core::ffi::c_uint)),
        },
        C2Rust_Unnamed_3 {
            name: b"sv_primitiveid\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_HULL,
            semantic: vkd3d_shader_sysval_semantic(!(0 as ::core::ffi::c_uint)),
        },
        C2Rust_Unnamed_3 {
            name: b"sv_clipdistance\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_HULL,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_CLIP_DISTANCE,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_culldistance\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_HULL,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_CULL_DISTANCE,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_position\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_HULL,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_POSITION,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_rendertargetarrayindex\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_HULL,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_RENDER_TARGET_ARRAY_INDEX,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_viewportarrayindex\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_HULL,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_VIEWPORT_ARRAY_INDEX,
        },
        C2Rust_Unnamed_3 {
            name: b"position\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_POSITION,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_clipdistance\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_CLIP_DISTANCE,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_culldistance\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_CULL_DISTANCE,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_isfrontface\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_IS_FRONT_FACE,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_position\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_POSITION,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_primitiveid\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_PRIMITIVE_ID,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_rendertargetarrayindex\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_RENDER_TARGET_ARRAY_INDEX,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_sampleindex\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_SAMPLE_INDEX,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_viewportarrayindex\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_VIEWPORT_ARRAY_INDEX,
        },
        C2Rust_Unnamed_3 {
            name: b"vface\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_IS_FRONT_FACE,
        },
        C2Rust_Unnamed_3 {
            name: b"vpos\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_POSITION,
        },
        C2Rust_Unnamed_3 {
            name: b"color\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_TARGET,
        },
        C2Rust_Unnamed_3 {
            name: b"depth\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_DEPTH,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_coverage\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_COVERAGE,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_depth\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_DEPTH,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_stencilref\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_STENCIL_REF,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_target\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_TARGET,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_instanceid\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_INSTANCE_ID,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_position\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_NONE,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_vertexid\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_VERTEX_ID,
        },
        C2Rust_Unnamed_3 {
            name: b"position\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_POSITION,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_clipdistance\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_CLIP_DISTANCE,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_culldistance\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_CULL_DISTANCE,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_position\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_POSITION,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_rendertargetarrayindex\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_RENDER_TARGET_ARRAY_INDEX,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_viewportarrayindex\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            semantic: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_VIEWPORT_ARRAY_INDEX,
        },
    ];
    let mut has_sv_prefix: bool = ascii_strncasecmp(
        semantic_name,
        b"sv_\0".as_ptr() as *const ::core::ffi::c_char,
        3 as size_t,
    ) == 0;
    if is_primitive {
        if output {
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"sm4_sysval_semantic_from_semantic_name\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (b"!output\0".as_ptr() as *const ::core::ffi::c_char)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
        if ascii_strcasecmp(
            semantic_name,
            b"sv_position\0".as_ptr() as *const ::core::ffi::c_char,
        ) == 0
            || semantic_compat_mapping as ::core::ffi::c_int != 0
                && ascii_strcasecmp(
                    semantic_name,
                    b"position\0".as_ptr() as *const ::core::ffi::c_char,
                ) == 0
        {
            *sysval_semantic = vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_POSITION;
        } else if ascii_strcasecmp(
            semantic_name,
            b"sv_rendertargetarrayindex\0".as_ptr() as *const ::core::ffi::c_char,
        ) == 0
        {
            *sysval_semantic = vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_RENDER_TARGET_ARRAY_INDEX;
        } else if ascii_strcasecmp(
            semantic_name,
            b"sv_viewportarrayindex\0".as_ptr() as *const ::core::ffi::c_char,
        ) == 0
        {
            *sysval_semantic = vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_VIEWPORT_ARRAY_INDEX;
        } else if ascii_strcasecmp(
            semantic_name,
            b"sv_clipdistance\0".as_ptr() as *const ::core::ffi::c_char,
        ) == 0 && semantic_idx <= 1 as ::core::ffi::c_uint
        {
            *sysval_semantic = vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_CLIP_DISTANCE;
        } else if ascii_strcasecmp(
            semantic_name,
            b"sv_culldistance\0".as_ptr() as *const ::core::ffi::c_char,
        ) == 0 && semantic_idx <= 1 as ::core::ffi::c_uint
        {
            *sysval_semantic = vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_CULL_DISTANCE;
        } else if has_sv_prefix {
            return r#false != 0
        } else {
            *sysval_semantic = vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_NONE;
        }
        return r#true != 0;
    }
    if is_patch_constant_func {
        if output {
            if ascii_strcasecmp(
                semantic_name,
                b"sv_tessfactor\0".as_ptr() as *const ::core::ffi::c_char,
            ) == 0
            {
                return get_tessfactor_sysval_semantic(
                    sysval_semantic,
                    domain,
                    semantic_idx as uint32_t,
                );
            }
            if ascii_strcasecmp(
                semantic_name,
                b"sv_insidetessfactor\0".as_ptr() as *const ::core::ffi::c_char,
            ) == 0
            {
                return get_insidetessfactor_sysval_semantic(
                    sysval_semantic,
                    domain,
                    semantic_idx as uint32_t,
                );
            }
        } else {
            if ascii_strcasecmp(
                semantic_name,
                b"sv_primitiveid\0".as_ptr() as *const ::core::ffi::c_char,
            ) == 0
                || ascii_strcasecmp(
                    semantic_name,
                    b"sv_position\0".as_ptr() as *const ::core::ffi::c_char,
                ) == 0
            {
                *sysval_semantic = vkd3d_shader_sysval_semantic(
                    !(0 as ::core::ffi::c_uint),
                );
                return r#true != 0;
            }
            return r#false != 0;
        }
    } else if (*version).r#type.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_DOMAIN.0 {
        if !output {
            if ascii_strcasecmp(
                semantic_name,
                b"sv_tessfactor\0".as_ptr() as *const ::core::ffi::c_char,
            ) == 0
            {
                return get_tessfactor_sysval_semantic(
                    sysval_semantic,
                    domain,
                    semantic_idx as uint32_t,
                );
            }
            if ascii_strcasecmp(
                semantic_name,
                b"sv_insidetessfactor\0".as_ptr() as *const ::core::ffi::c_char,
            ) == 0
            {
                return get_insidetessfactor_sysval_semantic(
                    sysval_semantic,
                    domain,
                    semantic_idx as uint32_t,
                );
            }
        }
    }
    i = 0 as ::core::ffi::c_uint;
    while (i as usize)
        < ::core::mem::size_of::<[C2Rust_Unnamed_3; 64]>()
            .wrapping_div(::core::mem::size_of::<C2Rust_Unnamed_3>())
    {
        if ascii_strcasecmp(semantic_name, semantics[i as usize].name) == 0
            && output as ::core::ffi::c_int
                == semantics[i as usize].output as ::core::ffi::c_int
            && (semantic_compat_mapping as ::core::ffi::c_int != 0
                || has_sv_prefix as ::core::ffi::c_int != 0)
            && (*version).r#type.0 == semantics[i as usize].shader_type.0
        {
            if vsir_sysval_semantic_is_clip_cull(semantics[i as usize].semantic)
                as ::core::ffi::c_int != 0 && semantic_idx > 1 as ::core::ffi::c_uint
            {
                return r#false != 0;
            }
            if is_patch_constant_func as ::core::ffi::c_int != 0
                && output as ::core::ffi::c_int != 0
                && semantics[i as usize].semantic.0 != !(0 as ::core::ffi::c_uint)
            {
                *sysval_semantic = vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_NONE;
            } else {
                *sysval_semantic = semantics[i as usize].semantic;
            }
            return r#true != 0;
        }
        i = i.wrapping_add(1);
    }
    if has_sv_prefix {
        return r#false != 0;
    }
    if !output && (*version).r#type.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_GEOMETRY.0
    {
        return r#false != 0;
    }
    if output as ::core::ffi::c_int != 0
        && (*version).r#type.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL.0
    {
        return r#false != 0;
    }
    *sysval_semantic = vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_NONE;
    return r#true != 0;
}
unsafe extern "C" fn add_section(
    mut tpf: *mut tpf_compiler,
    mut tag: uint32_t,
    mut buffer: *mut vkd3d_bytecode_buffer,
) {
    let mut size: size_t = bytecode_align(buffer);
    dxbc_writer_add_section(
        &raw mut (*tpf).dxbc,
        tag,
        (*buffer).data as *const ::core::ffi::c_void,
        size,
    );
    if (*buffer).status < 0 as ::core::ffi::c_int && (*tpf).first_error.0 == 0 {
        (*tpf).first_error = vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_OUT_OF_MEMORY;
    }
}
unsafe extern "C" fn signature_element_pointer_compare(
    mut x: *const ::core::ffi::c_void,
    mut y: *const ::core::ffi::c_void,
) -> ::core::ffi::c_int {
    let mut e: *const vsir_signature_element = *(x
        as *mut *const vsir_signature_element);
    let mut f: *const vsir_signature_element = *(y
        as *mut *const vsir_signature_element);
    let mut ret: ::core::ffi::c_int = 0;
    ret = vkd3d_u32_compare(
        (*e).stream_index as uint32_t,
        (*f).stream_index as uint32_t,
    );
    if ret != 0 {
        return ret;
    }
    ret = vkd3d_u32_compare(
        (*e).register_index as uint32_t,
        (*f).register_index as uint32_t,
    );
    if ret != 0 {
        return ret;
    }
    return vkd3d_u32_compare((*e).mask as uint32_t, (*f).mask as uint32_t);
}
unsafe extern "C" fn tpf_write_signature(
    mut tpf: *mut tpf_compiler,
    mut signature: *const vsir_signature,
    mut tag: uint32_t,
) {
    let mut has_minimum_precision: bool = (*(*tpf).program).global_flags.0
        & vsir_global_flags::VKD3DSGF_ENABLE_MINIMUM_PRECISION.0 != 0;
    let mut version: *const vkd3d_shader_version = &raw mut (*(*tpf).program)
        .shader_version;
    let mut sorted_elements: *mut *const vsir_signature_element = ::core::ptr::null_mut::<
        *const vsir_signature_element,
    >();
    let mut buffer: vkd3d_bytecode_buffer = vkd3d_bytecode_buffer {
        data: ::core::ptr::null_mut::<uint8_t>(),
        size: 0,
        capacity: 0,
        status: 0,
    };
    let mut has_stream_index: bool = false;
    let mut output: bool = false;
    let mut i: ::core::ffi::c_uint = 0;
    output = tag == TAG_OSGN
        || tag == TAG_PCSG
            && (*version).r#type.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_HULL.0;
    if output as ::core::ffi::c_int != 0
        && (*version).r#type.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_GEOMETRY.0
        && (*version).major as ::core::ffi::c_int >= 5 as ::core::ffi::c_int
    {
        tag = TAG_OSG5;
    }
    has_stream_index = tag == TAG_OSG5
        || has_minimum_precision as ::core::ffi::c_int != 0;
    put_u32(&raw mut buffer, (*signature).element_count as uint32_t);
    put_u32(&raw mut buffer, 8 as uint32_t);
    sorted_elements = vkd3d_calloc(
        (*signature).element_count as size_t,
        ::core::mem::size_of::<*const vsir_signature_element>(),
    ) as *mut *const vsir_signature_element;
    if sorted_elements.is_null() {
        vkd3d_bytecode_buffer_cleanup(&raw mut buffer);
        return;
    }
    i = 0 as ::core::ffi::c_uint;
    while i < (*signature).element_count {
        *sorted_elements.offset(i as isize) = (*signature).elements.offset(i as isize);
        i = i.wrapping_add(1);
    }
    qsort(
        sorted_elements as *mut ::core::ffi::c_void,
        (*signature).element_count as size_t,
        ::core::mem::size_of::<*const vsir_signature_element>(),
        Some(
            signature_element_pointer_compare
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const ::core::ffi::c_void,
                ) -> ::core::ffi::c_int,
        ),
    );
    i = 0 as ::core::ffi::c_uint;
    while i < (*signature).element_count {
        let mut element: *const vsir_signature_element = *sorted_elements
            .offset(i as isize);
        let mut sysval: vkd3d_shader_sysval_semantic = vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_NONE;
        let mut used_mask: uint32_t = (*element).used_mask as uint32_t;
        if output {
            used_mask = 0xf as uint32_t ^ used_mask;
        }
        sysval = (*element).sysval_semantic;
        if sysval.0 >= vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_TARGET.0 {
            sysval = vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_NONE;
        }
        if has_stream_index {
            put_u32(&raw mut buffer, (*element).stream_index as uint32_t);
        }
        put_u32(&raw mut buffer, 0 as uint32_t);
        put_u32(&raw mut buffer, (*element).semantic_index as uint32_t);
        put_u32(&raw mut buffer, sysval.0 as uint32_t);
        put_u32(&raw mut buffer, (*element).component_type.0 as uint32_t);
        put_u32(&raw mut buffer, (*element).register_index as uint32_t);
        put_u32(
            &raw mut buffer,
            vkd3d_make_u16((*element).mask as uint8_t, used_mask as uint8_t) as uint32_t,
        );
        if has_minimum_precision {
            put_u32(&raw mut buffer, (*element).min_precision.0 as uint32_t);
        }
        i = i.wrapping_add(1);
    }
    i = 0 as ::core::ffi::c_uint;
    while i < (*signature).element_count {
        let mut element_0: *const vsir_signature_element = *sorted_elements
            .offset(i as isize);
        let mut name_index: size_t = (2 as ::core::ffi::c_uint)
            .wrapping_add(i.wrapping_mul(6 as ::core::ffi::c_uint)) as size_t;
        let mut string_offset: size_t = 0;
        if has_stream_index {
            name_index = name_index
                .wrapping_add(i.wrapping_add(1 as ::core::ffi::c_uint) as size_t);
        }
        if has_minimum_precision {
            name_index = name_index.wrapping_add(i as size_t);
        }
        string_offset = put_string(&raw mut buffer, (*element_0).semantic_name);
        set_u32(
            &raw mut buffer,
            name_index.wrapping_mul(::core::mem::size_of::<uint32_t>()),
            string_offset as uint32_t,
        );
        i = i.wrapping_add(1);
    }
    if has_minimum_precision {
        if tag == TAG_ISGN {
            tag = TAG_ISG1;
        } else if tag == TAG_OSGN || tag == TAG_OSG5 {
            tag = TAG_OSG1;
        } else if tag == TAG_PCSG {
            tag = TAG_PSG1;
        }
    }
    add_section(tpf, tag, &raw mut buffer);
    vkd3d_free(sorted_elements as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn sm4_resource_dimension(
    mut resource_type: vkd3d_shader_resource_type,
) -> vkd3d_sm4_resource_type {
    match resource_type {
        vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_1D => {
            return vkd3d_sm4_resource_type::VKD3D_SM4_RESOURCE_TEXTURE_1D;
        }
        vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_2D => {
            return vkd3d_sm4_resource_type::VKD3D_SM4_RESOURCE_TEXTURE_2D;
        }
        vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_3D => {
            return vkd3d_sm4_resource_type::VKD3D_SM4_RESOURCE_TEXTURE_3D;
        }
        vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_CUBE => {
            return vkd3d_sm4_resource_type::VKD3D_SM4_RESOURCE_TEXTURE_CUBE;
        }
        vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_1DARRAY => {
            return vkd3d_sm4_resource_type::VKD3D_SM4_RESOURCE_TEXTURE_1DARRAY;
        }
        vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_2DARRAY => {
            return vkd3d_sm4_resource_type::VKD3D_SM4_RESOURCE_TEXTURE_2DARRAY;
        }
        vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_2DMS => {
            return vkd3d_sm4_resource_type::VKD3D_SM4_RESOURCE_TEXTURE_2DMS;
        }
        vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_2DMSARRAY => {
            return vkd3d_sm4_resource_type::VKD3D_SM4_RESOURCE_TEXTURE_2DMSARRAY;
        }
        vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_CUBEARRAY => {
            return vkd3d_sm4_resource_type::VKD3D_SM4_RESOURCE_TEXTURE_CUBEARRAY;
        }
        vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_BUFFER => {
            return vkd3d_sm4_resource_type::VKD3D_SM4_RESOURCE_BUFFER;
        }
        _ => {
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"sm4_resource_dimension\0".as_ptr() as *const ::core::ffi::c_char,
                b"%s:%u: Unreachable code reached.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (b"/source/libs/vkd3d-shader/tpf.c\0".as_ptr()
                            as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (3376 as ::core::ffi::c_int) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            unreachable!();
        }
    };
}
unsafe extern "C" fn sm4_encode_instruction_modifier(
    mut imod: *const sm4_instruction_modifier,
) -> uint32_t {
    let mut word: uint32_t = 0 as uint32_t;
    word = (word as ::core::ffi::c_uint | VKD3D_SM4_MODIFIER_MASK & (*imod).r#type.0)
        as uint32_t;
    match (*imod).r#type {
        vkd3d_sm4_instruction_modifier::VKD3D_SM4_MODIFIER_AOFFIMMI => {
            if !(-8 as ::core::ffi::c_int <= (*imod).u.aoffimmi.u
                && (*imod).u.aoffimmi.u <= 7 as ::core::ffi::c_int)
            {
                let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
                let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class,
                    b"sm4_encode_instruction_modifier\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (b"-8 <= imod->u.aoffimmi.u && imod->u.aoffimmi.u <= 7\0"
                                .as_ptr() as *const ::core::ffi::c_char)
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
            }
            if !(-8 as ::core::ffi::c_int <= (*imod).u.aoffimmi.v
                && (*imod).u.aoffimmi.v <= 7 as ::core::ffi::c_int)
            {
                let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
                let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_0,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_0,
                    b"sm4_encode_instruction_modifier\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (b"-8 <= imod->u.aoffimmi.v && imod->u.aoffimmi.v <= 7\0"
                                .as_ptr() as *const ::core::ffi::c_char)
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
            }
            if !(-8 as ::core::ffi::c_int <= (*imod).u.aoffimmi.w
                && (*imod).u.aoffimmi.w <= 7 as ::core::ffi::c_int)
            {
                let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
                let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_1,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_1,
                    b"sm4_encode_instruction_modifier\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (b"-8 <= imod->u.aoffimmi.w && imod->u.aoffimmi.w <= 7\0"
                                .as_ptr() as *const ::core::ffi::c_char)
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
            }
            word
                |= ((*imod).u.aoffimmi.u as uint32_t & 0xf as uint32_t)
                    << VKD3D_SM4_AOFFIMMI_U_SHIFT;
            word
                |= ((*imod).u.aoffimmi.v as uint32_t & 0xf as uint32_t)
                    << VKD3D_SM4_AOFFIMMI_V_SHIFT;
            word
                |= ((*imod).u.aoffimmi.w as uint32_t & 0xf as uint32_t)
                    << VKD3D_SM4_AOFFIMMI_W_SHIFT;
        }
        _ => {
            let vkd3d_dbg_class_2: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel_2: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel_2,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class_2,
                b"sm4_encode_instruction_modifier\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"%s:%u: Unreachable code reached.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (b"/source/libs/vkd3d-shader/tpf.c\0".as_ptr()
                            as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (3411 as ::core::ffi::c_int) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            unreachable!();
        }
    }
    return word;
}
unsafe extern "C" fn sm4_get_index_addressing_from_reg(
    mut reg: *const vsir_operand,
    mut i: ::core::ffi::c_uint,
) -> ::core::ffi::c_uint {
    if !(*reg).idx[i as usize].rel_addr.is_null() {
        if (*reg).idx[i as usize].offset == 0 as ::core::ffi::c_uint {
            return VKD3D_SM4_ADDRESSING_RELATIVE as ::core::ffi::c_uint
        } else {
            return (VKD3D_SM4_ADDRESSING_RELATIVE | VKD3D_SM4_ADDRESSING_OFFSET)
                as ::core::ffi::c_uint
        }
    }
    return 0 as ::core::ffi::c_uint;
}
unsafe extern "C" fn sm4_encode_register(
    mut tpf: *const tpf_compiler,
    mut reg: *const vsir_operand,
    mut sm4_swizzle_type: vkd3d_sm4_swizzle_type,
    mut sm4_swizzle: uint32_t,
) -> uint32_t {
    let mut register_type_info: *const vkd3d_sm4_register_type_info = ::core::ptr::null::<
        vkd3d_sm4_register_type_info,
    >();
    let mut sm4_reg_type: uint32_t = 0;
    let mut sm4_reg_dim: uint32_t = 0;
    let mut token: uint32_t = 0 as uint32_t;
    register_type_info = get_info_from_vsir_register_type(
        &raw const (*tpf).lookup,
        (*reg).r#type,
    );
    if register_type_info.is_null() {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"sm4_encode_register\0".as_ptr() as *const ::core::ffi::c_char,
            b"Unhandled vkd3d-shader register type %#x.\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*reg).r#type.0) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        sm4_reg_type = vkd3d_sm4_register_type::VKD3D_SM4_RT_TEMP.0 as ::core::ffi::c_int
            as uint32_t;
        if sm4_swizzle_type.0 == vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_DEFAULT.0 {
            sm4_swizzle_type = vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_VEC4;
        }
    } else {
        sm4_reg_type = (*crate::required(register_type_info)).sm4_type.0 as uint32_t;
        if sm4_swizzle_type.0 == vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_DEFAULT.0 {
            sm4_swizzle_type = (*crate::required(register_type_info)).default_src_swizzle_type;
        }
    }
    sm4_reg_dim = sm4_dimension_from_vsir_dimension((*reg).dimension).0 as uint32_t;
    token |= sm4_reg_type << VKD3D_SM4_REGISTER_TYPE_SHIFT;
    token = (token as ::core::ffi::c_uint
        | (*reg).idx_count << VKD3D_SM4_REGISTER_ORDER_SHIFT) as uint32_t;
    token |= sm4_reg_dim << VKD3D_SM4_DIMENSION_SHIFT;
    if (*reg).idx_count > 0 as ::core::ffi::c_uint {
        token = (token as ::core::ffi::c_uint
            | sm4_get_index_addressing_from_reg(reg, 0 as ::core::ffi::c_uint)
                << VKD3D_SM4_ADDRESSING_SHIFT0) as uint32_t;
    }
    if (*reg).idx_count > 1 as ::core::ffi::c_uint {
        token = (token as ::core::ffi::c_uint
            | sm4_get_index_addressing_from_reg(reg, 1 as ::core::ffi::c_uint)
                << VKD3D_SM4_ADDRESSING_SHIFT1) as uint32_t;
    }
    if (*reg).idx_count > 2 as ::core::ffi::c_uint {
        token = (token as ::core::ffi::c_uint
            | sm4_get_index_addressing_from_reg(reg, 2 as ::core::ffi::c_uint)
                << VKD3D_SM4_ADDRESSING_SHIFT2) as uint32_t;
    }
    if sm4_reg_dim
        == vkd3d_sm4_dimension::VKD3D_SM4_DIMENSION_VEC4.0 as ::core::ffi::c_int
            as uint32_t
    {
        token |= (sm4_swizzle_type.0 as uint32_t) << VKD3D_SM4_SWIZZLE_TYPE_SHIFT;
        match sm4_swizzle_type {
            vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_NONE => {
                if !vsir_operand_is_constant(reg) {
                    if sm4_swizzle == 0 {
                        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
                        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                        vkd3d_debug_channel_printf(
                            vkd3d_dbg_channel_0,
                            VKD3D_DEBUG_ENV_NAME.as_ptr(),
                            vkd3d_dbg_class_0,
                            b"sm4_encode_register\0".as_ptr()
                                as *const ::core::ffi::c_char,
                            b"Failed assertion: %s\n\0".as_ptr()
                                as *const ::core::ffi::c_char,
                            [
                                crate::c2rust_stable_varargs::Slot {
                                    pointer: (b"sm4_swizzle\0".as_ptr()
                                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                                },
                            ]
                                .as_ptr(),
                        );
                    }
                    token = (token as ::core::ffi::c_uint
                        | (sm4_swizzle << VKD3D_SM4_WRITEMASK_SHIFT
                            & VKD3D_SM4_WRITEMASK_MASK as uint32_t)
                            as ::core::ffi::c_uint) as uint32_t;
                }
            }
            vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_VEC4 => {
                token = (token as ::core::ffi::c_uint
                    | (sm4_swizzle << VKD3D_SM4_SWIZZLE_SHIFT
                        & VKD3D_SM4_SWIZZLE_MASK as uint32_t) as ::core::ffi::c_uint)
                    as uint32_t;
            }
            vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_SCALAR => {
                token = (token as ::core::ffi::c_uint
                    | (sm4_swizzle << VKD3D_SM4_SCALAR_DIM_SHIFT
                        & VKD3D_SM4_SCALAR_DIM_MASK as uint32_t) as ::core::ffi::c_uint)
                    as uint32_t;
            }
            _ => {
                let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
                let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_1,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_1,
                    b"sm4_encode_register\0".as_ptr() as *const ::core::ffi::c_char,
                    b"%s:%u: Unreachable code reached.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (b"/source/libs/vkd3d-shader/tpf.c\0".as_ptr()
                                as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            integer: (3508 as ::core::ffi::c_int) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
                unreachable!();
            }
        }
    }
    return token;
}
unsafe extern "C" fn sm4_write_register_index(
    mut tpf: *const tpf_compiler,
    mut reg: *const vsir_operand,
    mut j: ::core::ffi::c_uint,
) {
    let mut addressing: ::core::ffi::c_uint = sm4_get_index_addressing_from_reg(reg, j);
    let mut idx: *const vsir_register_index = (&raw const (*reg).idx
        as *const vsir_register_index)
        .offset(j as isize);
    let mut buffer: *mut vkd3d_bytecode_buffer = (*tpf).buffer;
    let mut k: ::core::ffi::c_uint = 0;
    if addressing == 0
        || addressing & VKD3D_SM4_ADDRESSING_OFFSET as ::core::ffi::c_uint != 0
    {
        put_u32(buffer, (*idx).offset as uint32_t);
    }
    if addressing & VKD3D_SM4_ADDRESSING_RELATIVE as ::core::ffi::c_uint != 0 {
        let mut idx_src: *const vsir_src_operand = (*idx).rel_addr;
        let mut idx_src_token: uint32_t = 0;
        if idx_src.is_null() {
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"sm4_write_register_index\0".as_ptr() as *const ::core::ffi::c_char,
                b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (b"idx_src\0".as_ptr() as *const ::core::ffi::c_char)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
        if (*idx_src).modifiers.0 != 0 {
            let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel_0,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class_0,
                b"sm4_write_register_index\0".as_ptr() as *const ::core::ffi::c_char,
                b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (b"!idx_src->modifiers\0".as_ptr()
                            as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
        if !((*idx_src).reg.r#type.0 != vsir_register_type::VSIR_REGISTER_IMMCONST.0) {
            let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel_1,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class_1,
                b"sm4_write_register_index\0".as_ptr() as *const ::core::ffi::c_char,
                b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (b"idx_src->reg.type != VSIR_REGISTER_IMMCONST\0"
                            .as_ptr() as *const ::core::ffi::c_char)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
        idx_src_token = sm4_encode_register(
            tpf,
            &raw const (*idx_src).reg,
            vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_SCALAR,
            (*idx_src).swizzle,
        );
        put_u32(buffer, idx_src_token);
        k = 0 as ::core::ffi::c_uint;
        while k < (*idx_src).reg.idx_count {
            put_u32(buffer, (*idx_src).reg.idx[k as usize].offset as uint32_t);
            if !(*idx_src).reg.idx[k as usize].rel_addr.is_null() {
                let vkd3d_dbg_class_2: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
                let mut vkd3d_dbg_channel_2: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_2,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_2,
                    b"sm4_write_register_index\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (b"!idx_src->reg.idx[k].rel_addr\0".as_ptr()
                                as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
            }
            k = k.wrapping_add(1);
        }
    }
}
unsafe extern "C" fn sm4_write_dst_register(
    mut tpf: *const tpf_compiler,
    mut dst: *const vsir_dst_operand,
) {
    let mut buffer: *mut vkd3d_bytecode_buffer = (*tpf).buffer;
    let mut token: uint32_t = 0 as uint32_t;
    let mut j: ::core::ffi::c_uint = 0;
    token = sm4_encode_register(
        tpf,
        &raw const (*dst).reg,
        vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_NONE,
        (*dst).write_mask,
    );
    put_u32(buffer, token);
    j = 0 as ::core::ffi::c_uint;
    while j < (*dst).reg.idx_count {
        sm4_write_register_index(tpf, &raw const (*dst).reg, j);
        j = j.wrapping_add(1);
    }
}
unsafe extern "C" fn sm4_write_src_register(
    mut tpf: *mut tpf_compiler,
    mut src: *const vsir_src_operand,
) {
    let mut buffer: *mut vkd3d_bytecode_buffer = (*tpf).buffer;
    let mut token: uint32_t = 0 as uint32_t;
    let mut mod_token: uint32_t = 0 as uint32_t;
    let mut j: ::core::ffi::c_uint = 0;
    token = sm4_encode_register(
        tpf,
        &raw const (*src).reg,
        vkd3d_sm4_swizzle_type::VKD3D_SM4_SWIZZLE_DEFAULT,
        swizzle_to_sm4((*src).swizzle),
    );
    match (*src).modifiers {
        vkd3d_shader_src_modifier::VKD3DSPSM_NONE => {
            mod_token = vkd3d_sm4_register_modifier::VKD3D_SM4_REGISTER_MODIFIER_NONE.0
                as ::core::ffi::c_int as uint32_t;
        }
        vkd3d_shader_src_modifier::VKD3DSPSM_ABS => {
            mod_token = ((vkd3d_sm4_register_modifier::VKD3D_SM4_REGISTER_MODIFIER_ABS.0
                as ::core::ffi::c_int) << VKD3D_SM4_REGISTER_MODIFIER_SHIFT
                | vkd3d_sm4_extended_operand_type::VKD3D_SM4_EXTENDED_OPERAND_MODIFIER.0
                    as ::core::ffi::c_int) as uint32_t;
        }
        vkd3d_shader_src_modifier::VKD3DSPSM_NEG => {
            mod_token = ((vkd3d_sm4_register_modifier::VKD3D_SM4_REGISTER_MODIFIER_NEGATE
                .0 as ::core::ffi::c_int) << VKD3D_SM4_REGISTER_MODIFIER_SHIFT
                | vkd3d_sm4_extended_operand_type::VKD3D_SM4_EXTENDED_OPERAND_MODIFIER.0
                    as ::core::ffi::c_int) as uint32_t;
        }
        vkd3d_shader_src_modifier::VKD3DSPSM_ABSNEG => {
            mod_token = ((vkd3d_sm4_register_modifier::VKD3D_SM4_REGISTER_MODIFIER_ABS_NEGATE
                .0 as ::core::ffi::c_int) << VKD3D_SM4_REGISTER_MODIFIER_SHIFT
                | vkd3d_sm4_extended_operand_type::VKD3D_SM4_EXTENDED_OPERAND_MODIFIER.0
                    as ::core::ffi::c_int) as uint32_t;
        }
        _ => {
            tpf_compiler_error_(
                tpf,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_NOT_IMPLEMENTED,
                b"sm4_write_src_register\0".as_ptr() as *const ::core::ffi::c_char,
                b"Unhandled register modifier %#x.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*src).modifiers.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
    }
    if (*src).modifiers.0 != 0 {
        token = (token as ::core::ffi::c_uint | VKD3D_SM4_EXTENDED_OPERAND) as uint32_t;
        put_u32(buffer, token);
        put_u32(buffer, mod_token);
    } else {
        put_u32(buffer, token);
    }
    j = 0 as ::core::ffi::c_uint;
    while j < (*src).reg.idx_count {
        sm4_write_register_index(tpf, &raw const (*src).reg, j);
        j = j.wrapping_add(1);
    }
    if (*src).reg.r#type.0 == vsir_register_type::VSIR_REGISTER_IMMCONST.0 {
        put_u32(buffer, (*src).reg.u.immconst_u32[0usize]);
        if (*src).reg.dimension.0 == vsir_dimension::VSIR_DIMENSION_VEC4.0 {
            put_u32(buffer, (*src).reg.u.immconst_u32[1usize]);
            put_u32(buffer, (*src).reg.u.immconst_u32[2usize]);
            put_u32(buffer, (*src).reg.u.immconst_u32[3usize]);
        }
    }
}
unsafe extern "C" fn sm4_update_stat_counters(
    mut tpf: *const tpf_compiler,
    mut instr: *const sm4_instruction,
) {
    let mut shader_type: vkd3d_shader_type = (*(*tpf).program).shader_version.r#type;
    let mut stat_field: vkd3d_sm4_stat_field = vkd3d_sm4_stat_field::VKD3D_STAT_UNUSED;
    let mut opcode: uint32_t = 0;
    (*(*tpf).stat)
        .fields[vkd3d_sm4_stat_field::VKD3D_STAT_INSTR_COUNT.0 as ::core::ffi::c_int
        as usize] = (*(*tpf).stat)
        .fields[vkd3d_sm4_stat_field::VKD3D_STAT_INSTR_COUNT.0 as ::core::ffi::c_int
            as usize]
        .wrapping_add(1);
    opcode = ((*instr).opcode.0 & VKD3D_SM4_OPCODE_MASK as ::core::ffi::c_uint)
        as uint32_t;
    stat_field = get_stat_field_from_sm4_opcode(
        &raw const (*tpf).lookup,
        vkd3d_sm4_opcode(opcode as ::core::ffi::c_uint),
    );
    match opcode {
        104 => {
            (*(*tpf).stat).fields[stat_field.0 as usize] = if (*(*tpf).stat)
                .fields[stat_field.0 as usize] >= (*instr).idx[0usize]
            {
                (*(*tpf).stat).fields[stat_field.0 as usize]
            } else {
                (*instr).idx[0usize]
            };
        }
        92 | 93 => {
            (*(*tpf).stat).fields[stat_field.0 as usize] = (((*instr).opcode.0
                & VKD3D_SM4_PRIMITIVE_TYPE_MASK) >> VKD3D_SM4_PRIMITIVE_TYPE_SHIFT)
                as uint32_t;
        }
        94 | 206 => {
            (*(*tpf).stat).fields[stat_field.0 as usize] = (*instr).idx[0usize];
        }
        149 | 150 | 151 => {
            (*(*tpf).stat).fields[stat_field.0 as usize] = (((*instr).opcode.0
                & VKD3D_SM5_TESSELLATOR_MASK) >> VKD3D_SM5_TESSELLATOR_SHIFT)
                as uint32_t;
        }
        147 | 148 => {
            if shader_type.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_HULL.0
                && opcode
                    == vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_OUTPUT_CONTROL_POINT_COUNT.0
                        as ::core::ffi::c_int as uint32_t
                || shader_type.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_DOMAIN.0
                    && opcode
                        == vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_INPUT_CONTROL_POINT_COUNT.0
                            as ::core::ffi::c_int as uint32_t
            {
                (*(*tpf).stat).fields[stat_field.0 as usize] = (((*instr).opcode.0
                    & VKD3D_SM5_CONTROL_POINT_COUNT_MASK)
                    >> VKD3D_SM5_CONTROL_POINT_COUNT_SHIFT) as uint32_t;
            }
        }
        _ => {
            (*(*tpf).stat).fields[stat_field.0 as usize] = (*(*tpf).stat)
                .fields[stat_field.0 as usize]
                .wrapping_add(1);
        }
    };
}
unsafe extern "C" fn write_sm4_instruction(
    mut tpf: *mut tpf_compiler,
    mut instr: *const sm4_instruction,
) {
    let mut token: uint32_t = (*instr).opcode.0 as uint32_t | (*instr).extra_bits;
    let mut buffer: *mut vkd3d_bytecode_buffer = (*tpf).buffer;
    let mut size: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut j: ::core::ffi::c_uint = 0;
    let mut token_position: size_t = 0;
    if (*instr).modifier_count > 0 as ::core::ffi::c_uint {
        token = (token as ::core::ffi::c_uint | VKD3D_SM4_INSTRUCTION_MODIFIER)
            as uint32_t;
    }
    token_position = put_u32(buffer, 0 as uint32_t);
    i = 0 as ::core::ffi::c_uint;
    while i < (*instr).modifier_count {
        let mut modifier_token: uint32_t = sm4_encode_instruction_modifier(
            (&raw const (*instr).modifiers as *const sm4_instruction_modifier)
                .offset(i as isize),
        );
        if (*instr).modifier_count > i.wrapping_add(1 as ::core::ffi::c_uint) {
            modifier_token = (modifier_token as ::core::ffi::c_uint
                | VKD3D_SM4_INSTRUCTION_MODIFIER) as uint32_t;
        }
        put_u32(buffer, modifier_token);
        i = i.wrapping_add(1);
    }
    i = 0 as ::core::ffi::c_uint;
    while i < (*instr).dst_count {
        sm4_write_dst_register(
            tpf,
            (&raw const (*instr).dsts as *const vsir_dst_operand).offset(i as isize),
        );
        i = i.wrapping_add(1);
    }
    i = 0 as ::core::ffi::c_uint;
    while i < (*instr).src_count {
        sm4_write_src_register(
            tpf,
            (&raw const (*instr).srcs as *const vsir_src_operand).offset(i as isize),
        );
        i = i.wrapping_add(1);
    }
    if (*instr).byte_stride != 0 {
        put_u32(buffer, (*instr).byte_stride as uint32_t);
    }
    j = 0 as ::core::ffi::c_uint;
    while j < (*instr).idx_count {
        put_u32(buffer, (*instr).idx[j as usize]);
        j = j.wrapping_add(1);
    }
    size = bytecode_get_size(buffer)
        .wrapping_sub(token_position)
        .wrapping_div(::core::mem::size_of::<uint32_t>()) as ::core::ffi::c_uint;
    token = (token as ::core::ffi::c_uint | size << VKD3D_SM4_INSTRUCTION_LENGTH_SHIFT)
        as uint32_t;
    set_u32(buffer, token_position, token);
    sm4_update_stat_counters(tpf, instr);
}
unsafe extern "C" fn tpf_dcl_constant_buffer(
    mut tpf: *mut tpf_compiler,
    mut ins: *const vkd3d_shader_instruction,
) {
    let mut cb: *const vkd3d_shader_constant_buffer = &raw const (*ins).declaration.cb;
    let mut size: size_t = ((*cb)
        .size
        .wrapping_div(VKD3D_VEC4_SIZE as ::core::ffi::c_uint) as size_t)
        .wrapping_div(::core::mem::size_of::<::core::ffi::c_float>());
    let mut instr: sm4_instruction = sm4_instruction {
        opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_CONSTANT_BUFFER,
        extra_bits: 0,
        modifiers: [sm4_instruction_modifier {
            r#type: vkd3d_sm4_instruction_modifier(0),
            u: C2Rust_Unnamed_6 {
                aoffimmi: C2Rust_Unnamed_7 {
                    u: 0,
                    v: 0,
                    w: 0,
                },
            },
        }; 1],
        modifier_count: 0,
        dsts: [vsir_dst_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            write_mask: 0,
            modifiers: 0,
            shift: 0,
        }; 2],
        dst_count: 0,
        srcs: [
            (*cb).src,
            vsir_src_operand {
                reg: vsir_operand {
                    r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                    precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                    non_uniform: false,
                    data_type: vsir_data_type::VSIR_DATA_BOOL,
                    idx: [vsir_register_index {
                        rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                        offset: 0,
                        is_in_bounds: false,
                    }; 3],
                    idx_count: 0,
                    dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                    alignment: 0,
                    u: vsir_immediate_constant {
                        immconst_u32: [0; 4],
                    },
                },
                swizzle: 0,
                modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
                owner_index: 0,
            },
            vsir_src_operand {
                reg: vsir_operand {
                    r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                    precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                    non_uniform: false,
                    data_type: vsir_data_type::VSIR_DATA_BOOL,
                    idx: [vsir_register_index {
                        rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                        offset: 0,
                        is_in_bounds: false,
                    }; 3],
                    idx_count: 0,
                    dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                    alignment: 0,
                    u: vsir_immediate_constant {
                        immconst_u32: [0; 4],
                    },
                },
                swizzle: 0,
                modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
                owner_index: 0,
            },
            vsir_src_operand {
                reg: vsir_operand {
                    r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                    precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                    non_uniform: false,
                    data_type: vsir_data_type::VSIR_DATA_BOOL,
                    idx: [vsir_register_index {
                        rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                        offset: 0,
                        is_in_bounds: false,
                    }; 3],
                    idx_count: 0,
                    dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                    alignment: 0,
                    u: vsir_immediate_constant {
                        immconst_u32: [0; 4],
                    },
                },
                swizzle: 0,
                modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
                owner_index: 0,
            },
            vsir_src_operand {
                reg: vsir_operand {
                    r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                    precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                    non_uniform: false,
                    data_type: vsir_data_type::VSIR_DATA_BOOL,
                    idx: [vsir_register_index {
                        rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                        offset: 0,
                        is_in_bounds: false,
                    }; 3],
                    idx_count: 0,
                    dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                    alignment: 0,
                    u: vsir_immediate_constant {
                        immconst_u32: [0; 4],
                    },
                },
                swizzle: 0,
                modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
                owner_index: 0,
            },
        ],
        src_count: 1 as ::core::ffi::c_uint,
        byte_stride: 0,
        idx: [0; 3],
        idx_count: 0,
        idx_srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 7],
        idx_src_count: 0,
    };
    if vkd3d_shader_ver_ge(
        &raw mut (*(*tpf).program).shader_version,
        5 as ::core::ffi::c_uint,
        1 as ::core::ffi::c_uint,
    ) {
        instr.srcs[0usize].reg.idx[0usize].offset = (*cb).src.reg.idx[0usize].offset;
        instr.srcs[0usize].reg.idx[1usize].offset = (*cb).range.first;
        instr.srcs[0usize].reg.idx[2usize].offset = (*cb).range.last;
        instr.srcs[0usize].reg.idx_count = 3 as ::core::ffi::c_uint;
        instr.idx[0usize] = size as uint32_t;
        instr.idx[1usize] = (*cb).range.space as uint32_t;
        instr.idx_count = 2 as ::core::ffi::c_uint;
    } else {
        instr.srcs[0usize].reg.idx[0usize].offset = (*cb).range.first;
        instr.srcs[0usize].reg.idx[1usize].offset = size as ::core::ffi::c_uint;
        instr.srcs[0usize].reg.idx_count = 2 as ::core::ffi::c_uint;
    }
    if (*ins).flags & VKD3DSI_INDEXED_DYNAMIC as uint32_t != 0 {
        instr.extra_bits = (instr.extra_bits as ::core::ffi::c_uint
            | VKD3D_SM4_INDEX_TYPE_MASK) as uint32_t;
    }
    write_sm4_instruction(tpf, &raw mut instr);
}
unsafe extern "C" fn tpf_dcl_temps(
    mut tpf: *mut tpf_compiler,
    mut count: ::core::ffi::c_uint,
) {
    let mut instr: sm4_instruction = sm4_instruction {
        opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_TEMPS,
        extra_bits: 0,
        modifiers: [sm4_instruction_modifier {
            r#type: vkd3d_sm4_instruction_modifier(0),
            u: C2Rust_Unnamed_6 {
                aoffimmi: C2Rust_Unnamed_7 {
                    u: 0,
                    v: 0,
                    w: 0,
                },
            },
        }; 1],
        modifier_count: 0,
        dsts: [vsir_dst_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            write_mask: 0,
            modifiers: 0,
            shift: 0,
        }; 2],
        dst_count: 0,
        srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 5],
        src_count: 0,
        byte_stride: 0,
        idx: [count as uint32_t, 0, 0],
        idx_count: 1 as ::core::ffi::c_uint,
        idx_srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 7],
        idx_src_count: 0,
    };
    write_sm4_instruction(tpf, &raw mut instr);
}
unsafe extern "C" fn tpf_dcl_indexable_temp(
    mut tpf: *mut tpf_compiler,
    mut temp: *const vkd3d_shader_indexable_temp,
) {
    let mut instr: sm4_instruction = sm4_instruction {
        opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_INDEXABLE_TEMP,
        extra_bits: 0,
        modifiers: [sm4_instruction_modifier {
            r#type: vkd3d_sm4_instruction_modifier(0),
            u: C2Rust_Unnamed_6 {
                aoffimmi: C2Rust_Unnamed_7 {
                    u: 0,
                    v: 0,
                    w: 0,
                },
            },
        }; 1],
        modifier_count: 0,
        dsts: [vsir_dst_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            write_mask: 0,
            modifiers: 0,
            shift: 0,
        }; 2],
        dst_count: 0,
        srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 5],
        src_count: 0,
        byte_stride: 0,
        idx: [
            (*temp).register_idx as uint32_t,
            (*temp).register_size as uint32_t,
            (*temp).component_count as uint32_t,
        ],
        idx_count: 3 as ::core::ffi::c_uint,
        idx_srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 7],
        idx_src_count: 0,
    };
    write_sm4_instruction(tpf, &raw mut instr);
}
unsafe extern "C" fn tpf_dcl_semantic(
    mut tpf: *mut tpf_compiler,
    mut opcode: vkd3d_sm4_opcode,
    mut dst: *const vsir_dst_operand,
    mut interpolation_flags: uint32_t,
) {
    let mut instr: sm4_instruction = sm4_instruction {
        opcode: opcode,
        extra_bits: interpolation_flags << VKD3D_SM4_INTERPOLATION_MODE_SHIFT,
        modifiers: [sm4_instruction_modifier {
            r#type: vkd3d_sm4_instruction_modifier(0),
            u: C2Rust_Unnamed_6 {
                aoffimmi: C2Rust_Unnamed_7 {
                    u: 0,
                    v: 0,
                    w: 0,
                },
            },
        }; 1],
        modifier_count: 0,
        dsts: [
            *dst,
            vsir_dst_operand {
                reg: vsir_operand {
                    r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                    precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                    non_uniform: false,
                    data_type: vsir_data_type::VSIR_DATA_BOOL,
                    idx: [vsir_register_index {
                        rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                        offset: 0,
                        is_in_bounds: false,
                    }; 3],
                    idx_count: 0,
                    dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                    alignment: 0,
                    u: vsir_immediate_constant {
                        immconst_u32: [0; 4],
                    },
                },
                write_mask: 0,
                modifiers: 0,
                shift: 0,
            },
        ],
        dst_count: 1 as ::core::ffi::c_uint,
        srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 5],
        src_count: 0,
        byte_stride: 0,
        idx: [0; 3],
        idx_count: 0,
        idx_srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 7],
        idx_src_count: 0,
    };
    write_sm4_instruction(tpf, &raw mut instr);
}
unsafe extern "C" fn tpf_dcl_siv_semantic(
    mut tpf: *mut tpf_compiler,
    mut opcode: vkd3d_sm4_opcode,
    mut semantic: *const vkd3d_shader_register_semantic,
    mut interpolation_flags: uint32_t,
) {
    let mut instr: sm4_instruction = sm4_instruction {
        opcode: opcode,
        extra_bits: interpolation_flags << VKD3D_SM4_INTERPOLATION_MODE_SHIFT,
        modifiers: [sm4_instruction_modifier {
            r#type: vkd3d_sm4_instruction_modifier(0),
            u: C2Rust_Unnamed_6 {
                aoffimmi: C2Rust_Unnamed_7 {
                    u: 0,
                    v: 0,
                    w: 0,
                },
            },
        }; 1],
        modifier_count: 0,
        dsts: [
            (*semantic).reg,
            vsir_dst_operand {
                reg: vsir_operand {
                    r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                    precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                    non_uniform: false,
                    data_type: vsir_data_type::VSIR_DATA_BOOL,
                    idx: [vsir_register_index {
                        rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                        offset: 0,
                        is_in_bounds: false,
                    }; 3],
                    idx_count: 0,
                    dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                    alignment: 0,
                    u: vsir_immediate_constant {
                        immconst_u32: [0; 4],
                    },
                },
                write_mask: 0,
                modifiers: 0,
                shift: 0,
            },
        ],
        dst_count: 1 as ::core::ffi::c_uint,
        srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 5],
        src_count: 0,
        byte_stride: 0,
        idx: [(*semantic).sysval_semantic.0 as uint32_t, 0, 0],
        idx_count: 1 as ::core::ffi::c_uint,
        idx_srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 7],
        idx_src_count: 0,
    };
    write_sm4_instruction(tpf, &raw mut instr);
}
unsafe extern "C" fn tpf_dcl_thread_group(
    mut tpf: *mut tpf_compiler,
    mut group_size: *const vsir_thread_group_size,
) {
    let mut instr: sm4_instruction = sm4_instruction {
        opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_THREAD_GROUP,
        extra_bits: 0,
        modifiers: [sm4_instruction_modifier {
            r#type: vkd3d_sm4_instruction_modifier(0),
            u: C2Rust_Unnamed_6 {
                aoffimmi: C2Rust_Unnamed_7 {
                    u: 0,
                    v: 0,
                    w: 0,
                },
            },
        }; 1],
        modifier_count: 0,
        dsts: [vsir_dst_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            write_mask: 0,
            modifiers: 0,
            shift: 0,
        }; 2],
        dst_count: 0,
        srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 5],
        src_count: 0,
        byte_stride: 0,
        idx: [
            (*group_size).x as uint32_t,
            (*group_size).y as uint32_t,
            (*group_size).z as uint32_t,
        ],
        idx_count: 3 as ::core::ffi::c_uint,
        idx_srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 7],
        idx_src_count: 0,
    };
    write_sm4_instruction(tpf, &raw mut instr);
}
unsafe extern "C" fn tpf_dcl_sampler(
    mut tpf: *mut tpf_compiler,
    mut ins: *const vkd3d_shader_instruction,
) {
    let mut sampler: *const vkd3d_shader_sampler = &raw const (*ins).declaration.sampler;
    let mut instr: sm4_instruction = sm4_instruction {
        opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_SAMPLER,
        extra_bits: (*ins).flags << VKD3D_SM4_SAMPLER_MODE_SHIFT,
        modifiers: [sm4_instruction_modifier {
            r#type: vkd3d_sm4_instruction_modifier(0),
            u: C2Rust_Unnamed_6 {
                aoffimmi: C2Rust_Unnamed_7 {
                    u: 0,
                    v: 0,
                    w: 0,
                },
            },
        }; 1],
        modifier_count: 0,
        dsts: [
            vsir_dst_operand {
                reg: vsir_operand {
                    r#type: vsir_register_type::VSIR_REGISTER_SAMPLER,
                    precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                    non_uniform: false,
                    data_type: vsir_data_type::VSIR_DATA_BOOL,
                    idx: [vsir_register_index {
                        rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                        offset: 0,
                        is_in_bounds: false,
                    }; 3],
                    idx_count: 0,
                    dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                    alignment: 0,
                    u: vsir_immediate_constant {
                        immconst_u32: [0; 4],
                    },
                },
                write_mask: 0,
                modifiers: 0,
                shift: 0,
            },
            vsir_dst_operand {
                reg: vsir_operand {
                    r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                    precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                    non_uniform: false,
                    data_type: vsir_data_type::VSIR_DATA_BOOL,
                    idx: [vsir_register_index {
                        rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                        offset: 0,
                        is_in_bounds: false,
                    }; 3],
                    idx_count: 0,
                    dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                    alignment: 0,
                    u: vsir_immediate_constant {
                        immconst_u32: [0; 4],
                    },
                },
                write_mask: 0,
                modifiers: 0,
                shift: 0,
            },
        ],
        dst_count: 1 as ::core::ffi::c_uint,
        srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 5],
        src_count: 0,
        byte_stride: 0,
        idx: [0; 3],
        idx_count: 0,
        idx_srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 7],
        idx_src_count: 0,
    };
    if vkd3d_shader_ver_ge(
        &raw mut (*(*tpf).program).shader_version,
        5 as ::core::ffi::c_uint,
        1 as ::core::ffi::c_uint,
    ) {
        instr.dsts[0usize].reg.idx[0usize].offset = (*sampler)
            .src
            .reg
            .idx[0usize]
            .offset;
        instr.dsts[0usize].reg.idx[1usize].offset = (*sampler).range.first;
        instr.dsts[0usize].reg.idx[2usize].offset = (*sampler).range.last;
        instr.dsts[0usize].reg.idx_count = 3 as ::core::ffi::c_uint;
        instr.idx[0usize] = (*ins).declaration.sampler.range.space as uint32_t;
        instr.idx_count = 1 as ::core::ffi::c_uint;
    } else {
        instr.dsts[0usize].reg.idx[0usize].offset = (*sampler).range.first;
        instr.dsts[0usize].reg.idx_count = 1 as ::core::ffi::c_uint;
    }
    write_sm4_instruction(tpf, &raw mut instr);
}
unsafe extern "C" fn pack_resource_data_type(
    mut resource_data_type: *const vsir_data_type,
) -> uint32_t {
    let mut i: ::core::ffi::c_uint = 0;
    let mut k: ::core::ffi::c_uint = 0;
    let mut r#type: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    k = 0 as ::core::ffi::c_uint;
    while k < 4 as ::core::ffi::c_uint {
        i = ::core::mem::size_of::<[vsir_data_type; 10]>()
            .wrapping_div(::core::mem::size_of::<vsir_data_type>())
            .wrapping_sub(1usize) as ::core::ffi::c_uint;
        while (i as usize)
            < ::core::mem::size_of::<[vsir_data_type; 10]>()
                .wrapping_div(::core::mem::size_of::<vsir_data_type>())
        {
            if (*resource_data_type.offset(k as isize)).0
                == data_type_table[i as usize].0
            {
                r#type |= i << (4 as ::core::ffi::c_uint).wrapping_mul(k);
                break;
            } else {
                i = i.wrapping_sub(1);
            }
        }
        k = k.wrapping_add(1);
    }
    return r#type as uint32_t;
}
unsafe extern "C" fn tpf_dcl_texture(
    mut tpf: *mut tpf_compiler,
    mut ins: *const vkd3d_shader_instruction,
) {
    let mut version: *const vkd3d_shader_version = &raw mut (*(*tpf).program)
        .shader_version;
    let mut resource: *const vkd3d_shader_resource = ::core::ptr::null::<
        vkd3d_shader_resource,
    >();
    let mut info: *const vkd3d_sm4_opcode_info = ::core::ptr::null::<
        vkd3d_sm4_opcode_info,
    >();
    let mut instr: sm4_instruction = sm4_instruction {
        opcode: vkd3d_sm4_opcode(0 as ::core::ffi::c_int as ::core::ffi::c_uint),
        extra_bits: 0,
        modifiers: [sm4_instruction_modifier {
            r#type: vkd3d_sm4_instruction_modifier(0),
            u: C2Rust_Unnamed_6 {
                aoffimmi: C2Rust_Unnamed_7 {
                    u: 0,
                    v: 0,
                    w: 0,
                },
            },
        }; 1],
        modifier_count: 0,
        dsts: [vsir_dst_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            write_mask: 0,
            modifiers: 0,
            shift: 0,
        }; 2],
        dst_count: 0,
        srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 5],
        src_count: 0,
        byte_stride: 0,
        idx: [0; 3],
        idx_count: 0,
        idx_srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 7],
        idx_src_count: 0,
    };
    let mut uav: bool = false;
    info = get_info_from_vsir_opcode(&raw mut (*tpf).lookup, (*ins).opcode);
    if info.is_null() {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"tpf_dcl_texture\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"info\0".as_ptr() as *const ::core::ffi::c_char)
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    uav = (*ins).opcode.0 == vkd3d_shader_opcode::VSIR_OP_DCL_UAV_TYPED.0
        || (*ins).opcode.0 == vkd3d_shader_opcode::VSIR_OP_DCL_UAV_RAW.0
        || (*ins).opcode.0 == vkd3d_shader_opcode::VSIR_OP_DCL_UAV_STRUCTURED.0;
    instr.opcode = (*crate::required(info)).opcode;
    if (*ins).opcode.0 == vkd3d_shader_opcode::VSIR_OP_DCL.0
        || (*ins).opcode.0 == vkd3d_shader_opcode::VSIR_OP_DCL_UAV_TYPED.0
    {
        let mut resource_type: vkd3d_sm4_resource_type = sm4_resource_dimension(
            (*ins).declaration.semantic.resource_type,
        );
        instr.idx[0usize] = pack_resource_data_type(
            &raw const (*ins).declaration.semantic.resource_data_type
                as *const vsir_data_type,
        );
        instr.idx_count = 1 as ::core::ffi::c_uint;
        instr.extra_bits = (instr.extra_bits as ::core::ffi::c_uint
            | resource_type.0 << VKD3D_SM4_RESOURCE_TYPE_SHIFT) as uint32_t;
        instr.extra_bits = (instr.extra_bits as ::core::ffi::c_uint
            | (*ins).declaration.semantic.sample_count
                << VKD3D_SM4_RESOURCE_SAMPLE_COUNT_SHIFT) as uint32_t;
        resource = &raw const (*ins).declaration.semantic.resource;
    } else if (*ins).opcode.0 == vkd3d_shader_opcode::VSIR_OP_DCL_RESOURCE_RAW.0
        || (*ins).opcode.0 == vkd3d_shader_opcode::VSIR_OP_DCL_UAV_RAW.0
    {
        resource = &raw const (*ins).declaration.raw_resource.resource;
    } else {
        instr.byte_stride = (*ins).declaration.structured_resource.byte_stride;
        resource = &raw const (*ins).declaration.structured_resource.resource;
    }
    instr.dsts[0usize] = (*resource).reg;
    instr.dst_count = 1 as ::core::ffi::c_uint;
    if vkd3d_shader_ver_ge(version, 5 as ::core::ffi::c_uint, 1 as ::core::ffi::c_uint) {
        instr.dsts[0usize].reg.idx[0usize].offset = (*resource)
            .reg
            .reg
            .idx[0usize]
            .offset;
        instr.dsts[0usize].reg.idx[1usize].offset = (*resource).range.first;
        instr.dsts[0usize].reg.idx[2usize].offset = (*resource).range.last;
        instr.dsts[0usize].reg.idx_count = 3 as ::core::ffi::c_uint;
        let c2rust_fresh29 = instr.idx_count;
        instr.idx_count = instr.idx_count.wrapping_add(1);
        instr.idx[c2rust_fresh29 as usize] = (*resource).range.space as uint32_t;
    } else {
        instr.dsts[0usize].reg.idx[0usize].offset = (*resource).range.first;
        instr.dsts[0usize].reg.idx_count = 1 as ::core::ffi::c_uint;
    }
    if uav {
        instr.extra_bits |= (*ins).flags << VKD3D_SM5_UAV_FLAGS_SHIFT;
    }
    write_sm4_instruction(tpf, &raw mut instr);
}
unsafe extern "C" fn tpf_dcl_tgsm_raw(
    mut tpf: *mut tpf_compiler,
    mut ins: *const vkd3d_shader_instruction,
) {
    let mut tgsm: *const vkd3d_shader_tgsm_raw = &raw const (*ins).declaration.tgsm_raw;
    let mut instr: sm4_instruction = sm4_instruction {
        opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_TGSM_RAW,
        extra_bits: 0,
        modifiers: [sm4_instruction_modifier {
            r#type: vkd3d_sm4_instruction_modifier(0),
            u: C2Rust_Unnamed_6 {
                aoffimmi: C2Rust_Unnamed_7 {
                    u: 0,
                    v: 0,
                    w: 0,
                },
            },
        }; 1],
        modifier_count: 0,
        dsts: [
            (*tgsm).reg,
            vsir_dst_operand {
                reg: vsir_operand {
                    r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                    precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                    non_uniform: false,
                    data_type: vsir_data_type::VSIR_DATA_BOOL,
                    idx: [vsir_register_index {
                        rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                        offset: 0,
                        is_in_bounds: false,
                    }; 3],
                    idx_count: 0,
                    dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                    alignment: 0,
                    u: vsir_immediate_constant {
                        immconst_u32: [0; 4],
                    },
                },
                write_mask: 0,
                modifiers: 0,
                shift: 0,
            },
        ],
        dst_count: 1 as ::core::ffi::c_uint,
        srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 5],
        src_count: 0,
        byte_stride: 0,
        idx: [(*tgsm).byte_count as uint32_t, 0, 0],
        idx_count: 1 as ::core::ffi::c_uint,
        idx_srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 7],
        idx_src_count: 0,
    };
    write_sm4_instruction(tpf, &raw mut instr);
}
unsafe extern "C" fn tpf_dcl_tgsm_structured(
    mut tpf: *mut tpf_compiler,
    mut ins: *const vkd3d_shader_instruction,
) {
    let mut tgsm: *const vkd3d_shader_tgsm_structured = &raw const (*ins)
        .declaration
        .tgsm_structured;
    let mut instr: sm4_instruction = sm4_instruction {
        opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_TGSM_STRUCTURED,
        extra_bits: 0,
        modifiers: [sm4_instruction_modifier {
            r#type: vkd3d_sm4_instruction_modifier(0),
            u: C2Rust_Unnamed_6 {
                aoffimmi: C2Rust_Unnamed_7 {
                    u: 0,
                    v: 0,
                    w: 0,
                },
            },
        }; 1],
        modifier_count: 0,
        dsts: [
            (*tgsm).reg,
            vsir_dst_operand {
                reg: vsir_operand {
                    r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                    precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                    non_uniform: false,
                    data_type: vsir_data_type::VSIR_DATA_BOOL,
                    idx: [vsir_register_index {
                        rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                        offset: 0,
                        is_in_bounds: false,
                    }; 3],
                    idx_count: 0,
                    dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                    alignment: 0,
                    u: vsir_immediate_constant {
                        immconst_u32: [0; 4],
                    },
                },
                write_mask: 0,
                modifiers: 0,
                shift: 0,
            },
        ],
        dst_count: 1 as ::core::ffi::c_uint,
        srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 5],
        src_count: 0,
        byte_stride: 0,
        idx: [(*tgsm).byte_stride as uint32_t, (*tgsm).structure_count as uint32_t, 0],
        idx_count: 2 as ::core::ffi::c_uint,
        idx_srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 7],
        idx_src_count: 0,
    };
    write_sm4_instruction(tpf, &raw mut instr);
}
unsafe extern "C" fn write_sm4_dcl_global_flags(
    mut tpf: *mut tpf_compiler,
    mut flags: uint32_t,
) {
    let mut instr: sm4_instruction = sm4_instruction {
        opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_GLOBAL_FLAGS,
        extra_bits: flags << VKD3D_SM4_GLOBAL_FLAGS_SHIFT
            & VKD3D_SM4_GLOBAL_FLAGS_MASK as uint32_t,
        modifiers: [sm4_instruction_modifier {
            r#type: vkd3d_sm4_instruction_modifier(0),
            u: C2Rust_Unnamed_6 {
                aoffimmi: C2Rust_Unnamed_7 {
                    u: 0,
                    v: 0,
                    w: 0,
                },
            },
        }; 1],
        modifier_count: 0,
        dsts: [vsir_dst_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            write_mask: 0,
            modifiers: 0,
            shift: 0,
        }; 2],
        dst_count: 0,
        srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 5],
        src_count: 0,
        byte_stride: 0,
        idx: [0; 3],
        idx_count: 0,
        idx_srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 7],
        idx_src_count: 0,
    };
    write_sm4_instruction(tpf, &raw mut instr);
}
unsafe extern "C" fn tpf_write_hs_decls(mut tpf: *mut tpf_compiler) {
    let mut instr: sm4_instruction = sm4_instruction {
        opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_HS_DECLS,
        extra_bits: 0,
        modifiers: [sm4_instruction_modifier {
            r#type: vkd3d_sm4_instruction_modifier(0),
            u: C2Rust_Unnamed_6 {
                aoffimmi: C2Rust_Unnamed_7 {
                    u: 0,
                    v: 0,
                    w: 0,
                },
            },
        }; 1],
        modifier_count: 0,
        dsts: [vsir_dst_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            write_mask: 0,
            modifiers: 0,
            shift: 0,
        }; 2],
        dst_count: 0,
        srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 5],
        src_count: 0,
        byte_stride: 0,
        idx: [0; 3],
        idx_count: 0,
        idx_srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 7],
        idx_src_count: 0,
    };
    write_sm4_instruction(tpf, &raw mut instr);
}
unsafe extern "C" fn tpf_write_dcl_input_control_point_count(
    mut tpf: *mut tpf_compiler,
    count: uint32_t,
) {
    let mut instr: sm4_instruction = sm4_instruction {
        opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_INPUT_CONTROL_POINT_COUNT,
        extra_bits: count << VKD3D_SM5_CONTROL_POINT_COUNT_SHIFT,
        modifiers: [sm4_instruction_modifier {
            r#type: vkd3d_sm4_instruction_modifier(0),
            u: C2Rust_Unnamed_6 {
                aoffimmi: C2Rust_Unnamed_7 {
                    u: 0,
                    v: 0,
                    w: 0,
                },
            },
        }; 1],
        modifier_count: 0,
        dsts: [vsir_dst_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            write_mask: 0,
            modifiers: 0,
            shift: 0,
        }; 2],
        dst_count: 0,
        srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 5],
        src_count: 0,
        byte_stride: 0,
        idx: [0; 3],
        idx_count: 0,
        idx_srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 7],
        idx_src_count: 0,
    };
    write_sm4_instruction(tpf, &raw mut instr);
}
unsafe extern "C" fn tpf_write_dcl_output_control_point_count(
    mut tpf: *mut tpf_compiler,
    count: uint32_t,
) {
    let mut instr: sm4_instruction = sm4_instruction {
        opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_OUTPUT_CONTROL_POINT_COUNT,
        extra_bits: count << VKD3D_SM5_CONTROL_POINT_COUNT_SHIFT,
        modifiers: [sm4_instruction_modifier {
            r#type: vkd3d_sm4_instruction_modifier(0),
            u: C2Rust_Unnamed_6 {
                aoffimmi: C2Rust_Unnamed_7 {
                    u: 0,
                    v: 0,
                    w: 0,
                },
            },
        }; 1],
        modifier_count: 0,
        dsts: [vsir_dst_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            write_mask: 0,
            modifiers: 0,
            shift: 0,
        }; 2],
        dst_count: 0,
        srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 5],
        src_count: 0,
        byte_stride: 0,
        idx: [0; 3],
        idx_count: 0,
        idx_srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 7],
        idx_src_count: 0,
    };
    write_sm4_instruction(tpf, &raw mut instr);
}
unsafe extern "C" fn tpf_write_dcl_tessellator_domain(
    mut tpf: *mut tpf_compiler,
    mut domain: vkd3d_tessellator_domain,
) {
    let mut instr: sm4_instruction = sm4_instruction {
        opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_TESSELLATOR_DOMAIN,
        extra_bits: (domain.0 as uint32_t) << VKD3D_SM5_TESSELLATOR_SHIFT,
        modifiers: [sm4_instruction_modifier {
            r#type: vkd3d_sm4_instruction_modifier(0),
            u: C2Rust_Unnamed_6 {
                aoffimmi: C2Rust_Unnamed_7 {
                    u: 0,
                    v: 0,
                    w: 0,
                },
            },
        }; 1],
        modifier_count: 0,
        dsts: [vsir_dst_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            write_mask: 0,
            modifiers: 0,
            shift: 0,
        }; 2],
        dst_count: 0,
        srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 5],
        src_count: 0,
        byte_stride: 0,
        idx: [0; 3],
        idx_count: 0,
        idx_srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 7],
        idx_src_count: 0,
    };
    write_sm4_instruction(tpf, &raw mut instr);
}
unsafe extern "C" fn tpf_write_dcl_tessellator_partitioning(
    mut tpf: *mut tpf_compiler,
    mut partitioning: vkd3d_shader_tessellator_partitioning,
) {
    let mut instr: sm4_instruction = sm4_instruction {
        opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_TESSELLATOR_PARTITIONING,
        extra_bits: (partitioning.0 as uint32_t) << VKD3D_SM5_TESSELLATOR_SHIFT,
        modifiers: [sm4_instruction_modifier {
            r#type: vkd3d_sm4_instruction_modifier(0),
            u: C2Rust_Unnamed_6 {
                aoffimmi: C2Rust_Unnamed_7 {
                    u: 0,
                    v: 0,
                    w: 0,
                },
            },
        }; 1],
        modifier_count: 0,
        dsts: [vsir_dst_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            write_mask: 0,
            modifiers: 0,
            shift: 0,
        }; 2],
        dst_count: 0,
        srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 5],
        src_count: 0,
        byte_stride: 0,
        idx: [0; 3],
        idx_count: 0,
        idx_srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 7],
        idx_src_count: 0,
    };
    write_sm4_instruction(tpf, &raw mut instr);
}
unsafe extern "C" fn tpf_write_dcl_tessellator_output_primitive(
    mut tpf: *mut tpf_compiler,
    mut output_primitive: vkd3d_shader_tessellator_output_primitive,
) {
    let mut instr: sm4_instruction = sm4_instruction {
        opcode: vkd3d_sm4_opcode::VKD3D_SM5_OP_DCL_TESSELLATOR_OUTPUT_PRIMITIVE,
        extra_bits: (output_primitive.0 as uint32_t) << VKD3D_SM5_TESSELLATOR_SHIFT,
        modifiers: [sm4_instruction_modifier {
            r#type: vkd3d_sm4_instruction_modifier(0),
            u: C2Rust_Unnamed_6 {
                aoffimmi: C2Rust_Unnamed_7 {
                    u: 0,
                    v: 0,
                    w: 0,
                },
            },
        }; 1],
        modifier_count: 0,
        dsts: [vsir_dst_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            write_mask: 0,
            modifiers: 0,
            shift: 0,
        }; 2],
        dst_count: 0,
        srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 5],
        src_count: 0,
        byte_stride: 0,
        idx: [0; 3],
        idx_count: 0,
        idx_srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 7],
        idx_src_count: 0,
    };
    write_sm4_instruction(tpf, &raw mut instr);
}
unsafe extern "C" fn tpf_write_dcl_input_primitive(
    mut tpf: *mut tpf_compiler,
    mut input_primitive: vkd3d_primitive_type,
    mut patch_vertex_count: ::core::ffi::c_uint,
) {
    let mut sm4_input_primitive: vkd3d_sm4_input_primitive_type = vkd3d_sm4_input_primitive_type(
        0,
    );
    let mut instr: sm4_instruction = sm4_instruction {
        opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_INPUT_PRIMITIVE,
        extra_bits: 0,
        modifiers: [sm4_instruction_modifier {
            r#type: vkd3d_sm4_instruction_modifier(0),
            u: C2Rust_Unnamed_6 {
                aoffimmi: C2Rust_Unnamed_7 {
                    u: 0,
                    v: 0,
                    w: 0,
                },
            },
        }; 1],
        modifier_count: 0,
        dsts: [vsir_dst_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            write_mask: 0,
            modifiers: 0,
            shift: 0,
        }; 2],
        dst_count: 0,
        srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 5],
        src_count: 0,
        byte_stride: 0,
        idx: [0; 3],
        idx_count: 0,
        idx_srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 7],
        idx_src_count: 0,
    };
    if input_primitive.0 == vkd3d_primitive_type::VKD3D_PT_PATCH.0 {
        if !(patch_vertex_count >= 1 as ::core::ffi::c_uint
            && patch_vertex_count <= 32 as ::core::ffi::c_uint)
        {
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"tpf_write_dcl_input_primitive\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (b"patch_vertex_count >= 1 && patch_vertex_count <= 32\0"
                            .as_ptr() as *const ::core::ffi::c_char)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
        sm4_input_primitive = vkd3d_sm4_input_primitive_type(
            vkd3d_sm4_input_primitive_type::VKD3D_SM5_INPUT_PT_PATCH1
                .0
                .wrapping_add(patch_vertex_count)
                .wrapping_sub(1 as ::core::ffi::c_uint),
        );
    } else {
        if !((input_primitive.0 as usize)
            < ::core::mem::size_of::<[vkd3d_sm4_input_primitive_type; 13]>()
                .wrapping_div(::core::mem::size_of::<vkd3d_sm4_input_primitive_type>()))
        {
            let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel_0,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class_0,
                b"tpf_write_dcl_input_primitive\0".as_ptr()
                    as *const ::core::ffi::c_char,
                b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (b"input_primitive < ARRAY_SIZE(sm4_input_primitive_type_table)\0"
                            .as_ptr() as *const ::core::ffi::c_char)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
        sm4_input_primitive = sm4_input_primitive_type_table[input_primitive.0 as usize];
    }
    instr.extra_bits = (sm4_input_primitive.0 << VKD3D_SM4_PRIMITIVE_TYPE_SHIFT)
        as uint32_t;
    write_sm4_instruction(tpf, &raw mut instr);
}
unsafe extern "C" fn tpf_write_dcl_output_topology(
    mut tpf: *mut tpf_compiler,
    mut output_topology: vkd3d_primitive_type,
) {
    let mut instr: sm4_instruction = sm4_instruction {
        opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_OUTPUT_TOPOLOGY,
        extra_bits: 0,
        modifiers: [sm4_instruction_modifier {
            r#type: vkd3d_sm4_instruction_modifier(0),
            u: C2Rust_Unnamed_6 {
                aoffimmi: C2Rust_Unnamed_7 {
                    u: 0,
                    v: 0,
                    w: 0,
                },
            },
        }; 1],
        modifier_count: 0,
        dsts: [vsir_dst_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            write_mask: 0,
            modifiers: 0,
            shift: 0,
        }; 2],
        dst_count: 0,
        srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 5],
        src_count: 0,
        byte_stride: 0,
        idx: [0; 3],
        idx_count: 0,
        idx_srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 7],
        idx_src_count: 0,
    };
    if !((output_topology.0 as usize)
        < ::core::mem::size_of::<[vkd3d_sm4_output_primitive_type; 6]>()
            .wrapping_div(::core::mem::size_of::<vkd3d_sm4_output_primitive_type>()))
    {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"tpf_write_dcl_output_topology\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"output_topology < ARRAY_SIZE(sm4_output_primitive_type_table)\0"
                        .as_ptr() as *const ::core::ffi::c_char)
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    instr.extra_bits = (sm4_output_primitive_type_table[output_topology.0 as usize].0
        << VKD3D_SM4_PRIMITIVE_TYPE_SHIFT) as uint32_t;
    write_sm4_instruction(tpf, &raw mut instr);
}
unsafe extern "C" fn tpf_write_dcl_vertices_out(
    mut tpf: *mut tpf_compiler,
    mut count: ::core::ffi::c_uint,
) {
    let mut instr: sm4_instruction = sm4_instruction {
        opcode: vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_VERTICES_OUT,
        extra_bits: 0,
        modifiers: [sm4_instruction_modifier {
            r#type: vkd3d_sm4_instruction_modifier(0),
            u: C2Rust_Unnamed_6 {
                aoffimmi: C2Rust_Unnamed_7 {
                    u: 0,
                    v: 0,
                    w: 0,
                },
            },
        }; 1],
        modifier_count: 0,
        dsts: [vsir_dst_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            write_mask: 0,
            modifiers: 0,
            shift: 0,
        }; 2],
        dst_count: 0,
        srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 5],
        src_count: 0,
        byte_stride: 0,
        idx: [count as uint32_t, 0, 0],
        idx_count: 1 as ::core::ffi::c_uint,
        idx_srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 7],
        idx_src_count: 0,
    };
    write_sm4_instruction(tpf, &raw mut instr);
}
unsafe extern "C" fn rewrite_descriptor_register(
    mut tpf: *const tpf_compiler,
    mut reg: *mut vsir_operand,
) {
    if vkd3d_shader_ver_ge(
        &raw mut (*(*tpf).program).shader_version,
        5 as ::core::ffi::c_uint,
        1 as ::core::ffi::c_uint,
    ) {
        return;
    }
    match (*reg).r#type {
        vsir_register_type::VSIR_REGISTER_CONSTBUFFER => {
            (*reg).idx[0usize] = (*reg).idx[1usize];
            (*reg).idx[1usize] = (*reg).idx[2usize];
            (*reg).idx_count = 2 as ::core::ffi::c_uint;
        }
        vsir_register_type::VSIR_REGISTER_RESOURCE
        | vsir_register_type::VSIR_REGISTER_SAMPLER
        | vsir_register_type::VSIR_REGISTER_UAV => {
            (*reg).idx[0usize] = (*reg).idx[1usize];
            (*reg).idx_count = 1 as ::core::ffi::c_uint;
        }
        _ => {}
    }
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while i < (*reg).idx_count {
        if !(*reg).idx[i as usize].rel_addr.is_null() {
            rewrite_descriptor_register(
                tpf,
                &raw mut (*(*(&raw mut (*reg).idx as *mut vsir_register_index)
                    .offset(i as isize))
                    .rel_addr)
                    .reg,
            );
        }
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn tpf_simple_instruction(
    mut tpf: *mut tpf_compiler,
    mut ins: *const vkd3d_shader_instruction,
) {
    let mut modifier: *mut sm4_instruction_modifier = ::core::ptr::null_mut::<
        sm4_instruction_modifier,
    >();
    let mut info: *const vkd3d_sm4_opcode_info = ::core::ptr::null::<
        vkd3d_sm4_opcode_info,
    >();
    let mut instr: sm4_instruction = sm4_instruction {
        opcode: vkd3d_sm4_opcode(0 as ::core::ffi::c_int as ::core::ffi::c_uint),
        extra_bits: 0,
        modifiers: [sm4_instruction_modifier {
            r#type: vkd3d_sm4_instruction_modifier(0),
            u: C2Rust_Unnamed_6 {
                aoffimmi: C2Rust_Unnamed_7 {
                    u: 0,
                    v: 0,
                    w: 0,
                },
            },
        }; 1],
        modifier_count: 0,
        dsts: [vsir_dst_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            write_mask: 0,
            modifiers: 0,
            shift: 0,
        }; 2],
        dst_count: 0,
        srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 5],
        src_count: 0,
        byte_stride: 0,
        idx: [0; 3],
        idx_count: 0,
        idx_srcs: [vsir_src_operand {
            reg: vsir_operand {
                r#type: vsir_register_type::VSIR_REGISTER_TEMP,
                precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
                non_uniform: false,
                data_type: vsir_data_type::VSIR_DATA_BOOL,
                idx: [vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                }; 3],
                idx_count: 0,
                dimension: vsir_dimension::VSIR_DIMENSION_NONE,
                alignment: 0,
                u: vsir_immediate_constant {
                    immconst_u32: [0; 4],
                },
            },
            swizzle: 0,
            modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            owner_index: 0,
        }; 7],
        idx_src_count: 0,
    };
    let mut dst_count: ::core::ffi::c_uint = 0;
    let mut src_count: ::core::ffi::c_uint = 0;
    info = get_info_from_vsir_opcode(&raw mut (*tpf).lookup, (*ins).opcode);
    if info.is_null() {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"tpf_simple_instruction\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"info\0".as_ptr() as *const ::core::ffi::c_char)
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    dst_count = opcode_info_get_dst_count(info);
    src_count = opcode_info_get_src_count(info);
    if (*ins).dst_count != dst_count as size_t {
        tpf_compiler_error_(
            tpf,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_INTERNAL,
            b"tpf_simple_instruction\0".as_ptr() as *const ::core::ffi::c_char,
            b"Internal compiler error: Invalid destination operand count %zu for instruction \"%s\" (%#x), expected %u.\0"
                .as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*ins).dst_count) as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (vsir_opcode_get_name(
                        (*ins).opcode,
                        b"<unknown>\0".as_ptr() as *const ::core::ffi::c_char,
                    )) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*ins).opcode.0) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (dst_count) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return;
    }
    if (*ins).src_count != src_count as size_t {
        tpf_compiler_error_(
            tpf,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_INTERNAL,
            b"tpf_simple_instruction\0".as_ptr() as *const ::core::ffi::c_char,
            b"Internal compiler error: Invalid source operand count %zu for instruction \"%s\" (%#x), expected %u.\0"
                .as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*ins).src_count) as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (vsir_opcode_get_name(
                        (*ins).opcode,
                        b"<unknown>\0".as_ptr() as *const ::core::ffi::c_char,
                    )) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*ins).opcode.0) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (src_count) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return;
    }
    instr.opcode = (*crate::required(info)).opcode;
    instr.extra_bits = (*ins).flags << VKD3D_SM4_INSTRUCTION_FLAGS_SHIFT;
    instr.dst_count = (*ins).dst_count as ::core::ffi::c_uint;
    instr.src_count = (*ins).src_count as ::core::ffi::c_uint;
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while (i as size_t) < (*ins).dst_count {
        instr.dsts[i as usize] = *(*ins).dst.offset(i as isize);
        rewrite_descriptor_register(
            tpf,
            &raw mut (*(&raw mut instr.dsts as *mut vsir_dst_operand).offset(i as isize))
                .reg,
        );
        if instr.dsts[i as usize].modifiers
            & vkd3d_shader_dst_modifier::VKD3DSPDM_SATURATE.0 as ::core::ffi::c_int
                as uint32_t != 0
        {
            if !((*ins).dst_count == 1 as size_t) {
                let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
                let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_0,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_0,
                    b"tpf_simple_instruction\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (b"ins->dst_count == 1\0".as_ptr()
                                as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
            }
            instr.dsts[i as usize].modifiers
                &= !(vkd3d_shader_dst_modifier::VKD3DSPDM_SATURATE.0
                    as ::core::ffi::c_int) as uint32_t;
            instr.extra_bits
                |= (VKD3D_SM4_INSTRUCTION_FLAG_SATURATE
                    << VKD3D_SM4_INSTRUCTION_FLAGS_SHIFT) as uint32_t;
        }
        i = i.wrapping_add(1);
    }
    let mut i_0: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while (i_0 as size_t) < (*ins).src_count {
        instr.srcs[i_0 as usize] = *(*ins).src.offset(i_0 as isize);
        rewrite_descriptor_register(
            tpf,
            &raw mut (*(&raw mut instr.srcs as *mut vsir_src_operand)
                .offset(i_0 as isize))
                .reg,
        );
        i_0 = i_0.wrapping_add(1);
    }
    if (*ins).texel_offset.u as ::core::ffi::c_int != 0
        || (*ins).texel_offset.v as ::core::ffi::c_int != 0
        || (*ins).texel_offset.w as ::core::ffi::c_int != 0
    {
        if !((instr.modifier_count as usize)
            < ::core::mem::size_of::<[sm4_instruction_modifier; 1]>()
                .wrapping_div(::core::mem::size_of::<sm4_instruction_modifier>()))
        {
            let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel_1,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class_1,
                b"tpf_simple_instruction\0".as_ptr() as *const ::core::ffi::c_char,
                b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (b"instr.modifier_count < ARRAY_SIZE(instr.modifiers)\0"
                            .as_ptr() as *const ::core::ffi::c_char)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
        let c2rust_fresh28 = instr.modifier_count;
        instr.modifier_count = instr.modifier_count.wrapping_add(1);
        modifier = (&raw mut instr.modifiers as *mut sm4_instruction_modifier)
            .offset(c2rust_fresh28 as isize);
        (*modifier).r#type = vkd3d_sm4_instruction_modifier::VKD3D_SM4_MODIFIER_AOFFIMMI;
        (*modifier).u.aoffimmi.u = (*ins).texel_offset.u as ::core::ffi::c_int;
        (*modifier).u.aoffimmi.v = (*ins).texel_offset.v as ::core::ffi::c_int;
        (*modifier).u.aoffimmi.w = (*ins).texel_offset.w as ::core::ffi::c_int;
    }
    if (*crate::required(info)).is_conditional_op {
        if (*ins).flags
            == vkd3d_shader_conditional_op::VKD3D_SHADER_CONDITIONAL_OP_NZ.0
                as ::core::ffi::c_int as uint32_t
        {
            instr.extra_bits = VKD3D_SM4_CONDITIONAL_NZ as uint32_t;
        }
    }
    write_sm4_instruction(tpf, &raw mut instr);
}
unsafe extern "C" fn tpf_handle_instruction(
    mut tpf: *mut tpf_compiler,
    mut ins: *const vkd3d_shader_instruction,
) {
    (*tpf).location = (*crate::required(ins)).location;
    match (*crate::required(ins)).opcode {
        vkd3d_shader_opcode::VSIR_OP_NOP => {}
        vkd3d_shader_opcode::VSIR_OP_DCL_CONSTANT_BUFFER => {
            tpf_dcl_constant_buffer(tpf, ins);
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_TEMPS => {
            tpf_dcl_temps(tpf, (*crate::required(ins)).declaration.count);
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_INDEXABLE_TEMP => {
            tpf_dcl_indexable_temp(tpf, &raw const (*crate::required(ins)).declaration.indexable_temp);
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_INPUT => {
            tpf_dcl_semantic(
                tpf,
                vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_INPUT,
                &raw const (*crate::required(ins)).declaration.dst,
                0 as uint32_t,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_INPUT_PS => {
            tpf_dcl_semantic(
                tpf,
                vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_INPUT_PS,
                &raw const (*crate::required(ins)).declaration.dst,
                (*crate::required(ins)).flags,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_INPUT_PS_SGV => {
            tpf_dcl_siv_semantic(
                tpf,
                vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_INPUT_PS_SGV,
                &raw const (*crate::required(ins)).declaration.register_semantic,
                0 as uint32_t,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_INPUT_PS_SIV => {
            tpf_dcl_siv_semantic(
                tpf,
                vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_INPUT_PS_SIV,
                &raw const (*crate::required(ins)).declaration.register_semantic,
                (*crate::required(ins)).flags,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_INPUT_SGV => {
            tpf_dcl_siv_semantic(
                tpf,
                vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_INPUT_SGV,
                &raw const (*crate::required(ins)).declaration.register_semantic,
                0 as uint32_t,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_INPUT_SIV => {
            tpf_dcl_siv_semantic(
                tpf,
                vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_INPUT_SIV,
                &raw const (*crate::required(ins)).declaration.register_semantic,
                0 as uint32_t,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_OUTPUT => {
            tpf_dcl_semantic(
                tpf,
                vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_OUTPUT,
                &raw const (*crate::required(ins)).declaration.dst,
                0 as uint32_t,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_OUTPUT_SGV => {
            tpf_dcl_siv_semantic(
                tpf,
                vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_OUTPUT_SGV,
                &raw const (*crate::required(ins)).declaration.register_semantic,
                0 as uint32_t,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_OUTPUT_SIV => {
            tpf_dcl_siv_semantic(
                tpf,
                vkd3d_sm4_opcode::VKD3D_SM4_OP_DCL_OUTPUT_SIV,
                &raw const (*crate::required(ins)).declaration.register_semantic,
                0 as uint32_t,
            );
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_SAMPLER => {
            tpf_dcl_sampler(tpf, ins);
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_TGSM_RAW => {
            tpf_dcl_tgsm_raw(tpf, ins);
        }
        vkd3d_shader_opcode::VSIR_OP_DCL_TGSM_STRUCTURED => {
            tpf_dcl_tgsm_structured(tpf, ins);
        }
        vkd3d_shader_opcode::VSIR_OP_DCL
        | vkd3d_shader_opcode::VSIR_OP_DCL_RESOURCE_RAW
        | vkd3d_shader_opcode::VSIR_OP_DCL_RESOURCE_STRUCTURED
        | vkd3d_shader_opcode::VSIR_OP_DCL_UAV_RAW
        | vkd3d_shader_opcode::VSIR_OP_DCL_UAV_STRUCTURED
        | vkd3d_shader_opcode::VSIR_OP_DCL_UAV_TYPED => {
            tpf_dcl_texture(tpf, ins);
        }
        vkd3d_shader_opcode::VSIR_OP_ADD
        | vkd3d_shader_opcode::VSIR_OP_ATOMIC_AND
        | vkd3d_shader_opcode::VSIR_OP_ATOMIC_CMP_STORE
        | vkd3d_shader_opcode::VSIR_OP_ATOMIC_IADD
        | vkd3d_shader_opcode::VSIR_OP_ATOMIC_IMAX
        | vkd3d_shader_opcode::VSIR_OP_ATOMIC_IMIN
        | vkd3d_shader_opcode::VSIR_OP_ATOMIC_UMAX
        | vkd3d_shader_opcode::VSIR_OP_ATOMIC_UMIN
        | vkd3d_shader_opcode::VSIR_OP_ATOMIC_OR
        | vkd3d_shader_opcode::VSIR_OP_ATOMIC_XOR
        | vkd3d_shader_opcode::VSIR_OP_AND
        | vkd3d_shader_opcode::VSIR_OP_BREAK
        | vkd3d_shader_opcode::VSIR_OP_CASE
        | vkd3d_shader_opcode::VSIR_OP_CONTINUE
        | vkd3d_shader_opcode::VSIR_OP_COUNTBITS
        | vkd3d_shader_opcode::VSIR_OP_CUT
        | vkd3d_shader_opcode::VSIR_OP_CUT_STREAM
        | vkd3d_shader_opcode::VSIR_OP_DCL_STREAM
        | vkd3d_shader_opcode::VSIR_OP_DEFAULT
        | vkd3d_shader_opcode::VSIR_OP_DISCARD
        | vkd3d_shader_opcode::VSIR_OP_DIV
        | vkd3d_shader_opcode::VSIR_OP_DP2
        | vkd3d_shader_opcode::VSIR_OP_DP3
        | vkd3d_shader_opcode::VSIR_OP_DP4
        | vkd3d_shader_opcode::VSIR_OP_DSX
        | vkd3d_shader_opcode::VSIR_OP_DSX_COARSE
        | vkd3d_shader_opcode::VSIR_OP_DSX_FINE
        | vkd3d_shader_opcode::VSIR_OP_DSY
        | vkd3d_shader_opcode::VSIR_OP_DSY_COARSE
        | vkd3d_shader_opcode::VSIR_OP_DSY_FINE
        | vkd3d_shader_opcode::VSIR_OP_ELSE
        | vkd3d_shader_opcode::VSIR_OP_EMIT
        | vkd3d_shader_opcode::VSIR_OP_EMIT_STREAM
        | vkd3d_shader_opcode::VSIR_OP_ENDIF
        | vkd3d_shader_opcode::VSIR_OP_ENDLOOP
        | vkd3d_shader_opcode::VSIR_OP_ENDSWITCH
        | vkd3d_shader_opcode::VSIR_OP_EQO
        | vkd3d_shader_opcode::VSIR_OP_EXP
        | vkd3d_shader_opcode::VSIR_OP_F16TOF32
        | vkd3d_shader_opcode::VSIR_OP_F32TOF16
        | vkd3d_shader_opcode::VSIR_OP_FIRSTBIT_HI
        | vkd3d_shader_opcode::VSIR_OP_FIRSTBIT_LO
        | vkd3d_shader_opcode::VSIR_OP_FIRSTBIT_SHI
        | vkd3d_shader_opcode::VSIR_OP_FRC
        | vkd3d_shader_opcode::VSIR_OP_FTOI
        | vkd3d_shader_opcode::VSIR_OP_FTOU
        | vkd3d_shader_opcode::VSIR_OP_GATHER4
        | vkd3d_shader_opcode::VSIR_OP_GATHER4_PO
        | vkd3d_shader_opcode::VSIR_OP_GATHER4_C
        | vkd3d_shader_opcode::VSIR_OP_GATHER4_PO_C
        | vkd3d_shader_opcode::VSIR_OP_GEO
        | vkd3d_shader_opcode::VSIR_OP_HS_CONTROL_POINT_PHASE
        | vkd3d_shader_opcode::VSIR_OP_HS_FORK_PHASE
        | vkd3d_shader_opcode::VSIR_OP_IADD
        | vkd3d_shader_opcode::VSIR_OP_IEQ
        | vkd3d_shader_opcode::VSIR_OP_IF
        | vkd3d_shader_opcode::VSIR_OP_IGE
        | vkd3d_shader_opcode::VSIR_OP_ILT
        | vkd3d_shader_opcode::VSIR_OP_IMAD
        | vkd3d_shader_opcode::VSIR_OP_IMAX
        | vkd3d_shader_opcode::VSIR_OP_IMIN
        | vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_AND
        | vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_CMP_EXCH
        | vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_EXCH
        | vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_IADD
        | vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_IMAX
        | vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_IMIN
        | vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_UMAX
        | vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_UMIN
        | vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_OR
        | vkd3d_shader_opcode::VSIR_OP_IMM_ATOMIC_XOR
        | vkd3d_shader_opcode::VSIR_OP_SYNC
        | vkd3d_shader_opcode::VSIR_OP_IMUL
        | vkd3d_shader_opcode::VSIR_OP_INE
        | vkd3d_shader_opcode::VSIR_OP_INEG
        | vkd3d_shader_opcode::VSIR_OP_ISHL
        | vkd3d_shader_opcode::VSIR_OP_ISHR
        | vkd3d_shader_opcode::VSIR_OP_ITOF
        | vkd3d_shader_opcode::VSIR_OP_LD
        | vkd3d_shader_opcode::VSIR_OP_LD2DMS
        | vkd3d_shader_opcode::VSIR_OP_LD_RAW
        | vkd3d_shader_opcode::VSIR_OP_LD_STRUCTURED
        | vkd3d_shader_opcode::VSIR_OP_LD_UAV_TYPED
        | vkd3d_shader_opcode::VSIR_OP_LOG
        | vkd3d_shader_opcode::VSIR_OP_LOOP
        | vkd3d_shader_opcode::VSIR_OP_LTO
        | vkd3d_shader_opcode::VSIR_OP_MAD
        | vkd3d_shader_opcode::VSIR_OP_MAX
        | vkd3d_shader_opcode::VSIR_OP_MIN
        | vkd3d_shader_opcode::VSIR_OP_MOV
        | vkd3d_shader_opcode::VSIR_OP_MOVC
        | vkd3d_shader_opcode::VSIR_OP_MUL
        | vkd3d_shader_opcode::VSIR_OP_NEU
        | vkd3d_shader_opcode::VSIR_OP_NOT
        | vkd3d_shader_opcode::VSIR_OP_OR
        | vkd3d_shader_opcode::VSIR_OP_RCP
        | vkd3d_shader_opcode::VSIR_OP_RESINFO
        | vkd3d_shader_opcode::VSIR_OP_RET
        | vkd3d_shader_opcode::VSIR_OP_ROUND_NE
        | vkd3d_shader_opcode::VSIR_OP_ROUND_NI
        | vkd3d_shader_opcode::VSIR_OP_ROUND_PI
        | vkd3d_shader_opcode::VSIR_OP_ROUND_Z
        | vkd3d_shader_opcode::VSIR_OP_RSQ
        | vkd3d_shader_opcode::VSIR_OP_SAMPLE
        | vkd3d_shader_opcode::VSIR_OP_SAMPLE_B
        | vkd3d_shader_opcode::VSIR_OP_SAMPLE_C
        | vkd3d_shader_opcode::VSIR_OP_SAMPLE_C_LZ
        | vkd3d_shader_opcode::VSIR_OP_SAMPLE_GRAD
        | vkd3d_shader_opcode::VSIR_OP_SAMPLE_INFO
        | vkd3d_shader_opcode::VSIR_OP_SAMPLE_LOD
        | vkd3d_shader_opcode::VSIR_OP_SINCOS
        | vkd3d_shader_opcode::VSIR_OP_SQRT
        | vkd3d_shader_opcode::VSIR_OP_STORE_RAW
        | vkd3d_shader_opcode::VSIR_OP_STORE_STRUCTURED
        | vkd3d_shader_opcode::VSIR_OP_STORE_UAV_TYPED
        | vkd3d_shader_opcode::VSIR_OP_SWITCH
        | vkd3d_shader_opcode::VSIR_OP_UDIV
        | vkd3d_shader_opcode::VSIR_OP_UGE
        | vkd3d_shader_opcode::VSIR_OP_ULT
        | vkd3d_shader_opcode::VSIR_OP_UMAX
        | vkd3d_shader_opcode::VSIR_OP_UMIN
        | vkd3d_shader_opcode::VSIR_OP_USHR
        | vkd3d_shader_opcode::VSIR_OP_UTOF
        | vkd3d_shader_opcode::VSIR_OP_XOR => {
            tpf_simple_instruction(tpf, ins);
        }
        _ => {
            tpf_compiler_error_(
                tpf,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_TPF_NOT_IMPLEMENTED,
                b"tpf_handle_instruction\0".as_ptr() as *const ::core::ffi::c_char,
                b"Unhandled instruction \"%s\" (%#x).\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (vsir_opcode_get_name(
                            (*crate::required(ins)).opcode,
                            b"<unknown>\0".as_ptr() as *const ::core::ffi::c_char,
                        )) as *const ::core::ffi::c_void,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*crate::required(ins)).opcode.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
        }
    };
}
unsafe extern "C" fn tpf_write_program(
    mut tpf: *mut tpf_compiler,
    mut program: *mut vsir_program,
) {
    let mut it: vsir_program_iterator = vsir_program_iterator(
        &raw mut (*program).instructions,
    );
    let mut ins: *mut vkd3d_shader_instruction = ::core::ptr::null_mut::<
        vkd3d_shader_instruction,
    >();
    if (*(*tpf).program).shader_version.r#type.0
        == vkd3d_shader_type::VKD3D_SHADER_TYPE_COMPUTE.0
    {
        tpf_dcl_thread_group(tpf, &raw mut (*(*tpf).program).thread_group_size);
    }
    ins = vsir_program_iterator_head(&raw mut it);
    while let Some(current_instruction) = crate::RequiredPointer::checked(ins) {
        tpf_handle_instruction(tpf, current_instruction);
        ins = vsir_program_iterator_next(&raw mut it);
    }
}
unsafe extern "C" fn tpf_write_shdr(mut tpf: *mut tpf_compiler) {
    let mut program: *mut vsir_program = (*tpf).program;
    let mut version: *const vkd3d_shader_version = ::core::ptr::null::<
        vkd3d_shader_version,
    >();
    let mut buffer: vkd3d_bytecode_buffer = vkd3d_bytecode_buffer {
        data: ::core::ptr::null_mut::<uint8_t>(),
        size: 0,
        capacity: 0,
        status: 0,
    };
    let mut token_count_position: size_t = 0;
    static mut shader_types: [uint16_t; 9] = [
        VKD3D_SM4_PS as uint16_t,
        VKD3D_SM4_VS as uint16_t,
        VKD3D_SM4_GS as uint16_t,
        VKD3D_SM5_HS as uint16_t,
        VKD3D_SM5_DS as uint16_t,
        VKD3D_SM5_CS as uint16_t,
        0 as uint16_t,
        0 as uint16_t,
        VKD3D_SM4_LIB as uint16_t,
    ];
    (*tpf).buffer = &raw mut buffer;
    version = &raw mut (*program).shader_version;
    put_u32(
        &raw mut buffer,
        vkd3d_make_u32(
            (((*version).major as ::core::ffi::c_int) << 4 as ::core::ffi::c_int
                | (*version).minor as ::core::ffi::c_int) as uint16_t,
            shader_types[(*version).r#type.0 as usize],
        ),
    );
    token_count_position = put_u32(&raw mut buffer, 0 as uint32_t);
    if (*program).global_flags.0
        & (VKD3D_SM4_GLOBAL_FLAGS_MASK >> VKD3D_SM4_GLOBAL_FLAGS_SHIFT)
            as ::core::ffi::c_ulong != 0
    {
        write_sm4_dcl_global_flags(tpf, (*program).global_flags.0 as uint32_t);
    }
    if (*version).r#type.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_HULL.0 {
        tpf_write_hs_decls(tpf);
        tpf_write_dcl_input_control_point_count(
            tpf,
            (*program).input_control_point_count as uint32_t,
        );
        tpf_write_dcl_output_control_point_count(
            tpf,
            (*program).output_control_point_count as uint32_t,
        );
        tpf_write_dcl_tessellator_domain(tpf, (*program).tess_domain);
        tpf_write_dcl_tessellator_partitioning(tpf, (*program).tess_partitioning);
        tpf_write_dcl_tessellator_output_primitive(
            tpf,
            (*program).tess_output_primitive,
        );
    } else if (*version).r#type.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_DOMAIN.0 {
        tpf_write_dcl_input_control_point_count(
            tpf,
            (*program).input_control_point_count as uint32_t,
        );
        tpf_write_dcl_tessellator_domain(tpf, (*program).tess_domain);
    } else if (*version).r#type.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_GEOMETRY.0 {
        tpf_write_dcl_input_primitive(
            tpf,
            (*program).input_primitive,
            (*program).input_control_point_count,
        );
        if (*program).output_topology.0 != vkd3d_primitive_type::VKD3D_PT_UNDEFINED.0 {
            tpf_write_dcl_output_topology(tpf, (*program).output_topology);
        }
        tpf_write_dcl_vertices_out(tpf, (*program).vertices_out_count);
    }
    tpf_write_program(tpf, program);
    set_u32(
        &raw mut buffer,
        token_count_position,
        bytecode_get_size(&raw mut buffer)
            .wrapping_div(::core::mem::size_of::<uint32_t>()) as uint32_t,
    );
    add_section(tpf, TAG_SHDR, &raw mut buffer);
    (*tpf).buffer = ::core::ptr::null_mut::<vkd3d_bytecode_buffer>();
}
unsafe extern "C" fn tpf_write_sfi0(mut tpf: *mut tpf_compiler) {
    let mut flags: *mut uint64_t = ::core::ptr::null_mut::<uint64_t>();
    flags = vkd3d_calloc(1 as size_t, ::core::mem::size_of::<uint64_t>())
        as *mut uint64_t;
    if (*(*tpf).program).features.rovs {
        *flags |= DXBC_SFI0_REQUIRES_ROVS as uint64_t;
    }
    if (*(*tpf).program).global_flags.0
        & vsir_global_flags::VKD3DSGF_ENABLE_MINIMUM_PRECISION.0 != 0
    {
        *flags |= DXBC_SFI0_REQUIRES_MINIMUM_PRECISION as uint64_t;
    }
    if (*(*tpf).program).global_flags.0
        & vsir_global_flags::VKD3DSGF_ENABLE_STENCIL_REF.0 != 0
    {
        *flags |= DXBC_SFI0_REQUIRES_STENCIL_REF as uint64_t;
    }
    if *flags != 0 {
        dxbc_writer_add_section(
            &raw mut (*tpf).dxbc,
            TAG_SFI0,
            flags as *const ::core::ffi::c_void,
            ::core::mem::size_of::<uint64_t>(),
        );
    } else {
        vkd3d_free(flags as *mut ::core::ffi::c_void);
    };
}
unsafe extern "C" fn tpf_write_stat(mut tpf: *mut tpf_compiler) {
    let mut buffer: vkd3d_bytecode_buffer = vkd3d_bytecode_buffer {
        data: ::core::ptr::null_mut::<uint8_t>(),
        size: 0,
        capacity: 0,
        status: 0,
    };
    let mut stat: *const sm4_stat = (*tpf).stat;
    put_u32(
        &raw mut buffer,
        (*stat)
            .fields[vkd3d_sm4_stat_field::VKD3D_STAT_INSTR_COUNT.0 as ::core::ffi::c_int
            as usize],
    );
    put_u32(
        &raw mut buffer,
        (*stat)
            .fields[vkd3d_sm4_stat_field::VKD3D_STAT_TEMPS.0 as ::core::ffi::c_int
            as usize],
    );
    put_u32(&raw mut buffer, 0 as uint32_t);
    put_u32(&raw mut buffer, 0 as uint32_t);
    put_u32(
        &raw mut buffer,
        (*stat)
            .fields[vkd3d_sm4_stat_field::VKD3D_STAT_FLOAT.0 as ::core::ffi::c_int
            as usize],
    );
    put_u32(
        &raw mut buffer,
        (*stat)
            .fields[vkd3d_sm4_stat_field::VKD3D_STAT_INT.0 as ::core::ffi::c_int
            as usize],
    );
    put_u32(
        &raw mut buffer,
        (*stat)
            .fields[vkd3d_sm4_stat_field::VKD3D_STAT_UINT.0 as ::core::ffi::c_int
            as usize],
    );
    put_u32(&raw mut buffer, 0 as uint32_t);
    put_u32(&raw mut buffer, 0 as uint32_t);
    put_u32(&raw mut buffer, 0 as uint32_t);
    put_u32(&raw mut buffer, 0 as uint32_t);
    put_u32(&raw mut buffer, 0 as uint32_t);
    put_u32(
        &raw mut buffer,
        (*stat)
            .fields[vkd3d_sm4_stat_field::VKD3D_STAT_CUT.0 as ::core::ffi::c_int
            as usize],
    );
    put_u32(
        &raw mut buffer,
        (*stat)
            .fields[vkd3d_sm4_stat_field::VKD3D_STAT_EMIT.0 as ::core::ffi::c_int
            as usize],
    );
    put_u32(
        &raw mut buffer,
        (*stat)
            .fields[vkd3d_sm4_stat_field::VKD3D_STAT_SAMPLE.0 as ::core::ffi::c_int
            as usize],
    );
    put_u32(
        &raw mut buffer,
        (*stat)
            .fields[vkd3d_sm4_stat_field::VKD3D_STAT_LOAD.0 as ::core::ffi::c_int
            as usize],
    );
    put_u32(
        &raw mut buffer,
        (*stat)
            .fields[vkd3d_sm4_stat_field::VKD3D_STAT_SAMPLE_C.0 as ::core::ffi::c_int
            as usize],
    );
    put_u32(
        &raw mut buffer,
        (*stat)
            .fields[vkd3d_sm4_stat_field::VKD3D_STAT_SAMPLE_BIAS.0 as ::core::ffi::c_int
            as usize],
    );
    put_u32(
        &raw mut buffer,
        (*stat)
            .fields[vkd3d_sm4_stat_field::VKD3D_STAT_SAMPLE_GRAD.0 as ::core::ffi::c_int
            as usize],
    );
    put_u32(
        &raw mut buffer,
        (*stat)
            .fields[vkd3d_sm4_stat_field::VKD3D_STAT_MOV.0 as ::core::ffi::c_int
            as usize],
    );
    put_u32(
        &raw mut buffer,
        (*stat)
            .fields[vkd3d_sm4_stat_field::VKD3D_STAT_MOVC.0 as ::core::ffi::c_int
            as usize],
    );
    put_u32(
        &raw mut buffer,
        (*stat)
            .fields[vkd3d_sm4_stat_field::VKD3D_STAT_CONV.0 as ::core::ffi::c_int
            as usize],
    );
    put_u32(
        &raw mut buffer,
        (*stat)
            .fields[vkd3d_sm4_stat_field::VKD3D_STAT_BITWISE.0 as ::core::ffi::c_int
            as usize],
    );
    put_u32(
        &raw mut buffer,
        (*stat)
            .fields[vkd3d_sm4_stat_field::VKD3D_STAT_DCL_INPUT_PRIMITIVE.0
            as ::core::ffi::c_int as usize],
    );
    put_u32(
        &raw mut buffer,
        (*stat)
            .fields[vkd3d_sm4_stat_field::VKD3D_STAT_DCL_OUTPUT_TOPOLOGY.0
            as ::core::ffi::c_int as usize],
    );
    put_u32(
        &raw mut buffer,
        (*stat)
            .fields[vkd3d_sm4_stat_field::VKD3D_STAT_DCL_VERTICES_OUT.0
            as ::core::ffi::c_int as usize],
    );
    put_u32(
        &raw mut buffer,
        (*stat)
            .fields[vkd3d_sm4_stat_field::VKD3D_STAT_GATHER.0 as ::core::ffi::c_int
            as usize],
    );
    put_u32(
        &raw mut buffer,
        (*stat)
            .fields[vkd3d_sm4_stat_field::VKD3D_STAT_LOD.0 as ::core::ffi::c_int
            as usize],
    );
    put_u32(&raw mut buffer, 0 as uint32_t);
    if vkd3d_shader_ver_ge(
        &raw mut (*(*tpf).program).shader_version,
        5 as ::core::ffi::c_uint,
        0 as ::core::ffi::c_uint,
    ) {
        put_u32(
            &raw mut buffer,
            (*stat)
                .fields[vkd3d_sm4_stat_field::VKD3D_STAT_DCL_GS_INSTANCES.0
                as ::core::ffi::c_int as usize],
        );
        put_u32(
            &raw mut buffer,
            (*stat)
                .fields[vkd3d_sm4_stat_field::VKD3D_STAT_TESS_CONTROL_POINT_COUNT.0
                as ::core::ffi::c_int as usize],
        );
        put_u32(
            &raw mut buffer,
            (*stat)
                .fields[vkd3d_sm4_stat_field::VKD3D_STAT_TESS_OUTPUT_PRIMITIVE.0
                as ::core::ffi::c_int as usize],
        );
        put_u32(
            &raw mut buffer,
            (*stat)
                .fields[vkd3d_sm4_stat_field::VKD3D_STAT_TESS_PARTITIONING.0
                as ::core::ffi::c_int as usize],
        );
        put_u32(
            &raw mut buffer,
            (*stat)
                .fields[vkd3d_sm4_stat_field::VKD3D_STAT_TESS_DOMAIN.0
                as ::core::ffi::c_int as usize],
        );
        put_u32(
            &raw mut buffer,
            (*stat)
                .fields[vkd3d_sm4_stat_field::VKD3D_STAT_BARRIER.0 as ::core::ffi::c_int
                as usize],
        );
        put_u32(
            &raw mut buffer,
            (*stat)
                .fields[vkd3d_sm4_stat_field::VKD3D_STAT_ATOMIC.0 as ::core::ffi::c_int
                as usize],
        );
        put_u32(
            &raw mut buffer,
            (*stat)
                .fields[vkd3d_sm4_stat_field::VKD3D_STAT_STORE.0 as ::core::ffi::c_int
                as usize],
        );
    }
    add_section(tpf, TAG_STAT, &raw mut buffer);
}
unsafe extern "C" fn tpf_write_section(
    mut tpf: *mut tpf_compiler,
    mut tag: uint32_t,
    mut code: *const vkd3d_shader_code,
) {
    let mut buffer: vkd3d_bytecode_buffer = vkd3d_bytecode_buffer {
        data: ::core::ptr::null_mut::<uint8_t>(),
        size: 0,
        capacity: 0,
        status: 0,
    };
    bytecode_put_bytes(&raw mut buffer, (*code).code, (*code).size);
    add_section(tpf, tag, &raw mut buffer);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tpf_compile(
    mut program: *mut vsir_program,
    mut config_flags: uint64_t,
    mut compile_info: *const vkd3d_shader_compile_info,
    mut rdef: *const vkd3d_shader_code,
    mut out: *mut vkd3d_shader_code,
    mut message_context: *mut vkd3d_shader_message_context,
) -> ::core::ffi::c_int {
    let mut shader_type: vkd3d_shader_type = (*program).shader_version.r#type;
    let mut tpf: tpf_compiler = tpf_compiler {
        program: ::core::ptr::null_mut::<vsir_program>(),
        location: vkd3d_shader_location {
            source_name: ::core::ptr::null::<::core::ffi::c_char>(),
            line: 0,
            column: 0,
        },
        message_context: ::core::ptr::null_mut::<vkd3d_shader_message_context>(),
        first_error: vkd3d_shader_error(0),
        lookup: vkd3d_sm4_lookup_tables {
            opcode_info_from_sm4: [::core::ptr::null::<vkd3d_sm4_opcode_info>(); 235],
            opcode_info_from_vsir: [::core::ptr::null::<vkd3d_sm4_opcode_info>(); 337],
            register_type_info_from_sm4: [::core::ptr::null::<
                vkd3d_sm4_register_type_info,
            >(); 42],
            register_type_info_from_vsir: [::core::ptr::null::<
                vkd3d_sm4_register_type_info,
            >(); 58],
            stat_field_from_sm4: [::core::ptr::null::<vkd3d_sm4_stat_field_info>(); 235],
        },
        stat: ::core::ptr::null_mut::<sm4_stat>(),
        buffer: ::core::ptr::null_mut::<vkd3d_bytecode_buffer>(),
        dxbc: dxbc_writer {
            section_count: 0,
            sections: [vkd3d_shader_dxbc_section_desc {
                tag: 0,
                data: vkd3d_shader_code {
                    code: ::core::ptr::null::<::core::ffi::c_void>(),
                    size: 0,
                },
            }; 7],
        },
    };
    let mut stat: sm4_stat = sm4_stat {
        fields: [
            0 as uint32_t,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        ],
    };
    let mut i: size_t = 0;
    let mut ret: ::core::ffi::c_int = 0;
    ret = vsir_program_optimize(program, config_flags, compile_info, message_context).0;
    if ret != 0 {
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
    tpf.program = program;
    tpf.location.source_name = (*compile_info).source_name;
    tpf.message_context = message_context;
    tpf.buffer = ::core::ptr::null_mut::<vkd3d_bytecode_buffer>();
    tpf.stat = &raw mut stat;
    init_sm4_lookup_tables(&raw mut tpf.lookup);
    dxbc_writer_init(&raw mut tpf.dxbc);
    tpf_write_signature(&raw mut tpf, &raw mut (*program).input_signature, TAG_ISGN);
    tpf_write_signature(&raw mut tpf, &raw mut (*program).output_signature, TAG_OSGN);
    if shader_type.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_HULL.0
        || shader_type.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_DOMAIN.0
    {
        tpf_write_signature(
            &raw mut tpf,
            &raw mut (*program).patch_constant_signature,
            TAG_PCSG,
        );
    }
    tpf_write_section(&raw mut tpf, TAG_RDEF, rdef);
    tpf_write_shdr(&raw mut tpf);
    tpf_write_sfi0(&raw mut tpf);
    tpf_write_stat(&raw mut tpf);
    ret = vkd3d_result_from_shader_error(tpf.first_error).0;
    if ret == 0 {
        ret = dxbc_writer_write(&raw mut tpf.dxbc, out);
    }
    i = 0 as size_t;
    while i < tpf.dxbc.section_count as size_t {
        vkd3d_shader_free_shader_code(
            &raw mut (*(&raw mut tpf.dxbc.sections
                as *mut vkd3d_shader_dxbc_section_desc)
                .offset(i as isize))
                .data,
        );
        i = i.wrapping_add(1);
    }
    return ret;
}
pub const __CHAR_BIT__: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
