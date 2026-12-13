use ::c2rust_bitfields;
unsafe extern "C" {
    #[link_name = "c2rust_internal_varargs_vkd3d_debug_channel_printf"]
    unsafe fn vkd3d_debug_channel_printf(
        channel: *mut vkd3d_debug_channel,
        vkd3d_dbg_env_name: *const ::core::ffi::c_char,
        cls: vkd3d_debug_class,
        function: *const ::core::ffi::c_char,
        fmt: *const ::core::ffi::c_char,
        _: *const crate::c2rust_stable_varargs::Slot,
    );
    unsafe fn vkd3d_parse_float(
        s: *const ::core::ffi::c_char,
        l: locale_t,
    ) -> ::core::ffi::c_float;
    unsafe fn vkd3d_parse_integer(s: *const ::core::ffi::c_char) -> uint32_t;
    unsafe fn hlsl_get_function(
        ctx: *mut hlsl_ctx,
        name: *const ::core::ffi::c_char,
    ) -> *mut hlsl_ir_function;
    unsafe fn hlsl_get_type(
        scope: *mut hlsl_scope,
        name: *const ::core::ffi::c_char,
        recursive: bool,
        case_insensitive: bool,
    ) -> *mut hlsl_type;
    unsafe fn hlsl_get_var(
        scope: *mut hlsl_scope,
        name: *const ::core::ffi::c_char,
    ) -> *mut hlsl_ir_var;
    #[link_name = "c2rust_internal_varargs_hlsl_error_"]
    unsafe fn hlsl_error_(
        ctx: *mut hlsl_ctx,
        loc: *const vkd3d_shader_location,
        error: vkd3d_shader_error,
        function: *const ::core::ffi::c_char,
        fmt: *const ::core::ffi::c_char,
        _: *const crate::c2rust_stable_varargs::Slot,
    );
    unsafe fn hlsl_yyparse(
        scanner: *mut ::core::ffi::c_void,
        ctx: *mut hlsl_ctx,
    ) -> ::core::ffi::c_int;
    static mut stdin: *mut FILE;
    static mut stdout: *mut FILE;
    static mut stderr: *mut FILE;
    unsafe fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    unsafe fn getc(__stream: *mut FILE) -> ::core::ffi::c_int;
    unsafe fn fread(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __stream: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    unsafe fn clearerr(__stream: *mut FILE);
    unsafe fn ferror(__stream: *mut FILE) -> ::core::ffi::c_int;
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
    unsafe fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    unsafe fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    unsafe fn __errno_location() -> *mut ::core::ffi::c_int;
    unsafe fn atoi(__nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    unsafe fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    unsafe fn realloc(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
    ) -> *mut ::core::ffi::c_void;
    unsafe fn free(__ptr: *mut ::core::ffi::c_void);
    unsafe fn exit(__status: ::core::ffi::c_int) -> !;
}
pub type size_t = usize;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _IO_FILE {
    pub _flags: ::core::ffi::c_int,
    pub _IO_read_ptr: *mut ::core::ffi::c_char,
    pub _IO_read_end: *mut ::core::ffi::c_char,
    pub _IO_read_base: *mut ::core::ffi::c_char,
    pub _IO_write_base: *mut ::core::ffi::c_char,
    pub _IO_write_ptr: *mut ::core::ffi::c_char,
    pub _IO_write_end: *mut ::core::ffi::c_char,
    pub _IO_buf_base: *mut ::core::ffi::c_char,
    pub _IO_buf_end: *mut ::core::ffi::c_char,
    pub _IO_save_base: *mut ::core::ffi::c_char,
    pub _IO_backup_base: *mut ::core::ffi::c_char,
    pub _IO_save_end: *mut ::core::ffi::c_char,
    pub _markers: *mut _IO_marker,
    pub _chain: *mut _IO_FILE,
    pub _fileno: ::core::ffi::c_int,
    pub _flags2: ::core::ffi::c_int,
    pub _old_offset: __off_t,
    pub _cur_column: ::core::ffi::c_ushort,
    pub _vtable_offset: ::core::ffi::c_schar,
    pub _shortbuf: [::core::ffi::c_char; 1],
    pub _lock: *mut ::core::ffi::c_void,
    pub _offset: __off64_t,
    pub _codecvt: *mut _IO_codecvt,
    pub _wide_data: *mut _IO_wide_data,
    pub _freeres_list: *mut _IO_FILE,
    pub _freeres_buf: *mut ::core::ffi::c_void,
    pub __pad5: size_t,
    pub _mode: ::core::ffi::c_int,
    pub _unused2: [::core::ffi::c_char; 20],
}
#[repr(C)]
pub struct _IO_wide_data {
    _private: ::core::convert::Infallible,
    _marker: ::core::marker::PhantomData<(*mut u8, ::core::marker::PhantomPinned)>,
}
#[repr(C)]
pub struct _IO_codecvt {
    _private: ::core::convert::Infallible,
    _marker: ::core::marker::PhantomData<(*mut u8, ::core::marker::PhantomPinned)>,
}
pub type _IO_lock_t = ();
#[repr(C)]
pub struct _IO_marker {
    _private: ::core::convert::Infallible,
    _marker: ::core::marker::PhantomData<(*mut u8, ::core::marker::PhantomPinned)>,
}
pub type FILE = _IO_FILE;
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
pub type int16_t = i16;
pub type int32_t = i32;
pub type uint8_t = u8;
pub type uint32_t = u32;
pub type flex_uint8_t = uint8_t;
pub type flex_int16_t = int16_t;
pub type yyscan_t = *mut ::core::ffi::c_void;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct yy_buffer_state {
    pub yy_input_file: *mut FILE,
    pub yy_ch_buf: *mut ::core::ffi::c_char,
    pub yy_buf_pos: *mut ::core::ffi::c_char,
    pub yy_buf_size: ::core::ffi::c_int,
    pub yy_n_chars: ::core::ffi::c_int,
    pub yy_is_our_buffer: ::core::ffi::c_int,
    pub yy_is_interactive: ::core::ffi::c_int,
    pub yy_at_bol: ::core::ffi::c_int,
    pub yy_bs_lineno: ::core::ffi::c_int,
    pub yy_bs_column: ::core::ffi::c_int,
    pub yy_fill_buffer: ::core::ffi::c_int,
    pub yy_buffer_status: ::core::ffi::c_int,
}
pub type YY_BUFFER_STATE = *mut yy_buffer_state;
pub type yy_size_t = size_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct yyguts_t {
    pub yyextra_r: *mut hlsl_ctx,
    pub yyin_r: *mut FILE,
    pub yyout_r: *mut FILE,
    pub yy_buffer_stack_top: size_t,
    pub yy_buffer_stack_max: size_t,
    pub yy_buffer_stack: *mut YY_BUFFER_STATE,
    pub yy_hold_char: ::core::ffi::c_char,
    pub yy_n_chars: ::core::ffi::c_int,
    pub yyleng_r: ::core::ffi::c_int,
    pub yy_c_buf_p: *mut ::core::ffi::c_char,
    pub yy_init: ::core::ffi::c_int,
    pub yy_start: ::core::ffi::c_int,
    pub yy_did_buffer_switch_on_eof: ::core::ffi::c_int,
    pub yy_start_stack_ptr: ::core::ffi::c_int,
    pub yy_start_stack_depth: ::core::ffi::c_int,
    pub yy_start_stack: *mut ::core::ffi::c_int,
    pub yy_last_accepting_state: yy_state_type,
    pub yy_last_accepting_cpos: *mut ::core::ffi::c_char,
    pub yylineno_r: ::core::ffi::c_int,
    pub yy_flex_debug_r: ::core::ffi::c_int,
    pub yytext_r: *mut ::core::ffi::c_char,
    pub yy_more_flag: ::core::ffi::c_int,
    pub yy_more_len: ::core::ffi::c_int,
    pub yylval_r: *mut HLSL_YYSTYPE,
    pub yylloc_r: *mut vkd3d_shader_location,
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
pub union HLSL_YYSTYPE {
    pub r#type: *mut hlsl_type,
    pub intval: INT,
    pub floatval: FLOAT,
    pub boolval: bool,
    pub name: *mut ::core::ffi::c_char,
    pub modifiers: uint32_t,
    pub block: *mut hlsl_block,
    pub list: *mut list,
    pub fields: parse_fields,
    pub function: parse_function,
    pub parameter: parse_parameter,
    pub parameters: hlsl_func_parameters,
    pub initializer: parse_initializer,
    pub arrays: parse_array_sizes,
    pub variable_def: *mut parse_variable_def,
    pub if_body: parse_if_body,
    pub assign_op: parse_assign_op,
    pub reg_reservation: hlsl_reg_reservation,
    pub colon_attributes: parse_colon_attributes,
    pub semantic: hlsl_semantic,
    pub buffer_type: hlsl_buffer_type,
    pub sampler_dim: hlsl_sampler_dim,
    pub so_type: hlsl_so_object_type,
    pub patch_type: hlsl_array_type,
    pub attr: *mut hlsl_attribute,
    pub attr_list: parse_attribute_list,
    pub switch_case: *mut hlsl_ir_switch_case,
    pub scope: *mut hlsl_scope,
    pub state_block: *mut hlsl_state_block,
    pub state_block_index: state_block_index,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct state_block_index {
    pub has_index: bool,
    pub index: ::core::ffi::c_uint,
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
pub struct list {
    pub next: *mut list,
    pub prev: *mut list,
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
pub struct hlsl_ir_switch_case {
    pub value: ::core::ffi::c_uint,
    pub is_default: bool,
    pub body: hlsl_block,
    pub entry: list,
    pub loc: vkd3d_shader_location,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct parse_attribute_list {
    pub count: ::core::ffi::c_uint,
    pub attrs: *mut *const hlsl_attribute,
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
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct hlsl_buffer_type(pub ::core::ffi::c_uint);
impl hlsl_buffer_type {
    pub const HLSL_BUFFER_CONSTANT: Self = Self(0);
    pub const HLSL_BUFFER_TEXTURE: Self = Self(1);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct parse_colon_attributes {
    pub semantic: hlsl_semantic,
    pub reg_reservation: hlsl_reg_reservation,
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
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct parse_assign_op(pub ::core::ffi::c_uint);
impl parse_assign_op {
    pub const ASSIGN_OP_ASSIGN: Self = Self(0);
    pub const ASSIGN_OP_ADD: Self = Self(1);
    pub const ASSIGN_OP_SUB: Self = Self(2);
    pub const ASSIGN_OP_MUL: Self = Self(3);
    pub const ASSIGN_OP_DIV: Self = Self(4);
    pub const ASSIGN_OP_MOD: Self = Self(5);
    pub const ASSIGN_OP_LSHIFT: Self = Self(6);
    pub const ASSIGN_OP_RSHIFT: Self = Self(7);
    pub const ASSIGN_OP_AND: Self = Self(8);
    pub const ASSIGN_OP_OR: Self = Self(9);
    pub const ASSIGN_OP_XOR: Self = Self(10);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct parse_if_body {
    pub then_block: *mut hlsl_block,
    pub else_block: *mut hlsl_block,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct parse_variable_def {
    pub entry: list,
    pub loc: vkd3d_shader_location,
    pub name: *mut ::core::ffi::c_char,
    pub arrays: parse_array_sizes,
    pub semantic: hlsl_semantic,
    pub reg_reservation: hlsl_reg_reservation,
    pub initializer: parse_initializer,
    pub annotations: *mut hlsl_scope,
    pub basic_type: *mut hlsl_type,
    pub modifiers: uint32_t,
    pub modifiers_loc: vkd3d_shader_location,
    pub state_blocks: *mut *mut hlsl_state_block,
    pub state_block_count: ::core::ffi::c_uint,
    pub state_block_capacity: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct parse_initializer {
    pub args: *mut *mut hlsl_ir_node,
    pub args_count: ::core::ffi::c_uint,
    pub instrs: *mut hlsl_block,
    pub braces: bool,
    pub loc: vkd3d_shader_location,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct parse_array_sizes {
    pub sizes: *mut uint32_t,
    pub count: ::core::ffi::c_uint,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct hlsl_func_parameters {
    pub vars: *mut *mut hlsl_ir_var,
    pub count: size_t,
    pub capacity: size_t,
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
pub union hlsl_constant_value_component {
    pub u: uint32_t,
    pub i: int32_t,
    pub f: ::core::ffi::c_float,
    pub d: ::core::ffi::c_double,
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct parse_parameter {
    pub r#type: *mut hlsl_type,
    pub name: *const ::core::ffi::c_char,
    pub semantic: hlsl_semantic,
    pub reg_reservation: hlsl_reg_reservation,
    pub modifiers: uint32_t,
    pub initializer: parse_initializer,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct parse_function {
    pub decl: *mut hlsl_ir_function_decl,
    pub parameters: hlsl_func_parameters,
    pub return_semantic: hlsl_semantic,
    pub first: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct parse_fields {
    pub fields: *mut hlsl_struct_field,
    pub count: size_t,
    pub capacity: size_t,
}
pub type FLOAT = ::core::ffi::c_float;
pub type INT = ::core::ffi::c_int;
pub type yy_state_type = ::core::ffi::c_int;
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
    pub builtin_types: C2Rust_Unnamed_7,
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
pub struct vkd3d_tessellator_domain(pub ::core::ffi::c_uint);
impl vkd3d_tessellator_domain {
    pub const VKD3D_TESSELLATOR_DOMAIN_INVALID: Self = Self(0);
    pub const VKD3D_TESSELLATOR_DOMAIN_LINE: Self = Self(1);
    pub const VKD3D_TESSELLATOR_DOMAIN_TRIANGLE: Self = Self(2);
    pub const VKD3D_TESSELLATOR_DOMAIN_QUAD: Self = Self(3);
    pub const VKD3D_TESSELLATOR_DOMAIN_COUNT: Self = Self(4);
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
pub struct C2Rust_Unnamed_7 {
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
pub struct vkd3d_string_buffer_cache {
    pub buffers: *mut *mut vkd3d_string_buffer,
    pub count: size_t,
    pub max_count: size_t,
    pub capacity: size_t,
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
pub struct vkd3d_shader_message_context {
    pub log_level: vkd3d_shader_log_level,
    pub messages: vkd3d_string_buffer,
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
pub struct vkd3d_shader_source_list {
    pub sources: *mut *const ::core::ffi::c_char,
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
pub type YY_CHAR = flex_uint8_t;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_code {
    pub code: *const ::core::ffi::c_void,
    pub size: size_t,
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
pub struct hlsl_yytokentype(pub ::core::ffi::c_int);
impl hlsl_yytokentype {
    pub const HLSL_YYEMPTY: Self = Self(-2);
    pub const HLSL_YYEOF: Self = Self(0);
    pub const HLSL_YYerror: Self = Self(256);
    pub const HLSL_YYUNDEF: Self = Self(257);
    pub const KW_BLENDSTATE: Self = Self(258);
    pub const KW_BREAK: Self = Self(259);
    pub const KW_BUFFER: Self = Self(260);
    pub const KW_BYTEADDRESSBUFFER: Self = Self(261);
    pub const KW_CASE: Self = Self(262);
    pub const KW_CONSTANTBUFFER: Self = Self(263);
    pub const KW_CBUFFER: Self = Self(264);
    pub const KW_CENTROID: Self = Self(265);
    pub const KW_COLUMN_MAJOR: Self = Self(266);
    pub const KW_COMPILE: Self = Self(267);
    pub const KW_COMPILESHADER: Self = Self(268);
    pub const KW_COMPUTESHADER: Self = Self(269);
    pub const KW_CONST: Self = Self(270);
    pub const KW_CONTINUE: Self = Self(271);
    pub const KW_DEFAULT: Self = Self(272);
    pub const KW_DEPTHSTENCILSTATE: Self = Self(273);
    pub const KW_DEPTHSTENCILVIEW: Self = Self(274);
    pub const KW_DISCARD: Self = Self(275);
    pub const KW_DO: Self = Self(276);
    pub const KW_DOMAINSHADER: Self = Self(277);
    pub const KW_ELSE: Self = Self(278);
    pub const KW_EXPORT: Self = Self(279);
    pub const KW_EXTERN: Self = Self(280);
    pub const KW_FALSE: Self = Self(281);
    pub const KW_FOR: Self = Self(282);
    pub const KW_FXGROUP: Self = Self(283);
    pub const KW_GEOMETRYSHADER: Self = Self(284);
    pub const KW_GROUPSHARED: Self = Self(285);
    pub const KW_HULLSHADER: Self = Self(286);
    pub const KW_IF: Self = Self(287);
    pub const KW_IN: Self = Self(288);
    pub const KW_INLINE: Self = Self(289);
    pub const KW_INOUT: Self = Self(290);
    pub const KW_INPUTPATCH: Self = Self(291);
    pub const KW_LINE: Self = Self(292);
    pub const KW_LINEADJ: Self = Self(293);
    pub const KW_LINEAR: Self = Self(294);
    pub const KW_LINESTREAM: Self = Self(295);
    pub const KW_MATRIX: Self = Self(296);
    pub const KW_NAMESPACE: Self = Self(297);
    pub const KW_NOINTERPOLATION: Self = Self(298);
    pub const KW_NOPERSPECTIVE: Self = Self(299);
    pub const KW_NULL: Self = Self(300);
    pub const KW_OUT: Self = Self(301);
    pub const KW_OUTPUTPATCH: Self = Self(302);
    pub const KW_PACKOFFSET: Self = Self(303);
    pub const KW_PASS: Self = Self(304);
    pub const KW_PIXELSHADER: Self = Self(305);
    pub const KW_POINT: Self = Self(306);
    pub const KW_POINTSTREAM: Self = Self(307);
    pub const KW_RASTERIZERORDEREDBUFFER: Self = Self(308);
    pub const KW_RASTERIZERORDEREDSTRUCTUREDBUFFER: Self = Self(309);
    pub const KW_RASTERIZERORDEREDTEXTURE1D: Self = Self(310);
    pub const KW_RASTERIZERORDEREDTEXTURE1DARRAY: Self = Self(311);
    pub const KW_RASTERIZERORDEREDTEXTURE2D: Self = Self(312);
    pub const KW_RASTERIZERORDEREDTEXTURE2DARRAY: Self = Self(313);
    pub const KW_RASTERIZERORDEREDTEXTURE3D: Self = Self(314);
    pub const KW_RASTERIZERSTATE: Self = Self(315);
    pub const KW_RENDERTARGETVIEW: Self = Self(316);
    pub const KW_RETURN: Self = Self(317);
    pub const KW_REGISTER: Self = Self(318);
    pub const KW_ROW_MAJOR: Self = Self(319);
    pub const KW_RWBUFFER: Self = Self(320);
    pub const KW_RWBYTEADDRESSBUFFER: Self = Self(321);
    pub const KW_RWSTRUCTUREDBUFFER: Self = Self(322);
    pub const KW_RWTEXTURE1D: Self = Self(323);
    pub const KW_RWTEXTURE1DARRAY: Self = Self(324);
    pub const KW_RWTEXTURE2D: Self = Self(325);
    pub const KW_RWTEXTURE2DARRAY: Self = Self(326);
    pub const KW_RWTEXTURE3D: Self = Self(327);
    pub const KW_SAMPLER: Self = Self(328);
    pub const KW_SAMPLER1D: Self = Self(329);
    pub const KW_SAMPLER2D: Self = Self(330);
    pub const KW_SAMPLER3D: Self = Self(331);
    pub const KW_SAMPLERCUBE: Self = Self(332);
    pub const KW_SAMPLER_STATE: Self = Self(333);
    pub const KW_SAMPLERCOMPARISONSTATE: Self = Self(334);
    pub const KW_SHARED: Self = Self(335);
    pub const KW_SNORM: Self = Self(336);
    pub const KW_STATEBLOCK: Self = Self(337);
    pub const KW_STATEBLOCK_STATE: Self = Self(338);
    pub const KW_STATIC: Self = Self(339);
    pub const KW_STRING: Self = Self(340);
    pub const KW_STRUCT: Self = Self(341);
    pub const KW_STRUCTUREDBUFFER: Self = Self(342);
    pub const KW_SWITCH: Self = Self(343);
    pub const KW_TBUFFER: Self = Self(344);
    pub const KW_TECHNIQUE: Self = Self(345);
    pub const KW_TECHNIQUE10: Self = Self(346);
    pub const KW_TECHNIQUE11: Self = Self(347);
    pub const KW_TEXTURE: Self = Self(348);
    pub const KW_TEXTURE1D: Self = Self(349);
    pub const KW_TEXTURE1DARRAY: Self = Self(350);
    pub const KW_TEXTURE2D: Self = Self(351);
    pub const KW_TEXTURE2DARRAY: Self = Self(352);
    pub const KW_TEXTURE2DMS: Self = Self(353);
    pub const KW_TEXTURE2DMSARRAY: Self = Self(354);
    pub const KW_TEXTURE3D: Self = Self(355);
    pub const KW_TEXTURECUBE: Self = Self(356);
    pub const KW_TEXTURECUBEARRAY: Self = Self(357);
    pub const KW_TRIANGLE: Self = Self(358);
    pub const KW_TRIANGLEADJ: Self = Self(359);
    pub const KW_TRIANGLESTREAM: Self = Self(360);
    pub const KW_TRUE: Self = Self(361);
    pub const KW_TYPEDEF: Self = Self(362);
    pub const KW_UNSIGNED: Self = Self(363);
    pub const KW_UNIFORM: Self = Self(364);
    pub const KW_UNORM: Self = Self(365);
    pub const KW_VECTOR: Self = Self(366);
    pub const KW_VERTEXSHADER: Self = Self(367);
    pub const KW_VOID: Self = Self(368);
    pub const KW_VOLATILE: Self = Self(369);
    pub const KW_WHILE: Self = Self(370);
    pub const OP_INC: Self = Self(371);
    pub const OP_DEC: Self = Self(372);
    pub const OP_AND: Self = Self(373);
    pub const OP_OR: Self = Self(374);
    pub const OP_EQ: Self = Self(375);
    pub const OP_LEFTSHIFT: Self = Self(376);
    pub const OP_LEFTSHIFTASSIGN: Self = Self(377);
    pub const OP_RIGHTSHIFT: Self = Self(378);
    pub const OP_RIGHTSHIFTASSIGN: Self = Self(379);
    pub const OP_LE: Self = Self(380);
    pub const OP_GE: Self = Self(381);
    pub const OP_NE: Self = Self(382);
    pub const OP_ADDASSIGN: Self = Self(383);
    pub const OP_SUBASSIGN: Self = Self(384);
    pub const OP_MULASSIGN: Self = Self(385);
    pub const OP_DIVASSIGN: Self = Self(386);
    pub const OP_MODASSIGN: Self = Self(387);
    pub const OP_ANDASSIGN: Self = Self(388);
    pub const OP_ORASSIGN: Self = Self(389);
    pub const OP_XORASSIGN: Self = Self(390);
    pub const C_FLOAT: Self = Self(391);
    pub const C_INTEGER: Self = Self(392);
    pub const C_UNSIGNED: Self = Self(393);
    pub const PRE_LINE: Self = Self(394);
    pub const VAR_IDENTIFIER: Self = Self(395);
    pub const NEW_IDENTIFIER: Self = Self(396);
    pub const STRING: Self = Self(397);
    pub const TYPE_IDENTIFIER: Self = Self(398);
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
pub const HLSL_MODIFIER_ROW_MAJOR: ::core::ffi::c_int = 0x200 as ::core::ffi::c_int;
pub const HLSL_MODIFIER_COLUMN_MAJOR: ::core::ffi::c_int = 0x400 as ::core::ffi::c_int;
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
pub const yywrap: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const EINTR: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const ENOMEM: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const EINVAL: ::core::ffi::c_int = 22 as ::core::ffi::c_int;
pub const EOF: ::core::ffi::c_int = -1 as ::core::ffi::c_int;
pub const YY_NULL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
unsafe extern "C" fn update_location(
    mut ctx: *mut hlsl_ctx,
    mut lloc: *mut vkd3d_shader_location,
) {
    *lloc = (*ctx).location;
    (*ctx).location.column = (*ctx)
        .location
        .column
        .wrapping_add(hlsl_yyget_leng((*ctx).scanner) as ::core::ffi::c_uint);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_lexer_compile(
    mut ctx: *mut hlsl_ctx,
    mut hlsl: *const vkd3d_shader_code,
) -> ::core::ffi::c_int {
    let mut buffer: YY_BUFFER_STATE = ::core::ptr::null_mut::<yy_buffer_state>();
    let mut ret: ::core::ffi::c_int = 0;
    hlsl_yylex_init_extra(ctx, &raw mut (*ctx).scanner);
    buffer = hlsl_yy_scan_bytes(
        (*hlsl).code as *const ::core::ffi::c_char,
        (*hlsl).size as ::core::ffi::c_int,
        (*ctx).scanner,
    );
    hlsl_yy_switch_to_buffer(buffer, (*ctx).scanner);
    ret = hlsl_yyparse((*ctx).scanner, ctx);
    hlsl_yy_delete_buffer(buffer, (*ctx).scanner);
    hlsl_yylex_destroy((*ctx).scanner);
    return ret;
}
pub const YY_END_OF_BUFFER_CHAR: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
unsafe extern "C" fn apply_escape_sequences(mut str: *mut ::core::ffi::c_char) {
    let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut k: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
    let mut r: ::core::ffi::c_uint = 0;
    while *str.offset(i as isize) != 0 {
        let mut v: ::core::ffi::c_uchar = 0 as ::core::ffi::c_uchar;
        if *str.offset(i as isize) as ::core::ffi::c_int != '\\' as ::core::ffi::c_int {
            let c2rust_fresh3 = k;
            k = k.wrapping_add(1);
            *str.offset(c2rust_fresh3 as isize) = *str.offset(i as isize);
            i = i.wrapping_add(1);
        } else {
            i = i.wrapping_add(1);
            if *str.offset(i as isize) == 0 {
                let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
                let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class,
                    b"apply_escape_sequences\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (b"str[i]\0".as_ptr() as *const ::core::ffi::c_char)
                                as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
            }
            if '0' as ::core::ffi::c_int <= *str.offset(i as isize) as ::core::ffi::c_int
                && *str.offset(i as isize) as ::core::ffi::c_int
                    <= '7' as ::core::ffi::c_int
            {
                r = 0 as ::core::ffi::c_uint;
                while r < 3 as ::core::ffi::c_uint {
                    let mut c: ::core::ffi::c_char = *str.offset(i as isize);
                    if !('0' as ::core::ffi::c_int <= c as ::core::ffi::c_int
                        && c as ::core::ffi::c_int <= '7' as ::core::ffi::c_int)
                    {
                        break;
                    }
                    v = ((v as ::core::ffi::c_int) << 3 as ::core::ffi::c_int)
                        as ::core::ffi::c_uchar;
                    v = (v as ::core::ffi::c_int
                        + (c as ::core::ffi::c_int - '0' as ::core::ffi::c_int))
                        as ::core::ffi::c_uchar;
                    i = i.wrapping_add(1);
                    r = r.wrapping_add(1);
                }
                let c2rust_fresh4 = k;
                k = k.wrapping_add(1);
                *str.offset(c2rust_fresh4 as isize) = v as ::core::ffi::c_char;
            } else if *str.offset(i as isize) as ::core::ffi::c_int
                == 'x' as ::core::ffi::c_int
            {
                let mut number: bool = r#false != 0;
                i = i.wrapping_add(1);
                loop {
                    let mut c_0: ::core::ffi::c_char = *str.offset(i as isize);
                    if '0' as ::core::ffi::c_int <= c_0 as ::core::ffi::c_int
                        && c_0 as ::core::ffi::c_int <= '9' as ::core::ffi::c_int
                    {
                        v = ((v as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar;
                        v = (v as ::core::ffi::c_int
                            + (c_0 as ::core::ffi::c_int - '0' as ::core::ffi::c_int))
                            as ::core::ffi::c_uchar;
                        number = r#true != 0;
                        i = i.wrapping_add(1);
                    } else if 'a' as ::core::ffi::c_int <= c_0 as ::core::ffi::c_int
                        && c_0 as ::core::ffi::c_int <= 'f' as ::core::ffi::c_int
                    {
                        v = ((v as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar;
                        v = (v as ::core::ffi::c_int
                            + (c_0 as ::core::ffi::c_int - 'a' as ::core::ffi::c_int
                                + 10 as ::core::ffi::c_int)) as ::core::ffi::c_uchar;
                        number = r#true != 0;
                        i = i.wrapping_add(1);
                    } else {
                        if !('A' as ::core::ffi::c_int <= c_0 as ::core::ffi::c_int
                            && c_0 as ::core::ffi::c_int <= 'F' as ::core::ffi::c_int)
                        {
                            break;
                        }
                        v = ((v as ::core::ffi::c_int) << 4 as ::core::ffi::c_int)
                            as ::core::ffi::c_uchar;
                        v = (v as ::core::ffi::c_int
                            + (c_0 as ::core::ffi::c_int - 'A' as ::core::ffi::c_int
                                + 10 as ::core::ffi::c_int)) as ::core::ffi::c_uchar;
                        number = r#true != 0;
                        i = i.wrapping_add(1);
                    }
                }
                if number {
                    let c2rust_fresh5 = k;
                    k = k.wrapping_add(1);
                    *str.offset(c2rust_fresh5 as isize) = v as ::core::ffi::c_char;
                } else {
                    let c2rust_fresh6 = k;
                    k = k.wrapping_add(1);
                    *str.offset(c2rust_fresh6 as isize) = 'x' as ::core::ffi::c_char;
                }
            } else {
                match *str.offset(i as isize) as ::core::ffi::c_int {
                    97 => {
                        let c2rust_fresh7 = k;
                        k = k.wrapping_add(1);
                        *str.offset(c2rust_fresh7 as isize) = '\u{7}'
                            as ::core::ffi::c_char;
                    }
                    98 => {
                        let c2rust_fresh8 = k;
                        k = k.wrapping_add(1);
                        *str.offset(c2rust_fresh8 as isize) = '\u{8}'
                            as ::core::ffi::c_char;
                    }
                    102 => {
                        let c2rust_fresh9 = k;
                        k = k.wrapping_add(1);
                        *str.offset(c2rust_fresh9 as isize) = '\u{c}'
                            as ::core::ffi::c_char;
                    }
                    110 => {
                        let c2rust_fresh10 = k;
                        k = k.wrapping_add(1);
                        *str.offset(c2rust_fresh10 as isize) = '\n'
                            as ::core::ffi::c_char;
                    }
                    114 => {
                        let c2rust_fresh11 = k;
                        k = k.wrapping_add(1);
                        *str.offset(c2rust_fresh11 as isize) = '\r'
                            as ::core::ffi::c_char;
                    }
                    116 => {
                        let c2rust_fresh12 = k;
                        k = k.wrapping_add(1);
                        *str.offset(c2rust_fresh12 as isize) = '\t'
                            as ::core::ffi::c_char;
                    }
                    118 => {
                        let c2rust_fresh13 = k;
                        k = k.wrapping_add(1);
                        *str.offset(c2rust_fresh13 as isize) = '\u{b}'
                            as ::core::ffi::c_char;
                    }
                    _ => {
                        let c2rust_fresh14 = k;
                        k = k.wrapping_add(1);
                        *str.offset(c2rust_fresh14 as isize) = *str.offset(i as isize);
                    }
                }
                i = i.wrapping_add(1);
            }
        }
    }
    let c2rust_fresh15 = k;
    k = k.wrapping_add(1);
    *str.offset(c2rust_fresh15 as isize) = '\0' as ::core::ffi::c_char;
}
pub const YY_BUF_SIZE: ::core::ffi::c_int = 16384 as ::core::ffi::c_int;
pub const EOB_ACT_CONTINUE_SCAN: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const EOB_ACT_END_OF_FILE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const EOB_ACT_LAST_MATCH: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const YY_BUFFER_NEW: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const YY_BUFFER_NORMAL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const YY_BUFFER_EOF_PENDING: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const YY_END_OF_BUFFER: ::core::ffi::c_int = 175 as ::core::ffi::c_int;
static mut yy_accept: [flex_int16_t; 1065] = [
    0 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    175 as flex_int16_t,
    173 as flex_int16_t,
    156 as flex_int16_t,
    157 as flex_int16_t,
    173 as flex_int16_t,
    173 as flex_int16_t,
    173 as flex_int16_t,
    173 as flex_int16_t,
    173 as flex_int16_t,
    173 as flex_int16_t,
    173 as flex_int16_t,
    173 as flex_int16_t,
    173 as flex_int16_t,
    173 as flex_int16_t,
    152 as flex_int16_t,
    152 as flex_int16_t,
    173 as flex_int16_t,
    173 as flex_int16_t,
    173 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    173 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    173 as flex_int16_t,
    158 as flex_int16_t,
    172 as flex_int16_t,
    171 as flex_int16_t,
    172 as flex_int16_t,
    164 as flex_int16_t,
    172 as flex_int16_t,
    167 as flex_int16_t,
    166 as flex_int16_t,
    168 as flex_int16_t,
    167 as flex_int16_t,
    167 as flex_int16_t,
    163 as flex_int16_t,
    162 as flex_int16_t,
    163 as flex_int16_t,
    163 as flex_int16_t,
    170 as flex_int16_t,
    169 as flex_int16_t,
    170 as flex_int16_t,
    156 as flex_int16_t,
    157 as flex_int16_t,
    136 as flex_int16_t,
    0 as flex_int16_t,
    146 as flex_int16_t,
    0 as flex_int16_t,
    141 as flex_int16_t,
    127 as flex_int16_t,
    142 as flex_int16_t,
    139 as flex_int16_t,
    125 as flex_int16_t,
    137 as flex_int16_t,
    126 as flex_int16_t,
    138 as flex_int16_t,
    147 as flex_int16_t,
    140 as flex_int16_t,
    148 as flex_int16_t,
    151 as flex_int16_t,
    152 as flex_int16_t,
    0 as flex_int16_t,
    152 as flex_int16_t,
    155 as flex_int16_t,
    0 as flex_int16_t,
    130 as flex_int16_t,
    134 as flex_int16_t,
    129 as flex_int16_t,
    135 as flex_int16_t,
    132 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    144 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    23 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    33 as flex_int16_t,
    34 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    143 as flex_int16_t,
    128 as flex_int16_t,
    171 as flex_int16_t,
    164 as flex_int16_t,
    0 as flex_int16_t,
    166 as flex_int16_t,
    168 as flex_int16_t,
    0 as flex_int16_t,
    165 as flex_int16_t,
    0 as flex_int16_t,
    162 as flex_int16_t,
    0 as flex_int16_t,
    169 as flex_int16_t,
    0 as flex_int16_t,
    147 as flex_int16_t,
    0 as flex_int16_t,
    148 as flex_int16_t,
    151 as flex_int16_t,
    154 as flex_int16_t,
    0 as flex_int16_t,
    149 as flex_int16_t,
    155 as flex_int16_t,
    150 as flex_int16_t,
    131 as flex_int16_t,
    133 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    28 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    2 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    47 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    3 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    147 as flex_int16_t,
    0 as flex_int16_t,
    148 as flex_int16_t,
    154 as flex_int16_t,
    149 as flex_int16_t,
    150 as flex_int16_t,
    153 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    46 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    1 as flex_int16_t,
    145 as flex_int16_t,
    9 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    24 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    39 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    50 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    114 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    122 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    153 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    6 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    16 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    27 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    36 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    54 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    84 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    4 as flex_int16_t,
    118 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    124 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    145 as flex_int16_t,
    7 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    89 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    25 as flex_int16_t,
    26 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    35 as flex_int16_t,
    145 as flex_int16_t,
    41 as flex_int16_t,
    42 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    65 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    83 as flex_int16_t,
    145 as flex_int16_t,
    87 as flex_int16_t,
    88 as flex_int16_t,
    90 as flex_int16_t,
    92 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    119 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    10 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    14 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    20 as flex_int16_t,
    21 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    29 as flex_int16_t,
    145 as flex_int16_t,
    40 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    75 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    93 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    97 as flex_int16_t,
    145 as flex_int16_t,
    115 as flex_int16_t,
    145 as flex_int16_t,
    117 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    159 as flex_int16_t,
    0 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    67 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    11 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    17 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    63 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    112 as flex_int16_t,
    116 as flex_int16_t,
    145 as flex_int16_t,
    123 as flex_int16_t,
    0 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    94 as flex_int16_t,
    98 as flex_int16_t,
    101 as flex_int16_t,
    106 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    43 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    66 as flex_int16_t,
    76 as flex_int16_t,
    77 as flex_int16_t,
    78 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    94 as flex_int16_t,
    99 as flex_int16_t,
    102 as flex_int16_t,
    107 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    0 as flex_int16_t,
    5 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    32 as flex_int16_t,
    37 as flex_int16_t,
    38 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    49 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    85 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    0 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    48 as flex_int16_t,
    51 as flex_int16_t,
    52 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    70 as flex_int16_t,
    72 as flex_int16_t,
    74 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    104 as flex_int16_t,
    108 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    31 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    53 as flex_int16_t,
    145 as flex_int16_t,
    80 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    95 as flex_int16_t,
    96 as flex_int16_t,
    109 as flex_int16_t,
    113 as flex_int16_t,
    145 as flex_int16_t,
    0 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    22 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    81 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    120 as flex_int16_t,
    12 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    121 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    145 as flex_int16_t,
    15 as flex_int16_t,
    13 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    45 as flex_int16_t,
    145 as flex_int16_t,
    82 as flex_int16_t,
    145 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    30 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    100 as flex_int16_t,
    103 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    111 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    62 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    44 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    19 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    71 as flex_int16_t,
    73 as flex_int16_t,
    145 as flex_int16_t,
    64 as flex_int16_t,
    145 as flex_int16_t,
    91 as flex_int16_t,
    105 as flex_int16_t,
    110 as flex_int16_t,
    86 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    8 as flex_int16_t,
    18 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    145 as flex_int16_t,
    69 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    68 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    79 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    160 as flex_int16_t,
    55 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    0 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    0 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    0 as flex_int16_t,
    161 as flex_int16_t,
    145 as flex_int16_t,
    57 as flex_int16_t,
    59 as flex_int16_t,
    61 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    58 as flex_int16_t,
    60 as flex_int16_t,
    145 as flex_int16_t,
    56 as flex_int16_t,
    0 as flex_int16_t,
];
static mut yy_ec: [YY_CHAR; 256] = [
    0 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    2 as YY_CHAR,
    3 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    4 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    2 as YY_CHAR,
    5 as YY_CHAR,
    6 as YY_CHAR,
    7 as YY_CHAR,
    1 as YY_CHAR,
    8 as YY_CHAR,
    9 as YY_CHAR,
    1 as YY_CHAR,
    10 as YY_CHAR,
    11 as YY_CHAR,
    12 as YY_CHAR,
    13 as YY_CHAR,
    1 as YY_CHAR,
    14 as YY_CHAR,
    15 as YY_CHAR,
    16 as YY_CHAR,
    17 as YY_CHAR,
    18 as YY_CHAR,
    19 as YY_CHAR,
    20 as YY_CHAR,
    21 as YY_CHAR,
    21 as YY_CHAR,
    21 as YY_CHAR,
    21 as YY_CHAR,
    22 as YY_CHAR,
    22 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    23 as YY_CHAR,
    24 as YY_CHAR,
    25 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    26 as YY_CHAR,
    27 as YY_CHAR,
    28 as YY_CHAR,
    29 as YY_CHAR,
    30 as YY_CHAR,
    31 as YY_CHAR,
    32 as YY_CHAR,
    33 as YY_CHAR,
    34 as YY_CHAR,
    35 as YY_CHAR,
    35 as YY_CHAR,
    36 as YY_CHAR,
    37 as YY_CHAR,
    38 as YY_CHAR,
    39 as YY_CHAR,
    40 as YY_CHAR,
    41 as YY_CHAR,
    42 as YY_CHAR,
    43 as YY_CHAR,
    44 as YY_CHAR,
    45 as YY_CHAR,
    46 as YY_CHAR,
    47 as YY_CHAR,
    35 as YY_CHAR,
    35 as YY_CHAR,
    35 as YY_CHAR,
    1 as YY_CHAR,
    48 as YY_CHAR,
    1 as YY_CHAR,
    49 as YY_CHAR,
    50 as YY_CHAR,
    1 as YY_CHAR,
    51 as YY_CHAR,
    52 as YY_CHAR,
    53 as YY_CHAR,
    54 as YY_CHAR,
    55 as YY_CHAR,
    56 as YY_CHAR,
    57 as YY_CHAR,
    58 as YY_CHAR,
    59 as YY_CHAR,
    60 as YY_CHAR,
    61 as YY_CHAR,
    62 as YY_CHAR,
    63 as YY_CHAR,
    64 as YY_CHAR,
    65 as YY_CHAR,
    66 as YY_CHAR,
    67 as YY_CHAR,
    68 as YY_CHAR,
    69 as YY_CHAR,
    70 as YY_CHAR,
    71 as YY_CHAR,
    72 as YY_CHAR,
    73 as YY_CHAR,
    74 as YY_CHAR,
    75 as YY_CHAR,
    76 as YY_CHAR,
    1 as YY_CHAR,
    77 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
];
static mut yy_meta: [YY_CHAR; 78] = [
    0 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    2 as YY_CHAR,
    2 as YY_CHAR,
    2 as YY_CHAR,
    2 as YY_CHAR,
    2 as YY_CHAR,
    2 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    2 as YY_CHAR,
    2 as YY_CHAR,
    2 as YY_CHAR,
    2 as YY_CHAR,
    2 as YY_CHAR,
    2 as YY_CHAR,
    3 as YY_CHAR,
    3 as YY_CHAR,
    3 as YY_CHAR,
    3 as YY_CHAR,
    3 as YY_CHAR,
    3 as YY_CHAR,
    3 as YY_CHAR,
    3 as YY_CHAR,
    3 as YY_CHAR,
    3 as YY_CHAR,
    3 as YY_CHAR,
    3 as YY_CHAR,
    3 as YY_CHAR,
    3 as YY_CHAR,
    3 as YY_CHAR,
    3 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    3 as YY_CHAR,
    2 as YY_CHAR,
    2 as YY_CHAR,
    2 as YY_CHAR,
    2 as YY_CHAR,
    2 as YY_CHAR,
    2 as YY_CHAR,
    3 as YY_CHAR,
    3 as YY_CHAR,
    3 as YY_CHAR,
    3 as YY_CHAR,
    3 as YY_CHAR,
    3 as YY_CHAR,
    3 as YY_CHAR,
    3 as YY_CHAR,
    3 as YY_CHAR,
    3 as YY_CHAR,
    3 as YY_CHAR,
    3 as YY_CHAR,
    3 as YY_CHAR,
    3 as YY_CHAR,
    3 as YY_CHAR,
    3 as YY_CHAR,
    3 as YY_CHAR,
    3 as YY_CHAR,
    3 as YY_CHAR,
    3 as YY_CHAR,
    1 as YY_CHAR,
];
static mut yy_base: [flex_int16_t; 1073] = [
    0 as flex_int16_t,
    0 as flex_int16_t,
    1300 as flex_int16_t,
    75 as flex_int16_t,
    81 as flex_int16_t,
    84 as flex_int16_t,
    102 as flex_int16_t,
    77 as flex_int16_t,
    79 as flex_int16_t,
    106 as flex_int16_t,
    108 as flex_int16_t,
    1306 as flex_int16_t,
    1308 as flex_int16_t,
    1303 as flex_int16_t,
    1308 as flex_int16_t,
    1301 as flex_int16_t,
    1279 as flex_int16_t,
    83 as flex_int16_t,
    1278 as flex_int16_t,
    98 as flex_int16_t,
    1277 as flex_int16_t,
    100 as flex_int16_t,
    101 as flex_int16_t,
    99 as flex_int16_t,
    1276 as flex_int16_t,
    133 as flex_int16_t,
    109 as flex_int16_t,
    109 as flex_int16_t,
    1275 as flex_int16_t,
    110 as flex_int16_t,
    0 as flex_int16_t,
    87 as flex_int16_t,
    1233 as flex_int16_t,
    81 as flex_int16_t,
    1242 as flex_int16_t,
    1225 as flex_int16_t,
    1231 as flex_int16_t,
    1235 as flex_int16_t,
    1248 as flex_int16_t,
    1221 as flex_int16_t,
    79 as flex_int16_t,
    109 as flex_int16_t,
    72 as flex_int16_t,
    129 as flex_int16_t,
    1236 as flex_int16_t,
    1266 as flex_int16_t,
    1218 as flex_int16_t,
    1220 as flex_int16_t,
    115 as flex_int16_t,
    106 as flex_int16_t,
    112 as flex_int16_t,
    117 as flex_int16_t,
    72 as flex_int16_t,
    123 as flex_int16_t,
    131 as flex_int16_t,
    121 as flex_int16_t,
    138 as flex_int16_t,
    128 as flex_int16_t,
    147 as flex_int16_t,
    145 as flex_int16_t,
    150 as flex_int16_t,
    172 as flex_int16_t,
    147 as flex_int16_t,
    166 as flex_int16_t,
    1229 as flex_int16_t,
    151 as flex_int16_t,
    1308 as flex_int16_t,
    1308 as flex_int16_t,
    1308 as flex_int16_t,
    1283 as flex_int16_t,
    215 as flex_int16_t,
    1217 as flex_int16_t,
    1308 as flex_int16_t,
    1282 as flex_int16_t,
    1308 as flex_int16_t,
    1280 as flex_int16_t,
    207 as flex_int16_t,
    1308 as flex_int16_t,
    1308 as flex_int16_t,
    1279 as flex_int16_t,
    1230 as flex_int16_t,
    1308 as flex_int16_t,
    1308 as flex_int16_t,
    1277 as flex_int16_t,
    1277 as flex_int16_t,
    1308 as flex_int16_t,
    1308 as flex_int16_t,
    211 as flex_int16_t,
    1308 as flex_int16_t,
    1275 as flex_int16_t,
    1308 as flex_int16_t,
    1308 as flex_int16_t,
    1308 as flex_int16_t,
    1308 as flex_int16_t,
    1308 as flex_int16_t,
    1308 as flex_int16_t,
    1308 as flex_int16_t,
    1308 as flex_int16_t,
    243 as flex_int16_t,
    1308 as flex_int16_t,
    304 as flex_int16_t,
    206 as flex_int16_t,
    0 as flex_int16_t,
    265 as flex_int16_t,
    174 as flex_int16_t,
    186 as flex_int16_t,
    0 as flex_int16_t,
    1253 as flex_int16_t,
    1308 as flex_int16_t,
    1308 as flex_int16_t,
    1308 as flex_int16_t,
    1252 as flex_int16_t,
    0 as flex_int16_t,
    1220 as flex_int16_t,
    1218 as flex_int16_t,
    1203 as flex_int16_t,
    1209 as flex_int16_t,
    1205 as flex_int16_t,
    1207 as flex_int16_t,
    1204 as flex_int16_t,
    1206 as flex_int16_t,
    1201 as flex_int16_t,
    1202 as flex_int16_t,
    1229 as flex_int16_t,
    1194 as flex_int16_t,
    1189 as flex_int16_t,
    1203 as flex_int16_t,
    214 as flex_int16_t,
    1192 as flex_int16_t,
    1196 as flex_int16_t,
    1196 as flex_int16_t,
    1190 as flex_int16_t,
    86 as flex_int16_t,
    201 as flex_int16_t,
    1198 as flex_int16_t,
    1188 as flex_int16_t,
    1308 as flex_int16_t,
    1185 as flex_int16_t,
    1199 as flex_int16_t,
    169 as flex_int16_t,
    1182 as flex_int16_t,
    1188 as flex_int16_t,
    1200 as flex_int16_t,
    1199 as flex_int16_t,
    207 as flex_int16_t,
    187 as flex_int16_t,
    1180 as flex_int16_t,
    0 as flex_int16_t,
    1184 as flex_int16_t,
    1178 as flex_int16_t,
    1175 as flex_int16_t,
    180 as flex_int16_t,
    1183 as flex_int16_t,
    1176 as flex_int16_t,
    1184 as flex_int16_t,
    1185 as flex_int16_t,
    1171 as flex_int16_t,
    1175 as flex_int16_t,
    0 as flex_int16_t,
    191 as flex_int16_t,
    1175 as flex_int16_t,
    1174 as flex_int16_t,
    1167 as flex_int16_t,
    1166 as flex_int16_t,
    1172 as flex_int16_t,
    1161 as flex_int16_t,
    222 as flex_int16_t,
    1178 as flex_int16_t,
    1162 as flex_int16_t,
    236 as flex_int16_t,
    1157 as flex_int16_t,
    1171 as flex_int16_t,
    207 as flex_int16_t,
    1177 as flex_int16_t,
    233 as flex_int16_t,
    1155 as flex_int16_t,
    1164 as flex_int16_t,
    242 as flex_int16_t,
    234 as flex_int16_t,
    1161 as flex_int16_t,
    243 as flex_int16_t,
    1166 as flex_int16_t,
    1153 as flex_int16_t,
    276 as flex_int16_t,
    238 as flex_int16_t,
    237 as flex_int16_t,
    1157 as flex_int16_t,
    250 as flex_int16_t,
    1163 as flex_int16_t,
    199 as flex_int16_t,
    1153 as flex_int16_t,
    254 as flex_int16_t,
    1161 as flex_int16_t,
    1308 as flex_int16_t,
    1308 as flex_int16_t,
    1308 as flex_int16_t,
    323 as flex_int16_t,
    1168 as flex_int16_t,
    1216 as flex_int16_t,
    1308 as flex_int16_t,
    308 as flex_int16_t,
    1308 as flex_int16_t,
    1214 as flex_int16_t,
    1308 as flex_int16_t,
    1163 as flex_int16_t,
    1308 as flex_int16_t,
    350 as flex_int16_t,
    1308 as flex_int16_t,
    365 as flex_int16_t,
    1308 as flex_int16_t,
    257 as flex_int16_t,
    291 as flex_int16_t,
    371 as flex_int16_t,
    377 as flex_int16_t,
    1308 as flex_int16_t,
    366 as flex_int16_t,
    1308 as flex_int16_t,
    1308 as flex_int16_t,
    1151 as flex_int16_t,
    1158 as flex_int16_t,
    1158 as flex_int16_t,
    1146 as flex_int16_t,
    1141 as flex_int16_t,
    1159 as flex_int16_t,
    1146 as flex_int16_t,
    1146 as flex_int16_t,
    1136 as flex_int16_t,
    1151 as flex_int16_t,
    1169 as flex_int16_t,
    1138 as flex_int16_t,
    1148 as flex_int16_t,
    1138 as flex_int16_t,
    261 as flex_int16_t,
    1131 as flex_int16_t,
    1145 as flex_int16_t,
    1129 as flex_int16_t,
    1144 as flex_int16_t,
    1131 as flex_int16_t,
    259 as flex_int16_t,
    300 as flex_int16_t,
    1126 as flex_int16_t,
    1144 as flex_int16_t,
    1124 as flex_int16_t,
    1128 as flex_int16_t,
    1141 as flex_int16_t,
    1136 as flex_int16_t,
    1137 as flex_int16_t,
    1133 as flex_int16_t,
    1118 as flex_int16_t,
    1119 as flex_int16_t,
    1117 as flex_int16_t,
    1114 as flex_int16_t,
    1118 as flex_int16_t,
    277 as flex_int16_t,
    1132 as flex_int16_t,
    1127 as flex_int16_t,
    1128 as flex_int16_t,
    1129 as flex_int16_t,
    1124 as flex_int16_t,
    1115 as flex_int16_t,
    286 as flex_int16_t,
    1122 as flex_int16_t,
    1107 as flex_int16_t,
    0 as flex_int16_t,
    1120 as flex_int16_t,
    1106 as flex_int16_t,
    1108 as flex_int16_t,
    1101 as flex_int16_t,
    1112 as flex_int16_t,
    1099 as flex_int16_t,
    1114 as flex_int16_t,
    1111 as flex_int16_t,
    1099 as flex_int16_t,
    1115 as flex_int16_t,
    1110 as flex_int16_t,
    0 as flex_int16_t,
    1100 as flex_int16_t,
    1108 as flex_int16_t,
    1094 as flex_int16_t,
    0 as flex_int16_t,
    1100 as flex_int16_t,
    1091 as flex_int16_t,
    1104 as flex_int16_t,
    1094 as flex_int16_t,
    1085 as flex_int16_t,
    1086 as flex_int16_t,
    1093 as flex_int16_t,
    1095 as flex_int16_t,
    1089 as flex_int16_t,
    1081 as flex_int16_t,
    1101 as flex_int16_t,
    1084 as flex_int16_t,
    1081 as flex_int16_t,
    1080 as flex_int16_t,
    1083 as flex_int16_t,
    1091 as flex_int16_t,
    1077 as flex_int16_t,
    1074 as flex_int16_t,
    290 as flex_int16_t,
    1073 as flex_int16_t,
    1086 as flex_int16_t,
    319 as flex_int16_t,
    1075 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1073 as flex_int16_t,
    1086 as flex_int16_t,
    1081 as flex_int16_t,
    0 as flex_int16_t,
    1080 as flex_int16_t,
    301 as flex_int16_t,
    1066 as flex_int16_t,
    1074 as flex_int16_t,
    1068 as flex_int16_t,
    1061 as flex_int16_t,
    1060 as flex_int16_t,
    1059 as flex_int16_t,
    1074 as flex_int16_t,
    1076 as flex_int16_t,
    1064 as flex_int16_t,
    1068 as flex_int16_t,
    1063 as flex_int16_t,
    395 as flex_int16_t,
    401 as flex_int16_t,
    421 as flex_int16_t,
    427 as flex_int16_t,
    1308 as flex_int16_t,
    1308 as flex_int16_t,
    309 as flex_int16_t,
    338 as flex_int16_t,
    1069 as flex_int16_t,
    1067 as flex_int16_t,
    1095 as flex_int16_t,
    365 as flex_int16_t,
    1062 as flex_int16_t,
    1060 as flex_int16_t,
    1063 as flex_int16_t,
    1074 as flex_int16_t,
    1046 as flex_int16_t,
    1072 as flex_int16_t,
    0 as flex_int16_t,
    1043 as flex_int16_t,
    1051 as flex_int16_t,
    1042 as flex_int16_t,
    1055 as flex_int16_t,
    1040 as flex_int16_t,
    1041 as flex_int16_t,
    1034 as flex_int16_t,
    1052 as flex_int16_t,
    1051 as flex_int16_t,
    1043 as flex_int16_t,
    1040 as flex_int16_t,
    1050 as flex_int16_t,
    337 as flex_int16_t,
    1031 as flex_int16_t,
    1037 as flex_int16_t,
    1045 as flex_int16_t,
    0 as flex_int16_t,
    1038 as flex_int16_t,
    0 as flex_int16_t,
    1040 as flex_int16_t,
    1041 as flex_int16_t,
    1028 as flex_int16_t,
    1026 as flex_int16_t,
    1031 as flex_int16_t,
    1034 as flex_int16_t,
    1022 as flex_int16_t,
    1032 as flex_int16_t,
    1019 as flex_int16_t,
    1019 as flex_int16_t,
    1037 as flex_int16_t,
    1024 as flex_int16_t,
    0 as flex_int16_t,
    1027 as flex_int16_t,
    1017 as flex_int16_t,
    1016 as flex_int16_t,
    1028 as flex_int16_t,
    1018 as flex_int16_t,
    1016 as flex_int16_t,
    1014 as flex_int16_t,
    1015 as flex_int16_t,
    1008 as flex_int16_t,
    1026 as flex_int16_t,
    1017 as flex_int16_t,
    1023 as flex_int16_t,
    1005 as flex_int16_t,
    1003 as flex_int16_t,
    1004 as flex_int16_t,
    1020 as flex_int16_t,
    1005 as flex_int16_t,
    0 as flex_int16_t,
    1007 as flex_int16_t,
    998 as flex_int16_t,
    1016 as flex_int16_t,
    1011 as flex_int16_t,
    1006 as flex_int16_t,
    995 as flex_int16_t,
    993 as flex_int16_t,
    994 as flex_int16_t,
    998 as flex_int16_t,
    998 as flex_int16_t,
    1004 as flex_int16_t,
    988 as flex_int16_t,
    1002 as flex_int16_t,
    991 as flex_int16_t,
    992 as flex_int16_t,
    348 as flex_int16_t,
    990 as flex_int16_t,
    1000 as flex_int16_t,
    999 as flex_int16_t,
    995 as flex_int16_t,
    366 as flex_int16_t,
    988 as flex_int16_t,
    978 as flex_int16_t,
    975 as flex_int16_t,
    983 as flex_int16_t,
    0 as flex_int16_t,
    301 as flex_int16_t,
    981 as flex_int16_t,
    981 as flex_int16_t,
    981 as flex_int16_t,
    986 as flex_int16_t,
    985 as flex_int16_t,
    976 as flex_int16_t,
    985 as flex_int16_t,
    968 as flex_int16_t,
    0 as flex_int16_t,
    968 as flex_int16_t,
    982 as flex_int16_t,
    973 as flex_int16_t,
    985 as flex_int16_t,
    1308 as flex_int16_t,
    991 as flex_int16_t,
    965 as flex_int16_t,
    978 as flex_int16_t,
    969 as flex_int16_t,
    960 as flex_int16_t,
    986 as flex_int16_t,
    964 as flex_int16_t,
    957 as flex_int16_t,
    968 as flex_int16_t,
    985 as flex_int16_t,
    954 as flex_int16_t,
    953 as flex_int16_t,
    979 as flex_int16_t,
    978 as flex_int16_t,
    964 as flex_int16_t,
    964 as flex_int16_t,
    947 as flex_int16_t,
    947 as flex_int16_t,
    948 as flex_int16_t,
    947 as flex_int16_t,
    959 as flex_int16_t,
    956 as flex_int16_t,
    942 as flex_int16_t,
    372 as flex_int16_t,
    943 as flex_int16_t,
    953 as flex_int16_t,
    935 as flex_int16_t,
    0 as flex_int16_t,
    953 as flex_int16_t,
    942 as flex_int16_t,
    942 as flex_int16_t,
    943 as flex_int16_t,
    954 as flex_int16_t,
    939 as flex_int16_t,
    940 as flex_int16_t,
    946 as flex_int16_t,
    932 as flex_int16_t,
    940 as flex_int16_t,
    945 as flex_int16_t,
    927 as flex_int16_t,
    932 as flex_int16_t,
    0 as flex_int16_t,
    941 as flex_int16_t,
    923 as flex_int16_t,
    924 as flex_int16_t,
    937 as flex_int16_t,
    0 as flex_int16_t,
    263 as flex_int16_t,
    917 as flex_int16_t,
    928 as flex_int16_t,
    923 as flex_int16_t,
    933 as flex_int16_t,
    918 as flex_int16_t,
    916 as flex_int16_t,
    929 as flex_int16_t,
    915 as flex_int16_t,
    0 as flex_int16_t,
    913 as flex_int16_t,
    929 as flex_int16_t,
    928 as flex_int16_t,
    910 as flex_int16_t,
    924 as flex_int16_t,
    914 as flex_int16_t,
    926 as flex_int16_t,
    921 as flex_int16_t,
    921 as flex_int16_t,
    920 as flex_int16_t,
    917 as flex_int16_t,
    0 as flex_int16_t,
    920 as flex_int16_t,
    918 as flex_int16_t,
    913 as flex_int16_t,
    899 as flex_int16_t,
    910 as flex_int16_t,
    912 as flex_int16_t,
    391 as flex_int16_t,
    915 as flex_int16_t,
    897 as flex_int16_t,
    907 as flex_int16_t,
    908 as flex_int16_t,
    911 as flex_int16_t,
    893 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    896 as flex_int16_t,
    891 as flex_int16_t,
    884 as flex_int16_t,
    906 as flex_int16_t,
    897 as flex_int16_t,
    0 as flex_int16_t,
    904 as flex_int16_t,
    891 as flex_int16_t,
    883 as flex_int16_t,
    0 as flex_int16_t,
    898 as flex_int16_t,
    896 as flex_int16_t,
    895 as flex_int16_t,
    879 as flex_int16_t,
    905 as flex_int16_t,
    879 as flex_int16_t,
    895 as flex_int16_t,
    894 as flex_int16_t,
    876 as flex_int16_t,
    903 as flex_int16_t,
    884 as flex_int16_t,
    871 as flex_int16_t,
    885 as flex_int16_t,
    913 as flex_int16_t,
    885 as flex_int16_t,
    866 as flex_int16_t,
    877 as flex_int16_t,
    891 as flex_int16_t,
    866 as flex_int16_t,
    0 as flex_int16_t,
    862 as flex_int16_t,
    385 as flex_int16_t,
    877 as flex_int16_t,
    869 as flex_int16_t,
    887 as flex_int16_t,
    861 as flex_int16_t,
    869 as flex_int16_t,
    877 as flex_int16_t,
    871 as flex_int16_t,
    872 as flex_int16_t,
    853 as flex_int16_t,
    853 as flex_int16_t,
    868 as flex_int16_t,
    868 as flex_int16_t,
    861 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    853 as flex_int16_t,
    860 as flex_int16_t,
    0 as flex_int16_t,
    857 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    861 as flex_int16_t,
    864 as flex_int16_t,
    846 as flex_int16_t,
    847 as flex_int16_t,
    847 as flex_int16_t,
    855 as flex_int16_t,
    852 as flex_int16_t,
    854 as flex_int16_t,
    838 as flex_int16_t,
    852 as flex_int16_t,
    838 as flex_int16_t,
    0 as flex_int16_t,
    845 as flex_int16_t,
    836 as flex_int16_t,
    0 as flex_int16_t,
    841 as flex_int16_t,
    852 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    833 as flex_int16_t,
    386 as flex_int16_t,
    830 as flex_int16_t,
    844 as flex_int16_t,
    836 as flex_int16_t,
    841 as flex_int16_t,
    833 as flex_int16_t,
    832 as flex_int16_t,
    839 as flex_int16_t,
    0 as flex_int16_t,
    824 as flex_int16_t,
    830 as flex_int16_t,
    829 as flex_int16_t,
    888 as flex_int16_t,
    838 as flex_int16_t,
    837 as flex_int16_t,
    819 as flex_int16_t,
    843 as flex_int16_t,
    842 as flex_int16_t,
    829 as flex_int16_t,
    825 as flex_int16_t,
    807 as flex_int16_t,
    827 as flex_int16_t,
    810 as flex_int16_t,
    824 as flex_int16_t,
    827 as flex_int16_t,
    826 as flex_int16_t,
    808 as flex_int16_t,
    807 as flex_int16_t,
    820 as flex_int16_t,
    803 as flex_int16_t,
    804 as flex_int16_t,
    795 as flex_int16_t,
    819 as flex_int16_t,
    423 as flex_int16_t,
    801 as flex_int16_t,
    384 as flex_int16_t,
    443 as flex_int16_t,
    813 as flex_int16_t,
    809 as flex_int16_t,
    0 as flex_int16_t,
    812 as flex_int16_t,
    802 as flex_int16_t,
    0 as flex_int16_t,
    813 as flex_int16_t,
    808 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    812 as flex_int16_t,
    791 as flex_int16_t,
    0 as flex_int16_t,
    809 as flex_int16_t,
    0 as flex_int16_t,
    806 as flex_int16_t,
    792 as flex_int16_t,
    802 as flex_int16_t,
    788 as flex_int16_t,
    786 as flex_int16_t,
    803 as flex_int16_t,
    798 as flex_int16_t,
    784 as flex_int16_t,
    785 as flex_int16_t,
    785 as flex_int16_t,
    449 as flex_int16_t,
    784 as flex_int16_t,
    795 as flex_int16_t,
    0 as flex_int16_t,
    411 as flex_int16_t,
    792 as flex_int16_t,
    456 as flex_int16_t,
    791 as flex_int16_t,
    0 as flex_int16_t,
    790 as flex_int16_t,
    0 as flex_int16_t,
    790 as flex_int16_t,
    785 as flex_int16_t,
    787 as flex_int16_t,
    839 as flex_int16_t,
    770 as flex_int16_t,
    769 as flex_int16_t,
    783 as flex_int16_t,
    779 as flex_int16_t,
    778 as flex_int16_t,
    771 as flex_int16_t,
    783 as flex_int16_t,
    790 as flex_int16_t,
    777 as flex_int16_t,
    778 as flex_int16_t,
    779 as flex_int16_t,
    759 as flex_int16_t,
    774 as flex_int16_t,
    772 as flex_int16_t,
    0 as flex_int16_t,
    772 as flex_int16_t,
    754 as flex_int16_t,
    769 as flex_int16_t,
    768 as flex_int16_t,
    754 as flex_int16_t,
    756 as flex_int16_t,
    750 as flex_int16_t,
    764 as flex_int16_t,
    434 as flex_int16_t,
    789 as flex_int16_t,
    788 as flex_int16_t,
    787 as flex_int16_t,
    744 as flex_int16_t,
    771 as flex_int16_t,
    762 as flex_int16_t,
    0 as flex_int16_t,
    761 as flex_int16_t,
    742 as flex_int16_t,
    0 as flex_int16_t,
    757 as flex_int16_t,
    741 as flex_int16_t,
    36 as flex_int16_t,
    92 as flex_int16_t,
    152 as flex_int16_t,
    171 as flex_int16_t,
    190 as flex_int16_t,
    241 as flex_int16_t,
    0 as flex_int16_t,
    232 as flex_int16_t,
    270 as flex_int16_t,
    344 as flex_int16_t,
    347 as flex_int16_t,
    376 as flex_int16_t,
    364 as flex_int16_t,
    396 as flex_int16_t,
    417 as flex_int16_t,
    421 as flex_int16_t,
    443 as flex_int16_t,
    450 as flex_int16_t,
    451 as flex_int16_t,
    452 as flex_int16_t,
    441 as flex_int16_t,
    436 as flex_int16_t,
    0 as flex_int16_t,
    437 as flex_int16_t,
    0 as flex_int16_t,
    422 as flex_int16_t,
    436 as flex_int16_t,
    423 as flex_int16_t,
    442 as flex_int16_t,
    443 as flex_int16_t,
    442 as flex_int16_t,
    442 as flex_int16_t,
    439 as flex_int16_t,
    432 as flex_int16_t,
    443 as flex_int16_t,
    439 as flex_int16_t,
    450 as flex_int16_t,
    450 as flex_int16_t,
    455 as flex_int16_t,
    439 as flex_int16_t,
    440 as flex_int16_t,
    491 as flex_int16_t,
    444 as flex_int16_t,
    456 as flex_int16_t,
    451 as flex_int16_t,
    464 as flex_int16_t,
    462 as flex_int16_t,
    0 as flex_int16_t,
    491 as flex_int16_t,
    492 as flex_int16_t,
    0 as flex_int16_t,
    467 as flex_int16_t,
    450 as flex_int16_t,
    467 as flex_int16_t,
    462 as flex_int16_t,
    453 as flex_int16_t,
    473 as flex_int16_t,
    470 as flex_int16_t,
    0 as flex_int16_t,
    464 as flex_int16_t,
    457 as flex_int16_t,
    458 as flex_int16_t,
    475 as flex_int16_t,
    476 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    505 as flex_int16_t,
    463 as flex_int16_t,
    473 as flex_int16_t,
    466 as flex_int16_t,
    518 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    510 as flex_int16_t,
    484 as flex_int16_t,
    485 as flex_int16_t,
    481 as flex_int16_t,
    0 as flex_int16_t,
    472 as flex_int16_t,
    488 as flex_int16_t,
    489 as flex_int16_t,
    485 as flex_int16_t,
    490 as flex_int16_t,
    495 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    489 as flex_int16_t,
    480 as flex_int16_t,
    486 as flex_int16_t,
    495 as flex_int16_t,
    496 as flex_int16_t,
    523 as flex_int16_t,
    524 as flex_int16_t,
    525 as flex_int16_t,
    516 as flex_int16_t,
    501 as flex_int16_t,
    491 as flex_int16_t,
    488 as flex_int16_t,
    533 as flex_int16_t,
    493 as flex_int16_t,
    494 as flex_int16_t,
    520 as flex_int16_t,
    509 as flex_int16_t,
    497 as flex_int16_t,
    511 as flex_int16_t,
    502 as flex_int16_t,
    499 as flex_int16_t,
    515 as flex_int16_t,
    519 as flex_int16_t,
    512 as flex_int16_t,
    0 as flex_int16_t,
    504 as flex_int16_t,
    503 as flex_int16_t,
    544 as flex_int16_t,
    524 as flex_int16_t,
    526 as flex_int16_t,
    507 as flex_int16_t,
    561 as flex_int16_t,
    550 as flex_int16_t,
    521 as flex_int16_t,
    527 as flex_int16_t,
    509 as flex_int16_t,
    557 as flex_int16_t,
    530 as flex_int16_t,
    531 as flex_int16_t,
    525 as flex_int16_t,
    520 as flex_int16_t,
    535 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    521 as flex_int16_t,
    537 as flex_int16_t,
    566 as flex_int16_t,
    567 as flex_int16_t,
    0 as flex_int16_t,
    526 as flex_int16_t,
    525 as flex_int16_t,
    526 as flex_int16_t,
    546 as flex_int16_t,
    543 as flex_int16_t,
    528 as flex_int16_t,
    532 as flex_int16_t,
    533 as flex_int16_t,
    576 as flex_int16_t,
    577 as flex_int16_t,
    549 as flex_int16_t,
    537 as flex_int16_t,
    538 as flex_int16_t,
    537 as flex_int16_t,
    0 as flex_int16_t,
    538 as flex_int16_t,
    537 as flex_int16_t,
    0 as flex_int16_t,
    560 as flex_int16_t,
    0 as flex_int16_t,
    541 as flex_int16_t,
    543 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    545 as flex_int16_t,
    612 as flex_int16_t,
    544 as flex_int16_t,
    548 as flex_int16_t,
    549 as flex_int16_t,
    575 as flex_int16_t,
    0 as flex_int16_t,
    564 as flex_int16_t,
    551 as flex_int16_t,
    596 as flex_int16_t,
    556 as flex_int16_t,
    557 as flex_int16_t,
    572 as flex_int16_t,
    576 as flex_int16_t,
    582 as flex_int16_t,
    561 as flex_int16_t,
    0 as flex_int16_t,
    574 as flex_int16_t,
    580 as flex_int16_t,
    581 as flex_int16_t,
    565 as flex_int16_t,
    566 as flex_int16_t,
    584 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    577 as flex_int16_t,
    582 as flex_int16_t,
    585 as flex_int16_t,
    584 as flex_int16_t,
    570 as flex_int16_t,
    0 as flex_int16_t,
    639 as flex_int16_t,
    640 as flex_int16_t,
    587 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    574 as flex_int16_t,
    586 as flex_int16_t,
    578 as flex_int16_t,
    620 as flex_int16_t,
    577 as flex_int16_t,
    582 as flex_int16_t,
    583 as flex_int16_t,
    597 as flex_int16_t,
    583 as flex_int16_t,
    595 as flex_int16_t,
    596 as flex_int16_t,
    600 as flex_int16_t,
    582 as flex_int16_t,
    583 as flex_int16_t,
    591 as flex_int16_t,
    592 as flex_int16_t,
    598 as flex_int16_t,
    597 as flex_int16_t,
    0 as flex_int16_t,
    612 as flex_int16_t,
    0 as flex_int16_t,
    613 as flex_int16_t,
    663 as flex_int16_t,
    601 as flex_int16_t,
    602 as flex_int16_t,
    612 as flex_int16_t,
    618 as flex_int16_t,
    615 as flex_int16_t,
    0 as flex_int16_t,
    600 as flex_int16_t,
    616 as flex_int16_t,
    622 as flex_int16_t,
    623 as flex_int16_t,
    607 as flex_int16_t,
    621 as flex_int16_t,
    622 as flex_int16_t,
    609 as flex_int16_t,
    624 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    629 as flex_int16_t,
    630 as flex_int16_t,
    0 as flex_int16_t,
    618 as flex_int16_t,
    614 as flex_int16_t,
    614 as flex_int16_t,
    623 as flex_int16_t,
    613 as flex_int16_t,
    632 as flex_int16_t,
    618 as flex_int16_t,
    616 as flex_int16_t,
    634 as flex_int16_t,
    635 as flex_int16_t,
    617 as flex_int16_t,
    619 as flex_int16_t,
    640 as flex_int16_t,
    0 as flex_int16_t,
    623 as flex_int16_t,
    632 as flex_int16_t,
    630 as flex_int16_t,
    624 as flex_int16_t,
    625 as flex_int16_t,
    0 as flex_int16_t,
    631 as flex_int16_t,
    647 as flex_int16_t,
    632 as flex_int16_t,
    654 as flex_int16_t,
    637 as flex_int16_t,
    651 as flex_int16_t,
    0 as flex_int16_t,
    651 as flex_int16_t,
    654 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    656 as flex_int16_t,
    0 as flex_int16_t,
    647 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    649 as flex_int16_t,
    650 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    659 as flex_int16_t,
    647 as flex_int16_t,
    690 as flex_int16_t,
    675 as flex_int16_t,
    655 as flex_int16_t,
    669 as flex_int16_t,
    653 as flex_int16_t,
    0 as flex_int16_t,
    651 as flex_int16_t,
    653 as flex_int16_t,
    669 as flex_int16_t,
    655 as flex_int16_t,
    676 as flex_int16_t,
    667 as flex_int16_t,
    0 as flex_int16_t,
    672 as flex_int16_t,
    661 as flex_int16_t,
    656 as flex_int16_t,
    681 as flex_int16_t,
    672 as flex_int16_t,
    671 as flex_int16_t,
    681 as flex_int16_t,
    667 as flex_int16_t,
    669 as flex_int16_t,
    670 as flex_int16_t,
    690 as flex_int16_t,
    674 as flex_int16_t,
    688 as flex_int16_t,
    691 as flex_int16_t,
    674 as flex_int16_t,
    691 as flex_int16_t,
    687 as flex_int16_t,
    746 as flex_int16_t,
    681 as flex_int16_t,
    680 as flex_int16_t,
    683 as flex_int16_t,
    0 as flex_int16_t,
    687 as flex_int16_t,
    751 as flex_int16_t,
    1308 as flex_int16_t,
    0 as flex_int16_t,
    683 as flex_int16_t,
    700 as flex_int16_t,
    688 as flex_int16_t,
    690 as flex_int16_t,
    741 as flex_int16_t,
    761 as flex_int16_t,
    709 as flex_int16_t,
    736 as flex_int16_t,
    737 as flex_int16_t,
    738 as flex_int16_t,
    766 as flex_int16_t,
    1308 as flex_int16_t,
    715 as flex_int16_t,
    744 as flex_int16_t,
    745 as flex_int16_t,
    0 as flex_int16_t,
    746 as flex_int16_t,
    706 as flex_int16_t,
    707 as flex_int16_t,
    705 as flex_int16_t,
    710 as flex_int16_t,
    711 as flex_int16_t,
    724 as flex_int16_t,
    730 as flex_int16_t,
    731 as flex_int16_t,
    727 as flex_int16_t,
    709 as flex_int16_t,
    710 as flex_int16_t,
    731 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    719 as flex_int16_t,
    0 as flex_int16_t,
    1308 as flex_int16_t,
    787 as flex_int16_t,
    790 as flex_int16_t,
    793 as flex_int16_t,
    796 as flex_int16_t,
    799 as flex_int16_t,
    801 as flex_int16_t,
    804 as flex_int16_t,
    806 as flex_int16_t,
];
static mut yy_def: [flex_int16_t; 1073] = [
    0 as flex_int16_t,
    1064 as flex_int16_t,
    1 as flex_int16_t,
    1065 as flex_int16_t,
    1065 as flex_int16_t,
    1066 as flex_int16_t,
    1066 as flex_int16_t,
    1067 as flex_int16_t,
    1067 as flex_int16_t,
    1068 as flex_int16_t,
    1068 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1069 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    25 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1064 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1071 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1069 as flex_int16_t,
    1064 as flex_int16_t,
    1069 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    25 as flex_int16_t,
    26 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1072 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1064 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1071 as flex_int16_t,
    1064 as flex_int16_t,
    1071 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1072 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1064 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1064 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1064 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1064 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1064 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1064 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    0 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
];
static mut yy_nxt: [flex_int16_t; 1386] = [
    0 as flex_int16_t,
    12 as flex_int16_t,
    13 as flex_int16_t,
    14 as flex_int16_t,
    15 as flex_int16_t,
    16 as flex_int16_t,
    17 as flex_int16_t,
    12 as flex_int16_t,
    18 as flex_int16_t,
    19 as flex_int16_t,
    12 as flex_int16_t,
    12 as flex_int16_t,
    20 as flex_int16_t,
    21 as flex_int16_t,
    22 as flex_int16_t,
    23 as flex_int16_t,
    24 as flex_int16_t,
    25 as flex_int16_t,
    26 as flex_int16_t,
    26 as flex_int16_t,
    26 as flex_int16_t,
    26 as flex_int16_t,
    26 as flex_int16_t,
    27 as flex_int16_t,
    28 as flex_int16_t,
    29 as flex_int16_t,
    30 as flex_int16_t,
    31 as flex_int16_t,
    32 as flex_int16_t,
    33 as flex_int16_t,
    30 as flex_int16_t,
    30 as flex_int16_t,
    34 as flex_int16_t,
    35 as flex_int16_t,
    36 as flex_int16_t,
    30 as flex_int16_t,
    37 as flex_int16_t,
    30 as flex_int16_t,
    38 as flex_int16_t,
    39 as flex_int16_t,
    40 as flex_int16_t,
    30 as flex_int16_t,
    41 as flex_int16_t,
    42 as flex_int16_t,
    43 as flex_int16_t,
    30 as flex_int16_t,
    44 as flex_int16_t,
    30 as flex_int16_t,
    12 as flex_int16_t,
    45 as flex_int16_t,
    30 as flex_int16_t,
    46 as flex_int16_t,
    47 as flex_int16_t,
    48 as flex_int16_t,
    49 as flex_int16_t,
    50 as flex_int16_t,
    51 as flex_int16_t,
    52 as flex_int16_t,
    30 as flex_int16_t,
    53 as flex_int16_t,
    30 as flex_int16_t,
    30 as flex_int16_t,
    54 as flex_int16_t,
    55 as flex_int16_t,
    56 as flex_int16_t,
    57 as flex_int16_t,
    58 as flex_int16_t,
    30 as flex_int16_t,
    59 as flex_int16_t,
    60 as flex_int16_t,
    61 as flex_int16_t,
    62 as flex_int16_t,
    63 as flex_int16_t,
    64 as flex_int16_t,
    30 as flex_int16_t,
    30 as flex_int16_t,
    30 as flex_int16_t,
    65 as flex_int16_t,
    68 as flex_int16_t,
    69 as flex_int16_t,
    78 as flex_int16_t,
    79 as flex_int16_t,
    78 as flex_int16_t,
    79 as flex_int16_t,
    68 as flex_int16_t,
    69 as flex_int16_t,
    73 as flex_int16_t,
    74 as flex_int16_t,
    75 as flex_int16_t,
    88 as flex_int16_t,
    76 as flex_int16_t,
    761 as flex_int16_t,
    70 as flex_int16_t,
    70 as flex_int16_t,
    70 as flex_int16_t,
    70 as flex_int16_t,
    70 as flex_int16_t,
    70 as flex_int16_t,
    70 as flex_int16_t,
    70 as flex_int16_t,
    70 as flex_int16_t,
    70 as flex_int16_t,
    70 as flex_int16_t,
    70 as flex_int16_t,
    73 as flex_int16_t,
    74 as flex_int16_t,
    75 as flex_int16_t,
    91 as flex_int16_t,
    76 as flex_int16_t,
    82 as flex_int16_t,
    83 as flex_int16_t,
    82 as flex_int16_t,
    83 as flex_int16_t,
    94 as flex_int16_t,
    239 as flex_int16_t,
    96 as flex_int16_t,
    98 as flex_int16_t,
    98 as flex_int16_t,
    98 as flex_int16_t,
    98 as flex_int16_t,
    98 as flex_int16_t,
    98 as flex_int16_t,
    92 as flex_int16_t,
    130 as flex_int16_t,
    95 as flex_int16_t,
    97 as flex_int16_t,
    102 as flex_int16_t,
    102 as flex_int16_t,
    102 as flex_int16_t,
    102 as flex_int16_t,
    102 as flex_int16_t,
    89 as flex_int16_t,
    107 as flex_int16_t,
    108 as flex_int16_t,
    110 as flex_int16_t,
    111 as flex_int16_t,
    117 as flex_int16_t,
    156 as flex_int16_t,
    125 as flex_int16_t,
    239 as flex_int16_t,
    157 as flex_int16_t,
    71 as flex_int16_t,
    131 as flex_int16_t,
    80 as flex_int16_t,
    126 as flex_int16_t,
    80 as flex_int16_t,
    118 as flex_int16_t,
    71 as flex_int16_t,
    100 as flex_int16_t,
    113 as flex_int16_t,
    101 as flex_int16_t,
    101 as flex_int16_t,
    101 as flex_int16_t,
    101 as flex_int16_t,
    101 as flex_int16_t,
    102 as flex_int16_t,
    127 as flex_int16_t,
    762 as flex_int16_t,
    114 as flex_int16_t,
    132 as flex_int16_t,
    128 as flex_int16_t,
    145 as flex_int16_t,
    115 as flex_int16_t,
    103 as flex_int16_t,
    129 as flex_int16_t,
    146 as flex_int16_t,
    139 as flex_int16_t,
    140 as flex_int16_t,
    152 as flex_int16_t,
    104 as flex_int16_t,
    141 as flex_int16_t,
    147 as flex_int16_t,
    162 as flex_int16_t,
    142 as flex_int16_t,
    149 as flex_int16_t,
    193 as flex_int16_t,
    150 as flex_int16_t,
    143 as flex_int16_t,
    105 as flex_int16_t,
    158 as flex_int16_t,
    144 as flex_int16_t,
    148 as flex_int16_t,
    153 as flex_int16_t,
    1064 as flex_int16_t,
    133 as flex_int16_t,
    154 as flex_int16_t,
    151 as flex_int16_t,
    159 as flex_int16_t,
    103 as flex_int16_t,
    164 as flex_int16_t,
    160 as flex_int16_t,
    155 as flex_int16_t,
    163 as flex_int16_t,
    165 as flex_int16_t,
    167 as flex_int16_t,
    104 as flex_int16_t,
    161 as flex_int16_t,
    134 as flex_int16_t,
    169 as flex_int16_t,
    168 as flex_int16_t,
    174 as flex_int16_t,
    176 as flex_int16_t,
    132 as flex_int16_t,
    166 as flex_int16_t,
    105 as flex_int16_t,
    763 as flex_int16_t,
    170 as flex_int16_t,
    106 as flex_int16_t,
    177 as flex_int16_t,
    178 as flex_int16_t,
    175 as flex_int16_t,
    187 as flex_int16_t,
    171 as flex_int16_t,
    201 as flex_int16_t,
    179 as flex_int16_t,
    172 as flex_int16_t,
    188 as flex_int16_t,
    88 as flex_int16_t,
    173 as flex_int16_t,
    214 as flex_int16_t,
    180 as flex_int16_t,
    189 as flex_int16_t,
    214 as flex_int16_t,
    181 as flex_int16_t,
    182 as flex_int16_t,
    190 as flex_int16_t,
    764 as flex_int16_t,
    183 as flex_int16_t,
    194 as flex_int16_t,
    239 as flex_int16_t,
    184 as flex_int16_t,
    191 as flex_int16_t,
    196 as flex_int16_t,
    196 as flex_int16_t,
    196 as flex_int16_t,
    196 as flex_int16_t,
    196 as flex_int16_t,
    196 as flex_int16_t,
    245 as flex_int16_t,
    246 as flex_int16_t,
    185 as flex_int16_t,
    232 as flex_int16_t,
    210 as flex_int16_t,
    254 as flex_int16_t,
    765 as flex_int16_t,
    214 as flex_int16_t,
    260 as flex_int16_t,
    186 as flex_int16_t,
    214 as flex_int16_t,
    255 as flex_int16_t,
    261 as flex_int16_t,
    211 as flex_int16_t,
    314 as flex_int16_t,
    268 as flex_int16_t,
    239 as flex_int16_t,
    202 as flex_int16_t,
    269 as flex_int16_t,
    233 as flex_int16_t,
    234 as flex_int16_t,
    89 as flex_int16_t,
    98 as flex_int16_t,
    98 as flex_int16_t,
    98 as flex_int16_t,
    98 as flex_int16_t,
    98 as flex_int16_t,
    98 as flex_int16_t,
    284 as flex_int16_t,
    315 as flex_int16_t,
    210 as flex_int16_t,
    251 as flex_int16_t,
    252 as flex_int16_t,
    253 as flex_int16_t,
    285 as flex_int16_t,
    206 as flex_int16_t,
    207 as flex_int16_t,
    240 as flex_int16_t,
    207 as flex_int16_t,
    211 as flex_int16_t,
    212 as flex_int16_t,
    212 as flex_int16_t,
    1064 as flex_int16_t,
    276 as flex_int16_t,
    213 as flex_int16_t,
    213 as flex_int16_t,
    213 as flex_int16_t,
    213 as flex_int16_t,
    213 as flex_int16_t,
    213 as flex_int16_t,
    277 as flex_int16_t,
    280 as flex_int16_t,
    287 as flex_int16_t,
    294 as flex_int16_t,
    288 as flex_int16_t,
    292 as flex_int16_t,
    297 as flex_int16_t,
    275 as flex_int16_t,
    306 as flex_int16_t,
    304 as flex_int16_t,
    206 as flex_int16_t,
    207 as flex_int16_t,
    766 as flex_int16_t,
    207 as flex_int16_t,
    326 as flex_int16_t,
    289 as flex_int16_t,
    239 as flex_int16_t,
    281 as flex_int16_t,
    305 as flex_int16_t,
    293 as flex_int16_t,
    307 as flex_int16_t,
    310 as flex_int16_t,
    295 as flex_int16_t,
    298 as flex_int16_t,
    308 as flex_int16_t,
    317 as flex_int16_t,
    201 as flex_int16_t,
    311 as flex_int16_t,
    318 as flex_int16_t,
    566 as flex_int16_t,
    351 as flex_int16_t,
    312 as flex_int16_t,
    207 as flex_int16_t,
    98 as flex_int16_t,
    98 as flex_int16_t,
    98 as flex_int16_t,
    98 as flex_int16_t,
    98 as flex_int16_t,
    98 as flex_int16_t,
    326 as flex_int16_t,
    326 as flex_int16_t,
    301 as flex_int16_t,
    352 as flex_int16_t,
    567 as flex_int16_t,
    344 as flex_int16_t,
    353 as flex_int16_t,
    208 as flex_int16_t,
    209 as flex_int16_t,
    345 as flex_int16_t,
    209 as flex_int16_t,
    767 as flex_int16_t,
    302 as flex_int16_t,
    196 as flex_int16_t,
    196 as flex_int16_t,
    196 as flex_int16_t,
    196 as flex_int16_t,
    196 as flex_int16_t,
    196 as flex_int16_t,
    366 as flex_int16_t,
    367 as flex_int16_t,
    373 as flex_int16_t,
    407 as flex_int16_t,
    303 as flex_int16_t,
    374 as flex_int16_t,
    353 as flex_int16_t,
    326 as flex_int16_t,
    431 as flex_int16_t,
    511 as flex_int16_t,
    202 as flex_int16_t,
    418 as flex_int16_t,
    353 as flex_int16_t,
    208 as flex_int16_t,
    209 as flex_int16_t,
    408 as flex_int16_t,
    209 as flex_int16_t,
    322 as flex_int16_t,
    322 as flex_int16_t,
    512 as flex_int16_t,
    419 as flex_int16_t,
    323 as flex_int16_t,
    323 as flex_int16_t,
    323 as flex_int16_t,
    323 as flex_int16_t,
    323 as flex_int16_t,
    323 as flex_int16_t,
    768 as flex_int16_t,
    431 as flex_int16_t,
    455 as flex_int16_t,
    769 as flex_int16_t,
    411 as flex_int16_t,
    324 as flex_int16_t,
    324 as flex_int16_t,
    431 as flex_int16_t,
    209 as flex_int16_t,
    325 as flex_int16_t,
    325 as flex_int16_t,
    325 as flex_int16_t,
    325 as flex_int16_t,
    325 as flex_int16_t,
    325 as flex_int16_t,
    213 as flex_int16_t,
    213 as flex_int16_t,
    213 as flex_int16_t,
    213 as flex_int16_t,
    213 as flex_int16_t,
    213 as flex_int16_t,
    213 as flex_int16_t,
    213 as flex_int16_t,
    213 as flex_int16_t,
    213 as flex_int16_t,
    213 as flex_int16_t,
    213 as flex_int16_t,
    431 as flex_int16_t,
    455 as flex_int16_t,
    328 as flex_int16_t,
    501 as flex_int16_t,
    455 as flex_int16_t,
    770 as flex_int16_t,
    547 as flex_int16_t,
    502 as flex_int16_t,
    327 as flex_int16_t,
    771 as flex_int16_t,
    327 as flex_int16_t,
    329 as flex_int16_t,
    323 as flex_int16_t,
    323 as flex_int16_t,
    323 as flex_int16_t,
    323 as flex_int16_t,
    323 as flex_int16_t,
    323 as flex_int16_t,
    323 as flex_int16_t,
    323 as flex_int16_t,
    323 as flex_int16_t,
    323 as flex_int16_t,
    323 as flex_int16_t,
    323 as flex_int16_t,
    435 as flex_int16_t,
    547 as flex_int16_t,
    625 as flex_int16_t,
    625 as flex_int16_t,
    328 as flex_int16_t,
    690 as flex_int16_t,
    507 as flex_int16_t,
    547 as flex_int16_t,
    207 as flex_int16_t,
    327 as flex_int16_t,
    207 as flex_int16_t,
    327 as flex_int16_t,
    436 as flex_int16_t,
    329 as flex_int16_t,
    325 as flex_int16_t,
    325 as flex_int16_t,
    325 as flex_int16_t,
    325 as flex_int16_t,
    325 as flex_int16_t,
    325 as flex_int16_t,
    325 as flex_int16_t,
    325 as flex_int16_t,
    325 as flex_int16_t,
    325 as flex_int16_t,
    325 as flex_int16_t,
    325 as flex_int16_t,
    590 as flex_int16_t,
    687 as flex_int16_t,
    625 as flex_int16_t,
    656 as flex_int16_t,
    327 as flex_int16_t,
    690 as flex_int16_t,
    690 as flex_int16_t,
    207 as flex_int16_t,
    209 as flex_int16_t,
    207 as flex_int16_t,
    209 as flex_int16_t,
    691 as flex_int16_t,
    692 as flex_int16_t,
    693 as flex_int16_t,
    750 as flex_int16_t,
    772 as flex_int16_t,
    688 as flex_int16_t,
    712 as flex_int16_t,
    713 as flex_int16_t,
    714 as flex_int16_t,
    773 as flex_int16_t,
    694 as flex_int16_t,
    774 as flex_int16_t,
    750 as flex_int16_t,
    720 as flex_int16_t,
    721 as flex_int16_t,
    722 as flex_int16_t,
    715 as flex_int16_t,
    207 as flex_int16_t,
    776 as flex_int16_t,
    777 as flex_int16_t,
    778 as flex_int16_t,
    719 as flex_int16_t,
    209 as flex_int16_t,
    723 as flex_int16_t,
    209 as flex_int16_t,
    779 as flex_int16_t,
    780 as flex_int16_t,
    781 as flex_int16_t,
    750 as flex_int16_t,
    782 as flex_int16_t,
    783 as flex_int16_t,
    784 as flex_int16_t,
    785 as flex_int16_t,
    786 as flex_int16_t,
    787 as flex_int16_t,
    788 as flex_int16_t,
    789 as flex_int16_t,
    775 as flex_int16_t,
    716 as flex_int16_t,
    790 as flex_int16_t,
    791 as flex_int16_t,
    792 as flex_int16_t,
    793 as flex_int16_t,
    209 as flex_int16_t,
    794 as flex_int16_t,
    795 as flex_int16_t,
    796 as flex_int16_t,
    797 as flex_int16_t,
    798 as flex_int16_t,
    799 as flex_int16_t,
    800 as flex_int16_t,
    801 as flex_int16_t,
    802 as flex_int16_t,
    803 as flex_int16_t,
    804 as flex_int16_t,
    805 as flex_int16_t,
    806 as flex_int16_t,
    807 as flex_int16_t,
    809 as flex_int16_t,
    810 as flex_int16_t,
    811 as flex_int16_t,
    812 as flex_int16_t,
    357 as flex_int16_t,
    813 as flex_int16_t,
    814 as flex_int16_t,
    815 as flex_int16_t,
    816 as flex_int16_t,
    817 as flex_int16_t,
    808 as flex_int16_t,
    818 as flex_int16_t,
    819 as flex_int16_t,
    820 as flex_int16_t,
    821 as flex_int16_t,
    822 as flex_int16_t,
    823 as flex_int16_t,
    824 as flex_int16_t,
    825 as flex_int16_t,
    826 as flex_int16_t,
    827 as flex_int16_t,
    828 as flex_int16_t,
    829 as flex_int16_t,
    830 as flex_int16_t,
    831 as flex_int16_t,
    832 as flex_int16_t,
    833 as flex_int16_t,
    834 as flex_int16_t,
    835 as flex_int16_t,
    836 as flex_int16_t,
    837 as flex_int16_t,
    838 as flex_int16_t,
    839 as flex_int16_t,
    840 as flex_int16_t,
    841 as flex_int16_t,
    842 as flex_int16_t,
    843 as flex_int16_t,
    845 as flex_int16_t,
    846 as flex_int16_t,
    847 as flex_int16_t,
    844 as flex_int16_t,
    848 as flex_int16_t,
    849 as flex_int16_t,
    850 as flex_int16_t,
    851 as flex_int16_t,
    852 as flex_int16_t,
    853 as flex_int16_t,
    854 as flex_int16_t,
    855 as flex_int16_t,
    856 as flex_int16_t,
    857 as flex_int16_t,
    858 as flex_int16_t,
    859 as flex_int16_t,
    860 as flex_int16_t,
    861 as flex_int16_t,
    862 as flex_int16_t,
    863 as flex_int16_t,
    864 as flex_int16_t,
    308 as flex_int16_t,
    865 as flex_int16_t,
    866 as flex_int16_t,
    867 as flex_int16_t,
    868 as flex_int16_t,
    869 as flex_int16_t,
    870 as flex_int16_t,
    871 as flex_int16_t,
    872 as flex_int16_t,
    873 as flex_int16_t,
    874 as flex_int16_t,
    875 as flex_int16_t,
    876 as flex_int16_t,
    877 as flex_int16_t,
    878 as flex_int16_t,
    879 as flex_int16_t,
    880 as flex_int16_t,
    881 as flex_int16_t,
    882 as flex_int16_t,
    883 as flex_int16_t,
    884 as flex_int16_t,
    885 as flex_int16_t,
    886 as flex_int16_t,
    887 as flex_int16_t,
    888 as flex_int16_t,
    889 as flex_int16_t,
    890 as flex_int16_t,
    891 as flex_int16_t,
    892 as flex_int16_t,
    893 as flex_int16_t,
    357 as flex_int16_t,
    894 as flex_int16_t,
    895 as flex_int16_t,
    896 as flex_int16_t,
    897 as flex_int16_t,
    898 as flex_int16_t,
    899 as flex_int16_t,
    900 as flex_int16_t,
    902 as flex_int16_t,
    903 as flex_int16_t,
    904 as flex_int16_t,
    905 as flex_int16_t,
    907 as flex_int16_t,
    908 as flex_int16_t,
    906 as flex_int16_t,
    901 as flex_int16_t,
    909 as flex_int16_t,
    910 as flex_int16_t,
    911 as flex_int16_t,
    912 as flex_int16_t,
    913 as flex_int16_t,
    914 as flex_int16_t,
    915 as flex_int16_t,
    916 as flex_int16_t,
    917 as flex_int16_t,
    918 as flex_int16_t,
    919 as flex_int16_t,
    920 as flex_int16_t,
    921 as flex_int16_t,
    922 as flex_int16_t,
    923 as flex_int16_t,
    924 as flex_int16_t,
    925 as flex_int16_t,
    926 as flex_int16_t,
    900 as flex_int16_t,
    927 as flex_int16_t,
    930 as flex_int16_t,
    931 as flex_int16_t,
    932 as flex_int16_t,
    933 as flex_int16_t,
    934 as flex_int16_t,
    935 as flex_int16_t,
    901 as flex_int16_t,
    936 as flex_int16_t,
    937 as flex_int16_t,
    938 as flex_int16_t,
    939 as flex_int16_t,
    940 as flex_int16_t,
    941 as flex_int16_t,
    942 as flex_int16_t,
    943 as flex_int16_t,
    944 as flex_int16_t,
    945 as flex_int16_t,
    946 as flex_int16_t,
    947 as flex_int16_t,
    948 as flex_int16_t,
    949 as flex_int16_t,
    950 as flex_int16_t,
    927 as flex_int16_t,
    951 as flex_int16_t,
    952 as flex_int16_t,
    953 as flex_int16_t,
    954 as flex_int16_t,
    955 as flex_int16_t,
    956 as flex_int16_t,
    957 as flex_int16_t,
    958 as flex_int16_t,
    959 as flex_int16_t,
    960 as flex_int16_t,
    961 as flex_int16_t,
    962 as flex_int16_t,
    963 as flex_int16_t,
    964 as flex_int16_t,
    965 as flex_int16_t,
    966 as flex_int16_t,
    967 as flex_int16_t,
    968 as flex_int16_t,
    969 as flex_int16_t,
    970 as flex_int16_t,
    971 as flex_int16_t,
    972 as flex_int16_t,
    973 as flex_int16_t,
    974 as flex_int16_t,
    975 as flex_int16_t,
    976 as flex_int16_t,
    977 as flex_int16_t,
    928 as flex_int16_t,
    978 as flex_int16_t,
    979 as flex_int16_t,
    980 as flex_int16_t,
    981 as flex_int16_t,
    982 as flex_int16_t,
    983 as flex_int16_t,
    984 as flex_int16_t,
    308 as flex_int16_t,
    985 as flex_int16_t,
    986 as flex_int16_t,
    987 as flex_int16_t,
    988 as flex_int16_t,
    989 as flex_int16_t,
    990 as flex_int16_t,
    929 as flex_int16_t,
    991 as flex_int16_t,
    992 as flex_int16_t,
    993 as flex_int16_t,
    994 as flex_int16_t,
    995 as flex_int16_t,
    996 as flex_int16_t,
    997 as flex_int16_t,
    928 as flex_int16_t,
    998 as flex_int16_t,
    1001 as flex_int16_t,
    1002 as flex_int16_t,
    1003 as flex_int16_t,
    1004 as flex_int16_t,
    1005 as flex_int16_t,
    1006 as flex_int16_t,
    1007 as flex_int16_t,
    1008 as flex_int16_t,
    1009 as flex_int16_t,
    1010 as flex_int16_t,
    1011 as flex_int16_t,
    1012 as flex_int16_t,
    1013 as flex_int16_t,
    929 as flex_int16_t,
    1014 as flex_int16_t,
    999 as flex_int16_t,
    1000 as flex_int16_t,
    1015 as flex_int16_t,
    1016 as flex_int16_t,
    1017 as flex_int16_t,
    1018 as flex_int16_t,
    1019 as flex_int16_t,
    1020 as flex_int16_t,
    1021 as flex_int16_t,
    1022 as flex_int16_t,
    1023 as flex_int16_t,
    1024 as flex_int16_t,
    1025 as flex_int16_t,
    1026 as flex_int16_t,
    1027 as flex_int16_t,
    1028 as flex_int16_t,
    1030 as flex_int16_t,
    1031 as flex_int16_t,
    1032 as flex_int16_t,
    1033 as flex_int16_t,
    1028 as flex_int16_t,
    1034 as flex_int16_t,
    1035 as flex_int16_t,
    1036 as flex_int16_t,
    1029 as flex_int16_t,
    1037 as flex_int16_t,
    1038 as flex_int16_t,
    1039 as flex_int16_t,
    1040 as flex_int16_t,
    1029 as flex_int16_t,
    1041 as flex_int16_t,
    1043 as flex_int16_t,
    1044 as flex_int16_t,
    1045 as flex_int16_t,
    1046 as flex_int16_t,
    1041 as flex_int16_t,
    1047 as flex_int16_t,
    1048 as flex_int16_t,
    1049 as flex_int16_t,
    1042 as flex_int16_t,
    1050 as flex_int16_t,
    1051 as flex_int16_t,
    1052 as flex_int16_t,
    1053 as flex_int16_t,
    1042 as flex_int16_t,
    1054 as flex_int16_t,
    1055 as flex_int16_t,
    1056 as flex_int16_t,
    1057 as flex_int16_t,
    1058 as flex_int16_t,
    1059 as flex_int16_t,
    1060 as flex_int16_t,
    1061 as flex_int16_t,
    1062 as flex_int16_t,
    1063 as flex_int16_t,
    67 as flex_int16_t,
    67 as flex_int16_t,
    67 as flex_int16_t,
    72 as flex_int16_t,
    72 as flex_int16_t,
    72 as flex_int16_t,
    77 as flex_int16_t,
    77 as flex_int16_t,
    77 as flex_int16_t,
    81 as flex_int16_t,
    81 as flex_int16_t,
    81 as flex_int16_t,
    87 as flex_int16_t,
    87 as flex_int16_t,
    87 as flex_int16_t,
    112 as flex_int16_t,
    112 as flex_int16_t,
    200 as flex_int16_t,
    200 as flex_int16_t,
    200 as flex_int16_t,
    215 as flex_int16_t,
    760 as flex_int16_t,
    759 as flex_int16_t,
    758 as flex_int16_t,
    757 as flex_int16_t,
    756 as flex_int16_t,
    755 as flex_int16_t,
    754 as flex_int16_t,
    753 as flex_int16_t,
    752 as flex_int16_t,
    751 as flex_int16_t,
    749 as flex_int16_t,
    748 as flex_int16_t,
    747 as flex_int16_t,
    746 as flex_int16_t,
    745 as flex_int16_t,
    744 as flex_int16_t,
    743 as flex_int16_t,
    742 as flex_int16_t,
    741 as flex_int16_t,
    740 as flex_int16_t,
    739 as flex_int16_t,
    738 as flex_int16_t,
    737 as flex_int16_t,
    736 as flex_int16_t,
    735 as flex_int16_t,
    734 as flex_int16_t,
    733 as flex_int16_t,
    732 as flex_int16_t,
    731 as flex_int16_t,
    730 as flex_int16_t,
    729 as flex_int16_t,
    728 as flex_int16_t,
    666 as flex_int16_t,
    727 as flex_int16_t,
    726 as flex_int16_t,
    725 as flex_int16_t,
    514 as flex_int16_t,
    724 as flex_int16_t,
    308 as flex_int16_t,
    718 as flex_int16_t,
    717 as flex_int16_t,
    711 as flex_int16_t,
    710 as flex_int16_t,
    709 as flex_int16_t,
    708 as flex_int16_t,
    707 as flex_int16_t,
    706 as flex_int16_t,
    275 as flex_int16_t,
    705 as flex_int16_t,
    704 as flex_int16_t,
    703 as flex_int16_t,
    702 as flex_int16_t,
    275 as flex_int16_t,
    701 as flex_int16_t,
    700 as flex_int16_t,
    699 as flex_int16_t,
    698 as flex_int16_t,
    697 as flex_int16_t,
    696 as flex_int16_t,
    695 as flex_int16_t,
    689 as flex_int16_t,
    686 as flex_int16_t,
    685 as flex_int16_t,
    684 as flex_int16_t,
    683 as flex_int16_t,
    682 as flex_int16_t,
    681 as flex_int16_t,
    680 as flex_int16_t,
    679 as flex_int16_t,
    678 as flex_int16_t,
    677 as flex_int16_t,
    676 as flex_int16_t,
    675 as flex_int16_t,
    674 as flex_int16_t,
    673 as flex_int16_t,
    672 as flex_int16_t,
    671 as flex_int16_t,
    670 as flex_int16_t,
    669 as flex_int16_t,
    668 as flex_int16_t,
    667 as flex_int16_t,
    666 as flex_int16_t,
    665 as flex_int16_t,
    514 as flex_int16_t,
    664 as flex_int16_t,
    663 as flex_int16_t,
    662 as flex_int16_t,
    661 as flex_int16_t,
    660 as flex_int16_t,
    659 as flex_int16_t,
    658 as flex_int16_t,
    657 as flex_int16_t,
    655 as flex_int16_t,
    654 as flex_int16_t,
    653 as flex_int16_t,
    652 as flex_int16_t,
    651 as flex_int16_t,
    650 as flex_int16_t,
    649 as flex_int16_t,
    648 as flex_int16_t,
    275 as flex_int16_t,
    647 as flex_int16_t,
    646 as flex_int16_t,
    645 as flex_int16_t,
    644 as flex_int16_t,
    643 as flex_int16_t,
    642 as flex_int16_t,
    275 as flex_int16_t,
    641 as flex_int16_t,
    640 as flex_int16_t,
    639 as flex_int16_t,
    638 as flex_int16_t,
    637 as flex_int16_t,
    636 as flex_int16_t,
    635 as flex_int16_t,
    634 as flex_int16_t,
    633 as flex_int16_t,
    632 as flex_int16_t,
    631 as flex_int16_t,
    630 as flex_int16_t,
    629 as flex_int16_t,
    628 as flex_int16_t,
    627 as flex_int16_t,
    626 as flex_int16_t,
    624 as flex_int16_t,
    623 as flex_int16_t,
    622 as flex_int16_t,
    621 as flex_int16_t,
    620 as flex_int16_t,
    619 as flex_int16_t,
    618 as flex_int16_t,
    617 as flex_int16_t,
    616 as flex_int16_t,
    615 as flex_int16_t,
    614 as flex_int16_t,
    613 as flex_int16_t,
    612 as flex_int16_t,
    611 as flex_int16_t,
    610 as flex_int16_t,
    609 as flex_int16_t,
    608 as flex_int16_t,
    607 as flex_int16_t,
    606 as flex_int16_t,
    605 as flex_int16_t,
    604 as flex_int16_t,
    603 as flex_int16_t,
    602 as flex_int16_t,
    601 as flex_int16_t,
    600 as flex_int16_t,
    599 as flex_int16_t,
    598 as flex_int16_t,
    597 as flex_int16_t,
    596 as flex_int16_t,
    595 as flex_int16_t,
    594 as flex_int16_t,
    593 as flex_int16_t,
    592 as flex_int16_t,
    591 as flex_int16_t,
    589 as flex_int16_t,
    588 as flex_int16_t,
    587 as flex_int16_t,
    586 as flex_int16_t,
    585 as flex_int16_t,
    584 as flex_int16_t,
    308 as flex_int16_t,
    308 as flex_int16_t,
    583 as flex_int16_t,
    582 as flex_int16_t,
    581 as flex_int16_t,
    580 as flex_int16_t,
    579 as flex_int16_t,
    578 as flex_int16_t,
    275 as flex_int16_t,
    577 as flex_int16_t,
    576 as flex_int16_t,
    575 as flex_int16_t,
    574 as flex_int16_t,
    573 as flex_int16_t,
    572 as flex_int16_t,
    571 as flex_int16_t,
    570 as flex_int16_t,
    569 as flex_int16_t,
    568 as flex_int16_t,
    565 as flex_int16_t,
    564 as flex_int16_t,
    563 as flex_int16_t,
    275 as flex_int16_t,
    562 as flex_int16_t,
    561 as flex_int16_t,
    560 as flex_int16_t,
    559 as flex_int16_t,
    558 as flex_int16_t,
    357 as flex_int16_t,
    557 as flex_int16_t,
    556 as flex_int16_t,
    555 as flex_int16_t,
    554 as flex_int16_t,
    553 as flex_int16_t,
    552 as flex_int16_t,
    551 as flex_int16_t,
    550 as flex_int16_t,
    549 as flex_int16_t,
    548 as flex_int16_t,
    546 as flex_int16_t,
    545 as flex_int16_t,
    544 as flex_int16_t,
    543 as flex_int16_t,
    542 as flex_int16_t,
    541 as flex_int16_t,
    540 as flex_int16_t,
    539 as flex_int16_t,
    538 as flex_int16_t,
    537 as flex_int16_t,
    536 as flex_int16_t,
    535 as flex_int16_t,
    534 as flex_int16_t,
    533 as flex_int16_t,
    532 as flex_int16_t,
    531 as flex_int16_t,
    530 as flex_int16_t,
    529 as flex_int16_t,
    528 as flex_int16_t,
    527 as flex_int16_t,
    526 as flex_int16_t,
    525 as flex_int16_t,
    524 as flex_int16_t,
    523 as flex_int16_t,
    522 as flex_int16_t,
    521 as flex_int16_t,
    520 as flex_int16_t,
    519 as flex_int16_t,
    518 as flex_int16_t,
    517 as flex_int16_t,
    514 as flex_int16_t,
    516 as flex_int16_t,
    515 as flex_int16_t,
    514 as flex_int16_t,
    513 as flex_int16_t,
    510 as flex_int16_t,
    308 as flex_int16_t,
    509 as flex_int16_t,
    508 as flex_int16_t,
    506 as flex_int16_t,
    505 as flex_int16_t,
    504 as flex_int16_t,
    503 as flex_int16_t,
    500 as flex_int16_t,
    499 as flex_int16_t,
    498 as flex_int16_t,
    308 as flex_int16_t,
    497 as flex_int16_t,
    496 as flex_int16_t,
    495 as flex_int16_t,
    494 as flex_int16_t,
    493 as flex_int16_t,
    492 as flex_int16_t,
    491 as flex_int16_t,
    490 as flex_int16_t,
    489 as flex_int16_t,
    488 as flex_int16_t,
    487 as flex_int16_t,
    486 as flex_int16_t,
    485 as flex_int16_t,
    484 as flex_int16_t,
    483 as flex_int16_t,
    482 as flex_int16_t,
    481 as flex_int16_t,
    480 as flex_int16_t,
    479 as flex_int16_t,
    478 as flex_int16_t,
    477 as flex_int16_t,
    476 as flex_int16_t,
    475 as flex_int16_t,
    474 as flex_int16_t,
    473 as flex_int16_t,
    472 as flex_int16_t,
    471 as flex_int16_t,
    470 as flex_int16_t,
    469 as flex_int16_t,
    468 as flex_int16_t,
    467 as flex_int16_t,
    466 as flex_int16_t,
    465 as flex_int16_t,
    464 as flex_int16_t,
    463 as flex_int16_t,
    462 as flex_int16_t,
    357 as flex_int16_t,
    461 as flex_int16_t,
    460 as flex_int16_t,
    357 as flex_int16_t,
    459 as flex_int16_t,
    458 as flex_int16_t,
    457 as flex_int16_t,
    456 as flex_int16_t,
    454 as flex_int16_t,
    453 as flex_int16_t,
    452 as flex_int16_t,
    451 as flex_int16_t,
    450 as flex_int16_t,
    449 as flex_int16_t,
    448 as flex_int16_t,
    447 as flex_int16_t,
    446 as flex_int16_t,
    445 as flex_int16_t,
    444 as flex_int16_t,
    443 as flex_int16_t,
    442 as flex_int16_t,
    441 as flex_int16_t,
    440 as flex_int16_t,
    439 as flex_int16_t,
    438 as flex_int16_t,
    437 as flex_int16_t,
    434 as flex_int16_t,
    433 as flex_int16_t,
    432 as flex_int16_t,
    430 as flex_int16_t,
    429 as flex_int16_t,
    428 as flex_int16_t,
    427 as flex_int16_t,
    426 as flex_int16_t,
    425 as flex_int16_t,
    424 as flex_int16_t,
    423 as flex_int16_t,
    422 as flex_int16_t,
    421 as flex_int16_t,
    420 as flex_int16_t,
    417 as flex_int16_t,
    416 as flex_int16_t,
    415 as flex_int16_t,
    414 as flex_int16_t,
    308 as flex_int16_t,
    413 as flex_int16_t,
    412 as flex_int16_t,
    410 as flex_int16_t,
    409 as flex_int16_t,
    406 as flex_int16_t,
    405 as flex_int16_t,
    404 as flex_int16_t,
    403 as flex_int16_t,
    402 as flex_int16_t,
    401 as flex_int16_t,
    400 as flex_int16_t,
    399 as flex_int16_t,
    398 as flex_int16_t,
    397 as flex_int16_t,
    396 as flex_int16_t,
    395 as flex_int16_t,
    394 as flex_int16_t,
    393 as flex_int16_t,
    392 as flex_int16_t,
    391 as flex_int16_t,
    390 as flex_int16_t,
    389 as flex_int16_t,
    388 as flex_int16_t,
    387 as flex_int16_t,
    386 as flex_int16_t,
    385 as flex_int16_t,
    384 as flex_int16_t,
    383 as flex_int16_t,
    275 as flex_int16_t,
    382 as flex_int16_t,
    381 as flex_int16_t,
    380 as flex_int16_t,
    379 as flex_int16_t,
    275 as flex_int16_t,
    378 as flex_int16_t,
    377 as flex_int16_t,
    376 as flex_int16_t,
    375 as flex_int16_t,
    357 as flex_int16_t,
    372 as flex_int16_t,
    371 as flex_int16_t,
    370 as flex_int16_t,
    369 as flex_int16_t,
    368 as flex_int16_t,
    365 as flex_int16_t,
    364 as flex_int16_t,
    363 as flex_int16_t,
    357 as flex_int16_t,
    362 as flex_int16_t,
    361 as flex_int16_t,
    360 as flex_int16_t,
    359 as flex_int16_t,
    358 as flex_int16_t,
    357 as flex_int16_t,
    356 as flex_int16_t,
    355 as flex_int16_t,
    354 as flex_int16_t,
    350 as flex_int16_t,
    349 as flex_int16_t,
    348 as flex_int16_t,
    347 as flex_int16_t,
    346 as flex_int16_t,
    343 as flex_int16_t,
    342 as flex_int16_t,
    341 as flex_int16_t,
    340 as flex_int16_t,
    339 as flex_int16_t,
    338 as flex_int16_t,
    337 as flex_int16_t,
    336 as flex_int16_t,
    335 as flex_int16_t,
    334 as flex_int16_t,
    333 as flex_int16_t,
    332 as flex_int16_t,
    331 as flex_int16_t,
    330 as flex_int16_t,
    321 as flex_int16_t,
    1064 as flex_int16_t,
    198 as flex_int16_t,
    320 as flex_int16_t,
    319 as flex_int16_t,
    316 as flex_int16_t,
    313 as flex_int16_t,
    309 as flex_int16_t,
    300 as flex_int16_t,
    299 as flex_int16_t,
    296 as flex_int16_t,
    291 as flex_int16_t,
    290 as flex_int16_t,
    286 as flex_int16_t,
    283 as flex_int16_t,
    282 as flex_int16_t,
    279 as flex_int16_t,
    278 as flex_int16_t,
    275 as flex_int16_t,
    274 as flex_int16_t,
    273 as flex_int16_t,
    272 as flex_int16_t,
    271 as flex_int16_t,
    270 as flex_int16_t,
    267 as flex_int16_t,
    266 as flex_int16_t,
    265 as flex_int16_t,
    264 as flex_int16_t,
    263 as flex_int16_t,
    262 as flex_int16_t,
    259 as flex_int16_t,
    258 as flex_int16_t,
    257 as flex_int16_t,
    256 as flex_int16_t,
    250 as flex_int16_t,
    249 as flex_int16_t,
    248 as flex_int16_t,
    247 as flex_int16_t,
    244 as flex_int16_t,
    243 as flex_int16_t,
    242 as flex_int16_t,
    241 as flex_int16_t,
    238 as flex_int16_t,
    237 as flex_int16_t,
    236 as flex_int16_t,
    235 as flex_int16_t,
    231 as flex_int16_t,
    230 as flex_int16_t,
    229 as flex_int16_t,
    228 as flex_int16_t,
    227 as flex_int16_t,
    226 as flex_int16_t,
    225 as flex_int16_t,
    224 as flex_int16_t,
    223 as flex_int16_t,
    222 as flex_int16_t,
    221 as flex_int16_t,
    220 as flex_int16_t,
    219 as flex_int16_t,
    218 as flex_int16_t,
    217 as flex_int16_t,
    216 as flex_int16_t,
    1064 as flex_int16_t,
    84 as flex_int16_t,
    205 as flex_int16_t,
    204 as flex_int16_t,
    203 as flex_int16_t,
    199 as flex_int16_t,
    198 as flex_int16_t,
    197 as flex_int16_t,
    195 as flex_int16_t,
    192 as flex_int16_t,
    138 as flex_int16_t,
    137 as flex_int16_t,
    136 as flex_int16_t,
    135 as flex_int16_t,
    124 as flex_int16_t,
    123 as flex_int16_t,
    122 as flex_int16_t,
    121 as flex_int16_t,
    120 as flex_int16_t,
    119 as flex_int16_t,
    116 as flex_int16_t,
    109 as flex_int16_t,
    99 as flex_int16_t,
    93 as flex_int16_t,
    90 as flex_int16_t,
    86 as flex_int16_t,
    85 as flex_int16_t,
    84 as flex_int16_t,
    1064 as flex_int16_t,
    66 as flex_int16_t,
    11 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
];
static mut yy_chk: [flex_int16_t; 1386] = [
    0 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    1 as flex_int16_t,
    3 as flex_int16_t,
    3 as flex_int16_t,
    7 as flex_int16_t,
    7 as flex_int16_t,
    8 as flex_int16_t,
    8 as flex_int16_t,
    4 as flex_int16_t,
    4 as flex_int16_t,
    5 as flex_int16_t,
    5 as flex_int16_t,
    5 as flex_int16_t,
    17 as flex_int16_t,
    5 as flex_int16_t,
    703 as flex_int16_t,
    3 as flex_int16_t,
    3 as flex_int16_t,
    3 as flex_int16_t,
    3 as flex_int16_t,
    3 as flex_int16_t,
    3 as flex_int16_t,
    4 as flex_int16_t,
    4 as flex_int16_t,
    4 as flex_int16_t,
    4 as flex_int16_t,
    4 as flex_int16_t,
    4 as flex_int16_t,
    6 as flex_int16_t,
    6 as flex_int16_t,
    6 as flex_int16_t,
    19 as flex_int16_t,
    6 as flex_int16_t,
    9 as flex_int16_t,
    9 as flex_int16_t,
    10 as flex_int16_t,
    10 as flex_int16_t,
    21 as flex_int16_t,
    132 as flex_int16_t,
    22 as flex_int16_t,
    23 as flex_int16_t,
    23 as flex_int16_t,
    23 as flex_int16_t,
    23 as flex_int16_t,
    23 as flex_int16_t,
    23 as flex_int16_t,
    19 as flex_int16_t,
    42 as flex_int16_t,
    21 as flex_int16_t,
    22 as flex_int16_t,
    26 as flex_int16_t,
    26 as flex_int16_t,
    26 as flex_int16_t,
    26 as flex_int16_t,
    26 as flex_int16_t,
    17 as flex_int16_t,
    27 as flex_int16_t,
    27 as flex_int16_t,
    29 as flex_int16_t,
    29 as flex_int16_t,
    33 as flex_int16_t,
    52 as flex_int16_t,
    40 as flex_int16_t,
    132 as flex_int16_t,
    52 as flex_int16_t,
    3 as flex_int16_t,
    42 as flex_int16_t,
    7 as flex_int16_t,
    40 as flex_int16_t,
    8 as flex_int16_t,
    33 as flex_int16_t,
    4 as flex_int16_t,
    25 as flex_int16_t,
    31 as flex_int16_t,
    25 as flex_int16_t,
    25 as flex_int16_t,
    25 as flex_int16_t,
    25 as flex_int16_t,
    25 as flex_int16_t,
    25 as flex_int16_t,
    41 as flex_int16_t,
    704 as flex_int16_t,
    31 as flex_int16_t,
    43 as flex_int16_t,
    41 as flex_int16_t,
    49 as flex_int16_t,
    31 as flex_int16_t,
    25 as flex_int16_t,
    41 as flex_int16_t,
    49 as flex_int16_t,
    48 as flex_int16_t,
    48 as flex_int16_t,
    51 as flex_int16_t,
    25 as flex_int16_t,
    48 as flex_int16_t,
    49 as flex_int16_t,
    55 as flex_int16_t,
    48 as flex_int16_t,
    50 as flex_int16_t,
    65 as flex_int16_t,
    50 as flex_int16_t,
    48 as flex_int16_t,
    25 as flex_int16_t,
    53 as flex_int16_t,
    48 as flex_int16_t,
    49 as flex_int16_t,
    51 as flex_int16_t,
    26 as flex_int16_t,
    43 as flex_int16_t,
    51 as flex_int16_t,
    50 as flex_int16_t,
    53 as flex_int16_t,
    25 as flex_int16_t,
    56 as flex_int16_t,
    54 as flex_int16_t,
    51 as flex_int16_t,
    55 as flex_int16_t,
    56 as flex_int16_t,
    57 as flex_int16_t,
    25 as flex_int16_t,
    54 as flex_int16_t,
    43 as flex_int16_t,
    58 as flex_int16_t,
    57 as flex_int16_t,
    59 as flex_int16_t,
    60 as flex_int16_t,
    61 as flex_int16_t,
    56 as flex_int16_t,
    25 as flex_int16_t,
    705 as flex_int16_t,
    58 as flex_int16_t,
    25 as flex_int16_t,
    60 as flex_int16_t,
    60 as flex_int16_t,
    59 as flex_int16_t,
    62 as flex_int16_t,
    58 as flex_int16_t,
    76 as flex_int16_t,
    60 as flex_int16_t,
    58 as flex_int16_t,
    62 as flex_int16_t,
    87 as flex_int16_t,
    58 as flex_int16_t,
    104 as flex_int16_t,
    60 as flex_int16_t,
    63 as flex_int16_t,
    105 as flex_int16_t,
    60 as flex_int16_t,
    61 as flex_int16_t,
    63 as flex_int16_t,
    706 as flex_int16_t,
    61 as flex_int16_t,
    65 as flex_int16_t,
    133 as flex_int16_t,
    61 as flex_int16_t,
    63 as flex_int16_t,
    70 as flex_int16_t,
    70 as flex_int16_t,
    70 as flex_int16_t,
    70 as flex_int16_t,
    70 as flex_int16_t,
    70 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    61 as flex_int16_t,
    127 as flex_int16_t,
    101 as flex_int16_t,
    145 as flex_int16_t,
    707 as flex_int16_t,
    104 as flex_int16_t,
    151 as flex_int16_t,
    61 as flex_int16_t,
    105 as flex_int16_t,
    145 as flex_int16_t,
    151 as flex_int16_t,
    101 as flex_int16_t,
    189 as flex_int16_t,
    159 as flex_int16_t,
    133 as flex_int16_t,
    76 as flex_int16_t,
    159 as flex_int16_t,
    127 as flex_int16_t,
    127 as flex_int16_t,
    87 as flex_int16_t,
    98 as flex_int16_t,
    98 as flex_int16_t,
    98 as flex_int16_t,
    98 as flex_int16_t,
    98 as flex_int16_t,
    98 as flex_int16_t,
    172 as flex_int16_t,
    189 as flex_int16_t,
    101 as flex_int16_t,
    144 as flex_int16_t,
    144 as flex_int16_t,
    144 as flex_int16_t,
    172 as flex_int16_t,
    98 as flex_int16_t,
    98 as flex_int16_t,
    133 as flex_int16_t,
    98 as flex_int16_t,
    101 as flex_int16_t,
    103 as flex_int16_t,
    103 as flex_int16_t,
    101 as flex_int16_t,
    166 as flex_int16_t,
    103 as flex_int16_t,
    103 as flex_int16_t,
    103 as flex_int16_t,
    103 as flex_int16_t,
    103 as flex_int16_t,
    103 as flex_int16_t,
    166 as flex_int16_t,
    169 as flex_int16_t,
    174 as flex_int16_t,
    178 as flex_int16_t,
    174 as flex_int16_t,
    177 as flex_int16_t,
    180 as flex_int16_t,
    708 as flex_int16_t,
    185 as flex_int16_t,
    184 as flex_int16_t,
    98 as flex_int16_t,
    98 as flex_int16_t,
    710 as flex_int16_t,
    98 as flex_int16_t,
    210 as flex_int16_t,
    174 as flex_int16_t,
    183 as flex_int16_t,
    169 as flex_int16_t,
    184 as flex_int16_t,
    177 as flex_int16_t,
    185 as flex_int16_t,
    187 as flex_int16_t,
    178 as flex_int16_t,
    180 as flex_int16_t,
    185 as flex_int16_t,
    191 as flex_int16_t,
    200 as flex_int16_t,
    187 as flex_int16_t,
    191 as flex_int16_t,
    479 as flex_int16_t,
    238 as flex_int16_t,
    187 as flex_int16_t,
    98 as flex_int16_t,
    100 as flex_int16_t,
    100 as flex_int16_t,
    100 as flex_int16_t,
    100 as flex_int16_t,
    100 as flex_int16_t,
    100 as flex_int16_t,
    211 as flex_int16_t,
    210 as flex_int16_t,
    183 as flex_int16_t,
    238 as flex_int16_t,
    479 as flex_int16_t,
    232 as flex_int16_t,
    239 as flex_int16_t,
    100 as flex_int16_t,
    100 as flex_int16_t,
    232 as flex_int16_t,
    100 as flex_int16_t,
    711 as flex_int16_t,
    183 as flex_int16_t,
    196 as flex_int16_t,
    196 as flex_int16_t,
    196 as flex_int16_t,
    196 as flex_int16_t,
    196 as flex_int16_t,
    196 as flex_int16_t,
    253 as flex_int16_t,
    253 as flex_int16_t,
    260 as flex_int16_t,
    298 as flex_int16_t,
    183 as flex_int16_t,
    260 as flex_int16_t,
    301 as flex_int16_t,
    211 as flex_int16_t,
    328 as flex_int16_t,
    417 as flex_int16_t,
    200 as flex_int16_t,
    310 as flex_int16_t,
    239 as flex_int16_t,
    100 as flex_int16_t,
    100 as flex_int16_t,
    298 as flex_int16_t,
    100 as flex_int16_t,
    206 as flex_int16_t,
    206 as flex_int16_t,
    417 as flex_int16_t,
    310 as flex_int16_t,
    206 as flex_int16_t,
    206 as flex_int16_t,
    206 as flex_int16_t,
    206 as flex_int16_t,
    206 as flex_int16_t,
    206 as flex_int16_t,
    712 as flex_int16_t,
    329 as flex_int16_t,
    353 as flex_int16_t,
    713 as flex_int16_t,
    301 as flex_int16_t,
    208 as flex_int16_t,
    208 as flex_int16_t,
    328 as flex_int16_t,
    100 as flex_int16_t,
    208 as flex_int16_t,
    208 as flex_int16_t,
    208 as flex_int16_t,
    208 as flex_int16_t,
    208 as flex_int16_t,
    208 as flex_int16_t,
    212 as flex_int16_t,
    212 as flex_int16_t,
    212 as flex_int16_t,
    212 as flex_int16_t,
    212 as flex_int16_t,
    212 as flex_int16_t,
    213 as flex_int16_t,
    213 as flex_int16_t,
    213 as flex_int16_t,
    213 as flex_int16_t,
    213 as flex_int16_t,
    213 as flex_int16_t,
    329 as flex_int16_t,
    353 as flex_int16_t,
    215 as flex_int16_t,
    406 as flex_int16_t,
    411 as flex_int16_t,
    714 as flex_int16_t,
    455 as flex_int16_t,
    406 as flex_int16_t,
    213 as flex_int16_t,
    715 as flex_int16_t,
    213 as flex_int16_t,
    215 as flex_int16_t,
    322 as flex_int16_t,
    322 as flex_int16_t,
    322 as flex_int16_t,
    322 as flex_int16_t,
    322 as flex_int16_t,
    322 as flex_int16_t,
    323 as flex_int16_t,
    323 as flex_int16_t,
    323 as flex_int16_t,
    323 as flex_int16_t,
    323 as flex_int16_t,
    323 as flex_int16_t,
    333 as flex_int16_t,
    507 as flex_int16_t,
    547 as flex_int16_t,
    590 as flex_int16_t,
    215 as flex_int16_t,
    625 as flex_int16_t,
    411 as flex_int16_t,
    455 as flex_int16_t,
    323 as flex_int16_t,
    213 as flex_int16_t,
    323 as flex_int16_t,
    213 as flex_int16_t,
    333 as flex_int16_t,
    215 as flex_int16_t,
    324 as flex_int16_t,
    324 as flex_int16_t,
    324 as flex_int16_t,
    324 as flex_int16_t,
    324 as flex_int16_t,
    324 as flex_int16_t,
    325 as flex_int16_t,
    325 as flex_int16_t,
    325 as flex_int16_t,
    325 as flex_int16_t,
    325 as flex_int16_t,
    325 as flex_int16_t,
    507 as flex_int16_t,
    623 as flex_int16_t,
    547 as flex_int16_t,
    590 as flex_int16_t,
    213 as flex_int16_t,
    625 as flex_int16_t,
    656 as flex_int16_t,
    323 as flex_int16_t,
    325 as flex_int16_t,
    323 as flex_int16_t,
    325 as flex_int16_t,
    626 as flex_int16_t,
    626 as flex_int16_t,
    626 as flex_int16_t,
    690 as flex_int16_t,
    716 as flex_int16_t,
    623 as flex_int16_t,
    652 as flex_int16_t,
    652 as flex_int16_t,
    652 as flex_int16_t,
    717 as flex_int16_t,
    626 as flex_int16_t,
    718 as flex_int16_t,
    719 as flex_int16_t,
    658 as flex_int16_t,
    658 as flex_int16_t,
    658 as flex_int16_t,
    652 as flex_int16_t,
    323 as flex_int16_t,
    720 as flex_int16_t,
    721 as flex_int16_t,
    722 as flex_int16_t,
    656 as flex_int16_t,
    325 as flex_int16_t,
    658 as flex_int16_t,
    325 as flex_int16_t,
    723 as flex_int16_t,
    724 as flex_int16_t,
    726 as flex_int16_t,
    690 as flex_int16_t,
    728 as flex_int16_t,
    729 as flex_int16_t,
    730 as flex_int16_t,
    731 as flex_int16_t,
    732 as flex_int16_t,
    733 as flex_int16_t,
    734 as flex_int16_t,
    735 as flex_int16_t,
    719 as flex_int16_t,
    652 as flex_int16_t,
    736 as flex_int16_t,
    737 as flex_int16_t,
    738 as flex_int16_t,
    739 as flex_int16_t,
    325 as flex_int16_t,
    740 as flex_int16_t,
    741 as flex_int16_t,
    742 as flex_int16_t,
    743 as flex_int16_t,
    744 as flex_int16_t,
    744 as flex_int16_t,
    744 as flex_int16_t,
    745 as flex_int16_t,
    746 as flex_int16_t,
    747 as flex_int16_t,
    748 as flex_int16_t,
    749 as flex_int16_t,
    751 as flex_int16_t,
    752 as flex_int16_t,
    754 as flex_int16_t,
    755 as flex_int16_t,
    756 as flex_int16_t,
    757 as flex_int16_t,
    758 as flex_int16_t,
    759 as flex_int16_t,
    760 as flex_int16_t,
    762 as flex_int16_t,
    763 as flex_int16_t,
    764 as flex_int16_t,
    752 as flex_int16_t,
    765 as flex_int16_t,
    766 as flex_int16_t,
    771 as flex_int16_t,
    772 as flex_int16_t,
    773 as flex_int16_t,
    774 as flex_int16_t,
    775 as flex_int16_t,
    779 as flex_int16_t,
    780 as flex_int16_t,
    781 as flex_int16_t,
    782 as flex_int16_t,
    784 as flex_int16_t,
    785 as flex_int16_t,
    786 as flex_int16_t,
    787 as flex_int16_t,
    788 as flex_int16_t,
    789 as flex_int16_t,
    793 as flex_int16_t,
    794 as flex_int16_t,
    795 as flex_int16_t,
    796 as flex_int16_t,
    797 as flex_int16_t,
    798 as flex_int16_t,
    799 as flex_int16_t,
    800 as flex_int16_t,
    801 as flex_int16_t,
    802 as flex_int16_t,
    803 as flex_int16_t,
    804 as flex_int16_t,
    801 as flex_int16_t,
    805 as flex_int16_t,
    806 as flex_int16_t,
    807 as flex_int16_t,
    808 as flex_int16_t,
    809 as flex_int16_t,
    810 as flex_int16_t,
    811 as flex_int16_t,
    812 as flex_int16_t,
    813 as flex_int16_t,
    814 as flex_int16_t,
    815 as flex_int16_t,
    816 as flex_int16_t,
    818 as flex_int16_t,
    819 as flex_int16_t,
    820 as flex_int16_t,
    821 as flex_int16_t,
    822 as flex_int16_t,
    823 as flex_int16_t,
    824 as flex_int16_t,
    824 as flex_int16_t,
    825 as flex_int16_t,
    826 as flex_int16_t,
    827 as flex_int16_t,
    828 as flex_int16_t,
    829 as flex_int16_t,
    830 as flex_int16_t,
    831 as flex_int16_t,
    832 as flex_int16_t,
    833 as flex_int16_t,
    834 as flex_int16_t,
    838 as flex_int16_t,
    839 as flex_int16_t,
    840 as flex_int16_t,
    841 as flex_int16_t,
    843 as flex_int16_t,
    844 as flex_int16_t,
    845 as flex_int16_t,
    846 as flex_int16_t,
    847 as flex_int16_t,
    848 as flex_int16_t,
    849 as flex_int16_t,
    850 as flex_int16_t,
    851 as flex_int16_t,
    852 as flex_int16_t,
    853 as flex_int16_t,
    854 as flex_int16_t,
    855 as flex_int16_t,
    856 as flex_int16_t,
    858 as flex_int16_t,
    859 as flex_int16_t,
    861 as flex_int16_t,
    863 as flex_int16_t,
    864 as flex_int16_t,
    869 as flex_int16_t,
    870 as flex_int16_t,
    871 as flex_int16_t,
    872 as flex_int16_t,
    873 as flex_int16_t,
    874 as flex_int16_t,
    876 as flex_int16_t,
    877 as flex_int16_t,
    874 as flex_int16_t,
    870 as flex_int16_t,
    878 as flex_int16_t,
    879 as flex_int16_t,
    880 as flex_int16_t,
    881 as flex_int16_t,
    882 as flex_int16_t,
    883 as flex_int16_t,
    884 as flex_int16_t,
    886 as flex_int16_t,
    887 as flex_int16_t,
    888 as flex_int16_t,
    889 as flex_int16_t,
    890 as flex_int16_t,
    891 as flex_int16_t,
    894 as flex_int16_t,
    895 as flex_int16_t,
    896 as flex_int16_t,
    897 as flex_int16_t,
    898 as flex_int16_t,
    900 as flex_int16_t,
    901 as flex_int16_t,
    902 as flex_int16_t,
    905 as flex_int16_t,
    906 as flex_int16_t,
    907 as flex_int16_t,
    908 as flex_int16_t,
    909 as flex_int16_t,
    900 as flex_int16_t,
    910 as flex_int16_t,
    911 as flex_int16_t,
    912 as flex_int16_t,
    913 as flex_int16_t,
    914 as flex_int16_t,
    915 as flex_int16_t,
    916 as flex_int16_t,
    917 as flex_int16_t,
    918 as flex_int16_t,
    919 as flex_int16_t,
    920 as flex_int16_t,
    921 as flex_int16_t,
    922 as flex_int16_t,
    924 as flex_int16_t,
    926 as flex_int16_t,
    927 as flex_int16_t,
    928 as flex_int16_t,
    929 as flex_int16_t,
    930 as flex_int16_t,
    931 as flex_int16_t,
    932 as flex_int16_t,
    934 as flex_int16_t,
    935 as flex_int16_t,
    936 as flex_int16_t,
    937 as flex_int16_t,
    938 as flex_int16_t,
    939 as flex_int16_t,
    940 as flex_int16_t,
    941 as flex_int16_t,
    942 as flex_int16_t,
    945 as flex_int16_t,
    946 as flex_int16_t,
    948 as flex_int16_t,
    949 as flex_int16_t,
    950 as flex_int16_t,
    951 as flex_int16_t,
    952 as flex_int16_t,
    953 as flex_int16_t,
    954 as flex_int16_t,
    955 as flex_int16_t,
    956 as flex_int16_t,
    957 as flex_int16_t,
    958 as flex_int16_t,
    901 as flex_int16_t,
    959 as flex_int16_t,
    960 as flex_int16_t,
    962 as flex_int16_t,
    963 as flex_int16_t,
    964 as flex_int16_t,
    965 as flex_int16_t,
    966 as flex_int16_t,
    968 as flex_int16_t,
    969 as flex_int16_t,
    970 as flex_int16_t,
    971 as flex_int16_t,
    972 as flex_int16_t,
    973 as flex_int16_t,
    975 as flex_int16_t,
    901 as flex_int16_t,
    976 as flex_int16_t,
    979 as flex_int16_t,
    981 as flex_int16_t,
    986 as flex_int16_t,
    987 as flex_int16_t,
    990 as flex_int16_t,
    991 as flex_int16_t,
    927 as flex_int16_t,
    992 as flex_int16_t,
    993 as flex_int16_t,
    994 as flex_int16_t,
    995 as flex_int16_t,
    996 as flex_int16_t,
    998 as flex_int16_t,
    999 as flex_int16_t,
    1000 as flex_int16_t,
    1001 as flex_int16_t,
    1002 as flex_int16_t,
    1003 as flex_int16_t,
    1005 as flex_int16_t,
    1006 as flex_int16_t,
    1007 as flex_int16_t,
    927 as flex_int16_t,
    1008 as flex_int16_t,
    992 as flex_int16_t,
    992 as flex_int16_t,
    1009 as flex_int16_t,
    1010 as flex_int16_t,
    1011 as flex_int16_t,
    1012 as flex_int16_t,
    1013 as flex_int16_t,
    1014 as flex_int16_t,
    1015 as flex_int16_t,
    1016 as flex_int16_t,
    1017 as flex_int16_t,
    1018 as flex_int16_t,
    1019 as flex_int16_t,
    1020 as flex_int16_t,
    1021 as flex_int16_t,
    1022 as flex_int16_t,
    1023 as flex_int16_t,
    1024 as flex_int16_t,
    1025 as flex_int16_t,
    1027 as flex_int16_t,
    1028 as flex_int16_t,
    1031 as flex_int16_t,
    1032 as flex_int16_t,
    1033 as flex_int16_t,
    1022 as flex_int16_t,
    1034 as flex_int16_t,
    1035 as flex_int16_t,
    1035 as flex_int16_t,
    1035 as flex_int16_t,
    1028 as flex_int16_t,
    1036 as flex_int16_t,
    1037 as flex_int16_t,
    1038 as flex_int16_t,
    1039 as flex_int16_t,
    1040 as flex_int16_t,
    1041 as flex_int16_t,
    1043 as flex_int16_t,
    1044 as flex_int16_t,
    1045 as flex_int16_t,
    1036 as flex_int16_t,
    1047 as flex_int16_t,
    1048 as flex_int16_t,
    1049 as flex_int16_t,
    1050 as flex_int16_t,
    1041 as flex_int16_t,
    1051 as flex_int16_t,
    1052 as flex_int16_t,
    1053 as flex_int16_t,
    1054 as flex_int16_t,
    1055 as flex_int16_t,
    1056 as flex_int16_t,
    1057 as flex_int16_t,
    1058 as flex_int16_t,
    1059 as flex_int16_t,
    1062 as flex_int16_t,
    1065 as flex_int16_t,
    1065 as flex_int16_t,
    1065 as flex_int16_t,
    1066 as flex_int16_t,
    1066 as flex_int16_t,
    1066 as flex_int16_t,
    1067 as flex_int16_t,
    1067 as flex_int16_t,
    1067 as flex_int16_t,
    1068 as flex_int16_t,
    1068 as flex_int16_t,
    1068 as flex_int16_t,
    1069 as flex_int16_t,
    1069 as flex_int16_t,
    1069 as flex_int16_t,
    1070 as flex_int16_t,
    1070 as flex_int16_t,
    1071 as flex_int16_t,
    1071 as flex_int16_t,
    1071 as flex_int16_t,
    1072 as flex_int16_t,
    702 as flex_int16_t,
    701 as flex_int16_t,
    699 as flex_int16_t,
    698 as flex_int16_t,
    696 as flex_int16_t,
    695 as flex_int16_t,
    694 as flex_int16_t,
    693 as flex_int16_t,
    692 as flex_int16_t,
    691 as flex_int16_t,
    689 as flex_int16_t,
    688 as flex_int16_t,
    687 as flex_int16_t,
    686 as flex_int16_t,
    685 as flex_int16_t,
    684 as flex_int16_t,
    683 as flex_int16_t,
    682 as flex_int16_t,
    680 as flex_int16_t,
    679 as flex_int16_t,
    678 as flex_int16_t,
    677 as flex_int16_t,
    676 as flex_int16_t,
    675 as flex_int16_t,
    674 as flex_int16_t,
    673 as flex_int16_t,
    672 as flex_int16_t,
    671 as flex_int16_t,
    670 as flex_int16_t,
    669 as flex_int16_t,
    668 as flex_int16_t,
    667 as flex_int16_t,
    666 as flex_int16_t,
    665 as flex_int16_t,
    664 as flex_int16_t,
    663 as flex_int16_t,
    661 as flex_int16_t,
    659 as flex_int16_t,
    657 as flex_int16_t,
    654 as flex_int16_t,
    653 as flex_int16_t,
    651 as flex_int16_t,
    650 as flex_int16_t,
    649 as flex_int16_t,
    648 as flex_int16_t,
    647 as flex_int16_t,
    646 as flex_int16_t,
    645 as flex_int16_t,
    644 as flex_int16_t,
    643 as flex_int16_t,
    642 as flex_int16_t,
    640 as flex_int16_t,
    638 as flex_int16_t,
    637 as flex_int16_t,
    634 as flex_int16_t,
    633 as flex_int16_t,
    631 as flex_int16_t,
    630 as flex_int16_t,
    628 as flex_int16_t,
    627 as flex_int16_t,
    624 as flex_int16_t,
    622 as flex_int16_t,
    621 as flex_int16_t,
    620 as flex_int16_t,
    619 as flex_int16_t,
    618 as flex_int16_t,
    617 as flex_int16_t,
    616 as flex_int16_t,
    615 as flex_int16_t,
    614 as flex_int16_t,
    613 as flex_int16_t,
    612 as flex_int16_t,
    611 as flex_int16_t,
    610 as flex_int16_t,
    609 as flex_int16_t,
    608 as flex_int16_t,
    607 as flex_int16_t,
    606 as flex_int16_t,
    605 as flex_int16_t,
    604 as flex_int16_t,
    603 as flex_int16_t,
    602 as flex_int16_t,
    601 as flex_int16_t,
    600 as flex_int16_t,
    599 as flex_int16_t,
    597 as flex_int16_t,
    596 as flex_int16_t,
    595 as flex_int16_t,
    594 as flex_int16_t,
    593 as flex_int16_t,
    592 as flex_int16_t,
    591 as flex_int16_t,
    589 as flex_int16_t,
    585 as flex_int16_t,
    584 as flex_int16_t,
    582 as flex_int16_t,
    581 as flex_int16_t,
    579 as flex_int16_t,
    578 as flex_int16_t,
    577 as flex_int16_t,
    576 as flex_int16_t,
    575 as flex_int16_t,
    574 as flex_int16_t,
    573 as flex_int16_t,
    572 as flex_int16_t,
    571 as flex_int16_t,
    570 as flex_int16_t,
    569 as flex_int16_t,
    566 as flex_int16_t,
    564 as flex_int16_t,
    563 as flex_int16_t,
    560 as flex_int16_t,
    559 as flex_int16_t,
    558 as flex_int16_t,
    557 as flex_int16_t,
    556 as flex_int16_t,
    555 as flex_int16_t,
    554 as flex_int16_t,
    553 as flex_int16_t,
    552 as flex_int16_t,
    551 as flex_int16_t,
    550 as flex_int16_t,
    549 as flex_int16_t,
    548 as flex_int16_t,
    546 as flex_int16_t,
    544 as flex_int16_t,
    543 as flex_int16_t,
    542 as flex_int16_t,
    541 as flex_int16_t,
    540 as flex_int16_t,
    539 as flex_int16_t,
    538 as flex_int16_t,
    537 as flex_int16_t,
    536 as flex_int16_t,
    535 as flex_int16_t,
    534 as flex_int16_t,
    533 as flex_int16_t,
    532 as flex_int16_t,
    531 as flex_int16_t,
    530 as flex_int16_t,
    529 as flex_int16_t,
    528 as flex_int16_t,
    527 as flex_int16_t,
    526 as flex_int16_t,
    524 as flex_int16_t,
    523 as flex_int16_t,
    522 as flex_int16_t,
    520 as flex_int16_t,
    519 as flex_int16_t,
    518 as flex_int16_t,
    517 as flex_int16_t,
    516 as flex_int16_t,
    513 as flex_int16_t,
    512 as flex_int16_t,
    511 as flex_int16_t,
    510 as flex_int16_t,
    509 as flex_int16_t,
    508 as flex_int16_t,
    506 as flex_int16_t,
    505 as flex_int16_t,
    504 as flex_int16_t,
    503 as flex_int16_t,
    502 as flex_int16_t,
    501 as flex_int16_t,
    499 as flex_int16_t,
    498 as flex_int16_t,
    497 as flex_int16_t,
    496 as flex_int16_t,
    495 as flex_int16_t,
    494 as flex_int16_t,
    493 as flex_int16_t,
    492 as flex_int16_t,
    491 as flex_int16_t,
    490 as flex_int16_t,
    489 as flex_int16_t,
    487 as flex_int16_t,
    486 as flex_int16_t,
    485 as flex_int16_t,
    484 as flex_int16_t,
    483 as flex_int16_t,
    482 as flex_int16_t,
    481 as flex_int16_t,
    480 as flex_int16_t,
    477 as flex_int16_t,
    476 as flex_int16_t,
    475 as flex_int16_t,
    474 as flex_int16_t,
    472 as flex_int16_t,
    471 as flex_int16_t,
    470 as flex_int16_t,
    469 as flex_int16_t,
    468 as flex_int16_t,
    467 as flex_int16_t,
    466 as flex_int16_t,
    465 as flex_int16_t,
    464 as flex_int16_t,
    463 as flex_int16_t,
    462 as flex_int16_t,
    461 as flex_int16_t,
    460 as flex_int16_t,
    458 as flex_int16_t,
    457 as flex_int16_t,
    456 as flex_int16_t,
    454 as flex_int16_t,
    453 as flex_int16_t,
    452 as flex_int16_t,
    451 as flex_int16_t,
    450 as flex_int16_t,
    449 as flex_int16_t,
    448 as flex_int16_t,
    447 as flex_int16_t,
    446 as flex_int16_t,
    445 as flex_int16_t,
    444 as flex_int16_t,
    443 as flex_int16_t,
    442 as flex_int16_t,
    441 as flex_int16_t,
    440 as flex_int16_t,
    439 as flex_int16_t,
    438 as flex_int16_t,
    437 as flex_int16_t,
    436 as flex_int16_t,
    435 as flex_int16_t,
    434 as flex_int16_t,
    433 as flex_int16_t,
    432 as flex_int16_t,
    430 as flex_int16_t,
    429 as flex_int16_t,
    428 as flex_int16_t,
    427 as flex_int16_t,
    425 as flex_int16_t,
    424 as flex_int16_t,
    423 as flex_int16_t,
    422 as flex_int16_t,
    421 as flex_int16_t,
    420 as flex_int16_t,
    419 as flex_int16_t,
    418 as flex_int16_t,
    415 as flex_int16_t,
    414 as flex_int16_t,
    413 as flex_int16_t,
    412 as flex_int16_t,
    410 as flex_int16_t,
    409 as flex_int16_t,
    408 as flex_int16_t,
    407 as flex_int16_t,
    405 as flex_int16_t,
    404 as flex_int16_t,
    403 as flex_int16_t,
    402 as flex_int16_t,
    401 as flex_int16_t,
    400 as flex_int16_t,
    399 as flex_int16_t,
    398 as flex_int16_t,
    397 as flex_int16_t,
    396 as flex_int16_t,
    395 as flex_int16_t,
    394 as flex_int16_t,
    393 as flex_int16_t,
    392 as flex_int16_t,
    391 as flex_int16_t,
    389 as flex_int16_t,
    388 as flex_int16_t,
    387 as flex_int16_t,
    386 as flex_int16_t,
    385 as flex_int16_t,
    384 as flex_int16_t,
    383 as flex_int16_t,
    382 as flex_int16_t,
    381 as flex_int16_t,
    380 as flex_int16_t,
    379 as flex_int16_t,
    378 as flex_int16_t,
    377 as flex_int16_t,
    376 as flex_int16_t,
    375 as flex_int16_t,
    374 as flex_int16_t,
    373 as flex_int16_t,
    371 as flex_int16_t,
    370 as flex_int16_t,
    369 as flex_int16_t,
    368 as flex_int16_t,
    367 as flex_int16_t,
    366 as flex_int16_t,
    365 as flex_int16_t,
    364 as flex_int16_t,
    363 as flex_int16_t,
    362 as flex_int16_t,
    361 as flex_int16_t,
    360 as flex_int16_t,
    358 as flex_int16_t,
    356 as flex_int16_t,
    355 as flex_int16_t,
    354 as flex_int16_t,
    352 as flex_int16_t,
    351 as flex_int16_t,
    350 as flex_int16_t,
    349 as flex_int16_t,
    348 as flex_int16_t,
    347 as flex_int16_t,
    346 as flex_int16_t,
    345 as flex_int16_t,
    344 as flex_int16_t,
    343 as flex_int16_t,
    342 as flex_int16_t,
    341 as flex_int16_t,
    339 as flex_int16_t,
    338 as flex_int16_t,
    337 as flex_int16_t,
    336 as flex_int16_t,
    335 as flex_int16_t,
    334 as flex_int16_t,
    332 as flex_int16_t,
    331 as flex_int16_t,
    330 as flex_int16_t,
    321 as flex_int16_t,
    320 as flex_int16_t,
    319 as flex_int16_t,
    318 as flex_int16_t,
    317 as flex_int16_t,
    316 as flex_int16_t,
    315 as flex_int16_t,
    314 as flex_int16_t,
    313 as flex_int16_t,
    312 as flex_int16_t,
    311 as flex_int16_t,
    309 as flex_int16_t,
    307 as flex_int16_t,
    306 as flex_int16_t,
    305 as flex_int16_t,
    304 as flex_int16_t,
    303 as flex_int16_t,
    302 as flex_int16_t,
    300 as flex_int16_t,
    299 as flex_int16_t,
    297 as flex_int16_t,
    296 as flex_int16_t,
    295 as flex_int16_t,
    294 as flex_int16_t,
    293 as flex_int16_t,
    292 as flex_int16_t,
    291 as flex_int16_t,
    290 as flex_int16_t,
    289 as flex_int16_t,
    288 as flex_int16_t,
    287 as flex_int16_t,
    286 as flex_int16_t,
    285 as flex_int16_t,
    284 as flex_int16_t,
    283 as flex_int16_t,
    282 as flex_int16_t,
    281 as flex_int16_t,
    280 as flex_int16_t,
    278 as flex_int16_t,
    277 as flex_int16_t,
    276 as flex_int16_t,
    274 as flex_int16_t,
    273 as flex_int16_t,
    272 as flex_int16_t,
    271 as flex_int16_t,
    270 as flex_int16_t,
    269 as flex_int16_t,
    268 as flex_int16_t,
    267 as flex_int16_t,
    266 as flex_int16_t,
    265 as flex_int16_t,
    264 as flex_int16_t,
    262 as flex_int16_t,
    261 as flex_int16_t,
    259 as flex_int16_t,
    258 as flex_int16_t,
    257 as flex_int16_t,
    256 as flex_int16_t,
    255 as flex_int16_t,
    254 as flex_int16_t,
    252 as flex_int16_t,
    251 as flex_int16_t,
    250 as flex_int16_t,
    249 as flex_int16_t,
    248 as flex_int16_t,
    247 as flex_int16_t,
    246 as flex_int16_t,
    245 as flex_int16_t,
    244 as flex_int16_t,
    243 as flex_int16_t,
    242 as flex_int16_t,
    241 as flex_int16_t,
    240 as flex_int16_t,
    237 as flex_int16_t,
    236 as flex_int16_t,
    235 as flex_int16_t,
    234 as flex_int16_t,
    233 as flex_int16_t,
    231 as flex_int16_t,
    230 as flex_int16_t,
    229 as flex_int16_t,
    228 as flex_int16_t,
    227 as flex_int16_t,
    226 as flex_int16_t,
    225 as flex_int16_t,
    224 as flex_int16_t,
    223 as flex_int16_t,
    222 as flex_int16_t,
    221 as flex_int16_t,
    220 as flex_int16_t,
    219 as flex_int16_t,
    218 as flex_int16_t,
    204 as flex_int16_t,
    202 as flex_int16_t,
    198 as flex_int16_t,
    197 as flex_int16_t,
    192 as flex_int16_t,
    190 as flex_int16_t,
    188 as flex_int16_t,
    186 as flex_int16_t,
    182 as flex_int16_t,
    181 as flex_int16_t,
    179 as flex_int16_t,
    176 as flex_int16_t,
    175 as flex_int16_t,
    173 as flex_int16_t,
    171 as flex_int16_t,
    170 as flex_int16_t,
    168 as flex_int16_t,
    167 as flex_int16_t,
    165 as flex_int16_t,
    164 as flex_int16_t,
    163 as flex_int16_t,
    162 as flex_int16_t,
    161 as flex_int16_t,
    160 as flex_int16_t,
    157 as flex_int16_t,
    156 as flex_int16_t,
    155 as flex_int16_t,
    154 as flex_int16_t,
    153 as flex_int16_t,
    152 as flex_int16_t,
    150 as flex_int16_t,
    149 as flex_int16_t,
    148 as flex_int16_t,
    146 as flex_int16_t,
    143 as flex_int16_t,
    142 as flex_int16_t,
    141 as flex_int16_t,
    140 as flex_int16_t,
    138 as flex_int16_t,
    137 as flex_int16_t,
    135 as flex_int16_t,
    134 as flex_int16_t,
    131 as flex_int16_t,
    130 as flex_int16_t,
    129 as flex_int16_t,
    128 as flex_int16_t,
    126 as flex_int16_t,
    125 as flex_int16_t,
    124 as flex_int16_t,
    123 as flex_int16_t,
    122 as flex_int16_t,
    121 as flex_int16_t,
    120 as flex_int16_t,
    119 as flex_int16_t,
    118 as flex_int16_t,
    117 as flex_int16_t,
    116 as flex_int16_t,
    115 as flex_int16_t,
    114 as flex_int16_t,
    113 as flex_int16_t,
    111 as flex_int16_t,
    107 as flex_int16_t,
    89 as flex_int16_t,
    84 as flex_int16_t,
    83 as flex_int16_t,
    80 as flex_int16_t,
    79 as flex_int16_t,
    75 as flex_int16_t,
    73 as flex_int16_t,
    71 as flex_int16_t,
    69 as flex_int16_t,
    64 as flex_int16_t,
    47 as flex_int16_t,
    46 as flex_int16_t,
    45 as flex_int16_t,
    44 as flex_int16_t,
    39 as flex_int16_t,
    38 as flex_int16_t,
    37 as flex_int16_t,
    36 as flex_int16_t,
    35 as flex_int16_t,
    34 as flex_int16_t,
    32 as flex_int16_t,
    28 as flex_int16_t,
    24 as flex_int16_t,
    20 as flex_int16_t,
    18 as flex_int16_t,
    16 as flex_int16_t,
    15 as flex_int16_t,
    13 as flex_int16_t,
    11 as flex_int16_t,
    2 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
    1064 as flex_int16_t,
];
pub const YY_MORE_ADJ: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const INITIAL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const pp: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const pp_line: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const pp_pragma: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const pp_ignore: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const YY_READ_BUF_SIZE: ::core::ffi::c_int = 8192 as ::core::ffi::c_int;
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_yylex(
    mut yylval_param: *mut HLSL_YYSTYPE,
    mut yylloc_param: *mut vkd3d_shader_location,
    mut yyscanner: yyscan_t,
) -> ::core::ffi::c_int {
    let mut yy_current_state: yy_state_type = 0;
    let mut yy_cp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut yy_bp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut yy_act: ::core::ffi::c_int = 0;
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    (*yyg).yylval_r = yylval_param;
    (*yyg).yylloc_r = yylloc_param;
    if (*yyg).yy_init == 0 {
        (*yyg).yy_init = 1 as ::core::ffi::c_int;
        if (*yyg).yy_start == 0 {
            (*yyg).yy_start = 1 as ::core::ffi::c_int;
        }
        if (*yyg).yyin_r.is_null() {
            (*yyg).yyin_r = stdin;
        }
        if (*yyg).yyout_r.is_null() {
            (*yyg).yyout_r = stdout;
        }
        if if !(*yyg).yy_buffer_stack.is_null() {
            *(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize)
        } else {
            ::core::ptr::null_mut::<yy_buffer_state>()
        }
            .is_null()
        {
            hlsl_yyensure_buffer_stack(yyscanner);
            *(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize) = hlsl_yy_create_buffer(
                (*yyg).yyin_r,
                YY_BUF_SIZE,
                yyscanner,
            );
        }
        hlsl_yy_load_buffer_state(yyscanner);
    }
    's_73: loop {
        yy_cp = (*yyg).yy_c_buf_p;
        *yy_cp = (*yyg).yy_hold_char;
        yy_bp = yy_cp;
        yy_current_state = (*yyg).yy_start as yy_state_type;
        yy_current_state
            += (**(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize))
                .yy_at_bol;
        '_yy_match: loop {
            loop {
                let mut yy_c: YY_CHAR = yy_ec[*yy_cp as YY_CHAR as usize];
                if yy_accept[yy_current_state as usize] != 0 {
                    (*yyg).yy_last_accepting_state = yy_current_state;
                    (*yyg).yy_last_accepting_cpos = yy_cp;
                }
                while yy_chk[(yy_base[yy_current_state as usize] as ::core::ffi::c_int
                    + yy_c as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
                    != yy_current_state
                {
                    yy_current_state = yy_def[yy_current_state as usize]
                        as ::core::ffi::c_int as yy_state_type;
                    if yy_current_state >= 1065 as ::core::ffi::c_int {
                        yy_c = yy_meta[yy_c as usize];
                    }
                }
                yy_current_state = yy_nxt[(yy_base[yy_current_state as usize]
                    as ::core::ffi::c_int + yy_c as ::core::ffi::c_int) as usize]
                    as yy_state_type;
                yy_cp = yy_cp.offset(1);
                if yy_current_state == 1064 as ::core::ffi::c_int {
                    break;
                }
            }
            yy_cp = (*yyg).yy_last_accepting_cpos;
            yy_current_state = (*yyg).yy_last_accepting_state;
            loop {
                yy_act = yy_accept[yy_current_state as usize] as ::core::ffi::c_int;
                (*yyg).yytext_r = yy_bp;
                (*yyg).yyleng_r = yy_cp.offset_from(yy_bp) as ::core::ffi::c_int;
                (*yyg).yy_hold_char = *yy_cp;
                *yy_cp = '\0' as ::core::ffi::c_char;
                (*yyg).yy_c_buf_p = yy_cp;
                loop {
                    match yy_act {
                        0 => {
                            *yy_cp = (*yyg).yy_hold_char;
                            yy_cp = (*yyg).yy_last_accepting_cpos;
                            yy_current_state = (*yyg).yy_last_accepting_state;
                            break;
                        }
                        1 | 2 | 3 | 4 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            let mut ctx: *mut hlsl_ctx = hlsl_yyget_extra(yyscanner);
                            hlsl_error_(
                                ctx,
                                (*yyg).yylloc_r,
                                vkd3d_shader_error::VKD3D_SHADER_ERROR_HLSL_INVALID_SYNTAX,
                                b"hlsl_yylex\0".as_ptr() as *const ::core::ffi::c_char,
                                b"Reserved keyword \"%s\" used.\0".as_ptr()
                                    as *const ::core::ffi::c_char,
                                [
                                    crate::c2rust_stable_varargs::Slot {
                                        pointer: ((*yyg).yytext_r) as *const ::core::ffi::c_void,
                                    },
                                ]
                                    .as_ptr(),
                            );
                            continue 's_73;
                        }
                        5 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_BLENDSTATE.0;
                        }
                        6 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_BREAK.0;
                        }
                        7 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_BUFFER.0;
                        }
                        8 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_BYTEADDRESSBUFFER.0;
                        }
                        9 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_CASE.0;
                        }
                        10 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_CBUFFER.0;
                        }
                        11 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_CENTROID.0;
                        }
                        12 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_COLUMN_MAJOR.0;
                        }
                        13 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_COMPUTESHADER.0;
                        }
                        14 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_COMPILE.0;
                        }
                        15 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_COMPILESHADER.0;
                        }
                        16 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_CONST.0;
                        }
                        17 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_CONTINUE.0;
                        }
                        18 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_DEPTHSTENCILSTATE.0;
                        }
                        19 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_DEPTHSTENCILVIEW.0;
                        }
                        20 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_DEFAULT.0;
                        }
                        21 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_DISCARD.0;
                        }
                        22 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_DOMAINSHADER.0;
                        }
                        23 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_DO.0;
                        }
                        24 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_ELSE.0;
                        }
                        25 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_EXPORT.0;
                        }
                        26 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_EXTERN.0;
                        }
                        27 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_FALSE.0;
                        }
                        28 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_FOR.0;
                        }
                        29 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_FXGROUP.0;
                        }
                        30 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_GEOMETRYSHADER.0;
                        }
                        31 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_GROUPSHARED.0;
                        }
                        32 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_HULLSHADER.0;
                        }
                        33 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_IF.0;
                        }
                        34 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_IN.0;
                        }
                        35 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_INLINE.0;
                        }
                        36 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_INOUT.0;
                        }
                        37 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_INPUTPATCH.0;
                        }
                        38 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_LINESTREAM.0;
                        }
                        39 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_LINE.0;
                        }
                        40 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_LINEADJ.0;
                        }
                        41 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_LINEAR.0;
                        }
                        42 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_MATRIX.0;
                        }
                        43 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_NAMESPACE.0;
                        }
                        44 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_NOINTERPOLATION.0;
                        }
                        45 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_NOPERSPECTIVE.0;
                        }
                        46 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_NULL.0;
                        }
                        47 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_OUT.0;
                        }
                        48 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_OUTPUTPATCH.0;
                        }
                        49 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_PACKOFFSET.0;
                        }
                        50 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_PASS.0;
                        }
                        51 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_PIXELSHADER.0;
                        }
                        52 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_POINTSTREAM.0;
                        }
                        53 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_PIXELSHADER.0;
                        }
                        54 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_POINT.0;
                        }
                        55 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_RASTERIZERORDEREDBUFFER.0;
                        }
                        56 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_RASTERIZERORDEREDSTRUCTUREDBUFFER
                                .0;
                        }
                        57 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_RASTERIZERORDEREDTEXTURE1D.0;
                        }
                        58 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_RASTERIZERORDEREDTEXTURE1DARRAY
                                .0;
                        }
                        59 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_RASTERIZERORDEREDTEXTURE2D.0;
                        }
                        60 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_RASTERIZERORDEREDTEXTURE2DARRAY
                                .0;
                        }
                        61 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_RASTERIZERORDEREDTEXTURE3D.0;
                        }
                        62 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_RASTERIZERSTATE.0;
                        }
                        63 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_REGISTER.0;
                        }
                        64 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_RENDERTARGETVIEW.0;
                        }
                        65 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_RETURN.0;
                        }
                        66 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_ROW_MAJOR.0;
                        }
                        67 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_RWBUFFER.0;
                        }
                        68 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_RWBYTEADDRESSBUFFER.0;
                        }
                        69 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_RWSTRUCTUREDBUFFER.0;
                        }
                        70 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_RWTEXTURE1D.0;
                        }
                        71 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_RWTEXTURE1DARRAY.0;
                        }
                        72 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_RWTEXTURE2D.0;
                        }
                        73 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_RWTEXTURE2DARRAY.0;
                        }
                        74 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_RWTEXTURE3D.0;
                        }
                        75 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_SAMPLER.0;
                        }
                        76 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_SAMPLER1D.0;
                        }
                        77 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_SAMPLER2D.0;
                        }
                        78 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_SAMPLER3D.0;
                        }
                        79 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_SAMPLERCOMPARISONSTATE.0;
                        }
                        80 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_SAMPLERCUBE.0;
                        }
                        81 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_SAMPLER.0;
                        }
                        82 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_SAMPLER_STATE.0;
                        }
                        83 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_SHARED.0;
                        }
                        84 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_SNORM.0;
                        }
                        85 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_STATEBLOCK.0;
                        }
                        86 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_STATEBLOCK_STATE.0;
                        }
                        87 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_STATIC.0;
                        }
                        88 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_STRING.0;
                        }
                        89 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_STRING.0;
                        }
                        90 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_STRUCT.0;
                        }
                        91 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_STRUCTUREDBUFFER.0;
                        }
                        92 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_SWITCH.0;
                        }
                        93 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_TBUFFER.0;
                        }
                        94 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_TECHNIQUE.0;
                        }
                        95 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_TECHNIQUE10.0;
                        }
                        96 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_TECHNIQUE11.0;
                        }
                        97 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_TEXTURE.0;
                        }
                        98 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_TEXTURE1D.0;
                        }
                        99 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_TEXTURE1D.0;
                        }
                        100 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_TEXTURE1DARRAY.0;
                        }
                        101 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_TEXTURE2D.0;
                        }
                        102 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_TEXTURE2D.0;
                        }
                        103 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_TEXTURE2DARRAY.0;
                        }
                        104 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_TEXTURE2DMS.0;
                        }
                        105 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_TEXTURE2DMSARRAY.0;
                        }
                        106 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_TEXTURE3D.0;
                        }
                        107 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_TEXTURE3D.0;
                        }
                        108 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_TEXTURECUBE.0;
                        }
                        109 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_TEXTURECUBE.0;
                        }
                        110 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_TEXTURECUBEARRAY.0;
                        }
                        111 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_TRIANGLESTREAM.0;
                        }
                        112 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_TRIANGLE.0;
                        }
                        113 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_TRIANGLEADJ.0;
                        }
                        114 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_TRUE.0;
                        }
                        115 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_TYPEDEF.0;
                        }
                        116 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_UNSIGNED.0;
                        }
                        117 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_UNIFORM.0;
                        }
                        118 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_UNORM.0;
                        }
                        119 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_VECTOR.0;
                        }
                        120 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_VERTEXSHADER.0;
                        }
                        121 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_VERTEXSHADER.0;
                        }
                        122 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_VOID.0;
                        }
                        123 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_VOLATILE.0;
                        }
                        124 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::KW_WHILE.0;
                        }
                        125 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::OP_INC.0;
                        }
                        126 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::OP_DEC.0;
                        }
                        127 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::OP_AND.0;
                        }
                        128 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::OP_OR.0;
                        }
                        129 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::OP_EQ.0;
                        }
                        130 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::OP_LEFTSHIFT.0;
                        }
                        131 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::OP_LEFTSHIFTASSIGN.0;
                        }
                        132 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::OP_RIGHTSHIFT.0;
                        }
                        133 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::OP_RIGHTSHIFTASSIGN.0;
                        }
                        134 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::OP_LE.0;
                        }
                        135 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::OP_GE.0;
                        }
                        136 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::OP_NE.0;
                        }
                        137 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::OP_ADDASSIGN.0;
                        }
                        138 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::OP_SUBASSIGN.0;
                        }
                        139 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::OP_MULASSIGN.0;
                        }
                        140 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::OP_DIVASSIGN.0;
                        }
                        141 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::OP_MODASSIGN.0;
                        }
                        142 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::OP_ANDASSIGN.0;
                        }
                        143 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::OP_ORASSIGN.0;
                        }
                        144 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return hlsl_yytokentype::OP_XORASSIGN.0;
                        }
                        145 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            let mut ctx_0: *mut hlsl_ctx = hlsl_yyget_extra(yyscanner);
                            if hlsl_version_ge(
                                ctx_0,
                                5 as ::core::ffi::c_uint,
                                1 as ::core::ffi::c_uint,
                            ) as ::core::ffi::c_int != 0
                                && strcmp(
                                    (*yyg).yytext_r,
                                    b"ConstantBuffer\0".as_ptr() as *const ::core::ffi::c_char,
                                ) == 0
                            {
                                return hlsl_yytokentype::KW_CONSTANTBUFFER.0;
                            }
                            (*(*yyg).yylval_r).name = hlsl_strdup(
                                ctx_0,
                                (*yyg).yytext_r,
                            );
                            if !hlsl_get_var((*ctx_0).cur_scope, (*yyg).yytext_r)
                                .is_null()
                                || !hlsl_get_function(ctx_0, (*yyg).yytext_r).is_null()
                            {
                                return hlsl_yytokentype::VAR_IDENTIFIER.0;
                            }
                            if !hlsl_get_type(
                                    (*ctx_0).cur_scope,
                                    (*yyg).yytext_r,
                                    r#true != 0,
                                    r#true != 0,
                                )
                                .is_null()
                            {
                                return hlsl_yytokentype::TYPE_IDENTIFIER.0;
                            }
                            return hlsl_yytokentype::NEW_IDENTIFIER.0;
                        }
                        146 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            let mut ctx_1: *mut hlsl_ctx = hlsl_yyget_extra(yyscanner);
                            let mut string: *mut ::core::ffi::c_char = hlsl_strdup(
                                ctx_1,
                                (*yyg).yytext_r.offset(1 as ::core::ffi::c_int as isize),
                            );
                            *string
                                .offset(
                                    strlen(string).wrapping_sub(1 as size_t) as isize,
                                ) = 0 as ::core::ffi::c_char;
                            apply_escape_sequences(string);
                            (*(*yyg).yylval_r).name = string;
                            return hlsl_yytokentype::STRING.0;
                        }
                        147 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            let mut ctx_2: *mut hlsl_ctx = hlsl_yyget_extra(yyscanner);
                            (*(*yyg).yylval_r).floatval = vkd3d_parse_float(
                                (*yyg).yytext_r,
                                (*ctx_2).c_locale,
                            ) as FLOAT;
                            return hlsl_yytokentype::C_FLOAT.0;
                        }
                        148 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            let mut ctx_3: *mut hlsl_ctx = hlsl_yyget_extra(yyscanner);
                            (*(*yyg).yylval_r).floatval = vkd3d_parse_float(
                                (*yyg).yytext_r,
                                (*ctx_3).c_locale,
                            ) as FLOAT;
                            return hlsl_yytokentype::C_FLOAT.0;
                        }
                        149 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            let mut ctx_4: *mut hlsl_ctx = hlsl_yyget_extra(yyscanner);
                            (*(*yyg).yylval_r).floatval = vkd3d_parse_float(
                                (*yyg).yytext_r,
                                (*ctx_4).c_locale,
                            ) as FLOAT;
                            return hlsl_yytokentype::C_FLOAT.0;
                        }
                        150 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            (*(*yyg).yylval_r).intval = vkd3d_parse_integer(
                                (*yyg).yytext_r,
                            ) as INT;
                            return hlsl_yytokentype::C_INTEGER.0;
                        }
                        151 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            (*(*yyg).yylval_r).intval = vkd3d_parse_integer(
                                (*yyg).yytext_r,
                            ) as INT;
                            return hlsl_yytokentype::C_INTEGER.0;
                        }
                        152 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            (*(*yyg).yylval_r).intval = vkd3d_parse_integer(
                                (*yyg).yytext_r,
                            ) as INT;
                            return hlsl_yytokentype::C_INTEGER.0;
                        }
                        153 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            (*(*yyg).yylval_r).intval = vkd3d_parse_integer(
                                (*yyg).yytext_r,
                            ) as INT;
                            return hlsl_yytokentype::C_UNSIGNED.0;
                        }
                        154 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            (*(*yyg).yylval_r).intval = vkd3d_parse_integer(
                                (*yyg).yytext_r,
                            ) as INT;
                            return hlsl_yytokentype::C_UNSIGNED.0;
                        }
                        155 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            (*(*yyg).yylval_r).intval = vkd3d_parse_integer(
                                (*yyg).yytext_r,
                            ) as INT;
                            return hlsl_yytokentype::C_UNSIGNED.0;
                        }
                        156 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            continue 's_73;
                        }
                        157 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            let mut ctx_5: *mut hlsl_ctx = hlsl_yyget_extra(yyscanner);
                            (*ctx_5).location.line = (*ctx_5)
                                .location
                                .line
                                .wrapping_add(1);
                            (*ctx_5).location.column = 1 as ::core::ffi::c_uint;
                            continue 's_73;
                        }
                        158 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            (*yyg).yy_start = 1 as ::core::ffi::c_int
                                + 2 as ::core::ffi::c_int * pp;
                            continue 's_73;
                        }
                        159 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            (*yyg).yy_start = 1 as ::core::ffi::c_int
                                + 2 as ::core::ffi::c_int * pp_pragma;
                            continue 's_73;
                        }
                        160 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            let mut ctx_6: *mut hlsl_ctx = hlsl_yyget_extra(yyscanner);
                            let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
                            let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                            vkd3d_debug_channel_printf(
                                vkd3d_dbg_channel,
                                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                                vkd3d_dbg_class,
                                b"hlsl_yylex\0".as_ptr() as *const ::core::ffi::c_char,
                                b"#pragma setting row_major mode.\n\0".as_ptr()
                                    as *const ::core::ffi::c_char,
                                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                            );
                            (*ctx_6).matrix_majority = HLSL_MODIFIER_ROW_MAJOR
                                as ::core::ffi::c_uint;
                            (*yyg).yy_start = 1 as ::core::ffi::c_int
                                + 2 as ::core::ffi::c_int * pp_ignore;
                            continue 's_73;
                        }
                        161 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            let mut ctx_7: *mut hlsl_ctx = hlsl_yyget_extra(yyscanner);
                            let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
                            let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                            vkd3d_debug_channel_printf(
                                vkd3d_dbg_channel_0,
                                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                                vkd3d_dbg_class_0,
                                b"hlsl_yylex\0".as_ptr() as *const ::core::ffi::c_char,
                                b"#pragma setting column_major mode.\n\0".as_ptr()
                                    as *const ::core::ffi::c_char,
                                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                            );
                            (*ctx_7).matrix_majority = HLSL_MODIFIER_COLUMN_MAJOR
                                as ::core::ffi::c_uint;
                            (*yyg).yy_start = 1 as ::core::ffi::c_int
                                + 2 as ::core::ffi::c_int * pp_ignore;
                            continue 's_73;
                        }
                        162 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            let mut ctx_8: *mut hlsl_ctx = hlsl_yyget_extra(yyscanner);
                            let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                            let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                            vkd3d_debug_channel_printf(
                                vkd3d_dbg_channel_1,
                                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                                vkd3d_dbg_class_1,
                                b"hlsl_yylex\0".as_ptr() as *const ::core::ffi::c_char,
                                b"Unsupported preprocessor #pragma directive at line %u.\n\0"
                                    .as_ptr() as *const ::core::ffi::c_char,
                                [
                                    crate::c2rust_stable_varargs::Slot {
                                        integer: ((*ctx_8).location.line) as u32 as u64,
                                    },
                                ]
                                    .as_ptr(),
                            );
                            (*yyg).yy_start = 1 as ::core::ffi::c_int
                                + 2 as ::core::ffi::c_int * INITIAL;
                            continue 's_73;
                        }
                        163 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            continue 's_73;
                        }
                        164 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            (*yyg).yy_start = 1 as ::core::ffi::c_int
                                + 2 as ::core::ffi::c_int * pp_line;
                            (*(*yyg).yylval_r).intval = atoi((*yyg).yytext_r) as INT;
                            return hlsl_yytokentype::PRE_LINE.0;
                        }
                        165 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            let mut ctx_9: *mut hlsl_ctx = hlsl_yyget_extra(yyscanner);
                            let mut string_0: *mut ::core::ffi::c_char = hlsl_strdup(
                                ctx_9,
                                (*yyg).yytext_r.offset(1 as ::core::ffi::c_int as isize),
                            );
                            (*yyg).yy_start = 1 as ::core::ffi::c_int
                                + 2 as ::core::ffi::c_int * pp_ignore;
                            *string_0
                                .offset(
                                    strlen(string_0).wrapping_sub(1 as size_t) as isize,
                                ) = 0 as ::core::ffi::c_char;
                            apply_escape_sequences(string_0);
                            (*(*yyg).yylval_r).name = string_0;
                            return hlsl_yytokentype::STRING.0;
                        }
                        166 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            continue 's_73;
                        }
                        167 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            let vkd3d_dbg_class_2: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                            let mut vkd3d_dbg_channel_2: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                            vkd3d_debug_channel_printf(
                                vkd3d_dbg_channel_2,
                                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                                vkd3d_dbg_class_2,
                                b"hlsl_yylex\0".as_ptr() as *const ::core::ffi::c_char,
                                b"Malformed preprocessor line directive?\n\0".as_ptr()
                                    as *const ::core::ffi::c_char,
                                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                            );
                            (*yyg).yy_start = 1 as ::core::ffi::c_int
                                + 2 as ::core::ffi::c_int * INITIAL;
                            continue 's_73;
                        }
                        168 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            let vkd3d_dbg_class_3: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                            let mut vkd3d_dbg_channel_3: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                            vkd3d_debug_channel_printf(
                                vkd3d_dbg_channel_3,
                                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                                vkd3d_dbg_class_3,
                                b"hlsl_yylex\0".as_ptr() as *const ::core::ffi::c_char,
                                b"Malformed preprocessor line directive?\n\0".as_ptr()
                                    as *const ::core::ffi::c_char,
                                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                            );
                            (*yyg).yy_start = 1 as ::core::ffi::c_int
                                + 2 as ::core::ffi::c_int * INITIAL;
                            continue 's_73;
                        }
                        169 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            (*yyg).yy_start = 1 as ::core::ffi::c_int
                                + 2 as ::core::ffi::c_int * INITIAL;
                            continue 's_73;
                        }
                        170 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            continue 's_73;
                        }
                        171 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            let vkd3d_dbg_class_4: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_FIXME;
                            let mut vkd3d_dbg_channel_4: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                            vkd3d_debug_channel_printf(
                                vkd3d_dbg_channel_4,
                                VKD3D_DEBUG_ENV_NAME.as_ptr(),
                                vkd3d_dbg_class_4,
                                b"hlsl_yylex\0".as_ptr() as *const ::core::ffi::c_char,
                                b"Unexpected preprocessor directive.\n\0".as_ptr()
                                    as *const ::core::ffi::c_char,
                                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                            );
                            (*yyg).yy_start = 1 as ::core::ffi::c_int
                                + 2 as ::core::ffi::c_int * INITIAL;
                            continue 's_73;
                        }
                        172 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            continue 's_73;
                        }
                        173 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            return *(*yyg).yytext_r.offset(0isize)
                                as ::core::ffi::c_uchar as ::core::ffi::c_int;
                        }
                        174 => {
                            if (*yyg).yyleng_r > 0 as ::core::ffi::c_int {
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_at_bol = (*(*yyg)
                                    .yytext_r
                                    .offset(
                                        ((*yyg).yyleng_r - 1 as ::core::ffi::c_int) as isize,
                                    ) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int)
                                    as ::core::ffi::c_int;
                            }
                            update_location(
                                hlsl_yyget_extra(yyscanner),
                                hlsl_yyget_lloc(yyscanner),
                            );
                            yy_fatal_error(
                                b"flex scanner jammed\0".as_ptr()
                                    as *const ::core::ffi::c_char,
                                yyscanner,
                            );
                        }
                        176 | 177 | 178 | 179 | 180 => return YY_NULL,
                        YY_END_OF_BUFFER => {
                            let mut yy_amount_of_matched_text: ::core::ffi::c_int = yy_cp
                                .offset_from((*yyg).yytext_r) as ::core::ffi::c_int
                                - 1 as ::core::ffi::c_int;
                            *yy_cp = (*yyg).yy_hold_char;
                            if (**(*yyg)
                                .yy_buffer_stack
                                .offset((*yyg).yy_buffer_stack_top as isize))
                                .yy_buffer_status == YY_BUFFER_NEW
                            {
                                (*yyg).yy_n_chars = (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_n_chars;
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_input_file = (*yyg).yyin_r;
                                (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_buffer_status = YY_BUFFER_NORMAL;
                            }
                            if (*yyg).yy_c_buf_p
                                <= (**(*yyg)
                                    .yy_buffer_stack
                                    .offset((*yyg).yy_buffer_stack_top as isize))
                                    .yy_ch_buf
                                    .offset((*yyg).yy_n_chars as isize)
                            {
                                let mut yy_next_state: yy_state_type = 0;
                                (*yyg).yy_c_buf_p = (*yyg)
                                    .yytext_r
                                    .offset(yy_amount_of_matched_text as isize);
                                yy_current_state = yy_get_previous_state(yyscanner);
                                yy_next_state = yy_try_NUL_trans(
                                    yy_current_state,
                                    yyscanner,
                                );
                                yy_bp = (*yyg).yytext_r.offset(YY_MORE_ADJ as isize);
                                if yy_next_state != 0 {
                                    (*yyg).yy_c_buf_p = (*yyg).yy_c_buf_p.offset(1);
                                    yy_cp = (*yyg).yy_c_buf_p;
                                    yy_current_state = yy_next_state;
                                    continue '_yy_match;
                                } else {
                                    yy_cp = (*yyg).yy_last_accepting_cpos;
                                    yy_current_state = (*yyg).yy_last_accepting_state;
                                    break;
                                }
                            } else {
                                match yy_get_next_buffer(yyscanner) {
                                    EOB_ACT_END_OF_FILE => {
                                        (*yyg).yy_did_buffer_switch_on_eof = 0
                                            as ::core::ffi::c_int;
                                        (*yyg).yy_c_buf_p = (*yyg)
                                            .yytext_r
                                            .offset(YY_MORE_ADJ as isize);
                                        yy_act = YY_END_OF_BUFFER
                                            + ((*yyg).yy_start - 1 as ::core::ffi::c_int)
                                                / 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
                                    }
                                    EOB_ACT_CONTINUE_SCAN => {
                                        (*yyg).yy_c_buf_p = (*yyg)
                                            .yytext_r
                                            .offset(yy_amount_of_matched_text as isize);
                                        yy_current_state = yy_get_previous_state(yyscanner);
                                        yy_cp = (*yyg).yy_c_buf_p;
                                        yy_bp = (*yyg).yytext_r.offset(YY_MORE_ADJ as isize);
                                        continue '_yy_match;
                                    }
                                    EOB_ACT_LAST_MATCH => {
                                        (*yyg).yy_c_buf_p = (**(*yyg)
                                            .yy_buffer_stack
                                            .offset((*yyg).yy_buffer_stack_top as isize))
                                            .yy_ch_buf
                                            .offset((*yyg).yy_n_chars as isize);
                                        yy_current_state = yy_get_previous_state(yyscanner);
                                        yy_cp = (*yyg).yy_c_buf_p;
                                        yy_bp = (*yyg).yytext_r.offset(YY_MORE_ADJ as isize);
                                        break;
                                    }
                                    _ => {
                                        continue 's_73;
                                    }
                                }
                            }
                        }
                        _ => {
                            yy_fatal_error(
                                b"fatal flex scanner internal error--no action found\0"
                                    .as_ptr() as *const ::core::ffi::c_char,
                                yyscanner,
                            );
                        }
                    }
                }
            }
        }
    };
}
unsafe extern "C" fn yy_get_next_buffer(mut yyscanner: yyscan_t) -> ::core::ffi::c_int {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    let mut dest: *mut ::core::ffi::c_char = (**(*yyg)
        .yy_buffer_stack
        .offset((*yyg).yy_buffer_stack_top as isize))
        .yy_ch_buf;
    let mut source: *mut ::core::ffi::c_char = (*yyg).yytext_r;
    let mut number_to_move: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut ret_val: ::core::ffi::c_int = 0;
    if (*yyg).yy_c_buf_p
        > (**(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize))
            .yy_ch_buf
            .offset(((*yyg).yy_n_chars + 1 as ::core::ffi::c_int) as isize)
    {
        yy_fatal_error(
            b"fatal flex scanner internal error--end of buffer missed\0".as_ptr()
                as *const ::core::ffi::c_char,
            yyscanner,
        );
    }
    if (**(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize))
        .yy_fill_buffer == 0 as ::core::ffi::c_int
    {
        if (*yyg).yy_c_buf_p.offset_from((*yyg).yytext_r) - YY_MORE_ADJ as isize
            == 1isize
        {
            return EOB_ACT_END_OF_FILE
        } else {
            return EOB_ACT_LAST_MATCH
        }
    }
    number_to_move = ((*yyg).yy_c_buf_p.offset_from((*yyg).yytext_r) - 1isize)
        as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    while i < number_to_move {
        let c2rust_fresh0 = source;
        source = source.offset(1);
        let c2rust_fresh1 = dest;
        dest = dest.offset(1);
        *c2rust_fresh1 = *c2rust_fresh0;
        i += 1;
    }
    if (**(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize))
        .yy_buffer_status == YY_BUFFER_EOF_PENDING
    {
        (*yyg).yy_n_chars = 0 as ::core::ffi::c_int;
        (**(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize))
            .yy_n_chars = (*yyg).yy_n_chars;
    } else {
        let mut num_to_read: ::core::ffi::c_int = (**(*yyg)
            .yy_buffer_stack
            .offset((*yyg).yy_buffer_stack_top as isize))
            .yy_buf_size - number_to_move - 1 as ::core::ffi::c_int;
        while num_to_read <= 0 as ::core::ffi::c_int {
            let mut b: YY_BUFFER_STATE = *(*yyg)
                .yy_buffer_stack
                .offset((*yyg).yy_buffer_stack_top as isize);
            let mut yy_c_buf_p_offset: ::core::ffi::c_int = (*yyg)
                .yy_c_buf_p
                .offset_from((*b).yy_ch_buf) as ::core::ffi::c_int;
            if (*b).yy_is_our_buffer != 0 {
                let mut new_size: ::core::ffi::c_int = (*b).yy_buf_size
                    * 2 as ::core::ffi::c_int;
                if new_size <= 0 as ::core::ffi::c_int {
                    (*b).yy_buf_size += (*b).yy_buf_size / 8 as ::core::ffi::c_int;
                } else {
                    (*b).yy_buf_size *= 2 as ::core::ffi::c_int;
                }
                (*b).yy_ch_buf = hlsl_yyrealloc(
                    (*b).yy_ch_buf as *mut ::core::ffi::c_void,
                    ((*b).yy_buf_size + 2 as ::core::ffi::c_int) as yy_size_t,
                    yyscanner,
                ) as *mut ::core::ffi::c_char;
            } else {
                (*b).yy_ch_buf = ::core::ptr::null_mut::<::core::ffi::c_char>();
            }
            if (*b).yy_ch_buf.is_null() {
                yy_fatal_error(
                    b"fatal error - scanner input buffer overflow\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    yyscanner,
                );
            }
            (*yyg).yy_c_buf_p = (*b).yy_ch_buf.offset(yy_c_buf_p_offset as isize);
            num_to_read = (**(*yyg)
                .yy_buffer_stack
                .offset((*yyg).yy_buffer_stack_top as isize))
                .yy_buf_size - number_to_move - 1 as ::core::ffi::c_int;
        }
        if num_to_read > YY_READ_BUF_SIZE {
            num_to_read = YY_READ_BUF_SIZE;
        }
        if (**(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize))
            .yy_is_interactive != 0
        {
            let mut c: ::core::ffi::c_int = '*' as ::core::ffi::c_int;
            let mut n: ::core::ffi::c_int = 0;
            n = 0 as ::core::ffi::c_int;
            while n < num_to_read
                && {
                    c = getc((*yyg).yyin_r);
                    c != EOF
                } && c != '\n' as ::core::ffi::c_int
            {
                *(**(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize))
                    .yy_ch_buf
                    .offset(number_to_move as isize)
                    .offset(n as isize) = c as ::core::ffi::c_char;
                n += 1;
            }
            if c == '\n' as ::core::ffi::c_int {
                let c2rust_fresh2 = n;
                n += 1;
                *(**(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize))
                    .yy_ch_buf
                    .offset(number_to_move as isize)
                    .offset(c2rust_fresh2 as isize) = c as ::core::ffi::c_char;
            }
            if c == EOF && ferror((*yyg).yyin_r) != 0 {
                yy_fatal_error(
                    b"input in flex scanner failed\0".as_ptr()
                        as *const ::core::ffi::c_char,
                    yyscanner,
                );
            }
            (*yyg).yy_n_chars = n;
        } else {
            *__errno_location() = 0 as ::core::ffi::c_int;
            loop {
                (*yyg).yy_n_chars = fread(
                    (**(*yyg)
                        .yy_buffer_stack
                        .offset((*yyg).yy_buffer_stack_top as isize))
                        .yy_ch_buf
                        .offset(number_to_move as isize) as *mut ::core::ffi::c_void,
                    1 as size_t,
                    num_to_read as size_t,
                    (*yyg).yyin_r,
                ) as ::core::ffi::c_int;
                if !((*yyg).yy_n_chars == 0 as ::core::ffi::c_int
                    && ferror((*yyg).yyin_r) != 0)
                {
                    break;
                }
                if *__errno_location() != EINTR {
                    yy_fatal_error(
                        b"input in flex scanner failed\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        yyscanner,
                    );
                } else {
                    *__errno_location() = 0 as ::core::ffi::c_int;
                    clearerr((*yyg).yyin_r);
                }
            }
        }
        (**(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize))
            .yy_n_chars = (*yyg).yy_n_chars;
    }
    if (*yyg).yy_n_chars == 0 as ::core::ffi::c_int {
        if number_to_move == YY_MORE_ADJ {
            ret_val = EOB_ACT_END_OF_FILE;
            hlsl_yyrestart((*yyg).yyin_r, yyscanner);
        } else {
            ret_val = EOB_ACT_LAST_MATCH;
            (**(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize))
                .yy_buffer_status = YY_BUFFER_EOF_PENDING;
        }
    } else {
        ret_val = EOB_ACT_CONTINUE_SCAN;
    }
    if (*yyg).yy_n_chars + number_to_move
        > (**(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize))
            .yy_buf_size
    {
        let mut new_size_0: ::core::ffi::c_int = (*yyg).yy_n_chars + number_to_move
            + ((*yyg).yy_n_chars >> 1 as ::core::ffi::c_int);
        (**(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize))
            .yy_ch_buf = hlsl_yyrealloc(
            (**(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize))
                .yy_ch_buf as *mut ::core::ffi::c_void,
            new_size_0 as yy_size_t,
            yyscanner,
        ) as *mut ::core::ffi::c_char;
        if (**(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize))
            .yy_ch_buf
            .is_null()
        {
            yy_fatal_error(
                b"out of dynamic memory in yy_get_next_buffer()\0".as_ptr()
                    as *const ::core::ffi::c_char,
                yyscanner,
            );
        }
        (**(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize))
            .yy_buf_size = new_size_0 - 2 as ::core::ffi::c_int;
    }
    (*yyg).yy_n_chars += number_to_move;
    *(**(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize))
        .yy_ch_buf
        .offset((*yyg).yy_n_chars as isize) = YY_END_OF_BUFFER_CHAR
        as ::core::ffi::c_char;
    *(**(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize))
        .yy_ch_buf
        .offset(((*yyg).yy_n_chars + 1 as ::core::ffi::c_int) as isize) = YY_END_OF_BUFFER_CHAR
        as ::core::ffi::c_char;
    (*yyg).yytext_r = (**(*yyg)
        .yy_buffer_stack
        .offset((*yyg).yy_buffer_stack_top as isize))
        .yy_ch_buf
        .offset(0isize);
    return ret_val;
}
unsafe extern "C" fn yy_get_previous_state(mut yyscanner: yyscan_t) -> yy_state_type {
    let mut yy_current_state: yy_state_type = 0;
    let mut yy_cp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    yy_current_state = (*yyg).yy_start as yy_state_type;
    yy_current_state
        += (**(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize))
            .yy_at_bol;
    yy_cp = (*yyg).yytext_r.offset(YY_MORE_ADJ as isize);
    while yy_cp < (*yyg).yy_c_buf_p {
        let mut yy_c: YY_CHAR = (if *yy_cp as ::core::ffi::c_int != 0 {
            yy_ec[*yy_cp as YY_CHAR as usize] as ::core::ffi::c_int
        } else {
            1 as ::core::ffi::c_int
        }) as YY_CHAR;
        if yy_accept[yy_current_state as usize] != 0 {
            (*yyg).yy_last_accepting_state = yy_current_state;
            (*yyg).yy_last_accepting_cpos = yy_cp;
        }
        while yy_chk[(yy_base[yy_current_state as usize] as ::core::ffi::c_int
            + yy_c as ::core::ffi::c_int) as usize] as ::core::ffi::c_int
            != yy_current_state
        {
            yy_current_state = yy_def[yy_current_state as usize] as ::core::ffi::c_int
                as yy_state_type;
            if yy_current_state >= 1065 as ::core::ffi::c_int {
                yy_c = yy_meta[yy_c as usize];
            }
        }
        yy_current_state = yy_nxt[(yy_base[yy_current_state as usize]
            as ::core::ffi::c_int + yy_c as ::core::ffi::c_int) as usize]
            as yy_state_type;
        yy_cp = yy_cp.offset(1);
    }
    return yy_current_state;
}
unsafe extern "C" fn yy_try_NUL_trans(
    mut yy_current_state: yy_state_type,
    mut yyscanner: yyscan_t,
) -> yy_state_type {
    let mut yy_is_jam: ::core::ffi::c_int = 0;
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    let mut yy_cp: *mut ::core::ffi::c_char = (*yyg).yy_c_buf_p;
    let mut yy_c: YY_CHAR = 1 as YY_CHAR;
    if yy_accept[yy_current_state as usize] != 0 {
        (*yyg).yy_last_accepting_state = yy_current_state;
        (*yyg).yy_last_accepting_cpos = yy_cp;
    }
    while yy_chk[(yy_base[yy_current_state as usize] as ::core::ffi::c_int
        + yy_c as ::core::ffi::c_int) as usize] as ::core::ffi::c_int != yy_current_state
    {
        yy_current_state = yy_def[yy_current_state as usize] as ::core::ffi::c_int
            as yy_state_type;
        if yy_current_state >= 1065 as ::core::ffi::c_int {
            yy_c = yy_meta[yy_c as usize];
        }
    }
    yy_current_state = yy_nxt[(yy_base[yy_current_state as usize] as ::core::ffi::c_int
        + yy_c as ::core::ffi::c_int) as usize] as yy_state_type;
    yy_is_jam = (yy_current_state == 1064 as ::core::ffi::c_int) as ::core::ffi::c_int;
    return if yy_is_jam != 0 { 0 as yy_state_type } else { yy_current_state };
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_yyrestart(
    mut input_file: *mut FILE,
    mut yyscanner: yyscan_t,
) {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    if if !(*yyg).yy_buffer_stack.is_null() {
        *(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize)
    } else {
        ::core::ptr::null_mut::<yy_buffer_state>()
    }
        .is_null()
    {
        hlsl_yyensure_buffer_stack(yyscanner);
        *(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize) = hlsl_yy_create_buffer(
            (*yyg).yyin_r,
            YY_BUF_SIZE,
            yyscanner,
        );
    }
    hlsl_yy_init_buffer(
        if !(*yyg).yy_buffer_stack.is_null() {
            *(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize)
        } else {
            ::core::ptr::null_mut::<yy_buffer_state>()
        },
        input_file,
        yyscanner,
    );
    hlsl_yy_load_buffer_state(yyscanner);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_yy_switch_to_buffer(
    mut new_buffer: YY_BUFFER_STATE,
    mut yyscanner: yyscan_t,
) {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    hlsl_yyensure_buffer_stack(yyscanner);
    if if !(*yyg).yy_buffer_stack.is_null() {
        *(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize)
    } else {
        ::core::ptr::null_mut::<yy_buffer_state>()
    } == new_buffer
    {
        return;
    }
    if !if !(*yyg).yy_buffer_stack.is_null() {
        *(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize)
    } else {
        ::core::ptr::null_mut::<yy_buffer_state>()
    }
        .is_null()
    {
        *(*yyg).yy_c_buf_p = (*yyg).yy_hold_char;
        (**(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize))
            .yy_buf_pos = (*yyg).yy_c_buf_p;
        (**(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize))
            .yy_n_chars = (*yyg).yy_n_chars;
    }
    *(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize) = new_buffer;
    hlsl_yy_load_buffer_state(yyscanner);
    (*yyg).yy_did_buffer_switch_on_eof = 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn hlsl_yy_load_buffer_state(mut yyscanner: yyscan_t) {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    (*yyg).yy_n_chars = (**(*yyg)
        .yy_buffer_stack
        .offset((*yyg).yy_buffer_stack_top as isize))
        .yy_n_chars;
    (*yyg).yy_c_buf_p = (**(*yyg)
        .yy_buffer_stack
        .offset((*yyg).yy_buffer_stack_top as isize))
        .yy_buf_pos;
    (*yyg).yytext_r = (*yyg).yy_c_buf_p;
    (*yyg).yyin_r = (**(*yyg)
        .yy_buffer_stack
        .offset((*yyg).yy_buffer_stack_top as isize))
        .yy_input_file;
    (*yyg).yy_hold_char = *(*yyg).yy_c_buf_p;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_yy_create_buffer(
    mut file: *mut FILE,
    mut size: ::core::ffi::c_int,
    mut yyscanner: yyscan_t,
) -> YY_BUFFER_STATE {
    let mut b: YY_BUFFER_STATE = ::core::ptr::null_mut::<yy_buffer_state>();
    b = hlsl_yyalloc(::core::mem::size_of::<yy_buffer_state>(), yyscanner)
        as YY_BUFFER_STATE;
    if b.is_null() {
        yy_fatal_error(
            b"out of dynamic memory in yy_create_buffer()\0".as_ptr()
                as *const ::core::ffi::c_char,
            yyscanner,
        );
    }
    (*b).yy_buf_size = size;
    (*b).yy_ch_buf = hlsl_yyalloc(
        ((*b).yy_buf_size + 2 as ::core::ffi::c_int) as yy_size_t,
        yyscanner,
    ) as *mut ::core::ffi::c_char;
    if (*b).yy_ch_buf.is_null() {
        yy_fatal_error(
            b"out of dynamic memory in yy_create_buffer()\0".as_ptr()
                as *const ::core::ffi::c_char,
            yyscanner,
        );
    }
    (*b).yy_is_our_buffer = 1 as ::core::ffi::c_int;
    hlsl_yy_init_buffer(b, file, yyscanner);
    return b;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_yy_delete_buffer(
    mut b: YY_BUFFER_STATE,
    mut yyscanner: yyscan_t,
) {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    if b.is_null() {
        return;
    }
    if b
        == if !(*yyg).yy_buffer_stack.is_null() {
            *(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize)
        } else {
            ::core::ptr::null_mut::<yy_buffer_state>()
        }
    {
        *(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize) = ::core::ptr::null_mut::<
            yy_buffer_state,
        >();
    }
    if (*crate::required(b)).yy_is_our_buffer != 0 {
        hlsl_yyfree((*crate::required(b)).yy_ch_buf as *mut ::core::ffi::c_void, yyscanner);
    }
    hlsl_yyfree(b as *mut ::core::ffi::c_void, yyscanner);
}
unsafe extern "C" fn hlsl_yy_init_buffer(
    mut b: YY_BUFFER_STATE,
    mut file: *mut FILE,
    mut yyscanner: yyscan_t,
) {
    let mut oerrno: ::core::ffi::c_int = *__errno_location();
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    hlsl_yy_flush_buffer(b, yyscanner);
    (*crate::required(b)).yy_input_file = file;
    (*crate::required(b)).yy_fill_buffer = 1 as ::core::ffi::c_int;
    if b
        != if !(*yyg).yy_buffer_stack.is_null() {
            *(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize)
        } else {
            ::core::ptr::null_mut::<yy_buffer_state>()
        }
    {
        (*crate::required(b)).yy_bs_lineno = 1 as ::core::ffi::c_int;
        (*crate::required(b)).yy_bs_column = 0 as ::core::ffi::c_int;
    }
    (*crate::required(b)).yy_is_interactive = 0 as ::core::ffi::c_int;
    *__errno_location() = oerrno;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_yy_flush_buffer(
    mut b: YY_BUFFER_STATE,
    mut yyscanner: yyscan_t,
) {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    if b.is_null() {
        return;
    }
    (*crate::required(b)).yy_n_chars = 0 as ::core::ffi::c_int;
    *(*crate::required(b)).yy_ch_buf.offset(0isize) = YY_END_OF_BUFFER_CHAR as ::core::ffi::c_char;
    *(*crate::required(b)).yy_ch_buf.offset(1isize) = YY_END_OF_BUFFER_CHAR as ::core::ffi::c_char;
    (*crate::required(b)).yy_buf_pos = (*crate::required(b)).yy_ch_buf.offset(0isize);
    (*crate::required(b)).yy_at_bol = 1 as ::core::ffi::c_int;
    (*crate::required(b)).yy_buffer_status = YY_BUFFER_NEW;
    if b
        == if !(*yyg).yy_buffer_stack.is_null() {
            *(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize)
        } else {
            ::core::ptr::null_mut::<yy_buffer_state>()
        }
    {
        hlsl_yy_load_buffer_state(yyscanner);
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_yypush_buffer_state(
    mut new_buffer: YY_BUFFER_STATE,
    mut yyscanner: yyscan_t,
) {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    if new_buffer.is_null() {
        return;
    }
    hlsl_yyensure_buffer_stack(yyscanner);
    if !if !(*yyg).yy_buffer_stack.is_null() {
        *(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize)
    } else {
        ::core::ptr::null_mut::<yy_buffer_state>()
    }
        .is_null()
    {
        *(*yyg).yy_c_buf_p = (*yyg).yy_hold_char;
        (**(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize))
            .yy_buf_pos = (*yyg).yy_c_buf_p;
        (**(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize))
            .yy_n_chars = (*yyg).yy_n_chars;
    }
    if !if !(*yyg).yy_buffer_stack.is_null() {
        *(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize)
    } else {
        ::core::ptr::null_mut::<yy_buffer_state>()
    }
        .is_null()
    {
        (*yyg).yy_buffer_stack_top = (*yyg).yy_buffer_stack_top.wrapping_add(1);
    }
    *(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize) = new_buffer;
    hlsl_yy_load_buffer_state(yyscanner);
    (*yyg).yy_did_buffer_switch_on_eof = 1 as ::core::ffi::c_int;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_yypop_buffer_state(mut yyscanner: yyscan_t) {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    if if !(*yyg).yy_buffer_stack.is_null() {
        *(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize)
    } else {
        ::core::ptr::null_mut::<yy_buffer_state>()
    }
        .is_null()
    {
        return;
    }
    hlsl_yy_delete_buffer(
        if !(*yyg).yy_buffer_stack.is_null() {
            *(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize)
        } else {
            ::core::ptr::null_mut::<yy_buffer_state>()
        },
        yyscanner,
    );
    *(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize) = ::core::ptr::null_mut::<
        yy_buffer_state,
    >();
    if (*yyg).yy_buffer_stack_top > 0 as size_t {
        (*yyg).yy_buffer_stack_top = (*yyg).yy_buffer_stack_top.wrapping_sub(1);
    }
    if !if !(*yyg).yy_buffer_stack.is_null() {
        *(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize)
    } else {
        ::core::ptr::null_mut::<yy_buffer_state>()
    }
        .is_null()
    {
        hlsl_yy_load_buffer_state(yyscanner);
        (*yyg).yy_did_buffer_switch_on_eof = 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn hlsl_yyensure_buffer_stack(mut yyscanner: yyscan_t) {
    let mut num_to_alloc: yy_size_t = 0;
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    if (*yyg).yy_buffer_stack.is_null() {
        num_to_alloc = 1 as yy_size_t;
        (*yyg).yy_buffer_stack = hlsl_yyalloc(
            num_to_alloc.wrapping_mul(::core::mem::size_of::<*mut yy_buffer_state>()),
            yyscanner,
        ) as *mut *mut yy_buffer_state as *mut YY_BUFFER_STATE;
        if (*yyg).yy_buffer_stack.is_null() {
            yy_fatal_error(
                b"out of dynamic memory in yyensure_buffer_stack()\0".as_ptr()
                    as *const ::core::ffi::c_char,
                yyscanner,
            );
        }
        memset(
            (*yyg).yy_buffer_stack as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            num_to_alloc.wrapping_mul(::core::mem::size_of::<*mut yy_buffer_state>()),
        );
        (*yyg).yy_buffer_stack_max = num_to_alloc as size_t;
        (*yyg).yy_buffer_stack_top = 0 as size_t;
        return;
    }
    if (*yyg).yy_buffer_stack_top >= (*yyg).yy_buffer_stack_max.wrapping_sub(1 as size_t)
    {
        let mut grow_size: yy_size_t = 8 as yy_size_t;
        num_to_alloc = (*yyg).yy_buffer_stack_max.wrapping_add(grow_size) as yy_size_t;
        (*yyg).yy_buffer_stack = hlsl_yyrealloc(
            (*yyg).yy_buffer_stack as *mut ::core::ffi::c_void,
            num_to_alloc.wrapping_mul(::core::mem::size_of::<*mut yy_buffer_state>()),
            yyscanner,
        ) as *mut *mut yy_buffer_state as *mut YY_BUFFER_STATE;
        if (*yyg).yy_buffer_stack.is_null() {
            yy_fatal_error(
                b"out of dynamic memory in yyensure_buffer_stack()\0".as_ptr()
                    as *const ::core::ffi::c_char,
                yyscanner,
            );
        }
        memset(
            (*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_max as isize)
                as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            grow_size.wrapping_mul(::core::mem::size_of::<*mut yy_buffer_state>()),
        );
        (*yyg).yy_buffer_stack_max = num_to_alloc as size_t;
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_yy_scan_buffer(
    mut base: *mut ::core::ffi::c_char,
    mut size: yy_size_t,
    mut yyscanner: yyscan_t,
) -> YY_BUFFER_STATE {
    let mut b: YY_BUFFER_STATE = ::core::ptr::null_mut::<yy_buffer_state>();
    if size < 2 as yy_size_t
        || *base.offset(size.wrapping_sub(2 as yy_size_t) as isize) as ::core::ffi::c_int
            != YY_END_OF_BUFFER_CHAR
        || *base.offset(size.wrapping_sub(1 as yy_size_t) as isize) as ::core::ffi::c_int
            != YY_END_OF_BUFFER_CHAR
    {
        return ::core::ptr::null_mut::<yy_buffer_state>();
    }
    b = hlsl_yyalloc(::core::mem::size_of::<yy_buffer_state>(), yyscanner)
        as YY_BUFFER_STATE;
    if b.is_null() {
        yy_fatal_error(
            b"out of dynamic memory in yy_scan_buffer()\0".as_ptr()
                as *const ::core::ffi::c_char,
            yyscanner,
        );
    }
    (*b).yy_buf_size = size.wrapping_sub(2 as yy_size_t) as ::core::ffi::c_int;
    (*b).yy_ch_buf = base;
    (*b).yy_buf_pos = (*b).yy_ch_buf;
    (*b).yy_is_our_buffer = 0 as ::core::ffi::c_int;
    (*b).yy_input_file = ::core::ptr::null_mut::<FILE>();
    (*b).yy_n_chars = (*b).yy_buf_size;
    (*b).yy_is_interactive = 0 as ::core::ffi::c_int;
    (*b).yy_at_bol = 1 as ::core::ffi::c_int;
    (*b).yy_fill_buffer = 0 as ::core::ffi::c_int;
    (*b).yy_buffer_status = YY_BUFFER_NEW;
    hlsl_yy_switch_to_buffer(b, yyscanner);
    return b;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_yy_scan_string(
    mut yystr: *const ::core::ffi::c_char,
    mut yyscanner: yyscan_t,
) -> YY_BUFFER_STATE {
    return hlsl_yy_scan_bytes(yystr, strlen(yystr) as ::core::ffi::c_int, yyscanner);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_yy_scan_bytes(
    mut yybytes: *const ::core::ffi::c_char,
    mut _yybytes_len: ::core::ffi::c_int,
    mut yyscanner: yyscan_t,
) -> YY_BUFFER_STATE {
    let mut b: YY_BUFFER_STATE = ::core::ptr::null_mut::<yy_buffer_state>();
    let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut n: yy_size_t = 0;
    let mut i: ::core::ffi::c_int = 0;
    n = (_yybytes_len + 2 as ::core::ffi::c_int) as yy_size_t;
    buf = hlsl_yyalloc(n, yyscanner) as *mut ::core::ffi::c_char;
    if buf.is_null() {
        yy_fatal_error(
            b"out of dynamic memory in yy_scan_bytes()\0".as_ptr()
                as *const ::core::ffi::c_char,
            yyscanner,
        );
    }
    i = 0 as ::core::ffi::c_int;
    while i < _yybytes_len {
        *buf.offset(i as isize) = *yybytes.offset(i as isize);
        i += 1;
    }
    *buf.offset((_yybytes_len + 1 as ::core::ffi::c_int) as isize) = YY_END_OF_BUFFER_CHAR
        as ::core::ffi::c_char;
    *buf.offset(_yybytes_len as isize) = *buf
        .offset((_yybytes_len + 1 as ::core::ffi::c_int) as isize);
    b = hlsl_yy_scan_buffer(buf, n, yyscanner);
    if b.is_null() {
        yy_fatal_error(
            b"bad buffer in yy_scan_bytes()\0".as_ptr() as *const ::core::ffi::c_char,
            yyscanner,
        );
    }
    (*crate::required(b)).yy_is_our_buffer = 1 as ::core::ffi::c_int;
    return b;
}
pub const YY_EXIT_FAILURE: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
unsafe extern "C" fn yy_fatal_error(
    mut msg: *const ::core::ffi::c_char,
    mut yyscanner: yyscan_t,
) -> ! {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    fprintf(stderr, b"%s\n\0".as_ptr() as *const ::core::ffi::c_char, msg);
    exit(YY_EXIT_FAILURE);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_yyget_extra(mut yyscanner: yyscan_t) -> *mut hlsl_ctx {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    return (*yyg).yyextra_r;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_yyget_lineno(
    mut yyscanner: yyscan_t,
) -> ::core::ffi::c_int {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    if if !(*yyg).yy_buffer_stack.is_null() {
        *(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize)
    } else {
        ::core::ptr::null_mut::<yy_buffer_state>()
    }
        .is_null()
    {
        return 0 as ::core::ffi::c_int;
    }
    return (**(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize))
        .yy_bs_lineno;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_yyget_column(
    mut yyscanner: yyscan_t,
) -> ::core::ffi::c_int {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    if if !(*yyg).yy_buffer_stack.is_null() {
        *(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize)
    } else {
        ::core::ptr::null_mut::<yy_buffer_state>()
    }
        .is_null()
    {
        return 0 as ::core::ffi::c_int;
    }
    return (**(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize))
        .yy_bs_column;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_yyget_in(mut yyscanner: yyscan_t) -> *mut FILE {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    return (*yyg).yyin_r;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_yyget_out(mut yyscanner: yyscan_t) -> *mut FILE {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    return (*yyg).yyout_r;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_yyget_leng(mut yyscanner: yyscan_t) -> ::core::ffi::c_int {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    return (*yyg).yyleng_r;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_yyget_text(
    mut yyscanner: yyscan_t,
) -> *mut ::core::ffi::c_char {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    return (*yyg).yytext_r;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_yyset_extra(
    mut user_defined: *mut hlsl_ctx,
    mut yyscanner: yyscan_t,
) {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    (*yyg).yyextra_r = user_defined;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_yyset_lineno(
    mut _line_number: ::core::ffi::c_int,
    mut yyscanner: yyscan_t,
) {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    if if !(*yyg).yy_buffer_stack.is_null() {
        *(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize)
    } else {
        ::core::ptr::null_mut::<yy_buffer_state>()
    }
        .is_null()
    {
        yy_fatal_error(
            b"yyset_lineno called with no buffer\0".as_ptr()
                as *const ::core::ffi::c_char,
            yyscanner,
        );
    }
    (**(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize))
        .yy_bs_lineno = _line_number;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_yyset_column(
    mut _column_no: ::core::ffi::c_int,
    mut yyscanner: yyscan_t,
) {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    if if !(*yyg).yy_buffer_stack.is_null() {
        *(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize)
    } else {
        ::core::ptr::null_mut::<yy_buffer_state>()
    }
        .is_null()
    {
        yy_fatal_error(
            b"yyset_column called with no buffer\0".as_ptr()
                as *const ::core::ffi::c_char,
            yyscanner,
        );
    }
    (**(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize))
        .yy_bs_column = _column_no;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_yyset_in(mut _in_str: *mut FILE, mut yyscanner: yyscan_t) {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    (*yyg).yyin_r = _in_str;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_yyset_out(
    mut _out_str: *mut FILE,
    mut yyscanner: yyscan_t,
) {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    (*yyg).yyout_r = _out_str;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_yyget_debug(
    mut yyscanner: yyscan_t,
) -> ::core::ffi::c_int {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    return (*yyg).yy_flex_debug_r;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_yyset_debug(
    mut _bdebug: ::core::ffi::c_int,
    mut yyscanner: yyscan_t,
) {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    (*yyg).yy_flex_debug_r = _bdebug;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_yyget_lval(mut yyscanner: yyscan_t) -> *mut HLSL_YYSTYPE {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    return (*yyg).yylval_r;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_yyset_lval(
    mut yylval_param: *mut HLSL_YYSTYPE,
    mut yyscanner: yyscan_t,
) {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    (*yyg).yylval_r = yylval_param;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_yyget_lloc(
    mut yyscanner: yyscan_t,
) -> *mut vkd3d_shader_location {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    return (*yyg).yylloc_r;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_yyset_lloc(
    mut yylloc_param: *mut vkd3d_shader_location,
    mut yyscanner: yyscan_t,
) {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    (*yyg).yylloc_r = yylloc_param;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_yylex_init(
    mut ptr_yy_globals: *mut yyscan_t,
) -> ::core::ffi::c_int {
    if ptr_yy_globals.is_null() {
        *__errno_location() = EINVAL;
        return 1 as ::core::ffi::c_int;
    }
    *ptr_yy_globals = hlsl_yyalloc(::core::mem::size_of::<yyguts_t>(), NULL);
    if (*ptr_yy_globals).is_null() {
        *__errno_location() = ENOMEM;
        return 1 as ::core::ffi::c_int;
    }
    memset(*ptr_yy_globals, 0 as ::core::ffi::c_int, ::core::mem::size_of::<yyguts_t>());
    return yy_init_globals(*ptr_yy_globals);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_yylex_init_extra(
    mut yy_user_defined: *mut hlsl_ctx,
    mut ptr_yy_globals: *mut yyscan_t,
) -> ::core::ffi::c_int {
    let mut dummy_yyguts: yyguts_t = yyguts_t {
        yyextra_r: ::core::ptr::null_mut::<hlsl_ctx>(),
        yyin_r: ::core::ptr::null_mut::<FILE>(),
        yyout_r: ::core::ptr::null_mut::<FILE>(),
        yy_buffer_stack_top: 0,
        yy_buffer_stack_max: 0,
        yy_buffer_stack: ::core::ptr::null_mut::<YY_BUFFER_STATE>(),
        yy_hold_char: 0,
        yy_n_chars: 0,
        yyleng_r: 0,
        yy_c_buf_p: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        yy_init: 0,
        yy_start: 0,
        yy_did_buffer_switch_on_eof: 0,
        yy_start_stack_ptr: 0,
        yy_start_stack_depth: 0,
        yy_start_stack: ::core::ptr::null_mut::<::core::ffi::c_int>(),
        yy_last_accepting_state: 0,
        yy_last_accepting_cpos: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        yylineno_r: 0,
        yy_flex_debug_r: 0,
        yytext_r: ::core::ptr::null_mut::<::core::ffi::c_char>(),
        yy_more_flag: 0,
        yy_more_len: 0,
        yylval_r: ::core::ptr::null_mut::<HLSL_YYSTYPE>(),
        yylloc_r: ::core::ptr::null_mut::<vkd3d_shader_location>(),
    };
    hlsl_yyset_extra(yy_user_defined, &raw mut dummy_yyguts as yyscan_t);
    if ptr_yy_globals.is_null() {
        *__errno_location() = EINVAL;
        return 1 as ::core::ffi::c_int;
    }
    *ptr_yy_globals = hlsl_yyalloc(
        ::core::mem::size_of::<yyguts_t>(),
        &raw mut dummy_yyguts as yyscan_t,
    );
    if (*ptr_yy_globals).is_null() {
        *__errno_location() = ENOMEM;
        return 1 as ::core::ffi::c_int;
    }
    memset(*ptr_yy_globals, 0 as ::core::ffi::c_int, ::core::mem::size_of::<yyguts_t>());
    hlsl_yyset_extra(yy_user_defined, *ptr_yy_globals);
    return yy_init_globals(*ptr_yy_globals);
}
unsafe extern "C" fn yy_init_globals(mut yyscanner: yyscan_t) -> ::core::ffi::c_int {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    (*yyg).yy_buffer_stack = ::core::ptr::null_mut::<YY_BUFFER_STATE>();
    (*yyg).yy_buffer_stack_top = 0 as size_t;
    (*yyg).yy_buffer_stack_max = 0 as size_t;
    (*yyg).yy_c_buf_p = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*yyg).yy_init = 0 as ::core::ffi::c_int;
    (*yyg).yy_start = 0 as ::core::ffi::c_int;
    (*yyg).yy_start_stack_ptr = 0 as ::core::ffi::c_int;
    (*yyg).yy_start_stack_depth = 0 as ::core::ffi::c_int;
    (*yyg).yy_start_stack = ::core::ptr::null_mut::<::core::ffi::c_int>();
    (*yyg).yyin_r = ::core::ptr::null_mut::<FILE>();
    (*yyg).yyout_r = ::core::ptr::null_mut::<FILE>();
    return 0 as ::core::ffi::c_int;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_yylex_destroy(
    mut yyscanner: yyscan_t,
) -> ::core::ffi::c_int {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    while !if !(*yyg).yy_buffer_stack.is_null() {
        *(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize)
    } else {
        ::core::ptr::null_mut::<yy_buffer_state>()
    }
        .is_null()
    {
        hlsl_yy_delete_buffer(
            if !(*yyg).yy_buffer_stack.is_null() {
                *(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize)
            } else {
                ::core::ptr::null_mut::<yy_buffer_state>()
            },
            yyscanner,
        );
        *(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize) = ::core::ptr::null_mut::<
            yy_buffer_state,
        >();
        hlsl_yypop_buffer_state(yyscanner);
    }
    hlsl_yyfree((*yyg).yy_buffer_stack as *mut ::core::ffi::c_void, yyscanner);
    (*yyg).yy_buffer_stack = ::core::ptr::null_mut::<YY_BUFFER_STATE>();
    hlsl_yyfree((*yyg).yy_start_stack as *mut ::core::ffi::c_void, yyscanner);
    (*yyg).yy_start_stack = ::core::ptr::null_mut::<::core::ffi::c_int>();
    yy_init_globals(yyscanner);
    hlsl_yyfree(yyscanner, yyscanner);
    yyscanner = NULL as yyscan_t;
    return 0 as ::core::ffi::c_int;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_yyalloc(
    mut size: yy_size_t,
    mut yyscanner: yyscan_t,
) -> *mut ::core::ffi::c_void {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    return malloc(size);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_yyrealloc(
    mut ptr: *mut ::core::ffi::c_void,
    mut size: yy_size_t,
    mut yyscanner: yyscan_t,
) -> *mut ::core::ffi::c_void {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    return realloc(ptr, size);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hlsl_yyfree(
    mut ptr: *mut ::core::ffi::c_void,
    mut yyscanner: yyscan_t,
) {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    free(ptr as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void);
}
