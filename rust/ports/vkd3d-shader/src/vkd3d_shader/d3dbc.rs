unsafe extern "C" {
    unsafe fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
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
    unsafe fn memchr(
        __s: *const ::core::ffi::c_void,
        __c: ::core::ffi::c_int,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    unsafe fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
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
    unsafe fn debugstr_an(
        str: *const ::core::ffi::c_char,
        n: size_t,
    ) -> *const ::core::ffi::c_char;
    unsafe fn vkd3d_array_reserve(
        elements: *mut *mut ::core::ffi::c_void,
        capacity: *mut size_t,
        element_count: size_t,
        element_size: size_t,
    ) -> bool;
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
    unsafe fn vsir_dst_operand_init(
        dst: *mut vsir_dst_operand,
        reg_type: vsir_register_type,
        data_type: vsir_data_type,
        idx_count: ::core::ffi::c_uint,
    );
    unsafe fn vsir_src_operand_init(
        src: *mut vsir_src_operand,
        reg_type: vsir_register_type,
        data_type: vsir_data_type,
        idx_count: ::core::ffi::c_uint,
    );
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
    unsafe fn vsir_program_add_descriptor(
        program: *mut vsir_program,
        r#type: vkd3d_shader_descriptor_type,
        register_id: ::core::ffi::c_uint,
        range: *const vsir_register_range,
        resource_type: vkd3d_shader_resource_type,
        resource_data_type: vsir_data_type,
    ) -> *mut vsir_descriptor;
    unsafe fn vsir_program_allocate_temp_registers(
        program: *mut vsir_program,
        config_flags: uint64_t,
        compile_info: *const vkd3d_shader_compile_info,
        message_context: *mut vkd3d_shader_message_context,
    ) -> vkd3d_result;
    unsafe fn vsir_program_cleanup(program: *mut vsir_program);
    unsafe fn vsir_program_init(
        program: *mut vsir_program,
        compile_info: *const vkd3d_shader_compile_info,
        version: *const vkd3d_shader_version,
        reserve: ::core::ffi::c_uint,
        cf_type: vsir_control_flow_type,
        normalisation_level: vsir_normalisation_level,
    ) -> bool;
    unsafe fn vsir_program_lower_d3dbc(
        program: *mut vsir_program,
        config_flags: uint64_t,
        compile_info: *const vkd3d_shader_compile_info,
        message_context: *mut vkd3d_shader_message_context,
    ) -> vkd3d_result;
    unsafe fn vsir_program_optimize(
        program: *mut vsir_program,
        config_flags: uint64_t,
        compile_info: *const vkd3d_shader_compile_info,
        message_context: *mut vkd3d_shader_message_context,
    ) -> vkd3d_result;
    unsafe fn vsir_instruction_init_with_params(
        program: *mut vsir_program,
        ins: *mut vkd3d_shader_instruction,
        location: *const vkd3d_shader_location,
        opcode: vkd3d_shader_opcode,
        dst_count: ::core::ffi::c_uint,
        src_count: ::core::ffi::c_uint,
    ) -> bool;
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
    unsafe fn vsir_program_trace(program: *mut vsir_program);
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
    unsafe fn vkd3d_shader_code_from_bytecode_buffer(
        code: *mut vkd3d_shader_code,
        buffer: *mut vkd3d_bytecode_buffer,
    );
    #[link_name = "c2rust_internal_varargs_vkd3d_shader_error_"]
    unsafe fn vkd3d_shader_error_(
        context: *mut vkd3d_shader_message_context,
        location: *const vkd3d_shader_location,
        error: vkd3d_shader_error,
        function: *const ::core::ffi::c_char,
        format: *const ::core::ffi::c_char,
        _: *const crate::c2rust_stable_varargs::Slot,
    );
}
pub type size_t = usize;
pub type int32_t = i32;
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
pub struct vkd3d_shader_d3dbc_constant_register(pub ::core::ffi::c_uint);
impl vkd3d_shader_d3dbc_constant_register {
    pub const VKD3D_SHADER_D3DBC_FLOAT_CONSTANT_REGISTER: Self = Self(0);
    pub const VKD3D_SHADER_D3DBC_INT_CONSTANT_REGISTER: Self = Self(1);
    pub const VKD3D_SHADER_D3DBC_BOOL_CONSTANT_REGISTER: Self = Self(2);
    pub const VKD3D_SHADER_D3DBC_CONSTANT_REGISTER_FORCE_32BIT: Self = Self(2147483647);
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
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_shader_denormal_mode(pub ::core::ffi::c_uint);
impl vkd3d_shader_denormal_mode {
    pub const VKD3D_SHADER_DENORMAL_MODE_ANY: Self = Self(0);
    pub const VKD3D_SHADER_DENORMAL_MODE_PRESERVE: Self = Self(1);
    pub const VKD3D_SHADER_DENORMAL_MODE_FLUSH_TO_ZERO: Self = Self(2);
    pub const VKD3D_SHADER_DENORMAL_MODE_FORCE_32BIT: Self = Self(2147483647);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_d3dbc_source_info {
    pub r#type: vkd3d_shader_structure_type,
    pub next: *const ::core::ffi::c_void,
    pub texture_dimensions: [vkd3d_shader_resource_type; 6],
    pub shadow_samplers: uint32_t,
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
pub struct vsir_rastout_register(pub ::core::ffi::c_uint);
impl vsir_rastout_register {
    pub const VSIR_RASTOUT_POSITION: Self = Self(0);
    pub const VSIR_RASTOUT_FOG: Self = Self(1);
    pub const VSIR_RASTOUT_POINT_SIZE: Self = Self(2);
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
    pub major_version: ::core::ffi::c_uint,
    pub sysval: vkd3d_shader_sysval_semantic,
    pub r#type: vsir_register_type,
    pub offset: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_3 {
    pub name: *const ::core::ffi::c_char,
    pub usage: vkd3d_decl_usage,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_sm1_parser {
    pub opcode_table: *const vkd3d_sm1_opcode_info,
    pub start: *const uint32_t,
    pub end: *const uint32_t,
    pub ptr: *const uint32_t,
    pub abort: bool,
    pub p: vkd3d_shader_parser,
    pub program: *mut vsir_program,
    pub d3dbc_source_info: *const vkd3d_shader_d3dbc_source_info,
    pub texture_descriptors: uint16_t,
    pub constants: [C2Rust_Unnamed_4; 3],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_4 {
    pub def_mask: [uint32_t; 256],
    pub count: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_sm1_opcode_info {
    pub sm1_opcode: vkd3d_sm1_opcode,
    pub dst_count: ::core::ffi::c_uint,
    pub src_count: ::core::ffi::c_uint,
    pub vkd3d_opcode: vkd3d_shader_opcode,
    pub min_version: C2Rust_Unnamed_5,
    pub max_version: C2Rust_Unnamed_5,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_5 {
    pub major: ::core::ffi::c_uint,
    pub minor: ::core::ffi::c_uint,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_sm1_opcode(pub ::core::ffi::c_uint);
impl vkd3d_sm1_opcode {
    pub const VKD3D_SM1_OP_NOP: Self = Self(0);
    pub const VKD3D_SM1_OP_MOV: Self = Self(1);
    pub const VKD3D_SM1_OP_ADD: Self = Self(2);
    pub const VKD3D_SM1_OP_SUB: Self = Self(3);
    pub const VKD3D_SM1_OP_MAD: Self = Self(4);
    pub const VKD3D_SM1_OP_MUL: Self = Self(5);
    pub const VKD3D_SM1_OP_RCP: Self = Self(6);
    pub const VKD3D_SM1_OP_RSQ: Self = Self(7);
    pub const VKD3D_SM1_OP_DP3: Self = Self(8);
    pub const VKD3D_SM1_OP_DP4: Self = Self(9);
    pub const VKD3D_SM1_OP_MIN: Self = Self(10);
    pub const VKD3D_SM1_OP_MAX: Self = Self(11);
    pub const VKD3D_SM1_OP_SLT: Self = Self(12);
    pub const VKD3D_SM1_OP_SGE: Self = Self(13);
    pub const VKD3D_SM1_OP_EXP: Self = Self(14);
    pub const VKD3D_SM1_OP_LOG: Self = Self(15);
    pub const VKD3D_SM1_OP_LIT: Self = Self(16);
    pub const VKD3D_SM1_OP_DST: Self = Self(17);
    pub const VKD3D_SM1_OP_LRP: Self = Self(18);
    pub const VKD3D_SM1_OP_FRC: Self = Self(19);
    pub const VKD3D_SM1_OP_M4x4: Self = Self(20);
    pub const VKD3D_SM1_OP_M4x3: Self = Self(21);
    pub const VKD3D_SM1_OP_M3x4: Self = Self(22);
    pub const VKD3D_SM1_OP_M3x3: Self = Self(23);
    pub const VKD3D_SM1_OP_M3x2: Self = Self(24);
    pub const VKD3D_SM1_OP_CALL: Self = Self(25);
    pub const VKD3D_SM1_OP_CALLNZ: Self = Self(26);
    pub const VKD3D_SM1_OP_LOOP: Self = Self(27);
    pub const VKD3D_SM1_OP_RET: Self = Self(28);
    pub const VKD3D_SM1_OP_ENDLOOP: Self = Self(29);
    pub const VKD3D_SM1_OP_LABEL: Self = Self(30);
    pub const VKD3D_SM1_OP_DCL: Self = Self(31);
    pub const VKD3D_SM1_OP_POW: Self = Self(32);
    pub const VKD3D_SM1_OP_CRS: Self = Self(33);
    pub const VKD3D_SM1_OP_SGN: Self = Self(34);
    pub const VKD3D_SM1_OP_ABS: Self = Self(35);
    pub const VKD3D_SM1_OP_NRM: Self = Self(36);
    pub const VKD3D_SM1_OP_SINCOS: Self = Self(37);
    pub const VKD3D_SM1_OP_REP: Self = Self(38);
    pub const VKD3D_SM1_OP_ENDREP: Self = Self(39);
    pub const VKD3D_SM1_OP_IF: Self = Self(40);
    pub const VKD3D_SM1_OP_IFC: Self = Self(41);
    pub const VKD3D_SM1_OP_ELSE: Self = Self(42);
    pub const VKD3D_SM1_OP_ENDIF: Self = Self(43);
    pub const VKD3D_SM1_OP_BREAK: Self = Self(44);
    pub const VKD3D_SM1_OP_BREAKC: Self = Self(45);
    pub const VKD3D_SM1_OP_MOVA: Self = Self(46);
    pub const VKD3D_SM1_OP_DEFB: Self = Self(47);
    pub const VKD3D_SM1_OP_DEFI: Self = Self(48);
    pub const VKD3D_SM1_OP_TEXCOORD: Self = Self(64);
    pub const VKD3D_SM1_OP_TEXKILL: Self = Self(65);
    pub const VKD3D_SM1_OP_TEX: Self = Self(66);
    pub const VKD3D_SM1_OP_TEXBEM: Self = Self(67);
    pub const VKD3D_SM1_OP_TEXBEML: Self = Self(68);
    pub const VKD3D_SM1_OP_TEXREG2AR: Self = Self(69);
    pub const VKD3D_SM1_OP_TEXREG2GB: Self = Self(70);
    pub const VKD3D_SM1_OP_TEXM3x2PAD: Self = Self(71);
    pub const VKD3D_SM1_OP_TEXM3x2TEX: Self = Self(72);
    pub const VKD3D_SM1_OP_TEXM3x3PAD: Self = Self(73);
    pub const VKD3D_SM1_OP_TEXM3x3TEX: Self = Self(74);
    pub const VKD3D_SM1_OP_TEXM3x3DIFF: Self = Self(75);
    pub const VKD3D_SM1_OP_TEXM3x3SPEC: Self = Self(76);
    pub const VKD3D_SM1_OP_TEXM3x3VSPEC: Self = Self(77);
    pub const VKD3D_SM1_OP_EXPP: Self = Self(78);
    pub const VKD3D_SM1_OP_LOGP: Self = Self(79);
    pub const VKD3D_SM1_OP_CND: Self = Self(80);
    pub const VKD3D_SM1_OP_DEF: Self = Self(81);
    pub const VKD3D_SM1_OP_TEXREG2RGB: Self = Self(82);
    pub const VKD3D_SM1_OP_TEXDP3TEX: Self = Self(83);
    pub const VKD3D_SM1_OP_TEXM3x2DEPTH: Self = Self(84);
    pub const VKD3D_SM1_OP_TEXDP3: Self = Self(85);
    pub const VKD3D_SM1_OP_TEXM3x3: Self = Self(86);
    pub const VKD3D_SM1_OP_TEXDEPTH: Self = Self(87);
    pub const VKD3D_SM1_OP_CMP: Self = Self(88);
    pub const VKD3D_SM1_OP_BEM: Self = Self(89);
    pub const VKD3D_SM1_OP_DP2ADD: Self = Self(90);
    pub const VKD3D_SM1_OP_DSX: Self = Self(91);
    pub const VKD3D_SM1_OP_DSY: Self = Self(92);
    pub const VKD3D_SM1_OP_TEXLDD: Self = Self(93);
    pub const VKD3D_SM1_OP_SETP: Self = Self(94);
    pub const VKD3D_SM1_OP_TEXLDL: Self = Self(95);
    pub const VKD3D_SM1_OP_BREAKP: Self = Self(96);
    pub const VKD3D_SM1_OP_PHASE: Self = Self(65533);
    pub const VKD3D_SM1_OP_COMMENT: Self = Self(65534);
    pub const VKD3D_SM1_OP_END: Self = Self(65535);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct d3dbc_instruction {
    pub opcode: vkd3d_sm1_opcode,
    pub flags: uint32_t,
    pub coissue: bool,
    pub semantic: d3dbc_semantic,
    pub immconst: d3dbc_immediate_constant,
    pub predicated: bool,
    pub predicate: d3dbc_src_operand,
    pub dst: [d3dbc_dst_operand; 1],
    pub dst_rel_addr: [d3dbc_src_operand; 1],
    pub dst_count: ::core::ffi::c_uint,
    pub src: [d3dbc_src_operand; 4],
    pub src_rel_addr: [d3dbc_src_operand; 4],
    pub src_count: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct d3dbc_src_operand {
    pub o: d3dbc_operand,
    pub swizzle: uint32_t,
    pub modifiers: vkd3d_shader_src_modifier,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct d3dbc_operand {
    pub r#type: d3dbc_register_type,
    pub index: ::core::ffi::c_uint,
    pub has_rel_addr: bool,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct d3dbc_register_type(pub ::core::ffi::c_uint);
impl d3dbc_register_type {
    pub const D3DBC_REGISTER_INVALID: Self = Self(0);
    pub const D3DBC_REGISTER_TEMP: Self = Self(1);
    pub const D3DBC_REGISTER_INPUT: Self = Self(2);
    pub const D3DBC_REGISTER_CONST: Self = Self(3);
    pub const D3DBC_REGISTER_ADDR: Self = Self(4);
    pub const D3DBC_REGISTER_TEXTURE: Self = Self(5);
    pub const D3DBC_REGISTER_RASTOUT: Self = Self(6);
    pub const D3DBC_REGISTER_ATTROUT: Self = Self(7);
    pub const D3DBC_REGISTER_TEXCRDOUT: Self = Self(8);
    pub const D3DBC_REGISTER_OUTPUT: Self = Self(9);
    pub const D3DBC_REGISTER_CONSTINT: Self = Self(10);
    pub const D3DBC_REGISTER_COLOROUT: Self = Self(11);
    pub const D3DBC_REGISTER_DEPTHOUT: Self = Self(12);
    pub const D3DBC_REGISTER_SAMPLER: Self = Self(13);
    pub const D3DBC_REGISTER_CONSTBOOL: Self = Self(14);
    pub const D3DBC_REGISTER_LOOP: Self = Self(15);
    pub const D3DBC_REGISTER_MISCTYPE: Self = Self(16);
    pub const D3DBC_REGISTER_LABEL: Self = Self(17);
    pub const D3DBC_REGISTER_PREDICATE: Self = Self(18);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct d3dbc_dst_operand {
    pub o: d3dbc_operand,
    pub write_mask: uint32_t,
    pub modifiers: vkd3d_shader_dst_modifier,
    pub shift: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union d3dbc_immediate_constant {
    pub f32: [::core::ffi::c_float; 4],
    pub i32: [int32_t; 4],
    pub b32: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct d3dbc_semantic {
    pub usage: vkd3d_decl_usage,
    pub usage_idx: ::core::ffi::c_uint,
    pub resource_type: vkd3d_sm1_resource_type,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_sm1_resource_type(pub ::core::ffi::c_uint);
impl vkd3d_sm1_resource_type {
    pub const VKD3D_SM1_RESOURCE_UNKNOWN: Self = Self(0);
    pub const VKD3D_SM1_RESOURCE_TEXTURE_1D: Self = Self(1);
    pub const VKD3D_SM1_RESOURCE_TEXTURE_2D: Self = Self(2);
    pub const VKD3D_SM1_RESOURCE_TEXTURE_CUBE: Self = Self(3);
    pub const VKD3D_SM1_RESOURCE_TEXTURE_3D: Self = Self(4);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_sm1_address_mode_type(pub ::core::ffi::c_uint);
impl vkd3d_sm1_address_mode_type {
    pub const VKD3D_SM1_ADDRESS_MODE_ABSOLUTE: Self = Self(0);
    pub const VKD3D_SM1_ADDRESS_MODE_RELATIVE: Self = Self(1);
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_sm1_register_type(pub ::core::ffi::c_uint);
impl vkd3d_sm1_register_type {
    pub const VKD3D_SM1_REG_TEMP: Self = Self(0);
    pub const VKD3D_SM1_REG_INPUT: Self = Self(1);
    pub const VKD3D_SM1_REG_CONST: Self = Self(2);
    pub const VKD3D_SM1_REG_ADDR: Self = Self(3);
    pub const VKD3D_SM1_REG_TEXTURE: Self = Self(3);
    pub const VKD3D_SM1_REG_RASTOUT: Self = Self(4);
    pub const VKD3D_SM1_REG_ATTROUT: Self = Self(5);
    pub const VKD3D_SM1_REG_TEXCRDOUT: Self = Self(6);
    pub const VKD3D_SM1_REG_OUTPUT: Self = Self(6);
    pub const VKD3D_SM1_REG_CONSTINT: Self = Self(7);
    pub const VKD3D_SM1_REG_COLOROUT: Self = Self(8);
    pub const VKD3D_SM1_REG_DEPTHOUT: Self = Self(9);
    pub const VKD3D_SM1_REG_SAMPLER: Self = Self(10);
    pub const VKD3D_SM1_REG_CONST2: Self = Self(11);
    pub const VKD3D_SM1_REG_CONST3: Self = Self(12);
    pub const VKD3D_SM1_REG_CONST4: Self = Self(13);
    pub const VKD3D_SM1_REG_CONSTBOOL: Self = Self(14);
    pub const VKD3D_SM1_REG_LOOP: Self = Self(15);
    pub const VKD3D_SM1_REG_TEMPFLOAT16: Self = Self(16);
    pub const VKD3D_SM1_REG_MISCTYPE: Self = Self(17);
    pub const VKD3D_SM1_REG_LABEL: Self = Self(18);
    pub const VKD3D_SM1_REG_PREDICATE: Self = Self(19);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_struct {
    pub r#type: vkd3d_shader_structure_type,
    pub next: *const ::core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct d3dbc_compiler {
    pub opcode_table: *const vkd3d_sm1_opcode_info,
    pub program: *mut vsir_program,
    pub buffer: vkd3d_bytecode_buffer,
    pub message_context: *mut vkd3d_shader_message_context,
    pub failed: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_6 {
    pub d3dbc_type: vkd3d_sm1_register_type,
    pub vsir_type: vsir_register_type,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_sm1_misc_register(pub ::core::ffi::c_uint);
impl vkd3d_sm1_misc_register {
    pub const VKD3D_SM1_MISC_POSITION: Self = Self(0);
    pub const VKD3D_SM1_MISC_FACE: Self = Self(1);
}
static mut swizzles: [::core::ffi::c_uint; 16] = [0; 16];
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
pub const TAG_CTAB: uint32_t = 'C' as ::core::ffi::c_int as uint32_t
    | ('T' as ::core::ffi::c_int as uint32_t) << 8 as ::core::ffi::c_int
    | ('A' as ::core::ffi::c_int as uint32_t) << 16 as ::core::ffi::c_int
    | ('B' as ::core::ffi::c_int as uint32_t) << 24 as ::core::ffi::c_int;
pub const TAG_TEXT: uint32_t = 'T' as ::core::ffi::c_int as uint32_t
    | ('E' as ::core::ffi::c_int as uint32_t) << 8 as ::core::ffi::c_int
    | ('X' as ::core::ffi::c_int as uint32_t) << 16 as ::core::ffi::c_int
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
unsafe extern "C" fn bitmap_set(
    mut map: *mut uint32_t,
    mut idx: ::core::ffi::c_uint,
) -> bool {
    *map.offset((idx >> 5 as ::core::ffi::c_int) as isize) = (*map
        .offset((idx >> 5 as ::core::ffi::c_int) as isize) as ::core::ffi::c_uint
        | (1 as ::core::ffi::c_uint) << (idx & 0x1f as ::core::ffi::c_uint)) as uint32_t;
    return *map.offset((idx >> 5 as ::core::ffi::c_int) as isize) != 0;
}
#[inline]
unsafe extern "C" fn bitmap_is_set(
    mut map: *const uint32_t,
    mut idx: ::core::ffi::c_uint,
) -> bool {
    return *map.offset((idx >> 5 as ::core::ffi::c_int) as isize)
        & (1 as uint32_t) << (idx & 0x1f as ::core::ffi::c_uint) != 0;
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
pub const VKD3DSP_WRITEMASK_0: ::core::ffi::c_uint = 0x1 as ::core::ffi::c_uint;
pub const VKD3DSP_WRITEMASK_1: ::core::ffi::c_uint = 0x2 as ::core::ffi::c_uint;
pub const VKD3DSP_WRITEMASK_2: ::core::ffi::c_uint = 0x4 as ::core::ffi::c_uint;
pub const VKD3DSP_WRITEMASK_3: ::core::ffi::c_uint = 0x8 as ::core::ffi::c_uint;
pub const VKD3DSP_WRITEMASK_ALL: ::core::ffi::c_uint = 0xf as ::core::ffi::c_uint;
pub const SM1_COLOR_REGISTER_OFFSET: ::core::ffi::c_int = 8 as ::core::ffi::c_int;
pub const SM1_RASTOUT_REGISTER_OFFSET: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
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
unsafe extern "C" fn vkd3d_shader_ver_le(
    mut v: *const vkd3d_shader_version,
    mut major: ::core::ffi::c_uint,
    mut minor: ::core::ffi::c_uint,
) -> bool {
    return ((*v).major as ::core::ffi::c_uint) < major
        || (*v).major as ::core::ffi::c_uint == major
            && (*v).minor as ::core::ffi::c_uint <= minor;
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
unsafe extern "C" fn put_f32(
    mut buffer: *mut vkd3d_bytecode_buffer,
    mut value: ::core::ffi::c_float,
) -> size_t {
    return bytecode_put_bytes(
        buffer,
        &raw mut value as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_float>(),
    );
}
#[inline]
unsafe extern "C" fn bytecode_get_size(
    mut buffer: *mut vkd3d_bytecode_buffer,
) -> size_t {
    return (*buffer).size;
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
unsafe extern "C" fn vsir_swizzle_from_writemask(
    mut writemask: ::core::ffi::c_uint,
) -> uint32_t {
    return swizzles[(writemask & 0xf as ::core::ffi::c_uint) as usize] as uint32_t;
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
pub const VKD3D_SM1_VS: ::core::ffi::c_int = 65534 as ::core::ffi::c_int;
pub const VKD3D_SM1_PS: ::core::ffi::c_int = 65535 as ::core::ffi::c_int;
pub const VKD3D_SM1_DCL_USAGE_SHIFT: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
pub const VKD3D_SM1_DCL_USAGE_MASK: ::core::ffi::c_uint = (0xf as ::core::ffi::c_uint)
    << VKD3D_SM1_DCL_USAGE_SHIFT;
pub const VKD3D_SM1_DCL_USAGE_INDEX_SHIFT: ::core::ffi::c_uint = 16
    as ::core::ffi::c_uint;
pub const VKD3D_SM1_DCL_USAGE_INDEX_MASK: ::core::ffi::c_uint = (0xf
    as ::core::ffi::c_uint) << VKD3D_SM1_DCL_USAGE_INDEX_SHIFT;
pub const VKD3D_SM1_RESOURCE_TYPE_SHIFT: ::core::ffi::c_uint = 27 as ::core::ffi::c_uint;
pub const VKD3D_SM1_RESOURCE_TYPE_MASK: ::core::ffi::c_uint = (0xf
    as ::core::ffi::c_uint) << VKD3D_SM1_RESOURCE_TYPE_SHIFT;
pub const VKD3D_SM1_OPCODE_MASK: ::core::ffi::c_uint = 0xffff as ::core::ffi::c_uint;
pub const VKD3D_SM1_INSTRUCTION_FLAGS_SHIFT: ::core::ffi::c_uint = 16
    as ::core::ffi::c_uint;
pub const VKD3D_SM1_INSTRUCTION_FLAGS_MASK: ::core::ffi::c_uint = (0xff
    as ::core::ffi::c_uint) << VKD3D_SM1_INSTRUCTION_FLAGS_SHIFT;
pub const VKD3D_SM1_INSTRUCTION_LENGTH_SHIFT: ::core::ffi::c_uint = 24
    as ::core::ffi::c_uint;
pub const VKD3D_SM1_INSTRUCTION_LENGTH_MASK: ::core::ffi::c_uint = (0xf
    as ::core::ffi::c_uint) << VKD3D_SM1_INSTRUCTION_LENGTH_SHIFT;
pub const VKD3D_SM1_COISSUE: ::core::ffi::c_uint = (0x1 as ::core::ffi::c_uint)
    << 30 as ::core::ffi::c_uint;
pub const VKD3D_SM1_COMMENT_SIZE_SHIFT: ::core::ffi::c_uint = 16 as ::core::ffi::c_uint;
pub const VKD3D_SM1_COMMENT_SIZE_MASK: ::core::ffi::c_uint = (0x7fff
    as ::core::ffi::c_uint) << VKD3D_SM1_COMMENT_SIZE_SHIFT;
pub const VKD3D_SM1_INSTRUCTION_PREDICATED: ::core::ffi::c_uint = (0x1
    as ::core::ffi::c_uint) << 28 as ::core::ffi::c_uint;
pub const VKD3D_SM1_INSTRUCTION_PARAMETER: ::core::ffi::c_uint = (0x1
    as ::core::ffi::c_uint) << 31 as ::core::ffi::c_uint;
pub const VKD3D_SM1_REGISTER_NUMBER_MASK: ::core::ffi::c_uint = 0x7ff
    as ::core::ffi::c_uint;
pub const VKD3D_SM1_REGISTER_TYPE_SHIFT: ::core::ffi::c_uint = 28 as ::core::ffi::c_uint;
pub const VKD3D_SM1_REGISTER_TYPE_MASK: ::core::ffi::c_uint = (0x7
    as ::core::ffi::c_uint) << VKD3D_SM1_REGISTER_TYPE_SHIFT;
pub const VKD3D_SM1_REGISTER_TYPE_SHIFT2: ::core::ffi::c_uint = 8 as ::core::ffi::c_uint;
pub const VKD3D_SM1_REGISTER_TYPE_MASK2: ::core::ffi::c_uint = (0x18
    as ::core::ffi::c_uint) << VKD3D_SM1_REGISTER_TYPE_SHIFT2;
pub const VKD3D_SM1_ADDRESS_MODE_SHIFT: ::core::ffi::c_uint = 13 as ::core::ffi::c_uint;
pub const VKD3D_SM1_ADDRESS_MODE_MASK: ::core::ffi::c_uint = (0x1 as ::core::ffi::c_uint)
    << VKD3D_SM1_ADDRESS_MODE_SHIFT;
pub const VKD3D_SM1_DST_MODIFIER_SHIFT: ::core::ffi::c_uint = 20 as ::core::ffi::c_uint;
pub const VKD3D_SM1_DST_MODIFIER_MASK: ::core::ffi::c_uint = (0xf as ::core::ffi::c_uint)
    << VKD3D_SM1_DST_MODIFIER_SHIFT;
pub const VKD3D_SM1_DSTSHIFT_SHIFT: ::core::ffi::c_uint = 24 as ::core::ffi::c_uint;
pub const VKD3D_SM1_DSTSHIFT_MASK: ::core::ffi::c_uint = (0xf as ::core::ffi::c_uint)
    << VKD3D_SM1_DSTSHIFT_SHIFT;
pub const VKD3D_SM1_WRITEMASK_SHIFT: ::core::ffi::c_uint = 16 as ::core::ffi::c_uint;
pub const VKD3D_SM1_WRITEMASK_MASK: ::core::ffi::c_uint = (0xf as ::core::ffi::c_uint)
    << VKD3D_SM1_WRITEMASK_SHIFT;
pub const VKD3D_SM1_SWIZZLE_SHIFT: ::core::ffi::c_uint = 16 as ::core::ffi::c_uint;
pub const VKD3D_SM1_SWIZZLE_MASK: ::core::ffi::c_uint = (0xff as ::core::ffi::c_uint)
    << VKD3D_SM1_SWIZZLE_SHIFT;
pub const VKD3D_SM1_SWIZZLE_DEFAULT: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint
    | (1 as ::core::ffi::c_uint) << 2 as ::core::ffi::c_int
    | (2 as ::core::ffi::c_uint) << 4 as ::core::ffi::c_int
    | (3 as ::core::ffi::c_uint) << 6 as ::core::ffi::c_int;
pub const VKD3D_SM1_SRC_MODIFIER_SHIFT: ::core::ffi::c_uint = 24 as ::core::ffi::c_uint;
pub const VKD3D_SM1_SRC_MODIFIER_MASK: ::core::ffi::c_uint = (0xf as ::core::ffi::c_uint)
    << VKD3D_SM1_SRC_MODIFIER_SHIFT;
pub const VKD3D_SM1_END: ::core::ffi::c_uint = 0xffff as ::core::ffi::c_uint;
static mut vs_opcode_table: [vkd3d_sm1_opcode_info; 58] = [
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_NOP,
        dst_count: 0 as ::core::ffi::c_uint,
        src_count: 0 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_NOP,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_MOV,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_MOV,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_MOVA,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_MOVA,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_ADD,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_ADD,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_SUB,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_SUB,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_MAD,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 3 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_MAD,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_MUL,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_MUL,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_RCP,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_RCP,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_RSQ,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_RSQ,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_DP3,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_DP3,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_DP4,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_DP4,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_MIN,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_MIN,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_MAX,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_MAX,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_SLT,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_SLT,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_SGE,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_SGE,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_ABS,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_ABS,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_EXP,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_EXP,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_LOG,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_LOG,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_EXPP,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_EXPP,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_LOGP,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_LOGP,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_LIT,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_LIT,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_DST,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_DST,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_LRP,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 3 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_LRP,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_FRC,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_FRC,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_POW,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_POW,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_CRS,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_CRS,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_SGN,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 3 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_SGN,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 1 as ::core::ffi::c_uint,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_SGN,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_SGN,
        min_version: C2Rust_Unnamed_5 {
            major: 3 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_NRM,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_NRM,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_SINCOS,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 3 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_SINCOS,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 1 as ::core::ffi::c_uint,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_SINCOS,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_SINCOS,
        min_version: C2Rust_Unnamed_5 {
            major: 3 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_M4x4,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_M4x4,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_M4x3,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_M4x3,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_M3x4,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_M3x4,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_M3x3,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_M3x3,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_M3x2,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_M3x2,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_DCL,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 0 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_DCL,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_DEF,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 0 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_DEF,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_DEFB,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 0 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_DEFB,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_DEFI,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 0 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_DEFI,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_REP,
        dst_count: 0 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_REP,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_ENDREP,
        dst_count: 0 as ::core::ffi::c_uint,
        src_count: 0 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_ENDREP,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_IF,
        dst_count: 0 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_IF,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_IFC,
        dst_count: 0 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_IFC,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 1 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_ELSE,
        dst_count: 0 as ::core::ffi::c_uint,
        src_count: 0 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_ELSE,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_ENDIF,
        dst_count: 0 as ::core::ffi::c_uint,
        src_count: 0 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_ENDIF,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_BREAK,
        dst_count: 0 as ::core::ffi::c_uint,
        src_count: 0 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_BREAK,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 1 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_BREAKC,
        dst_count: 0 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_BREAKC,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 1 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_BREAKP,
        dst_count: 0 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_BREAKP,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 1 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_CALL,
        dst_count: 0 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_CALL,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_CALLNZ,
        dst_count: 0 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_CALLNZ,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_LOOP,
        dst_count: 0 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_LOOP,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_RET,
        dst_count: 0 as ::core::ffi::c_uint,
        src_count: 0 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_RET,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_ENDLOOP,
        dst_count: 0 as ::core::ffi::c_uint,
        src_count: 0 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_ENDLOOP,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_LABEL,
        dst_count: 0 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_LABEL,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_SETP,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_SETP,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 1 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_TEXLDL,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_TEXLDL,
        min_version: C2Rust_Unnamed_5 {
            major: 3 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode(0 as ::core::ffi::c_int as ::core::ffi::c_uint),
        dst_count: 0 as ::core::ffi::c_uint,
        src_count: 0 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_INVALID,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
];
static mut ps_opcode_table: [vkd3d_sm1_opcode_info; 80] = [
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_NOP,
        dst_count: 0 as ::core::ffi::c_uint,
        src_count: 0 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_NOP,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_MOV,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_MOV,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_ADD,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_ADD,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_SUB,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_SUB,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_MAD,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 3 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_MAD,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_MUL,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_MUL,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_RCP,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_RCP,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_RSQ,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_RSQ,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_DP3,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_DP3,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_DP4,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_DP4,
        min_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 2 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_MIN,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_MIN,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_MAX,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_MAX,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_ABS,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_ABS,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_EXP,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_EXP,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_LOG,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_LOG,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_LRP,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 3 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_LRP,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_FRC,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_FRC,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_CND,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 3 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_CND,
        min_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 4 as ::core::ffi::c_uint,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_CMP,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 3 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_CMP,
        min_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 2 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_POW,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_POW,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_CRS,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_CRS,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_NRM,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_NRM,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_SINCOS,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 3 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_SINCOS,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 1 as ::core::ffi::c_uint,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_SINCOS,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_SINCOS,
        min_version: C2Rust_Unnamed_5 {
            major: 3 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_DP2ADD,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 3 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_DP2ADD,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_M4x4,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_M4x4,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_M4x3,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_M4x3,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_M3x4,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_M3x4,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_M3x3,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_M3x3,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_M3x2,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_M3x2,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_DCL,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 0 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_DCL,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_DEF,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 0 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_DEF,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_DEFB,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 0 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_DEFB,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_DEFI,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 0 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_DEFI,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 1 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_REP,
        dst_count: 0 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_REP,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 1 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_ENDREP,
        dst_count: 0 as ::core::ffi::c_uint,
        src_count: 0 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_ENDREP,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 1 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_IF,
        dst_count: 0 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_IF,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 1 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_IFC,
        dst_count: 0 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_IFC,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 1 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_ELSE,
        dst_count: 0 as ::core::ffi::c_uint,
        src_count: 0 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_ELSE,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 1 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_ENDIF,
        dst_count: 0 as ::core::ffi::c_uint,
        src_count: 0 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_ENDIF,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 1 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_BREAK,
        dst_count: 0 as ::core::ffi::c_uint,
        src_count: 0 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_BREAK,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 1 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_BREAKC,
        dst_count: 0 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_BREAKC,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 1 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_BREAKP,
        dst_count: 0 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_BREAKP,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 1 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_CALL,
        dst_count: 0 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_CALL,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 1 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_CALLNZ,
        dst_count: 0 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_CALLNZ,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 1 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_LOOP,
        dst_count: 0 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_LOOP,
        min_version: C2Rust_Unnamed_5 {
            major: 3 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_RET,
        dst_count: 0 as ::core::ffi::c_uint,
        src_count: 0 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_RET,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 1 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_ENDLOOP,
        dst_count: 0 as ::core::ffi::c_uint,
        src_count: 0 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_ENDLOOP,
        min_version: C2Rust_Unnamed_5 {
            major: 3 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_LABEL,
        dst_count: 0 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_LABEL,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 1 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_TEXCOORD,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 0 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_TEXCOORD,
        min_version: C2Rust_Unnamed_5 {
            major: 0 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 3 as ::core::ffi::c_uint,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_TEXCOORD,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_TEXCRD,
        min_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 4 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 4 as ::core::ffi::c_uint,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_TEXKILL,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 0 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_TEXKILL,
        min_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_TEX,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 0 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_TEX,
        min_version: C2Rust_Unnamed_5 {
            major: 0 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 3 as ::core::ffi::c_uint,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_TEX,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_TEXLD,
        min_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 4 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 4 as ::core::ffi::c_uint,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_TEX,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_TEXLD,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_TEXBEM,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_TEXBEM,
        min_version: C2Rust_Unnamed_5 {
            major: 0 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 3 as ::core::ffi::c_uint,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_TEXBEML,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_TEXBEML,
        min_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 3 as ::core::ffi::c_uint,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_TEXREG2AR,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_TEXREG2AR,
        min_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 3 as ::core::ffi::c_uint,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_TEXREG2GB,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_TEXREG2GB,
        min_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 3 as ::core::ffi::c_uint,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_TEXREG2RGB,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_TEXREG2RGB,
        min_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 2 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 3 as ::core::ffi::c_uint,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_TEXM3x2PAD,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_TEXM3x2PAD,
        min_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 3 as ::core::ffi::c_uint,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_TEXM3x2TEX,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_TEXM3x2TEX,
        min_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 3 as ::core::ffi::c_uint,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_TEXM3x3PAD,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_TEXM3x3PAD,
        min_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 3 as ::core::ffi::c_uint,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_TEXM3x3DIFF,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_TEXM3x3DIFF,
        min_version: C2Rust_Unnamed_5 {
            major: 0 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_TEXM3x3SPEC,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_TEXM3x3SPEC,
        min_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 3 as ::core::ffi::c_uint,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_TEXM3x3VSPEC,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_TEXM3x3VSPEC,
        min_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 3 as ::core::ffi::c_uint,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_TEXM3x3TEX,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_TEXM3x3TEX,
        min_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 3 as ::core::ffi::c_uint,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_TEXDP3TEX,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_TEXDP3TEX,
        min_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 2 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 3 as ::core::ffi::c_uint,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_TEXM3x2DEPTH,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_TEXM3x2DEPTH,
        min_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 3 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 3 as ::core::ffi::c_uint,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_TEXDP3,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_TEXDP3,
        min_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 2 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 3 as ::core::ffi::c_uint,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_TEXM3x3,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_TEXM3x3,
        min_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 2 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 3 as ::core::ffi::c_uint,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_TEXDEPTH,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 0 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_TEXDEPTH,
        min_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 4 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 4 as ::core::ffi::c_uint,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_BEM,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_BEM,
        min_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 4 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 4 as ::core::ffi::c_uint,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_DSX,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_DSX,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 1 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_DSY,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 1 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_DSY,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 1 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_TEXLDD,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 4 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_TEXLDD,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 1 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_SETP,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_SETP,
        min_version: C2Rust_Unnamed_5 {
            major: 2 as ::core::ffi::c_uint,
            minor: 1 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_TEXLDL,
        dst_count: 1 as ::core::ffi::c_uint,
        src_count: 2 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_TEXLDL,
        min_version: C2Rust_Unnamed_5 {
            major: 3 as ::core::ffi::c_uint,
            minor: 0 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_PHASE,
        dst_count: 0 as ::core::ffi::c_uint,
        src_count: 0 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_PHASE,
        min_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 4 as ::core::ffi::c_uint,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 1 as ::core::ffi::c_uint,
            minor: 4 as ::core::ffi::c_uint,
        },
    },
    vkd3d_sm1_opcode_info {
        sm1_opcode: vkd3d_sm1_opcode(0 as ::core::ffi::c_int as ::core::ffi::c_uint),
        dst_count: 0 as ::core::ffi::c_uint,
        src_count: 0 as ::core::ffi::c_uint,
        vkd3d_opcode: vkd3d_shader_opcode::VSIR_OP_INVALID,
        min_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
        max_version: C2Rust_Unnamed_5 {
            major: 0,
            minor: 0,
        },
    },
];
static mut register_types: [C2Rust_Unnamed_6; 19] = [
    C2Rust_Unnamed_6 {
        d3dbc_type: vkd3d_sm1_register_type::VKD3D_SM1_REG_TEMP,
        vsir_type: vsir_register_type::VSIR_REGISTER_TEMP,
    },
    C2Rust_Unnamed_6 {
        d3dbc_type: vkd3d_sm1_register_type::VKD3D_SM1_REG_INPUT,
        vsir_type: vsir_register_type::VSIR_REGISTER_INPUT,
    },
    C2Rust_Unnamed_6 {
        d3dbc_type: vkd3d_sm1_register_type::VKD3D_SM1_REG_CONST,
        vsir_type: vsir_register_type::VSIR_REGISTER_CONST,
    },
    C2Rust_Unnamed_6 {
        d3dbc_type: vkd3d_sm1_register_type::VKD3D_SM1_REG_ADDR,
        vsir_type: vsir_register_type::VSIR_REGISTER_ADDR,
    },
    C2Rust_Unnamed_6 {
        d3dbc_type: vkd3d_sm1_register_type::VKD3D_SM1_REG_TEXTURE,
        vsir_type: vsir_register_type::VSIR_REGISTER_TEXTURE,
    },
    C2Rust_Unnamed_6 {
        d3dbc_type: vkd3d_sm1_register_type::VKD3D_SM1_REG_RASTOUT,
        vsir_type: vsir_register_type::VSIR_REGISTER_RASTOUT,
    },
    C2Rust_Unnamed_6 {
        d3dbc_type: vkd3d_sm1_register_type::VKD3D_SM1_REG_ATTROUT,
        vsir_type: vsir_register_type::VSIR_REGISTER_ATTROUT,
    },
    C2Rust_Unnamed_6 {
        d3dbc_type: vkd3d_sm1_register_type::VKD3D_SM1_REG_OUTPUT,
        vsir_type: vsir_register_type::VSIR_REGISTER_OUTPUT,
    },
    C2Rust_Unnamed_6 {
        d3dbc_type: vkd3d_sm1_register_type::VKD3D_SM1_REG_TEXCRDOUT,
        vsir_type: vsir_register_type::VSIR_REGISTER_TEXCRDOUT,
    },
    C2Rust_Unnamed_6 {
        d3dbc_type: vkd3d_sm1_register_type::VKD3D_SM1_REG_CONSTINT,
        vsir_type: vsir_register_type::VSIR_REGISTER_CONSTINT,
    },
    C2Rust_Unnamed_6 {
        d3dbc_type: vkd3d_sm1_register_type::VKD3D_SM1_REG_COLOROUT,
        vsir_type: vsir_register_type::VSIR_REGISTER_COLOROUT,
    },
    C2Rust_Unnamed_6 {
        d3dbc_type: vkd3d_sm1_register_type::VKD3D_SM1_REG_DEPTHOUT,
        vsir_type: vsir_register_type::VSIR_REGISTER_DEPTHOUT,
    },
    C2Rust_Unnamed_6 {
        d3dbc_type: vkd3d_sm1_register_type::VKD3D_SM1_REG_SAMPLER,
        vsir_type: vsir_register_type::VSIR_REGISTER_COMBINED_SAMPLER,
    },
    C2Rust_Unnamed_6 {
        d3dbc_type: vkd3d_sm1_register_type::VKD3D_SM1_REG_CONSTBOOL,
        vsir_type: vsir_register_type::VSIR_REGISTER_CONSTBOOL,
    },
    C2Rust_Unnamed_6 {
        d3dbc_type: vkd3d_sm1_register_type::VKD3D_SM1_REG_LOOP,
        vsir_type: vsir_register_type::VSIR_REGISTER_LOOP,
    },
    C2Rust_Unnamed_6 {
        d3dbc_type: vkd3d_sm1_register_type::VKD3D_SM1_REG_TEMPFLOAT16,
        vsir_type: vsir_register_type::VSIR_REGISTER_TEMPFLOAT16,
    },
    C2Rust_Unnamed_6 {
        d3dbc_type: vkd3d_sm1_register_type::VKD3D_SM1_REG_MISCTYPE,
        vsir_type: vsir_register_type::VSIR_REGISTER_MISCTYPE,
    },
    C2Rust_Unnamed_6 {
        d3dbc_type: vkd3d_sm1_register_type::VKD3D_SM1_REG_LABEL,
        vsir_type: vsir_register_type::VSIR_REGISTER_LABEL,
    },
    C2Rust_Unnamed_6 {
        d3dbc_type: vkd3d_sm1_register_type::VKD3D_SM1_REG_PREDICATE,
        vsir_type: vsir_register_type::VSIR_REGISTER_PREDICATE,
    },
];
static mut resource_type_table: [vkd3d_shader_resource_type; 5] = [
    vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_NONE,
    vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_1D,
    vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_2D,
    vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_CUBE,
    vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_3D,
];
unsafe extern "C" fn read_u32(mut ptr: *mut *const uint32_t) -> uint32_t {
    let c2rust_fresh3 = *ptr;
    *ptr = (*ptr).offset(1);
    return *c2rust_fresh3;
}
unsafe extern "C" fn has_relative_address(mut param: uint32_t) -> bool {
    let mut address_mode: vkd3d_sm1_address_mode_type = vkd3d_sm1_address_mode_type::VKD3D_SM1_ADDRESS_MODE_ABSOLUTE;
    address_mode = vkd3d_sm1_address_mode_type(
        ((param & VKD3D_SM1_ADDRESS_MODE_MASK as uint32_t)
            >> VKD3D_SM1_ADDRESS_MODE_SHIFT) as ::core::ffi::c_uint,
    );
    return address_mode.0
        == vkd3d_sm1_address_mode_type::VKD3D_SM1_ADDRESS_MODE_RELATIVE.0;
}
unsafe extern "C" fn shader_sm1_get_opcode_info(
    mut sm1: *const vkd3d_shader_sm1_parser,
    mut opcode: vkd3d_sm1_opcode,
) -> *const vkd3d_sm1_opcode_info {
    let mut version: *const vkd3d_shader_version = &raw mut (*(*sm1).program)
        .shader_version;
    let mut info: *const vkd3d_sm1_opcode_info = ::core::ptr::null::<
        vkd3d_sm1_opcode_info,
    >();
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    loop {
        let c2rust_fresh4 = i;
        i = i.wrapping_add(1);
        info = (*sm1).opcode_table.offset(c2rust_fresh4 as isize);
        if (*info).vkd3d_opcode.0 == vkd3d_shader_opcode::VSIR_OP_INVALID.0 {
            return ::core::ptr::null::<vkd3d_sm1_opcode_info>();
        }
        if opcode.0 == (*info).sm1_opcode.0
            && vkd3d_shader_ver_ge(
                version,
                (*info).min_version.major,
                (*info).min_version.minor,
            ) as ::core::ffi::c_int != 0
            && (vkd3d_shader_ver_le(
                version,
                (*info).max_version.major,
                (*info).max_version.minor,
            ) as ::core::ffi::c_int != 0 || (*info).max_version.major == 0)
        {
            return info;
        }
    };
}
unsafe extern "C" fn shader_sm1_get_swizzle_component(
    mut swizzle: uint32_t,
    mut idx: ::core::ffi::c_uint,
) -> ::core::ffi::c_uint {
    return (swizzle as ::core::ffi::c_uint
        & (0x3 as ::core::ffi::c_uint) << (2 as ::core::ffi::c_uint).wrapping_mul(idx))
        >> (2 as ::core::ffi::c_uint).wrapping_mul(idx);
}
unsafe extern "C" fn swizzle_from_sm1(mut swizzle: uint32_t) -> uint32_t {
    return vkd3d_shader_create_swizzle(
        vkd3d_shader_swizzle_component(
            shader_sm1_get_swizzle_component(swizzle, 0 as ::core::ffi::c_uint),
        ),
        vkd3d_shader_swizzle_component(
            shader_sm1_get_swizzle_component(swizzle, 1 as ::core::ffi::c_uint),
        ),
        vkd3d_shader_swizzle_component(
            shader_sm1_get_swizzle_component(swizzle, 2 as ::core::ffi::c_uint),
        ),
        vkd3d_shader_swizzle_component(
            shader_sm1_get_swizzle_component(swizzle, 3 as ::core::ffi::c_uint),
        ),
    );
}
unsafe extern "C" fn idx_count_from_reg_type(
    mut reg_type: d3dbc_register_type,
) -> ::core::ffi::c_uint {
    match reg_type {
        d3dbc_register_type::D3DBC_REGISTER_DEPTHOUT
        | d3dbc_register_type::D3DBC_REGISTER_ADDR => return 0 as ::core::ffi::c_uint,
        _ => return 1 as ::core::ffi::c_uint,
    };
}
unsafe extern "C" fn parse_register_type(
    mut sm1: *mut vkd3d_shader_sm1_parser,
    mut param: uint32_t,
    mut index_offset: *mut ::core::ffi::c_uint,
) -> d3dbc_register_type {
    let mut d3dbc_type: vkd3d_sm1_register_type = vkd3d_sm1_register_type(
        ((param & VKD3D_SM1_REGISTER_TYPE_MASK as uint32_t)
            >> VKD3D_SM1_REGISTER_TYPE_SHIFT
            | (param & VKD3D_SM1_REGISTER_TYPE_MASK2 as uint32_t)
                >> VKD3D_SM1_REGISTER_TYPE_SHIFT2) as ::core::ffi::c_uint,
    );
    static mut types: [d3dbc_register_type; 20] = [
        d3dbc_register_type::D3DBC_REGISTER_TEMP,
        d3dbc_register_type::D3DBC_REGISTER_INPUT,
        d3dbc_register_type::D3DBC_REGISTER_CONST,
        d3dbc_register_type::D3DBC_REGISTER_INVALID,
        d3dbc_register_type::D3DBC_REGISTER_RASTOUT,
        d3dbc_register_type::D3DBC_REGISTER_ATTROUT,
        d3dbc_register_type::D3DBC_REGISTER_INVALID,
        d3dbc_register_type::D3DBC_REGISTER_CONSTINT,
        d3dbc_register_type::D3DBC_REGISTER_COLOROUT,
        d3dbc_register_type::D3DBC_REGISTER_DEPTHOUT,
        d3dbc_register_type::D3DBC_REGISTER_SAMPLER,
        d3dbc_register_type::D3DBC_REGISTER_INVALID,
        d3dbc_register_type::D3DBC_REGISTER_INVALID,
        d3dbc_register_type::D3DBC_REGISTER_INVALID,
        d3dbc_register_type::D3DBC_REGISTER_CONSTBOOL,
        d3dbc_register_type::D3DBC_REGISTER_LOOP,
        d3dbc_register_type::D3DBC_REGISTER_INVALID,
        d3dbc_register_type::D3DBC_REGISTER_MISCTYPE,
        d3dbc_register_type::D3DBC_REGISTER_LABEL,
        d3dbc_register_type::D3DBC_REGISTER_PREDICATE,
    ];
    *index_offset = 0 as ::core::ffi::c_uint;
    if d3dbc_type.0 == vkd3d_sm1_register_type::VKD3D_SM1_REG_CONST2.0 {
        *index_offset = 2048 as ::core::ffi::c_uint;
        return d3dbc_register_type::D3DBC_REGISTER_CONST;
    }
    if d3dbc_type.0 == vkd3d_sm1_register_type::VKD3D_SM1_REG_CONST3.0 {
        *index_offset = 4096 as ::core::ffi::c_uint;
        return d3dbc_register_type::D3DBC_REGISTER_CONST;
    }
    if d3dbc_type.0 == vkd3d_sm1_register_type::VKD3D_SM1_REG_CONST4.0 {
        *index_offset = 6144 as ::core::ffi::c_uint;
        return d3dbc_register_type::D3DBC_REGISTER_CONST;
    }
    if d3dbc_type.0 == vkd3d_sm1_register_type::VKD3D_SM1_REG_ADDR.0 {
        return d3dbc_register_type(
            (if (*(*sm1).program).shader_version.r#type.0
                == vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL.0
            {
                d3dbc_register_type::D3DBC_REGISTER_TEXTURE.0 as ::core::ffi::c_int
            } else {
                d3dbc_register_type::D3DBC_REGISTER_ADDR.0 as ::core::ffi::c_int
            }) as ::core::ffi::c_uint,
        );
    }
    if d3dbc_type.0 == vkd3d_sm1_register_type::VKD3D_SM1_REG_TEXCRDOUT.0 {
        return d3dbc_register_type(
            (if vkd3d_shader_ver_ge(
                &raw mut (*(*sm1).program).shader_version,
                3 as ::core::ffi::c_uint,
                0 as ::core::ffi::c_uint,
            ) as ::core::ffi::c_int != 0
            {
                d3dbc_register_type::D3DBC_REGISTER_OUTPUT.0 as ::core::ffi::c_int
            } else {
                d3dbc_register_type::D3DBC_REGISTER_TEXCRDOUT.0 as ::core::ffi::c_int
            }) as ::core::ffi::c_uint,
        );
    }
    if (d3dbc_type.0 as uint32_t as usize)
        < ::core::mem::size_of::<[d3dbc_register_type; 20]>()
            .wrapping_div(::core::mem::size_of::<d3dbc_register_type>())
    {
        return types[d3dbc_type.0 as usize];
    }
    return d3dbc_register_type::D3DBC_REGISTER_INVALID;
}
unsafe extern "C" fn d3dbc_parse_operand(
    mut parser: *mut vkd3d_shader_sm1_parser,
    mut operand: *mut d3dbc_operand,
    mut token: uint32_t,
) {
    let mut index_offset: ::core::ffi::c_uint = 0;
    (*operand).r#type = parse_register_type(parser, token, &raw mut index_offset);
    (*operand).index = (index_offset as uint32_t)
        .wrapping_add(token & VKD3D_SM1_REGISTER_NUMBER_MASK as uint32_t)
        as ::core::ffi::c_uint;
    (*operand).has_rel_addr = has_relative_address(token);
}
unsafe extern "C" fn d3dbc_parse_src_operand(
    mut parser: *mut vkd3d_shader_sm1_parser,
    mut src: *mut d3dbc_src_operand,
    mut token: uint32_t,
) {
    d3dbc_parse_operand(parser, &raw mut (*src).o, token);
    (*src).swizzle = swizzle_from_sm1(
        (token & VKD3D_SM1_SWIZZLE_MASK as uint32_t) >> VKD3D_SM1_SWIZZLE_SHIFT,
    );
    (*src).modifiers = vkd3d_shader_src_modifier(
        ((token & VKD3D_SM1_SRC_MODIFIER_MASK as uint32_t)
            >> VKD3D_SM1_SRC_MODIFIER_SHIFT) as ::core::ffi::c_uint,
    );
}
unsafe extern "C" fn d3dbc_parse_dst_operand(
    mut parser: *mut vkd3d_shader_sm1_parser,
    mut dst: *mut d3dbc_dst_operand,
    mut token: uint32_t,
) {
    d3dbc_parse_operand(parser, &raw mut (*dst).o, token);
    (*dst).write_mask = (token & VKD3D_SM1_WRITEMASK_MASK as uint32_t)
        >> VKD3D_SM1_WRITEMASK_SHIFT;
    (*dst).modifiers = vkd3d_shader_dst_modifier(
        ((token & VKD3D_SM1_DST_MODIFIER_MASK as uint32_t)
            >> VKD3D_SM1_DST_MODIFIER_SHIFT) as ::core::ffi::c_uint,
    );
    (*dst).shift = ((token & VKD3D_SM1_DSTSHIFT_MASK as uint32_t)
        >> VKD3D_SM1_DSTSHIFT_SHIFT) as ::core::ffi::c_uint;
}
unsafe extern "C" fn find_signature_element(
    mut signature: *const vsir_signature,
    mut semantic_name: *const ::core::ffi::c_char,
    mut semantic_index: ::core::ffi::c_uint,
) -> *mut vsir_signature_element {
    let mut e: *mut vsir_signature_element = (*signature).elements;
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < (*signature).element_count {
        if ascii_strcasecmp((*e.offset(i as isize)).semantic_name, semantic_name) == 0
            && (*e.offset(i as isize)).semantic_index == semantic_index
        {
            return e.offset(i as isize);
        }
        i = i.wrapping_add(1);
    }
    return ::core::ptr::null_mut::<vsir_signature_element>();
}
unsafe extern "C" fn find_signature_element_by_register_index(
    mut signature: *const vsir_signature,
    mut register_index: ::core::ffi::c_uint,
) -> *mut vsir_signature_element {
    let mut e: *mut vsir_signature_element = (*signature).elements;
    let mut i: ::core::ffi::c_uint = 0;
    i = 0 as ::core::ffi::c_uint;
    while i < (*signature).element_count {
        if (*e.offset(i as isize)).register_index == register_index {
            return e.offset(i as isize);
        }
        i = i.wrapping_add(1);
    }
    return ::core::ptr::null_mut::<vsir_signature_element>();
}
unsafe extern "C" fn make_mask_contiguous(
    mut mask: ::core::ffi::c_uint,
) -> ::core::ffi::c_uint {
    static mut table: [::core::ffi::c_uint; 16] = [
        0 as ::core::ffi::c_uint,
        0x1 as ::core::ffi::c_uint,
        0x2 as ::core::ffi::c_uint,
        0x3 as ::core::ffi::c_uint,
        0x4 as ::core::ffi::c_uint,
        0x7 as ::core::ffi::c_uint,
        0x6 as ::core::ffi::c_uint,
        0x7 as ::core::ffi::c_uint,
        0x8 as ::core::ffi::c_uint,
        0xf as ::core::ffi::c_uint,
        0xe as ::core::ffi::c_uint,
        0xf as ::core::ffi::c_uint,
        0xc as ::core::ffi::c_uint,
        0xf as ::core::ffi::c_uint,
        0xe as ::core::ffi::c_uint,
        0xf as ::core::ffi::c_uint,
    ];
    if !((mask as usize)
        < ::core::mem::size_of::<[::core::ffi::c_uint; 16]>()
            .wrapping_div(::core::mem::size_of::<::core::ffi::c_uint>()))
    {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"make_mask_contiguous\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"mask < ARRAY_SIZE(table)\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    return table[mask as usize];
}
unsafe extern "C" fn add_signature_element(
    mut sm1: *mut vkd3d_shader_sm1_parser,
    mut output: bool,
    mut name: *const ::core::ffi::c_char,
    mut index: ::core::ffi::c_uint,
    mut sysval: vkd3d_shader_sysval_semantic,
    mut register_index: ::core::ffi::c_uint,
    mut is_dcl: bool,
    mut mask: ::core::ffi::c_uint,
    mut dst_modifiers: uint32_t,
) -> bool {
    let mut program: *mut vsir_program = (*sm1).program;
    let mut element: *mut vsir_signature_element = ::core::ptr::null_mut::<
        vsir_signature_element,
    >();
    let mut signature: *mut vsir_signature = ::core::ptr::null_mut::<vsir_signature>();
    if output {
        signature = &raw mut (*program).output_signature;
    } else {
        signature = &raw mut (*program).input_signature;
    }
    element = find_signature_element(signature, name, index);
    if !element.is_null() {
        (*crate::required(element)).mask = make_mask_contiguous((*crate::required(element)).mask | mask);
        if !is_dcl {
            (*crate::required(element)).used_mask |= mask;
        }
        return r#true != 0;
    }
    if !vkd3d_array_reserve(
        &raw mut (*signature).elements as *mut *mut ::core::ffi::c_void,
        &raw mut (*signature).elements_capacity,
        (*signature).element_count.wrapping_add(1 as ::core::ffi::c_uint) as size_t,
        ::core::mem::size_of::<vsir_signature_element>(),
    ) {
        return r#false != 0;
    }
    let c2rust_fresh2 = (*signature).element_count;
    (*signature).element_count = (*signature).element_count.wrapping_add(1);
    element = (*signature).elements.offset(c2rust_fresh2 as isize);
    memset(
        element as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<vsir_signature_element>(),
    );
    (*crate::required(element)).semantic_name = vkd3d_strdup(name);
    if (*crate::required(element)).semantic_name.is_null() {
        return r#false != 0;
    }
    (*crate::required(element)).semantic_index = index;
    (*crate::required(element)).sysval_semantic = sysval;
    (*crate::required(element)).component_type = vkd3d_shader_component_type::VKD3D_SHADER_COMPONENT_FLOAT;
    (*crate::required(element)).register_index = register_index;
    (*crate::required(element)).target_location = register_index;
    (*crate::required(element)).register_count = 1 as ::core::ffi::c_uint;
    (*crate::required(element)).mask = make_mask_contiguous(mask);
    (*crate::required(element)).used_mask = if is_dcl as ::core::ffi::c_int != 0 {
        0 as ::core::ffi::c_uint
    } else {
        mask
    };
    if (*program).shader_version.r#type.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL.0
        && !output
    {
        (*crate::required(element)).interpolation_mode = vkd3d_shader_interpolation_mode(
            (if dst_modifiers
                & vkd3d_shader_dst_modifier::VKD3DSPDM_MSAMPCENTROID.0
                    as ::core::ffi::c_int as uint32_t != 0
            {
                vkd3d_shader_interpolation_mode::VKD3DSIM_LINEAR_CENTROID.0
                    as ::core::ffi::c_int
            } else {
                vkd3d_shader_interpolation_mode::VKD3DSIM_LINEAR.0 as ::core::ffi::c_int
            }) as ::core::ffi::c_uint,
        );
    }
    return r#true != 0;
}
unsafe extern "C" fn add_signature_mask(
    mut sm1: *mut vkd3d_shader_sm1_parser,
    mut output: bool,
    mut register_index: ::core::ffi::c_uint,
    mut mask: ::core::ffi::c_uint,
) {
    let mut program: *mut vsir_program = (*sm1).program;
    let mut element: *mut vsir_signature_element = ::core::ptr::null_mut::<
        vsir_signature_element,
    >();
    let mut signature: *mut vsir_signature = ::core::ptr::null_mut::<vsir_signature>();
    if output {
        signature = &raw mut (*program).output_signature;
    } else {
        signature = &raw mut (*program).input_signature;
    }
    element = find_signature_element_by_register_index(signature, register_index);
    if element.is_null() {
        vkd3d_shader_parser_warning_(
            &raw mut (*sm1).p,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_D3DBC_UNDECLARED_SEMANTIC,
            b"add_signature_mask\0".as_ptr() as *const ::core::ffi::c_char,
            b"%s register %u was used without being declared.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (if output as ::core::ffi::c_int != 0 {
                        b"Output\0".as_ptr() as *const ::core::ffi::c_char
                    } else {
                        b"Input\0".as_ptr() as *const ::core::ffi::c_char
                    }) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (register_index) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return;
    }
    (*crate::required(element)).used_mask |= mask;
    if (*program).normalisation_level.0
        >= vsir_normalisation_level::VSIR_NORMALISED_SM4.0
    {
        (*crate::required(element)).used_mask &= (*crate::required(element)).mask;
    }
}
unsafe extern "C" fn add_signature_element_from_operand(
    mut sm1: *mut vkd3d_shader_sm1_parser,
    mut reg: *const vsir_operand,
    mut is_dcl: bool,
    mut mask: ::core::ffi::c_uint,
    mut dst_modifiers: uint32_t,
) -> bool {
    let mut version: *const vkd3d_shader_version = &raw mut (*(*sm1).program)
        .shader_version;
    let mut register_index: ::core::ffi::c_uint = if (*reg).idx_count
        > 0 as ::core::ffi::c_uint
    {
        (*reg).idx[0usize].offset
    } else {
        0 as ::core::ffi::c_uint
    };
    let mut e: *mut vsir_signature_element = ::core::ptr::null_mut::<
        vsir_signature_element,
    >();
    match (*reg).r#type {
        vsir_register_type::VSIR_REGISTER_TEMP => {
            if (*version).r#type.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL.0
                && (*version).major as ::core::ffi::c_int == 1 as ::core::ffi::c_int
                && register_index == 0
            {
                return add_signature_element(
                    sm1,
                    r#true != 0,
                    b"COLOR\0".as_ptr() as *const ::core::ffi::c_char,
                    0 as ::core::ffi::c_uint,
                    vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_TARGET,
                    0 as ::core::ffi::c_uint,
                    is_dcl,
                    mask,
                    dst_modifiers,
                );
            }
            return r#true != 0;
        }
        vsir_register_type::VSIR_REGISTER_INPUT => {
            if (*version).r#type.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL.0
                && ((*version).major as ::core::ffi::c_int) < 3 as ::core::ffi::c_int
            {
                return add_signature_element(
                    sm1,
                    r#false != 0,
                    b"COLOR\0".as_ptr() as *const ::core::ffi::c_char,
                    register_index,
                    vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_NONE,
                    (SM1_COLOR_REGISTER_OFFSET as ::core::ffi::c_uint)
                        .wrapping_add(register_index),
                    is_dcl,
                    mask,
                    dst_modifiers,
                );
            }
            if (*reg).idx_count > 0 as ::core::ffi::c_uint
                && !(*reg).idx[0usize].rel_addr.is_null()
            {
                let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
                let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class,
                    b"add_signature_element_from_operand\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Indirect addressing detected, adding used_mask %#x to all input elements.\n\0"
                        .as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: (mask) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
                let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
                while i < (*(*sm1).program).input_signature.element_count {
                    e = (*(*sm1).program).input_signature.elements.offset(i as isize);
                    (*e).used_mask |= mask & (*e).mask;
                    i = i.wrapping_add(1);
                }
                return r#true != 0;
            }
            add_signature_mask(sm1, r#false != 0, register_index, mask);
            return r#true != 0;
        }
        vsir_register_type::VSIR_REGISTER_TEXTURE => {
            return add_signature_element(
                sm1,
                r#false != 0,
                b"TEXCOORD\0".as_ptr() as *const ::core::ffi::c_char,
                register_index,
                vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_NONE,
                register_index,
                is_dcl,
                mask,
                dst_modifiers,
            );
        }
        vsir_register_type::VSIR_REGISTER_TEXCRDOUT => {
            return add_signature_element(
                sm1,
                r#true != 0,
                b"TEXCOORD\0".as_ptr() as *const ::core::ffi::c_char,
                register_index,
                vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_NONE,
                register_index,
                is_dcl,
                mask,
                dst_modifiers,
            );
        }
        vsir_register_type::VSIR_REGISTER_OUTPUT => {
            if (*version).r#type.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX.0 {
                add_signature_mask(sm1, r#true != 0, register_index, mask);
                return r#true != 0;
            }
        }
        vsir_register_type::VSIR_REGISTER_ATTROUT => {}
        vsir_register_type::VSIR_REGISTER_COLOROUT => {
            return add_signature_element(
                sm1,
                r#true != 0,
                b"COLOR\0".as_ptr() as *const ::core::ffi::c_char,
                register_index,
                vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_TARGET,
                register_index,
                is_dcl,
                mask,
                dst_modifiers,
            );
        }
        vsir_register_type::VSIR_REGISTER_DEPTHOUT => {
            return add_signature_element(
                sm1,
                r#true != 0,
                b"DEPTH\0".as_ptr() as *const ::core::ffi::c_char,
                0 as ::core::ffi::c_uint,
                vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_DEPTH,
                register_index,
                is_dcl,
                0x1 as ::core::ffi::c_uint,
                dst_modifiers,
            );
        }
        vsir_register_type::VSIR_REGISTER_RASTOUT => {
            match register_index {
                0 => {
                    return add_signature_element(
                        sm1,
                        r#true != 0,
                        b"POSITION\0".as_ptr() as *const ::core::ffi::c_char,
                        0 as ::core::ffi::c_uint,
                        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_POSITION,
                        (SM1_RASTOUT_REGISTER_OFFSET as ::core::ffi::c_uint)
                            .wrapping_add(register_index),
                        is_dcl,
                        mask,
                        dst_modifiers,
                    );
                }
                1 => {
                    return add_signature_element(
                        sm1,
                        r#true != 0,
                        b"FOG\0".as_ptr() as *const ::core::ffi::c_char,
                        0 as ::core::ffi::c_uint,
                        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_NONE,
                        (SM1_RASTOUT_REGISTER_OFFSET as ::core::ffi::c_uint)
                            .wrapping_add(register_index),
                        is_dcl,
                        0x1 as ::core::ffi::c_uint,
                        dst_modifiers,
                    );
                }
                2 => {
                    return add_signature_element(
                        sm1,
                        r#true != 0,
                        b"PSIZE\0".as_ptr() as *const ::core::ffi::c_char,
                        0 as ::core::ffi::c_uint,
                        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_NONE,
                        (SM1_RASTOUT_REGISTER_OFFSET as ::core::ffi::c_uint)
                            .wrapping_add(register_index),
                        is_dcl,
                        0x1 as ::core::ffi::c_uint,
                        dst_modifiers,
                    );
                }
                _ => {
                    vkd3d_shader_parser_error_(
                        &raw mut (*sm1).p,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_D3DBC_INVALID_REGISTER_INDEX,
                        b"add_signature_element_from_operand\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Invalid rasterizer output index %u.\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                integer: (register_index) as u32 as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                    return r#true != 0;
                }
            }
        }
        vsir_register_type::VSIR_REGISTER_MISCTYPE => {
            match register_index {
                0 => {
                    return add_signature_element(
                        sm1,
                        r#false != 0,
                        b"VPOS\0".as_ptr() as *const ::core::ffi::c_char,
                        0 as ::core::ffi::c_uint,
                        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_POSITION,
                        register_index,
                        is_dcl,
                        mask,
                        dst_modifiers,
                    );
                }
                1 => {
                    return add_signature_element(
                        sm1,
                        r#false != 0,
                        b"VFACE\0".as_ptr() as *const ::core::ffi::c_char,
                        0 as ::core::ffi::c_uint,
                        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_IS_FRONT_FACE,
                        register_index,
                        is_dcl,
                        0x1 as ::core::ffi::c_uint,
                        dst_modifiers,
                    );
                }
                _ => {
                    vkd3d_shader_parser_error_(
                        &raw mut (*sm1).p,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_D3DBC_INVALID_REGISTER_INDEX,
                        b"add_signature_element_from_operand\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        b"Invalid miscellaneous fragment input index %u.\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        [
                            crate::c2rust_stable_varargs::Slot {
                                integer: (register_index) as u32 as u64,
                            },
                        ]
                            .as_ptr(),
                    );
                    return r#true != 0;
                }
            }
        }
        _ => return r#true != 0,
    }
    return add_signature_element(
        sm1,
        r#true != 0,
        b"COLOR\0".as_ptr() as *const ::core::ffi::c_char,
        register_index,
        vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_NONE,
        (SM1_COLOR_REGISTER_OFFSET as ::core::ffi::c_uint).wrapping_add(register_index),
        is_dcl,
        mask,
        dst_modifiers,
    );
}
unsafe extern "C" fn add_signature_element_from_semantic(
    mut sm1: *mut vkd3d_shader_sm1_parser,
    mut semantic: *const vkd3d_shader_semantic,
) -> bool {
    let mut version: *const vkd3d_shader_version = &raw mut (*(*sm1).program)
        .shader_version;
    let mut sysval: vkd3d_shader_sysval_semantic = vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_NONE;
    let mut reg: *const vsir_operand = &raw const (*semantic).resource.reg.reg;
    let mut mask: ::core::ffi::c_uint = (*semantic).resource.reg.write_mask
        as ::core::ffi::c_uint;
    let mut modifiers: uint32_t = (*semantic).resource.reg.modifiers;
    let mut output: bool = false;
    static mut sm1_semantic_names: [[::core::ffi::c_char; 13]; 14] = unsafe {
        [
            ::core::mem::transmute::<
                [u8; 13],
                [::core::ffi::c_char; 13],
            >(*b"POSITION\0\0\0\0\0"),
            ::core::mem::transmute::<
                [u8; 13],
                [::core::ffi::c_char; 13],
            >(*b"BLENDWEIGHT\0\0"),
            ::core::mem::transmute::<
                [u8; 13],
                [::core::ffi::c_char; 13],
            >(*b"BLENDINDICES\0"),
            ::core::mem::transmute::<
                [u8; 13],
                [::core::ffi::c_char; 13],
            >(*b"NORMAL\0\0\0\0\0\0\0"),
            ::core::mem::transmute::<
                [u8; 13],
                [::core::ffi::c_char; 13],
            >(*b"PSIZE\0\0\0\0\0\0\0\0"),
            ::core::mem::transmute::<
                [u8; 13],
                [::core::ffi::c_char; 13],
            >(*b"TEXCOORD\0\0\0\0\0"),
            ::core::mem::transmute::<
                [u8; 13],
                [::core::ffi::c_char; 13],
            >(*b"TANGENT\0\0\0\0\0\0"),
            ::core::mem::transmute::<
                [u8; 13],
                [::core::ffi::c_char; 13],
            >(*b"BINORMAL\0\0\0\0\0"),
            ::core::mem::transmute::<
                [u8; 13],
                [::core::ffi::c_char; 13],
            >(*b"TESSFACTOR\0\0\0"),
            ::core::mem::transmute::<
                [u8; 13],
                [::core::ffi::c_char; 13],
            >(*b"POSITIONT\0\0\0\0"),
            ::core::mem::transmute::<
                [u8; 13],
                [::core::ffi::c_char; 13],
            >(*b"COLOR\0\0\0\0\0\0\0\0"),
            ::core::mem::transmute::<
                [u8; 13],
                [::core::ffi::c_char; 13],
            >(*b"FOG\0\0\0\0\0\0\0\0\0\0"),
            ::core::mem::transmute::<
                [u8; 13],
                [::core::ffi::c_char; 13],
            >(*b"DEPTH\0\0\0\0\0\0\0\0"),
            ::core::mem::transmute::<
                [u8; 13],
                [::core::ffi::c_char; 13],
            >(*b"SAMPLE\0\0\0\0\0\0\0"),
        ]
    };
    if (*reg).r#type.0 == vsir_register_type::VSIR_REGISTER_OUTPUT.0 {
        output = r#true != 0;
    } else if (*reg).r#type.0 == vsir_register_type::VSIR_REGISTER_INPUT.0
        || (*reg).r#type.0 == vsir_register_type::VSIR_REGISTER_TEXTURE.0
    {
        output = r#false != 0;
    } else {
        return add_signature_element_from_operand(sm1, reg, r#true != 0, mask, modifiers)
    }
    if (*version).r#type.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL.0
        && (*version).major as ::core::ffi::c_int == 2 as ::core::ffi::c_int
    {
        return add_signature_element_from_operand(
            sm1,
            reg,
            r#true != 0,
            mask,
            modifiers,
        );
    }
    if (*version).r#type.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX.0
        && output as ::core::ffi::c_int != 0
        && (*semantic).usage.0 == vkd3d_decl_usage::VKD3D_DECL_USAGE_POSITION.0
    {
        sysval = vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_POSITION;
    }
    return add_signature_element(
        sm1,
        output,
        &raw const *(&raw const sm1_semantic_names as *const [::core::ffi::c_char; 13])
            .offset((*semantic).usage.0 as isize) as *const ::core::ffi::c_char,
        (*semantic).usage_idx,
        sysval,
        (*reg).idx[0usize].offset,
        r#true != 0,
        mask,
        modifiers,
    );
}
unsafe extern "C" fn record_constant_register(
    mut sm1: *mut vkd3d_shader_sm1_parser,
    mut set: vkd3d_shader_d3dbc_constant_register,
    mut index: uint32_t,
    mut from_def: bool,
) {
    (*sm1).constants[set.0 as usize].count = if (*sm1).constants[set.0 as usize].count
        >= index.wrapping_add(1 as uint32_t)
    {
        (*sm1).constants[set.0 as usize].count
    } else {
        index.wrapping_add(1 as uint32_t)
    };
    if from_def {
        if !(index.wrapping_div(32 as uint32_t) as usize
            <= ::core::mem::size_of::<[uint32_t; 256]>()
                .wrapping_div(::core::mem::size_of::<uint32_t>()))
        {
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"record_constant_register\0".as_ptr() as *const ::core::ffi::c_char,
                b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (b"(index / 32) <= ARRAY_SIZE(sm1->constants[set].def_mask)\0"
                            .as_ptr() as *const ::core::ffi::c_char)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
        bitmap_set(
            &raw mut (*(&raw mut (*sm1).constants as *mut C2Rust_Unnamed_4)
                .offset(set.0 as isize))
                .def_mask as *mut uint32_t,
            index as ::core::ffi::c_uint,
        );
    }
}
unsafe extern "C" fn d3dbc_get_src_register_count(
    mut opcode: vkd3d_shader_opcode,
    mut src_idx: ::core::ffi::c_uint,
) -> ::core::ffi::c_uint {
    match opcode {
        vkd3d_shader_opcode::VSIR_OP_M3x2 => {
            return (if src_idx == 1 as ::core::ffi::c_uint {
                2 as ::core::ffi::c_int
            } else {
                1 as ::core::ffi::c_int
            }) as ::core::ffi::c_uint;
        }
        vkd3d_shader_opcode::VSIR_OP_M3x3 | vkd3d_shader_opcode::VSIR_OP_M4x3 => {
            return (if src_idx == 1 as ::core::ffi::c_uint {
                3 as ::core::ffi::c_int
            } else {
                1 as ::core::ffi::c_int
            }) as ::core::ffi::c_uint;
        }
        vkd3d_shader_opcode::VSIR_OP_M3x4 | vkd3d_shader_opcode::VSIR_OP_M4x4 => {
            return (if src_idx == 1 as ::core::ffi::c_uint {
                4 as ::core::ffi::c_int
            } else {
                1 as ::core::ffi::c_int
            }) as ::core::ffi::c_uint;
        }
        _ => return 1 as ::core::ffi::c_uint,
    };
}
unsafe extern "C" fn d3dbc_scan_register(
    mut d3dbc: *mut vkd3d_shader_sm1_parser,
    mut reg0: *const vsir_operand,
    mut mask: ::core::ffi::c_uint,
    mut from_def: bool,
    mut count: ::core::ffi::c_uint,
) {
    let mut program: *mut vsir_program = (*d3dbc).program;
    let mut reg: vsir_operand = *reg0;
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while i < count {
        let mut register_index: uint32_t = reg.idx[0usize].offset as uint32_t;
        match reg.r#type {
            vsir_register_type::VSIR_REGISTER_TEMP => {
                (*program).temp_count = (if (*program).temp_count as uint32_t
                    >= register_index.wrapping_add(1 as uint32_t)
                {
                    (*program).temp_count as uint32_t
                } else {
                    register_index.wrapping_add(1 as uint32_t)
                }) as ::core::ffi::c_uint;
            }
            vsir_register_type::VSIR_REGISTER_CONST => {
                record_constant_register(
                    d3dbc,
                    vkd3d_shader_d3dbc_constant_register::VKD3D_SHADER_D3DBC_FLOAT_CONSTANT_REGISTER,
                    register_index,
                    from_def,
                );
            }
            vsir_register_type::VSIR_REGISTER_CONSTINT => {
                record_constant_register(
                    d3dbc,
                    vkd3d_shader_d3dbc_constant_register::VKD3D_SHADER_D3DBC_INT_CONSTANT_REGISTER,
                    register_index,
                    from_def,
                );
            }
            vsir_register_type::VSIR_REGISTER_CONSTBOOL => {
                record_constant_register(
                    d3dbc,
                    vkd3d_shader_d3dbc_constant_register::VKD3D_SHADER_D3DBC_BOOL_CONSTANT_REGISTER,
                    register_index,
                    from_def,
                );
            }
            vsir_register_type::VSIR_REGISTER_DEPTHOUT => {
                bitmap_set(
                    &raw mut (*program).io_dcls as *mut uint32_t,
                    vsir_register_type::VSIR_REGISTER_DEPTHOUT.0,
                );
            }
            vsir_register_type::VSIR_REGISTER_RASTOUT => {
                if register_index
                    == vsir_rastout_register::VSIR_RASTOUT_POINT_SIZE.0
                        as ::core::ffi::c_int as uint32_t
                {
                    (*program).has_point_size = r#true != 0;
                }
                if register_index
                    == vsir_rastout_register::VSIR_RASTOUT_FOG.0 as ::core::ffi::c_int
                        as uint32_t
                {
                    (*program).has_fog = r#true != 0;
                }
            }
            _ => {}
        }
        add_signature_element_from_operand(
            d3dbc,
            &raw mut reg,
            r#false != 0,
            mask,
            0 as uint32_t,
        );
        reg.idx[0usize].offset = reg.idx[0usize].offset.wrapping_add(1);
        i = i.wrapping_add(1);
    }
}
unsafe extern "C" fn d3dbc_add_combined_sampler_descriptor(
    mut d3dbc: *mut vkd3d_shader_sm1_parser,
    mut sampler_idx: ::core::ffi::c_uint,
    mut resource_type: vkd3d_shader_resource_type,
) {
    let mut source_info: *const vkd3d_shader_d3dbc_source_info = (*d3dbc)
        .d3dbc_source_info;
    let mut range: vsir_register_range = vsir_register_range {
        space: 0,
        first: sampler_idx,
        last: sampler_idx,
    };
    let mut program: *mut vsir_program = (*d3dbc).program;
    let mut d: *mut vsir_descriptor = ::core::ptr::null_mut::<vsir_descriptor>();
    if vsir_program_add_descriptor(
            program,
            vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_SRV,
            sampler_idx,
            &raw mut range,
            resource_type,
            vsir_data_type::VSIR_DATA_F32,
        )
        .is_null()
    {
        vkd3d_shader_parser_error_(
            &raw mut (*d3dbc).p,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_D3DBC_OUT_OF_MEMORY,
            b"d3dbc_add_combined_sampler_descriptor\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Failed to create SRV descriptor for combined sampler %u.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (sampler_idx) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    }
    d = vsir_program_add_descriptor(
        program,
        vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_SAMPLER,
        sampler_idx,
        &raw mut range,
        vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_NONE,
        vsir_data_type::VSIR_DATA_UNUSED,
    );
    if d.is_null() {
        vkd3d_shader_parser_error_(
            &raw mut (*d3dbc).p,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_D3DBC_OUT_OF_MEMORY,
            b"d3dbc_add_combined_sampler_descriptor\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Failed to create sampler descriptor for combined sampler %u.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (sampler_idx) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    } else if !source_info.is_null()
        && (*source_info).shadow_samplers & (1 as uint32_t) << sampler_idx != 0
    {
        (*d).flags
            |= vkd3d_shader_descriptor_info_flag::VKD3D_SHADER_DESCRIPTOR_INFO_FLAG_SAMPLER_COMPARISON_MODE
                .0;
    }
}
unsafe extern "C" fn shader_sm1_read_param(
    mut sm1: *mut vkd3d_shader_sm1_parser,
    mut ptr: *mut *const uint32_t,
    mut token: *mut uint32_t,
    mut addr_token: *mut uint32_t,
) {
    if *ptr >= (*sm1).end {
        vkd3d_shader_parser_error_(
            &raw mut (*sm1).p,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_D3DBC_UNEXPECTED_EOF,
            b"shader_sm1_read_param\0".as_ptr() as *const ::core::ffi::c_char,
            b"Attempted to read a parameter token, but no more tokens are remaining.\0"
                .as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        (*sm1).abort = r#true != 0;
        *token = 0 as uint32_t;
        return;
    }
    *token = read_u32(ptr);
    if !has_relative_address(*token) {
        return;
    }
    if ((*(*sm1).program).shader_version.major as ::core::ffi::c_int)
        < 2 as ::core::ffi::c_int
    {
        *addr_token = (VKD3D_SM1_INSTRUCTION_PARAMETER
            | ((vkd3d_sm1_register_type::VKD3D_SM1_REG_ADDR.0 as ::core::ffi::c_int)
                << VKD3D_SM1_REGISTER_TYPE_SHIFT2) as ::core::ffi::c_uint
                & VKD3D_SM1_REGISTER_TYPE_MASK2
            | ((vkd3d_sm1_register_type::VKD3D_SM1_REG_ADDR.0 as ::core::ffi::c_int)
                << VKD3D_SM1_REGISTER_TYPE_SHIFT) as ::core::ffi::c_uint
                & VKD3D_SM1_REGISTER_TYPE_MASK
            | VKD3D_SM1_SWIZZLE_DEFAULT << VKD3D_SM1_SWIZZLE_SHIFT) as uint32_t;
        return;
    }
    if *ptr >= (*sm1).end {
        vkd3d_shader_parser_error_(
            &raw mut (*sm1).p,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_D3DBC_UNEXPECTED_EOF,
            b"shader_sm1_read_param\0".as_ptr() as *const ::core::ffi::c_char,
            b"Attempted to read an indirect addressing token, but no more tokens are remaining.\0"
                .as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        (*sm1).abort = r#true != 0;
        *addr_token = 0 as uint32_t;
        return;
    }
    *addr_token = read_u32(ptr);
}
unsafe extern "C" fn shader_sm1_skip_opcode(
    mut sm1: *const vkd3d_shader_sm1_parser,
    mut ptr: *mut *const uint32_t,
    mut opcode_info: *const vkd3d_sm1_opcode_info,
    mut opcode_token: uint32_t,
) {
    let mut length: ::core::ffi::c_uint = 0;
    if (*(*sm1).program).shader_version.major as ::core::ffi::c_int
        >= 2 as ::core::ffi::c_int
    {
        length = ((opcode_token & VKD3D_SM1_INSTRUCTION_LENGTH_MASK as uint32_t)
            >> VKD3D_SM1_INSTRUCTION_LENGTH_SHIFT) as ::core::ffi::c_uint;
        *ptr = (*ptr).offset(length as isize);
        return;
    }
    if (*crate::required(opcode_info)).vkd3d_opcode.0 == vkd3d_shader_opcode::VSIR_OP_DCL.0 {
        *ptr = (*ptr).offset(1 as ::core::ffi::c_int as isize);
    } else if (*crate::required(opcode_info)).vkd3d_opcode.0 == vkd3d_shader_opcode::VSIR_OP_DEF.0 {
        *ptr = (*ptr).offset(4 as ::core::ffi::c_int as isize);
    }
    *ptr = (*ptr)
        .offset(
            (*crate::required(opcode_info)).dst_count.wrapping_add((*crate::required(opcode_info)).src_count) as isize,
        );
}
unsafe extern "C" fn d3dbc_read_src_operand(
    mut parser: *mut vkd3d_shader_sm1_parser,
    mut ptr: *mut *const uint32_t,
    mut src: *mut d3dbc_src_operand,
    mut rel_addr: *mut d3dbc_src_operand,
) {
    let mut token: uint32_t = 0;
    let mut addr_token: uint32_t = 0;
    shader_sm1_read_param(parser, ptr, &raw mut token, &raw mut addr_token);
    if has_relative_address(token) {
        d3dbc_parse_src_operand(parser, rel_addr, addr_token);
        if (*rel_addr).o.has_rel_addr {
            vkd3d_shader_parser_error_(
                &raw mut (*parser).p,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_D3DBC_INVALID_INDIRECT_ADDRESS,
                b"d3dbc_read_src_operand\0".as_ptr() as *const ::core::ffi::c_char,
                b"An indirect address cannot itself have an indirect address.\n\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            (*rel_addr).o.has_rel_addr = r#false != 0;
        }
    }
    d3dbc_parse_src_operand(parser, src, token);
}
unsafe extern "C" fn d3dbc_read_dst_operand(
    mut parser: *mut vkd3d_shader_sm1_parser,
    mut ptr: *mut *const uint32_t,
    mut dst: *mut d3dbc_dst_operand,
    mut rel_addr: *mut d3dbc_src_operand,
) {
    let mut token: uint32_t = 0;
    let mut addr_token: uint32_t = 0;
    shader_sm1_read_param(parser, ptr, &raw mut token, &raw mut addr_token);
    if has_relative_address(token) {
        d3dbc_parse_src_operand(parser, rel_addr, addr_token);
        if (*rel_addr).o.has_rel_addr {
            vkd3d_shader_parser_error_(
                &raw mut (*parser).p,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_D3DBC_INVALID_INDIRECT_ADDRESS,
                b"d3dbc_read_dst_operand\0".as_ptr() as *const ::core::ffi::c_char,
                b"An indirect address cannot itself have an indirect address.\n\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            (*rel_addr).o.has_rel_addr = r#false != 0;
        }
    }
    d3dbc_parse_dst_operand(parser, dst, token);
}
unsafe extern "C" fn shader_sm1_read_semantic(
    mut sm1: *mut vkd3d_shader_sm1_parser,
    mut ptr: *mut *const uint32_t,
    mut semantic: *mut d3dbc_semantic,
) {
    let mut usage_token: uint32_t = 0;
    if *ptr >= (*sm1).end {
        vkd3d_shader_parser_error_(
            &raw mut (*sm1).p,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_D3DBC_UNEXPECTED_EOF,
            b"shader_sm1_read_semantic\0".as_ptr() as *const ::core::ffi::c_char,
            b"Attempted to read a declaration instruction, but not enough tokens are remaining.\0"
                .as_ptr() as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        (*sm1).abort = r#true != 0;
        return;
    }
    usage_token = read_u32(ptr);
    (*semantic).usage = vkd3d_decl_usage(
        ((usage_token & VKD3D_SM1_DCL_USAGE_MASK as uint32_t)
            >> VKD3D_SM1_DCL_USAGE_SHIFT) as ::core::ffi::c_uint,
    );
    (*semantic).usage_idx = ((usage_token & VKD3D_SM1_DCL_USAGE_INDEX_MASK as uint32_t)
        >> VKD3D_SM1_DCL_USAGE_INDEX_SHIFT) as ::core::ffi::c_uint;
    (*semantic).resource_type = vkd3d_sm1_resource_type(
        ((usage_token & VKD3D_SM1_RESOURCE_TYPE_MASK as uint32_t)
            >> VKD3D_SM1_RESOURCE_TYPE_SHIFT) as ::core::ffi::c_uint,
    );
}
unsafe extern "C" fn shader_sm1_read_immconst(
    mut sm1: *mut vkd3d_shader_sm1_parser,
    mut ptr: *mut *const uint32_t,
    mut c: *mut d3dbc_immediate_constant,
    mut opcode: vkd3d_sm1_opcode,
) {
    let mut count: ::core::ffi::c_uint = (if opcode.0
        == vkd3d_sm1_opcode::VKD3D_SM1_OP_DEFB.0
    {
        1 as ::core::ffi::c_int
    } else {
        4 as ::core::ffi::c_int
    }) as ::core::ffi::c_uint;
    if *ptr >= (*sm1).end || (*sm1).end.offset_from(*ptr) < count as isize {
        vkd3d_shader_parser_error_(
            &raw mut (*sm1).p,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_D3DBC_UNEXPECTED_EOF,
            b"shader_sm1_read_immconst\0".as_ptr() as *const ::core::ffi::c_char,
            b"Attempted to read a constant definition, but not enough tokens are remaining. %zu token(s) available, %u required.\0"
                .as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*sm1).end.offset_from(*ptr)) as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (count) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        (*sm1).abort = r#true != 0;
        return;
    }
    memcpy(
        c as *mut ::core::ffi::c_void,
        *ptr as *const ::core::ffi::c_void,
        (count as size_t).wrapping_mul(::core::mem::size_of::<uint32_t>()),
    );
    *ptr = (*ptr).offset(count as isize);
}
unsafe extern "C" fn shader_sm1_read_comment(mut sm1: *mut vkd3d_shader_sm1_parser) {
    let mut ptr: *mut *const uint32_t = &raw mut (*sm1).ptr;
    let mut comment: *const ::core::ffi::c_char = ::core::ptr::null::<
        ::core::ffi::c_char,
    >();
    let mut size: ::core::ffi::c_uint = 0;
    let mut remaining: size_t = 0;
    let mut token: uint32_t = 0;
    if *ptr >= (*sm1).end {
        return;
    }
    remaining = (*sm1).end.offset_from(*ptr) as size_t;
    token = **ptr;
    while token & VKD3D_SM1_OPCODE_MASK as uint32_t
        == vkd3d_sm1_opcode::VKD3D_SM1_OP_COMMENT.0 as ::core::ffi::c_int as uint32_t
    {
        size = ((token & VKD3D_SM1_COMMENT_SIZE_MASK as uint32_t)
            >> VKD3D_SM1_COMMENT_SIZE_SHIFT) as ::core::ffi::c_uint;
        remaining = remaining.wrapping_sub(1);
        if size as size_t > remaining {
            vkd3d_shader_parser_error_(
                &raw mut (*sm1).p,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_D3DBC_UNEXPECTED_EOF,
                b"shader_sm1_read_comment\0".as_ptr() as *const ::core::ffi::c_char,
                b"Encountered a %u token comment, but only %zu token(s) is/are remaining.\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (size) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (remaining) as u64,
                    },
                ]
                    .as_ptr(),
            );
            return;
        }
        *ptr = (*ptr).offset(1);
        comment = *ptr as *const ::core::ffi::c_char;
        remaining = remaining.wrapping_sub(size as size_t);
        *ptr = (*ptr).offset(size as isize);
        if size > 1 as ::core::ffi::c_uint && *(comment as *const uint32_t) == TAG_TEXT {
            let mut end: *const ::core::ffi::c_char = comment
                .offset(
                    (size as usize).wrapping_mul(::core::mem::size_of::<uint32_t>())
                        as isize,
                );
            let mut p: *const ::core::ffi::c_char = comment
                .offset(::core::mem::size_of::<uint32_t>() as isize);
            let mut line: *const ::core::ffi::c_char = ::core::ptr::null::<
                ::core::ffi::c_char,
            >();
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"shader_sm1_read_comment\0".as_ptr() as *const ::core::ffi::c_char,
                b"// TEXT\n\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            line = p;
            while line < end {
                p = memchr(
                    line as *const ::core::ffi::c_void,
                    '\n' as ::core::ffi::c_int,
                    end.offset_from(line) as size_t,
                ) as *const ::core::ffi::c_char;
                if p.is_null() {
                    p = end;
                } else {
                    p = p.offset(1);
                }
                let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
                let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_0,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_0,
                    b"shader_sm1_read_comment\0".as_ptr() as *const ::core::ffi::c_char,
                    b"// %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (debugstr_an(line, p.offset_from(line) as size_t))
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                line = p;
            }
        } else {
            if size == 0 {
                break;
            }
            let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
            let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel_1,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class_1,
                b"shader_sm1_read_comment\0".as_ptr() as *const ::core::ffi::c_char,
                b"// %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (debugstr_an(
                            comment,
                            (size as size_t)
                                .wrapping_mul(::core::mem::size_of::<uint32_t>()),
                        )) as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
        if remaining == 0 {
            break;
        }
        token = **ptr;
    }
}
unsafe extern "C" fn d3dbc_update_descriptors(
    mut d3dbc: *mut vkd3d_shader_sm1_parser,
    mut ins: *const vkd3d_shader_instruction,
) {
    let mut r#type: vkd3d_shader_resource_type = vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_2D;
    let mut source_info: *const vkd3d_shader_d3dbc_source_info = ::core::ptr::null::<
        vkd3d_shader_d3dbc_source_info,
    >();
    let mut sampler_idx: ::core::ffi::c_uint = 0;
    match (*ins).opcode {
        vkd3d_shader_opcode::VSIR_OP_TEX
        | vkd3d_shader_opcode::VSIR_OP_TEXBEM
        | vkd3d_shader_opcode::VSIR_OP_TEXBEML
        | vkd3d_shader_opcode::VSIR_OP_TEXDP3TEX
        | vkd3d_shader_opcode::VSIR_OP_TEXLD
        | vkd3d_shader_opcode::VSIR_OP_TEXM3x2TEX
        | vkd3d_shader_opcode::VSIR_OP_TEXM3x3SPEC
        | vkd3d_shader_opcode::VSIR_OP_TEXM3x3TEX
        | vkd3d_shader_opcode::VSIR_OP_TEXM3x3VSPEC
        | vkd3d_shader_opcode::VSIR_OP_TEXREG2AR
        | vkd3d_shader_opcode::VSIR_OP_TEXREG2GB
        | vkd3d_shader_opcode::VSIR_OP_TEXREG2RGB => {
            sampler_idx = (*(*ins).dst.offset(0isize)).reg.idx[0usize].offset;
            if (*d3dbc).texture_descriptors as ::core::ffi::c_uint
                & (1 as ::core::ffi::c_uint) << sampler_idx == 0
            {
                source_info = (*d3dbc).d3dbc_source_info;
                if !source_info.is_null()
                    && (sampler_idx as usize)
                        < ::core::mem::size_of::<[vkd3d_shader_resource_type; 6]>()
                            .wrapping_div(
                                ::core::mem::size_of::<vkd3d_shader_resource_type>(),
                            )
                {
                    r#type = (*source_info).texture_dimensions[sampler_idx as usize];
                }
                d3dbc_add_combined_sampler_descriptor(d3dbc, sampler_idx, r#type);
                (*d3dbc).texture_descriptors = ((*d3dbc).texture_descriptors
                    as ::core::ffi::c_uint | (1 as ::core::ffi::c_uint) << sampler_idx)
                    as uint16_t;
            }
        }
        _ => {}
    };
}
unsafe extern "C" fn shader_sm1_validate_instruction(
    mut sm1: *mut vkd3d_shader_sm1_parser,
    mut ins: *mut vkd3d_shader_instruction,
) {
    if ((*ins).opcode.0 == vkd3d_shader_opcode::VSIR_OP_BREAKP.0
        || (*ins).opcode.0 == vkd3d_shader_opcode::VSIR_OP_IF.0) && (*ins).flags != 0
    {
        vkd3d_shader_parser_warning_(
            &raw mut (*sm1).p,
            vkd3d_shader_error::VKD3D_SHADER_WARNING_D3DBC_IGNORED_INSTRUCTION_FLAGS,
            b"shader_sm1_validate_instruction\0".as_ptr() as *const ::core::ffi::c_char,
            b"Ignoring unexpected instruction flags %#x.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*ins).flags) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        (*ins).flags = 0 as uint32_t;
    }
}
unsafe extern "C" fn mask_from_swizzle(mut swizzle: uint32_t) -> ::core::ffi::c_uint {
    return (1 as ::core::ffi::c_uint)
        << vsir_swizzle_get_component(swizzle, 0 as ::core::ffi::c_uint)
        | (1 as ::core::ffi::c_uint)
            << vsir_swizzle_get_component(swizzle, 1 as ::core::ffi::c_uint)
        | (1 as ::core::ffi::c_uint)
            << vsir_swizzle_get_component(swizzle, 2 as ::core::ffi::c_uint)
        | (1 as ::core::ffi::c_uint)
            << vsir_swizzle_get_component(swizzle, 3 as ::core::ffi::c_uint);
}
unsafe extern "C" fn d3dbc_parse_instruction(
    mut sm1: *mut vkd3d_shader_sm1_parser,
    mut ins: *mut d3dbc_instruction,
    mut ret_opcode_info: *mut *const vkd3d_sm1_opcode_info,
) -> bool {
    let mut opcode_info: *const vkd3d_sm1_opcode_info = ::core::ptr::null::<
        vkd3d_sm1_opcode_info,
    >();
    let mut program: *mut vsir_program = (*sm1).program;
    let mut ptr: *mut *const uint32_t = &raw mut (*sm1).ptr;
    let mut opcode_token: uint32_t = 0;
    let mut p: *const uint32_t = ::core::ptr::null::<uint32_t>();
    let mut i: ::core::ffi::c_uint = 0;
    shader_sm1_read_comment(sm1);
    if *ptr >= (*sm1).end {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"d3dbc_parse_instruction\0".as_ptr() as *const ::core::ffi::c_char,
            b"End of byte-code, failed to read opcode.\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
        );
        return r#false != 0;
    }
    (*sm1).p.location.line = (*sm1).p.location.line.wrapping_add(1);
    opcode_token = read_u32(ptr);
    (*ins).opcode = vkd3d_sm1_opcode(
        (opcode_token & VKD3D_SM1_OPCODE_MASK as uint32_t) as ::core::ffi::c_uint,
    );
    opcode_info = shader_sm1_get_opcode_info(sm1, (*ins).opcode);
    if opcode_info.is_null() {
        vkd3d_shader_parser_error_(
            &raw mut (*sm1).p,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_D3DBC_INVALID_OPCODE,
            b"d3dbc_parse_instruction\0".as_ptr() as *const ::core::ffi::c_char,
            b"Invalid opcode %#x (token 0x%08x, shader version %u.%u).\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (opcode_token & 0xffff as uint32_t) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (opcode_token) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*program).shader_version.major as ::core::ffi::c_int)
                        as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*program).shader_version.minor as ::core::ffi::c_int)
                        as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return r#false != 0;
    }
    *ret_opcode_info = opcode_info;
    (*ins).flags = (opcode_token & VKD3D_SM1_INSTRUCTION_FLAGS_MASK as uint32_t)
        >> VKD3D_SM1_INSTRUCTION_FLAGS_SHIFT;
    (*ins).coissue = opcode_token & VKD3D_SM1_COISSUE as uint32_t != 0;
    (*ins).predicated = opcode_token & VKD3D_SM1_INSTRUCTION_PREDICATED as uint32_t != 0;
    (*ins).dst_count = (*crate::required(opcode_info)).dst_count;
    (*ins).src_count = (*crate::required(opcode_info)).src_count;
    p = *ptr;
    shader_sm1_skip_opcode(sm1, ptr, opcode_info, opcode_token);
    if *ptr > (*sm1).end {
        vkd3d_shader_parser_error_(
            &raw mut (*sm1).p,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_D3DBC_UNEXPECTED_EOF,
            b"d3dbc_parse_instruction\0".as_ptr() as *const ::core::ffi::c_char,
            b"The current instruction ends %zu token(s) past the end of the shader.\0"
                .as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*ptr).offset_from((*sm1).end)) as u64,
                },
            ]
                .as_ptr(),
        );
        return r#false != 0;
    }
    if (*ins).opcode.0 == vkd3d_sm1_opcode::VKD3D_SM1_OP_DCL.0 {
        shader_sm1_read_semantic(sm1, &raw mut p, &raw mut (*ins).semantic);
        d3dbc_read_dst_operand(
            sm1,
            &raw mut p,
            (&raw mut (*ins).dst as *mut d3dbc_dst_operand).offset(0isize),
            (&raw mut (*ins).dst_rel_addr as *mut d3dbc_src_operand).offset(0isize),
        );
    } else if (*ins).opcode.0 == vkd3d_sm1_opcode::VKD3D_SM1_OP_DEF.0
        || (*ins).opcode.0 == vkd3d_sm1_opcode::VKD3D_SM1_OP_DEFI.0
        || (*ins).opcode.0 == vkd3d_sm1_opcode::VKD3D_SM1_OP_DEFB.0
    {
        d3dbc_read_dst_operand(
            sm1,
            &raw mut p,
            (&raw mut (*ins).dst as *mut d3dbc_dst_operand).offset(0isize),
            (&raw mut (*ins).dst_rel_addr as *mut d3dbc_src_operand).offset(0isize),
        );
        shader_sm1_read_immconst(
            sm1,
            &raw mut p,
            &raw mut (*ins).immconst,
            (*ins).opcode,
        );
    } else {
        if (*ins).dst_count != 0 {
            d3dbc_read_dst_operand(
                sm1,
                &raw mut p,
                (&raw mut (*ins).dst as *mut d3dbc_dst_operand).offset(0isize),
                (&raw mut (*ins).dst_rel_addr as *mut d3dbc_src_operand).offset(0isize),
            );
        }
        if (*ins).predicated {
            let mut rel_addr: d3dbc_src_operand = d3dbc_src_operand {
                o: d3dbc_operand {
                    r#type: d3dbc_register_type::D3DBC_REGISTER_INVALID,
                    index: 0,
                    has_rel_addr: false,
                },
                swizzle: 0,
                modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            };
            d3dbc_read_src_operand(
                sm1,
                &raw mut p,
                &raw mut (*ins).predicate,
                &raw mut rel_addr,
            );
            if (*ins).predicate.o.has_rel_addr {
                vkd3d_shader_parser_error_(
                    &raw mut (*sm1).p,
                    vkd3d_shader_error::VKD3D_SHADER_ERROR_D3DBC_INVALID_INDIRECT_ADDRESS,
                    b"d3dbc_parse_instruction\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Invalid indirect address on a predicate register.\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
                (*ins).predicate.o.has_rel_addr = r#false != 0;
            }
        }
        i = 0 as ::core::ffi::c_uint;
        while i < (*ins).src_count {
            d3dbc_read_src_operand(
                sm1,
                &raw mut p,
                (&raw mut (*ins).src as *mut d3dbc_src_operand).offset(i as isize),
                (&raw mut (*ins).src_rel_addr as *mut d3dbc_src_operand)
                    .offset(i as isize),
            );
            i = i.wrapping_add(1);
        }
    }
    if (*sm1).abort {
        (*sm1).abort = r#false != 0;
        return r#false != 0;
    }
    return r#true != 0;
}
unsafe extern "C" fn vsir_operand_from_d3dbc(
    mut parser: *mut vkd3d_shader_sm1_parser,
    mut vsir: *mut vsir_operand,
    mut d3dbc: *const d3dbc_operand,
    mut rel_addr: *const d3dbc_src_operand,
) {
    let mut index_count: ::core::ffi::c_uint = 0;
    static mut types: [vsir_register_type; 19] = [
        vsir_register_type::VSIR_REGISTER_INVALID,
        vsir_register_type::VSIR_REGISTER_TEMP,
        vsir_register_type::VSIR_REGISTER_INPUT,
        vsir_register_type::VSIR_REGISTER_CONST,
        vsir_register_type::VSIR_REGISTER_ADDR,
        vsir_register_type::VSIR_REGISTER_TEXTURE,
        vsir_register_type::VSIR_REGISTER_RASTOUT,
        vsir_register_type::VSIR_REGISTER_ATTROUT,
        vsir_register_type::VSIR_REGISTER_TEXCRDOUT,
        vsir_register_type::VSIR_REGISTER_OUTPUT,
        vsir_register_type::VSIR_REGISTER_CONSTINT,
        vsir_register_type::VSIR_REGISTER_COLOROUT,
        vsir_register_type::VSIR_REGISTER_DEPTHOUT,
        vsir_register_type::VSIR_REGISTER_COMBINED_SAMPLER,
        vsir_register_type::VSIR_REGISTER_CONSTBOOL,
        vsir_register_type::VSIR_REGISTER_LOOP,
        vsir_register_type::VSIR_REGISTER_MISCTYPE,
        vsir_register_type::VSIR_REGISTER_LABEL,
        vsir_register_type::VSIR_REGISTER_PREDICATE,
    ];
    index_count = idx_count_from_reg_type((*d3dbc).r#type);
    vsir_operand_init(
        vsir,
        types[(*d3dbc).r#type.0 as usize],
        vsir_data_type::VSIR_DATA_F32,
        index_count,
    );
    if index_count == 1 as ::core::ffi::c_uint {
        (*vsir).idx[0usize].offset = (*d3dbc).index;
        if (*d3dbc).has_rel_addr {
            if rel_addr.is_null() {
                let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
                let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class,
                    b"vsir_operand_from_d3dbc\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (b"rel_addr\0".as_ptr()
                                as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
            }
            (*vsir).idx[0usize].rel_addr = vsir_program_get_src_operands(
                (*parser).program,
                1 as ::core::ffi::c_uint,
            ) as *mut vsir_src_operand;
            if (*vsir).idx[0usize].rel_addr.is_null() {
                vkd3d_shader_parser_error_(
                    &raw mut (*parser).p,
                    vkd3d_shader_error::VKD3D_SHADER_ERROR_D3DBC_OUT_OF_MEMORY,
                    b"vsir_operand_from_d3dbc\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Out of memory.\0".as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
                (*parser).abort = r#true != 0;
                return;
            }
            vsir_src_operand_from_d3dbc(
                parser,
                (*vsir).idx[0usize].rel_addr,
                rel_addr,
                ::core::ptr::null::<d3dbc_src_operand>(),
            );
        }
    }
    if (*d3dbc).r#type.0 == d3dbc_register_type::D3DBC_REGISTER_SAMPLER.0 {
        (*vsir).dimension = vsir_dimension::VSIR_DIMENSION_NONE;
    } else if (*d3dbc).r#type.0 == d3dbc_register_type::D3DBC_REGISTER_DEPTHOUT.0 {
        (*vsir).dimension = vsir_dimension::VSIR_DIMENSION_SCALAR;
    } else {
        (*vsir).dimension = vsir_dimension::VSIR_DIMENSION_VEC4;
    }
    if (*d3dbc).r#type.0 == d3dbc_register_type::D3DBC_REGISTER_CONSTINT.0 {
        (*vsir).data_type = vsir_data_type::VSIR_DATA_U32;
    } else if (*d3dbc).r#type.0 == d3dbc_register_type::D3DBC_REGISTER_CONSTBOOL.0 {
        (*vsir).data_type = vsir_data_type::VSIR_DATA_BOOL;
    }
}
unsafe extern "C" fn vsir_src_operand_from_d3dbc(
    mut parser: *mut vkd3d_shader_sm1_parser,
    mut vsir: *mut vsir_src_operand,
    mut d3dbc: *const d3dbc_src_operand,
    mut rel_addr: *const d3dbc_src_operand,
) {
    vsir_operand_from_d3dbc(
        parser,
        &raw mut (*vsir).reg,
        &raw const (*crate::required(d3dbc)).o,
        rel_addr,
    );
    (*vsir).modifiers = (*crate::required(d3dbc)).modifiers;
    if (*vsir).reg.dimension.0 == vsir_dimension::VSIR_DIMENSION_VEC4.0 {
        (*vsir).swizzle = (*crate::required(d3dbc)).swizzle;
    } else {
        (*vsir).swizzle = ((vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X.0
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
    };
}
unsafe extern "C" fn vsir_dst_operand_from_d3dbc(
    mut parser: *mut vkd3d_shader_sm1_parser,
    mut vsir: *mut vsir_dst_operand,
    mut d3dbc: *const d3dbc_dst_operand,
    mut rel_addr: *const d3dbc_src_operand,
) {
    vsir_operand_from_d3dbc(
        parser,
        &raw mut (*vsir).reg,
        &raw const (*d3dbc).o,
        rel_addr,
    );
    (*vsir).modifiers = (*d3dbc).modifiers.0 as uint32_t;
    if (*vsir).reg.dimension.0 == vsir_dimension::VSIR_DIMENSION_SCALAR.0 {
        (*vsir).write_mask = VKD3DSP_WRITEMASK_0 as uint32_t;
    } else if (*vsir).reg.dimension.0 == vsir_dimension::VSIR_DIMENSION_VEC4.0 {
        (*vsir).write_mask = (*d3dbc).write_mask;
    } else {
        (*vsir).write_mask = 0 as uint32_t;
    }
    (*vsir).shift = (*d3dbc).shift;
}
unsafe extern "C" fn shader_sm1_read_instruction(
    mut parser: *mut vkd3d_shader_sm1_parser,
    mut d3dbc_ins: *const d3dbc_instruction,
    mut opcode_info: *const vkd3d_sm1_opcode_info,
    mut ins: *mut vkd3d_shader_instruction,
) -> vkd3d_result {
    let mut program: *mut vsir_program = (*parser).program;
    let mut semantic: *mut vkd3d_shader_semantic = ::core::ptr::null_mut::<
        vkd3d_shader_semantic,
    >();
    let mut predicate: *mut vsir_src_operand = ::core::ptr::null_mut::<
        vsir_src_operand,
    >();
    let mut resource_idx: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_uint = 0;
    match (*d3dbc_ins).opcode {
        vkd3d_sm1_opcode::VKD3D_SM1_OP_DCL => {
            vsir_instruction_init(
                ins,
                &raw mut (*parser).p.location,
                vkd3d_shader_opcode::VSIR_OP_DCL,
            );
            semantic = &raw mut (*ins).declaration.semantic;
            (*semantic).usage = (*d3dbc_ins).semantic.usage;
            (*semantic).usage_idx = (*d3dbc_ins).semantic.usage_idx;
            if (*d3dbc_ins).semantic.resource_type.0 as usize
                >= ::core::mem::size_of::<[vkd3d_shader_resource_type; 5]>()
                    .wrapping_div(::core::mem::size_of::<vkd3d_shader_resource_type>())
            {
                vkd3d_shader_parser_error_(
                    &raw mut (*parser).p,
                    vkd3d_shader_error::VKD3D_SHADER_ERROR_D3DBC_INVALID_RESOURCE_TYPE,
                    b"shader_sm1_read_instruction\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Invalid resource type %#x.\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: ((*d3dbc_ins).semantic.resource_type.0) as u32
                                as u64,
                        },
                    ]
                        .as_ptr(),
                );
                (*semantic).resource_type = vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_NONE;
            } else {
                (*semantic).resource_type = resource_type_table[(*d3dbc_ins)
                    .semantic
                    .resource_type
                    .0 as usize];
            }
            i = 0 as ::core::ffi::c_uint;
            while i < 4 as ::core::ffi::c_uint {
                (*semantic).resource_data_type[i as usize] = vsir_data_type::VSIR_DATA_F32;
                i = i.wrapping_add(1);
            }
            vsir_dst_operand_from_d3dbc(
                parser,
                &raw mut (*semantic).resource.reg,
                (&raw const (*d3dbc_ins).dst as *const d3dbc_dst_operand).offset(0isize),
                (&raw const (*d3dbc_ins).dst_rel_addr as *const d3dbc_src_operand)
                    .offset(0isize),
            );
            resource_idx = (*d3dbc_ins).dst[0usize].o.index;
            (*semantic).resource.range.last = resource_idx;
            (*semantic).resource.range.first = (*semantic).resource.range.last;
            add_signature_element_from_semantic(parser, semantic);
            if (*semantic).resource_type.0 != 0 {
                d3dbc_add_combined_sampler_descriptor(
                    parser,
                    resource_idx,
                    (*semantic).resource_type,
                );
                (*parser).texture_descriptors = ((*parser).texture_descriptors
                    as ::core::ffi::c_uint | (1 as ::core::ffi::c_uint) << resource_idx)
                    as uint16_t;
            }
            if (*d3dbc_ins).semantic.usage.0
                == vkd3d_decl_usage::VKD3D_DECL_USAGE_PSIZE.0
            {
                (*(*parser).program).has_point_size = r#true != 0;
            }
        }
        vkd3d_sm1_opcode::VKD3D_SM1_OP_DEF
        | vkd3d_sm1_opcode::VKD3D_SM1_OP_DEFB
        | vkd3d_sm1_opcode::VKD3D_SM1_OP_DEFI => {
            if !vsir_instruction_init_with_params(
                program,
                ins,
                &raw mut (*parser).p.location,
                (*crate::required(opcode_info)).vkd3d_opcode,
                1 as ::core::ffi::c_uint,
                1 as ::core::ffi::c_uint,
            ) {
                return vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY;
            }
            vsir_dst_operand_from_d3dbc(
                parser,
                (*ins).dst.offset(0isize),
                (&raw const (*d3dbc_ins).dst as *const d3dbc_dst_operand).offset(0isize),
                (&raw const (*d3dbc_ins).dst_rel_addr as *const d3dbc_src_operand)
                    .offset(0isize),
            );
            if (*d3dbc_ins).opcode.0 == vkd3d_sm1_opcode::VKD3D_SM1_OP_DEF.0 {
                vsir_src_operand_init(
                    (*ins).src.offset(0isize),
                    vsir_register_type::VSIR_REGISTER_IMMCONST,
                    vsir_data_type::VSIR_DATA_F32,
                    0 as ::core::ffi::c_uint,
                );
                (*(*ins).src.offset(0isize)).reg.dimension = vsir_dimension::VSIR_DIMENSION_VEC4;
                memcpy(
                    &raw mut (*(*ins).src.offset(0isize)).reg.u.immconst_f32
                        as *mut ::core::ffi::c_float as *mut ::core::ffi::c_void,
                    &raw const (*d3dbc_ins).immconst.f32 as *const ::core::ffi::c_float
                        as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<[::core::ffi::c_float; 4]>(),
                );
                (*(*ins).src.offset(0isize)).swizzle = ((vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X
                    .0 as ::core::ffi::c_int)
                    << (8 as ::core::ffi::c_uint).wrapping_mul(0 as ::core::ffi::c_uint)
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
            } else if (*d3dbc_ins).opcode.0 == vkd3d_sm1_opcode::VKD3D_SM1_OP_DEFB.0 {
                vsir_src_operand_init(
                    (*ins).src.offset(0isize),
                    vsir_register_type::VSIR_REGISTER_IMMCONST,
                    vsir_data_type::VSIR_DATA_U32,
                    0 as ::core::ffi::c_uint,
                );
                (*(*ins).src.offset(0isize)).reg.dimension = vsir_dimension::VSIR_DIMENSION_SCALAR;
                (*(*ins).src.offset(0isize)).reg.u.immconst_u32[0usize] = (*d3dbc_ins)
                    .immconst
                    .b32;
            } else if (*d3dbc_ins).opcode.0 == vkd3d_sm1_opcode::VKD3D_SM1_OP_DEFI.0 {
                vsir_src_operand_init(
                    (*ins).src.offset(0isize),
                    vsir_register_type::VSIR_REGISTER_IMMCONST,
                    vsir_data_type::VSIR_DATA_I32,
                    0 as ::core::ffi::c_uint,
                );
                (*(*ins).src.offset(0isize)).reg.dimension = vsir_dimension::VSIR_DIMENSION_VEC4;
                memcpy(
                    &raw mut (*(*ins).src.offset(0isize)).reg.u.immconst_u32
                        as *mut uint32_t as *mut ::core::ffi::c_void,
                    &raw const (*d3dbc_ins).immconst.i32 as *const int32_t
                        as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<[int32_t; 4]>(),
                );
                (*(*ins).src.offset(0isize)).swizzle = ((vkd3d_shader_swizzle_component::VKD3D_SHADER_SWIZZLE_X
                    .0 as ::core::ffi::c_int)
                    << (8 as ::core::ffi::c_uint).wrapping_mul(0 as ::core::ffi::c_uint)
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
            }
            d3dbc_scan_register(
                parser,
                &raw mut (*(*ins).dst.offset(0isize)).reg,
                (*(*ins).dst.offset(0isize)).write_mask as ::core::ffi::c_uint,
                r#true != 0,
                1 as ::core::ffi::c_uint,
            );
        }
        vkd3d_sm1_opcode::VKD3D_SM1_OP_TEXKILL => {
            if !vsir_instruction_init_with_params(
                program,
                ins,
                &raw mut (*parser).p.location,
                (*crate::required(opcode_info)).vkd3d_opcode,
                0 as ::core::ffi::c_uint,
                1 as ::core::ffi::c_uint,
            ) {
                return vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY;
            }
            vsir_operand_from_d3dbc(
                parser,
                &raw mut (*(*ins).src.offset(0isize)).reg,
                &raw const (*(&raw const (*d3dbc_ins).dst as *const d3dbc_dst_operand)
                    .offset(0isize))
                    .o,
                (&raw const (*d3dbc_ins).dst_rel_addr as *const d3dbc_src_operand)
                    .offset(0isize),
            );
            (*(*ins).src.offset(0isize)).swizzle = vsir_swizzle_from_writemask(
                (*d3dbc_ins).dst[0usize].write_mask as ::core::ffi::c_uint,
            );
            d3dbc_scan_register(
                parser,
                &raw mut (*(*ins).src.offset(0isize)).reg,
                mask_from_swizzle((*(*ins).src.offset(0isize)).swizzle),
                r#false != 0,
                1 as ::core::ffi::c_uint,
            );
        }
        _ => {
            if !vsir_instruction_init_with_params(
                program,
                ins,
                &raw mut (*parser).p.location,
                (*crate::required(opcode_info)).vkd3d_opcode,
                (*d3dbc_ins).dst_count,
                (*d3dbc_ins).src_count,
            ) {
                return vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY;
            }
            if (*d3dbc_ins).dst_count != 0 {
                vsir_dst_operand_from_d3dbc(
                    parser,
                    (*ins).dst.offset(0isize),
                    (&raw const (*d3dbc_ins).dst as *const d3dbc_dst_operand)
                        .offset(0isize),
                    (&raw const (*d3dbc_ins).dst_rel_addr as *const d3dbc_src_operand)
                        .offset(0isize),
                );
            }
            i = 0 as ::core::ffi::c_uint;
            while i < (*d3dbc_ins).src_count {
                vsir_src_operand_from_d3dbc(
                    parser,
                    (*ins).src.offset(i as isize),
                    (&raw const (*d3dbc_ins).src as *const d3dbc_src_operand)
                        .offset(i as isize),
                    (&raw const (*d3dbc_ins).src_rel_addr as *const d3dbc_src_operand)
                        .offset(i as isize),
                );
                i = i.wrapping_add(1);
            }
            if (*ins).dst_count != 0 {
                d3dbc_scan_register(
                    parser,
                    &raw mut (*(*ins).dst.offset(0isize)).reg,
                    (*(*ins).dst.offset(0isize)).write_mask as ::core::ffi::c_uint,
                    r#false != 0,
                    1 as ::core::ffi::c_uint,
                );
            }
            i = 0 as ::core::ffi::c_uint;
            while (i as size_t) < (*ins).src_count {
                d3dbc_scan_register(
                    parser,
                    &raw mut (*(*ins).src.offset(i as isize)).reg,
                    mask_from_swizzle((*(*ins).src.offset(i as isize)).swizzle),
                    r#false != 0,
                    d3dbc_get_src_register_count((*ins).opcode, i),
                );
                i = i.wrapping_add(1);
            }
            (*ins).flags = (*d3dbc_ins).flags;
        }
    }
    (*ins).coissue = (*d3dbc_ins).coissue;
    if (*d3dbc_ins).predicated {
        predicate = vsir_program_get_src_operands(program, 1 as ::core::ffi::c_uint);
        (*ins).predicate = predicate;
        if (*ins).predicate.is_null() {
            vkd3d_shader_parser_error_(
                &raw mut (*parser).p,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_D3DBC_OUT_OF_MEMORY,
                b"shader_sm1_read_instruction\0".as_ptr() as *const ::core::ffi::c_char,
                b"Out of memory.\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            return vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY;
        }
        vsir_src_operand_from_d3dbc(
            parser,
            predicate,
            &raw const (*d3dbc_ins).predicate,
            ::core::ptr::null::<d3dbc_src_operand>(),
        );
    }
    if (*program).shader_version.major as ::core::ffi::c_int == 1 as ::core::ffi::c_int {
        d3dbc_update_descriptors(parser, ins);
    }
    shader_sm1_validate_instruction(parser, ins);
    return vkd3d_result::VKD3D_OK;
}
unsafe extern "C" fn shader_sm1_is_end(mut sm1: *mut vkd3d_shader_sm1_parser) -> bool {
    let mut ptr: *mut *const uint32_t = &raw mut (*sm1).ptr;
    shader_sm1_read_comment(sm1);
    if *ptr >= (*sm1).end {
        return r#true != 0;
    }
    if **ptr == VKD3D_SM1_END as uint32_t {
        *ptr = (*ptr).offset(1);
        return r#true != 0;
    }
    return r#false != 0;
}
unsafe extern "C" fn shader_sm1_init(
    mut sm1: *mut vkd3d_shader_sm1_parser,
    mut program: *mut vsir_program,
    mut compile_info: *const vkd3d_shader_compile_info,
    mut message_context: *mut vkd3d_shader_message_context,
) -> vkd3d_result {
    let location: vkd3d_shader_location = vkd3d_shader_location {
        source_name: (*compile_info).source_name,
        line: 0,
        column: 0,
    };
    let mut normalisation_level: vsir_normalisation_level = vsir_normalisation_level::VSIR_NORMALISED_SM1;
    let mut code: *const uint32_t = (*compile_info).source.code as *const uint32_t;
    let mut code_size: size_t = (*compile_info).source.size;
    let mut version: vkd3d_shader_version = vkd3d_shader_version {
        r#type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
        major: 0,
        minor: 0,
    };
    let mut shader_type: uint16_t = 0;
    let mut token_count: size_t = 0;
    (*sm1).d3dbc_source_info = vkd3d_find_struct_(
        (*compile_info).next as *const vkd3d_struct,
        vkd3d_shader_structure_type::VKD3D_SHADER_STRUCTURE_TYPE_D3DBC_SOURCE_INFO,
    ) as *const vkd3d_shader_d3dbc_source_info;
    token_count = code_size.wrapping_div(::core::mem::size_of::<uint32_t>());
    if token_count < 2 as size_t {
        vkd3d_shader_error_(
            message_context,
            &raw const location,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_D3DBC_UNEXPECTED_EOF,
            b"shader_sm1_init\0".as_ptr() as *const ::core::ffi::c_char,
            b"Invalid shader size %zu (token count %zu). At least 2 tokens are required.\0"
                .as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (code_size) as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (token_count) as u64,
                },
            ]
                .as_ptr(),
        );
        return vkd3d_result::VKD3D_ERROR_INVALID_SHADER;
    }
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"shader_sm1_init\0".as_ptr() as *const ::core::ffi::c_char,
        b"Version: 0x%08x.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: (*code.offset(0isize)) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    shader_type = (*code.offset(0isize) >> 16 as ::core::ffi::c_int) as uint16_t;
    version.major = (*code.offset(0isize) >> 8 as ::core::ffi::c_uint & 0xff as uint32_t)
        as uint8_t;
    version.minor = (*code.offset(0isize) >> 0 as ::core::ffi::c_uint & 0xff as uint32_t)
        as uint8_t;
    match shader_type as ::core::ffi::c_int {
        VKD3D_SM1_VS => {
            version.r#type = vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX;
            (*sm1).opcode_table = &raw const vs_opcode_table
                as *const vkd3d_sm1_opcode_info;
        }
        VKD3D_SM1_PS => {
            version.r#type = vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL;
            (*sm1).opcode_table = &raw const ps_opcode_table
                as *const vkd3d_sm1_opcode_info;
        }
        _ => {
            vkd3d_shader_error_(
                message_context,
                &raw const location,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_D3DBC_INVALID_VERSION_TOKEN,
                b"shader_sm1_init\0".as_ptr() as *const ::core::ffi::c_char,
                b"Invalid shader type %#x (token 0x%08x).\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (shader_type as ::core::ffi::c_int) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: (*code.offset(0isize)) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            return vkd3d_result::VKD3D_ERROR_INVALID_SHADER;
        }
    }
    if !vkd3d_shader_ver_le(
        &raw mut version,
        3 as ::core::ffi::c_uint,
        0 as ::core::ffi::c_uint,
    ) {
        vkd3d_shader_error_(
            message_context,
            &raw const location,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_D3DBC_INVALID_VERSION_TOKEN,
            b"shader_sm1_init\0".as_ptr() as *const ::core::ffi::c_char,
            b"Invalid shader version %u.%u (token 0x%08x).\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (version.major as ::core::ffi::c_int) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (version.minor as ::core::ffi::c_int) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: (*code.offset(0isize)) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        return vkd3d_result::VKD3D_ERROR_INVALID_SHADER;
    }
    (*sm1).start = code.offset(1isize);
    (*sm1).end = code.offset(token_count as isize);
    normalisation_level = vsir_normalisation_level::VSIR_NORMALISED_SM1;
    if (*compile_info).target_type.0
        != vkd3d_shader_target_type::VKD3D_SHADER_TARGET_D3D_ASM.0
    {
        normalisation_level = vsir_normalisation_level::VSIR_NORMALISED_SM4;
    }
    if !vsir_program_init(
        program,
        compile_info,
        &raw mut version,
        (if code_size != !(0 as ::core::ffi::c_int as size_t) {
            token_count.wrapping_div(4 as size_t).wrapping_add(4 as size_t)
        } else {
            16 as size_t
        }) as ::core::ffi::c_uint,
        vsir_control_flow_type::VSIR_CF_STRUCTURED,
        normalisation_level,
    ) {
        return vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY;
    }
    (*program).f32_denormal_mode = vkd3d_shader_denormal_mode::VKD3D_SHADER_DENORMAL_MODE_FLUSH_TO_ZERO;
    vkd3d_shader_parser_init(
        &raw mut (*sm1).p,
        message_context,
        (*compile_info).source_name,
    );
    (*sm1).program = program;
    (*sm1).ptr = (*sm1).start;
    return vkd3d_result::VKD3D_OK;
}
unsafe extern "C" fn get_external_constant_count(
    mut sm1: *mut vkd3d_shader_sm1_parser,
    mut set: vkd3d_shader_d3dbc_constant_register,
) -> uint32_t {
    let mut j: ::core::ffi::c_uint = 0;
    j = (*sm1).constants[set.0 as usize].count as ::core::ffi::c_uint;
    while j > 0 as ::core::ffi::c_uint {
        if !bitmap_is_set(
            &raw mut (*(&raw mut (*sm1).constants as *mut C2Rust_Unnamed_4)
                .offset(set.0 as isize))
                .def_mask as *mut uint32_t,
            j.wrapping_sub(1 as ::core::ffi::c_uint),
        ) {
            return j as uint32_t;
        }
        j = j.wrapping_sub(1);
    }
    return 0 as uint32_t;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d3dbc_parse(
    mut compile_info: *const vkd3d_shader_compile_info,
    mut config_flags: uint64_t,
    mut message_context: *mut vkd3d_shader_message_context,
    mut program: *mut vsir_program,
) -> ::core::ffi::c_int {
    let mut sm1: vkd3d_shader_sm1_parser = vkd3d_shader_sm1_parser {
        opcode_table: ::core::ptr::null::<vkd3d_sm1_opcode_info>(),
        start: ::core::ptr::null::<uint32_t>(),
        end: ::core::ptr::null::<uint32_t>(),
        ptr: ::core::ptr::null::<uint32_t>(),
        abort: false,
        p: vkd3d_shader_parser {
            message_context: ::core::ptr::null_mut::<vkd3d_shader_message_context>(),
            location: vkd3d_shader_location {
                source_name: ::core::ptr::null::<::core::ffi::c_char>(),
                line: 0,
                column: 0,
            },
            status: vkd3d_result::VKD3D_OK,
        },
        program: ::core::ptr::null_mut::<vsir_program>(),
        d3dbc_source_info: ::core::ptr::null::<vkd3d_shader_d3dbc_source_info>(),
        texture_descriptors: 0,
        constants: [C2Rust_Unnamed_4 {
            def_mask: [0; 256],
            count: 0,
        }; 3],
    };
    let mut ins: *mut vkd3d_shader_instruction = ::core::ptr::null_mut::<
        vkd3d_shader_instruction,
    >();
    let mut d: *mut vsir_descriptor = ::core::ptr::null_mut::<vsir_descriptor>();
    let mut i: ::core::ffi::c_uint = 0;
    let mut ret: ::core::ffi::c_int = 0;
    ret = shader_sm1_init(&raw mut sm1, program, compile_info, message_context).0;
    if ret < 0 as ::core::ffi::c_int {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"d3dbc_parse\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed to initialise shader parser, ret %d.\n\0".as_ptr()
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
    while !shader_sm1_is_end(&raw mut sm1) {
        let mut opcode_info: *const vkd3d_sm1_opcode_info = ::core::ptr::null::<
            vkd3d_sm1_opcode_info,
        >();
        let mut d3dbc_ins: d3dbc_instruction = d3dbc_instruction {
            opcode: vkd3d_sm1_opcode::VKD3D_SM1_OP_NOP,
            flags: 0,
            coissue: false,
            semantic: d3dbc_semantic {
                usage: vkd3d_decl_usage::VKD3D_DECL_USAGE_POSITION,
                usage_idx: 0,
                resource_type: vkd3d_sm1_resource_type::VKD3D_SM1_RESOURCE_UNKNOWN,
            },
            immconst: d3dbc_immediate_constant {
                f32: [0.; 4],
            },
            predicated: false,
            predicate: d3dbc_src_operand {
                o: d3dbc_operand {
                    r#type: d3dbc_register_type::D3DBC_REGISTER_INVALID,
                    index: 0,
                    has_rel_addr: false,
                },
                swizzle: 0,
                modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            },
            dst: [d3dbc_dst_operand {
                o: d3dbc_operand {
                    r#type: d3dbc_register_type::D3DBC_REGISTER_INVALID,
                    index: 0,
                    has_rel_addr: false,
                },
                write_mask: 0,
                modifiers: vkd3d_shader_dst_modifier::VKD3DSPDM_NONE,
                shift: 0,
            }; 1],
            dst_rel_addr: [d3dbc_src_operand {
                o: d3dbc_operand {
                    r#type: d3dbc_register_type::D3DBC_REGISTER_INVALID,
                    index: 0,
                    has_rel_addr: false,
                },
                swizzle: 0,
                modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            }; 1],
            dst_count: 0,
            src: [d3dbc_src_operand {
                o: d3dbc_operand {
                    r#type: d3dbc_register_type::D3DBC_REGISTER_INVALID,
                    index: 0,
                    has_rel_addr: false,
                },
                swizzle: 0,
                modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            }; 4],
            src_rel_addr: [d3dbc_src_operand {
                o: d3dbc_operand {
                    r#type: d3dbc_register_type::D3DBC_REGISTER_INVALID,
                    index: 0,
                    has_rel_addr: false,
                },
                swizzle: 0,
                modifiers: vkd3d_shader_src_modifier::VKD3DSPSM_NONE,
            }; 4],
            src_count: 0,
        };
        if !d3dbc_parse_instruction(
            &raw mut sm1,
            &raw mut d3dbc_ins,
            &raw mut opcode_info,
        ) {
            let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
            let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel_0,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class_0,
                b"d3dbc_parse\0".as_ptr() as *const ::core::ffi::c_char,
                b"Encountered unrecognised or invalid instruction.\n\0".as_ptr()
                    as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            vsir_program_cleanup(program);
            return vkd3d_result::VKD3D_ERROR_INVALID_SHADER.0;
        }
        ins = vsir_program_append(program);
        if ins.is_null() {
            vkd3d_shader_parser_error_(
                &raw mut sm1.p,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_D3DBC_OUT_OF_MEMORY,
                b"d3dbc_parse\0".as_ptr() as *const ::core::ffi::c_char,
                b"Out of memory.\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            vsir_program_cleanup(program);
            return vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY.0;
        }
        ret = shader_sm1_read_instruction(
                &raw mut sm1,
                &raw mut d3dbc_ins,
                opcode_info,
                ins,
            )
            .0;
        if ret != 0 {
            vsir_program_cleanup(program);
            return ret;
        }
    }
    i = 0 as ::core::ffi::c_uint;
    while i < 3 as ::core::ffi::c_uint {
        let mut range: vsir_register_range = vsir_register_range {
            space: 0 as ::core::ffi::c_uint,
            first: i,
            last: i,
        };
        let mut size: ::core::ffi::c_uint = get_external_constant_count(
            &raw mut sm1,
            vkd3d_shader_d3dbc_constant_register(i),
        ) as ::core::ffi::c_uint;
        if size != 0 {
            d = vsir_program_add_descriptor(
                program,
                vkd3d_shader_descriptor_type::VKD3D_SHADER_DESCRIPTOR_TYPE_CBV,
                i,
                &raw mut range,
                vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_BUFFER,
                vsir_data_type::VSIR_DATA_U32,
            );
            if d.is_null() {
                vkd3d_shader_parser_error_(
                    &raw mut sm1.p,
                    vkd3d_shader_error::VKD3D_SHADER_ERROR_D3DBC_OUT_OF_MEMORY,
                    b"d3dbc_parse\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Failed to create CBV descriptor.\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
            } else {
                (*d).buffer_size = size.wrapping_mul(16 as ::core::ffi::c_uint);
            }
        }
        i = i.wrapping_add(1);
    }
    (*program).normalisation_flags.has_descriptor_info = r#true != 0;
    if vkd3d_debug_channel_get_flags(
        vkd3d_debug_channel_default,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
    ) as ::core::ffi::c_uint
        & (1 as ::core::ffi::c_uint)
            << vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE.0 as ::core::ffi::c_int != 0
    {
        vsir_program_trace(program);
    }
    if ret >= 0 as ::core::ffi::c_int && sm1.p.status.0 < 0 as ::core::ffi::c_int {
        ret = sm1.p.status.0;
    }
    if ret < 0 as ::core::ffi::c_int {
        vsir_program_cleanup(program);
        return ret;
    }
    if (*program).normalisation_level.0
        >= vsir_normalisation_level::VSIR_NORMALISED_SM4.0
    {
        ret = vsir_program_lower_d3dbc(
                program,
                config_flags,
                compile_info,
                message_context,
            )
            .0;
    }
    return ret;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sm1_register_from_semantic_name(
    mut version: *const vkd3d_shader_version,
    mut semantic_name: *const ::core::ffi::c_char,
    mut semantic_index: ::core::ffi::c_uint,
    mut output: bool,
    mut sysval: *mut vkd3d_shader_sysval_semantic,
    mut r#type: *mut vsir_register_type,
    mut reg: *mut ::core::ffi::c_uint,
) -> bool {
    let mut i: ::core::ffi::c_uint = 0;
    static mut register_table: [C2Rust_Unnamed_2; 28] = [
        C2Rust_Unnamed_2 {
            semantic: b"color\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 1 as ::core::ffi::c_uint,
            sysval: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_TARGET,
            r#type: vsir_register_type::VSIR_REGISTER_TEMP,
            offset: 0,
        },
        C2Rust_Unnamed_2 {
            semantic: b"color\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 1 as ::core::ffi::c_uint,
            sysval: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_NONE,
            r#type: vsir_register_type::VSIR_REGISTER_INPUT,
            offset: 0,
        },
        C2Rust_Unnamed_2 {
            semantic: b"texcoord\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 1 as ::core::ffi::c_uint,
            sysval: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_NONE,
            r#type: vsir_register_type::VSIR_REGISTER_TEXTURE,
            offset: 0,
        },
        C2Rust_Unnamed_2 {
            semantic: b"color\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 2 as ::core::ffi::c_uint,
            sysval: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_TARGET,
            r#type: vsir_register_type::VSIR_REGISTER_COLOROUT,
            offset: 0,
        },
        C2Rust_Unnamed_2 {
            semantic: b"depth\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 2 as ::core::ffi::c_uint,
            sysval: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_DEPTH,
            r#type: vsir_register_type::VSIR_REGISTER_DEPTHOUT,
            offset: 0,
        },
        C2Rust_Unnamed_2 {
            semantic: b"sv_depth\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 2 as ::core::ffi::c_uint,
            sysval: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_DEPTH,
            r#type: vsir_register_type::VSIR_REGISTER_DEPTHOUT,
            offset: 0,
        },
        C2Rust_Unnamed_2 {
            semantic: b"sv_target\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 2 as ::core::ffi::c_uint,
            sysval: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_TARGET,
            r#type: vsir_register_type::VSIR_REGISTER_COLOROUT,
            offset: 0,
        },
        C2Rust_Unnamed_2 {
            semantic: b"color\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 2 as ::core::ffi::c_uint,
            sysval: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_NONE,
            r#type: vsir_register_type::VSIR_REGISTER_INPUT,
            offset: 0,
        },
        C2Rust_Unnamed_2 {
            semantic: b"texcoord\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 2 as ::core::ffi::c_uint,
            sysval: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_NONE,
            r#type: vsir_register_type::VSIR_REGISTER_TEXTURE,
            offset: 0,
        },
        C2Rust_Unnamed_2 {
            semantic: b"color\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 3 as ::core::ffi::c_uint,
            sysval: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_TARGET,
            r#type: vsir_register_type::VSIR_REGISTER_COLOROUT,
            offset: 0,
        },
        C2Rust_Unnamed_2 {
            semantic: b"depth\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 3 as ::core::ffi::c_uint,
            sysval: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_DEPTH,
            r#type: vsir_register_type::VSIR_REGISTER_DEPTHOUT,
            offset: 0,
        },
        C2Rust_Unnamed_2 {
            semantic: b"sv_depth\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 3 as ::core::ffi::c_uint,
            sysval: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_DEPTH,
            r#type: vsir_register_type::VSIR_REGISTER_DEPTHOUT,
            offset: 0,
        },
        C2Rust_Unnamed_2 {
            semantic: b"sv_target\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 3 as ::core::ffi::c_uint,
            sysval: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_TARGET,
            r#type: vsir_register_type::VSIR_REGISTER_COLOROUT,
            offset: 0,
        },
        C2Rust_Unnamed_2 {
            semantic: b"sv_position\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 3 as ::core::ffi::c_uint,
            sysval: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_POSITION,
            r#type: vsir_register_type::VSIR_REGISTER_MISCTYPE,
            offset: vkd3d_sm1_misc_register::VKD3D_SM1_MISC_POSITION.0,
        },
        C2Rust_Unnamed_2 {
            semantic: b"vface\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 3 as ::core::ffi::c_uint,
            sysval: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_IS_FRONT_FACE,
            r#type: vsir_register_type::VSIR_REGISTER_MISCTYPE,
            offset: vkd3d_sm1_misc_register::VKD3D_SM1_MISC_FACE.0,
        },
        C2Rust_Unnamed_2 {
            semantic: b"vpos\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#false != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL,
            major_version: 3 as ::core::ffi::c_uint,
            sysval: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_POSITION,
            r#type: vsir_register_type::VSIR_REGISTER_MISCTYPE,
            offset: vkd3d_sm1_misc_register::VKD3D_SM1_MISC_POSITION.0,
        },
        C2Rust_Unnamed_2 {
            semantic: b"color\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            major_version: 1 as ::core::ffi::c_uint,
            sysval: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_NONE,
            r#type: vsir_register_type::VSIR_REGISTER_ATTROUT,
            offset: 0,
        },
        C2Rust_Unnamed_2 {
            semantic: b"fog\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            major_version: 1 as ::core::ffi::c_uint,
            sysval: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_NONE,
            r#type: vsir_register_type::VSIR_REGISTER_RASTOUT,
            offset: vsir_rastout_register::VSIR_RASTOUT_FOG.0,
        },
        C2Rust_Unnamed_2 {
            semantic: b"position\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            major_version: 1 as ::core::ffi::c_uint,
            sysval: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_POSITION,
            r#type: vsir_register_type::VSIR_REGISTER_RASTOUT,
            offset: vsir_rastout_register::VSIR_RASTOUT_POSITION.0,
        },
        C2Rust_Unnamed_2 {
            semantic: b"psize\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            major_version: 1 as ::core::ffi::c_uint,
            sysval: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_NONE,
            r#type: vsir_register_type::VSIR_REGISTER_RASTOUT,
            offset: vsir_rastout_register::VSIR_RASTOUT_POINT_SIZE.0,
        },
        C2Rust_Unnamed_2 {
            semantic: b"sv_position\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            major_version: 1 as ::core::ffi::c_uint,
            sysval: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_POSITION,
            r#type: vsir_register_type::VSIR_REGISTER_RASTOUT,
            offset: vsir_rastout_register::VSIR_RASTOUT_POSITION.0,
        },
        C2Rust_Unnamed_2 {
            semantic: b"texcoord\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            major_version: 1 as ::core::ffi::c_uint,
            sysval: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_NONE,
            r#type: vsir_register_type::VSIR_REGISTER_TEXCRDOUT,
            offset: 0,
        },
        C2Rust_Unnamed_2 {
            semantic: b"color\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            major_version: 2 as ::core::ffi::c_uint,
            sysval: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_NONE,
            r#type: vsir_register_type::VSIR_REGISTER_ATTROUT,
            offset: 0,
        },
        C2Rust_Unnamed_2 {
            semantic: b"fog\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            major_version: 2 as ::core::ffi::c_uint,
            sysval: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_NONE,
            r#type: vsir_register_type::VSIR_REGISTER_RASTOUT,
            offset: vsir_rastout_register::VSIR_RASTOUT_FOG.0,
        },
        C2Rust_Unnamed_2 {
            semantic: b"position\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            major_version: 2 as ::core::ffi::c_uint,
            sysval: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_POSITION,
            r#type: vsir_register_type::VSIR_REGISTER_RASTOUT,
            offset: vsir_rastout_register::VSIR_RASTOUT_POSITION.0,
        },
        C2Rust_Unnamed_2 {
            semantic: b"psize\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            major_version: 2 as ::core::ffi::c_uint,
            sysval: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_NONE,
            r#type: vsir_register_type::VSIR_REGISTER_RASTOUT,
            offset: vsir_rastout_register::VSIR_RASTOUT_POINT_SIZE.0,
        },
        C2Rust_Unnamed_2 {
            semantic: b"sv_position\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            major_version: 2 as ::core::ffi::c_uint,
            sysval: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_POSITION,
            r#type: vsir_register_type::VSIR_REGISTER_RASTOUT,
            offset: vsir_rastout_register::VSIR_RASTOUT_POSITION.0,
        },
        C2Rust_Unnamed_2 {
            semantic: b"texcoord\0".as_ptr() as *const ::core::ffi::c_char,
            output: r#true != 0,
            shader_type: vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX,
            major_version: 2 as ::core::ffi::c_uint,
            sysval: vkd3d_shader_sysval_semantic::VKD3D_SHADER_SV_NONE,
            r#type: vsir_register_type::VSIR_REGISTER_TEXCRDOUT,
            offset: 0,
        },
    ];
    i = 0 as ::core::ffi::c_uint;
    while (i as usize)
        < ::core::mem::size_of::<[C2Rust_Unnamed_2; 28]>()
            .wrapping_div(::core::mem::size_of::<C2Rust_Unnamed_2>())
    {
        if ascii_strcasecmp(semantic_name, register_table[i as usize].semantic) == 0
            && output as ::core::ffi::c_int
                == register_table[i as usize].output as ::core::ffi::c_int
            && (*version).r#type.0 == register_table[i as usize].shader_type.0
            && (*version).major as ::core::ffi::c_uint
                == register_table[i as usize].major_version
        {
            if !sysval.is_null() {
                *crate::required(sysval) = register_table[i as usize].sysval;
            }
            *r#type = register_table[i as usize].r#type;
            if register_table[i as usize].r#type.0
                == vsir_register_type::VSIR_REGISTER_MISCTYPE.0
                || register_table[i as usize].r#type.0
                    == vsir_register_type::VSIR_REGISTER_RASTOUT.0
            {
                *reg = register_table[i as usize].offset;
            } else {
                *reg = semantic_index;
            }
            return r#true != 0;
        }
        i = i.wrapping_add(1);
    }
    return r#false != 0;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sm1_usage_from_semantic_name(
    mut version: *const vkd3d_shader_version,
    mut semantic_name: *const ::core::ffi::c_char,
    mut semantic_index: uint32_t,
    mut output: bool,
    mut usage: *mut vkd3d_decl_usage,
    mut usage_idx: *mut uint32_t,
) -> bool {
    static mut semantics: [C2Rust_Unnamed_3; 16] = [
        C2Rust_Unnamed_3 {
            name: b"binormal\0".as_ptr() as *const ::core::ffi::c_char,
            usage: vkd3d_decl_usage::VKD3D_DECL_USAGE_BINORMAL,
        },
        C2Rust_Unnamed_3 {
            name: b"blendindices\0".as_ptr() as *const ::core::ffi::c_char,
            usage: vkd3d_decl_usage::VKD3D_DECL_USAGE_BLEND_INDICES,
        },
        C2Rust_Unnamed_3 {
            name: b"blendweight\0".as_ptr() as *const ::core::ffi::c_char,
            usage: vkd3d_decl_usage::VKD3D_DECL_USAGE_BLEND_WEIGHT,
        },
        C2Rust_Unnamed_3 {
            name: b"color\0".as_ptr() as *const ::core::ffi::c_char,
            usage: vkd3d_decl_usage::VKD3D_DECL_USAGE_COLOR,
        },
        C2Rust_Unnamed_3 {
            name: b"depth\0".as_ptr() as *const ::core::ffi::c_char,
            usage: vkd3d_decl_usage::VKD3D_DECL_USAGE_DEPTH,
        },
        C2Rust_Unnamed_3 {
            name: b"fog\0".as_ptr() as *const ::core::ffi::c_char,
            usage: vkd3d_decl_usage::VKD3D_DECL_USAGE_FOG,
        },
        C2Rust_Unnamed_3 {
            name: b"normal\0".as_ptr() as *const ::core::ffi::c_char,
            usage: vkd3d_decl_usage::VKD3D_DECL_USAGE_NORMAL,
        },
        C2Rust_Unnamed_3 {
            name: b"position\0".as_ptr() as *const ::core::ffi::c_char,
            usage: vkd3d_decl_usage::VKD3D_DECL_USAGE_POSITION,
        },
        C2Rust_Unnamed_3 {
            name: b"positiont\0".as_ptr() as *const ::core::ffi::c_char,
            usage: vkd3d_decl_usage::VKD3D_DECL_USAGE_POSITIONT,
        },
        C2Rust_Unnamed_3 {
            name: b"psize\0".as_ptr() as *const ::core::ffi::c_char,
            usage: vkd3d_decl_usage::VKD3D_DECL_USAGE_PSIZE,
        },
        C2Rust_Unnamed_3 {
            name: b"sample\0".as_ptr() as *const ::core::ffi::c_char,
            usage: vkd3d_decl_usage::VKD3D_DECL_USAGE_SAMPLE,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_depth\0".as_ptr() as *const ::core::ffi::c_char,
            usage: vkd3d_decl_usage::VKD3D_DECL_USAGE_DEPTH,
        },
        C2Rust_Unnamed_3 {
            name: b"sv_position\0".as_ptr() as *const ::core::ffi::c_char,
            usage: vkd3d_decl_usage::VKD3D_DECL_USAGE_POSITION,
        },
        C2Rust_Unnamed_3 {
            name: b"tangent\0".as_ptr() as *const ::core::ffi::c_char,
            usage: vkd3d_decl_usage::VKD3D_DECL_USAGE_TANGENT,
        },
        C2Rust_Unnamed_3 {
            name: b"tessfactor\0".as_ptr() as *const ::core::ffi::c_char,
            usage: vkd3d_decl_usage::VKD3D_DECL_USAGE_TESS_FACTOR,
        },
        C2Rust_Unnamed_3 {
            name: b"texcoord\0".as_ptr() as *const ::core::ffi::c_char,
            usage: vkd3d_decl_usage::VKD3D_DECL_USAGE_TEXCOORD,
        },
    ];
    let mut i: ::core::ffi::c_uint = 0;
    if ((*version).major as ::core::ffi::c_int != 3 as ::core::ffi::c_int
        || (*version).r#type.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL.0
            && output as ::core::ffi::c_int != 0)
        && !((*version).r#type.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX.0
            && !output)
    {
        return r#false != 0;
    }
    i = 0 as ::core::ffi::c_uint;
    while (i as usize)
        < ::core::mem::size_of::<[C2Rust_Unnamed_3; 16]>()
            .wrapping_div(::core::mem::size_of::<C2Rust_Unnamed_3>())
    {
        if ascii_strcasecmp(semantic_name, semantics[i as usize].name) == 0 {
            *usage = semantics[i as usize].usage;
            *usage_idx = semantic_index;
            return r#true != 0;
        }
        i = i.wrapping_add(1);
    }
    return r#false != 0;
}
unsafe extern "C" fn sm1_version(
    mut r#type: vkd3d_shader_type,
    mut major: ::core::ffi::c_uint,
    mut minor: ::core::ffi::c_uint,
) -> uint32_t {
    return vkd3d_make_u32(
        vkd3d_make_u16(minor as uint8_t, major as uint8_t),
        (if r#type.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX.0 {
            VKD3D_SM1_VS as ::core::ffi::c_uint
        } else {
            VKD3D_SM1_PS as ::core::ffi::c_uint
        }) as uint16_t,
    );
}
unsafe extern "C" fn shader_sm1_get_opcode_info_from_vsir(
    mut compiler: *mut d3dbc_compiler,
    mut vkd3d_opcode: vkd3d_shader_opcode,
) -> *const vkd3d_sm1_opcode_info {
    let mut version: *const vkd3d_shader_version = &raw mut (*(*compiler).program)
        .shader_version;
    let mut info: *const vkd3d_sm1_opcode_info = ::core::ptr::null::<
        vkd3d_sm1_opcode_info,
    >();
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    loop {
        let c2rust_fresh5 = i;
        i = i.wrapping_add(1);
        info = (*compiler).opcode_table.offset(c2rust_fresh5 as isize);
        if (*info).vkd3d_opcode.0 == vkd3d_shader_opcode::VSIR_OP_INVALID.0 {
            return ::core::ptr::null::<vkd3d_sm1_opcode_info>();
        }
        if vkd3d_opcode.0 == (*info).vkd3d_opcode.0
            && vkd3d_shader_ver_ge(
                version,
                (*info).min_version.major,
                (*info).min_version.minor,
            ) as ::core::ffi::c_int != 0
            && (vkd3d_shader_ver_le(
                version,
                (*info).max_version.major,
                (*info).max_version.minor,
            ) as ::core::ffi::c_int != 0 || (*info).max_version.major == 0)
        {
            return info;
        }
    };
}
unsafe extern "C" fn shader_sm1_get_opcode_info_from_vsir_instruction(
    mut compiler: *mut d3dbc_compiler,
    mut ins: *const vkd3d_shader_instruction,
) -> *const vkd3d_sm1_opcode_info {
    let mut info: *const vkd3d_sm1_opcode_info = ::core::ptr::null::<
        vkd3d_sm1_opcode_info,
    >();
    info = shader_sm1_get_opcode_info_from_vsir(compiler, (*crate::required(ins)).opcode);
    if info.is_null() {
        vkd3d_shader_error_(
            (*compiler).message_context,
            &raw const (*crate::required(ins)).location,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_D3DBC_INVALID_OPCODE,
            b"shader_sm1_get_opcode_info_from_vsir_instruction\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Instruction \"%s\" (%#x) is not supported for the current target.\0"
                .as_ptr() as *const ::core::ffi::c_char,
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
        (*compiler).failed = r#true != 0;
        return ::core::ptr::null::<vkd3d_sm1_opcode_info>();
    }
    if (*crate::required(ins)).dst_count != (*crate::required(info)).dst_count as size_t {
        vkd3d_shader_error_(
            (*compiler).message_context,
            &raw const (*crate::required(ins)).location,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_D3DBC_INVALID_REGISTER_COUNT,
            b"shader_sm1_get_opcode_info_from_vsir_instruction\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Invalid destination parameter count %zu for instruction \"%s\" (%#x); expected %u.\0"
                .as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*crate::required(ins)).dst_count) as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (vsir_opcode_get_name(
                        (*crate::required(ins)).opcode,
                        b"<unknown>\0".as_ptr() as *const ::core::ffi::c_char,
                    )) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*crate::required(ins)).opcode.0) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*crate::required(info)).dst_count) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        (*compiler).failed = r#true != 0;
        return ::core::ptr::null::<vkd3d_sm1_opcode_info>();
    }
    if (*crate::required(ins)).src_count != (*crate::required(info)).src_count as size_t {
        vkd3d_shader_error_(
            (*compiler).message_context,
            &raw const (*crate::required(ins)).location,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_D3DBC_INVALID_REGISTER_COUNT,
            b"shader_sm1_get_opcode_info_from_vsir_instruction\0".as_ptr()
                as *const ::core::ffi::c_char,
            b"Invalid source parameter count %zu for instruction \"%s\" (%#x); expected %u.\0"
                .as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*crate::required(ins)).src_count) as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (vsir_opcode_get_name(
                        (*crate::required(ins)).opcode,
                        b"<unknown>\0".as_ptr() as *const ::core::ffi::c_char,
                    )) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*crate::required(ins)).opcode.0) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*crate::required(info)).src_count) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        (*compiler).failed = r#true != 0;
        return ::core::ptr::null::<vkd3d_sm1_opcode_info>();
    }
    return info;
}
unsafe extern "C" fn d3dbc_write_comment(
    mut compiler: *mut d3dbc_compiler,
    mut tag: uint32_t,
    mut comment: *const vkd3d_shader_code,
) {
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut (*compiler).buffer;
    let mut offset: size_t = 0;
    let mut start: size_t = 0;
    let mut end: size_t = 0;
    offset = put_u32(buffer, 0 as uint32_t);
    start = put_u32(buffer, tag);
    bytecode_put_bytes(buffer, (*comment).code, (*comment).size);
    end = bytecode_align(buffer);
    set_u32(
        buffer,
        offset,
        vkd3d_make_u32(
            vkd3d_sm1_opcode::VKD3D_SM1_OP_COMMENT.0 as ::core::ffi::c_int as uint16_t,
            end.wrapping_sub(start).wrapping_div(::core::mem::size_of::<uint32_t>())
                as uint16_t,
        ),
    );
}
unsafe extern "C" fn d3dbc_register_type_from_vsir(
    mut reg: *const vsir_operand,
) -> vkd3d_sm1_register_type {
    if (*reg).r#type.0 == vsir_register_type::VSIR_REGISTER_CONST.0 {
        if (*reg).idx[0usize].offset >= 6144 as ::core::ffi::c_uint {
            return vkd3d_sm1_register_type::VKD3D_SM1_REG_CONST4;
        }
        if (*reg).idx[0usize].offset >= 4096 as ::core::ffi::c_uint {
            return vkd3d_sm1_register_type::VKD3D_SM1_REG_CONST3;
        }
        if (*reg).idx[0usize].offset >= 2048 as ::core::ffi::c_uint {
            return vkd3d_sm1_register_type::VKD3D_SM1_REG_CONST2;
        }
    }
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while (i as usize)
        < ::core::mem::size_of::<[C2Rust_Unnamed_6; 19]>()
            .wrapping_div(::core::mem::size_of::<C2Rust_Unnamed_6>())
    {
        if register_types[i as usize].vsir_type.0 == (*reg).r#type.0 {
            return register_types[i as usize].d3dbc_type;
        }
        i = i.wrapping_add(1);
    }
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"d3dbc_register_type_from_vsir\0".as_ptr() as *const ::core::ffi::c_char,
        b"%s:%u: Unreachable code reached.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (b"/source/libs/vkd3d-shader/d3dbc.c\0".as_ptr()
                    as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: (2072 as ::core::ffi::c_int) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    unreachable!();
}
unsafe extern "C" fn sm1_encode_register_type(mut reg: *const vsir_operand) -> uint32_t {
    let mut sm1_type: vkd3d_sm1_register_type = d3dbc_register_type_from_vsir(reg);
    return (sm1_type.0 as uint32_t) << VKD3D_SM1_REGISTER_TYPE_SHIFT
        & VKD3D_SM1_REGISTER_TYPE_MASK as uint32_t
        | (sm1_type.0 as uint32_t) << VKD3D_SM1_REGISTER_TYPE_SHIFT2
            & VKD3D_SM1_REGISTER_TYPE_MASK2 as uint32_t;
}
unsafe extern "C" fn swizzle_from_vsir(mut swizzle: uint32_t) -> uint32_t {
    let mut x: uint32_t = vsir_swizzle_get_component(swizzle, 0 as ::core::ffi::c_uint)
        as uint32_t;
    let mut y: uint32_t = vsir_swizzle_get_component(swizzle, 1 as ::core::ffi::c_uint)
        as uint32_t;
    let mut z: uint32_t = vsir_swizzle_get_component(swizzle, 2 as ::core::ffi::c_uint)
        as uint32_t;
    let mut w: uint32_t = vsir_swizzle_get_component(swizzle, 3 as ::core::ffi::c_uint)
        as uint32_t;
    if x & !(0x3 as uint32_t) != 0 || y & !(0x3 as uint32_t) != 0
        || z & !(0x3 as uint32_t) != 0 || w & !(0x3 as uint32_t) != 0
    {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"swizzle_from_vsir\0".as_ptr() as *const ::core::ffi::c_char,
            b"Unexpected vsir swizzle: 0x%08x.\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (swizzle) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
    }
    return (x & 0x3 as uint32_t)
        << (2 as ::core::ffi::c_uint).wrapping_mul(0 as ::core::ffi::c_uint)
        | (y & 0x3 as uint32_t)
            << (2 as ::core::ffi::c_uint).wrapping_mul(1 as ::core::ffi::c_uint)
        | (z & 0x3 as uint32_t)
            << (2 as ::core::ffi::c_uint).wrapping_mul(2 as ::core::ffi::c_uint)
        | (w & 0x3 as uint32_t)
            << (2 as ::core::ffi::c_uint).wrapping_mul(3 as ::core::ffi::c_uint);
}
unsafe extern "C" fn is_inconsequential_instr(
    mut ins: *const vkd3d_shader_instruction,
) -> bool {
    let mut src: *const vsir_src_operand = (*crate::required(ins)).src.offset(0isize);
    let mut dst: *const vsir_dst_operand = (*crate::required(ins)).dst.offset(0isize);
    let mut i: ::core::ffi::c_uint = 0;
    if (*crate::required(ins)).opcode.0 != vkd3d_shader_opcode::VSIR_OP_MOV.0 {
        return r#false != 0;
    }
    if (*dst).modifiers
        != vkd3d_shader_dst_modifier::VKD3DSPDM_NONE.0 as ::core::ffi::c_int as uint32_t
    {
        return r#false != 0;
    }
    if (*src).modifiers.0 != vkd3d_shader_src_modifier::VKD3DSPSM_NONE.0 {
        return r#false != 0;
    }
    if (*src).reg.r#type.0 != (*dst).reg.r#type.0 {
        return r#false != 0;
    }
    if (*src).reg.idx[0usize].offset != (*dst).reg.idx[0usize].offset {
        return r#false != 0;
    }
    i = 0 as ::core::ffi::c_uint;
    while i < 4 as ::core::ffi::c_uint {
        if (*dst).write_mask & (1 as uint32_t) << i != 0
            && vsir_swizzle_get_component((*src).swizzle, i) != i
        {
            return r#false != 0;
        }
        i = i.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn write_sm1_dst_register(
    mut buffer: *mut vkd3d_bytecode_buffer,
    mut reg: *const vsir_dst_operand,
) {
    let mut offset: uint32_t = if (*reg).reg.idx_count != 0 {
        (*reg).reg.idx[0usize].offset as uint32_t
    } else {
        0 as uint32_t
    };
    if (*reg).write_mask == 0 {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"write_sm1_dst_register\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"reg->write_mask\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    put_u32(
        buffer,
        VKD3D_SM1_INSTRUCTION_PARAMETER as uint32_t
            | sm1_encode_register_type(&raw const (*reg).reg)
            | (*reg).modifiers << VKD3D_SM1_DST_MODIFIER_SHIFT
            | (*reg).write_mask << VKD3D_SM1_WRITEMASK_SHIFT
            | offset & VKD3D_SM1_REGISTER_NUMBER_MASK as uint32_t,
    );
}
unsafe extern "C" fn write_sm1_src_register(
    mut buffer: *mut vkd3d_bytecode_buffer,
    mut reg: *const vsir_src_operand,
) {
    let mut address_mode: uint32_t = vkd3d_sm1_address_mode_type::VKD3D_SM1_ADDRESS_MODE_ABSOLUTE
        .0 as ::core::ffi::c_int as uint32_t;
    let mut offset: uint32_t = 0 as uint32_t;
    if (*reg).reg.idx_count != 0 {
        offset = (*reg).reg.idx[0usize].offset as uint32_t;
        if !(*reg).reg.idx[0usize].rel_addr.is_null() {
            address_mode = vkd3d_sm1_address_mode_type::VKD3D_SM1_ADDRESS_MODE_RELATIVE.0
                as ::core::ffi::c_int as uint32_t;
        }
    }
    put_u32(
        buffer,
        VKD3D_SM1_INSTRUCTION_PARAMETER as uint32_t
            | sm1_encode_register_type(&raw const (*reg).reg)
            | address_mode << VKD3D_SM1_ADDRESS_MODE_SHIFT
            | ((*reg).modifiers.0 as uint32_t) << VKD3D_SM1_SRC_MODIFIER_SHIFT
            | swizzle_from_vsir((*reg).swizzle) << VKD3D_SM1_SWIZZLE_SHIFT
            | offset & VKD3D_SM1_REGISTER_NUMBER_MASK as uint32_t,
    );
}
unsafe extern "C" fn validate_register_limits(
    mut compiler: *mut d3dbc_compiler,
    mut reg: *const vsir_operand,
    mut loc: *const vkd3d_shader_location,
) {
    let mut version: *const vkd3d_shader_version = &raw mut (*(*compiler).program)
        .shader_version;
    let mut idx: uint32_t = (*reg).idx[0usize].offset as uint32_t;
    if (*reg).r#type.0 == vsir_register_type::VSIR_REGISTER_TEMP.0 {
        if (*version).r#type.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL.0
            && vkd3d_shader_ver_le(
                version,
                1 as ::core::ffi::c_uint,
                3 as ::core::ffi::c_uint,
            ) as ::core::ffi::c_int != 0 && idx >= 2 as uint32_t
            || (*version).r#type.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL.0
                && vkd3d_shader_ver_le(
                    version,
                    1 as ::core::ffi::c_uint,
                    4 as ::core::ffi::c_uint,
                ) as ::core::ffi::c_int != 0 && idx >= 6 as uint32_t
            || (*version).r#type.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX.0
                && vkd3d_shader_ver_le(
                    version,
                    2 as ::core::ffi::c_uint,
                    0 as ::core::ffi::c_uint,
                ) as ::core::ffi::c_int != 0 && idx >= 12 as uint32_t
            || idx >= 32 as uint32_t
        {
            vkd3d_shader_error_(
                (*compiler).message_context,
                loc,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_VSIR_INVALID_INDEX,
                b"validate_register_limits\0".as_ptr() as *const ::core::ffi::c_char,
                b"Register r%u exceeds limits for shader type %#x, version %u.%u.\0"
                    .as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (idx) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*version).r#type.0) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*version).major as ::core::ffi::c_int) as u32 as u64,
                    },
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*version).minor as ::core::ffi::c_int) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            (*compiler).failed = r#true != 0;
        }
    }
}
unsafe extern "C" fn d3dbc_write_instruction(
    mut compiler: *mut d3dbc_compiler,
    mut ins: *const vkd3d_shader_instruction,
) {
    let mut version: *const vkd3d_shader_version = &raw mut (*(*compiler).program)
        .shader_version;
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut (*compiler).buffer;
    let mut info: *const vkd3d_sm1_opcode_info = ::core::ptr::null::<
        vkd3d_sm1_opcode_info,
    >();
    let mut src: *const vsir_src_operand = ::core::ptr::null::<vsir_src_operand>();
    let mut size: size_t = 0;
    let mut token_position: size_t = 0;
    let mut i: ::core::ffi::c_uint = 0;
    let mut token: uint32_t = 0;
    info = shader_sm1_get_opcode_info_from_vsir_instruction(compiler, ins);
    if info.is_null() {
        return;
    }
    if is_inconsequential_instr(ins) {
        return;
    }
    token = (*crate::required(info)).sm1_opcode.0 as uint32_t;
    token = (token as ::core::ffi::c_uint
        | (VKD3D_SM1_INSTRUCTION_FLAGS_MASK as uint32_t
            & (*crate::required(ins)).flags << VKD3D_SM1_INSTRUCTION_FLAGS_SHIFT) as ::core::ffi::c_uint)
        as uint32_t;
    token_position = put_u32(buffer, 0 as uint32_t);
    i = 0 as ::core::ffi::c_uint;
    while (i as size_t) < (*crate::required(ins)).dst_count {
        validate_register_limits(
            compiler,
            &raw mut (*(*crate::required(ins)).dst.offset(i as isize)).reg,
            &raw const (*crate::required(ins)).location,
        );
        if !(*(*crate::required(ins)).dst.offset(i as isize)).reg.idx[0usize].rel_addr.is_null() {
            vkd3d_shader_error_(
                (*compiler).message_context,
                &raw const (*crate::required(ins)).location,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_D3DBC_NOT_IMPLEMENTED,
                b"d3dbc_write_instruction\0".as_ptr() as *const ::core::ffi::c_char,
                b"Unhandled relative addressing on destination register.\0".as_ptr()
                    as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
            (*compiler).failed = r#true != 0;
        }
        write_sm1_dst_register(buffer, (*crate::required(ins)).dst.offset(i as isize));
        i = i.wrapping_add(1);
    }
    i = 0 as ::core::ffi::c_uint;
    while (i as size_t) < (*crate::required(ins)).src_count {
        validate_register_limits(
            compiler,
            &raw mut (*(*crate::required(ins)).src.offset(i as isize)).reg,
            &raw const (*crate::required(ins)).location,
        );
        src = (*crate::required(ins)).src.offset(i as isize);
        write_sm1_src_register(buffer, src);
        if (*src).reg.idx_count != 0 && !(*src).reg.idx[0usize].rel_addr.is_null() {
            write_sm1_src_register(buffer, (*src).reg.idx[0usize].rel_addr);
        }
        i = i.wrapping_add(1);
    }
    if (*version).major as ::core::ffi::c_int > 1 as ::core::ffi::c_int {
        size = bytecode_get_size(buffer)
            .wrapping_sub(token_position)
            .wrapping_div(::core::mem::size_of::<uint32_t>());
        token = (token as size_t
            | size.wrapping_sub(1 as size_t) << VKD3D_SM1_INSTRUCTION_LENGTH_SHIFT)
            as uint32_t;
    }
    set_u32(buffer, token_position, token);
}
unsafe extern "C" fn d3dbc_write_texkill(
    mut compiler: *mut d3dbc_compiler,
    mut ins: *const vkd3d_shader_instruction,
) {
    let mut reg: *const vsir_operand = &raw mut (*(*crate::required(ins)).src.offset(0isize)).reg;
    let mut tmp: vkd3d_shader_instruction = vkd3d_shader_instruction {
        location: vkd3d_shader_location {
            source_name: ::core::ptr::null::<::core::ffi::c_char>(),
            line: 0,
            column: 0,
        },
        opcode: vkd3d_shader_opcode::VSIR_OP_ABS,
        flags: 0,
        dst_count: 0,
        src_count: 0,
        dst: ::core::ptr::null_mut::<vsir_dst_operand>(),
        src: ::core::ptr::null_mut::<vsir_src_operand>(),
        texel_offset: vkd3d_shader_texel_offset {
            u: 0,
            v: 0,
            w: 0,
        },
        resource_type: vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_NONE,
        resource_stride: 0,
        resource_data_type: [vsir_data_type::VSIR_DATA_BOOL; 4],
        coissue: false,
        structured: false,
        raw: false,
        predicate: ::core::ptr::null::<vsir_src_operand>(),
        declaration: C2Rust_Unnamed_1 {
            global_flags: vsir_global_flags(0),
        },
    };
    let mut dst: vsir_dst_operand = vsir_dst_operand {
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
    };
    vsir_dst_operand_init(
        &raw mut dst,
        (*reg).r#type,
        (*reg).data_type,
        (*reg).idx_count,
    );
    dst.reg = *reg;
    dst.write_mask = mask_from_swizzle((*(*crate::required(ins)).src.offset(0isize)).swizzle) as uint32_t;
    tmp = *crate::required(ins);
    tmp.dst_count = 1 as size_t;
    tmp.dst = &raw mut dst;
    tmp.src_count = 0 as size_t;
    d3dbc_write_instruction(compiler, &raw mut tmp);
}
unsafe extern "C" fn d3dbc_write_vsir_def(
    mut compiler: *mut d3dbc_compiler,
    mut ins: *const vkd3d_shader_instruction,
) {
    let mut version: *const vkd3d_shader_version = &raw mut (*(*compiler).program)
        .shader_version;
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut (*compiler).buffer;
    let mut token: uint32_t = 0;
    let reg: vsir_dst_operand = vsir_dst_operand {
        reg: vsir_operand {
            r#type: vsir_register_type::VSIR_REGISTER_CONST,
            precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
            non_uniform: false,
            data_type: vsir_data_type::VSIR_DATA_BOOL,
            idx: [
                vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: (*(*crate::required(ins)).dst.offset(0isize)).reg.idx[0usize].offset,
                    is_in_bounds: false,
                },
                vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                },
                vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                },
            ],
            idx_count: 1 as ::core::ffi::c_uint,
            dimension: vsir_dimension::VSIR_DIMENSION_NONE,
            alignment: 0,
            u: vsir_immediate_constant {
                immconst_u32: [0; 4],
            },
        },
        write_mask: VKD3DSP_WRITEMASK_ALL as uint32_t,
        modifiers: 0,
        shift: 0,
    };
    token = vkd3d_sm1_opcode::VKD3D_SM1_OP_DEF.0 as ::core::ffi::c_int as uint32_t;
    if (*version).major as ::core::ffi::c_int > 1 as ::core::ffi::c_int {
        token
            |= ((5 as ::core::ffi::c_int) << VKD3D_SM1_INSTRUCTION_LENGTH_SHIFT)
                as uint32_t;
    }
    put_u32(buffer, token);
    write_sm1_dst_register(buffer, &raw const reg);
    let mut x: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while x < 4 as ::core::ffi::c_uint {
        put_f32(buffer, (*(*crate::required(ins)).src.offset(0isize)).reg.u.immconst_f32[x as usize]);
        x = x.wrapping_add(1);
    }
}
unsafe extern "C" fn d3dbc_write_vsir_defi(
    mut compiler: *mut d3dbc_compiler,
    mut ins: *const vkd3d_shader_instruction,
) {
    let mut version: *const vkd3d_shader_version = &raw mut (*(*compiler).program)
        .shader_version;
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut (*compiler).buffer;
    let mut token: uint32_t = 0;
    let reg: vsir_dst_operand = vsir_dst_operand {
        reg: vsir_operand {
            r#type: vsir_register_type::VSIR_REGISTER_CONSTINT,
            precision: vkd3d_shader_register_precision::VKD3D_SHADER_REGISTER_PRECISION_DEFAULT,
            non_uniform: false,
            data_type: vsir_data_type::VSIR_DATA_BOOL,
            idx: [
                vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: (*(*crate::required(ins)).dst.offset(0isize)).reg.idx[0usize].offset,
                    is_in_bounds: false,
                },
                vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                },
                vsir_register_index {
                    rel_addr: ::core::ptr::null_mut::<vsir_src_operand>(),
                    offset: 0,
                    is_in_bounds: false,
                },
            ],
            idx_count: 1 as ::core::ffi::c_uint,
            dimension: vsir_dimension::VSIR_DIMENSION_NONE,
            alignment: 0,
            u: vsir_immediate_constant {
                immconst_u32: [0; 4],
            },
        },
        write_mask: VKD3DSP_WRITEMASK_ALL as uint32_t,
        modifiers: 0,
        shift: 0,
    };
    token = vkd3d_sm1_opcode::VKD3D_SM1_OP_DEFI.0 as ::core::ffi::c_int as uint32_t;
    if (*version).major as ::core::ffi::c_int > 1 as ::core::ffi::c_int {
        token
            |= ((5 as ::core::ffi::c_int) << VKD3D_SM1_INSTRUCTION_LENGTH_SHIFT)
                as uint32_t;
    }
    put_u32(buffer, token);
    write_sm1_dst_register(buffer, &raw const reg);
    let mut x: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    while x < 4 as ::core::ffi::c_uint {
        put_u32(buffer, (*(*crate::required(ins)).src.offset(0isize)).reg.u.immconst_u32[x as usize]);
        x = x.wrapping_add(1);
    }
}
unsafe extern "C" fn d3dbc_write_vsir_sampler_dcl(
    mut compiler: *mut d3dbc_compiler,
    mut reg_id: ::core::ffi::c_uint,
    mut res_type: vkd3d_sm1_resource_type,
) {
    let mut version: *const vkd3d_shader_version = &raw mut (*(*compiler).program)
        .shader_version;
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut (*compiler).buffer;
    let mut reg: vsir_dst_operand = vsir_dst_operand {
        reg: vsir_operand {
            r#type: vsir_register_type(0 as ::core::ffi::c_int as ::core::ffi::c_uint),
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
    };
    let mut token: uint32_t = 0;
    token = vkd3d_sm1_opcode::VKD3D_SM1_OP_DCL.0 as ::core::ffi::c_int as uint32_t;
    if (*version).major as ::core::ffi::c_int > 1 as ::core::ffi::c_int {
        token
            |= ((2 as ::core::ffi::c_int) << VKD3D_SM1_INSTRUCTION_LENGTH_SHIFT)
                as uint32_t;
    }
    put_u32(buffer, token);
    token = VKD3D_SM1_INSTRUCTION_PARAMETER as uint32_t;
    token = (token as ::core::ffi::c_uint | res_type.0 << VKD3D_SM1_RESOURCE_TYPE_SHIFT)
        as uint32_t;
    put_u32(buffer, token);
    reg.reg.r#type = vsir_register_type::VSIR_REGISTER_COMBINED_SAMPLER;
    reg.write_mask = VKD3DSP_WRITEMASK_ALL as uint32_t;
    reg.reg.idx[0usize].offset = reg_id;
    reg.reg.idx_count = 1 as ::core::ffi::c_uint;
    write_sm1_dst_register(buffer, &raw mut reg);
}
unsafe extern "C" fn d3dbc_write_vsir_dcl(
    mut compiler: *mut d3dbc_compiler,
    mut ins: *const vkd3d_shader_instruction,
) {
    let mut version: *const vkd3d_shader_version = &raw mut (*(*compiler).program)
        .shader_version;
    let mut semantic: *const vkd3d_shader_semantic = &raw const (*crate::required(ins))
        .declaration
        .semantic;
    let mut reg_id: ::core::ffi::c_uint = 0;
    if ((*version).major as ::core::ffi::c_int) < 2 as ::core::ffi::c_int {
        return;
    }
    reg_id = (*semantic).resource.reg.reg.idx[0usize].offset;
    if (*semantic).resource.reg.reg.r#type.0
        != vsir_register_type::VSIR_REGISTER_COMBINED_SAMPLER.0
    {
        vkd3d_shader_error_(
            (*compiler).message_context,
            &raw const (*crate::required(ins)).location,
            vkd3d_shader_error::VKD3D_SHADER_ERROR_D3DBC_INVALID_REGISTER_TYPE,
            b"d3dbc_write_vsir_dcl\0".as_ptr() as *const ::core::ffi::c_char,
            b"dcl instruction with register type %u.\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*semantic).resource.reg.reg.r#type.0) as u32 as u64,
                },
            ]
                .as_ptr(),
        );
        (*compiler).failed = r#true != 0;
        return;
    }
    match (*semantic).resource_type {
        vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_2D => {
            d3dbc_write_vsir_sampler_dcl(
                compiler,
                reg_id,
                vkd3d_sm1_resource_type::VKD3D_SM1_RESOURCE_TEXTURE_2D,
            );
        }
        vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_CUBE => {
            d3dbc_write_vsir_sampler_dcl(
                compiler,
                reg_id,
                vkd3d_sm1_resource_type::VKD3D_SM1_RESOURCE_TEXTURE_CUBE,
            );
        }
        vkd3d_shader_resource_type::VKD3D_SHADER_RESOURCE_TEXTURE_3D => {
            d3dbc_write_vsir_sampler_dcl(
                compiler,
                reg_id,
                vkd3d_sm1_resource_type::VKD3D_SM1_RESOURCE_TEXTURE_3D,
            );
        }
        _ => {
            vkd3d_shader_error_(
                (*compiler).message_context,
                &raw const (*crate::required(ins)).location,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_D3DBC_INVALID_RESOURCE_TYPE,
                b"d3dbc_write_vsir_dcl\0".as_ptr() as *const ::core::ffi::c_char,
                b"dcl instruction with resource_type %u.\0".as_ptr()
                    as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*semantic).resource_type.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            (*compiler).failed = r#true != 0;
            return;
        }
    };
}
unsafe extern "C" fn d3dbc_write_vsir_instruction(
    mut compiler: *mut d3dbc_compiler,
    mut ins: *const vkd3d_shader_instruction,
) {
    let mut writemask: uint32_t = 0;
    match (*crate::required(ins)).opcode {
        vkd3d_shader_opcode::VSIR_OP_NOP => {}
        vkd3d_shader_opcode::VSIR_OP_DEF => {
            d3dbc_write_vsir_def(compiler, ins);
        }
        vkd3d_shader_opcode::VSIR_OP_DEFI => {
            d3dbc_write_vsir_defi(compiler, ins);
        }
        vkd3d_shader_opcode::VSIR_OP_DCL => {
            d3dbc_write_vsir_dcl(compiler, ins);
        }
        vkd3d_shader_opcode::VSIR_OP_TEXKILL => {
            d3dbc_write_texkill(compiler, ins);
        }
        vkd3d_shader_opcode::VSIR_OP_ABS
        | vkd3d_shader_opcode::VSIR_OP_ADD
        | vkd3d_shader_opcode::VSIR_OP_BREAK
        | vkd3d_shader_opcode::VSIR_OP_CMP
        | vkd3d_shader_opcode::VSIR_OP_DP2ADD
        | vkd3d_shader_opcode::VSIR_OP_DP3
        | vkd3d_shader_opcode::VSIR_OP_DP4
        | vkd3d_shader_opcode::VSIR_OP_DSX
        | vkd3d_shader_opcode::VSIR_OP_DSY
        | vkd3d_shader_opcode::VSIR_OP_ELSE
        | vkd3d_shader_opcode::VSIR_OP_ENDIF
        | vkd3d_shader_opcode::VSIR_OP_ENDREP
        | vkd3d_shader_opcode::VSIR_OP_FRC
        | vkd3d_shader_opcode::VSIR_OP_IFC
        | vkd3d_shader_opcode::VSIR_OP_MAD
        | vkd3d_shader_opcode::VSIR_OP_MAX
        | vkd3d_shader_opcode::VSIR_OP_MIN
        | vkd3d_shader_opcode::VSIR_OP_MOV
        | vkd3d_shader_opcode::VSIR_OP_MOVA
        | vkd3d_shader_opcode::VSIR_OP_MUL
        | vkd3d_shader_opcode::VSIR_OP_REP
        | vkd3d_shader_opcode::VSIR_OP_SINCOS
        | vkd3d_shader_opcode::VSIR_OP_SLT
        | vkd3d_shader_opcode::VSIR_OP_TEXLD
        | vkd3d_shader_opcode::VSIR_OP_TEXLDL
        | vkd3d_shader_opcode::VSIR_OP_TEXLDD => {
            d3dbc_write_instruction(compiler, ins);
        }
        vkd3d_shader_opcode::VSIR_OP_EXP
        | vkd3d_shader_opcode::VSIR_OP_LOG
        | vkd3d_shader_opcode::VSIR_OP_RCP
        | vkd3d_shader_opcode::VSIR_OP_RSQ => {
            writemask = (*(*crate::required(ins)).dst).write_mask;
            if writemask != VKD3DSP_WRITEMASK_0 as uint32_t
                && writemask != VKD3DSP_WRITEMASK_1 as uint32_t
                && writemask != VKD3DSP_WRITEMASK_2 as uint32_t
                && writemask != VKD3DSP_WRITEMASK_3 as uint32_t
            {
                vkd3d_shader_error_(
                    (*compiler).message_context,
                    &raw const (*crate::required(ins)).location,
                    vkd3d_shader_error::VKD3D_SHADER_ERROR_D3DBC_INVALID_WRITEMASK,
                    b"d3dbc_write_vsir_instruction\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    b"Writemask %#x for instruction \"%s\" (%#x) is not single component.\0"
                        .as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            integer: (writemask) as u32 as u64,
                        },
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
                (*compiler).failed = r#true != 0;
            }
            d3dbc_write_instruction(compiler, ins);
        }
        _ => {
            vkd3d_shader_error_(
                (*compiler).message_context,
                &raw const (*crate::required(ins)).location,
                vkd3d_shader_error::VKD3D_SHADER_ERROR_D3DBC_INVALID_OPCODE,
                b"d3dbc_write_vsir_instruction\0".as_ptr() as *const ::core::ffi::c_char,
                b"Internal compiler error: Unhandled instruction \"%s\" (%#x).\0"
                    .as_ptr() as *const ::core::ffi::c_char,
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
            (*compiler).failed = r#true != 0;
        }
    };
}
unsafe extern "C" fn d3dbc_write_semantic_dcl(
    mut compiler: *mut d3dbc_compiler,
    mut element: *const vsir_signature_element,
    mut output: bool,
) {
    let mut version: *const vkd3d_shader_version = &raw mut (*(*compiler).program)
        .shader_version;
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut (*compiler).buffer;
    let mut reg: vsir_dst_operand = vsir_dst_operand {
        reg: vsir_operand {
            r#type: vsir_register_type(0 as ::core::ffi::c_int as ::core::ffi::c_uint),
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
    };
    let mut usage: vkd3d_decl_usage = vkd3d_decl_usage::VKD3D_DECL_USAGE_POSITION;
    let mut token: uint32_t = 0;
    let mut usage_idx: uint32_t = 0;
    let mut ret: bool = false;
    reg.reg.idx_count = 1 as ::core::ffi::c_uint;
    if sm1_register_from_semantic_name(
        version,
        (*element).semantic_name,
        (*element).semantic_index,
        output,
        ::core::ptr::null_mut::<vkd3d_shader_sysval_semantic>(),
        &raw mut reg.reg.r#type,
        &raw mut (*(&raw mut reg.reg.idx as *mut vsir_register_index).offset(0isize))
            .offset,
    ) {
        usage = vkd3d_decl_usage(0 as ::core::ffi::c_int as ::core::ffi::c_uint);
        usage_idx = 0 as uint32_t;
    } else {
        ret = sm1_usage_from_semantic_name(
            version,
            (*element).semantic_name,
            (*element).semantic_index as uint32_t,
            output,
            &raw mut usage,
            &raw mut usage_idx,
        );
        if !ret {
            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class,
                b"d3dbc_write_semantic_dcl\0".as_ptr() as *const ::core::ffi::c_char,
                b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (b"ret\0".as_ptr() as *const ::core::ffi::c_char)
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
        }
        reg.reg.r#type = vsir_register_type(
            (if output as ::core::ffi::c_int != 0 {
                vsir_register_type::VSIR_REGISTER_OUTPUT.0 as ::core::ffi::c_int
            } else {
                vsir_register_type::VSIR_REGISTER_INPUT.0 as ::core::ffi::c_int
            }) as ::core::ffi::c_uint,
        );
        reg.reg.idx[0usize].offset = (*element).register_index;
        if ((*version).r#type.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL.0
            || output as ::core::ffi::c_int != 0)
            && !vkd3d_shader_ver_ge(
                version,
                3 as ::core::ffi::c_uint,
                0 as ::core::ffi::c_uint,
            )
        {
            if reg.reg.idx[0usize].offset
                >= SM1_RASTOUT_REGISTER_OFFSET as ::core::ffi::c_uint
            {
                reg.reg.idx[0usize].offset = reg
                    .reg
                    .idx[0usize]
                    .offset
                    .wrapping_sub(SM1_RASTOUT_REGISTER_OFFSET as ::core::ffi::c_uint);
            } else if reg.reg.idx[0usize].offset
                >= SM1_COLOR_REGISTER_OFFSET as ::core::ffi::c_uint
            {
                reg.reg.idx[0usize].offset = reg
                    .reg
                    .idx[0usize]
                    .offset
                    .wrapping_sub(SM1_COLOR_REGISTER_OFFSET as ::core::ffi::c_uint);
            }
        }
    }
    token = vkd3d_sm1_opcode::VKD3D_SM1_OP_DCL.0 as ::core::ffi::c_int as uint32_t;
    if (*version).major as ::core::ffi::c_int > 1 as ::core::ffi::c_int {
        token
            |= ((2 as ::core::ffi::c_int) << VKD3D_SM1_INSTRUCTION_LENGTH_SHIFT)
                as uint32_t;
    }
    put_u32(buffer, token);
    token = ((1 as ::core::ffi::c_uint) << 31 as ::core::ffi::c_int) as uint32_t;
    token = (token as ::core::ffi::c_uint | usage.0 << VKD3D_SM1_DCL_USAGE_SHIFT)
        as uint32_t;
    token |= usage_idx << VKD3D_SM1_DCL_USAGE_INDEX_SHIFT;
    put_u32(buffer, token);
    reg.write_mask = (*element).mask as uint32_t;
    if (*element).interpolation_mode.0
        == vkd3d_shader_interpolation_mode::VKD3DSIM_LINEAR_CENTROID.0
    {
        reg.modifiers
            |= vkd3d_shader_dst_modifier::VKD3DSPDM_MSAMPCENTROID.0 as ::core::ffi::c_int
                as uint32_t;
    }
    write_sm1_dst_register(buffer, &raw mut reg);
}
unsafe extern "C" fn d3dbc_write_semantic_dcls(mut compiler: *mut d3dbc_compiler) {
    let mut program: *mut vsir_program = (*compiler).program;
    let mut version: *const vkd3d_shader_version = ::core::ptr::null::<
        vkd3d_shader_version,
    >();
    let mut write_in: bool = r#false != 0;
    let mut write_out: bool = r#false != 0;
    version = &raw mut (*program).shader_version;
    if (*version).r#type.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL.0
        && (*version).major as ::core::ffi::c_int >= 2 as ::core::ffi::c_int
    {
        write_in = r#true != 0;
    } else if (*version).r#type.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX.0
        && (*version).major as ::core::ffi::c_int == 3 as ::core::ffi::c_int
    {
        write_out = r#true != 0;
        write_in = write_out;
    } else if (*version).r#type.0 == vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX.0
        && ((*version).major as ::core::ffi::c_int) < 3 as ::core::ffi::c_int
    {
        write_in = r#true != 0;
    }
    if write_in {
        let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
        while i < (*program).input_signature.element_count {
            d3dbc_write_semantic_dcl(
                compiler,
                (*program).input_signature.elements.offset(i as isize),
                r#false != 0,
            );
            i = i.wrapping_add(1);
        }
    }
    if write_out {
        let mut i_0: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
        while i_0 < (*program).output_signature.element_count {
            d3dbc_write_semantic_dcl(
                compiler,
                (*program).output_signature.elements.offset(i_0 as isize),
                r#true != 0,
            );
            i_0 = i_0.wrapping_add(1);
        }
    }
}
unsafe extern "C" fn d3dbc_write_program_instructions(
    mut compiler: *mut d3dbc_compiler,
) {
    let mut it: vsir_program_iterator = vsir_program_iterator(
        &raw mut (*(*compiler).program).instructions,
    );
    let mut ins: *mut vkd3d_shader_instruction = ::core::ptr::null_mut::<
        vkd3d_shader_instruction,
    >();
    ins = vsir_program_iterator_head(&raw mut it);
    while let Some(current_instruction) = crate::RequiredPointer::checked(ins) {
        d3dbc_write_vsir_instruction(compiler, current_instruction);
        ins = vsir_program_iterator_next(&raw mut it);
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn d3dbc_compile(
    mut program: *mut vsir_program,
    mut config_flags: uint64_t,
    mut compile_info: *const vkd3d_shader_compile_info,
    mut ctab: *const vkd3d_shader_code,
    mut out: *mut vkd3d_shader_code,
    mut message_context: *mut vkd3d_shader_message_context,
) -> ::core::ffi::c_int {
    let mut version: *const vkd3d_shader_version = &raw mut (*program).shader_version;
    let mut compiler: d3dbc_compiler = d3dbc_compiler {
        opcode_table: ::core::ptr::null::<vkd3d_sm1_opcode_info>(),
        program: ::core::ptr::null_mut::<vsir_program>(),
        buffer: vkd3d_bytecode_buffer {
            data: ::core::ptr::null_mut::<uint8_t>(),
            size: 0,
            capacity: 0,
            status: 0,
        },
        message_context: ::core::ptr::null_mut::<vkd3d_shader_message_context>(),
        failed: false,
    };
    let mut buffer: *mut vkd3d_bytecode_buffer = &raw mut compiler.buffer;
    let mut result: ::core::ffi::c_int = 0;
    result = vsir_program_optimize(program, config_flags, compile_info, message_context)
        .0;
    if result != 0 {
        return result;
    }
    result = vsir_program_allocate_temp_registers(
            program,
            config_flags,
            compile_info,
            message_context,
        )
        .0;
    if result < 0 as ::core::ffi::c_int {
        return result;
    }
    compiler.program = program;
    compiler.message_context = message_context;
    match (*version).r#type {
        vkd3d_shader_type::VKD3D_SHADER_TYPE_VERTEX => {
            compiler.opcode_table = &raw const vs_opcode_table
                as *const vkd3d_sm1_opcode_info;
        }
        vkd3d_shader_type::VKD3D_SHADER_TYPE_PIXEL => {
            compiler.opcode_table = &raw const ps_opcode_table
                as *const vkd3d_sm1_opcode_info;
        }
        _ => {
            vkd3d_shader_error_(
                message_context,
                ::core::ptr::null::<vkd3d_shader_location>(),
                vkd3d_shader_error::VKD3D_SHADER_ERROR_D3DBC_INVALID_PROFILE,
                b"d3dbc_compile\0".as_ptr() as *const ::core::ffi::c_char,
                b"Invalid shader type %u.\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: ((*version).r#type.0) as u32 as u64,
                    },
                ]
                    .as_ptr(),
            );
            return vkd3d_result::VKD3D_ERROR_INVALID_SHADER.0;
        }
    }
    put_u32(
        buffer,
        sm1_version(
            (*version).r#type,
            (*version).major as ::core::ffi::c_uint,
            (*version).minor as ::core::ffi::c_uint,
        ),
    );
    d3dbc_write_comment(&raw mut compiler, TAG_CTAB, ctab);
    d3dbc_write_semantic_dcls(&raw mut compiler);
    d3dbc_write_program_instructions(&raw mut compiler);
    put_u32(
        buffer,
        vkd3d_sm1_opcode::VKD3D_SM1_OP_END.0 as ::core::ffi::c_int as uint32_t,
    );
    result = vkd3d_result::VKD3D_OK.0;
    if (*buffer).status != 0 {
        result = (*buffer).status;
    }
    if compiler.failed {
        result = vkd3d_result::VKD3D_ERROR_INVALID_SHADER.0;
    }
    if result == 0 {
        vkd3d_shader_code_from_bytecode_buffer(out, buffer);
    }
    vkd3d_bytecode_buffer_cleanup(buffer);
    return result;
}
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
