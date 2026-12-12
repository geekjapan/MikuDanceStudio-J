use ::c2rust_bitfields;
unsafe extern "C" {
    unsafe fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "c2rust_internal_varargs_vkd3d_debug_channel_printf"]
    unsafe fn vkd3d_debug_channel_printf(
        channel: *mut vkd3d_debug_channel,
        vkd3d_dbg_env_name: *const ::core::ffi::c_char,
        cls: vkd3d_debug_class,
        function: *const ::core::ffi::c_char,
        fmt: *const ::core::ffi::c_char,
        _: *const crate::c2rust_stable_varargs::Slot,
    );
    unsafe fn debug_hlsl_expr_op(op: hlsl_ir_expr_op) -> *const ::core::ffi::c_char;
    unsafe fn debug_hlsl_type(
        ctx: *mut hlsl_ctx,
        r#type: *const hlsl_type,
    ) -> *const ::core::ffi::c_char;
    unsafe fn hlsl_block_add_binary_expr(
        ctx: *mut hlsl_ctx,
        block: *mut hlsl_block,
        op: hlsl_ir_expr_op,
        arg1: *mut hlsl_ir_node,
        arg2: *mut hlsl_ir_node,
    ) -> *mut hlsl_ir_node;
    unsafe fn hlsl_block_add_constant(
        ctx: *mut hlsl_ctx,
        block: *mut hlsl_block,
        r#type: *mut hlsl_type,
        value: *const hlsl_constant_value,
        loc: *const vkd3d_shader_location,
    ) -> *mut hlsl_ir_node;
    unsafe fn hlsl_block_add_expr(
        ctx: *mut hlsl_ctx,
        block: *mut hlsl_block,
        op: hlsl_ir_expr_op,
        operands: *mut *mut hlsl_ir_node,
        data_type: *mut hlsl_type,
        loc: *const vkd3d_shader_location,
    ) -> *mut hlsl_ir_node;
    unsafe fn hlsl_constant_is_zero(c: *mut hlsl_ir_constant) -> bool;
    unsafe fn hlsl_constant_is_one(c: *mut hlsl_ir_constant) -> bool;
    #[link_name = "c2rust_internal_varargs_hlsl_error_"]
    unsafe fn hlsl_error_(
        ctx: *mut hlsl_ctx,
        loc: *const vkd3d_shader_location,
        error: vkd3d_shader_error,
        function: *const ::core::ffi::c_char,
        fmt: *const ::core::ffi::c_char,
        _: *const crate::c2rust_stable_varargs::Slot,
    );
    #[link_name = "c2rust_internal_varargs_hlsl_warning_"]
    unsafe fn hlsl_warning_(
        ctx: *mut hlsl_ctx,
        loc: *const vkd3d_shader_location,
        error: vkd3d_shader_error,
        function: *const ::core::ffi::c_char,
        fmt: *const ::core::ffi::c_char,
        _: *const crate::c2rust_stable_varargs::Slot,
    );
    unsafe fn hlsl_base_type_is_integer(r#type: hlsl_base_type) -> bool;
    unsafe fn hlsl_type_is_unsigned_integer(r#type: *const hlsl_type) -> bool;
    unsafe fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    unsafe fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    unsafe fn log2(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    unsafe fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    unsafe fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    unsafe fn fmax(
        __x: ::core::ffi::c_double,
        __y: ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    unsafe fn fmin(
        __x: ::core::ffi::c_double,
        __y: ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    unsafe fn fma(
        __x: ::core::ffi::c_double,
        __y: ::core::ffi::c_double,
        __z: ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    unsafe fn cosf(__x: ::core::ffi::c_float) -> ::core::ffi::c_float;
    unsafe fn sinf(__x: ::core::ffi::c_float) -> ::core::ffi::c_float;
    unsafe fn modff(
        __x: ::core::ffi::c_float,
        __iptr: *mut ::core::ffi::c_float,
    ) -> ::core::ffi::c_float;
    unsafe fn exp2f(__x: ::core::ffi::c_float) -> ::core::ffi::c_float;
    unsafe fn log2f(__x: ::core::ffi::c_float) -> ::core::ffi::c_float;
    unsafe fn sqrtf(__x: ::core::ffi::c_float) -> ::core::ffi::c_float;
    unsafe fn ceilf(__x: ::core::ffi::c_float) -> ::core::ffi::c_float;
    unsafe fn fabsf(__x: ::core::ffi::c_float) -> ::core::ffi::c_float;
    unsafe fn floorf(__x: ::core::ffi::c_float) -> ::core::ffi::c_float;
    unsafe fn truncf(__x: ::core::ffi::c_float) -> ::core::ffi::c_float;
    unsafe fn fmaxf(
        __x: ::core::ffi::c_float,
        __y: ::core::ffi::c_float,
    ) -> ::core::ffi::c_float;
    unsafe fn fminf(
        __x: ::core::ffi::c_float,
        __y: ::core::ffi::c_float,
    ) -> ::core::ffi::c_float;
    unsafe fn fmaf(
        __x: ::core::ffi::c_float,
        __y: ::core::ffi::c_float,
        __z: ::core::ffi::c_float,
    ) -> ::core::ffi::c_float;
}
pub type size_t = usize;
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
pub struct vkd3d_shader_log_level(pub ::core::ffi::c_uint);
impl vkd3d_shader_log_level {
    pub const VKD3D_SHADER_LOG_NONE: Self = Self(0);
    pub const VKD3D_SHADER_LOG_ERROR: Self = Self(1);
    pub const VKD3D_SHADER_LOG_WARNING: Self = Self(2);
    pub const VKD3D_SHADER_LOG_INFO: Self = Self(3);
    pub const VKD3D_SHADER_LOG_LEVEL_FORCE_32BIT: Self = Self(2147483647);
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
pub struct vkd3d_shader_denormal_mode(pub ::core::ffi::c_uint);
impl vkd3d_shader_denormal_mode {
    pub const VKD3D_SHADER_DENORMAL_MODE_ANY: Self = Self(0);
    pub const VKD3D_SHADER_DENORMAL_MODE_PRESERVE: Self = Self(1);
    pub const VKD3D_SHADER_DENORMAL_MODE_FLUSH_TO_ZERO: Self = Self(2);
    pub const VKD3D_SHADER_DENORMAL_MODE_FORCE_32BIT: Self = Self(2147483647);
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
pub struct vkd3d_shader_location {
    pub source_name: *const ::core::ffi::c_char,
    pub line: ::core::ffi::c_uint,
    pub column: ::core::ffi::c_uint,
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
pub struct vkd3d_string_buffer_cache {
    pub buffers: *mut *mut vkd3d_string_buffer,
    pub count: size_t,
    pub max_count: size_t,
    pub capacity: size_t,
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
    pub e: C2Rust_Unnamed,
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
pub union C2Rust_Unnamed {
    pub numeric: C2Rust_Unnamed_4,
    pub record: C2Rust_Unnamed_3,
    pub array: C2Rust_Unnamed_2,
    pub resource: C2Rust_Unnamed_1,
    pub version: ::core::ffi::c_uint,
    pub so: C2Rust_Unnamed_0,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_0 {
    pub r#type: *mut hlsl_type,
    pub so_type: hlsl_so_object_type,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_1 {
    pub format: *mut hlsl_type,
    pub rasteriser_ordered: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_2 {
    pub r#type: *mut hlsl_type,
    pub elements_count: ::core::ffi::c_uint,
    pub array_type: hlsl_array_type,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_3 {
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
pub struct C2Rust_Unnamed_4 {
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
#[derive(Copy, Clone)]
#[repr(C)]
pub union hlsl_constant_value_component {
    pub u: uint32_t,
    pub i: int32_t,
    pub f: ::core::ffi::c_float,
    pub d: ::core::ffi::c_double,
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
    pub objects_usage: [*mut C2Rust_Unnamed_5; 4],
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
pub struct C2Rust_Unnamed_5 {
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
    pub output: C2Rust_Unnamed_6,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_6 {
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
    // 既存の演算子番号は他の翻訳単位と共有する。
    pub const HLSL_OP2_POW: Self = Self(61);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_ir_expr {
    pub node: hlsl_ir_node,
    pub op: hlsl_ir_expr_op,
    pub operands: [hlsl_src; 3],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_ir_swizzle {
    pub node: hlsl_ir_node,
    pub val: hlsl_src,
    pub u: C2Rust_Unnamed_7,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2Rust_Unnamed_7 {
    pub vector: uint32_t,
    pub matrix: hlsl_matrix_swizzle,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_matrix_swizzle {
    pub components: [C2Rust_Unnamed_8; 4],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2Rust_Unnamed_8 {
    pub x: uint8_t,
    pub y: uint8_t,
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
    pub builtin_types: C2Rust_Unnamed_9,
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
pub struct C2Rust_Unnamed_9 {
    pub scalar: [*mut hlsl_type; 7],
    pub vector: [[*mut hlsl_type; 4]; 7],
    pub matrix: [[[*mut hlsl_type; 4]; 4]; 7],
    pub sampler: [*mut hlsl_type; 6],
    pub string: *mut hlsl_type,
    pub Void: *mut hlsl_type,
    pub null: *mut hlsl_type,
    pub error: *mut hlsl_type,
}
pub const VKD3D_DEBUG_ENV_NAME: [::core::ffi::c_char; 19] = unsafe {
    ::core::mem::transmute::<
        [u8; 19],
        [::core::ffi::c_char; 19],
    >(*b"VKD3D_SHADER_DEBUG\0")
};
pub const INT32_MIN: ::core::ffi::c_int = -2147483647 as ::core::ffi::c_int
    - 1 as ::core::ffi::c_int;
pub const INT32_MAX: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
pub const UINT32_MAX: ::core::ffi::c_uint = 4294967295 as ::core::ffi::c_uint;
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
unsafe extern "C" fn vkd3d_log2i(mut x: ::core::ffi::c_uint) -> ::core::ffi::c_uint {
    return (x.leading_zeros() as i32 ^ 0x1f as ::core::ffi::c_int)
        as ::core::ffi::c_uint;
}
#[inline]
unsafe extern "C" fn vkd3d_ctz(mut v: uint32_t) -> ::core::ffi::c_uint {
    return v.trailing_zeros() as i32 as ::core::ffi::c_uint;
}
pub const VKD3D_SHADER_SWIZZLE_MASK: ::core::ffi::c_uint = 0xff as ::core::ffi::c_uint;
#[inline]
unsafe extern "C" fn vsir_swizzle_get_component(
    mut swizzle: uint32_t,
    mut idx: ::core::ffi::c_uint,
) -> ::core::ffi::c_uint {
    return swizzle as ::core::ffi::c_uint >> (8 as ::core::ffi::c_uint).wrapping_mul(idx)
        & VKD3D_SHADER_SWIZZLE_MASK;
}
#[inline]
unsafe extern "C" fn hlsl_swizzle_get_component(
    mut swizzle: uint32_t,
    mut idx: ::core::ffi::c_uint,
) -> ::core::ffi::c_uint {
    return vsir_swizzle_get_component(swizzle, idx);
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
unsafe extern "C" fn hlsl_ir_expr(mut node: *const hlsl_ir_node) -> *mut hlsl_ir_expr {
    if !((*crate::required(node)).r#type.0 == hlsl_ir_node_type::HLSL_IR_EXPR.0) {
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
pub const INT_MIN: ::core::ffi::c_int = -__INT_MAX__ - 1 as ::core::ffi::c_int;
pub const r#true: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const r#false: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
unsafe extern "C" fn fold_abs(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src: *const hlsl_ir_constant,
) -> bool {
    let mut r#type: hlsl_base_type = (*dst_type).e.numeric.r#type;
    let mut k: ::core::ffi::c_uint = 0;
    if !(r#type.0 == (*(*src).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_abs\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        match r#type {
            hlsl_base_type::HLSL_TYPE_FLOAT | hlsl_base_type::HLSL_TYPE_HALF => {
                (*dst).u[k as usize].f = fabsf((*src).value.u[k as usize].f);
            }
            hlsl_base_type::HLSL_TYPE_DOUBLE => {
                (*dst).u[k as usize].d = fabs((*src).value.u[k as usize].d);
            }
            hlsl_base_type::HLSL_TYPE_INT => {
                if (*src).value.u[k as usize].i == INT_MIN as int32_t {
                    (*dst).u[k as usize].i = INT_MIN as int32_t;
                } else {
                    (*dst).u[k as usize].i = abs(
                        (*src).value.u[k as usize].i as ::core::ffi::c_int,
                    ) as int32_t;
                }
            }
            hlsl_base_type::HLSL_TYPE_BOOL
            | hlsl_base_type::HLSL_TYPE_MIN16UINT
            | hlsl_base_type::HLSL_TYPE_UINT => {
                let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
                let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_0,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_0,
                    b"fold_abs\0".as_ptr() as *const ::core::ffi::c_char,
                    b"%s:%u: Unreachable code reached.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (b"/source/libs/vkd3d-shader/hlsl_constant_ops.c\0"
                                .as_ptr() as *const ::core::ffi::c_char)
                                as *const ::core::ffi::c_void,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            integer: (57 as ::core::ffi::c_int) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
                unreachable!();
            }
            _ => {}
        }
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn float_to_uint(mut x: ::core::ffi::c_float) -> uint32_t {
    if x.is_nan() as i32 != 0 || x <= 0 as ::core::ffi::c_int as ::core::ffi::c_float {
        return 0 as uint32_t;
    }
    if x >= 4294967296.0f32 {
        return UINT32_MAX as uint32_t;
    }
    return x as uint32_t;
}
unsafe extern "C" fn float_to_int(mut x: ::core::ffi::c_float) -> int32_t {
    if x.is_nan() as i32 != 0 {
        return 0 as int32_t;
    }
    if x <= -2147483648.0f32 {
        return INT32_MIN as int32_t;
    }
    if x >= 2147483648.0f32 {
        return INT32_MAX as int32_t;
    }
    return x as int32_t;
}
unsafe extern "C" fn double_to_uint(mut x: ::core::ffi::c_double) -> uint32_t {
    if x.is_nan() as i32 != 0 || x <= 0 as ::core::ffi::c_int as ::core::ffi::c_double {
        return 0 as uint32_t;
    }
    if x >= 4294967296.0f64 {
        return UINT32_MAX as uint32_t;
    }
    return x as uint32_t;
}
unsafe extern "C" fn double_to_int(mut x: ::core::ffi::c_double) -> int32_t {
    if x.is_nan() as i32 != 0 {
        return 0 as int32_t;
    }
    if x <= -2147483648.0f64 {
        return INT32_MIN as int32_t;
    }
    if x >= 2147483648.0f64 {
        return INT32_MAX as int32_t;
    }
    return x as int32_t;
}
unsafe extern "C" fn fold_bit_not(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src: *const hlsl_ir_constant,
) -> bool {
    let mut r#type: hlsl_base_type = (*dst_type).e.numeric.r#type;
    let mut k: ::core::ffi::c_uint = 0;
    if !(r#type.0 == (*(*src).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_bit_not\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        match r#type {
            hlsl_base_type::HLSL_TYPE_INT
            | hlsl_base_type::HLSL_TYPE_MIN16UINT
            | hlsl_base_type::HLSL_TYPE_UINT
            | hlsl_base_type::HLSL_TYPE_BOOL => {
                (*dst).u[k as usize].u = !(*src).value.u[k as usize].u;
            }
            _ => {
                let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
                let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_0,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_0,
                    b"fold_bit_not\0".as_ptr() as *const ::core::ffi::c_char,
                    b"%s:%u: Unreachable code reached.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (b"/source/libs/vkd3d-shader/hlsl_constant_ops.c\0"
                                .as_ptr() as *const ::core::ffi::c_char)
                                as *const ::core::ffi::c_void,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            integer: (133 as ::core::ffi::c_int) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
                unreachable!();
            }
        }
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_cast(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src: *const hlsl_ir_constant,
) -> bool {
    let mut k: ::core::ffi::c_uint = 0;
    let mut b: bool = r#false != 0;
    let mut u: uint32_t = 0 as uint32_t;
    let mut d: ::core::ffi::c_double = 0.0f64;
    let mut f: ::core::ffi::c_float = 0.0f32;
    let mut i: int32_t = 0 as int32_t;
    k = 0 as ::core::ffi::c_uint;
    while k < (*(*src).node.data_type).e.numeric.dimx {
        match (*(*src).node.data_type).e.numeric.r#type {
            hlsl_base_type::HLSL_TYPE_FLOAT | hlsl_base_type::HLSL_TYPE_HALF => {
                u = float_to_uint((*src).value.u[k as usize].f);
                i = float_to_int((*src).value.u[k as usize].f);
                f = (*src).value.u[k as usize].f;
                d = (*src).value.u[k as usize].f as ::core::ffi::c_double;
                b = (*src).value.u[k as usize].f != 0.0f32;
            }
            hlsl_base_type::HLSL_TYPE_DOUBLE => {
                u = double_to_uint((*src).value.u[k as usize].d);
                i = double_to_int((*src).value.u[k as usize].d);
                f = (*src).value.u[k as usize].d as ::core::ffi::c_float;
                d = (*src).value.u[k as usize].d;
                b = (*src).value.u[k as usize].d != 0.0f64;
            }
            hlsl_base_type::HLSL_TYPE_INT => {
                u = (*src).value.u[k as usize].i as uint32_t;
                i = (*src).value.u[k as usize].i;
                f = (*src).value.u[k as usize].i as ::core::ffi::c_float;
                d = (*src).value.u[k as usize].i as ::core::ffi::c_double;
                b = (*src).value.u[k as usize].i != 0;
            }
            hlsl_base_type::HLSL_TYPE_UINT | hlsl_base_type::HLSL_TYPE_MIN16UINT => {
                u = (*src).value.u[k as usize].u;
                i = (*src).value.u[k as usize].u as int32_t;
                f = (*src).value.u[k as usize].u as ::core::ffi::c_float;
                d = (*src).value.u[k as usize].u as ::core::ffi::c_double;
                b = (*src).value.u[k as usize].u != 0;
            }
            hlsl_base_type::HLSL_TYPE_BOOL => {
                u = ((*src).value.u[k as usize].u != 0) as ::core::ffi::c_int
                    as uint32_t;
                i = ((*src).value.u[k as usize].u != 0) as ::core::ffi::c_int as int32_t;
                f = ((*src).value.u[k as usize].u != 0) as ::core::ffi::c_int
                    as ::core::ffi::c_float;
                d = ((*src).value.u[k as usize].u != 0) as ::core::ffi::c_int
                    as ::core::ffi::c_double;
                b = (*src).value.u[k as usize].u != 0;
            }
            _ => {}
        }
        match (*dst_type).e.numeric.r#type {
            hlsl_base_type::HLSL_TYPE_FLOAT | hlsl_base_type::HLSL_TYPE_HALF => {
                (*dst).u[k as usize].f = f;
            }
            hlsl_base_type::HLSL_TYPE_DOUBLE => {
                (*dst).u[k as usize].d = d;
            }
            hlsl_base_type::HLSL_TYPE_INT => {
                (*dst).u[k as usize].i = i;
            }
            hlsl_base_type::HLSL_TYPE_UINT | hlsl_base_type::HLSL_TYPE_MIN16UINT => {
                (*dst).u[k as usize].u = u;
            }
            hlsl_base_type::HLSL_TYPE_BOOL => {
                (*dst).u[k as usize].u = (if b as ::core::ffi::c_int != 0 {
                    !(0 as ::core::ffi::c_uint)
                } else {
                    0 as ::core::ffi::c_uint
                }) as uint32_t;
            }
            _ => {}
        }
        k = k.wrapping_add(1);
    }
    if (*(*src).node.data_type).e.numeric.dimx == 1 as ::core::ffi::c_uint {
        k = 1 as ::core::ffi::c_uint;
        while k < (*dst_type).e.numeric.dimx {
            (*dst).u[k as usize] = (*dst).u[0usize];
            k = k.wrapping_add(1);
        }
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_ceil(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src: *const hlsl_ir_constant,
) -> bool {
    let mut r#type: hlsl_base_type = (*dst_type).e.numeric.r#type;
    let mut k: ::core::ffi::c_uint = 0;
    if !(r#type.0 == (*(*src).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_ceil\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        match r#type {
            hlsl_base_type::HLSL_TYPE_FLOAT | hlsl_base_type::HLSL_TYPE_HALF => {
                (*dst).u[k as usize].f = ceilf((*src).value.u[k as usize].f);
            }
            _ => {
                let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_0,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_0,
                    b"fold_ceil\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Fold 'ceil' for type %s.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (debug_hlsl_type(ctx, dst_type))
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                return r#false != 0;
            }
        }
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_clz(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src: *const hlsl_ir_constant,
) -> bool {
    let mut r#type: hlsl_base_type = (*(*src).node.data_type).e.numeric.r#type;
    let mut k: ::core::ffi::c_uint = 0;
    let mut v: ::core::ffi::c_uint = 0;
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        match r#type {
            hlsl_base_type::HLSL_TYPE_INT => {
                v = (if (*src).value.u[k as usize].i < 0 as int32_t {
                    !(*src).value.u[k as usize].u
                } else {
                    (*src).value.u[k as usize].u
                }) as ::core::ffi::c_uint;
            }
            hlsl_base_type::HLSL_TYPE_UINT => {
                v = (*src).value.u[k as usize].u as ::core::ffi::c_uint;
            }
            _ => {
                let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class,
                    b"fold_clz\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Fold 'clz' for type %s.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (debug_hlsl_type(ctx, dst_type))
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                return r#false != 0;
            }
        }
        (*dst).u[k as usize].u = (if v != 0 {
            vkd3d_log2i(v) ^ 0x1f as ::core::ffi::c_uint
        } else {
            !(0 as ::core::ffi::c_uint)
        }) as uint32_t;
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_cos(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src: *const hlsl_ir_constant,
) -> bool {
    let mut r#type: hlsl_base_type = (*dst_type).e.numeric.r#type;
    let mut k: ::core::ffi::c_uint = 0;
    if !(r#type.0 == (*(*src).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_cos\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        match r#type {
            hlsl_base_type::HLSL_TYPE_FLOAT | hlsl_base_type::HLSL_TYPE_HALF => {
                (*dst).u[k as usize].f = cosf((*src).value.u[k as usize].f);
            }
            hlsl_base_type::HLSL_TYPE_DOUBLE => {
                (*dst).u[k as usize].d = cos((*src).value.u[k as usize].d);
            }
            _ => {
                let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_0,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_0,
                    b"fold_cos\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Fold 'cos' for type %s.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (debug_hlsl_type(ctx, dst_type))
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                return r#false != 0;
            }
        }
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_countbits(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src: *const hlsl_ir_constant,
) -> bool {
    let mut r#type: hlsl_base_type = (*dst_type).e.numeric.r#type;
    let mut k: ::core::ffi::c_uint = 0;
    if !(r#type.0 == (*(*src).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_countbits\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        match r#type {
            hlsl_base_type::HLSL_TYPE_UINT => {
                (*dst).u[k as usize].u = vkd3d_popcount(
                    (*src).value.u[k as usize].u as ::core::ffi::c_uint,
                ) as uint32_t;
            }
            _ => {
                let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_0,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_0,
                    b"fold_countbits\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Fold 'countbits' for type %s.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (debug_hlsl_type(ctx, dst_type))
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                return r#false != 0;
            }
        }
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_ctz(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src: *const hlsl_ir_constant,
) -> bool {
    let mut r#type: hlsl_base_type = (*dst_type).e.numeric.r#type;
    let mut k: ::core::ffi::c_uint = 0;
    if !(r#type.0 == (*(*src).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_ctz\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        match r#type {
            hlsl_base_type::HLSL_TYPE_UINT => {
                if (*src).value.u[k as usize].u == 0 {
                    (*dst).u[k as usize].u = !(0 as ::core::ffi::c_uint) as uint32_t;
                } else {
                    (*dst).u[k as usize].u = vkd3d_ctz((*src).value.u[k as usize].u)
                        as uint32_t;
                }
            }
            _ => {
                let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_0,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_0,
                    b"fold_ctz\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Fold 'ctz' for type %s.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (debug_hlsl_type(ctx, dst_type))
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                return r#false != 0;
            }
        }
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_exp2(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src: *const hlsl_ir_constant,
) -> bool {
    let mut r#type: hlsl_base_type = (*dst_type).e.numeric.r#type;
    let mut k: ::core::ffi::c_uint = 0;
    if !(r#type.0 == (*(*src).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_exp2\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        match r#type {
            hlsl_base_type::HLSL_TYPE_FLOAT | hlsl_base_type::HLSL_TYPE_HALF => {
                (*dst).u[k as usize].f = exp2f((*src).value.u[k as usize].f);
            }
            _ => {
                let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_0,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_0,
                    b"fold_exp2\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Fold 'exp2' for type %s.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (debug_hlsl_type(ctx, dst_type))
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                return r#false != 0;
            }
        }
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_floor(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src: *const hlsl_ir_constant,
) -> bool {
    let mut r#type: hlsl_base_type = (*dst_type).e.numeric.r#type;
    let mut k: ::core::ffi::c_uint = 0;
    if !(r#type.0 == (*(*src).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_floor\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        match r#type {
            hlsl_base_type::HLSL_TYPE_FLOAT | hlsl_base_type::HLSL_TYPE_HALF => {
                (*dst).u[k as usize].f = floorf((*src).value.u[k as usize].f);
            }
            _ => {
                let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_0,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_0,
                    b"fold_floor\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Fold 'floor' for type %s.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (debug_hlsl_type(ctx, dst_type))
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                return r#false != 0;
            }
        }
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_fract(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src: *const hlsl_ir_constant,
) -> bool {
    let mut r#type: hlsl_base_type = (*dst_type).e.numeric.r#type;
    let mut k: ::core::ffi::c_uint = 0;
    let mut i: ::core::ffi::c_float = 0.;
    if !(r#type.0 == (*(*src).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_fract\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        match r#type {
            hlsl_base_type::HLSL_TYPE_FLOAT | hlsl_base_type::HLSL_TYPE_HALF => {
                (*dst).u[k as usize].f = modff((*src).value.u[k as usize].f, &raw mut i);
            }
            _ => {
                let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_0,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_0,
                    b"fold_fract\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Fold 'fract' for type %s.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (debug_hlsl_type(ctx, dst_type))
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                return r#false != 0;
            }
        }
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_log2(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src: *const hlsl_ir_constant,
    mut loc: *const vkd3d_shader_location,
) -> bool {
    let mut r#type: hlsl_base_type = (*dst_type).e.numeric.r#type;
    let mut k: ::core::ffi::c_uint = 0;
    if !(r#type.0 == (*(*src).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_log2\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        match r#type {
            hlsl_base_type::HLSL_TYPE_FLOAT | hlsl_base_type::HLSL_TYPE_HALF => {
                if (*(*ctx).profile).major_version >= 4 as ::core::ffi::c_uint
                    && (*src).value.u[k as usize].f < 0.0f32
                {
                    hlsl_warning_(
                        ctx,
                        loc,
                        vkd3d_shader_error::VKD3D_SHADER_WARNING_HLSL_NON_FINITE_RESULT,
                        b"fold_log2\0".as_ptr() as *const ::core::ffi::c_char,
                        b"Indefinite logarithm result.\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
                (*dst).u[k as usize].f = log2f((*src).value.u[k as usize].f);
                if (*(*ctx).profile).major_version < 4 as ::core::ffi::c_uint
                    && (*dst).u[k as usize].f.is_finite() as i32 == 0
                {
                    hlsl_error_(
                        ctx,
                        loc,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_NON_FINITE_RESULT,
                        b"fold_log2\0".as_ptr() as *const ::core::ffi::c_char,
                        b"Infinities and NaNs are not allowed by the shader model.\0"
                            .as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
            }
            hlsl_base_type::HLSL_TYPE_DOUBLE => {
                if (*src).value.u[k as usize].d < 0.0f64 {
                    hlsl_warning_(
                        ctx,
                        loc,
                        vkd3d_shader_error::VKD3D_SHADER_WARNING_HLSL_NON_FINITE_RESULT,
                        b"fold_log2\0".as_ptr() as *const ::core::ffi::c_char,
                        b"Indefinite logarithm result.\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
                (*dst).u[k as usize].d = log2((*src).value.u[k as usize].d);
            }
            _ => {
                let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_0,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_0,
                    b"fold_log2\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Fold 'log2' for type %s.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (debug_hlsl_type(ctx, dst_type))
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                return r#false != 0;
            }
        }
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_neg(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src: *const hlsl_ir_constant,
) -> bool {
    let mut r#type: hlsl_base_type = (*dst_type).e.numeric.r#type;
    let mut k: ::core::ffi::c_uint = 0;
    if !(r#type.0 == (*(*src).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_neg\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        match r#type {
            hlsl_base_type::HLSL_TYPE_FLOAT | hlsl_base_type::HLSL_TYPE_HALF => {
                (*dst).u[k as usize].f = -(*src).value.u[k as usize].f;
            }
            hlsl_base_type::HLSL_TYPE_DOUBLE => {
                (*dst).u[k as usize].d = -(*src).value.u[k as usize].d;
            }
            hlsl_base_type::HLSL_TYPE_INT
            | hlsl_base_type::HLSL_TYPE_MIN16UINT
            | hlsl_base_type::HLSL_TYPE_UINT => {
                (*dst).u[k as usize].u = (*src).value.u[k as usize].u.wrapping_neg();
            }
            _ => {
                let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_0,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_0,
                    b"fold_neg\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Fold negation for type %s.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (debug_hlsl_type(ctx, dst_type))
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                return r#false != 0;
            }
        }
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_not(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src: *const hlsl_ir_constant,
) -> bool {
    let mut r#type: hlsl_base_type = (*dst_type).e.numeric.r#type;
    let mut k: ::core::ffi::c_uint = 0;
    if !(r#type.0 == (*(*src).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_not\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        match r#type {
            hlsl_base_type::HLSL_TYPE_BOOL => {
                (*dst).u[k as usize].u = !(*src).value.u[k as usize].u;
            }
            _ => {
                let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_0,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_0,
                    b"fold_not\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Fold logic 'not' for type %s.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (debug_hlsl_type(ctx, dst_type))
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                return r#false != 0;
            }
        }
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_rcp(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src: *const hlsl_ir_constant,
    mut loc: *const vkd3d_shader_location,
) -> bool {
    let mut r#type: hlsl_base_type = (*dst_type).e.numeric.r#type;
    let mut k: ::core::ffi::c_uint = 0;
    if !(r#type.0 == (*(*src).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_rcp\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        match r#type {
            hlsl_base_type::HLSL_TYPE_FLOAT | hlsl_base_type::HLSL_TYPE_HALF => {
                if (*(*ctx).profile).major_version >= 4 as ::core::ffi::c_uint
                    && (*src).value.u[k as usize].f == 0.0f32
                {
                    hlsl_warning_(
                        ctx,
                        loc,
                        vkd3d_shader_error::VKD3D_SHADER_WARNING_HLSL_DIVISION_BY_ZERO,
                        b"fold_rcp\0".as_ptr() as *const ::core::ffi::c_char,
                        b"Floating point division by zero.\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
                (*dst).u[k as usize].f = 1.0f32 / (*src).value.u[k as usize].f;
                if (*(*ctx).profile).major_version < 4 as ::core::ffi::c_uint
                    && (*dst).u[k as usize].f.is_finite() as i32 == 0
                {
                    hlsl_error_(
                        ctx,
                        loc,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_DIVISION_BY_ZERO,
                        b"fold_rcp\0".as_ptr() as *const ::core::ffi::c_char,
                        b"Infinities and NaNs are not allowed by the shader model.\0"
                            .as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
            }
            hlsl_base_type::HLSL_TYPE_DOUBLE => {
                if (*src).value.u[k as usize].d == 0.0f64 {
                    hlsl_warning_(
                        ctx,
                        loc,
                        vkd3d_shader_error::VKD3D_SHADER_WARNING_HLSL_DIVISION_BY_ZERO,
                        b"fold_rcp\0".as_ptr() as *const ::core::ffi::c_char,
                        b"Floating point division by zero.\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
                (*dst).u[k as usize].d = 1.0f64 / (*src).value.u[k as usize].d;
            }
            _ => {
                let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_0,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_0,
                    b"fold_rcp\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Fold 'rcp' for type %s.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (debug_hlsl_type(ctx, dst_type))
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                return r#false != 0;
            }
        }
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_reinterpret(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src: *const hlsl_ir_constant,
) -> bool {
    let mut k: ::core::ffi::c_uint = 0;
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        (*dst).u[k as usize] = (*src).value.u[k as usize];
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_round(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src: *const hlsl_ir_constant,
) -> bool {
    let mut r#type: hlsl_base_type = (*dst_type).e.numeric.r#type;
    let mut k: ::core::ffi::c_uint = 0;
    if !(r#type.0 == (*(*src).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_round\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        match r#type {
            hlsl_base_type::HLSL_TYPE_FLOAT | hlsl_base_type::HLSL_TYPE_HALF => {
                (*dst).u[k as usize].f = floorf((*src).value.u[k as usize].f + 0.5f32);
            }
            _ => {
                let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_0,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_0,
                    b"fold_round\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Fold 'round' for type %s.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (debug_hlsl_type(ctx, dst_type))
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                return r#false != 0;
            }
        }
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_rsq(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src: *const hlsl_ir_constant,
    mut loc: *const vkd3d_shader_location,
) -> bool {
    let mut r#type: hlsl_base_type = (*dst_type).e.numeric.r#type;
    let mut k: ::core::ffi::c_uint = 0;
    if !(r#type.0 == (*(*src).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_rsq\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        match r#type {
            hlsl_base_type::HLSL_TYPE_FLOAT | hlsl_base_type::HLSL_TYPE_HALF => {
                if (*(*ctx).profile).major_version >= 4 as ::core::ffi::c_uint {
                    if (*src).value.u[k as usize].f < 0.0f32 {
                        hlsl_warning_(
                            ctx,
                            loc,
                            vkd3d_shader_error::VKD3D_SHADER_WARNING_HLSL_IMAGINARY_NUMERIC_RESULT,
                            b"fold_rsq\0".as_ptr() as *const ::core::ffi::c_char,
                            b"Imaginary square root result.\0".as_ptr()
                                as *const ::core::ffi::c_char,
                            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                        );
                    } else if (*src).value.u[k as usize].f == 0.0f32 {
                        hlsl_warning_(
                            ctx,
                            loc,
                            vkd3d_shader_error::VKD3D_SHADER_WARNING_HLSL_IMAGINARY_NUMERIC_RESULT,
                            b"fold_rsq\0".as_ptr() as *const ::core::ffi::c_char,
                            b"Floating point division by zero.\0".as_ptr()
                                as *const ::core::ffi::c_char,
                            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                        );
                    }
                }
                (*dst).u[k as usize].f = 1.0f32 / sqrtf((*src).value.u[k as usize].f);
                if (*(*ctx).profile).major_version < 4 as ::core::ffi::c_uint
                    && (*dst).u[k as usize].f.is_finite() as i32 == 0
                {
                    hlsl_error_(
                        ctx,
                        loc,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_NON_FINITE_RESULT,
                        b"fold_rsq\0".as_ptr() as *const ::core::ffi::c_char,
                        b"Infinities and NaNs are not allowed by the shader model.\0"
                            .as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
            }
            _ => {
                let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_0,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_0,
                    b"fold_rsq\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Fold 'rsq' for type %s.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (debug_hlsl_type(ctx, dst_type))
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                return r#false != 0;
            }
        }
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_sat(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src: *const hlsl_ir_constant,
) -> bool {
    let mut r#type: hlsl_base_type = (*dst_type).e.numeric.r#type;
    let mut k: ::core::ffi::c_uint = 0;
    if !(r#type.0 == (*(*src).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_sat\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        match r#type {
            hlsl_base_type::HLSL_TYPE_FLOAT | hlsl_base_type::HLSL_TYPE_HALF => {
                (*dst).u[k as usize].f = if if 0.0f32 >= (*src).value.u[k as usize].f {
                    0.0f32
                } else {
                    (*src).value.u[k as usize].f
                } <= 1.0f32
                {
                    if 0.0f32 >= (*src).value.u[k as usize].f {
                        0.0f32
                    } else {
                        (*src).value.u[k as usize].f
                    }
                } else {
                    1.0f32
                };
            }
            _ => {
                let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_0,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_0,
                    b"fold_sat\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Fold 'sat' for type %s.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (debug_hlsl_type(ctx, dst_type))
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                return r#false != 0;
            }
        }
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_sin(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src: *const hlsl_ir_constant,
) -> bool {
    let mut r#type: hlsl_base_type = (*dst_type).e.numeric.r#type;
    let mut k: ::core::ffi::c_uint = 0;
    if !(r#type.0 == (*(*src).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_sin\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        match r#type {
            hlsl_base_type::HLSL_TYPE_FLOAT | hlsl_base_type::HLSL_TYPE_HALF => {
                (*dst).u[k as usize].f = sinf((*src).value.u[k as usize].f);
            }
            hlsl_base_type::HLSL_TYPE_DOUBLE => {
                (*dst).u[k as usize].d = sin((*src).value.u[k as usize].d);
            }
            _ => {
                let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_0,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_0,
                    b"fold_sin\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Fold 'sin' for type %s.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (debug_hlsl_type(ctx, dst_type))
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                return r#false != 0;
            }
        }
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_sqrt(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src: *const hlsl_ir_constant,
    mut loc: *const vkd3d_shader_location,
) -> bool {
    let mut r#type: hlsl_base_type = (*dst_type).e.numeric.r#type;
    let mut k: ::core::ffi::c_uint = 0;
    if !(r#type.0 == (*(*src).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_sqrt\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        match r#type {
            hlsl_base_type::HLSL_TYPE_FLOAT | hlsl_base_type::HLSL_TYPE_HALF => {
                if (*(*ctx).profile).major_version >= 4 as ::core::ffi::c_uint
                    && (*src).value.u[k as usize].f < 0.0f32
                {
                    hlsl_warning_(
                        ctx,
                        loc,
                        vkd3d_shader_error::VKD3D_SHADER_WARNING_HLSL_IMAGINARY_NUMERIC_RESULT,
                        b"fold_sqrt\0".as_ptr() as *const ::core::ffi::c_char,
                        b"Imaginary square root result.\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
                (*dst).u[k as usize].f = sqrtf((*src).value.u[k as usize].f);
                if (*(*ctx).profile).major_version < 4 as ::core::ffi::c_uint
                    && (*dst).u[k as usize].f.is_finite() as i32 == 0
                {
                    hlsl_error_(
                        ctx,
                        loc,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_NON_FINITE_RESULT,
                        b"fold_sqrt\0".as_ptr() as *const ::core::ffi::c_char,
                        b"Infinities and NaNs are not allowed by the shader model.\0"
                            .as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
            }
            hlsl_base_type::HLSL_TYPE_DOUBLE => {
                if (*src).value.u[k as usize].d < 0.0f64 {
                    hlsl_warning_(
                        ctx,
                        loc,
                        vkd3d_shader_error::VKD3D_SHADER_WARNING_HLSL_IMAGINARY_NUMERIC_RESULT,
                        b"fold_sqrt\0".as_ptr() as *const ::core::ffi::c_char,
                        b"Imaginary square root result.\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
                (*dst).u[k as usize].d = sqrt((*src).value.u[k as usize].d);
            }
            _ => {
                let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_0,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_0,
                    b"fold_sqrt\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Fold 'sqrt' for type %s.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (debug_hlsl_type(ctx, dst_type))
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                return r#false != 0;
            }
        }
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_add(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src1: *const hlsl_ir_constant,
    mut src2: *const hlsl_ir_constant,
) -> bool {
    let mut r#type: hlsl_base_type = (*dst_type).e.numeric.r#type;
    let mut k: ::core::ffi::c_uint = 0;
    if !(r#type.0 == (*(*src1).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_add\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src1->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if !(r#type.0 == (*(*crate::required(src2)).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"fold_add\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src2->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        match r#type {
            hlsl_base_type::HLSL_TYPE_FLOAT | hlsl_base_type::HLSL_TYPE_HALF => {
                (*dst).u[k as usize].f = (*src1).value.u[k as usize].f
                    + (*crate::required(src2)).value.u[k as usize].f;
            }
            hlsl_base_type::HLSL_TYPE_DOUBLE => {
                (*dst).u[k as usize].d = (*src1).value.u[k as usize].d
                    + (*crate::required(src2)).value.u[k as usize].d;
            }
            hlsl_base_type::HLSL_TYPE_INT
            | hlsl_base_type::HLSL_TYPE_MIN16UINT
            | hlsl_base_type::HLSL_TYPE_UINT => {
                (*dst).u[k as usize].u = (*src1)
                    .value
                    .u[k as usize]
                    .u
                    .wrapping_add((*crate::required(src2)).value.u[k as usize].u);
            }
            _ => {
                let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_1,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_1,
                    b"fold_add\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Fold addition for type %s.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (debug_hlsl_type(ctx, dst_type))
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                return r#false != 0;
            }
        }
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_and(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src1: *const hlsl_ir_constant,
    mut src2: *const hlsl_ir_constant,
) -> bool {
    let mut r#type: hlsl_base_type = (*dst_type).e.numeric.r#type;
    let mut k: ::core::ffi::c_uint = 0;
    if !(r#type.0 == (*(*src1).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_and\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src1->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if !(r#type.0 == (*(*crate::required(src2)).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"fold_and\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src2->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        match r#type {
            hlsl_base_type::HLSL_TYPE_INT
            | hlsl_base_type::HLSL_TYPE_MIN16UINT
            | hlsl_base_type::HLSL_TYPE_UINT
            | hlsl_base_type::HLSL_TYPE_BOOL => {
                (*dst).u[k as usize].u = (*src1).value.u[k as usize].u
                    & (*crate::required(src2)).value.u[k as usize].u;
            }
            _ => {
                let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_1,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_1,
                    b"fold_and\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Fold bit/logic and for type %s.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (debug_hlsl_type(ctx, dst_type))
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                return r#false != 0;
            }
        }
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_or(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src1: *const hlsl_ir_constant,
    mut src2: *const hlsl_ir_constant,
) -> bool {
    let mut r#type: hlsl_base_type = (*dst_type).e.numeric.r#type;
    let mut k: ::core::ffi::c_uint = 0;
    if !(r#type.0 == (*(*src1).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_or\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src1->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if !(r#type.0 == (*(*crate::required(src2)).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"fold_or\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src2->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        match r#type {
            hlsl_base_type::HLSL_TYPE_INT
            | hlsl_base_type::HLSL_TYPE_MIN16UINT
            | hlsl_base_type::HLSL_TYPE_UINT
            | hlsl_base_type::HLSL_TYPE_BOOL => {
                (*dst).u[k as usize].u = (*src1).value.u[k as usize].u
                    | (*crate::required(src2)).value.u[k as usize].u;
            }
            _ => {
                let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_1,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_1,
                    b"fold_or\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Fold bit/logic or for type %s.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (debug_hlsl_type(ctx, dst_type))
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                return r#false != 0;
            }
        }
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_bit_xor(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src1: *const hlsl_ir_constant,
    mut src2: *const hlsl_ir_constant,
) -> bool {
    let mut r#type: hlsl_base_type = (*dst_type).e.numeric.r#type;
    let mut k: ::core::ffi::c_uint = 0;
    if !(r#type.0 == (*(*src1).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_bit_xor\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src1->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if !(r#type.0 == (*(*crate::required(src2)).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"fold_bit_xor\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src2->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        match r#type {
            hlsl_base_type::HLSL_TYPE_INT
            | hlsl_base_type::HLSL_TYPE_MIN16UINT
            | hlsl_base_type::HLSL_TYPE_UINT => {
                (*dst).u[k as usize].u = (*src1).value.u[k as usize].u
                    ^ (*crate::required(src2)).value.u[k as usize].u;
            }
            _ => {
                let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_1,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_1,
                    b"fold_bit_xor\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Fold bit xor for type %s.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (debug_hlsl_type(ctx, dst_type))
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                return r#false != 0;
            }
        }
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_dot(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src1: *const hlsl_ir_constant,
    mut src2: *const hlsl_ir_constant,
) -> bool {
    let mut r#type: hlsl_base_type = (*dst_type).e.numeric.r#type;
    let mut k: ::core::ffi::c_uint = 0;
    if !(r#type.0 == (*(*src1).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_dot\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src1->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if !(r#type.0 == (*(*crate::required(src2)).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"fold_dot\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src2->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if !((*(*src1).node.data_type).e.numeric.dimx
        == (*(*crate::required(src2)).node.data_type).e.numeric.dimx)
    {
        let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_1,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_1,
            b"fold_dot\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"src1->node.data_type->e.numeric.dimx == src2->node.data_type->e.numeric.dimx\0"
                        .as_ptr() as *const ::core::ffi::c_char)
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    (*dst).u[0usize].f = 0.0f32;
    k = 0 as ::core::ffi::c_uint;
    while k < (*(*src1).node.data_type).e.numeric.dimx {
        match r#type {
            hlsl_base_type::HLSL_TYPE_FLOAT | hlsl_base_type::HLSL_TYPE_HALF => {
                (*dst).u[0usize].f
                    += (*src1).value.u[k as usize].f * (*crate::required(src2)).value.u[k as usize].f;
            }
            _ => {
                let vkd3d_dbg_class_2: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                let mut vkd3d_dbg_channel_2: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_2,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_2,
                    b"fold_dot\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Fold 'dot' for type %s.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (debug_hlsl_type(ctx, dst_type))
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                return r#false != 0;
            }
        }
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_dp2add(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src1: *const hlsl_ir_constant,
    mut src2: *const hlsl_ir_constant,
    mut src3: *const hlsl_ir_constant,
) -> bool {
    let mut r#type: hlsl_base_type = (*dst_type).e.numeric.r#type;
    let mut k: ::core::ffi::c_uint = 0;
    if !(r#type.0 == (*(*src1).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_dp2add\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src1->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if !(r#type.0 == (*(*crate::required(src2)).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"fold_dp2add\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src2->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if !(r#type.0 == (*(*crate::required(src3)).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_1,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_1,
            b"fold_dp2add\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src3->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if !((*(*src1).node.data_type).e.numeric.dimx
        == (*(*crate::required(src2)).node.data_type).e.numeric.dimx)
    {
        let vkd3d_dbg_class_2: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_2: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_2,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_2,
            b"fold_dp2add\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"src1->node.data_type->e.numeric.dimx == src2->node.data_type->e.numeric.dimx\0"
                        .as_ptr() as *const ::core::ffi::c_char)
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if !((*(*crate::required(src3)).node.data_type).e.numeric.dimx == 1 as ::core::ffi::c_uint) {
        let vkd3d_dbg_class_3: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_3: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_3,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_3,
            b"fold_dp2add\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"src3->node.data_type->e.numeric.dimx == 1\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    (*dst).u[0usize].f = (*crate::required(src3)).value.u[0usize].f;
    k = 0 as ::core::ffi::c_uint;
    while k < (*(*src1).node.data_type).e.numeric.dimx {
        match r#type {
            hlsl_base_type::HLSL_TYPE_FLOAT | hlsl_base_type::HLSL_TYPE_HALF => {
                (*dst).u[0usize].f
                    += (*src1).value.u[k as usize].f * (*crate::required(src2)).value.u[k as usize].f;
            }
            _ => {
                let vkd3d_dbg_class_4: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                let mut vkd3d_dbg_channel_4: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_4,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_4,
                    b"fold_dp2add\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Fold 'dp2add' for type %s.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (debug_hlsl_type(ctx, dst_type))
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                return r#false != 0;
            }
        }
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_div(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src1: *const hlsl_ir_constant,
    mut src2: *const hlsl_ir_constant,
    mut loc: *const vkd3d_shader_location,
) -> bool {
    let mut r#type: hlsl_base_type = (*dst_type).e.numeric.r#type;
    let mut k: ::core::ffi::c_uint = 0;
    if !(r#type.0 == (*(*src1).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_div\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src1->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if !(r#type.0 == (*(*crate::required(src2)).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"fold_div\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src2->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        match r#type {
            hlsl_base_type::HLSL_TYPE_FLOAT | hlsl_base_type::HLSL_TYPE_HALF => {
                if (*(*ctx).profile).major_version >= 4 as ::core::ffi::c_uint
                    && (*crate::required(src2)).value.u[k as usize].f
                        == 0 as ::core::ffi::c_int as ::core::ffi::c_float
                {
                    hlsl_warning_(
                        ctx,
                        loc,
                        vkd3d_shader_error::VKD3D_SHADER_WARNING_HLSL_DIVISION_BY_ZERO,
                        b"fold_div\0".as_ptr() as *const ::core::ffi::c_char,
                        b"Floating point division by zero.\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
                (*dst).u[k as usize].f = (*src1).value.u[k as usize].f
                    / (*crate::required(src2)).value.u[k as usize].f;
                if (*(*ctx).profile).major_version < 4 as ::core::ffi::c_uint
                    && (*dst).u[k as usize].f.is_finite() as i32 == 0
                {
                    hlsl_error_(
                        ctx,
                        loc,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_DIVISION_BY_ZERO,
                        b"fold_div\0".as_ptr() as *const ::core::ffi::c_char,
                        b"Infinities and NaNs are not allowed by the shader model.\0"
                            .as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
            }
            hlsl_base_type::HLSL_TYPE_DOUBLE => {
                if (*crate::required(src2)).value.u[k as usize].d
                    == 0 as ::core::ffi::c_int as ::core::ffi::c_double
                {
                    hlsl_warning_(
                        ctx,
                        loc,
                        vkd3d_shader_error::VKD3D_SHADER_WARNING_HLSL_DIVISION_BY_ZERO,
                        b"fold_div\0".as_ptr() as *const ::core::ffi::c_char,
                        b"Floating point division by zero.\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                }
                (*dst).u[k as usize].d = (*src1).value.u[k as usize].d
                    / (*crate::required(src2)).value.u[k as usize].d;
            }
            hlsl_base_type::HLSL_TYPE_INT => {
                if (*crate::required(src2)).value.u[k as usize].i == 0 as int32_t {
                    hlsl_error_(
                        ctx,
                        loc,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_DIVISION_BY_ZERO,
                        b"fold_div\0".as_ptr() as *const ::core::ffi::c_char,
                        b"Division by zero.\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                    return r#false != 0;
                }
                if (*src1).value.u[k as usize].i == INT_MIN as int32_t
                    && (*crate::required(src2)).value.u[k as usize].i == -1 as int32_t
                {
                    (*dst).u[k as usize].i = INT_MIN as int32_t;
                } else {
                    (*dst).u[k as usize].i = (*src1).value.u[k as usize].i
                        / (*crate::required(src2)).value.u[k as usize].i;
                }
            }
            hlsl_base_type::HLSL_TYPE_MIN16UINT | hlsl_base_type::HLSL_TYPE_UINT => {
                if (*crate::required(src2)).value.u[k as usize].u == 0 as uint32_t {
                    hlsl_error_(
                        ctx,
                        loc,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_DIVISION_BY_ZERO,
                        b"fold_div\0".as_ptr() as *const ::core::ffi::c_char,
                        b"Division by zero.\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                    return r#false != 0;
                }
                (*dst).u[k as usize].u = (*src1)
                    .value
                    .u[k as usize]
                    .u
                    .wrapping_div((*crate::required(src2)).value.u[k as usize].u);
            }
            _ => {
                let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_1,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_1,
                    b"fold_div\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Fold division for type %s.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (debug_hlsl_type(ctx, dst_type))
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                return r#false != 0;
            }
        }
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_equal(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src1: *const hlsl_ir_constant,
    mut src2: *const hlsl_ir_constant,
) -> bool {
    let mut k: ::core::ffi::c_uint = 0;
    if !((*dst_type).e.numeric.r#type.0 == hlsl_base_type::HLSL_TYPE_BOOL.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_equal\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"dst_type->e.numeric.type == HLSL_TYPE_BOOL\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if !((*(*src1).node.data_type).e.numeric.r#type.0
        == (*(*crate::required(src2)).node.data_type).e.numeric.r#type.0)
    {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"fold_equal\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"src1->node.data_type->e.numeric.type == src2->node.data_type->e.numeric.type\0"
                        .as_ptr() as *const ::core::ffi::c_char)
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        match (*(*src1).node.data_type).e.numeric.r#type {
            hlsl_base_type::HLSL_TYPE_FLOAT | hlsl_base_type::HLSL_TYPE_HALF => {
                (*dst).u[k as usize].u = ((*src1).value.u[k as usize].f
                    == (*crate::required(src2)).value.u[k as usize].f) as ::core::ffi::c_int as uint32_t;
            }
            hlsl_base_type::HLSL_TYPE_DOUBLE => {
                (*dst).u[k as usize].u = ((*src1).value.u[k as usize].d
                    == (*crate::required(src2)).value.u[k as usize].d) as ::core::ffi::c_int as uint32_t;
            }
            hlsl_base_type::HLSL_TYPE_INT
            | hlsl_base_type::HLSL_TYPE_UINT
            | hlsl_base_type::HLSL_TYPE_BOOL
            | hlsl_base_type::HLSL_TYPE_MIN16UINT => {
                (*dst).u[k as usize].u = ((*src1).value.u[k as usize].u
                    == (*crate::required(src2)).value.u[k as usize].u) as ::core::ffi::c_int as uint32_t;
            }
            _ => {}
        }
        (*dst).u[k as usize].u = ((*dst).u[k as usize].u as ::core::ffi::c_uint)
            .wrapping_mul(!(0 as ::core::ffi::c_uint)) as uint32_t;
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_gequal(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src1: *const hlsl_ir_constant,
    mut src2: *const hlsl_ir_constant,
) -> bool {
    let mut k: ::core::ffi::c_uint = 0;
    if !((*dst_type).e.numeric.r#type.0 == hlsl_base_type::HLSL_TYPE_BOOL.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_gequal\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"dst_type->e.numeric.type == HLSL_TYPE_BOOL\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if !((*(*src1).node.data_type).e.numeric.r#type.0
        == (*(*crate::required(src2)).node.data_type).e.numeric.r#type.0)
    {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"fold_gequal\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"src1->node.data_type->e.numeric.type == src2->node.data_type->e.numeric.type\0"
                        .as_ptr() as *const ::core::ffi::c_char)
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        match (*(*src1).node.data_type).e.numeric.r#type {
            hlsl_base_type::HLSL_TYPE_FLOAT | hlsl_base_type::HLSL_TYPE_HALF => {
                (*dst).u[k as usize].u = ((*src1).value.u[k as usize].f
                    >= (*crate::required(src2)).value.u[k as usize].f) as ::core::ffi::c_int as uint32_t;
            }
            hlsl_base_type::HLSL_TYPE_DOUBLE => {
                (*dst).u[k as usize].u = ((*src1).value.u[k as usize].d
                    >= (*crate::required(src2)).value.u[k as usize].d) as ::core::ffi::c_int as uint32_t;
            }
            hlsl_base_type::HLSL_TYPE_INT => {
                (*dst).u[k as usize].u = ((*src1).value.u[k as usize].i
                    >= (*crate::required(src2)).value.u[k as usize].i) as ::core::ffi::c_int as uint32_t;
            }
            hlsl_base_type::HLSL_TYPE_UINT
            | hlsl_base_type::HLSL_TYPE_BOOL
            | hlsl_base_type::HLSL_TYPE_MIN16UINT => {
                (*dst).u[k as usize].u = ((*src1).value.u[k as usize].u
                    >= (*crate::required(src2)).value.u[k as usize].u) as ::core::ffi::c_int as uint32_t;
            }
            _ => {}
        }
        (*dst).u[k as usize].u = ((*dst).u[k as usize].u as ::core::ffi::c_uint)
            .wrapping_mul(!(0 as ::core::ffi::c_uint)) as uint32_t;
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_less(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src1: *const hlsl_ir_constant,
    mut src2: *const hlsl_ir_constant,
) -> bool {
    let mut k: ::core::ffi::c_uint = 0;
    if !((*dst_type).e.numeric.r#type.0 == hlsl_base_type::HLSL_TYPE_BOOL.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_less\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"dst_type->e.numeric.type == HLSL_TYPE_BOOL\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if !((*(*src1).node.data_type).e.numeric.r#type.0
        == (*(*crate::required(src2)).node.data_type).e.numeric.r#type.0)
    {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"fold_less\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"src1->node.data_type->e.numeric.type == src2->node.data_type->e.numeric.type\0"
                        .as_ptr() as *const ::core::ffi::c_char)
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        match (*(*src1).node.data_type).e.numeric.r#type {
            hlsl_base_type::HLSL_TYPE_FLOAT | hlsl_base_type::HLSL_TYPE_HALF => {
                (*dst).u[k as usize].u = ((*src1).value.u[k as usize].f
                    < (*crate::required(src2)).value.u[k as usize].f) as ::core::ffi::c_int as uint32_t;
            }
            hlsl_base_type::HLSL_TYPE_DOUBLE => {
                (*dst).u[k as usize].u = ((*src1).value.u[k as usize].d
                    < (*crate::required(src2)).value.u[k as usize].d) as ::core::ffi::c_int as uint32_t;
            }
            hlsl_base_type::HLSL_TYPE_INT => {
                (*dst).u[k as usize].u = ((*src1).value.u[k as usize].i
                    < (*crate::required(src2)).value.u[k as usize].i) as ::core::ffi::c_int as uint32_t;
            }
            hlsl_base_type::HLSL_TYPE_UINT
            | hlsl_base_type::HLSL_TYPE_BOOL
            | hlsl_base_type::HLSL_TYPE_MIN16UINT => {
                (*dst).u[k as usize].u = ((*src1).value.u[k as usize].u
                    < (*crate::required(src2)).value.u[k as usize].u) as ::core::ffi::c_int as uint32_t;
            }
            _ => {}
        }
        (*dst).u[k as usize].u = ((*dst).u[k as usize].u as ::core::ffi::c_uint)
            .wrapping_mul(!(0 as ::core::ffi::c_uint)) as uint32_t;
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_lshift(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src1: *const hlsl_ir_constant,
    mut src2: *const hlsl_ir_constant,
) -> bool {
    let mut k: ::core::ffi::c_uint = 0;
    if !((*dst_type).e.numeric.r#type.0 == (*(*src1).node.data_type).e.numeric.r#type.0)
    {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_lshift\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"dst_type->e.numeric.type == src1->node.data_type->e.numeric.type\0"
                        .as_ptr() as *const ::core::ffi::c_char)
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if !((*(*crate::required(src2)).node.data_type).e.numeric.r#type.0 == hlsl_base_type::HLSL_TYPE_INT.0)
    {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"fold_lshift\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"src2->node.data_type->e.numeric.type == HLSL_TYPE_INT\0"
                        .as_ptr() as *const ::core::ffi::c_char)
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        let mut shift: ::core::ffi::c_uint = ((*crate::required(src2)).value.u[k as usize].u
            as ::core::ffi::c_uint)
            .wrapping_rem(32 as ::core::ffi::c_uint);
        match (*(*src1).node.data_type).e.numeric.r#type {
            hlsl_base_type::HLSL_TYPE_INT
            | hlsl_base_type::HLSL_TYPE_MIN16UINT
            | hlsl_base_type::HLSL_TYPE_UINT => {
                (*dst).u[k as usize].u = (*src1).value.u[k as usize].u << shift;
            }
            _ => {
                let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
                let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_1,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_1,
                    b"fold_lshift\0".as_ptr() as *const ::core::ffi::c_char,
                    b"%s:%u: Unreachable code reached.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (b"/source/libs/vkd3d-shader/hlsl_constant_ops.c\0"
                                .as_ptr() as *const ::core::ffi::c_char)
                                as *const ::core::ffi::c_void,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            integer: (1159 as ::core::ffi::c_int) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
                unreachable!();
            }
        }
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_mad(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src1: *const hlsl_ir_constant,
    mut src2: *const hlsl_ir_constant,
    mut src3: *const hlsl_ir_constant,
) -> bool {
    let mut r#type: hlsl_base_type = (*dst_type).e.numeric.r#type;
    let mut k: ::core::ffi::c_uint = 0;
    if !(r#type.0 == (*(*src1).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_mad\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src1->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if !(r#type.0 == (*(*crate::required(src2)).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"fold_mad\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src2->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if !(r#type.0 == (*(*crate::required(src3)).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_1,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_1,
            b"fold_mad\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src3->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        match r#type {
            hlsl_base_type::HLSL_TYPE_FLOAT | hlsl_base_type::HLSL_TYPE_HALF => {
                (*dst).u[k as usize].f = fmaf(
                    (*src1).value.u[k as usize].f,
                    (*crate::required(src2)).value.u[k as usize].f,
                    (*crate::required(src3)).value.u[k as usize].f,
                );
            }
            hlsl_base_type::HLSL_TYPE_DOUBLE => {
                (*dst).u[k as usize].d = fma(
                    (*src1).value.u[k as usize].d,
                    (*crate::required(src2)).value.u[k as usize].d,
                    (*crate::required(src3)).value.u[k as usize].d,
                );
            }
            hlsl_base_type::HLSL_TYPE_INT
            | hlsl_base_type::HLSL_TYPE_MIN16UINT
            | hlsl_base_type::HLSL_TYPE_UINT => {
                (*dst).u[k as usize].u = (*src1)
                    .value
                    .u[k as usize]
                    .u
                    .wrapping_mul((*crate::required(src2)).value.u[k as usize].u)
                    .wrapping_add((*crate::required(src3)).value.u[k as usize].u);
            }
            _ => {
                let vkd3d_dbg_class_2: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                let mut vkd3d_dbg_channel_2: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_2,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_2,
                    b"fold_mad\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Fold 'mad' for type %s.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (debug_hlsl_type(ctx, dst_type))
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                return r#false != 0;
            }
        }
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_max(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src1: *const hlsl_ir_constant,
    mut src2: *const hlsl_ir_constant,
) -> bool {
    let mut r#type: hlsl_base_type = (*dst_type).e.numeric.r#type;
    let mut k: ::core::ffi::c_uint = 0;
    if !(r#type.0 == (*(*src1).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_max\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src1->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if !(r#type.0 == (*(*crate::required(src2)).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"fold_max\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src2->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        match r#type {
            hlsl_base_type::HLSL_TYPE_FLOAT | hlsl_base_type::HLSL_TYPE_HALF => {
                (*dst).u[k as usize].f = fmaxf(
                    (*src1).value.u[k as usize].f,
                    (*crate::required(src2)).value.u[k as usize].f,
                );
            }
            hlsl_base_type::HLSL_TYPE_DOUBLE => {
                (*dst).u[k as usize].d = fmax(
                    (*src1).value.u[k as usize].d,
                    (*crate::required(src2)).value.u[k as usize].d,
                );
            }
            hlsl_base_type::HLSL_TYPE_INT => {
                (*dst).u[k as usize].i = if (*src1).value.u[k as usize].i
                    >= (*crate::required(src2)).value.u[k as usize].i
                {
                    (*src1).value.u[k as usize].i
                } else {
                    (*crate::required(src2)).value.u[k as usize].i
                };
            }
            hlsl_base_type::HLSL_TYPE_MIN16UINT | hlsl_base_type::HLSL_TYPE_UINT => {
                (*dst).u[k as usize].u = if (*src1).value.u[k as usize].u
                    >= (*crate::required(src2)).value.u[k as usize].u
                {
                    (*src1).value.u[k as usize].u
                } else {
                    (*crate::required(src2)).value.u[k as usize].u
                };
            }
            _ => {
                let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_1,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_1,
                    b"fold_max\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Fold max for type %s.\n\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (debug_hlsl_type(ctx, dst_type))
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                return r#false != 0;
            }
        }
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_min(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src1: *const hlsl_ir_constant,
    mut src2: *const hlsl_ir_constant,
) -> bool {
    let mut r#type: hlsl_base_type = (*dst_type).e.numeric.r#type;
    let mut k: ::core::ffi::c_uint = 0;
    if !(r#type.0 == (*(*src1).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_min\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src1->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if !(r#type.0 == (*(*crate::required(src2)).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"fold_min\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src2->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        match r#type {
            hlsl_base_type::HLSL_TYPE_FLOAT | hlsl_base_type::HLSL_TYPE_HALF => {
                (*dst).u[k as usize].f = fminf(
                    (*src1).value.u[k as usize].f,
                    (*crate::required(src2)).value.u[k as usize].f,
                );
            }
            hlsl_base_type::HLSL_TYPE_DOUBLE => {
                (*dst).u[k as usize].d = fmin(
                    (*src1).value.u[k as usize].d,
                    (*crate::required(src2)).value.u[k as usize].d,
                );
            }
            hlsl_base_type::HLSL_TYPE_INT => {
                (*dst).u[k as usize].i = if (*src1).value.u[k as usize].i
                    <= (*crate::required(src2)).value.u[k as usize].i
                {
                    (*src1).value.u[k as usize].i
                } else {
                    (*crate::required(src2)).value.u[k as usize].i
                };
            }
            hlsl_base_type::HLSL_TYPE_MIN16UINT | hlsl_base_type::HLSL_TYPE_UINT => {
                (*dst).u[k as usize].u = if (*src1).value.u[k as usize].u
                    <= (*crate::required(src2)).value.u[k as usize].u
                {
                    (*src1).value.u[k as usize].u
                } else {
                    (*crate::required(src2)).value.u[k as usize].u
                };
            }
            _ => {
                let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_1,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_1,
                    b"fold_min\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Fold min for type %s.\n\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (debug_hlsl_type(ctx, dst_type))
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                return r#false != 0;
            }
        }
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_mod(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src1: *const hlsl_ir_constant,
    mut src2: *const hlsl_ir_constant,
    mut loc: *const vkd3d_shader_location,
) -> bool {
    let mut r#type: hlsl_base_type = (*dst_type).e.numeric.r#type;
    let mut k: ::core::ffi::c_uint = 0;
    let mut x: ::core::ffi::c_float = 0.;
    let mut y: ::core::ffi::c_float = 0.;
    if !(r#type.0 == (*(*src1).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_mod\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src1->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if !(r#type.0 == (*(*crate::required(src2)).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"fold_mod\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src2->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        match r#type {
            hlsl_base_type::HLSL_TYPE_FLOAT | hlsl_base_type::HLSL_TYPE_HALF => {
                x = (*src1).value.u[k as usize].f;
                y = (*crate::required(src2)).value.u[k as usize].f;
                (*dst).u[k as usize].f = x - truncf(x / y) * y;
            }
            hlsl_base_type::HLSL_TYPE_INT => {
                if (*crate::required(src2)).value.u[k as usize].i == 0 as int32_t {
                    hlsl_error_(
                        ctx,
                        loc,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_DIVISION_BY_ZERO,
                        b"fold_mod\0".as_ptr() as *const ::core::ffi::c_char,
                        b"Division by zero.\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                    return r#false != 0;
                }
                if (*src1).value.u[k as usize].i == INT_MIN as int32_t
                    && (*crate::required(src2)).value.u[k as usize].i == -1 as int32_t
                {
                    (*dst).u[k as usize].i = 0 as ::core::ffi::c_int as int32_t;
                } else {
                    (*dst).u[k as usize].i = (*src1).value.u[k as usize].i
                        % (*crate::required(src2)).value.u[k as usize].i;
                }
            }
            hlsl_base_type::HLSL_TYPE_MIN16UINT | hlsl_base_type::HLSL_TYPE_UINT => {
                if (*crate::required(src2)).value.u[k as usize].u == 0 as uint32_t {
                    hlsl_error_(
                        ctx,
                        loc,
                        vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_DIVISION_BY_ZERO,
                        b"fold_mod\0".as_ptr() as *const ::core::ffi::c_char,
                        b"Division by zero.\0".as_ptr() as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                    return r#false != 0;
                }
                (*dst).u[k as usize].u = (*src1)
                    .value
                    .u[k as usize]
                    .u
                    .wrapping_rem((*crate::required(src2)).value.u[k as usize].u);
            }
            _ => {
                let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_1,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_1,
                    b"fold_mod\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Fold modulus for type %s.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (debug_hlsl_type(ctx, dst_type))
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                return r#false != 0;
            }
        }
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_mul(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src1: *const hlsl_ir_constant,
    mut src2: *const hlsl_ir_constant,
) -> bool {
    let mut r#type: hlsl_base_type = (*dst_type).e.numeric.r#type;
    let mut k: ::core::ffi::c_uint = 0;
    if !(r#type.0 == (*(*src1).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_mul\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src1->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if !(r#type.0 == (*(*crate::required(src2)).node.data_type).e.numeric.r#type.0) {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"fold_mul\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"type == src2->node.data_type->e.numeric.type\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        match r#type {
            hlsl_base_type::HLSL_TYPE_FLOAT | hlsl_base_type::HLSL_TYPE_HALF => {
                (*dst).u[k as usize].f = (*src1).value.u[k as usize].f
                    * (*crate::required(src2)).value.u[k as usize].f;
            }
            hlsl_base_type::HLSL_TYPE_DOUBLE => {
                (*dst).u[k as usize].d = (*src1).value.u[k as usize].d
                    * (*crate::required(src2)).value.u[k as usize].d;
            }
            hlsl_base_type::HLSL_TYPE_INT
            | hlsl_base_type::HLSL_TYPE_MIN16UINT
            | hlsl_base_type::HLSL_TYPE_UINT => {
                (*dst).u[k as usize].u = (*src1)
                    .value
                    .u[k as usize]
                    .u
                    .wrapping_mul((*crate::required(src2)).value.u[k as usize].u);
            }
            _ => {
                let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_1,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_1,
                    b"fold_mul\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Fold multiplication for type %s.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (debug_hlsl_type(ctx, dst_type))
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                return r#false != 0;
            }
        }
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_nequal(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src1: *const hlsl_ir_constant,
    mut src2: *const hlsl_ir_constant,
) -> bool {
    let mut k: ::core::ffi::c_uint = 0;
    if !((*dst_type).e.numeric.r#type.0 == hlsl_base_type::HLSL_TYPE_BOOL.0) {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_nequal\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"dst_type->e.numeric.type == HLSL_TYPE_BOOL\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if !((*(*src1).node.data_type).e.numeric.r#type.0
        == (*(*crate::required(src2)).node.data_type).e.numeric.r#type.0)
    {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"fold_nequal\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"src1->node.data_type->e.numeric.type == src2->node.data_type->e.numeric.type\0"
                        .as_ptr() as *const ::core::ffi::c_char)
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        match (*(*src1).node.data_type).e.numeric.r#type {
            hlsl_base_type::HLSL_TYPE_FLOAT | hlsl_base_type::HLSL_TYPE_HALF => {
                (*dst).u[k as usize].u = ((*src1).value.u[k as usize].f
                    != (*crate::required(src2)).value.u[k as usize].f) as ::core::ffi::c_int as uint32_t;
            }
            hlsl_base_type::HLSL_TYPE_DOUBLE => {
                (*dst).u[k as usize].u = ((*src1).value.u[k as usize].d
                    != (*crate::required(src2)).value.u[k as usize].d) as ::core::ffi::c_int as uint32_t;
            }
            hlsl_base_type::HLSL_TYPE_INT
            | hlsl_base_type::HLSL_TYPE_UINT
            | hlsl_base_type::HLSL_TYPE_BOOL
            | hlsl_base_type::HLSL_TYPE_MIN16UINT => {
                (*dst).u[k as usize].u = ((*src1).value.u[k as usize].u
                    != (*crate::required(src2)).value.u[k as usize].u) as ::core::ffi::c_int as uint32_t;
            }
            _ => {}
        }
        (*dst).u[k as usize].u = ((*dst).u[k as usize].u as ::core::ffi::c_uint)
            .wrapping_mul(!(0 as ::core::ffi::c_uint)) as uint32_t;
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_ternary(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src1: *const hlsl_ir_constant,
    mut src2: *const hlsl_ir_constant,
    mut src3: *const hlsl_ir_constant,
) -> bool {
    let mut k: ::core::ffi::c_uint = 0;
    if !((*dst_type).e.numeric.r#type.0 == (*(*crate::required(src2)).node.data_type).e.numeric.r#type.0)
    {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_ternary\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"dst_type->e.numeric.type == src2->node.data_type->e.numeric.type\0"
                        .as_ptr() as *const ::core::ffi::c_char)
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if !((*dst_type).e.numeric.r#type.0 == (*(*crate::required(src3)).node.data_type).e.numeric.r#type.0)
    {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"fold_ternary\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"dst_type->e.numeric.type == src3->node.data_type->e.numeric.type\0"
                        .as_ptr() as *const ::core::ffi::c_char)
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if !((*(*src1).node.data_type).e.numeric.r#type.0
        == hlsl_base_type::HLSL_TYPE_BOOL.0)
    {
        let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_1,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_1,
            b"fold_ternary\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"src1->node.data_type->e.numeric.type == HLSL_TYPE_BOOL\0"
                        .as_ptr() as *const ::core::ffi::c_char)
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        (*dst).u[k as usize] = if (*src1).value.u[k as usize].u != 0 {
            (*crate::required(src2)).value.u[k as usize]
        } else {
            (*crate::required(src3)).value.u[k as usize]
        };
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
unsafe extern "C" fn fold_rshift(
    mut ctx: *mut hlsl_ctx,
    mut dst: *mut hlsl_constant_value,
    mut dst_type: *const hlsl_type,
    mut src1: *const hlsl_ir_constant,
    mut src2: *const hlsl_ir_constant,
) -> bool {
    let mut k: ::core::ffi::c_uint = 0;
    if !((*dst_type).e.numeric.r#type.0 == (*(*src1).node.data_type).e.numeric.r#type.0)
    {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"fold_rshift\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"dst_type->e.numeric.type == src1->node.data_type->e.numeric.type\0"
                        .as_ptr() as *const ::core::ffi::c_char)
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    if !((*(*crate::required(src2)).node.data_type).e.numeric.r#type.0 == hlsl_base_type::HLSL_TYPE_INT.0)
    {
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"fold_rshift\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"src2->node.data_type->e.numeric.type == HLSL_TYPE_INT\0"
                        .as_ptr() as *const ::core::ffi::c_char)
                        as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    k = 0 as ::core::ffi::c_uint;
    while k < (*dst_type).e.numeric.dimx {
        let mut shift: ::core::ffi::c_uint = ((*crate::required(src2)).value.u[k as usize].u
            as ::core::ffi::c_uint)
            .wrapping_rem(32 as ::core::ffi::c_uint);
        match (*(*src1).node.data_type).e.numeric.r#type {
            hlsl_base_type::HLSL_TYPE_INT => {
                (*dst).u[k as usize].i = (*src1).value.u[k as usize].i >> shift;
            }
            hlsl_base_type::HLSL_TYPE_MIN16UINT | hlsl_base_type::HLSL_TYPE_UINT => {
                (*dst).u[k as usize].u = (*src1).value.u[k as usize].u >> shift;
            }
            _ => {
                let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
                let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel_1,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class_1,
                    b"fold_rshift\0".as_ptr() as *const ::core::ffi::c_char,
                    b"%s:%u: Unreachable code reached.\n\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (b"/source/libs/vkd3d-shader/hlsl_constant_ops.c\0"
                                .as_ptr() as *const ::core::ffi::c_char)
                                as *const ::core::ffi::c_void,
                        },
                        crate::c2rust_stable_varargs::Slot {
                            integer: (1452 as ::core::ffi::c_int) as u32 as u64,
                        },
                    ]
                        .as_ptr(),
                );
                unreachable!();
            }
        }
        k = k.wrapping_add(1);
    }
    return r#true != 0;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_fold_constant_exprs(
    mut ctx: *mut hlsl_ctx,
    mut instr: *mut hlsl_ir_node,
    mut block: *mut hlsl_block,
) -> *mut hlsl_ir_node {
    let mut arg1: *mut hlsl_ir_constant = ::core::ptr::null_mut::<hlsl_ir_constant>();
    let mut arg2: *mut hlsl_ir_constant = ::core::ptr::null_mut::<hlsl_ir_constant>();
    let mut arg3: *mut hlsl_ir_constant = ::core::ptr::null_mut::<hlsl_ir_constant>();
    let mut res: hlsl_constant_value = hlsl_constant_value {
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
    let mut expr: *mut hlsl_ir_expr = ::core::ptr::null_mut::<hlsl_ir_expr>();
    let mut i: ::core::ffi::c_uint = 0;
    let mut success: bool = false;
    if (*instr).r#type.0 != hlsl_ir_node_type::HLSL_IR_EXPR.0 {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    expr = hlsl_ir_expr(instr);
    if (*expr).operands[0usize].node.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    if (*(*instr).data_type).class.0 > hlsl_type_class::HLSL_CLASS_VECTOR.0 {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    i = 0 as ::core::ffi::c_uint;
    while (i as usize)
        < ::core::mem::size_of::<[hlsl_src; 3]>()
            .wrapping_div(::core::mem::size_of::<hlsl_src>())
    {
        if !(*expr).operands[i as usize].node.is_null() {
            if (*(*expr).operands[i as usize].node).r#type.0
                != hlsl_ir_node_type::HLSL_IR_CONSTANT.0
            {
                return ::core::ptr::null_mut::<hlsl_ir_node>();
            }
            if !((*(*(*expr).operands[i as usize].node).data_type).class.0
                <= hlsl_type_class::HLSL_CLASS_VECTOR.0)
            {
                let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
                let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class,
                    b"hlsl_fold_constant_exprs\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (b"expr->operands[i].node->data_type->class <= HLSL_CLASS_VECTOR\0"
                                .as_ptr() as *const ::core::ffi::c_char)
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
            }
        }
        i = i.wrapping_add(1);
    }
    arg1 = hlsl_ir_constant((*expr).operands[0usize].node);
    if !(*expr).operands[1usize].node.is_null() {
        arg2 = hlsl_ir_constant((*expr).operands[1usize].node);
    }
    if !(*expr).operands[2usize].node.is_null() {
        arg3 = hlsl_ir_constant((*expr).operands[2usize].node);
    }
    match (*expr).op {
        hlsl_ir_expr_op::HLSL_OP1_ABS => {
            success = fold_abs(ctx, &raw mut res, (*instr).data_type, arg1);
        }
        hlsl_ir_expr_op::HLSL_OP1_BIT_NOT => {
            success = fold_bit_not(ctx, &raw mut res, (*instr).data_type, arg1);
        }
        hlsl_ir_expr_op::HLSL_OP1_CAST => {
            success = fold_cast(ctx, &raw mut res, (*instr).data_type, arg1);
        }
        hlsl_ir_expr_op::HLSL_OP1_CEIL => {
            success = fold_ceil(ctx, &raw mut res, (*instr).data_type, arg1);
        }
        hlsl_ir_expr_op::HLSL_OP1_CLZ => {
            success = fold_clz(ctx, &raw mut res, (*instr).data_type, arg1);
        }
        hlsl_ir_expr_op::HLSL_OP1_COS => {
            success = fold_cos(ctx, &raw mut res, (*instr).data_type, arg1);
        }
        hlsl_ir_expr_op::HLSL_OP1_COUNTBITS => {
            success = fold_countbits(ctx, &raw mut res, (*instr).data_type, arg1);
        }
        hlsl_ir_expr_op::HLSL_OP1_CTZ => {
            success = fold_ctz(ctx, &raw mut res, (*instr).data_type, arg1);
        }
        hlsl_ir_expr_op::HLSL_OP1_EXP2 => {
            success = fold_exp2(ctx, &raw mut res, (*instr).data_type, arg1);
        }
        hlsl_ir_expr_op::HLSL_OP1_FLOOR => {
            success = fold_floor(ctx, &raw mut res, (*instr).data_type, arg1);
        }
        hlsl_ir_expr_op::HLSL_OP1_FRACT => {
            success = fold_fract(ctx, &raw mut res, (*instr).data_type, arg1);
        }
        hlsl_ir_expr_op::HLSL_OP1_LOG2 => {
            success = fold_log2(
                ctx,
                &raw mut res,
                (*instr).data_type,
                arg1,
                &raw mut (*instr).loc,
            );
        }
        hlsl_ir_expr_op::HLSL_OP1_NEG => {
            success = fold_neg(ctx, &raw mut res, (*instr).data_type, arg1);
        }
        hlsl_ir_expr_op::HLSL_OP1_LOGIC_NOT => {
            success = fold_not(ctx, &raw mut res, (*instr).data_type, arg1);
        }
        hlsl_ir_expr_op::HLSL_OP1_RCP => {
            success = fold_rcp(
                ctx,
                &raw mut res,
                (*instr).data_type,
                arg1,
                &raw mut (*instr).loc,
            );
        }
        hlsl_ir_expr_op::HLSL_OP1_REINTERPRET => {
            success = fold_reinterpret(ctx, &raw mut res, (*instr).data_type, arg1);
        }
        hlsl_ir_expr_op::HLSL_OP1_ROUND => {
            success = fold_round(ctx, &raw mut res, (*instr).data_type, arg1);
        }
        hlsl_ir_expr_op::HLSL_OP1_RSQ => {
            success = fold_rsq(
                ctx,
                &raw mut res,
                (*instr).data_type,
                arg1,
                &raw mut (*instr).loc,
            );
        }
        hlsl_ir_expr_op::HLSL_OP1_SAT => {
            success = fold_sat(ctx, &raw mut res, (*instr).data_type, arg1);
        }
        hlsl_ir_expr_op::HLSL_OP1_SIN => {
            success = fold_sin(ctx, &raw mut res, (*instr).data_type, arg1);
        }
        hlsl_ir_expr_op::HLSL_OP1_SQRT => {
            success = fold_sqrt(
                ctx,
                &raw mut res,
                (*instr).data_type,
                arg1,
                &raw mut (*instr).loc,
            );
        }
        hlsl_ir_expr_op::HLSL_OP2_ADD => {
            success = fold_add(ctx, &raw mut res, (*instr).data_type, arg1, arg2);
        }
        hlsl_ir_expr_op::HLSL_OP2_BIT_AND | hlsl_ir_expr_op::HLSL_OP2_LOGIC_AND => {
            success = fold_and(ctx, &raw mut res, (*instr).data_type, arg1, arg2);
        }
        hlsl_ir_expr_op::HLSL_OP2_BIT_OR | hlsl_ir_expr_op::HLSL_OP2_LOGIC_OR => {
            success = fold_or(ctx, &raw mut res, (*instr).data_type, arg1, arg2);
        }
        hlsl_ir_expr_op::HLSL_OP2_BIT_XOR => {
            success = fold_bit_xor(ctx, &raw mut res, (*instr).data_type, arg1, arg2);
        }
        hlsl_ir_expr_op::HLSL_OP2_DOT => {
            success = fold_dot(ctx, &raw mut res, (*instr).data_type, arg1, arg2);
        }
        hlsl_ir_expr_op::HLSL_OP2_DIV => {
            success = fold_div(
                ctx,
                &raw mut res,
                (*instr).data_type,
                arg1,
                arg2,
                &raw mut (*instr).loc,
            );
        }
        hlsl_ir_expr_op::HLSL_OP2_EQUAL => {
            success = fold_equal(ctx, &raw mut res, (*instr).data_type, arg1, arg2);
        }
        hlsl_ir_expr_op::HLSL_OP2_GEQUAL => {
            success = fold_gequal(ctx, &raw mut res, (*instr).data_type, arg1, arg2);
        }
        hlsl_ir_expr_op::HLSL_OP2_LESS => {
            success = fold_less(ctx, &raw mut res, (*instr).data_type, arg1, arg2);
        }
        hlsl_ir_expr_op::HLSL_OP2_LSHIFT => {
            success = fold_lshift(ctx, &raw mut res, (*instr).data_type, arg1, arg2);
        }
        hlsl_ir_expr_op::HLSL_OP2_MAX => {
            success = fold_max(ctx, &raw mut res, (*instr).data_type, arg1, arg2);
        }
        hlsl_ir_expr_op::HLSL_OP2_MIN => {
            success = fold_min(ctx, &raw mut res, (*instr).data_type, arg1, arg2);
        }
        hlsl_ir_expr_op::HLSL_OP2_MOD => {
            success = fold_mod(
                ctx,
                &raw mut res,
                (*instr).data_type,
                arg1,
                arg2,
                &raw mut (*instr).loc,
            );
        }
        hlsl_ir_expr_op::HLSL_OP2_MUL => {
            success = fold_mul(ctx, &raw mut res, (*instr).data_type, arg1, arg2);
        }
        hlsl_ir_expr_op::HLSL_OP2_NEQUAL => {
            success = fold_nequal(ctx, &raw mut res, (*instr).data_type, arg1, arg2);
        }
        hlsl_ir_expr_op::HLSL_OP2_POW => {
            for lane in 0..(*(*instr).data_type).e.numeric.dimx as usize {
                let base = (*arg1).value.u[lane].f;
                let exponent = (*crate::required(arg2)).value.u[lane].f;
                res.u[lane].f = if base == 0.0 && exponent > 0.0 {
                    0.0
                } else {
                    let log = log2f(base);
                    if !log.is_finite() {
                        hlsl_error_(
                            ctx, &raw mut (*instr).loc,
                            vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_NON_FINITE_RESULT,
                            c"hlsl_fold_constant_exprs".as_ptr(),
                            c"Infinities and NaNs are not allowed by the shader model.".as_ptr(),
                            ::core::ptr::null(),
                        );
                    }
                    exp2f(exponent * log)
                };
            }
            success = true;
        }
        hlsl_ir_expr_op::HLSL_OP2_RSHIFT => {
            success = fold_rshift(ctx, &raw mut res, (*instr).data_type, arg1, arg2);
        }
        hlsl_ir_expr_op::HLSL_OP3_DP2ADD => {
            success = fold_dp2add(
                ctx,
                &raw mut res,
                (*instr).data_type,
                arg1,
                arg2,
                arg3,
            );
        }
        hlsl_ir_expr_op::HLSL_OP3_MAD => {
            success = fold_mad(ctx, &raw mut res, (*instr).data_type, arg1, arg2, arg3);
        }
        hlsl_ir_expr_op::HLSL_OP3_TERNARY => {
            success = fold_ternary(
                ctx,
                &raw mut res,
                (*instr).data_type,
                arg1,
                arg2,
                arg3,
            );
        }
        _ => {
            let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
            let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
            vkd3d_debug_channel_printf(
                vkd3d_dbg_channel_0,
                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                vkd3d_dbg_class_0,
                b"hlsl_fold_constant_exprs\0".as_ptr() as *const ::core::ffi::c_char,
                b"Fold \"%s\" expression.\n\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        pointer: (debug_hlsl_expr_op((*expr).op))
                            as *const ::core::ffi::c_void,
                    },
                ]
                    .as_ptr(),
            );
            success = r#false != 0;
        }
    }
    if success {
        return hlsl_block_add_constant(
            ctx,
            block,
            (*instr).data_type,
            &raw mut res,
            &raw mut (*instr).loc,
        );
    }
    return ::core::ptr::null_mut::<hlsl_ir_node>();
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_fold_constant_identities(
    mut ctx: *mut hlsl_ctx,
    mut instr: *mut hlsl_ir_node,
    mut block: *mut hlsl_block,
) -> *mut hlsl_ir_node {
    static mut zero: hlsl_constant_value = hlsl_constant_value {
        u: [hlsl_constant_value_component {
            u: 0,
        }; 4],
    };
    let mut const_arg: *mut hlsl_ir_constant = ::core::ptr::null_mut::<
        hlsl_ir_constant,
    >();
    let mut mut_arg: *mut hlsl_ir_node = ::core::ptr::null_mut::<hlsl_ir_node>();
    let mut expr: *mut hlsl_ir_expr = ::core::ptr::null_mut::<hlsl_ir_expr>();
    let mut i: ::core::ffi::c_uint = 0;
    if (*instr).r#type.0 != hlsl_ir_node_type::HLSL_IR_EXPR.0 {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    expr = hlsl_ir_expr(instr);
    if (*(*instr).data_type).class.0 > hlsl_type_class::HLSL_CLASS_VECTOR.0 {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    i = 0 as ::core::ffi::c_uint;
    while (i as usize)
        < ::core::mem::size_of::<[hlsl_src; 3]>()
            .wrapping_div(::core::mem::size_of::<hlsl_src>())
    {
        if !(*expr).operands[i as usize].node.is_null() as ::core::ffi::c_int
            != (i < 2 as ::core::ffi::c_uint) as ::core::ffi::c_int
        {
            return ::core::ptr::null_mut::<hlsl_ir_node>();
        }
        i = i.wrapping_add(1);
    }
    if (*(*expr).operands[0usize].node).r#type.0 == hlsl_ir_node_type::HLSL_IR_CONSTANT.0
    {
        const_arg = hlsl_ir_constant((*expr).operands[0usize].node);
        mut_arg = (*expr).operands[1usize].node;
    } else if (*(*expr).operands[1usize].node).r#type.0
        == hlsl_ir_node_type::HLSL_IR_CONSTANT.0
    {
        mut_arg = (*expr).operands[0usize].node;
        const_arg = hlsl_ir_constant((*expr).operands[1usize].node);
    } else {
        return ::core::ptr::null_mut::<hlsl_ir_node>()
    }
    match (*expr).op {
        hlsl_ir_expr_op::HLSL_OP2_ADD => {
            if hlsl_constant_is_zero(const_arg) {
                return mut_arg;
            }
        }
        hlsl_ir_expr_op::HLSL_OP2_MUL => {
            if hlsl_constant_is_one(const_arg) {
                return mut_arg;
            }
        }
        hlsl_ir_expr_op::HLSL_OP2_LOGIC_AND => {
            if hlsl_constant_is_zero(const_arg) {
                return &raw mut (*const_arg).node
            } else if hlsl_constant_is_one(const_arg) {
                return mut_arg
            }
        }
        hlsl_ir_expr_op::HLSL_OP2_LOGIC_OR => {
            if hlsl_constant_is_zero(const_arg) {
                return mut_arg
            } else if hlsl_constant_is_one(const_arg) {
                return &raw mut (*const_arg).node
            }
        }
        hlsl_ir_expr_op::HLSL_OP2_LESS => {
            if !(!hlsl_type_is_unsigned_integer(
                (*(*expr).operands[0usize].node).data_type,
            )
                || (*(*expr).operands[1usize].node).r#type.0
                    != hlsl_ir_node_type::HLSL_IR_CONSTANT.0
                || !hlsl_constant_is_zero(
                    hlsl_ir_constant((*expr).operands[1usize].node),
                ))
            {
                return hlsl_block_add_constant(
                    ctx,
                    block,
                    (*instr).data_type,
                    &raw const zero,
                    &raw mut (*instr).loc,
                );
            }
        }
        _ => {}
    }
    return ::core::ptr::null_mut::<hlsl_ir_node>();
}
unsafe extern "C" fn is_op_associative(
    mut op: hlsl_ir_expr_op,
    mut r#type: hlsl_base_type,
) -> bool {
    match op {
        hlsl_ir_expr_op::HLSL_OP2_ADD | hlsl_ir_expr_op::HLSL_OP2_MUL => {
            return hlsl_base_type_is_integer(r#type);
        }
        hlsl_ir_expr_op::HLSL_OP2_BIT_AND
        | hlsl_ir_expr_op::HLSL_OP2_BIT_OR
        | hlsl_ir_expr_op::HLSL_OP2_BIT_XOR
        | hlsl_ir_expr_op::HLSL_OP2_LOGIC_AND
        | hlsl_ir_expr_op::HLSL_OP2_LOGIC_OR
        | hlsl_ir_expr_op::HLSL_OP2_MAX
        | hlsl_ir_expr_op::HLSL_OP2_MIN => return r#true != 0,
        _ => return r#false != 0,
    };
}
unsafe extern "C" fn is_op_commutative(mut op: hlsl_ir_expr_op) -> bool {
    match op {
        hlsl_ir_expr_op::HLSL_OP2_ADD
        | hlsl_ir_expr_op::HLSL_OP2_BIT_AND
        | hlsl_ir_expr_op::HLSL_OP2_BIT_OR
        | hlsl_ir_expr_op::HLSL_OP2_BIT_XOR
        | hlsl_ir_expr_op::HLSL_OP2_DOT
        | hlsl_ir_expr_op::HLSL_OP2_LOGIC_AND
        | hlsl_ir_expr_op::HLSL_OP2_LOGIC_OR
        | hlsl_ir_expr_op::HLSL_OP2_MAX
        | hlsl_ir_expr_op::HLSL_OP2_MIN
        | hlsl_ir_expr_op::HLSL_OP2_MUL => return r#true != 0,
        _ => return r#false != 0,
    };
}
unsafe extern "C" fn is_op_left_distributive(
    mut opl: hlsl_ir_expr_op,
    mut opr: hlsl_ir_expr_op,
    mut r#type: hlsl_base_type,
) -> bool {
    match opl {
        hlsl_ir_expr_op::HLSL_OP2_BIT_AND => {
            return opr.0 == hlsl_ir_expr_op::HLSL_OP2_BIT_OR.0
                || opr.0 == hlsl_ir_expr_op::HLSL_OP2_BIT_XOR.0;
        }
        hlsl_ir_expr_op::HLSL_OP2_BIT_OR => {
            return opr.0 == hlsl_ir_expr_op::HLSL_OP2_BIT_AND.0;
        }
        hlsl_ir_expr_op::HLSL_OP2_DOT | hlsl_ir_expr_op::HLSL_OP2_MUL => {
            return opr.0 == hlsl_ir_expr_op::HLSL_OP2_ADD.0
                && hlsl_base_type_is_integer(r#type) as ::core::ffi::c_int != 0;
        }
        hlsl_ir_expr_op::HLSL_OP2_MAX => return opr.0 == hlsl_ir_expr_op::HLSL_OP2_MIN.0,
        hlsl_ir_expr_op::HLSL_OP2_MIN => return opr.0 == hlsl_ir_expr_op::HLSL_OP2_MAX.0,
        _ => return r#false != 0,
    };
}
unsafe extern "C" fn collect_exprs(
    mut ctx: *mut hlsl_ctx,
    mut block: *mut hlsl_block,
    mut instr: *mut hlsl_ir_node,
    mut opr: hlsl_ir_expr_op,
    mut node1: *mut hlsl_ir_node,
    mut node2: *mut hlsl_ir_node,
) -> *mut hlsl_ir_node {
    let mut r#type: hlsl_base_type = (*(*instr).data_type).e.numeric.r#type;
    let mut operands: [*mut hlsl_ir_node; 3] = [
        ::core::ptr::null_mut::<hlsl_ir_node>(),
        ::core::ptr::null_mut::<hlsl_ir_node>(),
        ::core::ptr::null_mut::<hlsl_ir_node>(),
    ];
    let mut e1: *mut hlsl_ir_expr = ::core::ptr::null_mut::<hlsl_ir_expr>();
    let mut e2: *mut hlsl_ir_expr = ::core::ptr::null_mut::<hlsl_ir_expr>();
    let mut opl: hlsl_ir_expr_op = hlsl_ir_expr_op::HLSL_OP0_ERROR;
    if node1.is_null() || node2.is_null()
        || (*crate::required(node1)).r#type.0 != hlsl_ir_node_type::HLSL_IR_EXPR.0
        || (*crate::required(node2)).r#type.0 != hlsl_ir_node_type::HLSL_IR_EXPR.0
    {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    e1 = hlsl_ir_expr(node1);
    e2 = hlsl_ir_expr(node2);
    opl = (*e1).op;
    if (*e2).op.0 != opl.0 || !is_op_left_distributive(opl, opr, r#type) {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    if (*e1).operands[0usize].node != (*e2).operands[0usize].node {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    if (*(*e1).operands[1usize].node).r#type.0 != hlsl_ir_node_type::HLSL_IR_CONSTANT.0
        || (*(*e2).operands[1usize].node).r#type.0
            != hlsl_ir_node_type::HLSL_IR_CONSTANT.0
    {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    operands[0usize] = (*e1).operands[0usize].node;
    operands[1usize] = hlsl_block_add_binary_expr(
        ctx,
        block,
        opr,
        (*e1).operands[1usize].node,
        (*e2).operands[1usize].node,
    );
    return hlsl_block_add_expr(
        ctx,
        block,
        opl,
        &raw mut operands as *mut *mut hlsl_ir_node,
        (*instr).data_type,
        &raw mut (*instr).loc,
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_fold_binary_exprs(
    mut ctx: *mut hlsl_ctx,
    mut instr: *mut hlsl_ir_node,
    mut block: *mut hlsl_block,
) -> *mut hlsl_ir_node {
    let mut arg1: *mut hlsl_ir_node = ::core::ptr::null_mut::<hlsl_ir_node>();
    let mut arg2: *mut hlsl_ir_node = ::core::ptr::null_mut::<hlsl_ir_node>();
    let mut tmp: *mut hlsl_ir_node = ::core::ptr::null_mut::<hlsl_ir_node>();
    let mut expr: *mut hlsl_ir_expr = ::core::ptr::null_mut::<hlsl_ir_expr>();
    let mut r#type: hlsl_base_type = hlsl_base_type::HLSL_TYPE_FLOAT;
    let mut op: hlsl_ir_expr_op = hlsl_ir_expr_op::HLSL_OP0_ERROR;
    let mut progress: bool = r#false != 0;
    if (*instr).r#type.0 != hlsl_ir_node_type::HLSL_IR_EXPR.0 {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    expr = hlsl_ir_expr(instr);
    if (*(*instr).data_type).class.0 > hlsl_type_class::HLSL_CLASS_VECTOR.0 {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    if !(*expr).operands[2usize].node.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    arg1 = (*expr).operands[0usize].node;
    arg2 = (*expr).operands[1usize].node;
    r#type = (*(*instr).data_type).e.numeric.r#type;
    op = (*expr).op;
    if arg1.is_null() || arg2.is_null() {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    tmp = collect_exprs(ctx, block, instr, op, arg1, arg2);
    if !tmp.is_null() {
        return tmp;
    }
    if is_op_commutative(op) as ::core::ffi::c_int != 0
        && (*arg1).r#type.0 == hlsl_ir_node_type::HLSL_IR_CONSTANT.0
        && (*arg2).r#type.0 != hlsl_ir_node_type::HLSL_IR_CONSTANT.0
    {
        tmp = arg1;
        arg1 = arg2;
        arg2 = tmp;
        progress = r#true != 0;
    }
    if is_op_associative(op, r#type) {
        let mut e1: *mut hlsl_ir_expr = if (*arg1).r#type.0
            == hlsl_ir_node_type::HLSL_IR_EXPR.0
        {
            hlsl_ir_expr(arg1)
        } else {
            ::core::ptr::null_mut::<hlsl_ir_expr>()
        };
        let mut e2: *mut hlsl_ir_expr = if (*arg2).r#type.0
            == hlsl_ir_node_type::HLSL_IR_EXPR.0
        {
            hlsl_ir_expr(arg2)
        } else {
            ::core::ptr::null_mut::<hlsl_ir_expr>()
        };
        if !e1.is_null() && (*crate::required(e1)).op.0 == op.0
            && (*(*crate::required(e1)).operands[0usize].node).r#type.0
                != hlsl_ir_node_type::HLSL_IR_CONSTANT.0
            && (*(*crate::required(e1)).operands[1usize].node).r#type.0
                == hlsl_ir_node_type::HLSL_IR_CONSTANT.0
        {
            if (*arg2).r#type.0 == hlsl_ir_node_type::HLSL_IR_CONSTANT.0 {
                arg1 = (*crate::required(e1)).operands[0usize].node;
                arg2 = hlsl_block_add_binary_expr(
                    ctx,
                    block,
                    op,
                    (*crate::required(e1)).operands[1usize].node,
                    arg2,
                );
                progress = r#true != 0;
            } else if is_op_commutative(op) {
                arg1 = hlsl_block_add_binary_expr(
                    ctx,
                    block,
                    op,
                    (*crate::required(e1)).operands[0usize].node,
                    arg2,
                );
                arg2 = (*crate::required(e1)).operands[1usize].node;
                progress = r#true != 0;
            }
        }
        if !progress && (*arg1).r#type.0 != hlsl_ir_node_type::HLSL_IR_CONSTANT.0
            && !e2.is_null() && (*crate::required(e2)).op.0 == op.0
            && (*(*crate::required(e2)).operands[0usize].node).r#type.0
                != hlsl_ir_node_type::HLSL_IR_CONSTANT.0
            && (*(*crate::required(e2)).operands[1usize].node).r#type.0
                == hlsl_ir_node_type::HLSL_IR_CONSTANT.0
        {
            arg1 = hlsl_block_add_binary_expr(
                ctx,
                block,
                op,
                arg1,
                (*crate::required(e2)).operands[0usize].node,
            );
            arg2 = (*crate::required(e2)).operands[1usize].node;
            progress = r#true != 0;
        }
        if !progress && !e1.is_null() && (*crate::required(e1)).op.0 == op.0
            && {
                tmp = collect_exprs(
                    ctx,
                    block,
                    instr,
                    op,
                    (*crate::required(e1)).operands[1usize].node,
                    arg2,
                );
                !tmp.is_null()
            }
        {
            arg1 = (*crate::required(e1)).operands[0usize].node;
            arg2 = tmp;
            progress = r#true != 0;
        }
        if !progress && is_op_commutative(op) as ::core::ffi::c_int != 0 && !e1.is_null()
            && (*crate::required(e1)).op.0 == op.0
            && {
                tmp = collect_exprs(
                    ctx,
                    block,
                    instr,
                    op,
                    (*crate::required(e1)).operands[0usize].node,
                    arg2,
                );
                !tmp.is_null()
            }
        {
            arg1 = tmp;
            arg2 = (*crate::required(e1)).operands[1usize].node;
            progress = r#true != 0;
        }
        if !progress && !e2.is_null() && (*crate::required(e2)).op.0 == op.0
            && {
                tmp = collect_exprs(
                    ctx,
                    block,
                    instr,
                    op,
                    arg1,
                    (*crate::required(e2)).operands[0usize].node,
                );
                !tmp.is_null()
            }
        {
            arg1 = tmp;
            arg2 = (*crate::required(e2)).operands[1usize].node;
            progress = r#true != 0;
        }
        if !progress && is_op_commutative(op) as ::core::ffi::c_int != 0 && !e2.is_null()
            && (*crate::required(e2)).op.0 == op.0
            && {
                tmp = collect_exprs(
                    ctx,
                    block,
                    instr,
                    op,
                    arg1,
                    (*crate::required(e2)).operands[1usize].node,
                );
                !tmp.is_null()
            }
        {
            arg1 = tmp;
            arg2 = (*crate::required(e2)).operands[0usize].node;
            progress = r#true != 0;
        }
    }
    if progress {
        let mut operands: [*mut hlsl_ir_node; 3] = [
            arg1,
            arg2,
            ::core::ptr::null_mut::<hlsl_ir_node>(),
        ];
        return hlsl_block_add_expr(
            ctx,
            block,
            op,
            &raw mut operands as *mut *mut hlsl_ir_node,
            (*instr).data_type,
            &raw mut (*instr).loc,
        );
    }
    return ::core::ptr::null_mut::<hlsl_ir_node>();
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_fold_constant_swizzles(
    mut ctx: *mut hlsl_ctx,
    mut instr: *mut hlsl_ir_node,
    mut block: *mut hlsl_block,
) -> *mut hlsl_ir_node {
    let mut value: hlsl_constant_value = hlsl_constant_value {
        u: [hlsl_constant_value_component {
            u: 0,
        }; 4],
    };
    let mut swizzle: *mut hlsl_ir_swizzle = ::core::ptr::null_mut::<hlsl_ir_swizzle>();
    let mut src: *mut hlsl_ir_constant = ::core::ptr::null_mut::<hlsl_ir_constant>();
    let mut i: ::core::ffi::c_uint = 0;
    if (*instr).r#type.0 != hlsl_ir_node_type::HLSL_IR_SWIZZLE.0 {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    swizzle = hlsl_ir_swizzle(instr);
    if (*(*swizzle).val.node).r#type.0 != hlsl_ir_node_type::HLSL_IR_CONSTANT.0 {
        return ::core::ptr::null_mut::<hlsl_ir_node>();
    }
    src = hlsl_ir_constant((*swizzle).val.node);
    i = 0 as ::core::ffi::c_uint;
    while i < (*(*swizzle).node.data_type).e.numeric.dimx {
        value.u[i as usize] = (*src)
            .value
            .u[hlsl_swizzle_get_component((*swizzle).u.vector, i) as usize];
        i = i.wrapping_add(1);
    }
    return hlsl_block_add_constant(
        ctx,
        block,
        (*instr).data_type,
        &raw mut value,
        &raw mut (*instr).loc,
    );
}
pub const __INT_MAX__: ::core::ffi::c_int = 2147483647 as ::core::ffi::c_int;
