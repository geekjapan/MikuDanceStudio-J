unsafe extern "C" {
    unsafe fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    unsafe fn free(__ptr: *mut ::core::ffi::c_void);
    unsafe fn memcmp(
        __s1: *const ::core::ffi::c_void,
        __s2: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> ::core::ffi::c_int;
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
}
pub type size_t = usize;
pub type uint8_t = u8;
pub type uint32_t = u32;
pub type HRESULT = ::core::ffi::c_int;
pub type ULONG = ::core::ffi::c_uint;
pub type ULONG_PTR = ::core::ffi::c_ulong;
pub type SIZE_T = ULONG_PTR;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _GUID {
    pub Data1: ::core::ffi::c_uint,
    pub Data2: ::core::ffi::c_ushort,
    pub Data3: ::core::ffi::c_ushort,
    pub Data4: [::core::ffi::c_uchar; 8],
}
pub type GUID = _GUID;
pub type IID = GUID;
pub type ID3DBlob = ID3D10Blob;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ID3D10Blob {
    pub lpVtbl: *const ID3D10BlobVtbl,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ID3D10BlobVtbl {
    pub QueryInterface: Option<
        unsafe extern "C" fn(
            *mut ID3D10Blob,
            *const IID,
            *mut *mut ::core::ffi::c_void,
        ) -> HRESULT,
    >,
    pub AddRef: Option<unsafe extern "C" fn(*mut ID3D10Blob) -> ULONG>,
    pub Release: Option<unsafe extern "C" fn(*mut ID3D10Blob) -> ULONG>,
    pub GetBufferPointer: Option<
        unsafe extern "C" fn(*mut ID3D10Blob) -> *mut ::core::ffi::c_void,
    >,
    pub GetBufferSize: Option<unsafe extern "C" fn(*mut ID3D10Blob) -> SIZE_T>,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct vkd3d_blob {
    pub ID3DBlob_iface: ID3D10Blob,
    pub refcount: ::core::ffi::c_uint,
    pub buffer: *mut ::core::ffi::c_void,
    pub size: SIZE_T,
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
pub const S_OK: HRESULT = 0 as ::core::ffi::c_int;
pub const E_NOINTERFACE: HRESULT = 0x80004002 as ::core::ffi::c_uint as HRESULT;
pub const E_OUTOFMEMORY: HRESULT = 0x8007000e as ::core::ffi::c_uint as HRESULT;
#[unsafe(no_mangle)]
pub static mut IID_IUnknown: GUID = _GUID {
    Data1: 0 as ::core::ffi::c_uint,
    Data2: 0 as ::core::ffi::c_ushort,
    Data3: 0 as ::core::ffi::c_ushort,
    Data4: [
        0xc0 as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_uchar,
        0x46 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D10Blob: GUID = _GUID {
    Data1: 0x8ba5fb08 as ::core::ffi::c_uint,
    Data2: 0x5195 as ::core::ffi::c_ushort,
    Data3: 0x40e2 as ::core::ffi::c_ushort,
    Data4: [
        0xac as ::core::ffi::c_uchar,
        0x58 as ::core::ffi::c_uchar,
        0xd as ::core::ffi::c_uchar,
        0x98 as ::core::ffi::c_uchar,
        0x9c as ::core::ffi::c_uchar,
        0x3a as ::core::ffi::c_uchar,
        0x1 as ::core::ffi::c_uchar,
        0x2 as ::core::ffi::c_uchar,
    ],
};
#[inline]
unsafe extern "C" fn ID3D10Blob_AddRef(mut This: *mut ID3D10Blob) -> ULONG {
    return (*(*This).lpVtbl).AddRef.expect("non-null function pointer")(This);
}
#[unsafe(no_mangle)]
pub static mut IID_ID3D12Object: GUID = _GUID {
    Data1: 0xc4fec28f as ::core::ffi::c_uint,
    Data2: 0x7966 as ::core::ffi::c_ushort,
    Data3: 0x4e95 as ::core::ffi::c_ushort,
    Data4: [
        0x9f as ::core::ffi::c_uchar,
        0x94 as ::core::ffi::c_uchar,
        0xf4 as ::core::ffi::c_uchar,
        0x31 as ::core::ffi::c_uchar,
        0xcb as ::core::ffi::c_uchar,
        0x56 as ::core::ffi::c_uchar,
        0xc3 as ::core::ffi::c_uchar,
        0xb8 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12DeviceChild: GUID = _GUID {
    Data1: 0x905db94b as ::core::ffi::c_uint,
    Data2: 0xa00c as ::core::ffi::c_ushort,
    Data3: 0x4140 as ::core::ffi::c_ushort,
    Data4: [
        0x9d as ::core::ffi::c_uchar,
        0xf5 as ::core::ffi::c_uchar,
        0x2b as ::core::ffi::c_uchar,
        0x64 as ::core::ffi::c_uchar,
        0xca as ::core::ffi::c_uchar,
        0x9e as ::core::ffi::c_uchar,
        0xa3 as ::core::ffi::c_uchar,
        0x57 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12Pageable: GUID = _GUID {
    Data1: 0x63ee58fb as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x1268 as ::core::ffi::c_ushort,
    Data3: 0x4835 as ::core::ffi::c_ushort,
    Data4: [
        0x86 as ::core::ffi::c_uchar,
        0xda as ::core::ffi::c_uchar,
        0xf0 as ::core::ffi::c_uchar,
        0x8 as ::core::ffi::c_uchar,
        0xce as ::core::ffi::c_uchar,
        0x62 as ::core::ffi::c_uchar,
        0xf0 as ::core::ffi::c_uchar,
        0xd6 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12Heap: GUID = _GUID {
    Data1: 0x6b3b2502 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x6e51 as ::core::ffi::c_ushort,
    Data3: 0x45b3 as ::core::ffi::c_ushort,
    Data4: [
        0x90 as ::core::ffi::c_uchar,
        0xee as ::core::ffi::c_uchar,
        0x98 as ::core::ffi::c_uchar,
        0x84 as ::core::ffi::c_uchar,
        0x26 as ::core::ffi::c_uchar,
        0x5e as ::core::ffi::c_uchar,
        0x8d as ::core::ffi::c_uchar,
        0xf3 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12Resource: GUID = _GUID {
    Data1: 0x696442be as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xa72e as ::core::ffi::c_ushort,
    Data3: 0x4059 as ::core::ffi::c_ushort,
    Data4: [
        0xbc as ::core::ffi::c_uchar,
        0x79 as ::core::ffi::c_uchar,
        0x5b as ::core::ffi::c_uchar,
        0x5c as ::core::ffi::c_uchar,
        0x98 as ::core::ffi::c_uchar,
        0x4 as ::core::ffi::c_uchar,
        0xf as ::core::ffi::c_uchar,
        0xad as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12CommandList: GUID = _GUID {
    Data1: 0x7116d91c as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xe7e4 as ::core::ffi::c_ushort,
    Data3: 0x47ce as ::core::ffi::c_ushort,
    Data4: [
        0xb8 as ::core::ffi::c_uchar,
        0xc6 as ::core::ffi::c_uchar,
        0xec as ::core::ffi::c_uchar,
        0x81 as ::core::ffi::c_uchar,
        0x68 as ::core::ffi::c_uchar,
        0xf4 as ::core::ffi::c_uchar,
        0x37 as ::core::ffi::c_uchar,
        0xe5 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12DescriptorHeap: GUID = _GUID {
    Data1: 0x8efb471d as ::core::ffi::c_uint,
    Data2: 0x616c as ::core::ffi::c_ushort,
    Data3: 0x4f49 as ::core::ffi::c_ushort,
    Data4: [
        0x90 as ::core::ffi::c_uchar,
        0xf7 as ::core::ffi::c_uchar,
        0x12 as ::core::ffi::c_uchar,
        0x7b as ::core::ffi::c_uchar,
        0xb7 as ::core::ffi::c_uchar,
        0x63 as ::core::ffi::c_uchar,
        0xfa as ::core::ffi::c_uchar,
        0x51 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12QueryHeap: GUID = _GUID {
    Data1: 0xd9658ae as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xed45 as ::core::ffi::c_ushort,
    Data3: 0x469e as ::core::ffi::c_ushort,
    Data4: [
        0xa6 as ::core::ffi::c_uchar,
        0x1d as ::core::ffi::c_uchar,
        0x97 as ::core::ffi::c_uchar,
        0xe as ::core::ffi::c_uchar,
        0xc5 as ::core::ffi::c_uchar,
        0x83 as ::core::ffi::c_uchar,
        0xca as ::core::ffi::c_uchar,
        0xb4 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12CommandSignature: GUID = _GUID {
    Data1: 0xc36a797c as ::core::ffi::c_uint,
    Data2: 0xec80 as ::core::ffi::c_ushort,
    Data3: 0x4f0a as ::core::ffi::c_ushort,
    Data4: [
        0x89 as ::core::ffi::c_uchar,
        0x85 as ::core::ffi::c_uchar,
        0xa7 as ::core::ffi::c_uchar,
        0xb2 as ::core::ffi::c_uchar,
        0x47 as ::core::ffi::c_uchar,
        0x50 as ::core::ffi::c_uchar,
        0x82 as ::core::ffi::c_uchar,
        0xd1 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12GraphicsCommandList: GUID = _GUID {
    Data1: 0x5b160d0f as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xac1b as ::core::ffi::c_ushort,
    Data3: 0x4185 as ::core::ffi::c_ushort,
    Data4: [
        0x8b as ::core::ffi::c_uchar,
        0xa8 as ::core::ffi::c_uchar,
        0xb3 as ::core::ffi::c_uchar,
        0xae as ::core::ffi::c_uchar,
        0x42 as ::core::ffi::c_uchar,
        0xa5 as ::core::ffi::c_uchar,
        0xa4 as ::core::ffi::c_uchar,
        0x55 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12GraphicsCommandList1: GUID = _GUID {
    Data1: 0x553103fb as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x1fe7 as ::core::ffi::c_ushort,
    Data3: 0x4557 as ::core::ffi::c_ushort,
    Data4: [
        0xbb as ::core::ffi::c_uchar,
        0x38 as ::core::ffi::c_uchar,
        0x94 as ::core::ffi::c_uchar,
        0x6d as ::core::ffi::c_uchar,
        0x7d as ::core::ffi::c_uchar,
        0xe as ::core::ffi::c_uchar,
        0x7c as ::core::ffi::c_uchar,
        0xa7 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12GraphicsCommandList2: GUID = _GUID {
    Data1: 0x38c3e585 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xff17 as ::core::ffi::c_ushort,
    Data3: 0x412c as ::core::ffi::c_ushort,
    Data4: [
        0x91 as ::core::ffi::c_uchar,
        0x50 as ::core::ffi::c_uchar,
        0x4f as ::core::ffi::c_uchar,
        0xc6 as ::core::ffi::c_uchar,
        0xf9 as ::core::ffi::c_uchar,
        0xd7 as ::core::ffi::c_uchar,
        0x2a as ::core::ffi::c_uchar,
        0x28 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12ProtectedSession: GUID = _GUID {
    Data1: 0xa1533d18 as ::core::ffi::c_uint,
    Data2: 0xac1 as ::core::ffi::c_ushort,
    Data3: 0x4084 as ::core::ffi::c_ushort,
    Data4: [
        0x85 as ::core::ffi::c_uchar,
        0xb9 as ::core::ffi::c_uchar,
        0x89 as ::core::ffi::c_uchar,
        0xa9 as ::core::ffi::c_uchar,
        0x61 as ::core::ffi::c_uchar,
        0x16 as ::core::ffi::c_uchar,
        0x80 as ::core::ffi::c_uchar,
        0x6b as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12ProtectedResourceSession: GUID = _GUID {
    Data1: 0x6cd696f4 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xf289 as ::core::ffi::c_ushort,
    Data3: 0x40cc as ::core::ffi::c_ushort,
    Data4: [
        0x80 as ::core::ffi::c_uchar,
        0x91 as ::core::ffi::c_uchar,
        0x5a as ::core::ffi::c_uchar,
        0x6c as ::core::ffi::c_uchar,
        0xa as ::core::ffi::c_uchar,
        0x9 as ::core::ffi::c_uchar,
        0x9c as ::core::ffi::c_uchar,
        0x3d as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12GraphicsCommandList3: GUID = _GUID {
    Data1: 0x6fda83a7 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xb84c as ::core::ffi::c_ushort,
    Data3: 0x4e38 as ::core::ffi::c_ushort,
    Data4: [
        0x9a as ::core::ffi::c_uchar,
        0xc8 as ::core::ffi::c_uchar,
        0xc7 as ::core::ffi::c_uchar,
        0xbd as ::core::ffi::c_uchar,
        0x22 as ::core::ffi::c_uchar,
        0x1 as ::core::ffi::c_uchar,
        0x6b as ::core::ffi::c_uchar,
        0x3d as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12CommandQueue: GUID = _GUID {
    Data1: 0xec870a6 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x5d7e as ::core::ffi::c_ushort,
    Data3: 0x4c22 as ::core::ffi::c_ushort,
    Data4: [
        0x8c as ::core::ffi::c_uchar,
        0xfc as ::core::ffi::c_uchar,
        0x5b as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_uchar,
        0xe0 as ::core::ffi::c_uchar,
        0x76 as ::core::ffi::c_uchar,
        0x16 as ::core::ffi::c_uchar,
        0xed as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12RootSignature: GUID = _GUID {
    Data1: 0xc54a6b66 as ::core::ffi::c_uint,
    Data2: 0x72df as ::core::ffi::c_ushort,
    Data3: 0x4ee8 as ::core::ffi::c_ushort,
    Data4: [
        0x8b as ::core::ffi::c_uchar,
        0xe5 as ::core::ffi::c_uchar,
        0xa9 as ::core::ffi::c_uchar,
        0x46 as ::core::ffi::c_uchar,
        0xa1 as ::core::ffi::c_uchar,
        0x42 as ::core::ffi::c_uchar,
        0x92 as ::core::ffi::c_uchar,
        0x14 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12PipelineState: GUID = _GUID {
    Data1: 0x765a30f3 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xf624 as ::core::ffi::c_ushort,
    Data3: 0x4c6f as ::core::ffi::c_ushort,
    Data4: [
        0xa8 as ::core::ffi::c_uchar,
        0x28 as ::core::ffi::c_uchar,
        0xac as ::core::ffi::c_uchar,
        0xe9 as ::core::ffi::c_uchar,
        0x48 as ::core::ffi::c_uchar,
        0x62 as ::core::ffi::c_uchar,
        0x24 as ::core::ffi::c_uchar,
        0x45 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12Fence: GUID = _GUID {
    Data1: 0xa753dcf as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xc4d8 as ::core::ffi::c_ushort,
    Data3: 0x4b91 as ::core::ffi::c_ushort,
    Data4: [
        0xad as ::core::ffi::c_uchar,
        0xf6 as ::core::ffi::c_uchar,
        0xbe as ::core::ffi::c_uchar,
        0x5a as ::core::ffi::c_uchar,
        0x60 as ::core::ffi::c_uchar,
        0xd9 as ::core::ffi::c_uchar,
        0x5a as ::core::ffi::c_uchar,
        0x76 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12Fence1: GUID = _GUID {
    Data1: 0x433685fe as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xe22b as ::core::ffi::c_ushort,
    Data3: 0x4ca0 as ::core::ffi::c_ushort,
    Data4: [
        0xa8 as ::core::ffi::c_uchar,
        0xdb as ::core::ffi::c_uchar,
        0xb5 as ::core::ffi::c_uchar,
        0xb4 as ::core::ffi::c_uchar,
        0xf4 as ::core::ffi::c_uchar,
        0xdd as ::core::ffi::c_uchar,
        0xe as ::core::ffi::c_uchar,
        0x4a as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12CommandAllocator: GUID = _GUID {
    Data1: 0x6102dee4 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xaf59 as ::core::ffi::c_ushort,
    Data3: 0x4b09 as ::core::ffi::c_ushort,
    Data4: [
        0xb9 as ::core::ffi::c_uchar,
        0x99 as ::core::ffi::c_uchar,
        0xb4 as ::core::ffi::c_uchar,
        0x4d as ::core::ffi::c_uchar,
        0x73 as ::core::ffi::c_uchar,
        0xf0 as ::core::ffi::c_uchar,
        0x9b as ::core::ffi::c_uchar,
        0x24 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12Device: GUID = _GUID {
    Data1: 0x189819f1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x1db6 as ::core::ffi::c_ushort,
    Data3: 0x4b57 as ::core::ffi::c_ushort,
    Data4: [
        0xbe as ::core::ffi::c_uchar,
        0x54 as ::core::ffi::c_uchar,
        0x18 as ::core::ffi::c_uchar,
        0x21 as ::core::ffi::c_uchar,
        0x33 as ::core::ffi::c_uchar,
        0x9b as ::core::ffi::c_uchar,
        0x85 as ::core::ffi::c_uchar,
        0xf7 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12PipelineLibrary: GUID = _GUID {
    Data1: 0xc64226a8 as ::core::ffi::c_uint,
    Data2: 0x9201 as ::core::ffi::c_ushort,
    Data3: 0x46af as ::core::ffi::c_ushort,
    Data4: [
        0xb4 as ::core::ffi::c_uchar,
        0xcc as ::core::ffi::c_uchar,
        0x53 as ::core::ffi::c_uchar,
        0xfb as ::core::ffi::c_uchar,
        0x9f as ::core::ffi::c_uchar,
        0xf7 as ::core::ffi::c_uchar,
        0x41 as ::core::ffi::c_uchar,
        0x4f as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12PipelineLibrary1: GUID = _GUID {
    Data1: 0x80eabf42 as ::core::ffi::c_uint,
    Data2: 0x2568 as ::core::ffi::c_ushort,
    Data3: 0x4e5e as ::core::ffi::c_ushort,
    Data4: [
        0xbd as ::core::ffi::c_uchar,
        0x82 as ::core::ffi::c_uchar,
        0xc3 as ::core::ffi::c_uchar,
        0x7f as ::core::ffi::c_uchar,
        0x86 as ::core::ffi::c_uchar,
        0x96 as ::core::ffi::c_uchar,
        0x1d as ::core::ffi::c_uchar,
        0xc3 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12Device1: GUID = _GUID {
    Data1: 0x77acce80 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x638e as ::core::ffi::c_ushort,
    Data3: 0x4e65 as ::core::ffi::c_ushort,
    Data4: [
        0x88 as ::core::ffi::c_uchar,
        0x95 as ::core::ffi::c_uchar,
        0xc1 as ::core::ffi::c_uchar,
        0xf2 as ::core::ffi::c_uchar,
        0x33 as ::core::ffi::c_uchar,
        0x86 as ::core::ffi::c_uchar,
        0x86 as ::core::ffi::c_uchar,
        0x3e as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12Device2: GUID = _GUID {
    Data1: 0x30baa41e as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xb15b as ::core::ffi::c_ushort,
    Data3: 0x475c as ::core::ffi::c_ushort,
    Data4: [
        0xa0 as ::core::ffi::c_uchar,
        0xbb as ::core::ffi::c_uchar,
        0x1a as ::core::ffi::c_uchar,
        0xf5 as ::core::ffi::c_uchar,
        0xc5 as ::core::ffi::c_uchar,
        0xb6 as ::core::ffi::c_uchar,
        0x43 as ::core::ffi::c_uchar,
        0x28 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12Device3: GUID = _GUID {
    Data1: 0x81dadc15 as ::core::ffi::c_uint,
    Data2: 0x2bad as ::core::ffi::c_ushort,
    Data3: 0x4392 as ::core::ffi::c_ushort,
    Data4: [
        0x93 as ::core::ffi::c_uchar,
        0xc5 as ::core::ffi::c_uchar,
        0x10 as ::core::ffi::c_uchar,
        0x13 as ::core::ffi::c_uchar,
        0x45 as ::core::ffi::c_uchar,
        0xc4 as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_uchar,
        0x98 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12RootSignatureDeserializer: GUID = _GUID {
    Data1: 0x34ab647b as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x3cc8 as ::core::ffi::c_ushort,
    Data3: 0x46ac as ::core::ffi::c_ushort,
    Data4: [
        0x84 as ::core::ffi::c_uchar,
        0x1b as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_uchar,
        0x96 as ::core::ffi::c_uchar,
        0x56 as ::core::ffi::c_uchar,
        0x45 as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_uchar,
        0x46 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12VersionedRootSignatureDeserializer: GUID = _GUID {
    Data1: 0x7f91ce67 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x90c as ::core::ffi::c_ushort,
    Data3: 0x4bb7 as ::core::ffi::c_ushort,
    Data4: [
        0xb7 as ::core::ffi::c_uchar,
        0x8e as ::core::ffi::c_uchar,
        0xed as ::core::ffi::c_uchar,
        0x8f as ::core::ffi::c_uchar,
        0xf2 as ::core::ffi::c_uchar,
        0xe3 as ::core::ffi::c_uchar,
        0x1d as ::core::ffi::c_uchar,
        0xa0 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12Device4: GUID = _GUID {
    Data1: 0xe865df17 as ::core::ffi::c_uint,
    Data2: 0xa9ee as ::core::ffi::c_ushort,
    Data3: 0x46f9 as ::core::ffi::c_ushort,
    Data4: [
        0xa4 as ::core::ffi::c_uchar,
        0x63 as ::core::ffi::c_uchar,
        0x30 as ::core::ffi::c_uchar,
        0x98 as ::core::ffi::c_uchar,
        0x31 as ::core::ffi::c_uchar,
        0x5a as ::core::ffi::c_uchar,
        0xa2 as ::core::ffi::c_uchar,
        0xe5 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12LifetimeOwner: GUID = _GUID {
    Data1: 0xe667af9f as ::core::ffi::c_uint,
    Data2: 0xcd56 as ::core::ffi::c_ushort,
    Data3: 0x4f46 as ::core::ffi::c_ushort,
    Data4: [
        0x83 as ::core::ffi::c_uchar,
        0xce as ::core::ffi::c_uchar,
        0x3 as ::core::ffi::c_uchar,
        0x2e as ::core::ffi::c_uchar,
        0x59 as ::core::ffi::c_uchar,
        0x5d as ::core::ffi::c_uchar,
        0x70 as ::core::ffi::c_uchar,
        0xa8 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12SwapChainAssistant: GUID = _GUID {
    Data1: 0xf1df64b6 as ::core::ffi::c_uint,
    Data2: 0x57fd as ::core::ffi::c_ushort,
    Data3: 0x49cd as ::core::ffi::c_ushort,
    Data4: [
        0x88 as ::core::ffi::c_uchar,
        0x7 as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_uchar,
        0xeb as ::core::ffi::c_uchar,
        0x88 as ::core::ffi::c_uchar,
        0xb4 as ::core::ffi::c_uchar,
        0x5c as ::core::ffi::c_uchar,
        0x8f as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12LifetimeTracker: GUID = _GUID {
    Data1: 0x3fd03d36 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x4eb1 as ::core::ffi::c_ushort,
    Data3: 0x424a as ::core::ffi::c_ushort,
    Data4: [
        0xa5 as ::core::ffi::c_uchar,
        0x82 as ::core::ffi::c_uchar,
        0x49 as ::core::ffi::c_uchar,
        0x4e as ::core::ffi::c_uchar,
        0xcb as ::core::ffi::c_uchar,
        0x8b as ::core::ffi::c_uchar,
        0xa8 as ::core::ffi::c_uchar,
        0x13 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12StateObject: GUID = _GUID {
    Data1: 0x47016943 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xfca8 as ::core::ffi::c_ushort,
    Data3: 0x4594 as ::core::ffi::c_ushort,
    Data4: [
        0x93 as ::core::ffi::c_uchar,
        0xea as ::core::ffi::c_uchar,
        0xaf as ::core::ffi::c_uchar,
        0x25 as ::core::ffi::c_uchar,
        0x8b as ::core::ffi::c_uchar,
        0x55 as ::core::ffi::c_uchar,
        0x34 as ::core::ffi::c_uchar,
        0x6d as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12StateObjectProperties: GUID = _GUID {
    Data1: 0xde5fa827 as ::core::ffi::c_uint,
    Data2: 0x9bf9 as ::core::ffi::c_ushort,
    Data3: 0x4f26 as ::core::ffi::c_ushort,
    Data4: [
        0x89 as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_uchar,
        0xd7 as ::core::ffi::c_uchar,
        0xf5 as ::core::ffi::c_uchar,
        0x6f as ::core::ffi::c_uchar,
        0xde as ::core::ffi::c_uchar,
        0x38 as ::core::ffi::c_uchar,
        0x60 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12Device5: GUID = _GUID {
    Data1: 0x8b4f173b as ::core::ffi::c_uint,
    Data2: 0x2fea as ::core::ffi::c_ushort,
    Data3: 0x4b80 as ::core::ffi::c_ushort,
    Data4: [
        0x8f as ::core::ffi::c_uchar,
        0x58 as ::core::ffi::c_uchar,
        0x43 as ::core::ffi::c_uchar,
        0x7 as ::core::ffi::c_uchar,
        0x19 as ::core::ffi::c_uchar,
        0x1a as ::core::ffi::c_uchar,
        0xb9 as ::core::ffi::c_uchar,
        0x5d as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12DeviceRemovedExtendedDataSettings: GUID = _GUID {
    Data1: 0x82bc481c as ::core::ffi::c_uint,
    Data2: 0x6b9b as ::core::ffi::c_ushort,
    Data3: 0x4030 as ::core::ffi::c_ushort,
    Data4: [
        0xae as ::core::ffi::c_uchar,
        0xdb as ::core::ffi::c_uchar,
        0x7e as ::core::ffi::c_uchar,
        0xe3 as ::core::ffi::c_uchar,
        0xd1 as ::core::ffi::c_uchar,
        0xdf as ::core::ffi::c_uchar,
        0x1e as ::core::ffi::c_uchar,
        0x63 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12DeviceRemovedExtendedDataSettings1: GUID = _GUID {
    Data1: 0xdbd5ae51 as ::core::ffi::c_uint,
    Data2: 0x3317 as ::core::ffi::c_ushort,
    Data3: 0x4f0a as ::core::ffi::c_ushort,
    Data4: [
        0xad as ::core::ffi::c_uchar,
        0xf9 as ::core::ffi::c_uchar,
        0x1d as ::core::ffi::c_uchar,
        0x7c as ::core::ffi::c_uchar,
        0xed as ::core::ffi::c_uchar,
        0xca as ::core::ffi::c_uchar,
        0xae as ::core::ffi::c_uchar,
        0xb as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12DeviceRemovedExtendedData: GUID = _GUID {
    Data1: 0x98931d33 as ::core::ffi::c_uint,
    Data2: 0x5ae8 as ::core::ffi::c_ushort,
    Data3: 0x4791 as ::core::ffi::c_ushort,
    Data4: [
        0xaa as ::core::ffi::c_uchar,
        0x3c as ::core::ffi::c_uchar,
        0x1a as ::core::ffi::c_uchar,
        0x73 as ::core::ffi::c_uchar,
        0xa2 as ::core::ffi::c_uchar,
        0x93 as ::core::ffi::c_uchar,
        0x4e as ::core::ffi::c_uchar,
        0x71 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12DeviceRemovedExtendedData1: GUID = _GUID {
    Data1: 0x9727a022 as ::core::ffi::c_uint,
    Data2: 0xcf1d as ::core::ffi::c_ushort,
    Data3: 0x4dda as ::core::ffi::c_ushort,
    Data4: [
        0x9e as ::core::ffi::c_uchar,
        0xba as ::core::ffi::c_uchar,
        0xef as ::core::ffi::c_uchar,
        0xfa as ::core::ffi::c_uchar,
        0x65 as ::core::ffi::c_uchar,
        0x3f as ::core::ffi::c_uchar,
        0xc5 as ::core::ffi::c_uchar,
        0x6 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12DeviceRemovedExtendedData2: GUID = _GUID {
    Data1: 0x67fc5816 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xe4ca as ::core::ffi::c_ushort,
    Data3: 0x4915 as ::core::ffi::c_ushort,
    Data4: [
        0xbf as ::core::ffi::c_uchar,
        0x18 as ::core::ffi::c_uchar,
        0x42 as ::core::ffi::c_uchar,
        0x54 as ::core::ffi::c_uchar,
        0x12 as ::core::ffi::c_uchar,
        0x72 as ::core::ffi::c_uchar,
        0xda as ::core::ffi::c_uchar,
        0x54 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12Device6: GUID = _GUID {
    Data1: 0xc70b221b as ::core::ffi::c_uint,
    Data2: 0x40e4 as ::core::ffi::c_ushort,
    Data3: 0x4a17 as ::core::ffi::c_ushort,
    Data4: [
        0x89 as ::core::ffi::c_uchar,
        0xaf as ::core::ffi::c_uchar,
        0x2 as ::core::ffi::c_uchar,
        0x5a as ::core::ffi::c_uchar,
        0x7 as ::core::ffi::c_uchar,
        0x27 as ::core::ffi::c_uchar,
        0xa6 as ::core::ffi::c_uchar,
        0xdc as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut D3D12_PROTECTED_RESOURCES_SESSION_HARDWARE_PROTECTED: GUID = _GUID {
    Data1: 0x62b0084e as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xc70e as ::core::ffi::c_ushort,
    Data3: 0x4daa as ::core::ffi::c_ushort,
    Data4: [
        0xa1 as ::core::ffi::c_uchar,
        0x9 as ::core::ffi::c_uchar,
        0x30 as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_uchar,
        0x8d as ::core::ffi::c_uchar,
        0x5a as ::core::ffi::c_uchar,
        0x4 as ::core::ffi::c_uchar,
        0x82 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12ProtectedResourceSession1: GUID = _GUID {
    Data1: 0xd6f12dd6 as ::core::ffi::c_uint,
    Data2: 0x76fb as ::core::ffi::c_ushort,
    Data3: 0x406e as ::core::ffi::c_ushort,
    Data4: [
        0x89 as ::core::ffi::c_uchar,
        0x61 as ::core::ffi::c_uchar,
        0x42 as ::core::ffi::c_uchar,
        0x96 as ::core::ffi::c_uchar,
        0xee as ::core::ffi::c_uchar,
        0xfc as ::core::ffi::c_uchar,
        0x4 as ::core::ffi::c_uchar,
        0x9 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12Device7: GUID = _GUID {
    Data1: 0x5c014b53 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x68a1 as ::core::ffi::c_ushort,
    Data3: 0x4b9b as ::core::ffi::c_ushort,
    Data4: [
        0x8b as ::core::ffi::c_uchar,
        0xd1 as ::core::ffi::c_uchar,
        0xdd as ::core::ffi::c_uchar,
        0x60 as ::core::ffi::c_uchar,
        0x46 as ::core::ffi::c_uchar,
        0xb9 as ::core::ffi::c_uchar,
        0x35 as ::core::ffi::c_uchar,
        0x8b as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12Device8: GUID = _GUID {
    Data1: 0x9218e6bb as ::core::ffi::c_uint,
    Data2: 0xf944 as ::core::ffi::c_ushort,
    Data3: 0x4f7e as ::core::ffi::c_ushort,
    Data4: [
        0xa7 as ::core::ffi::c_uchar,
        0x5c as ::core::ffi::c_uchar,
        0xb1 as ::core::ffi::c_uchar,
        0xb2 as ::core::ffi::c_uchar,
        0xc7 as ::core::ffi::c_uchar,
        0xb7 as ::core::ffi::c_uchar,
        0x1 as ::core::ffi::c_uchar,
        0xf3 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12Resource1: GUID = _GUID {
    Data1: 0x9d5e227a as ::core::ffi::c_uint,
    Data2: 0x4430 as ::core::ffi::c_ushort,
    Data3: 0x4161 as ::core::ffi::c_ushort,
    Data4: [
        0x88 as ::core::ffi::c_uchar,
        0xb3 as ::core::ffi::c_uchar,
        0x3e as ::core::ffi::c_uchar,
        0xca as ::core::ffi::c_uchar,
        0x6b as ::core::ffi::c_uchar,
        0xb1 as ::core::ffi::c_uchar,
        0x6e as ::core::ffi::c_uchar,
        0x19 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12Resource2: GUID = _GUID {
    Data1: 0xbe36ec3b as ::core::ffi::c_uint,
    Data2: 0xea85 as ::core::ffi::c_ushort,
    Data3: 0x4aeb as ::core::ffi::c_ushort,
    Data4: [
        0xa4 as ::core::ffi::c_uchar,
        0x5a as ::core::ffi::c_uchar,
        0xe9 as ::core::ffi::c_uchar,
        0xd7 as ::core::ffi::c_uchar,
        0x64 as ::core::ffi::c_uchar,
        0x4 as ::core::ffi::c_uchar,
        0xa4 as ::core::ffi::c_uchar,
        0x95 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12Heap1: GUID = _GUID {
    Data1: 0x572f7389 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x2168 as ::core::ffi::c_ushort,
    Data3: 0x49e3 as ::core::ffi::c_ushort,
    Data4: [
        0x96 as ::core::ffi::c_uchar,
        0x93 as ::core::ffi::c_uchar,
        0xd6 as ::core::ffi::c_uchar,
        0xdf as ::core::ffi::c_uchar,
        0x58 as ::core::ffi::c_uchar,
        0x71 as ::core::ffi::c_uchar,
        0xbf as ::core::ffi::c_uchar,
        0x6d as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12MetaCommand: GUID = _GUID {
    Data1: 0xdbb84c27 as ::core::ffi::c_uint,
    Data2: 0x36ce as ::core::ffi::c_ushort,
    Data3: 0x4fc9 as ::core::ffi::c_ushort,
    Data4: [
        0xb8 as ::core::ffi::c_uchar,
        0x1 as ::core::ffi::c_uchar,
        0xf0 as ::core::ffi::c_uchar,
        0x48 as ::core::ffi::c_uchar,
        0xc4 as ::core::ffi::c_uchar,
        0x6a as ::core::ffi::c_uchar,
        0xc5 as ::core::ffi::c_uchar,
        0x70 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12GraphicsCommandList4: GUID = _GUID {
    Data1: 0x8754318e as ::core::ffi::c_uint,
    Data2: 0xd3a9 as ::core::ffi::c_ushort,
    Data3: 0x4541 as ::core::ffi::c_ushort,
    Data4: [
        0x98 as ::core::ffi::c_uchar,
        0xcf as ::core::ffi::c_uchar,
        0x64 as ::core::ffi::c_uchar,
        0x5b as ::core::ffi::c_uchar,
        0x50 as ::core::ffi::c_uchar,
        0xdc as ::core::ffi::c_uchar,
        0x48 as ::core::ffi::c_uchar,
        0x74 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12ShaderCacheSession: GUID = _GUID {
    Data1: 0x28e2495d as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xf64 as ::core::ffi::c_ushort,
    Data3: 0x4ae4 as ::core::ffi::c_ushort,
    Data4: [
        0xa6 as ::core::ffi::c_uchar,
        0xec as ::core::ffi::c_uchar,
        0x12 as ::core::ffi::c_uchar,
        0x92 as ::core::ffi::c_uchar,
        0x55 as ::core::ffi::c_uchar,
        0xdc as ::core::ffi::c_uchar,
        0x49 as ::core::ffi::c_uchar,
        0xa8 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12Device9: GUID = _GUID {
    Data1: 0x4c80e962 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xf032 as ::core::ffi::c_ushort,
    Data3: 0x4f60 as ::core::ffi::c_ushort,
    Data4: [
        0xbc as ::core::ffi::c_uchar,
        0x9e as ::core::ffi::c_uchar,
        0xeb as ::core::ffi::c_uchar,
        0xc2 as ::core::ffi::c_uchar,
        0xcf as ::core::ffi::c_uchar,
        0xa1 as ::core::ffi::c_uchar,
        0xd8 as ::core::ffi::c_uchar,
        0x3c as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12Device10: GUID = _GUID {
    Data1: 0x517f8718 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xaa66 as ::core::ffi::c_ushort,
    Data3: 0x49f9 as ::core::ffi::c_ushort,
    Data4: [
        0xb0 as ::core::ffi::c_uchar,
        0x2b as ::core::ffi::c_uchar,
        0xa7 as ::core::ffi::c_uchar,
        0xab as ::core::ffi::c_uchar,
        0x89 as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_uchar,
        0x60 as ::core::ffi::c_uchar,
        0x31 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12VirtualizationGuestDevice: GUID = _GUID {
    Data1: 0xbc66d368 as ::core::ffi::c_uint,
    Data2: 0x7373 as ::core::ffi::c_ushort,
    Data3: 0x4943 as ::core::ffi::c_ushort,
    Data4: [
        0x87 as ::core::ffi::c_uchar,
        0x57 as ::core::ffi::c_uchar,
        0xfc as ::core::ffi::c_uchar,
        0x87 as ::core::ffi::c_uchar,
        0xdc as ::core::ffi::c_uchar,
        0x79 as ::core::ffi::c_uchar,
        0xe4 as ::core::ffi::c_uchar,
        0x76 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12Tools: GUID = _GUID {
    Data1: 0x7071e1f0 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xe84b as ::core::ffi::c_ushort,
    Data3: 0x4b33 as ::core::ffi::c_ushort,
    Data4: [
        0x97 as ::core::ffi::c_uchar,
        0x4f as ::core::ffi::c_uchar,
        0x12 as ::core::ffi::c_uchar,
        0xfa as ::core::ffi::c_uchar,
        0x49 as ::core::ffi::c_uchar,
        0xde as ::core::ffi::c_uchar,
        0x65 as ::core::ffi::c_uchar,
        0xc5 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut CLSID_D3D12Debug: GUID = _GUID {
    Data1: 0xf2352aeb as ::core::ffi::c_uint,
    Data2: 0xdd84 as ::core::ffi::c_ushort,
    Data3: 0x49fe as ::core::ffi::c_ushort,
    Data4: [
        0xb9 as ::core::ffi::c_uchar,
        0x7b as ::core::ffi::c_uchar,
        0xa9 as ::core::ffi::c_uchar,
        0xdc as ::core::ffi::c_uchar,
        0xfd as ::core::ffi::c_uchar,
        0xcc as ::core::ffi::c_uchar,
        0x1b as ::core::ffi::c_uchar,
        0x4f as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut CLSID_D3D12Tools: GUID = _GUID {
    Data1: 0xe38216b1 as ::core::ffi::c_uint,
    Data2: 0x3c8c as ::core::ffi::c_ushort,
    Data3: 0x4833 as ::core::ffi::c_ushort,
    Data4: [
        0xaa as ::core::ffi::c_uchar,
        0x9 as ::core::ffi::c_uchar,
        0xa as ::core::ffi::c_uchar,
        0x6 as ::core::ffi::c_uchar,
        0xb6 as ::core::ffi::c_uchar,
        0x5d as ::core::ffi::c_uchar,
        0x96 as ::core::ffi::c_uchar,
        0xc8 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut CLSID_D3D12DeviceRemovedExtendedData: GUID = _GUID {
    Data1: 0x4a75bbc4 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x9ff4 as ::core::ffi::c_ushort,
    Data3: 0x4ad8 as ::core::ffi::c_ushort,
    Data4: [
        0x9f as ::core::ffi::c_uchar,
        0x18 as ::core::ffi::c_uchar,
        0xab as ::core::ffi::c_uchar,
        0xae as ::core::ffi::c_uchar,
        0x84 as ::core::ffi::c_uchar,
        0xdc as ::core::ffi::c_uchar,
        0x5f as ::core::ffi::c_uchar,
        0xf2 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut CLSID_D3D12SDKConfiguration: GUID = _GUID {
    Data1: 0x7cda6aca as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xa03e as ::core::ffi::c_ushort,
    Data3: 0x49c8 as ::core::ffi::c_ushort,
    Data4: [
        0x94 as ::core::ffi::c_uchar,
        0x58 as ::core::ffi::c_uchar,
        0x3 as ::core::ffi::c_uchar,
        0x34 as ::core::ffi::c_uchar,
        0xd2 as ::core::ffi::c_uchar,
        0xe as ::core::ffi::c_uchar,
        0x7 as ::core::ffi::c_uchar,
        0xce as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12SDKConfiguration: GUID = _GUID {
    Data1: 0xe9eb5314 as ::core::ffi::c_uint,
    Data2: 0x33aa as ::core::ffi::c_ushort,
    Data3: 0x42b2 as ::core::ffi::c_ushort,
    Data4: [
        0xa7 as ::core::ffi::c_uchar,
        0x18 as ::core::ffi::c_uchar,
        0xd7 as ::core::ffi::c_uchar,
        0x7f as ::core::ffi::c_uchar,
        0x58 as ::core::ffi::c_uchar,
        0xb1 as ::core::ffi::c_uchar,
        0xf1 as ::core::ffi::c_uchar,
        0xc7 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12GraphicsCommandList5: GUID = _GUID {
    Data1: 0x55050859 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x4024 as ::core::ffi::c_ushort,
    Data3: 0x474c as ::core::ffi::c_ushort,
    Data4: [
        0x87 as ::core::ffi::c_uchar,
        0xf5 as ::core::ffi::c_uchar,
        0x64 as ::core::ffi::c_uchar,
        0x72 as ::core::ffi::c_uchar,
        0xea as ::core::ffi::c_uchar,
        0xee as ::core::ffi::c_uchar,
        0x44 as ::core::ffi::c_uchar,
        0xea as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12GraphicsCommandList6: GUID = _GUID {
    Data1: 0xc3827890 as ::core::ffi::c_uint,
    Data2: 0xe548 as ::core::ffi::c_ushort,
    Data3: 0x4cfa as ::core::ffi::c_ushort,
    Data4: [
        0x96 as ::core::ffi::c_uchar,
        0xcf as ::core::ffi::c_uchar,
        0x56 as ::core::ffi::c_uchar,
        0x89 as ::core::ffi::c_uchar,
        0xa9 as ::core::ffi::c_uchar,
        0x37 as ::core::ffi::c_uchar,
        0xf as ::core::ffi::c_uchar,
        0x80 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12GraphicsCommandList7: GUID = _GUID {
    Data1: 0xdd171223 as ::core::ffi::c_uint,
    Data2: 0x8b61 as ::core::ffi::c_ushort,
    Data3: 0x4769 as ::core::ffi::c_ushort,
    Data4: [
        0x90 as ::core::ffi::c_uchar,
        0xe3 as ::core::ffi::c_uchar,
        0x16 as ::core::ffi::c_uchar,
        0xc as ::core::ffi::c_uchar,
        0xcd as ::core::ffi::c_uchar,
        0xe4 as ::core::ffi::c_uchar,
        0xe2 as ::core::ffi::c_uchar,
        0xc1 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12Debug: GUID = _GUID {
    Data1: 0x344488b7 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x6846 as ::core::ffi::c_ushort,
    Data3: 0x474b as ::core::ffi::c_ushort,
    Data4: [
        0xb9 as ::core::ffi::c_uchar,
        0x89 as ::core::ffi::c_uchar,
        0xf0 as ::core::ffi::c_uchar,
        0x27 as ::core::ffi::c_uchar,
        0x44 as ::core::ffi::c_uchar,
        0x82 as ::core::ffi::c_uchar,
        0x45 as ::core::ffi::c_uchar,
        0xe0 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12Debug1: GUID = _GUID {
    Data1: 0xaffaa4ca as ::core::ffi::c_uint,
    Data2: 0x63fe as ::core::ffi::c_ushort,
    Data3: 0x4d8e as ::core::ffi::c_ushort,
    Data4: [
        0xb8 as ::core::ffi::c_uchar,
        0xad as ::core::ffi::c_uchar,
        0x15 as ::core::ffi::c_uchar,
        0x90 as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_uchar,
        0xaf as ::core::ffi::c_uchar,
        0x43 as ::core::ffi::c_uchar,
        0x4 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12Debug2: GUID = _GUID {
    Data1: 0x93a665c4 as ::core::ffi::c_uint,
    Data2: 0xa3b2 as ::core::ffi::c_ushort,
    Data3: 0x4e5d as ::core::ffi::c_ushort,
    Data4: [
        0xb6 as ::core::ffi::c_uchar,
        0x92 as ::core::ffi::c_uchar,
        0xa2 as ::core::ffi::c_uchar,
        0x6a as ::core::ffi::c_uchar,
        0xe1 as ::core::ffi::c_uchar,
        0x4e as ::core::ffi::c_uchar,
        0x33 as ::core::ffi::c_uchar,
        0x74 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12Debug3: GUID = _GUID {
    Data1: 0x5cf4e58f as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xf671 as ::core::ffi::c_ushort,
    Data3: 0x4ff1 as ::core::ffi::c_ushort,
    Data4: [
        0xa5 as ::core::ffi::c_uchar,
        0x42 as ::core::ffi::c_uchar,
        0x36 as ::core::ffi::c_uchar,
        0x86 as ::core::ffi::c_uchar,
        0xe3 as ::core::ffi::c_uchar,
        0xd1 as ::core::ffi::c_uchar,
        0x53 as ::core::ffi::c_uchar,
        0xd1 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12Debug4: GUID = _GUID {
    Data1: 0x14b816e as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x9ec5 as ::core::ffi::c_ushort,
    Data3: 0x4a2f as ::core::ffi::c_ushort,
    Data4: [
        0xa8 as ::core::ffi::c_uchar,
        0x45 as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_uchar,
        0xbe as ::core::ffi::c_uchar,
        0x44 as ::core::ffi::c_uchar,
        0x1c as ::core::ffi::c_uchar,
        0xe1 as ::core::ffi::c_uchar,
        0x3a as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12Debug5: GUID = _GUID {
    Data1: 0x548d6b12 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x9fa as ::core::ffi::c_ushort,
    Data3: 0x40e0 as ::core::ffi::c_ushort,
    Data4: [
        0x90 as ::core::ffi::c_uchar,
        0x69 as ::core::ffi::c_uchar,
        0x5d as ::core::ffi::c_uchar,
        0xcd as ::core::ffi::c_uchar,
        0x58 as ::core::ffi::c_uchar,
        0x9a as ::core::ffi::c_uchar,
        0x52 as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12DebugDevice: GUID = _GUID {
    Data1: 0x3febd6dd as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x4973 as ::core::ffi::c_ushort,
    Data3: 0x4787 as ::core::ffi::c_ushort,
    Data4: [
        0x81 as ::core::ffi::c_uchar,
        0x94 as ::core::ffi::c_uchar,
        0xe4 as ::core::ffi::c_uchar,
        0x5f as ::core::ffi::c_uchar,
        0x9e as ::core::ffi::c_uchar,
        0x28 as ::core::ffi::c_uchar,
        0x92 as ::core::ffi::c_uchar,
        0x3e as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12DebugDevice1: GUID = _GUID {
    Data1: 0xa9b71770 as ::core::ffi::c_uint,
    Data2: 0xd099 as ::core::ffi::c_ushort,
    Data3: 0x4a65 as ::core::ffi::c_ushort,
    Data4: [
        0xa6 as ::core::ffi::c_uchar,
        0x98 as ::core::ffi::c_uchar,
        0x3d as ::core::ffi::c_uchar,
        0xee as ::core::ffi::c_uchar,
        0x10 as ::core::ffi::c_uchar,
        0x2 as ::core::ffi::c_uchar,
        0xf as ::core::ffi::c_uchar,
        0x88 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12DebugDevice2: GUID = _GUID {
    Data1: 0x60eccbc1 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x378d as ::core::ffi::c_ushort,
    Data3: 0x4df1 as ::core::ffi::c_ushort,
    Data4: [
        0x89 as ::core::ffi::c_uchar,
        0x4c as ::core::ffi::c_uchar,
        0xf8 as ::core::ffi::c_uchar,
        0xac as ::core::ffi::c_uchar,
        0x5c as ::core::ffi::c_uchar,
        0xe4 as ::core::ffi::c_uchar,
        0xd7 as ::core::ffi::c_uchar,
        0xdd as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12SharingContract: GUID = _GUID {
    Data1: 0xadf7d52 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x929c as ::core::ffi::c_ushort,
    Data3: 0x4e61 as ::core::ffi::c_ushort,
    Data4: [
        0xad as ::core::ffi::c_uchar,
        0xdb as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_uchar,
        0xed as ::core::ffi::c_uchar,
        0x30 as ::core::ffi::c_uchar,
        0xde as ::core::ffi::c_uchar,
        0x66 as ::core::ffi::c_uchar,
        0xef as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12InfoQueue: GUID = _GUID {
    Data1: 0x742a90b as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xc387 as ::core::ffi::c_ushort,
    Data3: 0x483f as ::core::ffi::c_ushort,
    Data4: [
        0xb9 as ::core::ffi::c_uchar,
        0x46 as ::core::ffi::c_uchar,
        0x30 as ::core::ffi::c_uchar,
        0xa7 as ::core::ffi::c_uchar,
        0xe4 as ::core::ffi::c_uchar,
        0xe6 as ::core::ffi::c_uchar,
        0x14 as ::core::ffi::c_uchar,
        0x58 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12InfoQueue1: GUID = _GUID {
    Data1: 0x2852dd88 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xb484 as ::core::ffi::c_ushort,
    Data3: 0x4c0c as ::core::ffi::c_ushort,
    Data4: [
        0xb6 as ::core::ffi::c_uchar,
        0xb1 as ::core::ffi::c_uchar,
        0x67 as ::core::ffi::c_uchar,
        0x16 as ::core::ffi::c_uchar,
        0x85 as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_uchar,
        0xe6 as ::core::ffi::c_uchar,
        0 as ::core::ffi::c_uchar,
    ],
};
pub const VKD3D_DEBUG_ENV_NAME: [::core::ffi::c_char; 12] = unsafe {
    ::core::mem::transmute::<[u8; 12], [::core::ffi::c_char; 12]>(*b"VKD3D_DEBUG\0")
};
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
unsafe extern "C" fn debugstr_guid(mut guid: *const GUID) -> *const ::core::ffi::c_char {
    if guid.is_null() {
        return b"(null)\0".as_ptr() as *const ::core::ffi::c_char;
    }
    return vkd3d_dbg_sprintf(
        b"{%08lx-%04x-%04x-%02x%02x-%02x%02x%02x%02x%02x%02x}\0".as_ptr()
            as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                integer: ((*guid).Data1 as ::core::ffi::c_ulong) as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: ((*guid).Data2 as ::core::ffi::c_int) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: ((*guid).Data3 as ::core::ffi::c_int) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: ((*guid).Data4[0usize] as ::core::ffi::c_int) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: ((*guid).Data4[1usize] as ::core::ffi::c_int) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: ((*guid).Data4[2usize] as ::core::ffi::c_int) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: ((*guid).Data4[3usize] as ::core::ffi::c_int) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: ((*guid).Data4[4usize] as ::core::ffi::c_int) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: ((*guid).Data4[5usize] as ::core::ffi::c_int) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: ((*guid).Data4[6usize] as ::core::ffi::c_int) as u32 as u64,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: ((*guid).Data4[7usize] as ::core::ffi::c_int) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
}
#[inline]
unsafe extern "C" fn vkd3d_atomic_add_fetch_u32(
    mut x: *mut uint32_t,
    mut val: uint32_t,
) -> uint32_t {
    let c2rust_lhs = x;
    let c2rust_rhs = val;
    return ::core::sync::atomic::AtomicU32::from_ptr(c2rust_lhs)
        .fetch_add(c2rust_rhs, ::core::sync::atomic::Ordering::SeqCst)
        .wrapping_add(c2rust_rhs);
}
#[inline]
unsafe extern "C" fn vkd3d_atomic_decrement_u32(mut x: *mut uint32_t) -> uint32_t {
    return vkd3d_atomic_add_fetch_u32(x, !(0 as uint32_t));
}
#[inline]
unsafe extern "C" fn vkd3d_atomic_increment_u32(mut x: *mut uint32_t) -> uint32_t {
    return vkd3d_atomic_add_fetch_u32(x, 1 as uint32_t);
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
unsafe extern "C" fn vkd3d_free(mut ptr: *mut ::core::ffi::c_void) {
    free(ptr);
}
#[unsafe(no_mangle)]
pub static mut IID_ID3D10ShaderReflectionType: GUID = _GUID {
    Data1: 0xc530ad7d as ::core::ffi::c_uint,
    Data2: 0x9b16 as ::core::ffi::c_ushort,
    Data3: 0x4395 as ::core::ffi::c_ushort,
    Data4: [
        0xa9 as ::core::ffi::c_uchar,
        0x79 as ::core::ffi::c_uchar,
        0xba as ::core::ffi::c_uchar,
        0x2e as ::core::ffi::c_uchar,
        0xcf as ::core::ffi::c_uchar,
        0xf8 as ::core::ffi::c_uchar,
        0x3a as ::core::ffi::c_uchar,
        0xdd as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D10ShaderReflectionVariable: GUID = _GUID {
    Data1: 0x1bf63c95 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x2650 as ::core::ffi::c_ushort,
    Data3: 0x405d as ::core::ffi::c_ushort,
    Data4: [
        0x99 as ::core::ffi::c_uchar,
        0xc1 as ::core::ffi::c_uchar,
        0x36 as ::core::ffi::c_uchar,
        0x36 as ::core::ffi::c_uchar,
        0xbd as ::core::ffi::c_uchar,
        0x1d as ::core::ffi::c_uchar,
        0xa0 as ::core::ffi::c_uchar,
        0xa1 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D10ShaderReflectionConstantBuffer: GUID = _GUID {
    Data1: 0x66c66a94 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xdddd as ::core::ffi::c_ushort,
    Data3: 0x4b62 as ::core::ffi::c_ushort,
    Data4: [
        0xa6 as ::core::ffi::c_uchar,
        0x6a as ::core::ffi::c_uchar,
        0xf0 as ::core::ffi::c_uchar,
        0xda as ::core::ffi::c_uchar,
        0x33 as ::core::ffi::c_uchar,
        0xc2 as ::core::ffi::c_uchar,
        0xb4 as ::core::ffi::c_uchar,
        0xd0 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D10ShaderReflection: GUID = _GUID {
    Data1: 0xd40e20b6 as ::core::ffi::c_uint,
    Data2: 0xf8f7 as ::core::ffi::c_ushort,
    Data3: 0x42ad as ::core::ffi::c_ushort,
    Data4: [
        0xab as ::core::ffi::c_uchar,
        0x20 as ::core::ffi::c_uchar,
        0x4b as ::core::ffi::c_uchar,
        0xaf as ::core::ffi::c_uchar,
        0x8f as ::core::ffi::c_uchar,
        0x15 as ::core::ffi::c_uchar,
        0xdf as ::core::ffi::c_uchar,
        0xaa as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D10ShaderReflection1: GUID = _GUID {
    Data1: 0xc3457783 as ::core::ffi::c_uint,
    Data2: 0xa846 as ::core::ffi::c_ushort,
    Data3: 0x47ce as ::core::ffi::c_ushort,
    Data4: [
        0x95 as ::core::ffi::c_uchar,
        0x20 as ::core::ffi::c_uchar,
        0xce as ::core::ffi::c_uchar,
        0xa6 as ::core::ffi::c_uchar,
        0xf6 as ::core::ffi::c_uchar,
        0x6e as ::core::ffi::c_uchar,
        0x74 as ::core::ffi::c_uchar,
        0x47 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D11ShaderReflectionType: GUID = _GUID {
    Data1: 0x6e6ffa6a as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x9bae as ::core::ffi::c_ushort,
    Data3: 0x4613 as ::core::ffi::c_ushort,
    Data4: [
        0xa5 as ::core::ffi::c_uchar,
        0x1e as ::core::ffi::c_uchar,
        0x91 as ::core::ffi::c_uchar,
        0x65 as ::core::ffi::c_uchar,
        0x2d as ::core::ffi::c_uchar,
        0x50 as ::core::ffi::c_uchar,
        0x8c as ::core::ffi::c_uchar,
        0x21 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D11ShaderReflectionVariable: GUID = _GUID {
    Data1: 0x51f23923 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xf3e5 as ::core::ffi::c_ushort,
    Data3: 0x4bd1 as ::core::ffi::c_ushort,
    Data4: [
        0x91 as ::core::ffi::c_uchar,
        0xcb as ::core::ffi::c_uchar,
        0x60 as ::core::ffi::c_uchar,
        0x61 as ::core::ffi::c_uchar,
        0x77 as ::core::ffi::c_uchar,
        0xd8 as ::core::ffi::c_uchar,
        0xdb as ::core::ffi::c_uchar,
        0x4c as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D11ShaderReflectionConstantBuffer: GUID = _GUID {
    Data1: 0xeb62d63d as ::core::ffi::c_uint,
    Data2: 0x93dd as ::core::ffi::c_ushort,
    Data3: 0x4318 as ::core::ffi::c_ushort,
    Data4: [
        0x8a as ::core::ffi::c_uchar,
        0xe8 as ::core::ffi::c_uchar,
        0xc6 as ::core::ffi::c_uchar,
        0xf8 as ::core::ffi::c_uchar,
        0x3a as ::core::ffi::c_uchar,
        0xd3 as ::core::ffi::c_uchar,
        0x71 as ::core::ffi::c_uchar,
        0xb8 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D11ShaderReflection_v40: GUID = _GUID {
    Data1: 0x17f27486 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xa342 as ::core::ffi::c_ushort,
    Data3: 0x4d10 as ::core::ffi::c_ushort,
    Data4: [
        0x88 as ::core::ffi::c_uchar,
        0x42 as ::core::ffi::c_uchar,
        0xab as ::core::ffi::c_uchar,
        0x8 as ::core::ffi::c_uchar,
        0x74 as ::core::ffi::c_uchar,
        0xe7 as ::core::ffi::c_uchar,
        0xf6 as ::core::ffi::c_uchar,
        0x70 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D11ShaderReflection_v43: GUID = _GUID {
    Data1: 0xa233719 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x3960 as ::core::ffi::c_ushort,
    Data3: 0x4578 as ::core::ffi::c_ushort,
    Data4: [
        0x9d as ::core::ffi::c_uchar,
        0x7c as ::core::ffi::c_uchar,
        0x20 as ::core::ffi::c_uchar,
        0x3b as ::core::ffi::c_uchar,
        0x8b as ::core::ffi::c_uchar,
        0x1d as ::core::ffi::c_uchar,
        0x9c as ::core::ffi::c_uchar,
        0xc1 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D11ShaderReflection_v46: GUID = _GUID {
    Data1: 0x8d536ca1 as ::core::ffi::c_uint,
    Data2: 0xcca as ::core::ffi::c_ushort,
    Data3: 0x4956 as ::core::ffi::c_ushort,
    Data4: [
        0xa8 as ::core::ffi::c_uchar,
        0x37 as ::core::ffi::c_uchar,
        0x78 as ::core::ffi::c_uchar,
        0x69 as ::core::ffi::c_uchar,
        0x63 as ::core::ffi::c_uchar,
        0x75 as ::core::ffi::c_uchar,
        0x55 as ::core::ffi::c_uchar,
        0x84 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D11FunctionParameterReflection: GUID = _GUID {
    Data1: 0x42757488 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x334f as ::core::ffi::c_ushort,
    Data3: 0x47fe as ::core::ffi::c_ushort,
    Data4: [
        0x98 as ::core::ffi::c_uchar,
        0x2e as ::core::ffi::c_uchar,
        0x1a as ::core::ffi::c_uchar,
        0x65 as ::core::ffi::c_uchar,
        0xd0 as ::core::ffi::c_uchar,
        0x8c as ::core::ffi::c_uchar,
        0xc4 as ::core::ffi::c_uchar,
        0x62 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D11FunctionReflection: GUID = _GUID {
    Data1: 0x207bcecb as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xd683 as ::core::ffi::c_ushort,
    Data3: 0x4a06 as ::core::ffi::c_ushort,
    Data4: [
        0xa8 as ::core::ffi::c_uchar,
        0xa3 as ::core::ffi::c_uchar,
        0x9b as ::core::ffi::c_uchar,
        0x14 as ::core::ffi::c_uchar,
        0x9b as ::core::ffi::c_uchar,
        0x9f as ::core::ffi::c_uchar,
        0x73 as ::core::ffi::c_uchar,
        0xa4 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D11LibraryReflection: GUID = _GUID {
    Data1: 0x54384f1b as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x5b3e as ::core::ffi::c_ushort,
    Data3: 0x4bb7 as ::core::ffi::c_ushort,
    Data4: [
        0xae as ::core::ffi::c_uchar,
        0x1 as ::core::ffi::c_uchar,
        0x60 as ::core::ffi::c_uchar,
        0xba as ::core::ffi::c_uchar,
        0x30 as ::core::ffi::c_uchar,
        0x97 as ::core::ffi::c_uchar,
        0xcb as ::core::ffi::c_uchar,
        0xb6 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D11ModuleInstance: GUID = _GUID {
    Data1: 0x469e07f7 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x45a as ::core::ffi::c_ushort,
    Data3: 0x48d5 as ::core::ffi::c_ushort,
    Data4: [
        0xaa as ::core::ffi::c_uchar,
        0x12 as ::core::ffi::c_uchar,
        0x68 as ::core::ffi::c_uchar,
        0xa4 as ::core::ffi::c_uchar,
        0x78 as ::core::ffi::c_uchar,
        0xcd as ::core::ffi::c_uchar,
        0xf7 as ::core::ffi::c_uchar,
        0x5d as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D11Module: GUID = _GUID {
    Data1: 0xcac701ee as ::core::ffi::c_uint,
    Data2: 0x80fc as ::core::ffi::c_ushort,
    Data3: 0x4122 as ::core::ffi::c_ushort,
    Data4: [
        0x82 as ::core::ffi::c_uchar,
        0x42 as ::core::ffi::c_uchar,
        0x10 as ::core::ffi::c_uchar,
        0xb3 as ::core::ffi::c_uchar,
        0x9c as ::core::ffi::c_uchar,
        0x8c as ::core::ffi::c_uchar,
        0xec as ::core::ffi::c_uchar,
        0x34 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D11Linker: GUID = _GUID {
    Data1: 0x59a6cd0e as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xe10d as ::core::ffi::c_ushort,
    Data3: 0x4c1f as ::core::ffi::c_ushort,
    Data4: [
        0x88 as ::core::ffi::c_uchar,
        0xc0 as ::core::ffi::c_uchar,
        0x63 as ::core::ffi::c_uchar,
        0xab as ::core::ffi::c_uchar,
        0xa1 as ::core::ffi::c_uchar,
        0xda as ::core::ffi::c_uchar,
        0xf3 as ::core::ffi::c_uchar,
        0xe as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D11LinkingNode: GUID = _GUID {
    Data1: 0xd80dd70c as ::core::ffi::c_uint,
    Data2: 0x8d2f as ::core::ffi::c_ushort,
    Data3: 0x4751 as ::core::ffi::c_ushort,
    Data4: [
        0x94 as ::core::ffi::c_uchar,
        0xa1 as ::core::ffi::c_uchar,
        0x3 as ::core::ffi::c_uchar,
        0xc7 as ::core::ffi::c_uchar,
        0x9b as ::core::ffi::c_uchar,
        0x35 as ::core::ffi::c_uchar,
        0x56 as ::core::ffi::c_uchar,
        0xdb as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D11FunctionLinkingGraph: GUID = _GUID {
    Data1: 0x54133220 as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x1ce8 as ::core::ffi::c_ushort,
    Data3: 0x43d3 as ::core::ffi::c_ushort,
    Data4: [
        0x82 as ::core::ffi::c_uchar,
        0x36 as ::core::ffi::c_uchar,
        0x98 as ::core::ffi::c_uchar,
        0x55 as ::core::ffi::c_uchar,
        0xc5 as ::core::ffi::c_uchar,
        0xce as ::core::ffi::c_uchar,
        0xec as ::core::ffi::c_uchar,
        0xff as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12ShaderReflectionType: GUID = _GUID {
    Data1: 0xe913c351 as ::core::ffi::c_uint,
    Data2: 0x783d as ::core::ffi::c_ushort,
    Data3: 0x48ca as ::core::ffi::c_ushort,
    Data4: [
        0xa1 as ::core::ffi::c_uchar,
        0xd1 as ::core::ffi::c_uchar,
        0x4f as ::core::ffi::c_uchar,
        0x30 as ::core::ffi::c_uchar,
        0x62 as ::core::ffi::c_uchar,
        0x84 as ::core::ffi::c_uchar,
        0xad as ::core::ffi::c_uchar,
        0x56 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12ShaderReflectionVariable: GUID = _GUID {
    Data1: 0x8337a8a6 as ::core::ffi::c_uint,
    Data2: 0xa216 as ::core::ffi::c_ushort,
    Data3: 0x444a as ::core::ffi::c_ushort,
    Data4: [
        0xb2 as ::core::ffi::c_uchar,
        0xf4 as ::core::ffi::c_uchar,
        0x31 as ::core::ffi::c_uchar,
        0x47 as ::core::ffi::c_uchar,
        0x33 as ::core::ffi::c_uchar,
        0xa7 as ::core::ffi::c_uchar,
        0x3a as ::core::ffi::c_uchar,
        0xea as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12ShaderReflectionConstantBuffer: GUID = _GUID {
    Data1: 0xc59598b4 as ::core::ffi::c_uint,
    Data2: 0x48b3 as ::core::ffi::c_ushort,
    Data3: 0x4869 as ::core::ffi::c_ushort,
    Data4: [
        0xb9 as ::core::ffi::c_uchar,
        0xb1 as ::core::ffi::c_uchar,
        0xb1 as ::core::ffi::c_uchar,
        0x61 as ::core::ffi::c_uchar,
        0x8b as ::core::ffi::c_uchar,
        0x14 as ::core::ffi::c_uchar,
        0xa8 as ::core::ffi::c_uchar,
        0xb7 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12ShaderReflection: GUID = _GUID {
    Data1: 0x5a58797d as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0xa72c as ::core::ffi::c_ushort,
    Data3: 0x478d as ::core::ffi::c_ushort,
    Data4: [
        0x8b as ::core::ffi::c_uchar,
        0xa2 as ::core::ffi::c_uchar,
        0xef as ::core::ffi::c_uchar,
        0xc6 as ::core::ffi::c_uchar,
        0xb0 as ::core::ffi::c_uchar,
        0xef as ::core::ffi::c_uchar,
        0xe8 as ::core::ffi::c_uchar,
        0x8e as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12FunctionParameterReflection: GUID = _GUID {
    Data1: 0xec25f42d as ::core::ffi::c_uint,
    Data2: 0x7006 as ::core::ffi::c_ushort,
    Data3: 0x4f2b as ::core::ffi::c_ushort,
    Data4: [
        0xb3 as ::core::ffi::c_uchar,
        0x3e as ::core::ffi::c_uchar,
        0x2 as ::core::ffi::c_uchar,
        0xcc as ::core::ffi::c_uchar,
        0x33 as ::core::ffi::c_uchar,
        0x75 as ::core::ffi::c_uchar,
        0x73 as ::core::ffi::c_uchar,
        0x3f as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12FunctionReflection: GUID = _GUID {
    Data1: 0x1108795c as ::core::ffi::c_int as ::core::ffi::c_uint,
    Data2: 0x2772 as ::core::ffi::c_ushort,
    Data3: 0x4ba9 as ::core::ffi::c_ushort,
    Data4: [
        0xb2 as ::core::ffi::c_uchar,
        0xa8 as ::core::ffi::c_uchar,
        0xd4 as ::core::ffi::c_uchar,
        0x64 as ::core::ffi::c_uchar,
        0xdc as ::core::ffi::c_uchar,
        0x7e as ::core::ffi::c_uchar,
        0x27 as ::core::ffi::c_uchar,
        0x99 as ::core::ffi::c_uchar,
    ],
};
#[unsafe(no_mangle)]
pub static mut IID_ID3D12LibraryReflection: GUID = _GUID {
    Data1: 0x8e349d19 as ::core::ffi::c_uint,
    Data2: 0x54db as ::core::ffi::c_ushort,
    Data3: 0x4a56 as ::core::ffi::c_ushort,
    Data4: [
        0x9d as ::core::ffi::c_uchar,
        0xc9 as ::core::ffi::c_uchar,
        0x11 as ::core::ffi::c_uchar,
        0x9d as ::core::ffi::c_uchar,
        0x87 as ::core::ffi::c_uchar,
        0xbd as ::core::ffi::c_uchar,
        0xb8 as ::core::ffi::c_uchar,
        0x4 as ::core::ffi::c_uchar,
    ],
};
unsafe extern "C" fn impl_from_ID3DBlob(mut iface: *mut ID3DBlob) -> *mut vkd3d_blob {
    return (iface as *mut ::core::ffi::c_char)
        .offset(-(0 as ::core::ffi::c_ulong as isize)) as *mut vkd3d_blob;
}
unsafe extern "C" fn vkd3d_blob_QueryInterface(
    mut iface: *mut ID3DBlob,
    riid: *const IID,
    mut object: *mut *mut ::core::ffi::c_void,
) -> HRESULT {
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"vkd3d_blob_QueryInterface\0".as_ptr() as *const ::core::ffi::c_char,
        b"iface %p, riid %s, object %p.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (iface) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (debugstr_guid(riid)) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                pointer: (object) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    if memcmp(
        riid as *const ::core::ffi::c_void,
        &raw const IID_ID3D10Blob as *const ::core::ffi::c_void,
        ::core::mem::size_of::<GUID>(),
    ) == 0
        || memcmp(
            riid as *const ::core::ffi::c_void,
            &raw const IID_IUnknown as *const ::core::ffi::c_void,
            ::core::mem::size_of::<GUID>(),
        ) == 0
    {
        ID3D10Blob_AddRef(iface);
        *object = iface as *mut ::core::ffi::c_void;
        return S_OK;
    }
    let vkd3d_dbg_class_0: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_WARN;
    let mut vkd3d_dbg_channel_0: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel_0,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class_0,
        b"vkd3d_blob_QueryInterface\0".as_ptr() as *const ::core::ffi::c_char,
        b"%s not implemented, returning E_NOINTERFACE.\n\0".as_ptr()
            as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (debugstr_guid(riid)) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    *object = NULL;
    return E_NOINTERFACE;
}
unsafe extern "C" fn vkd3d_blob_AddRef(mut iface: *mut ID3DBlob) -> ULONG {
    let mut blob: *mut vkd3d_blob = impl_from_ID3DBlob(iface);
    let mut refcount: ::core::ffi::c_uint = vkd3d_atomic_increment_u32(
        &raw mut (*blob).refcount as *mut uint32_t,
    ) as ::core::ffi::c_uint;
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"vkd3d_blob_AddRef\0".as_ptr() as *const ::core::ffi::c_char,
        b"%p increasing refcount to %u.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (blob) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: (refcount) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    return refcount;
}
unsafe extern "C" fn vkd3d_blob_Release(mut iface: *mut ID3DBlob) -> ULONG {
    let mut blob: *mut vkd3d_blob = impl_from_ID3DBlob(iface);
    let mut refcount: ::core::ffi::c_uint = vkd3d_atomic_decrement_u32(
        &raw mut (*blob).refcount as *mut uint32_t,
    ) as ::core::ffi::c_uint;
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"vkd3d_blob_Release\0".as_ptr() as *const ::core::ffi::c_char,
        b"%p decreasing refcount to %u.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (blob) as *const ::core::ffi::c_void,
            },
            crate::c2rust_stable_varargs::Slot {
                integer: (refcount) as u32 as u64,
            },
        ]
            .as_ptr(),
    );
    if refcount == 0 {
        vkd3d_free((*blob).buffer);
        vkd3d_free(blob as *mut ::core::ffi::c_void);
    }
    return refcount;
}
unsafe extern "C" fn vkd3d_blob_GetBufferPointer(
    mut iface: *mut ID3DBlob,
) -> *mut ::core::ffi::c_void {
    let mut blob: *mut vkd3d_blob = impl_from_ID3DBlob(iface);
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"vkd3d_blob_GetBufferPointer\0".as_ptr() as *const ::core::ffi::c_char,
        b"iface %p.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (iface) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    return (*blob).buffer;
}
unsafe extern "C" fn vkd3d_blob_GetBufferSize(mut iface: *mut ID3DBlob) -> SIZE_T {
    let mut blob: *mut vkd3d_blob = impl_from_ID3DBlob(iface);
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"vkd3d_blob_GetBufferSize\0".as_ptr() as *const ::core::ffi::c_char,
        b"iface %p.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (iface) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    return (*blob).size;
}
static mut vkd3d_blob_vtbl: ID3D10BlobVtbl = ID3D10BlobVtbl {
    QueryInterface: Some(
        vkd3d_blob_QueryInterface
            as unsafe extern "C" fn(
                *mut ID3DBlob,
                *const IID,
                *mut *mut ::core::ffi::c_void,
            ) -> HRESULT,
    ),
    AddRef: Some(vkd3d_blob_AddRef as unsafe extern "C" fn(*mut ID3DBlob) -> ULONG),
    Release: Some(vkd3d_blob_Release as unsafe extern "C" fn(*mut ID3DBlob) -> ULONG),
    GetBufferPointer: Some(
        vkd3d_blob_GetBufferPointer
            as unsafe extern "C" fn(*mut ID3DBlob) -> *mut ::core::ffi::c_void,
    ),
    GetBufferSize: Some(
        vkd3d_blob_GetBufferSize as unsafe extern "C" fn(*mut ID3DBlob) -> SIZE_T,
    ),
};
unsafe extern "C" fn vkd3d_blob_init(
    mut blob: *mut vkd3d_blob,
    mut buffer: *mut ::core::ffi::c_void,
    mut size: SIZE_T,
) {
    (*blob).ID3DBlob_iface.lpVtbl = &raw const vkd3d_blob_vtbl as *const ID3D10BlobVtbl;
    (*blob).refcount = 1 as ::core::ffi::c_uint;
    (*blob).buffer = buffer;
    (*blob).size = size;
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_blob_create(
    mut buffer: *mut ::core::ffi::c_void,
    mut size: SIZE_T,
    mut blob: *mut *mut ID3D10Blob,
) -> HRESULT {
    let mut object: *mut vkd3d_blob = ::core::ptr::null_mut::<vkd3d_blob>();
    object = vkd3d_malloc(::core::mem::size_of::<vkd3d_blob>()) as *mut vkd3d_blob;
    if object.is_null() {
        return E_OUTOFMEMORY;
    }
    vkd3d_blob_init(object, buffer, size);
    let vkd3d_dbg_class: vkd3d_debug_class = vkd3d_debug_class::VKD3D_DEBUG_CLASS_TRACE;
    let mut vkd3d_dbg_channel: *mut vkd3d_debug_channel = vkd3d_debug_channel_default;
    vkd3d_debug_channel_printf(
        vkd3d_dbg_channel,
        VKD3D_DEBUG_ENV_NAME.as_ptr(),
        vkd3d_dbg_class,
        b"vkd3d_blob_create\0".as_ptr() as *const ::core::ffi::c_char,
        b"Created blob object %p.\n\0".as_ptr() as *const ::core::ffi::c_char,
        [
            crate::c2rust_stable_varargs::Slot {
                pointer: (object) as *const ::core::ffi::c_void,
            },
        ]
            .as_ptr(),
    );
    *blob = &raw mut (*object).ID3DBlob_iface;
    return S_OK;
}
