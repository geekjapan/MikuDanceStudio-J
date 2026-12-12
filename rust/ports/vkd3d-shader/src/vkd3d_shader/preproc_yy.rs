unsafe extern "C" {
    unsafe fn __ctype_b_loc() -> *mut *const ::core::ffi::c_ushort;
    #[link_name = "c2rust_internal_varargs_vkd3d_debug_channel_printf"]
    unsafe fn vkd3d_debug_channel_printf(
        channel: *mut vkd3d_debug_channel,
        vkd3d_dbg_env_name: *const ::core::ffi::c_char,
        cls: vkd3d_debug_class,
        function: *const ::core::ffi::c_char,
        fmt: *const ::core::ffi::c_char,
        _: *const crate::c2rust_stable_varargs::Slot,
    );
    unsafe fn debugstr_a(str: *const ::core::ffi::c_char) -> *const ::core::ffi::c_char;
    unsafe fn vkd3d_array_reserve(
        elements: *mut *mut ::core::ffi::c_void,
        capacity: *mut size_t,
        element_count: size_t,
        element_size: size_t,
    ) -> bool;
    unsafe fn vkd3d_string_buffer_cleanup(buffer: *mut vkd3d_string_buffer);
    unsafe fn vkd3d_string_buffer_init(buffer: *mut vkd3d_string_buffer);
    #[link_name = "c2rust_internal_varargs_vkd3d_string_buffer_printf"]
    unsafe fn vkd3d_string_buffer_printf(
        buffer: *mut vkd3d_string_buffer,
        format: *const ::core::ffi::c_char,
        _: *const crate::c2rust_stable_varargs::Slot,
    ) -> ::core::ffi::c_int;
    unsafe fn vkd3d_string_buffer_trace_(
        buffer: *const vkd3d_string_buffer,
        function: *const ::core::ffi::c_char,
    );
    unsafe fn vkd3d_shader_code_from_string_buffer(
        code: *mut vkd3d_shader_code,
        buffer: *mut vkd3d_string_buffer,
    );
    unsafe fn preproc_add_macro(
        ctx: *mut preproc_ctx,
        loc: *const vkd3d_shader_location,
        name: *mut ::core::ffi::c_char,
        arg_names: *mut *mut ::core::ffi::c_char,
        arg_count: size_t,
        body_loc: *const vkd3d_shader_location,
        body: *mut vkd3d_string_buffer,
    ) -> bool;
    unsafe fn preproc_close_include(
        ctx: *mut preproc_ctx,
        code: *const vkd3d_shader_code,
    );
    unsafe fn preproc_find_macro(
        ctx: *mut preproc_ctx,
        name: *const ::core::ffi::c_char,
    ) -> *mut preproc_macro;
    unsafe fn preproc_free_macro(r#macro: *mut preproc_macro);
    #[link_name = "c2rust_internal_varargs_preproc_warning_"]
    unsafe fn preproc_warning_(
        ctx: *mut preproc_ctx,
        loc: *const vkd3d_shader_location,
        error: vkd3d_shader_error,
        function: *const ::core::ffi::c_char,
        format: *const ::core::ffi::c_char,
        _: *const crate::c2rust_stable_varargs::Slot,
    );
    unsafe fn preproc_yyparse(
        scanner: *mut ::core::ffi::c_void,
        ctx: *mut preproc_ctx,
    ) -> ::core::ffi::c_int;
    static mut stdin: *mut FILE;
    static mut stdout: *mut FILE;
    static mut stderr: *mut FILE;
    unsafe fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    unsafe fn sprintf(
        __s: *mut ::core::ffi::c_char,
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
    unsafe fn strchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    unsafe fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    unsafe fn __errno_location() -> *mut ::core::ffi::c_int;
    unsafe fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    unsafe fn calloc(__nmemb: size_t, __size: size_t) -> *mut ::core::ffi::c_void;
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
pub type int16_t = i16;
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
    pub yyextra_r: *mut preproc_ctx,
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
    pub yylval_r: *mut PREPROC_YYSTYPE,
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
pub union PREPROC_YYSTYPE {
    pub string: *mut ::core::ffi::c_char,
    pub const_string: *const ::core::ffi::c_char,
    pub integer: uint32_t,
    pub string_buffer: vkd3d_string_buffer,
    pub arg_names: parse_arg_names,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct parse_arg_names {
    pub args: *mut *mut ::core::ffi::c_char,
    pub count: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_string_buffer {
    pub buffer: *mut ::core::ffi::c_char,
    pub buffer_size: size_t,
    pub content_size: size_t,
}
pub type yy_state_type = ::core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct preproc_ctx {
    pub preprocess_info: *const vkd3d_shader_preprocess_info,
    pub scanner: *mut ::core::ffi::c_void,
    pub message_context: *mut vkd3d_shader_message_context,
    pub buffer: vkd3d_string_buffer,
    pub file_stack: *mut preproc_file,
    pub file_count: size_t,
    pub file_stack_size: size_t,
    pub expansion_stack: *mut preproc_expansion,
    pub expansion_count: size_t,
    pub expansion_stack_size: size_t,
    pub macros: rb_tree,
    pub text_func: preproc_func_state,
    pub directive_func: preproc_func_state,
    pub current_directive: ::core::ffi::c_int,
    pub lookahead_token: ::core::ffi::c_int,
    pub last_was_newline: bool,
    pub last_was_defined: bool,
    pub error: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct preproc_func_state {
    pub r#macro: *const preproc_macro,
    pub arg_count: size_t,
    pub state: C2Rust_Unnamed,
    pub paren_depth: ::core::ffi::c_uint,
    pub arg_values: *mut preproc_text,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct preproc_text {
    pub text: vkd3d_string_buffer,
    pub location: vkd3d_shader_location,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct C2Rust_Unnamed(pub ::core::ffi::c_uint);
impl C2Rust_Unnamed {
    pub const STATE_NONE: Self = Self(0);
    pub const STATE_IDENTIFIER: Self = Self(1);
    pub const STATE_ARGS: Self = Self(2);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct preproc_macro {
    pub entry: rb_entry,
    pub name: *mut ::core::ffi::c_char,
    pub arg_names: *mut *mut ::core::ffi::c_char,
    pub arg_count: size_t,
    pub body: preproc_text,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct rb_entry {
    pub parent: *mut rb_entry,
    pub left: *mut rb_entry,
    pub right: *mut rb_entry,
    pub flags: ::core::ffi::c_uint,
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
pub struct preproc_expansion {
    pub buffer: preproc_buffer,
    pub text: *const preproc_text,
    pub arg_values: *mut preproc_text,
    pub r#macro: *const preproc_macro,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct preproc_buffer {
    pub lexer_buffer: *mut ::core::ffi::c_void,
    pub location: vkd3d_shader_location,
    pub eof: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct preproc_file {
    pub buffer: preproc_buffer,
    pub code: vkd3d_shader_code,
    pub filename: *mut ::core::ffi::c_char,
    pub if_stack: *mut preproc_if_state,
    pub if_count: size_t,
    pub if_stack_size: size_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct preproc_if_state {
    pub current_true: bool,
    pub seen_true: bool,
    pub seen_else: bool,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_code {
    pub code: *const ::core::ffi::c_void,
    pub size: size_t,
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
pub struct vkd3d_shader_preprocess_info {
    pub r#type: vkd3d_shader_structure_type,
    pub next: *const ::core::ffi::c_void,
    pub macros: *const vkd3d_shader_macro,
    pub macro_count: ::core::ffi::c_uint,
    pub pfn_open_include: PFN_vkd3d_shader_open_include,
    pub pfn_close_include: PFN_vkd3d_shader_close_include,
    pub include_context: *mut ::core::ffi::c_void,
}
pub type PFN_vkd3d_shader_close_include = Option<
    unsafe extern "C" fn(*const vkd3d_shader_code, *mut ::core::ffi::c_void) -> (),
>;
pub type PFN_vkd3d_shader_open_include = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_char,
        bool,
        *const ::core::ffi::c_char,
        *mut ::core::ffi::c_void,
        *mut vkd3d_shader_code,
    ) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_shader_macro {
    pub name: *const ::core::ffi::c_char,
    pub value: *const ::core::ffi::c_char,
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
pub struct C2Rust_Unnamed_0(pub ::core::ffi::c_uint);
impl C2Rust_Unnamed_0 {
    pub const _ISupper: Self = Self(256);
    pub const _ISlower: Self = Self(512);
    pub const _ISalpha: Self = Self(1024);
    pub const _ISdigit: Self = Self(2048);
    pub const _ISxdigit: Self = Self(4096);
    pub const _ISspace: Self = Self(8192);
    pub const _ISprint: Self = Self(16384);
    pub const _ISgraph: Self = Self(32768);
    pub const _ISblank: Self = Self(1);
    pub const _IScntrl: Self = Self(2);
    pub const _ISpunct: Self = Self(4);
    pub const _ISalnum: Self = Self(8);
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
pub type rb_traverse_func = unsafe extern "C" fn(
    *mut rb_entry,
    *mut ::core::ffi::c_void,
) -> ();
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_struct {
    pub r#type: vkd3d_shader_structure_type,
    pub next: *const ::core::ffi::c_void,
}
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct preproc_yytokentype(pub ::core::ffi::c_int);
impl preproc_yytokentype {
    pub const PREPROC_YYEMPTY: Self = Self(-2);
    pub const PREPROC_YYEOF: Self = Self(0);
    pub const PREPROC_YYerror: Self = Self(256);
    pub const PREPROC_YYUNDEF: Self = Self(257);
    pub const T_HASHSTRING: Self = Self(258);
    pub const T_IDENTIFIER: Self = Self(259);
    pub const T_IDENTIFIER_PAREN: Self = Self(260);
    pub const T_INTEGER: Self = Self(261);
    pub const T_STRING: Self = Self(262);
    pub const T_TEXT: Self = Self(263);
    pub const T_NEWLINE: Self = Self(264);
    pub const T_DEFINE: Self = Self(265);
    pub const T_ERROR: Self = Self(266);
    pub const T_ELIF: Self = Self(267);
    pub const T_ELSE: Self = Self(268);
    pub const T_ENDIF: Self = Self(269);
    pub const T_IF: Self = Self(270);
    pub const T_IFDEF: Self = Self(271);
    pub const T_IFNDEF: Self = Self(272);
    pub const T_INCLUDE: Self = Self(273);
    pub const T_LINE: Self = Self(274);
    pub const T_PRAGMA: Self = Self(275);
    pub const T_UNDEF: Self = Self(276);
    pub const T_CONCAT: Self = Self(277);
    pub const T_LE: Self = Self(278);
    pub const T_GE: Self = Self(279);
    pub const T_EQ: Self = Self(280);
    pub const T_NE: Self = Self(281);
    pub const T_AND: Self = Self(282);
    pub const T_OR: Self = Self(283);
    pub const T_DEFINED: Self = Self(284);
}
pub const VKD3D_DEBUG_ENV_NAME: [::core::ffi::c_char; 19] = unsafe {
    ::core::mem::transmute::<
        [u8; 19],
        [::core::ffi::c_char; 19],
    >(*b"VKD3D_SHADER_DEBUG\0")
};
pub const r#true: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const r#false: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL_0: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<
    ::core::ffi::c_void,
>();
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
unsafe extern "C" fn preproc_get_top_file(
    mut ctx: *mut preproc_ctx,
) -> *mut preproc_file {
    if (*ctx).file_count == 0 {
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"preproc_get_top_file\0".as_ptr() as *const ::core::ffi::c_char,
            b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    pointer: (b"ctx->file_count\0".as_ptr()
                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    return (*ctx)
        .file_stack
        .offset((*ctx).file_count.wrapping_sub(1 as size_t) as isize);
}
unsafe extern "C" fn preproc_get_top_expansion(
    mut ctx: *mut preproc_ctx,
) -> *mut preproc_expansion {
    if (*ctx).expansion_count == 0 {
        return ::core::ptr::null_mut::<preproc_expansion>();
    }
    return (*ctx)
        .expansion_stack
        .offset((*ctx).expansion_count.wrapping_sub(1 as size_t) as isize);
}
pub const yywrap: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
unsafe extern "C" fn preproc_func_state_cleanup(mut f: *mut preproc_func_state) {
    let mut m: *const preproc_macro = (*f).r#macro;
    let mut i: size_t = 0;
    if !(*f).arg_values.is_null() {
        i = 0 as size_t;
        while i < (*m).arg_count {
            vkd3d_string_buffer_cleanup(
                &raw mut (*(*f).arg_values.offset(i as isize)).text,
            );
            i = i.wrapping_add(1);
        }
        free((*f).arg_values as *mut ::core::ffi::c_void);
        (*f).arg_values = ::core::ptr::null_mut::<preproc_text>();
    }
    (*f).state = C2Rust_Unnamed::STATE_NONE;
    (*f).arg_count = 0 as size_t;
    (*f).r#macro = ::core::ptr::null::<preproc_macro>();
}
unsafe extern "C" fn update_location(mut ctx: *mut preproc_ctx) {
    let mut buffer: *mut preproc_buffer = &raw mut (*(preproc_get_top_file
        as unsafe extern "C" fn(*mut preproc_ctx) -> *mut preproc_file)(ctx))
        .buffer;
    let mut i: ::core::ffi::c_uint = 0;
    let mut leng: ::core::ffi::c_uint = preproc_yyget_leng((*ctx).scanner)
        as ::core::ffi::c_uint;
    let mut text: *const ::core::ffi::c_char = preproc_yyget_text((*ctx).scanner);
    *preproc_yyget_lloc((*ctx).scanner) = (*buffer).location;
    i = 0 as ::core::ffi::c_uint;
    while i < leng {
        (*buffer).location.column = (*buffer).location.column.wrapping_add(1);
        if *text.offset(i as isize) as ::core::ffi::c_int == '\n' as ::core::ffi::c_int {
            (*buffer).location.column = 1 as ::core::ffi::c_uint;
            (*buffer).location.line = (*buffer).location.line.wrapping_add(1);
        }
        i = i.wrapping_add(1);
    }
}
pub const EINTR: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const ENOMEM: ::core::ffi::c_int = 12 as ::core::ffi::c_int;
pub const EINVAL: ::core::ffi::c_int = 22 as ::core::ffi::c_int;
pub const EOF: ::core::ffi::c_int = -1 as ::core::ffi::c_int;
unsafe extern "C" fn preproc_is_writing(mut ctx: *mut preproc_ctx) -> bool {
    let mut file: *const preproc_file = ::core::ptr::null::<preproc_file>();
    if (*ctx).file_count == 0 {
        return r#true != 0;
    }
    file = preproc_get_top_file(ctx);
    if (*file).if_count == 0 {
        return r#true != 0;
    }
    return (*(*file)
        .if_stack
        .offset((*file).if_count.wrapping_sub(1 as size_t) as isize))
        .current_true;
}
unsafe extern "C" fn should_concat(mut ctx: *mut preproc_ctx) -> bool {
    let mut r#macro: *const preproc_macro = ::core::ptr::null::<preproc_macro>();
    if (*ctx).expansion_count == 0 {
        return r#false != 0;
    }
    r#macro = (*(*ctx)
        .expansion_stack
        .offset((*ctx).expansion_count.wrapping_sub(1 as size_t) as isize))
        .r#macro as *const preproc_macro;
    return r#macro.is_null() || (*r#macro).arg_count != 0;
}
unsafe extern "C" fn preproc_get_top_buffer(
    mut ctx: *mut preproc_ctx,
) -> *mut preproc_buffer {
    if (*ctx).expansion_count != 0 {
        return &raw mut (*(*ctx)
            .expansion_stack
            .offset((*ctx).expansion_count.wrapping_sub(1 as size_t) as isize))
            .buffer;
    }
    if (*ctx).file_count != 0 {
        return &raw mut (*(*ctx)
            .file_stack
            .offset((*ctx).file_count.wrapping_sub(1 as size_t) as isize))
            .buffer;
    }
    return ::core::ptr::null_mut::<preproc_buffer>();
}
unsafe extern "C" fn preproc_pop_buffer(mut ctx: *mut preproc_ctx) {
    let mut buffer: *mut preproc_buffer = ::core::ptr::null_mut::<preproc_buffer>();
    if (*ctx).expansion_count != 0 {
        let mut exp: *mut preproc_expansion = (*ctx)
            .expansion_stack
            .offset((*ctx).expansion_count.wrapping_sub(1 as size_t) as isize);
        preproc_yy_delete_buffer(
            (*exp).buffer.lexer_buffer as YY_BUFFER_STATE,
            (*ctx).scanner,
        );
        if !(*exp).r#macro.is_null() {
            let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
            while (i as size_t) < (*(*exp).r#macro).arg_count {
                vkd3d_string_buffer_cleanup(
                    &raw mut (*(*exp).arg_values.offset(i as isize)).text,
                );
                i = i.wrapping_add(1);
            }
            free((*exp).arg_values as *mut ::core::ffi::c_void);
        }
        (*ctx).expansion_count = (*ctx).expansion_count.wrapping_sub(1);
        let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
        let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class,
            b"preproc_pop_buffer\0".as_ptr() as *const ::core::ffi::c_char,
            b"Expansion stack size is now %zu.\n\0".as_ptr()
                as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*ctx).expansion_count) as u64,
                },
            ]
                .as_ptr(),
        );
    } else {
        let mut file: *mut preproc_file = preproc_get_top_file(ctx);
        if (*ctx).file_count > 1 as size_t {
            preproc_close_include(ctx, &raw mut (*file).code);
        }
        if (*file).if_count != 0 {
            let loc: vkd3d_shader_location = vkd3d_shader_location {
                source_name: (*file).filename,
                line: 0,
                column: 0,
            };
            preproc_warning_(
                ctx,
                &raw const loc,
                vkd3d_shader_error::VKD3D_SHADER_WARNING_PP_UNTERMINATED_IF,
                b"preproc_pop_buffer\0".as_ptr() as *const ::core::ffi::c_char,
                b"Unterminated #if block.\0".as_ptr() as *const ::core::ffi::c_char,
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
            );
        }
        vkd3d_free((*file).if_stack as *mut ::core::ffi::c_void);
        vkd3d_free((*file).filename as *mut ::core::ffi::c_void);
        preproc_yy_delete_buffer(
            (*file).buffer.lexer_buffer as YY_BUFFER_STATE,
            (*ctx).scanner,
        );
        (*ctx).file_count = (*ctx).file_count.wrapping_sub(1);
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"preproc_pop_buffer\0".as_ptr() as *const ::core::ffi::c_char,
            b"File stack size is now %zu.\n\0".as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*ctx).file_count) as u64,
                },
            ]
                .as_ptr(),
        );
    }
    buffer = preproc_get_top_buffer(ctx);
    if !buffer.is_null() {
        preproc_yy_switch_to_buffer(
            (*crate::required(buffer)).lexer_buffer as YY_BUFFER_STATE,
            (*ctx).scanner,
        );
    }
}
unsafe extern "C" fn return_token(
    mut token: ::core::ffi::c_int,
    mut lval: *mut PREPROC_YYSTYPE,
    mut text: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    match token {
        258 | 259 | 260 | 261 | 262 | 263 => {
            (*lval).string = vkd3d_strdup(text);
            if (*lval).string.is_null() {
                return 0 as ::core::ffi::c_int;
            }
        }
        _ => {}
    }
    return token;
}
pub const YY_NULL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
unsafe extern "C" fn find_arg_expansion(
    mut ctx: *mut preproc_ctx,
    mut s: *const ::core::ffi::c_char,
) -> *const preproc_text {
    let mut exp: *mut preproc_expansion = ::core::ptr::null_mut::<preproc_expansion>();
    let mut i: ::core::ffi::c_uint = 0;
    exp = preproc_get_top_expansion(ctx);
    if !exp.is_null() && !(*crate::required(exp)).r#macro.is_null() {
        i = 0 as ::core::ffi::c_uint;
        while (i as size_t) < (*(*crate::required(exp)).r#macro).arg_count {
            if strcmp(s, *(*(*crate::required(exp)).r#macro).arg_names.offset(i as isize)) == 0 {
                return (*crate::required(exp)).arg_values.offset(i as isize);
            }
            i = i.wrapping_add(1);
        }
    }
    return ::core::ptr::null::<preproc_text>();
}
unsafe extern "C" fn preproc_text_add(
    mut text: *mut preproc_text,
    mut string: *const ::core::ffi::c_char,
) {
    vkd3d_string_buffer_printf(
        &raw mut (*crate::required(text)).text,
        b"%s\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (string) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
}
unsafe extern "C" fn preproc_push_expansion(
    mut ctx: *mut preproc_ctx,
    mut text: *const preproc_text,
    mut r#macro: *const preproc_macro,
    mut arg_values: *mut preproc_text,
) -> bool {
    let mut exp: *mut preproc_expansion = ::core::ptr::null_mut::<preproc_expansion>();
    if !vkd3d_array_reserve(
        &raw mut (*ctx).expansion_stack as *mut *mut ::core::ffi::c_void,
        &raw mut (*ctx).expansion_stack_size,
        (*ctx).expansion_count.wrapping_add(1 as size_t),
        ::core::mem::size_of::<preproc_expansion>(),
    ) {
        return r#false != 0;
    }
    let c2rust_fresh4 = (*ctx).expansion_count;
    (*ctx).expansion_count = (*ctx).expansion_count.wrapping_add(1);
    exp = (*ctx).expansion_stack.offset(c2rust_fresh4 as isize);
    (*exp).text = text;
    (*exp).buffer.lexer_buffer = preproc_yy_scan_bytes(
        (*crate::required(text)).text.buffer,
        (*crate::required(text)).text.content_size as ::core::ffi::c_int,
        (*ctx).scanner,
    ) as *mut ::core::ffi::c_void;
    (*exp).buffer.location = (*crate::required(text)).location;
    (*exp).buffer.eof = r#false != 0;
    (*exp).r#macro = r#macro as *const preproc_macro;
    (*exp).arg_values = arg_values;
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"preproc_push_expansion\0".as_ptr() as *const ::core::ffi::c_char,
        b"Expansion stack size is now %zu.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: ((*ctx).expansion_count) as u64,
            },
        ]
            .as_ptr(),
    );
    return r#true != 0;
}
pub const YY_END_OF_BUFFER_CHAR: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const YY_BUF_SIZE: ::core::ffi::c_int = 16384 as ::core::ffi::c_int;
unsafe extern "C" fn preproc_stringify(
    mut ctx: *mut preproc_ctx,
    mut buffer: *mut vkd3d_string_buffer,
    mut text: *const ::core::ffi::c_char,
) {
    let mut expansion: *const preproc_text = ::core::ptr::null::<preproc_text>();
    let mut p: *const ::core::ffi::c_char = text
        .offset(1 as ::core::ffi::c_int as isize);
    let mut i: ::core::ffi::c_uint = 0;
    while *p as ::core::ffi::c_int == ' ' as ::core::ffi::c_int
        || *p as ::core::ffi::c_int == '\t' as ::core::ffi::c_int
    {
        p = p.offset(1);
    }
    vkd3d_string_buffer_printf(
        buffer,
        b"\"\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
    expansion = find_arg_expansion(ctx, p);
    if !expansion.is_null() {
        let mut len: size_t = (*crate::required(expansion)).text.content_size;
        let mut start: size_t = 0 as size_t;
        while len != 0
            && !strchr(
                    b" \t\r\n\0".as_ptr() as *const ::core::ffi::c_char,
                    *(*crate::required(expansion))
                        .text
                        .buffer
                        .offset(len.wrapping_sub(1 as size_t) as isize)
                        as ::core::ffi::c_int,
                )
                .is_null()
        {
            len = len.wrapping_sub(1);
        }
        while start < len
            && !strchr(
                    b" \t\r\n\0".as_ptr() as *const ::core::ffi::c_char,
                    *(*crate::required(expansion)).text.buffer.offset(start as isize)
                        as ::core::ffi::c_int,
                )
                .is_null()
        {
            start = start.wrapping_add(1);
        }
        i = start as ::core::ffi::c_uint;
        while (i as size_t) < len {
            let mut c: ::core::ffi::c_char = *(*crate::required(expansion))
                .text
                .buffer
                .offset(i as isize);
            if c as ::core::ffi::c_int == '\\' as ::core::ffi::c_int
                || c as ::core::ffi::c_int == '"' as ::core::ffi::c_int
            {
                vkd3d_string_buffer_printf(
                    buffer,
                    b"\\\0".as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
            }
            vkd3d_string_buffer_printf(
                buffer,
                b"%c\0".as_ptr() as *const ::core::ffi::c_char,
                [
                    crate::c2rust_stable_varargs::Slot {
                        integer: (c as ::core::ffi::c_int) as u32 as u64,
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
                    pointer: (p) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
    }
    vkd3d_string_buffer_printf(
        buffer,
        b"\"\0".as_ptr() as *const ::core::ffi::c_char,
        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
    );
}
pub const EOB_ACT_CONTINUE_SCAN: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const EOB_ACT_END_OF_FILE: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const EOB_ACT_LAST_MATCH: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
#[unsafe(no_mangle)]
pub unsafe extern "C" fn preproc_yylex(
    mut lval: *mut PREPROC_YYSTYPE,
    mut lloc: *mut vkd3d_shader_location,
    mut scanner: yyscan_t,
) -> ::core::ffi::c_int {
    let mut ctx: *mut preproc_ctx = preproc_yyget_extra(scanner);
    's_8: loop {
        let mut func_state: *mut preproc_func_state = ::core::ptr::null_mut::<
            preproc_func_state,
        >();
        let mut text: *const ::core::ffi::c_char = ::core::ptr::null::<
            ::core::ffi::c_char,
        >();
        let mut token: ::core::ffi::c_int = 0;
        if (*ctx).lookahead_token != 0 {
            token = (*ctx).lookahead_token;
            text = preproc_yyget_text(scanner);
        } else {
            if (*crate::required(preproc_get_top_buffer(ctx))).eof {
                preproc_pop_buffer(ctx);
                if (*ctx).file_count == 0 {
                    return 0 as ::core::ffi::c_int;
                }
            }
            if (*ctx).file_count == 0 {
                let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
                let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                vkd3d_debug_channel_printf(
                    vkd3d_dbg_channel,
                    VKD3D_DEBUG_ENV_NAME.as_ptr(),
                    vkd3d_dbg_class,
                    b"preproc_yylex\0".as_ptr() as *const ::core::ffi::c_char,
                    b"Failed assertion: %s\n\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (b"ctx->file_count\0".as_ptr()
                                as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
            }
            token = preproc_lexer_lex(lval, lloc, scanner);
            if token == 0 {
                (*crate::required(preproc_get_top_buffer(ctx))).eof = r#true != 0;
                if (*ctx).expansion_count != 0 {
                    continue;
                }
                token = preproc_yytokentype::T_NEWLINE.0;
                text = b"\n\0".as_ptr() as *const ::core::ffi::c_char;
            } else {
                text = preproc_yyget_text(scanner);
            }
            if (*ctx).last_was_newline {
                match token {
                    265 | 267 | 268 | 269 | 266 | 270 | 271 | 272 | 273 | 274 | 275
                    | 276 => {
                        (*ctx).current_directive = token;
                    }
                    _ => {
                        (*ctx).current_directive = 0 as ::core::ffi::c_int;
                    }
                }
            }
            (*ctx).last_was_newline = token == preproc_yytokentype::T_NEWLINE.0;
        }
        if (*ctx).current_directive != 0 && token == preproc_yytokentype::T_DEFINED.0 {
            (*ctx).last_was_defined = r#true != 0;
        }
        func_state = (if (*ctx).current_directive != 0 {
            &raw mut (*ctx).directive_func
        } else {
            &raw mut (*ctx).text_func
        }) as *mut preproc_func_state;
        let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
        let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
        vkd3d_debug_channel_printf(
            vkd3d_dbg_channel_0,
            VKD3D_DEBUG_ENV_NAME.as_ptr(),
            vkd3d_dbg_class_0,
            b"preproc_yylex\0".as_ptr() as *const ::core::ffi::c_char,
            b"Parsing token %d%s, line %d, in directive %d, state %#x, string %s.\n\0"
                .as_ptr() as *const ::core::ffi::c_char,
            [
                crate::c2rust_stable_varargs::Slot {
                    integer: (token) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (if (*ctx).lookahead_token != 0 {
                        b" (lookahead)\0".as_ptr() as *const ::core::ffi::c_char
                    } else {
                        b"\0".as_ptr() as *const ::core::ffi::c_char
                    }) as *const ::core::ffi::c_void,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*lloc).line) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*ctx).current_directive) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    integer: ((*func_state).state.0) as u32 as u64,
                },
                crate::c2rust_stable_varargs::Slot {
                    pointer: (debugstr_a(text)) as *const ::core::ffi::c_void,
                },
            ]
                .as_ptr(),
        );
        (*ctx).lookahead_token = 0 as ::core::ffi::c_int;
        match (*ctx).current_directive {
            267 | 268 | 269 | 270 | 271 | 272 => {}
            _ => {
                if !preproc_is_writing(ctx) {
                    continue;
                }
            }
        }
        if (*ctx).current_directive == preproc_yytokentype::T_PRAGMA.0 {
            if token == preproc_yytokentype::T_PRAGMA.0 {
                vkd3d_string_buffer_printf(
                    &raw mut (*ctx).buffer,
                    b"#pragma \0".as_ptr() as *const ::core::ffi::c_char,
                    ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                );
            } else {
                vkd3d_string_buffer_printf(
                    &raw mut (*ctx).buffer,
                    b"%s\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: (text) as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
            }
        } else {
            match (*func_state).state {
                C2Rust_Unnamed::STATE_NONE => {
                    if token == preproc_yytokentype::T_CONCAT.0
                        && should_concat(ctx) as ::core::ffi::c_int != 0
                    {
                        while (*ctx).buffer.content_size != 0
                            && !strchr(
                                    b" \t\r\n\0".as_ptr() as *const ::core::ffi::c_char,
                                    *(*ctx)
                                        .buffer
                                        .buffer
                                        .offset(
                                            (*ctx).buffer.content_size.wrapping_sub(1 as size_t)
                                                as isize,
                                        ) as ::core::ffi::c_int,
                                )
                                .is_null()
                        {
                            (*ctx).buffer.content_size = (*ctx)
                                .buffer
                                .content_size
                                .wrapping_sub(1);
                        }
                    } else if token == preproc_yytokentype::T_HASHSTRING.0 {
                        let mut buffer: vkd3d_string_buffer = vkd3d_string_buffer {
                            buffer: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                            buffer_size: 0,
                            content_size: 0,
                        };
                        if (*ctx).current_directive != 0 {
                            return return_token(token, lval, text);
                        }
                        vkd3d_string_buffer_init(&raw mut buffer);
                        preproc_stringify(ctx, &raw mut buffer, text);
                        vkd3d_string_buffer_printf(
                            &raw mut (*ctx).buffer,
                            b"%s\0".as_ptr() as *const ::core::ffi::c_char,
                            [
                                crate::c2rust_stable_varargs::Slot {
                                    pointer: (buffer.buffer) as *const ::core::ffi::c_void,
                                },
                            ]
                                .as_ptr(),
                        );
                        vkd3d_string_buffer_cleanup(&raw mut buffer);
                    } else {
                        if token == preproc_yytokentype::T_IDENTIFIER.0
                            || token == preproc_yytokentype::T_IDENTIFIER_PAREN.0
                        {
                            let mut expansion: *const preproc_text = ::core::ptr::null::<
                                preproc_text,
                            >();
                            let mut r#macro: *mut preproc_macro = ::core::ptr::null_mut::<
                                preproc_macro,
                            >();
                            match (*ctx).current_directive {
                                265 | 271 | 272 | 276 => {
                                    return return_token(token, lval, text);
                                }
                                270 | 267 => {
                                    if (*ctx).last_was_defined {
                                        (*ctx).last_was_defined = r#false != 0;
                                        return return_token(token, lval, text);
                                    }
                                }
                                _ => {}
                            }
                            expansion = find_arg_expansion(ctx, text);
                            if !expansion.is_null() {
                                preproc_push_expansion(
                                    ctx,
                                    expansion,
                                    ::core::ptr::null::<preproc_macro>(),
                                    ::core::ptr::null_mut::<preproc_text>(),
                                );
                                continue;
                            } else {
                                r#macro = preproc_find_macro(ctx, text);
                                if !r#macro.is_null() {
                                    if (*r#macro).arg_count == 0 {
                                        preproc_push_expansion(
                                            ctx,
                                            &raw mut (*r#macro).body,
                                            r#macro,
                                            ::core::ptr::null_mut::<preproc_text>(),
                                        );
                                    } else {
                                        (*func_state).state = C2Rust_Unnamed::STATE_IDENTIFIER;
                                        (*func_state).r#macro = r#macro;
                                    }
                                    continue;
                                } else if strcmp(
                                    text,
                                    b"__FILE__\0".as_ptr() as *const ::core::ffi::c_char,
                                ) == 0
                                {
                                    let mut file: *const preproc_file = preproc_get_top_file(
                                        ctx,
                                    );
                                    if (*ctx).current_directive != 0 {
                                        let mut string: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                                            ::core::ffi::c_char,
                                        >();
                                        string = vkd3d_malloc(
                                            strlen((*file).filename).wrapping_add(3 as size_t),
                                        ) as *mut ::core::ffi::c_char;
                                        if string.is_null() {
                                            return 0 as ::core::ffi::c_int;
                                        }
                                        sprintf(
                                            string,
                                            b"\"%s\"\0".as_ptr() as *const ::core::ffi::c_char,
                                            (*file).filename,
                                        );
                                        (*lval).string = string;
                                        return preproc_yytokentype::T_STRING.0;
                                    }
                                    if preproc_is_writing(ctx) {
                                        vkd3d_string_buffer_printf(
                                            &raw mut (*ctx).buffer,
                                            b"\"%s\" \0".as_ptr() as *const ::core::ffi::c_char,
                                            [
                                                crate::c2rust_stable_varargs::Slot {
                                                    pointer: ((*file).filename) as *const ::core::ffi::c_void,
                                                },
                                            ]
                                                .as_ptr(),
                                        );
                                    }
                                    continue;
                                } else if strcmp(
                                    text,
                                    b"__LINE__\0".as_ptr() as *const ::core::ffi::c_char,
                                ) == 0
                                {
                                    let mut file_0: *const preproc_file = preproc_get_top_file(
                                        ctx,
                                    );
                                    if (*ctx).current_directive != 0 {
                                        let mut string_0: [::core::ffi::c_char; 13] = [0; 13];
                                        sprintf(
                                            &raw mut string_0 as *mut ::core::ffi::c_char,
                                            b"%d\0".as_ptr() as *const ::core::ffi::c_char,
                                            (*file_0).buffer.location.line,
                                        );
                                        return return_token(
                                            preproc_yytokentype::T_INTEGER.0,
                                            lval,
                                            &raw mut string_0 as *mut ::core::ffi::c_char,
                                        );
                                    }
                                    if preproc_is_writing(ctx) {
                                        vkd3d_string_buffer_printf(
                                            &raw mut (*ctx).buffer,
                                            b"%d \0".as_ptr() as *const ::core::ffi::c_char,
                                            [
                                                crate::c2rust_stable_varargs::Slot {
                                                    integer: ((*file_0).buffer.location.line) as u32 as u64,
                                                },
                                            ]
                                                .as_ptr(),
                                        );
                                    }
                                    continue;
                                }
                            }
                        }
                        if (*ctx).current_directive != 0 {
                            return return_token(token, lval, text);
                        }
                        if *(*__ctype_b_loc())
                            .offset(*text.offset(0isize) as ::core::ffi::c_int as isize)
                            as ::core::ffi::c_int
                            & C2Rust_Unnamed_0::_ISspace.0 as ::core::ffi::c_int
                                as ::core::ffi::c_ushort as ::core::ffi::c_int != 0
                        {
                            vkd3d_string_buffer_printf(
                                &raw mut (*ctx).buffer,
                                b"%s\0".as_ptr() as *const ::core::ffi::c_char,
                                [
                                    crate::c2rust_stable_varargs::Slot {
                                        pointer: (text) as *const ::core::ffi::c_void,
                                    },
                                ]
                                    .as_ptr(),
                            );
                        } else {
                            vkd3d_string_buffer_printf(
                                &raw mut (*ctx).buffer,
                                b"%s \0".as_ptr() as *const ::core::ffi::c_char,
                                [
                                    crate::c2rust_stable_varargs::Slot {
                                        pointer: (text) as *const ::core::ffi::c_void,
                                    },
                                ]
                                    .as_ptr(),
                            );
                        }
                    }
                }
                C2Rust_Unnamed::STATE_IDENTIFIER => {
                    if token == '(' as ::core::ffi::c_int {
                        let mut arg_values: *mut preproc_text = ::core::ptr::null_mut::<
                            preproc_text,
                        >();
                        arg_values = calloc(
                            (*(*func_state).r#macro).arg_count,
                            ::core::mem::size_of::<preproc_text>(),
                        ) as *mut preproc_text;
                        if arg_values.is_null() {
                            return 0 as ::core::ffi::c_int;
                        }
                        let mut i: ::core::ffi::c_uint = 0 as ::core::ffi::c_uint;
                        while (i as size_t) < (*(*func_state).r#macro).arg_count {
                            vkd3d_string_buffer_init(
                                &raw mut (*arg_values.offset(i as isize)).text,
                            );
                            i = i.wrapping_add(1);
                        }
                        (*arg_values.offset(0isize)).location = *lloc;
                        (*func_state).arg_count = 0 as size_t;
                        (*func_state).paren_depth = 1 as ::core::ffi::c_uint;
                        (*func_state).state = C2Rust_Unnamed::STATE_ARGS;
                        (*func_state).arg_values = arg_values;
                    } else {
                        let mut name: *const ::core::ffi::c_char = (*(*func_state)
                            .r#macro)
                            .name;
                        (*ctx).lookahead_token = token;
                        preproc_func_state_cleanup(func_state);
                        if (*ctx).current_directive != 0 {
                            return return_token(
                                preproc_yytokentype::T_IDENTIFIER.0,
                                lval,
                                name,
                            );
                        }
                        vkd3d_string_buffer_printf(
                            &raw mut (*ctx).buffer,
                            b"%s \0".as_ptr() as *const ::core::ffi::c_char,
                            [
                                crate::c2rust_stable_varargs::Slot {
                                    pointer: (name) as *const ::core::ffi::c_void,
                                },
                            ]
                                .as_ptr(),
                        );
                    }
                }
                C2Rust_Unnamed::STATE_ARGS => {
                    let mut current_arg: *mut preproc_text = ::core::ptr::null_mut::<
                        preproc_text,
                    >();
                    if (*(*func_state).r#macro).arg_count == 0 {
                        let vkd3d_dbg_class_1: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_ERR;
                        let mut vkd3d_dbg_channel_1: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                        vkd3d_debug_channel_printf(
                            vkd3d_dbg_channel_1,
                            VKD3D_DEBUG_ENV_NAME.as_ptr(),
                            vkd3d_dbg_class_1,
                            b"preproc_yylex\0".as_ptr() as *const ::core::ffi::c_char,
                            b"Failed assertion: %s\n\0".as_ptr()
                                as *const ::core::ffi::c_char,
                            [
                                crate::c2rust_stable_varargs::Slot {
                                    pointer: (b"func_state->macro->arg_count\0".as_ptr()
                                        as *const ::core::ffi::c_char) as *const ::core::ffi::c_void,
                                },
                            ]
                                .as_ptr(),
                        );
                    }
                    if (*func_state).arg_count < (*(*func_state).r#macro).arg_count {
                        current_arg = (*func_state)
                            .arg_values
                            .offset((*func_state).arg_count as isize);
                    }
                    's_788: {
                        match token {
                            259 | 260 => {
                                let mut expansion_0: *const preproc_text = ::core::ptr::null::<
                                    preproc_text,
                                >();
                                expansion_0 = find_arg_expansion(ctx, text);
                                if !expansion_0.is_null() {
                                    preproc_push_expansion(
                                        ctx,
                                        expansion_0,
                                        ::core::ptr::null::<preproc_macro>(),
                                        ::core::ptr::null_mut::<preproc_text>(),
                                    );
                                    continue 's_8;
                                } else {
                                    if !current_arg.is_null() {
                                        preproc_text_add(current_arg, text);
                                    }
                                    break 's_788;
                                }
                            }
                            258 => {
                                let mut buffer_0: vkd3d_string_buffer = vkd3d_string_buffer {
                                    buffer: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                                    buffer_size: 0,
                                    content_size: 0,
                                };
                                vkd3d_string_buffer_init(&raw mut buffer_0);
                                preproc_stringify(ctx, &raw mut buffer_0, text);
                                if !current_arg.is_null() {
                                    preproc_text_add(current_arg, buffer_0.buffer);
                                }
                                vkd3d_string_buffer_cleanup(&raw mut buffer_0);
                                break 's_788;
                            }
                            264 => {
                                if !current_arg.is_null() {
                                    preproc_text_add(
                                        current_arg,
                                        b" \0".as_ptr() as *const ::core::ffi::c_char,
                                    );
                                }
                                break 's_788;
                            }
                            41 | 93 | 125 => {
                                (*func_state).paren_depth = (*func_state)
                                    .paren_depth
                                    .wrapping_sub(1);
                                if (*func_state).paren_depth == 0 {
                                    let mut macro_0: *const preproc_macro = (*func_state)
                                        .r#macro;
                                    if token != ')' as ::core::ffi::c_int
                                        && !current_arg.is_null()
                                    {
                                        preproc_text_add(current_arg, text);
                                    }
                                    (*func_state).arg_count = (*func_state)
                                        .arg_count
                                        .wrapping_add(1);
                                    if (*func_state).arg_count == (*macro_0).arg_count {
                                        preproc_push_expansion(
                                            ctx,
                                            &raw const (*macro_0).body,
                                            macro_0,
                                            (*func_state).arg_values,
                                        );
                                        (*func_state).arg_values = ::core::ptr::null_mut::<
                                            preproc_text,
                                        >();
                                    } else {
                                        preproc_warning_(
                                            ctx,
                                            lloc,
                                            vkd3d_shader_error::VKD3D_SHADER_WARNING_PP_ARGUMENT_COUNT_MISMATCH,
                                            b"preproc_yylex\0".as_ptr() as *const ::core::ffi::c_char,
                                            b"Wrong number of arguments to macro \"%s\": expected %zu, got %zu.\0"
                                                .as_ptr() as *const ::core::ffi::c_char,
                                            [
                                                crate::c2rust_stable_varargs::Slot {
                                                    pointer: ((*macro_0).name) as *const ::core::ffi::c_void,
                                                },
                                                crate::c2rust_stable_varargs::Slot {
                                                    integer: ((*macro_0).arg_count) as u64,
                                                },
                                                crate::c2rust_stable_varargs::Slot {
                                                    integer: ((*func_state).arg_count) as u64,
                                                },
                                            ]
                                                .as_ptr(),
                                        );
                                        if (*ctx).current_directive != 0 {
                                            preproc_func_state_cleanup(func_state);
                                            return return_token(
                                                preproc_yytokentype::T_IDENTIFIER.0,
                                                lval,
                                                (*macro_0).name,
                                            );
                                        }
                                        vkd3d_string_buffer_printf(
                                            &raw mut (*ctx).buffer,
                                            b"%s \0".as_ptr() as *const ::core::ffi::c_char,
                                            [
                                                crate::c2rust_stable_varargs::Slot {
                                                    pointer: ((*macro_0).name) as *const ::core::ffi::c_void,
                                                },
                                            ]
                                                .as_ptr(),
                                        );
                                    }
                                    preproc_func_state_cleanup(func_state);
                                } else if !current_arg.is_null() {
                                    preproc_text_add(current_arg, text);
                                }
                                break 's_788;
                            }
                            44 => {
                                if (*func_state).paren_depth == 1 as ::core::ffi::c_uint {
                                    (*func_state).arg_count = (*func_state)
                                        .arg_count
                                        .wrapping_add(1);
                                    if !current_arg.is_null() {
                                        (*crate::required(current_arg)).location = *lloc;
                                    }
                                } else if !current_arg.is_null() {
                                    preproc_text_add(current_arg, text);
                                }
                                break 's_788;
                            }
                            40 | 91 | 123 => {
                                (*func_state).paren_depth = (*func_state)
                                    .paren_depth
                                    .wrapping_add(1);
                            }
                            _ => {}
                        }
                        if !current_arg.is_null() {
                            preproc_text_add(current_arg, text);
                        }
                    }
                    if !current_arg.is_null() {
                        preproc_text_add(
                            current_arg,
                            b" \0".as_ptr() as *const ::core::ffi::c_char,
                        );
                    }
                }
                _ => {}
            }
        }
    };
}
pub const YY_BUFFER_NEW: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const YY_BUFFER_NORMAL: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const YY_BUFFER_EOF_PENDING: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const YY_END_OF_BUFFER: ::core::ffi::c_int = 43 as ::core::ffi::c_int;
static mut yy_accept: [flex_int16_t; 140] = [
    0 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    8 as flex_int16_t,
    8 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    43 as flex_int16_t,
    41 as flex_int16_t,
    39 as flex_int16_t,
    38 as flex_int16_t,
    39 as flex_int16_t,
    40 as flex_int16_t,
    41 as flex_int16_t,
    41 as flex_int16_t,
    41 as flex_int16_t,
    40 as flex_int16_t,
    40 as flex_int16_t,
    40 as flex_int16_t,
    40 as flex_int16_t,
    40 as flex_int16_t,
    41 as flex_int16_t,
    40 as flex_int16_t,
    24 as flex_int16_t,
    25 as flex_int16_t,
    40 as flex_int16_t,
    40 as flex_int16_t,
    41 as flex_int16_t,
    40 as flex_int16_t,
    12 as flex_int16_t,
    41 as flex_int16_t,
    12 as flex_int16_t,
    12 as flex_int16_t,
    40 as flex_int16_t,
    6 as flex_int16_t,
    7 as flex_int16_t,
    6 as flex_int16_t,
    4 as flex_int16_t,
    6 as flex_int16_t,
    8 as flex_int16_t,
    8 as flex_int16_t,
    8 as flex_int16_t,
    41 as flex_int16_t,
    41 as flex_int16_t,
    41 as flex_int16_t,
    24 as flex_int16_t,
    25 as flex_int16_t,
    39 as flex_int16_t,
    38 as flex_int16_t,
    16 as flex_int16_t,
    0 as flex_int16_t,
    35 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    26 as flex_int16_t,
    0 as flex_int16_t,
    36 as flex_int16_t,
    31 as flex_int16_t,
    17 as flex_int16_t,
    27 as flex_int16_t,
    28 as flex_int16_t,
    19 as flex_int16_t,
    2 as flex_int16_t,
    1 as flex_int16_t,
    20 as flex_int16_t,
    24 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    21 as flex_int16_t,
    24 as flex_int16_t,
    0 as flex_int16_t,
    25 as flex_int16_t,
    25 as flex_int16_t,
    0 as flex_int16_t,
    29 as flex_int16_t,
    13 as flex_int16_t,
    15 as flex_int16_t,
    14 as flex_int16_t,
    30 as flex_int16_t,
    11 as flex_int16_t,
    12 as flex_int16_t,
    0 as flex_int16_t,
    37 as flex_int16_t,
    0 as flex_int16_t,
    12 as flex_int16_t,
    12 as flex_int16_t,
    18 as flex_int16_t,
    5 as flex_int16_t,
    3 as flex_int16_t,
    0 as flex_int16_t,
    8 as flex_int16_t,
    8 as flex_int16_t,
    8 as flex_int16_t,
    0 as flex_int16_t,
    33 as flex_int16_t,
    0 as flex_int16_t,
    34 as flex_int16_t,
    24 as flex_int16_t,
    25 as flex_int16_t,
    0 as flex_int16_t,
    36 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    19 as flex_int16_t,
    0 as flex_int16_t,
    20 as flex_int16_t,
    0 as flex_int16_t,
    22 as flex_int16_t,
    24 as flex_int16_t,
    23 as flex_int16_t,
    25 as flex_int16_t,
    12 as flex_int16_t,
    29 as flex_int16_t,
    30 as flex_int16_t,
    0 as flex_int16_t,
    12 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    19 as flex_int16_t,
    0 as flex_int16_t,
    20 as flex_int16_t,
    23 as flex_int16_t,
    23 as flex_int16_t,
    12 as flex_int16_t,
    0 as flex_int16_t,
    23 as flex_int16_t,
    12 as flex_int16_t,
    0 as flex_int16_t,
    12 as flex_int16_t,
    32 as flex_int16_t,
    10 as flex_int16_t,
    9 as flex_int16_t,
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
    11 as YY_CHAR,
    14 as YY_CHAR,
    15 as YY_CHAR,
    16 as YY_CHAR,
    17 as YY_CHAR,
    18 as YY_CHAR,
    18 as YY_CHAR,
    18 as YY_CHAR,
    19 as YY_CHAR,
    20 as YY_CHAR,
    20 as YY_CHAR,
    20 as YY_CHAR,
    21 as YY_CHAR,
    21 as YY_CHAR,
    22 as YY_CHAR,
    1 as YY_CHAR,
    23 as YY_CHAR,
    24 as YY_CHAR,
    25 as YY_CHAR,
    11 as YY_CHAR,
    1 as YY_CHAR,
    26 as YY_CHAR,
    26 as YY_CHAR,
    26 as YY_CHAR,
    26 as YY_CHAR,
    27 as YY_CHAR,
    28 as YY_CHAR,
    26 as YY_CHAR,
    28 as YY_CHAR,
    26 as YY_CHAR,
    26 as YY_CHAR,
    26 as YY_CHAR,
    29 as YY_CHAR,
    26 as YY_CHAR,
    26 as YY_CHAR,
    26 as YY_CHAR,
    26 as YY_CHAR,
    26 as YY_CHAR,
    26 as YY_CHAR,
    26 as YY_CHAR,
    26 as YY_CHAR,
    29 as YY_CHAR,
    26 as YY_CHAR,
    26 as YY_CHAR,
    30 as YY_CHAR,
    26 as YY_CHAR,
    26 as YY_CHAR,
    31 as YY_CHAR,
    32 as YY_CHAR,
    31 as YY_CHAR,
    33 as YY_CHAR,
    26 as YY_CHAR,
    34 as YY_CHAR,
    26 as YY_CHAR,
    26 as YY_CHAR,
    26 as YY_CHAR,
    35 as YY_CHAR,
    36 as YY_CHAR,
    37 as YY_CHAR,
    38 as YY_CHAR,
    39 as YY_CHAR,
    40 as YY_CHAR,
    38 as YY_CHAR,
    38 as YY_CHAR,
    41 as YY_CHAR,
    38 as YY_CHAR,
    42 as YY_CHAR,
    38 as YY_CHAR,
    43 as YY_CHAR,
    38 as YY_CHAR,
    38 as YY_CHAR,
    44 as YY_CHAR,
    38 as YY_CHAR,
    41 as YY_CHAR,
    43 as YY_CHAR,
    38 as YY_CHAR,
    45 as YY_CHAR,
    38 as YY_CHAR,
    38 as YY_CHAR,
    11 as YY_CHAR,
    46 as YY_CHAR,
    11 as YY_CHAR,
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
static mut yy_meta: [YY_CHAR; 47] = [
    0 as YY_CHAR,
    1 as YY_CHAR,
    2 as YY_CHAR,
    3 as YY_CHAR,
    2 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    2 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    4 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    5 as YY_CHAR,
    5 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    6 as YY_CHAR,
    6 as YY_CHAR,
    6 as YY_CHAR,
    6 as YY_CHAR,
    6 as YY_CHAR,
    7 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    1 as YY_CHAR,
    8 as YY_CHAR,
    8 as YY_CHAR,
    9 as YY_CHAR,
    10 as YY_CHAR,
    8 as YY_CHAR,
    11 as YY_CHAR,
    11 as YY_CHAR,
    11 as YY_CHAR,
    11 as YY_CHAR,
    8 as YY_CHAR,
    8 as YY_CHAR,
    9 as YY_CHAR,
    12 as YY_CHAR,
    13 as YY_CHAR,
    12 as YY_CHAR,
    14 as YY_CHAR,
    12 as YY_CHAR,
    12 as YY_CHAR,
    12 as YY_CHAR,
    12 as YY_CHAR,
    1 as YY_CHAR,
];
static mut yy_base: [flex_int16_t; 159] = [
    0 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    44 as flex_int16_t,
    45 as flex_int16_t,
    46 as flex_int16_t,
    47 as flex_int16_t,
    48 as flex_int16_t,
    50 as flex_int16_t,
    81 as flex_int16_t,
    112 as flex_int16_t,
    143 as flex_int16_t,
    0 as flex_int16_t,
    384 as flex_int16_t,
    503 as flex_int16_t,
    56 as flex_int16_t,
    503 as flex_int16_t,
    59 as flex_int16_t,
    359 as flex_int16_t,
    49 as flex_int16_t,
    64 as flex_int16_t,
    300 as flex_int16_t,
    50 as flex_int16_t,
    503 as flex_int16_t,
    298 as flex_int16_t,
    51 as flex_int16_t,
    53 as flex_int16_t,
    71 as flex_int16_t,
    82 as flex_int16_t,
    161 as flex_int16_t,
    192 as flex_int16_t,
    299 as flex_int16_t,
    46 as flex_int16_t,
    295 as flex_int16_t,
    48 as flex_int16_t,
    83 as flex_int16_t,
    92 as flex_int16_t,
    89 as flex_int16_t,
    90 as flex_int16_t,
    77 as flex_int16_t,
    503 as flex_int16_t,
    503 as flex_int16_t,
    302 as flex_int16_t,
    503 as flex_int16_t,
    99 as flex_int16_t,
    285 as flex_int16_t,
    104 as flex_int16_t,
    105 as flex_int16_t,
    305 as flex_int16_t,
    105 as flex_int16_t,
    284 as flex_int16_t,
    217 as flex_int16_t,
    81 as flex_int16_t,
    122 as flex_int16_t,
    503 as flex_int16_t,
    503 as flex_int16_t,
    121 as flex_int16_t,
    503 as flex_int16_t,
    302 as flex_int16_t,
    136 as flex_int16_t,
    503 as flex_int16_t,
    279 as flex_int16_t,
    265 as flex_int16_t,
    503 as flex_int16_t,
    503 as flex_int16_t,
    503 as flex_int16_t,
    503 as flex_int16_t,
    246 as flex_int16_t,
    503 as flex_int16_t,
    503 as flex_int16_t,
    129 as flex_int16_t,
    103 as flex_int16_t,
    271 as flex_int16_t,
    106 as flex_int16_t,
    503 as flex_int16_t,
    100 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    101 as flex_int16_t,
    0 as flex_int16_t,
    256 as flex_int16_t,
    503 as flex_int16_t,
    503 as flex_int16_t,
    503 as flex_int16_t,
    246 as flex_int16_t,
    503 as flex_int16_t,
    129 as flex_int16_t,
    234 as flex_int16_t,
    503 as flex_int16_t,
    242 as flex_int16_t,
    162 as flex_int16_t,
    186 as flex_int16_t,
    503 as flex_int16_t,
    503 as flex_int16_t,
    503 as flex_int16_t,
    237 as flex_int16_t,
    186 as flex_int16_t,
    151 as flex_int16_t,
    171 as flex_int16_t,
    208 as flex_int16_t,
    503 as flex_int16_t,
    152 as flex_int16_t,
    503 as flex_int16_t,
    175 as flex_int16_t,
    144 as flex_int16_t,
    148 as flex_int16_t,
    149 as flex_int16_t,
    147 as flex_int16_t,
    118 as flex_int16_t,
    503 as flex_int16_t,
    173 as flex_int16_t,
    503 as flex_int16_t,
    205 as flex_int16_t,
    202 as flex_int16_t,
    503 as flex_int16_t,
    176 as flex_int16_t,
    503 as flex_int16_t,
    205 as flex_int16_t,
    503 as flex_int16_t,
    503 as flex_int16_t,
    222 as flex_int16_t,
    228 as flex_int16_t,
    149 as flex_int16_t,
    54 as flex_int16_t,
    234 as flex_int16_t,
    220 as flex_int16_t,
    258 as flex_int16_t,
    232 as flex_int16_t,
    220 as flex_int16_t,
    243 as flex_int16_t,
    271 as flex_int16_t,
    50 as flex_int16_t,
    503 as flex_int16_t,
    284 as flex_int16_t,
    278 as flex_int16_t,
    290 as flex_int16_t,
    503 as flex_int16_t,
    292 as flex_int16_t,
    503 as flex_int16_t,
    503 as flex_int16_t,
    325 as flex_int16_t,
    339 as flex_int16_t,
    353 as flex_int16_t,
    367 as flex_int16_t,
    380 as flex_int16_t,
    391 as flex_int16_t,
    405 as flex_int16_t,
    419 as flex_int16_t,
    433 as flex_int16_t,
    442 as flex_int16_t,
    451 as flex_int16_t,
    237 as flex_int16_t,
    460 as flex_int16_t,
    464 as flex_int16_t,
    298 as flex_int16_t,
    310 as flex_int16_t,
    473 as flex_int16_t,
    481 as flex_int16_t,
    489 as flex_int16_t,
];
static mut yy_def: [flex_int16_t; 159] = [
    0 as flex_int16_t,
    139 as flex_int16_t,
    1 as flex_int16_t,
    140 as flex_int16_t,
    140 as flex_int16_t,
    140 as flex_int16_t,
    140 as flex_int16_t,
    141 as flex_int16_t,
    141 as flex_int16_t,
    142 as flex_int16_t,
    142 as flex_int16_t,
    142 as flex_int16_t,
    11 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    143 as flex_int16_t,
    144 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    145 as flex_int16_t,
    139 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    146 as flex_int16_t,
    146 as flex_int16_t,
    146 as flex_int16_t,
    147 as flex_int16_t,
    139 as flex_int16_t,
    148 as flex_int16_t,
    139 as flex_int16_t,
    149 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    143 as flex_int16_t,
    139 as flex_int16_t,
    143 as flex_int16_t,
    144 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    150 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    67 as flex_int16_t,
    29 as flex_int16_t,
    139 as flex_int16_t,
    151 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    152 as flex_int16_t,
    30 as flex_int16_t,
    139 as flex_int16_t,
    153 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    145 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    146 as flex_int16_t,
    146 as flex_int16_t,
    146 as flex_int16_t,
    147 as flex_int16_t,
    139 as flex_int16_t,
    148 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    149 as flex_int16_t,
    59 as flex_int16_t,
    150 as flex_int16_t,
    139 as flex_int16_t,
    154 as flex_int16_t,
    139 as flex_int16_t,
    155 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    156 as flex_int16_t,
    139 as flex_int16_t,
    152 as flex_int16_t,
    139 as flex_int16_t,
    145 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    139 as flex_int16_t,
    150 as flex_int16_t,
    139 as flex_int16_t,
    157 as flex_int16_t,
    139 as flex_int16_t,
    158 as flex_int16_t,
    152 as flex_int16_t,
    139 as flex_int16_t,
    145 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    145 as flex_int16_t,
    139 as flex_int16_t,
    145 as flex_int16_t,
    139 as flex_int16_t,
    145 as flex_int16_t,
    139 as flex_int16_t,
    0 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
];
static mut yy_nxt: [flex_int16_t; 550] = [
    0 as flex_int16_t,
    14 as flex_int16_t,
    15 as flex_int16_t,
    16 as flex_int16_t,
    17 as flex_int16_t,
    18 as flex_int16_t,
    19 as flex_int16_t,
    20 as flex_int16_t,
    21 as flex_int16_t,
    22 as flex_int16_t,
    23 as flex_int16_t,
    23 as flex_int16_t,
    24 as flex_int16_t,
    25 as flex_int16_t,
    26 as flex_int16_t,
    27 as flex_int16_t,
    28 as flex_int16_t,
    29 as flex_int16_t,
    30 as flex_int16_t,
    30 as flex_int16_t,
    30 as flex_int16_t,
    30 as flex_int16_t,
    31 as flex_int16_t,
    32 as flex_int16_t,
    33 as flex_int16_t,
    34 as flex_int16_t,
    35 as flex_int16_t,
    35 as flex_int16_t,
    35 as flex_int16_t,
    35 as flex_int16_t,
    35 as flex_int16_t,
    23 as flex_int16_t,
    36 as flex_int16_t,
    24 as flex_int16_t,
    14 as flex_int16_t,
    37 as flex_int16_t,
    35 as flex_int16_t,
    35 as flex_int16_t,
    35 as flex_int16_t,
    35 as flex_int16_t,
    35 as flex_int16_t,
    35 as flex_int16_t,
    35 as flex_int16_t,
    38 as flex_int16_t,
    35 as flex_int16_t,
    35 as flex_int16_t,
    39 as flex_int16_t,
    41 as flex_int16_t,
    41 as flex_int16_t,
    43 as flex_int16_t,
    43 as flex_int16_t,
    16 as flex_int16_t,
    46 as flex_int16_t,
    16 as flex_int16_t,
    46 as flex_int16_t,
    57 as flex_int16_t,
    42 as flex_int16_t,
    42 as flex_int16_t,
    53 as flex_int16_t,
    64 as flex_int16_t,
    53 as flex_int16_t,
    53 as flex_int16_t,
    54 as flex_int16_t,
    53 as flex_int16_t,
    65 as flex_int16_t,
    134 as flex_int16_t,
    59 as flex_int16_t,
    66 as flex_int16_t,
    59 as flex_int16_t,
    80 as flex_int16_t,
    81 as flex_int16_t,
    60 as flex_int16_t,
    83 as flex_int16_t,
    84 as flex_int16_t,
    63 as flex_int16_t,
    63 as flex_int16_t,
    139 as flex_int16_t,
    63 as flex_int16_t,
    44 as flex_int16_t,
    44 as flex_int16_t,
    47 as flex_int16_t,
    58 as flex_int16_t,
    47 as flex_int16_t,
    15 as flex_int16_t,
    16 as flex_int16_t,
    17 as flex_int16_t,
    61 as flex_int16_t,
    48 as flex_int16_t,
    67 as flex_int16_t,
    67 as flex_int16_t,
    67 as flex_int16_t,
    67 as flex_int16_t,
    67 as flex_int16_t,
    85 as flex_int16_t,
    68 as flex_int16_t,
    88 as flex_int16_t,
    89 as flex_int16_t,
    49 as flex_int16_t,
    69 as flex_int16_t,
    85 as flex_int16_t,
    85 as flex_int16_t,
    63 as flex_int16_t,
    94 as flex_int16_t,
    95 as flex_int16_t,
    50 as flex_int16_t,
    87 as flex_int16_t,
    63 as flex_int16_t,
    54 as flex_int16_t,
    96 as flex_int16_t,
    98 as flex_int16_t,
    78 as flex_int16_t,
    87 as flex_int16_t,
    87 as flex_int16_t,
    36 as flex_int16_t,
    15 as flex_int16_t,
    16 as flex_int16_t,
    17 as flex_int16_t,
    68 as flex_int16_t,
    48 as flex_int16_t,
    112 as flex_int16_t,
    112 as flex_int16_t,
    69 as flex_int16_t,
    78 as flex_int16_t,
    92 as flex_int16_t,
    53 as flex_int16_t,
    90 as flex_int16_t,
    53 as flex_int16_t,
    57 as flex_int16_t,
    49 as flex_int16_t,
    114 as flex_int16_t,
    116 as flex_int16_t,
    124 as flex_int16_t,
    124 as flex_int16_t,
    139 as flex_int16_t,
    91 as flex_int16_t,
    50 as flex_int16_t,
    97 as flex_int16_t,
    97 as flex_int16_t,
    59 as flex_int16_t,
    85 as flex_int16_t,
    59 as flex_int16_t,
    114 as flex_int16_t,
    116 as flex_int16_t,
    139 as flex_int16_t,
    36 as flex_int16_t,
    15 as flex_int16_t,
    16 as flex_int16_t,
    17 as flex_int16_t,
    139 as flex_int16_t,
    48 as flex_int16_t,
    139 as flex_int16_t,
    87 as flex_int16_t,
    139 as flex_int16_t,
    58 as flex_int16_t,
    96 as flex_int16_t,
    98 as flex_int16_t,
    110 as flex_int16_t,
    111 as flex_int16_t,
    61 as flex_int16_t,
    49 as flex_int16_t,
    51 as flex_int16_t,
    52 as flex_int16_t,
    52 as flex_int16_t,
    52 as flex_int16_t,
    52 as flex_int16_t,
    110 as flex_int16_t,
    111 as flex_int16_t,
    131 as flex_int16_t,
    111 as flex_int16_t,
    123 as flex_int16_t,
    139 as flex_int16_t,
    107 as flex_int16_t,
    85 as flex_int16_t,
    78 as flex_int16_t,
    96 as flex_int16_t,
    36 as flex_int16_t,
    70 as flex_int16_t,
    102 as flex_int16_t,
    71 as flex_int16_t,
    71 as flex_int16_t,
    71 as flex_int16_t,
    71 as flex_int16_t,
    72 as flex_int16_t,
    97 as flex_int16_t,
    87 as flex_int16_t,
    78 as flex_int16_t,
    126 as flex_int16_t,
    126 as flex_int16_t,
    73 as flex_int16_t,
    74 as flex_int16_t,
    75 as flex_int16_t,
    76 as flex_int16_t,
    103 as flex_int16_t,
    103 as flex_int16_t,
    103 as flex_int16_t,
    103 as flex_int16_t,
    85 as flex_int16_t,
    73 as flex_int16_t,
    74 as flex_int16_t,
    121 as flex_int16_t,
    74 as flex_int16_t,
    122 as flex_int16_t,
    75 as flex_int16_t,
    97 as flex_int16_t,
    75 as flex_int16_t,
    128 as flex_int16_t,
    76 as flex_int16_t,
    70 as flex_int16_t,
    87 as flex_int16_t,
    77 as flex_int16_t,
    77 as flex_int16_t,
    77 as flex_int16_t,
    77 as flex_int16_t,
    77 as flex_int16_t,
    100 as flex_int16_t,
    85 as flex_int16_t,
    75 as flex_int16_t,
    129 as flex_int16_t,
    97 as flex_int16_t,
    73 as flex_int16_t,
    74 as flex_int16_t,
    78 as flex_int16_t,
    113 as flex_int16_t,
    113 as flex_int16_t,
    113 as flex_int16_t,
    113 as flex_int16_t,
    113 as flex_int16_t,
    87 as flex_int16_t,
    73 as flex_int16_t,
    74 as flex_int16_t,
    74 as flex_int16_t,
    74 as flex_int16_t,
    139 as flex_int16_t,
    78 as flex_int16_t,
    103 as flex_int16_t,
    103 as flex_int16_t,
    103 as flex_int16_t,
    103 as flex_int16_t,
    85 as flex_int16_t,
    74 as flex_int16_t,
    94 as flex_int16_t,
    74 as flex_int16_t,
    113 as flex_int16_t,
    113 as flex_int16_t,
    139 as flex_int16_t,
    88 as flex_int16_t,
    75 as flex_int16_t,
    76 as flex_int16_t,
    109 as flex_int16_t,
    128 as flex_int16_t,
    87 as flex_int16_t,
    125 as flex_int16_t,
    125 as flex_int16_t,
    125 as flex_int16_t,
    125 as flex_int16_t,
    125 as flex_int16_t,
    120 as flex_int16_t,
    109 as flex_int16_t,
    75 as flex_int16_t,
    109 as flex_int16_t,
    111 as flex_int16_t,
    129 as flex_int16_t,
    76 as flex_int16_t,
    67 as flex_int16_t,
    67 as flex_int16_t,
    67 as flex_int16_t,
    67 as flex_int16_t,
    67 as flex_int16_t,
    130 as flex_int16_t,
    111 as flex_int16_t,
    119 as flex_int16_t,
    111 as flex_int16_t,
    132 as flex_int16_t,
    108 as flex_int16_t,
    109 as flex_int16_t,
    127 as flex_int16_t,
    127 as flex_int16_t,
    127 as flex_int16_t,
    127 as flex_int16_t,
    127 as flex_int16_t,
    118 as flex_int16_t,
    85 as flex_int16_t,
    108 as flex_int16_t,
    109 as flex_int16_t,
    132 as flex_int16_t,
    109 as flex_int16_t,
    70 as flex_int16_t,
    107 as flex_int16_t,
    72 as flex_int16_t,
    72 as flex_int16_t,
    72 as flex_int16_t,
    72 as flex_int16_t,
    72 as flex_int16_t,
    87 as flex_int16_t,
    85 as flex_int16_t,
    136 as flex_int16_t,
    136 as flex_int16_t,
    136 as flex_int16_t,
    73 as flex_int16_t,
    74 as flex_int16_t,
    85 as flex_int16_t,
    105 as flex_int16_t,
    138 as flex_int16_t,
    125 as flex_int16_t,
    125 as flex_int16_t,
    139 as flex_int16_t,
    87 as flex_int16_t,
    73 as flex_int16_t,
    74 as flex_int16_t,
    102 as flex_int16_t,
    74 as flex_int16_t,
    100 as flex_int16_t,
    87 as flex_int16_t,
    133 as flex_int16_t,
    87 as flex_int16_t,
    127 as flex_int16_t,
    127 as flex_int16_t,
    97 as flex_int16_t,
    93 as flex_int16_t,
    82 as flex_int16_t,
    135 as flex_int16_t,
    79 as flex_int16_t,
    63 as flex_int16_t,
    136 as flex_int16_t,
    63 as flex_int16_t,
    137 as flex_int16_t,
    40 as flex_int16_t,
    40 as flex_int16_t,
    40 as flex_int16_t,
    40 as flex_int16_t,
    40 as flex_int16_t,
    40 as flex_int16_t,
    40 as flex_int16_t,
    40 as flex_int16_t,
    40 as flex_int16_t,
    40 as flex_int16_t,
    40 as flex_int16_t,
    40 as flex_int16_t,
    40 as flex_int16_t,
    40 as flex_int16_t,
    45 as flex_int16_t,
    45 as flex_int16_t,
    45 as flex_int16_t,
    45 as flex_int16_t,
    45 as flex_int16_t,
    45 as flex_int16_t,
    45 as flex_int16_t,
    45 as flex_int16_t,
    45 as flex_int16_t,
    45 as flex_int16_t,
    45 as flex_int16_t,
    45 as flex_int16_t,
    45 as flex_int16_t,
    45 as flex_int16_t,
    14 as flex_int16_t,
    14 as flex_int16_t,
    14 as flex_int16_t,
    14 as flex_int16_t,
    14 as flex_int16_t,
    14 as flex_int16_t,
    14 as flex_int16_t,
    14 as flex_int16_t,
    14 as flex_int16_t,
    14 as flex_int16_t,
    14 as flex_int16_t,
    14 as flex_int16_t,
    14 as flex_int16_t,
    14 as flex_int16_t,
    56 as flex_int16_t,
    56 as flex_int16_t,
    56 as flex_int16_t,
    56 as flex_int16_t,
    56 as flex_int16_t,
    56 as flex_int16_t,
    56 as flex_int16_t,
    56 as flex_int16_t,
    56 as flex_int16_t,
    56 as flex_int16_t,
    56 as flex_int16_t,
    56 as flex_int16_t,
    56 as flex_int16_t,
    56 as flex_int16_t,
    62 as flex_int16_t,
    55 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    62 as flex_int16_t,
    62 as flex_int16_t,
    62 as flex_int16_t,
    62 as flex_int16_t,
    139 as flex_int16_t,
    62 as flex_int16_t,
    62 as flex_int16_t,
    62 as flex_int16_t,
    86 as flex_int16_t,
    139 as flex_int16_t,
    86 as flex_int16_t,
    86 as flex_int16_t,
    86 as flex_int16_t,
    86 as flex_int16_t,
    86 as flex_int16_t,
    139 as flex_int16_t,
    86 as flex_int16_t,
    86 as flex_int16_t,
    86 as flex_int16_t,
    96 as flex_int16_t,
    96 as flex_int16_t,
    139 as flex_int16_t,
    96 as flex_int16_t,
    96 as flex_int16_t,
    96 as flex_int16_t,
    96 as flex_int16_t,
    96 as flex_int16_t,
    96 as flex_int16_t,
    96 as flex_int16_t,
    96 as flex_int16_t,
    96 as flex_int16_t,
    96 as flex_int16_t,
    96 as flex_int16_t,
    99 as flex_int16_t,
    99 as flex_int16_t,
    99 as flex_int16_t,
    99 as flex_int16_t,
    99 as flex_int16_t,
    99 as flex_int16_t,
    99 as flex_int16_t,
    99 as flex_int16_t,
    99 as flex_int16_t,
    99 as flex_int16_t,
    99 as flex_int16_t,
    99 as flex_int16_t,
    99 as flex_int16_t,
    99 as flex_int16_t,
    101 as flex_int16_t,
    101 as flex_int16_t,
    101 as flex_int16_t,
    101 as flex_int16_t,
    101 as flex_int16_t,
    101 as flex_int16_t,
    101 as flex_int16_t,
    101 as flex_int16_t,
    101 as flex_int16_t,
    101 as flex_int16_t,
    101 as flex_int16_t,
    101 as flex_int16_t,
    101 as flex_int16_t,
    101 as flex_int16_t,
    104 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    104 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    104 as flex_int16_t,
    106 as flex_int16_t,
    106 as flex_int16_t,
    106 as flex_int16_t,
    106 as flex_int16_t,
    106 as flex_int16_t,
    139 as flex_int16_t,
    106 as flex_int16_t,
    106 as flex_int16_t,
    106 as flex_int16_t,
    115 as flex_int16_t,
    139 as flex_int16_t,
    115 as flex_int16_t,
    115 as flex_int16_t,
    115 as flex_int16_t,
    115 as flex_int16_t,
    117 as flex_int16_t,
    117 as flex_int16_t,
    117 as flex_int16_t,
    139 as flex_int16_t,
    117 as flex_int16_t,
    117 as flex_int16_t,
    117 as flex_int16_t,
    113 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    113 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    113 as flex_int16_t,
    125 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    125 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    125 as flex_int16_t,
    127 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    127 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    127 as flex_int16_t,
    13 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
];
static mut yy_chk: [flex_int16_t; 550] = [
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
    3 as flex_int16_t,
    4 as flex_int16_t,
    5 as flex_int16_t,
    6 as flex_int16_t,
    7 as flex_int16_t,
    7 as flex_int16_t,
    8 as flex_int16_t,
    8 as flex_int16_t,
    19 as flex_int16_t,
    3 as flex_int16_t,
    4 as flex_int16_t,
    15 as flex_int16_t,
    22 as flex_int16_t,
    15 as flex_int16_t,
    17 as flex_int16_t,
    17 as flex_int16_t,
    17 as flex_int16_t,
    25 as flex_int16_t,
    131 as flex_int16_t,
    20 as flex_int16_t,
    26 as flex_int16_t,
    20 as flex_int16_t,
    32 as flex_int16_t,
    32 as flex_int16_t,
    20 as flex_int16_t,
    34 as flex_int16_t,
    34 as flex_int16_t,
    22 as flex_int16_t,
    25 as flex_int16_t,
    123 as flex_int16_t,
    26 as flex_int16_t,
    5 as flex_int16_t,
    6 as flex_int16_t,
    7 as flex_int16_t,
    19 as flex_int16_t,
    8 as flex_int16_t,
    9 as flex_int16_t,
    9 as flex_int16_t,
    9 as flex_int16_t,
    20 as flex_int16_t,
    9 as flex_int16_t,
    27 as flex_int16_t,
    27 as flex_int16_t,
    27 as flex_int16_t,
    27 as flex_int16_t,
    27 as flex_int16_t,
    35 as flex_int16_t,
    28 as flex_int16_t,
    36 as flex_int16_t,
    36 as flex_int16_t,
    9 as flex_int16_t,
    28 as flex_int16_t,
    37 as flex_int16_t,
    38 as flex_int16_t,
    39 as flex_int16_t,
    44 as flex_int16_t,
    44 as flex_int16_t,
    9 as flex_int16_t,
    35 as flex_int16_t,
    28 as flex_int16_t,
    46 as flex_int16_t,
    47 as flex_int16_t,
    47 as flex_int16_t,
    52 as flex_int16_t,
    37 as flex_int16_t,
    38 as flex_int16_t,
    9 as flex_int16_t,
    10 as flex_int16_t,
    10 as flex_int16_t,
    10 as flex_int16_t,
    49 as flex_int16_t,
    10 as flex_int16_t,
    73 as flex_int16_t,
    73 as flex_int16_t,
    49 as flex_int16_t,
    52 as flex_int16_t,
    39 as flex_int16_t,
    53 as flex_int16_t,
    37 as flex_int16_t,
    53 as flex_int16_t,
    56 as flex_int16_t,
    10 as flex_int16_t,
    75 as flex_int16_t,
    78 as flex_int16_t,
    108 as flex_int16_t,
    108 as flex_int16_t,
    71 as flex_int16_t,
    38 as flex_int16_t,
    10 as flex_int16_t,
    46 as flex_int16_t,
    47 as flex_int16_t,
    59 as flex_int16_t,
    86 as flex_int16_t,
    59 as flex_int16_t,
    75 as flex_int16_t,
    78 as flex_int16_t,
    59 as flex_int16_t,
    10 as flex_int16_t,
    11 as flex_int16_t,
    11 as flex_int16_t,
    11 as flex_int16_t,
    71 as flex_int16_t,
    11 as flex_int16_t,
    105 as flex_int16_t,
    86 as flex_int16_t,
    105 as flex_int16_t,
    56 as flex_int16_t,
    97 as flex_int16_t,
    97 as flex_int16_t,
    70 as flex_int16_t,
    70 as flex_int16_t,
    59 as flex_int16_t,
    11 as flex_int16_t,
    11 as flex_int16_t,
    11 as flex_int16_t,
    11 as flex_int16_t,
    11 as flex_int16_t,
    11 as flex_int16_t,
    70 as flex_int16_t,
    70 as flex_int16_t,
    122 as flex_int16_t,
    70 as flex_int16_t,
    107 as flex_int16_t,
    105 as flex_int16_t,
    106 as flex_int16_t,
    90 as flex_int16_t,
    104 as flex_int16_t,
    98 as flex_int16_t,
    11 as flex_int16_t,
    29 as flex_int16_t,
    101 as flex_int16_t,
    29 as flex_int16_t,
    29 as flex_int16_t,
    29 as flex_int16_t,
    29 as flex_int16_t,
    29 as flex_int16_t,
    97 as flex_int16_t,
    90 as flex_int16_t,
    104 as flex_int16_t,
    110 as flex_int16_t,
    110 as flex_int16_t,
    29 as flex_int16_t,
    29 as flex_int16_t,
    29 as flex_int16_t,
    29 as flex_int16_t,
    103 as flex_int16_t,
    103 as flex_int16_t,
    103 as flex_int16_t,
    103 as flex_int16_t,
    91 as flex_int16_t,
    29 as flex_int16_t,
    29 as flex_int16_t,
    90 as flex_int16_t,
    29 as flex_int16_t,
    91 as flex_int16_t,
    29 as flex_int16_t,
    98 as flex_int16_t,
    103 as flex_int16_t,
    115 as flex_int16_t,
    29 as flex_int16_t,
    30 as flex_int16_t,
    91 as flex_int16_t,
    30 as flex_int16_t,
    30 as flex_int16_t,
    30 as flex_int16_t,
    30 as flex_int16_t,
    30 as flex_int16_t,
    99 as flex_int16_t,
    117 as flex_int16_t,
    103 as flex_int16_t,
    115 as flex_int16_t,
    96 as flex_int16_t,
    30 as flex_int16_t,
    30 as flex_int16_t,
    30 as flex_int16_t,
    112 as flex_int16_t,
    112 as flex_int16_t,
    112 as flex_int16_t,
    112 as flex_int16_t,
    112 as flex_int16_t,
    117 as flex_int16_t,
    30 as flex_int16_t,
    30 as flex_int16_t,
    113 as flex_int16_t,
    30 as flex_int16_t,
    120 as flex_int16_t,
    30 as flex_int16_t,
    51 as flex_int16_t,
    51 as flex_int16_t,
    51 as flex_int16_t,
    51 as flex_int16_t,
    121 as flex_int16_t,
    113 as flex_int16_t,
    95 as flex_int16_t,
    113 as flex_int16_t,
    151 as flex_int16_t,
    151 as flex_int16_t,
    120 as flex_int16_t,
    89 as flex_int16_t,
    51 as flex_int16_t,
    51 as flex_int16_t,
    125 as flex_int16_t,
    128 as flex_int16_t,
    121 as flex_int16_t,
    124 as flex_int16_t,
    124 as flex_int16_t,
    124 as flex_int16_t,
    124 as flex_int16_t,
    124 as flex_int16_t,
    87 as flex_int16_t,
    125 as flex_int16_t,
    51 as flex_int16_t,
    125 as flex_int16_t,
    127 as flex_int16_t,
    128 as flex_int16_t,
    51 as flex_int16_t,
    67 as flex_int16_t,
    67 as flex_int16_t,
    67 as flex_int16_t,
    67 as flex_int16_t,
    67 as flex_int16_t,
    121 as flex_int16_t,
    127 as flex_int16_t,
    84 as flex_int16_t,
    127 as flex_int16_t,
    129 as flex_int16_t,
    67 as flex_int16_t,
    67 as flex_int16_t,
    126 as flex_int16_t,
    126 as flex_int16_t,
    126 as flex_int16_t,
    126 as flex_int16_t,
    126 as flex_int16_t,
    80 as flex_int16_t,
    130 as flex_int16_t,
    67 as flex_int16_t,
    67 as flex_int16_t,
    129 as flex_int16_t,
    67 as flex_int16_t,
    72 as flex_int16_t,
    62 as flex_int16_t,
    72 as flex_int16_t,
    72 as flex_int16_t,
    72 as flex_int16_t,
    72 as flex_int16_t,
    72 as flex_int16_t,
    130 as flex_int16_t,
    133 as flex_int16_t,
    134 as flex_int16_t,
    134 as flex_int16_t,
    134 as flex_int16_t,
    72 as flex_int16_t,
    72 as flex_int16_t,
    135 as flex_int16_t,
    61 as flex_int16_t,
    137 as flex_int16_t,
    154 as flex_int16_t,
    154 as flex_int16_t,
    58 as flex_int16_t,
    133 as flex_int16_t,
    72 as flex_int16_t,
    72 as flex_int16_t,
    50 as flex_int16_t,
    72 as flex_int16_t,
    48 as flex_int16_t,
    135 as flex_int16_t,
    130 as flex_int16_t,
    137 as flex_int16_t,
    155 as flex_int16_t,
    155 as flex_int16_t,
    45 as flex_int16_t,
    42 as flex_int16_t,
    33 as flex_int16_t,
    133 as flex_int16_t,
    31 as flex_int16_t,
    24 as flex_int16_t,
    134 as flex_int16_t,
    21 as flex_int16_t,
    135 as flex_int16_t,
    140 as flex_int16_t,
    140 as flex_int16_t,
    140 as flex_int16_t,
    140 as flex_int16_t,
    140 as flex_int16_t,
    140 as flex_int16_t,
    140 as flex_int16_t,
    140 as flex_int16_t,
    140 as flex_int16_t,
    140 as flex_int16_t,
    140 as flex_int16_t,
    140 as flex_int16_t,
    140 as flex_int16_t,
    140 as flex_int16_t,
    141 as flex_int16_t,
    141 as flex_int16_t,
    141 as flex_int16_t,
    141 as flex_int16_t,
    141 as flex_int16_t,
    141 as flex_int16_t,
    141 as flex_int16_t,
    141 as flex_int16_t,
    141 as flex_int16_t,
    141 as flex_int16_t,
    141 as flex_int16_t,
    141 as flex_int16_t,
    141 as flex_int16_t,
    141 as flex_int16_t,
    142 as flex_int16_t,
    142 as flex_int16_t,
    142 as flex_int16_t,
    142 as flex_int16_t,
    142 as flex_int16_t,
    142 as flex_int16_t,
    142 as flex_int16_t,
    142 as flex_int16_t,
    142 as flex_int16_t,
    142 as flex_int16_t,
    142 as flex_int16_t,
    142 as flex_int16_t,
    142 as flex_int16_t,
    142 as flex_int16_t,
    143 as flex_int16_t,
    143 as flex_int16_t,
    143 as flex_int16_t,
    143 as flex_int16_t,
    143 as flex_int16_t,
    143 as flex_int16_t,
    143 as flex_int16_t,
    143 as flex_int16_t,
    143 as flex_int16_t,
    143 as flex_int16_t,
    143 as flex_int16_t,
    143 as flex_int16_t,
    143 as flex_int16_t,
    143 as flex_int16_t,
    144 as flex_int16_t,
    18 as flex_int16_t,
    13 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    144 as flex_int16_t,
    144 as flex_int16_t,
    144 as flex_int16_t,
    144 as flex_int16_t,
    0 as flex_int16_t,
    144 as flex_int16_t,
    144 as flex_int16_t,
    144 as flex_int16_t,
    145 as flex_int16_t,
    0 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    0 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    145 as flex_int16_t,
    146 as flex_int16_t,
    146 as flex_int16_t,
    0 as flex_int16_t,
    146 as flex_int16_t,
    146 as flex_int16_t,
    146 as flex_int16_t,
    146 as flex_int16_t,
    146 as flex_int16_t,
    146 as flex_int16_t,
    146 as flex_int16_t,
    146 as flex_int16_t,
    146 as flex_int16_t,
    146 as flex_int16_t,
    146 as flex_int16_t,
    147 as flex_int16_t,
    147 as flex_int16_t,
    147 as flex_int16_t,
    147 as flex_int16_t,
    147 as flex_int16_t,
    147 as flex_int16_t,
    147 as flex_int16_t,
    147 as flex_int16_t,
    147 as flex_int16_t,
    147 as flex_int16_t,
    147 as flex_int16_t,
    147 as flex_int16_t,
    147 as flex_int16_t,
    147 as flex_int16_t,
    148 as flex_int16_t,
    148 as flex_int16_t,
    148 as flex_int16_t,
    148 as flex_int16_t,
    148 as flex_int16_t,
    148 as flex_int16_t,
    148 as flex_int16_t,
    148 as flex_int16_t,
    148 as flex_int16_t,
    148 as flex_int16_t,
    148 as flex_int16_t,
    148 as flex_int16_t,
    148 as flex_int16_t,
    148 as flex_int16_t,
    149 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    149 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    149 as flex_int16_t,
    150 as flex_int16_t,
    150 as flex_int16_t,
    150 as flex_int16_t,
    150 as flex_int16_t,
    150 as flex_int16_t,
    0 as flex_int16_t,
    150 as flex_int16_t,
    150 as flex_int16_t,
    150 as flex_int16_t,
    152 as flex_int16_t,
    0 as flex_int16_t,
    152 as flex_int16_t,
    152 as flex_int16_t,
    152 as flex_int16_t,
    152 as flex_int16_t,
    153 as flex_int16_t,
    153 as flex_int16_t,
    153 as flex_int16_t,
    0 as flex_int16_t,
    153 as flex_int16_t,
    153 as flex_int16_t,
    153 as flex_int16_t,
    156 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    156 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    156 as flex_int16_t,
    157 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    157 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    157 as flex_int16_t,
    158 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    158 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    0 as flex_int16_t,
    158 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
    139 as flex_int16_t,
];
#[unsafe(no_mangle)]
pub unsafe extern "C" fn preproc_push_include(
    mut ctx: *mut preproc_ctx,
    mut filename: *mut ::core::ffi::c_char,
    mut code: *const vkd3d_shader_code,
) -> bool {
    let mut file: *mut preproc_file = ::core::ptr::null_mut::<preproc_file>();
    if !vkd3d_array_reserve(
        &raw mut (*ctx).file_stack as *mut *mut ::core::ffi::c_void,
        &raw mut (*ctx).file_stack_size,
        (*ctx).file_count.wrapping_add(1 as size_t),
        ::core::mem::size_of::<preproc_file>(),
    ) {
        return r#false != 0;
    }
    let c2rust_fresh3 = (*ctx).file_count;
    (*ctx).file_count = (*ctx).file_count.wrapping_add(1);
    file = (*ctx).file_stack.offset(c2rust_fresh3 as isize);
    memset(
        file as *mut ::core::ffi::c_void,
        0 as ::core::ffi::c_int,
        ::core::mem::size_of::<preproc_file>(),
    );
    (*file).code = *code;
    (*file).filename = filename;
    (*file).buffer.lexer_buffer = preproc_yy_scan_bytes(
        (*code).code as *const ::core::ffi::c_char,
        (*code).size as ::core::ffi::c_int,
        (*ctx).scanner,
    ) as *mut ::core::ffi::c_void;
    (*file).buffer.location.source_name = (*file).filename;
    (*file).buffer.location.line = 1 as ::core::ffi::c_uint;
    (*file).buffer.location.column = 1 as ::core::ffi::c_uint;
    (*file).buffer.eof = r#false != 0;
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"preproc_push_include\0".as_ptr() as *const ::core::ffi::c_char,
        b"File stack size is now %zu.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: ((*ctx).file_count) as u64,
            },
        ]
            .as_ptr(),
    );
    (*ctx).last_was_newline = r#true != 0;
    return r#true != 0;
}
pub const YY_MORE_ADJ: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
unsafe extern "C" fn preproc_macro_compare(
    mut key: *const ::core::ffi::c_void,
    mut entry: *const rb_entry,
) -> ::core::ffi::c_int {
    let mut r#macro: *const preproc_macro = (entry as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut preproc_macro;
    let mut name: *const ::core::ffi::c_char = key as *const ::core::ffi::c_char;
    return strcmp(name, (*r#macro).name);
}
unsafe extern "C" fn preproc_macro_rb_free(
    mut entry: *mut rb_entry,
    mut ctx: *mut ::core::ffi::c_void,
) {
    preproc_free_macro(
        (entry as *mut ::core::ffi::c_char).offset(-(0 as ::core::ffi::c_ulong as isize))
            as *mut preproc_macro,
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn preproc_lexer_parse(
    mut compile_info: *const vkd3d_shader_compile_info,
    mut out: *mut vkd3d_shader_code,
    mut message_context: *mut vkd3d_shader_message_context,
) -> ::core::ffi::c_int {
    static mut default_preprocess_info: vkd3d_shader_preprocess_info = vkd3d_shader_preprocess_info {
        r#type: vkd3d_shader_structure_type(
            0 as ::core::ffi::c_int as ::core::ffi::c_uint,
        ),
        next: ::core::ptr::null::<::core::ffi::c_void>(),
        macros: ::core::ptr::null::<vkd3d_shader_macro>(),
        macro_count: 0,
        pfn_open_include: None,
        pfn_close_include: None,
        include_context: ::core::ptr::null_mut::<::core::ffi::c_void>(),
    };
    let mut loc: vkd3d_shader_location = vkd3d_shader_location {
        source_name: ::core::ptr::null::<::core::ffi::c_char>(),
        line: 0,
        column: 0,
    };
    let mut ctx: preproc_ctx = preproc_ctx {
        preprocess_info: ::core::ptr::null::<vkd3d_shader_preprocess_info>(),
        scanner: ::core::ptr::null_mut::<::core::ffi::c_void>(),
        message_context: ::core::ptr::null_mut::<vkd3d_shader_message_context>(),
        buffer: vkd3d_string_buffer {
            buffer: ::core::ptr::null_mut::<::core::ffi::c_char>(),
            buffer_size: 0,
            content_size: 0,
        },
        file_stack: ::core::ptr::null_mut::<preproc_file>(),
        file_count: 0,
        file_stack_size: 0,
        expansion_stack: ::core::ptr::null_mut::<preproc_expansion>(),
        expansion_count: 0,
        expansion_stack_size: 0,
        macros: rb_tree {
            compare: None,
            root: ::core::ptr::null_mut::<rb_entry>(),
        },
        text_func: preproc_func_state {
            r#macro: ::core::ptr::null::<preproc_macro>(),
            arg_count: 0,
            state: C2Rust_Unnamed::STATE_NONE,
            paren_depth: 0,
            arg_values: ::core::ptr::null_mut::<preproc_text>(),
        },
        directive_func: preproc_func_state {
            r#macro: ::core::ptr::null::<preproc_macro>(),
            arg_count: 0,
            state: C2Rust_Unnamed::STATE_NONE,
            paren_depth: 0,
            arg_values: ::core::ptr::null_mut::<preproc_text>(),
        },
        current_directive: 0,
        lookahead_token: 0,
        last_was_newline: false,
        last_was_defined: false,
        error: false,
    };
    let mut source_name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
        ::core::ffi::c_char,
    >();
    let mut i: ::core::ffi::c_uint = 0;
    vkd3d_string_buffer_init(&raw mut ctx.buffer);
    rb_init(
        &raw mut ctx.macros,
        Some(
            preproc_macro_compare
                as unsafe extern "C" fn(
                    *const ::core::ffi::c_void,
                    *const rb_entry,
                ) -> ::core::ffi::c_int,
        ),
    );
    ctx.preprocess_info = vkd3d_find_struct_(
        (*compile_info).next as *const vkd3d_struct,
        vkd3d_shader_structure_type::VKD3D_SHADER_STRUCTURE_TYPE_PREPROCESS_INFO,
    ) as *const vkd3d_shader_preprocess_info;
    if ctx.preprocess_info.is_null() {
        ctx.preprocess_info = &raw const default_preprocess_info;
    }
    ctx.message_context = message_context;
    loc.source_name = if !(*compile_info).source_name.is_null() {
        (*compile_info).source_name
    } else {
        b"<anonymous>\0".as_ptr() as *const ::core::ffi::c_char
    };
    '_fail: {
        source_name = vkd3d_strdup(loc.source_name);
        if !source_name.is_null() {
            i = 0 as ::core::ffi::c_uint;
            while i < (*crate::required(ctx.preprocess_info)).macro_count {
                let mut body: vkd3d_string_buffer = vkd3d_string_buffer {
                    buffer: ::core::ptr::null_mut::<::core::ffi::c_char>(),
                    buffer_size: 0,
                    content_size: 0,
                };
                let mut name: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<
                    ::core::ffi::c_char,
                >();
                vkd3d_string_buffer_init(&raw mut body);
                vkd3d_string_buffer_printf(
                    &raw mut body,
                    b"%s\0".as_ptr() as *const ::core::ffi::c_char,
                    [
                        crate::c2rust_stable_varargs::Slot {
                            pointer: ((*(*crate::required(ctx.preprocess_info)).macros.offset(i as isize))
                                .value) as *const ::core::ffi::c_void,
                        },
                    ]
                        .as_ptr(),
                );
                name = vkd3d_strdup(
                    (*(*crate::required(ctx.preprocess_info)).macros.offset(i as isize)).name,
                );
                if name.is_null() {
                    vkd3d_string_buffer_cleanup(&raw mut body);
                    break '_fail;
                } else if !preproc_add_macro(
                    &raw mut ctx,
                    &raw mut loc,
                    name,
                    ::core::ptr::null_mut::<*mut ::core::ffi::c_char>(),
                    0 as size_t,
                    &raw mut loc,
                    &raw mut body,
                ) {
                    vkd3d_free(name as *mut ::core::ffi::c_void);
                    vkd3d_string_buffer_cleanup(&raw mut body);
                    break '_fail;
                } else {
                    i = i.wrapping_add(1);
                }
            }
            preproc_yylex_init_extra(&raw mut ctx, &raw mut ctx.scanner);
            if !preproc_push_include(
                &raw mut ctx,
                source_name,
                &raw const (*compile_info).source,
            ) {
                preproc_yylex_destroy(ctx.scanner);
            } else {
                preproc_yyparse(ctx.scanner, &raw mut ctx);
                match ctx.directive_func.state {
                    C2Rust_Unnamed::STATE_ARGS => {
                        preproc_warning_(
                            &raw mut ctx,
                            &raw mut loc,
                            vkd3d_shader_error::VKD3D_SHADER_WARNING_PP_UNTERMINATED_MACRO,
                            b"preproc_lexer_parse\0".as_ptr()
                                as *const ::core::ffi::c_char,
                            b"Unterminated macro invocation.\0".as_ptr()
                                as *const ::core::ffi::c_char,
                            ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                        );
                    }
                    C2Rust_Unnamed::STATE_NONE
                    | C2Rust_Unnamed::STATE_IDENTIFIER
                    | _ => {}
                }
                's_138: {
                    match ctx.text_func.state {
                        C2Rust_Unnamed::STATE_ARGS => {
                            preproc_warning_(
                                &raw mut ctx,
                                &raw mut loc,
                                vkd3d_shader_error::VKD3D_SHADER_WARNING_PP_UNTERMINATED_MACRO,
                                b"preproc_lexer_parse\0".as_ptr()
                                    as *const ::core::ffi::c_char,
                                b"Unterminated macro invocation.\0".as_ptr()
                                    as *const ::core::ffi::c_char,
                                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                            );
                        }
                        C2Rust_Unnamed::STATE_IDENTIFIER => {}
                        C2Rust_Unnamed::STATE_NONE | _ => {
                            break 's_138;
                        }
                    }
                    if preproc_is_writing(&raw mut ctx) {
                        vkd3d_string_buffer_printf(
                            &raw mut ctx.buffer,
                            b"%s \0".as_ptr() as *const ::core::ffi::c_char,
                            [
                                crate::c2rust_stable_varargs::Slot {
                                    pointer: ((*crate::required(ctx.text_func.r#macro)).name)
                                        as *const ::core::ffi::c_void,
                                },
                            ]
                                .as_ptr(),
                        );
                    }
                }
                preproc_func_state_cleanup(&raw mut ctx.directive_func);
                preproc_func_state_cleanup(&raw mut ctx.text_func);
                while ctx.file_count != 0 {
                    preproc_pop_buffer(&raw mut ctx);
                }
                preproc_yylex_destroy(ctx.scanner);
                rb_destroy(
                    &raw mut ctx.macros,
                    Some(
                        preproc_macro_rb_free
                            as unsafe extern "C" fn(
                                *mut rb_entry,
                                *mut ::core::ffi::c_void,
                            ) -> (),
                    ),
                    NULL,
                );
                vkd3d_free(ctx.file_stack as *mut ::core::ffi::c_void);
                vkd3d_free(ctx.expansion_stack as *mut ::core::ffi::c_void);
                if ctx.error {
                    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
                    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
                    vkd3d_debug_channel_printf(
                        vkd3d_dbg_channel,
                        VKD3D_DEBUG_ENV_NAME.as_ptr(),
                        vkd3d_dbg_class,
                        b"preproc_lexer_parse\0".as_ptr() as *const ::core::ffi::c_char,
                        b"Failed to preprocess.\n\0".as_ptr()
                            as *const ::core::ffi::c_char,
                        ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>(),
                    );
                    vkd3d_string_buffer_cleanup(&raw mut ctx.buffer);
                    return vkd3d_result::VKD3D_ERROR_INVALID_SHADER.0;
                }
                vkd3d_string_buffer_trace_(
                    &raw mut ctx.buffer,
                    b"preproc_lexer_parse\0".as_ptr() as *const ::core::ffi::c_char,
                );
                vkd3d_shader_code_from_string_buffer(out, &raw mut ctx.buffer);
                return vkd3d_result::VKD3D_OK.0;
            }
        }
    }
    rb_destroy(
        &raw mut ctx.macros,
        Some(
            preproc_macro_rb_free
                as unsafe extern "C" fn(*mut rb_entry, *mut ::core::ffi::c_void) -> (),
        ),
        NULL,
    );
    vkd3d_free(source_name as *mut ::core::ffi::c_void);
    vkd3d_string_buffer_cleanup(&raw mut ctx.buffer);
    return vkd3d_result::VKD3D_ERROR_OUT_OF_MEMORY.0;
}
pub const INITIAL: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const C_COMMENT: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const CXX_COMMENT: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
pub const ERROR: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const INCLUDE: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const LINE: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
pub const YY_READ_BUF_SIZE: ::core::ffi::c_int = 8192 as ::core::ffi::c_int;
pub const YY_START_STACK_INCR: ::core::ffi::c_int = 25 as ::core::ffi::c_int;
unsafe extern "C" fn preproc_lexer_lex(
    mut yylval_param: *mut PREPROC_YYSTYPE,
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
            preproc_yyensure_buffer_stack(yyscanner);
            *(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize) = preproc_yy_create_buffer(
                (*yyg).yyin_r,
                YY_BUF_SIZE,
                yyscanner,
            );
        }
        preproc_yy_load_buffer_state(yyscanner);
    }
    's_73: loop {
        yy_cp = (*yyg).yy_c_buf_p;
        *yy_cp = (*yyg).yy_hold_char;
        yy_bp = yy_cp;
        yy_current_state = (*yyg).yy_start as yy_state_type;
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
                    if yy_current_state >= 140 as ::core::ffi::c_int {
                        yy_c = yy_meta[yy_c as usize];
                    }
                }
                yy_current_state = yy_nxt[(yy_base[yy_current_state as usize]
                    as ::core::ffi::c_int + yy_c as ::core::ffi::c_int) as usize]
                    as yy_state_type;
                yy_cp = yy_cp.offset(1);
                if yy_current_state == 139 as ::core::ffi::c_int {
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
                        1 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            yy_push_state(CXX_COMMENT, yyscanner);
                            continue 's_73;
                        }
                        2 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            yy_push_state(C_COMMENT, yyscanner);
                            continue 's_73;
                        }
                        3 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            continue 's_73;
                        }
                        4 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            yy_pop_state(yyscanner);
                            (*yyg).yy_start = 1 as ::core::ffi::c_int
                                + 2 as ::core::ffi::c_int * INITIAL;
                            return preproc_yytokentype::T_NEWLINE.0;
                        }
                        5 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            yy_pop_state(yyscanner);
                            continue 's_73;
                        }
                        45 | 46 => {
                            yy_pop_state(yyscanner);
                            (*yyg).yy_start = 1 as ::core::ffi::c_int
                                + 2 as ::core::ffi::c_int * INITIAL;
                            return YY_NULL;
                        }
                        6 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            continue 's_73;
                        }
                        7 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            continue 's_73;
                        }
                        8 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            return preproc_yytokentype::T_STRING.0;
                        }
                        9 => {
                            *yy_cp = (*yyg).yy_hold_char;
                            yy_cp = yy_bp.offset(7 as ::core::ffi::c_int as isize);
                            (*yyg).yy_c_buf_p = yy_cp;
                            (*yyg).yytext_r = yy_bp;
                            (*yyg).yyleng_r = yy_cp.offset_from(yy_bp)
                                as ::core::ffi::c_int;
                            (*yyg).yy_hold_char = *yy_cp;
                            *yy_cp = '\0' as ::core::ffi::c_char;
                            (*yyg).yy_c_buf_p = yy_cp;
                            update_location(preproc_yyget_extra(yyscanner));
                            return preproc_yytokentype::T_DEFINED.0;
                        }
                        10 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            return preproc_yytokentype::T_DEFINED.0;
                        }
                        11 => {
                            *yy_cp = (*yyg).yy_hold_char;
                            yy_cp = yy_cp.offset(-(1 as ::core::ffi::c_int as isize));
                            (*yyg).yy_c_buf_p = yy_cp;
                            (*yyg).yytext_r = yy_bp;
                            (*yyg).yyleng_r = yy_cp.offset_from(yy_bp)
                                as ::core::ffi::c_int;
                            (*yyg).yy_hold_char = *yy_cp;
                            *yy_cp = '\0' as ::core::ffi::c_char;
                            (*yyg).yy_c_buf_p = yy_cp;
                            update_location(preproc_yyget_extra(yyscanner));
                            return preproc_yytokentype::T_IDENTIFIER_PAREN.0;
                        }
                        12 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            return preproc_yytokentype::T_IDENTIFIER.0;
                        }
                        13 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            return preproc_yytokentype::T_LE.0;
                        }
                        14 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            return preproc_yytokentype::T_GE.0;
                        }
                        15 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            return preproc_yytokentype::T_EQ.0;
                        }
                        16 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            return preproc_yytokentype::T_NE.0;
                        }
                        17 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            return preproc_yytokentype::T_AND.0;
                        }
                        18 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            return preproc_yytokentype::T_OR.0;
                        }
                        19 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            return preproc_yytokentype::T_TEXT.0;
                        }
                        20 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            return preproc_yytokentype::T_TEXT.0;
                        }
                        21 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            return preproc_yytokentype::T_TEXT.0;
                        }
                        22 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            return preproc_yytokentype::T_TEXT.0;
                        }
                        23 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            return preproc_yytokentype::T_INTEGER.0;
                        }
                        24 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            return preproc_yytokentype::T_INTEGER.0;
                        }
                        25 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            return preproc_yytokentype::T_INTEGER.0;
                        }
                        26 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            return preproc_yytokentype::T_CONCAT.0;
                        }
                        27 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            return preproc_yytokentype::T_TEXT.0;
                        }
                        28 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            return preproc_yytokentype::T_TEXT.0;
                        }
                        29 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            return preproc_yytokentype::T_TEXT.0;
                        }
                        30 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            return preproc_yytokentype::T_TEXT.0;
                        }
                        31 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            return preproc_yytokentype::T_TEXT.0;
                        }
                        32 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            return preproc_yytokentype::T_TEXT.0;
                        }
                        33 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            return preproc_yytokentype::T_STRING.0;
                        }
                        34 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            return preproc_yytokentype::T_STRING.0;
                        }
                        35 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            return preproc_yytokentype::T_TEXT.0;
                        }
                        36 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            let mut ctx: *mut preproc_ctx = preproc_yyget_extra(
                                yyscanner,
                            );
                            let mut p: *const ::core::ffi::c_char = ::core::ptr::null::<
                                ::core::ffi::c_char,
                            >();
                            if !(*ctx).last_was_newline {
                                let mut exp: *mut preproc_expansion = ::core::ptr::null_mut::<
                                    preproc_expansion,
                                >();
                                exp = preproc_get_top_expansion(ctx);
                                if !exp.is_null() && !(*crate::required(exp)).r#macro.is_null()
                                    && (*(*crate::required(exp)).r#macro).arg_count != 0
                                {
                                    return preproc_yytokentype::T_HASHSTRING.0;
                                }
                                let mut yyless_macro_arg: ::core::ffi::c_int = 1
                                    as ::core::ffi::c_int;
                                *yy_cp = (*yyg).yy_hold_char;
                                yy_cp = yy_bp
                                    .offset(yyless_macro_arg as isize)
                                    .offset(-(YY_MORE_ADJ as isize));
                                (*yyg).yy_c_buf_p = yy_cp;
                                (*yyg).yytext_r = yy_bp;
                                (*yyg).yyleng_r = yy_cp.offset_from(yy_bp)
                                    as ::core::ffi::c_int;
                                (*yyg).yy_hold_char = *yy_cp;
                                *yy_cp = '\0' as ::core::ffi::c_char;
                                (*yyg).yy_c_buf_p = yy_cp;
                                return preproc_yytokentype::T_TEXT.0;
                            }
                            p = (*yyg).yytext_r.offset(1 as ::core::ffi::c_int as isize);
                            while !strchr(
                                    b" \t\0".as_ptr() as *const ::core::ffi::c_char,
                                    *p as ::core::ffi::c_int,
                                )
                                .is_null()
                            {
                                p = p.offset(1);
                            }
                            if strcmp(
                                p,
                                b"error\0".as_ptr() as *const ::core::ffi::c_char,
                            ) == 0
                            {
                                (*yyg).yy_start = 1 as ::core::ffi::c_int
                                    + 2 as ::core::ffi::c_int * ERROR;
                                return preproc_yytokentype::T_ERROR.0;
                            }
                            if strcmp(
                                p,
                                b"include\0".as_ptr() as *const ::core::ffi::c_char,
                            ) == 0
                            {
                                (*yyg).yy_start = 1 as ::core::ffi::c_int
                                    + 2 as ::core::ffi::c_int * INCLUDE;
                                return preproc_yytokentype::T_INCLUDE.0;
                            }
                            if strcmp(
                                p,
                                b"line\0".as_ptr() as *const ::core::ffi::c_char,
                            ) == 0
                            {
                                (*yyg).yy_start = 1 as ::core::ffi::c_int
                                    + 2 as ::core::ffi::c_int * LINE;
                                return preproc_yytokentype::T_LINE.0;
                            }
                            if strcmp(
                                p,
                                b"define\0".as_ptr() as *const ::core::ffi::c_char,
                            ) == 0
                            {
                                return preproc_yytokentype::T_DEFINE.0;
                            }
                            if strcmp(
                                p,
                                b"elif\0".as_ptr() as *const ::core::ffi::c_char,
                            ) == 0
                            {
                                return preproc_yytokentype::T_ELIF.0;
                            }
                            if strcmp(
                                p,
                                b"else\0".as_ptr() as *const ::core::ffi::c_char,
                            ) == 0
                            {
                                return preproc_yytokentype::T_ELSE.0;
                            }
                            if strcmp(
                                p,
                                b"endif\0".as_ptr() as *const ::core::ffi::c_char,
                            ) == 0
                            {
                                return preproc_yytokentype::T_ENDIF.0;
                            }
                            if strcmp(p, b"if\0".as_ptr() as *const ::core::ffi::c_char)
                                == 0
                            {
                                return preproc_yytokentype::T_IF.0;
                            }
                            if strcmp(
                                p,
                                b"ifdef\0".as_ptr() as *const ::core::ffi::c_char,
                            ) == 0
                            {
                                return preproc_yytokentype::T_IFDEF.0;
                            }
                            if strcmp(
                                p,
                                b"ifndef\0".as_ptr() as *const ::core::ffi::c_char,
                            ) == 0
                            {
                                return preproc_yytokentype::T_IFNDEF.0;
                            }
                            if strcmp(
                                p,
                                b"pragma\0".as_ptr() as *const ::core::ffi::c_char,
                            ) == 0
                            {
                                return preproc_yytokentype::T_PRAGMA.0;
                            }
                            if strcmp(
                                p,
                                b"undef\0".as_ptr() as *const ::core::ffi::c_char,
                            ) == 0
                            {
                                return preproc_yytokentype::T_UNDEF.0;
                            }
                            preproc_warning_(
                                ctx,
                                preproc_yyget_lloc(yyscanner),
                                vkd3d_shader_error::VKD3D_SHADER_WARNING_PP_UNKNOWN_DIRECTIVE,
                                b"preproc_lexer_lex\0".as_ptr()
                                    as *const ::core::ffi::c_char,
                                b"Ignoring unknown directive \"%s\".\0".as_ptr()
                                    as *const ::core::ffi::c_char,
                                [
                                    crate::c2rust_stable_varargs::Slot {
                                        pointer: ((*yyg).yytext_r) as *const ::core::ffi::c_void,
                                    },
                                ]
                                    .as_ptr(),
                            );
                            return preproc_yytokentype::T_TEXT.0;
                        }
                        37 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            continue 's_73;
                        }
                        38 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            (*yyg).yy_start = 1 as ::core::ffi::c_int
                                + 2 as ::core::ffi::c_int * INITIAL;
                            return preproc_yytokentype::T_NEWLINE.0;
                        }
                        44 | 48 | 47 | 49 => {
                            (*yyg).yy_start = 1 as ::core::ffi::c_int
                                + 2 as ::core::ffi::c_int * INITIAL;
                            return YY_NULL;
                        }
                        39 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            continue 's_73;
                        }
                        40 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            return *(*yyg).yytext_r.offset(0isize) as ::core::ffi::c_int;
                        }
                        41 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            return preproc_yytokentype::T_TEXT.0;
                        }
                        42 => {
                            update_location(preproc_yyget_extra(yyscanner));
                            yy_fatal_error(
                                b"flex scanner jammed\0".as_ptr()
                                    as *const ::core::ffi::c_char,
                                yyscanner,
                            );
                        }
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
                (*b).yy_ch_buf = preproc_yyrealloc(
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
            preproc_yyrestart((*yyg).yyin_r, yyscanner);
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
            .yy_ch_buf = preproc_yyrealloc(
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
            if yy_current_state >= 140 as ::core::ffi::c_int {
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
        if yy_current_state >= 140 as ::core::ffi::c_int {
            yy_c = yy_meta[yy_c as usize];
        }
    }
    yy_current_state = yy_nxt[(yy_base[yy_current_state as usize] as ::core::ffi::c_int
        + yy_c as ::core::ffi::c_int) as usize] as yy_state_type;
    yy_is_jam = (yy_current_state == 139 as ::core::ffi::c_int) as ::core::ffi::c_int;
    return if yy_is_jam != 0 { 0 as yy_state_type } else { yy_current_state };
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn preproc_yyrestart(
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
        preproc_yyensure_buffer_stack(yyscanner);
        *(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize) = preproc_yy_create_buffer(
            (*yyg).yyin_r,
            YY_BUF_SIZE,
            yyscanner,
        );
    }
    preproc_yy_init_buffer(
        if !(*yyg).yy_buffer_stack.is_null() {
            *(*yyg).yy_buffer_stack.offset((*yyg).yy_buffer_stack_top as isize)
        } else {
            ::core::ptr::null_mut::<yy_buffer_state>()
        },
        input_file,
        yyscanner,
    );
    preproc_yy_load_buffer_state(yyscanner);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn preproc_yy_switch_to_buffer(
    mut new_buffer: YY_BUFFER_STATE,
    mut yyscanner: yyscan_t,
) {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    preproc_yyensure_buffer_stack(yyscanner);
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
    preproc_yy_load_buffer_state(yyscanner);
    (*yyg).yy_did_buffer_switch_on_eof = 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn preproc_yy_load_buffer_state(mut yyscanner: yyscan_t) {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    (*crate::required(yyg)).yy_n_chars = (**(*crate::required(yyg))
        .yy_buffer_stack
        .offset((*crate::required(yyg)).yy_buffer_stack_top as isize))
        .yy_n_chars;
    (*crate::required(yyg)).yy_c_buf_p = (**(*crate::required(yyg))
        .yy_buffer_stack
        .offset((*crate::required(yyg)).yy_buffer_stack_top as isize))
        .yy_buf_pos;
    (*crate::required(yyg)).yytext_r = (*crate::required(yyg)).yy_c_buf_p;
    (*crate::required(yyg)).yyin_r = (**(*crate::required(yyg))
        .yy_buffer_stack
        .offset((*crate::required(yyg)).yy_buffer_stack_top as isize))
        .yy_input_file;
    (*crate::required(yyg)).yy_hold_char = *(*crate::required(yyg)).yy_c_buf_p;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn preproc_yy_create_buffer(
    mut file: *mut FILE,
    mut size: ::core::ffi::c_int,
    mut yyscanner: yyscan_t,
) -> YY_BUFFER_STATE {
    let mut b: YY_BUFFER_STATE = ::core::ptr::null_mut::<yy_buffer_state>();
    b = preproc_yyalloc(::core::mem::size_of::<yy_buffer_state>(), yyscanner)
        as YY_BUFFER_STATE;
    if b.is_null() {
        yy_fatal_error(
            b"out of dynamic memory in yy_create_buffer()\0".as_ptr()
                as *const ::core::ffi::c_char,
            yyscanner,
        );
    }
    (*b).yy_buf_size = size;
    (*b).yy_ch_buf = preproc_yyalloc(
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
    preproc_yy_init_buffer(b, file, yyscanner);
    return b;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn preproc_yy_delete_buffer(
    mut b: YY_BUFFER_STATE,
    mut yyscanner: yyscan_t,
) {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    if b.is_null() {
        return;
    }
    if b
        == if !(*crate::required(yyg)).yy_buffer_stack.is_null() {
            *(*crate::required(yyg)).yy_buffer_stack.offset((*crate::required(yyg)).yy_buffer_stack_top as isize)
        } else {
            ::core::ptr::null_mut::<yy_buffer_state>()
        }
    {
        *(*crate::required(yyg)).yy_buffer_stack.offset((*crate::required(yyg)).yy_buffer_stack_top as isize) = ::core::ptr::null_mut::<
            yy_buffer_state,
        >();
    }
    if (*crate::required(b)).yy_is_our_buffer != 0 {
        preproc_yyfree((*crate::required(b)).yy_ch_buf as *mut ::core::ffi::c_void, yyscanner);
    }
    preproc_yyfree(b as *mut ::core::ffi::c_void, yyscanner);
}
unsafe extern "C" fn preproc_yy_init_buffer(
    mut b: YY_BUFFER_STATE,
    mut file: *mut FILE,
    mut yyscanner: yyscan_t,
) {
    let mut oerrno: ::core::ffi::c_int = *__errno_location();
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    preproc_yy_flush_buffer(b, yyscanner);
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
pub unsafe extern "C" fn preproc_yy_flush_buffer(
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
        preproc_yy_load_buffer_state(yyscanner);
    }
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn preproc_yypush_buffer_state(
    mut new_buffer: YY_BUFFER_STATE,
    mut yyscanner: yyscan_t,
) {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    if new_buffer.is_null() {
        return;
    }
    preproc_yyensure_buffer_stack(yyscanner);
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
    preproc_yy_load_buffer_state(yyscanner);
    (*yyg).yy_did_buffer_switch_on_eof = 1 as ::core::ffi::c_int;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn preproc_yypop_buffer_state(mut yyscanner: yyscan_t) {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    if if !(*crate::required(yyg)).yy_buffer_stack.is_null() {
        *(*crate::required(yyg)).yy_buffer_stack.offset((*crate::required(yyg)).yy_buffer_stack_top as isize)
    } else {
        ::core::ptr::null_mut::<yy_buffer_state>()
    }
        .is_null()
    {
        return;
    }
    preproc_yy_delete_buffer(
        if !(*crate::required(yyg)).yy_buffer_stack.is_null() {
            *(*crate::required(yyg)).yy_buffer_stack.offset((*crate::required(yyg)).yy_buffer_stack_top as isize)
        } else {
            ::core::ptr::null_mut::<yy_buffer_state>()
        },
        yyscanner,
    );
    *(*crate::required(yyg)).yy_buffer_stack.offset((*crate::required(yyg)).yy_buffer_stack_top as isize) = ::core::ptr::null_mut::<
        yy_buffer_state,
    >();
    if (*crate::required(yyg)).yy_buffer_stack_top > 0 as size_t {
        (*crate::required(yyg)).yy_buffer_stack_top = (*crate::required(yyg)).yy_buffer_stack_top.wrapping_sub(1);
    }
    if !if !(*crate::required(yyg)).yy_buffer_stack.is_null() {
        *(*crate::required(yyg)).yy_buffer_stack.offset((*crate::required(yyg)).yy_buffer_stack_top as isize)
    } else {
        ::core::ptr::null_mut::<yy_buffer_state>()
    }
        .is_null()
    {
        preproc_yy_load_buffer_state(yyscanner);
        (*crate::required(yyg)).yy_did_buffer_switch_on_eof = 1 as ::core::ffi::c_int;
    }
}
unsafe extern "C" fn preproc_yyensure_buffer_stack(mut yyscanner: yyscan_t) {
    let mut num_to_alloc: yy_size_t = 0;
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    if (*yyg).yy_buffer_stack.is_null() {
        num_to_alloc = 1 as yy_size_t;
        (*yyg).yy_buffer_stack = preproc_yyalloc(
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
        (*yyg).yy_buffer_stack = preproc_yyrealloc(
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
pub unsafe extern "C" fn preproc_yy_scan_buffer(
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
    b = preproc_yyalloc(::core::mem::size_of::<yy_buffer_state>(), yyscanner)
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
    preproc_yy_switch_to_buffer(b, yyscanner);
    return b;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn preproc_yy_scan_string(
    mut yystr: *const ::core::ffi::c_char,
    mut yyscanner: yyscan_t,
) -> YY_BUFFER_STATE {
    return preproc_yy_scan_bytes(yystr, strlen(yystr) as ::core::ffi::c_int, yyscanner);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn preproc_yy_scan_bytes(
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
    buf = preproc_yyalloc(n, yyscanner) as *mut ::core::ffi::c_char;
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
    b = preproc_yy_scan_buffer(buf, n, yyscanner);
    if b.is_null() {
        yy_fatal_error(
            b"bad buffer in yy_scan_bytes()\0".as_ptr() as *const ::core::ffi::c_char,
            yyscanner,
        );
    }
    (*crate::required(b)).yy_is_our_buffer = 1 as ::core::ffi::c_int;
    return b;
}
unsafe extern "C" fn yy_push_state(
    mut _new_state: ::core::ffi::c_int,
    mut yyscanner: yyscan_t,
) {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    if (*yyg).yy_start_stack_ptr >= (*yyg).yy_start_stack_depth {
        let mut new_size: yy_size_t = 0;
        (*yyg).yy_start_stack_depth += YY_START_STACK_INCR;
        new_size = ((*yyg).yy_start_stack_depth as yy_size_t)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_int>());
        if (*yyg).yy_start_stack.is_null() {
            (*yyg).yy_start_stack = preproc_yyalloc(new_size, yyscanner)
                as *mut ::core::ffi::c_int;
        } else {
            (*yyg).yy_start_stack = preproc_yyrealloc(
                (*yyg).yy_start_stack as *mut ::core::ffi::c_void,
                new_size,
                yyscanner,
            ) as *mut ::core::ffi::c_int;
        }
        if (*yyg).yy_start_stack.is_null() {
            yy_fatal_error(
                b"out of memory expanding start-condition stack\0".as_ptr()
                    as *const ::core::ffi::c_char,
                yyscanner,
            );
        }
    }
    let c2rust_fresh5 = (*yyg).yy_start_stack_ptr;
    (*yyg).yy_start_stack_ptr += 1;
    *(*yyg).yy_start_stack.offset(c2rust_fresh5 as isize) = ((*yyg).yy_start
        - 1 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int;
    (*yyg).yy_start = 1 as ::core::ffi::c_int + 2 as ::core::ffi::c_int * _new_state;
}
unsafe extern "C" fn yy_pop_state(mut yyscanner: yyscan_t) {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    (*yyg).yy_start_stack_ptr -= 1;
    if (*yyg).yy_start_stack_ptr < 0 as ::core::ffi::c_int {
        yy_fatal_error(
            b"start-condition stack underflow\0".as_ptr() as *const ::core::ffi::c_char,
            yyscanner,
        );
    }
    (*yyg).yy_start = 1 as ::core::ffi::c_int
        + 2 as ::core::ffi::c_int
            * *(*yyg).yy_start_stack.offset((*yyg).yy_start_stack_ptr as isize);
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
pub unsafe extern "C" fn preproc_yyget_extra(
    mut yyscanner: yyscan_t,
) -> *mut preproc_ctx {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    return (*yyg).yyextra_r;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn preproc_yyget_lineno(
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
pub unsafe extern "C" fn preproc_yyget_column(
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
pub unsafe extern "C" fn preproc_yyget_in(mut yyscanner: yyscan_t) -> *mut FILE {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    return (*yyg).yyin_r;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn preproc_yyget_out(mut yyscanner: yyscan_t) -> *mut FILE {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    return (*yyg).yyout_r;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn preproc_yyget_leng(
    mut yyscanner: yyscan_t,
) -> ::core::ffi::c_int {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    return (*yyg).yyleng_r;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn preproc_yyget_text(
    mut yyscanner: yyscan_t,
) -> *mut ::core::ffi::c_char {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    return (*yyg).yytext_r;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn preproc_yyset_extra(
    mut user_defined: *mut preproc_ctx,
    mut yyscanner: yyscan_t,
) {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    (*yyg).yyextra_r = user_defined;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn preproc_yyset_lineno(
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
pub unsafe extern "C" fn preproc_yyset_column(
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
pub unsafe extern "C" fn preproc_yyset_in(
    mut _in_str: *mut FILE,
    mut yyscanner: yyscan_t,
) {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    (*yyg).yyin_r = _in_str;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn preproc_yyset_out(
    mut _out_str: *mut FILE,
    mut yyscanner: yyscan_t,
) {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    (*yyg).yyout_r = _out_str;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn preproc_yyget_debug(
    mut yyscanner: yyscan_t,
) -> ::core::ffi::c_int {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    return (*yyg).yy_flex_debug_r;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn preproc_yyset_debug(
    mut _bdebug: ::core::ffi::c_int,
    mut yyscanner: yyscan_t,
) {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    (*yyg).yy_flex_debug_r = _bdebug;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn preproc_yyget_lval(
    mut yyscanner: yyscan_t,
) -> *mut PREPROC_YYSTYPE {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    return (*yyg).yylval_r;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn preproc_yyset_lval(
    mut yylval_param: *mut PREPROC_YYSTYPE,
    mut yyscanner: yyscan_t,
) {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    (*yyg).yylval_r = yylval_param;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn preproc_yyget_lloc(
    mut yyscanner: yyscan_t,
) -> *mut vkd3d_shader_location {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    return (*yyg).yylloc_r;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn preproc_yyset_lloc(
    mut yylloc_param: *mut vkd3d_shader_location,
    mut yyscanner: yyscan_t,
) {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    (*yyg).yylloc_r = yylloc_param;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn preproc_yylex_init(
    mut ptr_yy_globals: *mut yyscan_t,
) -> ::core::ffi::c_int {
    if ptr_yy_globals.is_null() {
        *__errno_location() = EINVAL;
        return 1 as ::core::ffi::c_int;
    }
    *ptr_yy_globals = preproc_yyalloc(::core::mem::size_of::<yyguts_t>(), NULL);
    if (*ptr_yy_globals).is_null() {
        *__errno_location() = ENOMEM;
        return 1 as ::core::ffi::c_int;
    }
    memset(*ptr_yy_globals, 0 as ::core::ffi::c_int, ::core::mem::size_of::<yyguts_t>());
    return yy_init_globals(*ptr_yy_globals);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn preproc_yylex_init_extra(
    mut yy_user_defined: *mut preproc_ctx,
    mut ptr_yy_globals: *mut yyscan_t,
) -> ::core::ffi::c_int {
    let mut dummy_yyguts: yyguts_t = yyguts_t {
        yyextra_r: ::core::ptr::null_mut::<preproc_ctx>(),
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
        yylval_r: ::core::ptr::null_mut::<PREPROC_YYSTYPE>(),
        yylloc_r: ::core::ptr::null_mut::<vkd3d_shader_location>(),
    };
    preproc_yyset_extra(yy_user_defined, &raw mut dummy_yyguts as yyscan_t);
    if ptr_yy_globals.is_null() {
        *__errno_location() = EINVAL;
        return 1 as ::core::ffi::c_int;
    }
    *ptr_yy_globals = preproc_yyalloc(
        ::core::mem::size_of::<yyguts_t>(),
        &raw mut dummy_yyguts as yyscan_t,
    );
    if (*ptr_yy_globals).is_null() {
        *__errno_location() = ENOMEM;
        return 1 as ::core::ffi::c_int;
    }
    memset(*ptr_yy_globals, 0 as ::core::ffi::c_int, ::core::mem::size_of::<yyguts_t>());
    preproc_yyset_extra(yy_user_defined, *ptr_yy_globals);
    return yy_init_globals(*ptr_yy_globals);
}
unsafe extern "C" fn yy_init_globals(mut yyscanner: yyscan_t) -> ::core::ffi::c_int {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    (*crate::required(yyg)).yy_buffer_stack = ::core::ptr::null_mut::<YY_BUFFER_STATE>();
    (*crate::required(yyg)).yy_buffer_stack_top = 0 as size_t;
    (*crate::required(yyg)).yy_buffer_stack_max = 0 as size_t;
    (*crate::required(yyg)).yy_c_buf_p = ::core::ptr::null_mut::<::core::ffi::c_char>();
    (*crate::required(yyg)).yy_init = 0 as ::core::ffi::c_int;
    (*crate::required(yyg)).yy_start = 0 as ::core::ffi::c_int;
    (*crate::required(yyg)).yy_start_stack_ptr = 0 as ::core::ffi::c_int;
    (*crate::required(yyg)).yy_start_stack_depth = 0 as ::core::ffi::c_int;
    (*crate::required(yyg)).yy_start_stack = ::core::ptr::null_mut::<::core::ffi::c_int>();
    (*crate::required(yyg)).yyin_r = ::core::ptr::null_mut::<FILE>();
    (*crate::required(yyg)).yyout_r = ::core::ptr::null_mut::<FILE>();
    return 0 as ::core::ffi::c_int;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn preproc_yylex_destroy(
    mut yyscanner: yyscan_t,
) -> ::core::ffi::c_int {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    while !if !(*crate::required(yyg)).yy_buffer_stack.is_null() {
        *(*crate::required(yyg)).yy_buffer_stack.offset((*crate::required(yyg)).yy_buffer_stack_top as isize)
    } else {
        ::core::ptr::null_mut::<yy_buffer_state>()
    }
        .is_null()
    {
        preproc_yy_delete_buffer(
            if !(*crate::required(yyg)).yy_buffer_stack.is_null() {
                *(*crate::required(yyg)).yy_buffer_stack.offset((*crate::required(yyg)).yy_buffer_stack_top as isize)
            } else {
                ::core::ptr::null_mut::<yy_buffer_state>()
            },
            yyscanner,
        );
        *(*crate::required(yyg)).yy_buffer_stack.offset((*crate::required(yyg)).yy_buffer_stack_top as isize) = ::core::ptr::null_mut::<
            yy_buffer_state,
        >();
        preproc_yypop_buffer_state(yyscanner);
    }
    preproc_yyfree((*crate::required(yyg)).yy_buffer_stack as *mut ::core::ffi::c_void, yyscanner);
    (*crate::required(yyg)).yy_buffer_stack = ::core::ptr::null_mut::<YY_BUFFER_STATE>();
    preproc_yyfree((*crate::required(yyg)).yy_start_stack as *mut ::core::ffi::c_void, yyscanner);
    (*crate::required(yyg)).yy_start_stack = ::core::ptr::null_mut::<::core::ffi::c_int>();
    yy_init_globals(yyscanner);
    preproc_yyfree(yyscanner, yyscanner);
    yyscanner = NULL as yyscan_t;
    return 0 as ::core::ffi::c_int;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn preproc_yyalloc(
    mut size: yy_size_t,
    mut yyscanner: yyscan_t,
) -> *mut ::core::ffi::c_void {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    return malloc(size);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn preproc_yyrealloc(
    mut ptr: *mut ::core::ffi::c_void,
    mut size: yy_size_t,
    mut yyscanner: yyscan_t,
) -> *mut ::core::ffi::c_void {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    return realloc(ptr, size);
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn preproc_yyfree(
    mut ptr: *mut ::core::ffi::c_void,
    mut yyscanner: yyscan_t,
) {
    let mut yyg: *mut yyguts_t = yyscanner as *mut yyguts_t;
    free(ptr as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void);
}
