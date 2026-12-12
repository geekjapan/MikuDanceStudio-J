unsafe extern "C" {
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
}
pub type size_t = usize;
pub type uint8_t = u8;
pub type uint16_t = u16;
pub type uint32_t = u32;
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct vkd3d_md5_variant(pub ::core::ffi::c_uint);
impl vkd3d_md5_variant {
    pub const VKD3D_MD5_STANDARD: Self = Self(0);
    pub const VKD3D_MD5_DXBC: Self = Self(1);
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct md5_ctx {
    pub i: [::core::ffi::c_uint; 2],
    pub buf: [::core::ffi::c_uint; 4],
    pub r#in: [::core::ffi::c_uchar; 64],
    pub digest: [::core::ffi::c_uchar; 16],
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
pub const DXBC_CHECKSUM_BLOCK_SIZE: ::core::ffi::c_int = 64 as ::core::ffi::c_int;
unsafe extern "C" fn md5_transform(
    mut buf: *mut ::core::ffi::c_uint,
    mut r#in: *const ::core::ffi::c_uint,
) {
    let mut a: ::core::ffi::c_uint = 0;
    let mut b: ::core::ffi::c_uint = 0;
    let mut c: ::core::ffi::c_uint = 0;
    let mut d: ::core::ffi::c_uint = 0;
    a = *buf.offset(0isize);
    b = *buf.offset(1isize);
    c = *buf.offset(2isize);
    d = *buf.offset(3isize);
    a = a
        .wrapping_add(
            (d ^ b & (c ^ d))
                .wrapping_add(*r#in.offset(0isize))
                .wrapping_add(0xd76aa478 as ::core::ffi::c_uint),
        );
    a = a << 7 as ::core::ffi::c_int
        | a >> 32 as ::core::ffi::c_int - 7 as ::core::ffi::c_int;
    a = a.wrapping_add(b);
    d = d
        .wrapping_add(
            (c ^ a & (b ^ c))
                .wrapping_add(*r#in.offset(1isize))
                .wrapping_add(0xe8c7b756 as ::core::ffi::c_uint),
        );
    d = d << 12 as ::core::ffi::c_int
        | d >> 32 as ::core::ffi::c_int - 12 as ::core::ffi::c_int;
    d = d.wrapping_add(a);
    c = c
        .wrapping_add(
            (b ^ d & (a ^ b))
                .wrapping_add(*r#in.offset(2isize))
                .wrapping_add(0x242070db as ::core::ffi::c_int as ::core::ffi::c_uint),
        );
    c = c << 17 as ::core::ffi::c_int
        | c >> 32 as ::core::ffi::c_int - 17 as ::core::ffi::c_int;
    c = c.wrapping_add(d);
    b = b
        .wrapping_add(
            (a ^ c & (d ^ a))
                .wrapping_add(*r#in.offset(3isize))
                .wrapping_add(0xc1bdceee as ::core::ffi::c_uint),
        );
    b = b << 22 as ::core::ffi::c_int
        | b >> 32 as ::core::ffi::c_int - 22 as ::core::ffi::c_int;
    b = b.wrapping_add(c);
    a = a
        .wrapping_add(
            (d ^ b & (c ^ d))
                .wrapping_add(*r#in.offset(4isize))
                .wrapping_add(0xf57c0faf as ::core::ffi::c_uint),
        );
    a = a << 7 as ::core::ffi::c_int
        | a >> 32 as ::core::ffi::c_int - 7 as ::core::ffi::c_int;
    a = a.wrapping_add(b);
    d = d
        .wrapping_add(
            (c ^ a & (b ^ c))
                .wrapping_add(*r#in.offset(5isize))
                .wrapping_add(0x4787c62a as ::core::ffi::c_int as ::core::ffi::c_uint),
        );
    d = d << 12 as ::core::ffi::c_int
        | d >> 32 as ::core::ffi::c_int - 12 as ::core::ffi::c_int;
    d = d.wrapping_add(a);
    c = c
        .wrapping_add(
            (b ^ d & (a ^ b))
                .wrapping_add(*r#in.offset(6isize))
                .wrapping_add(0xa8304613 as ::core::ffi::c_uint),
        );
    c = c << 17 as ::core::ffi::c_int
        | c >> 32 as ::core::ffi::c_int - 17 as ::core::ffi::c_int;
    c = c.wrapping_add(d);
    b = b
        .wrapping_add(
            (a ^ c & (d ^ a))
                .wrapping_add(*r#in.offset(7isize))
                .wrapping_add(0xfd469501 as ::core::ffi::c_uint),
        );
    b = b << 22 as ::core::ffi::c_int
        | b >> 32 as ::core::ffi::c_int - 22 as ::core::ffi::c_int;
    b = b.wrapping_add(c);
    a = a
        .wrapping_add(
            (d ^ b & (c ^ d))
                .wrapping_add(*r#in.offset(8isize))
                .wrapping_add(0x698098d8 as ::core::ffi::c_int as ::core::ffi::c_uint),
        );
    a = a << 7 as ::core::ffi::c_int
        | a >> 32 as ::core::ffi::c_int - 7 as ::core::ffi::c_int;
    a = a.wrapping_add(b);
    d = d
        .wrapping_add(
            (c ^ a & (b ^ c))
                .wrapping_add(*r#in.offset(9isize))
                .wrapping_add(0x8b44f7af as ::core::ffi::c_uint),
        );
    d = d << 12 as ::core::ffi::c_int
        | d >> 32 as ::core::ffi::c_int - 12 as ::core::ffi::c_int;
    d = d.wrapping_add(a);
    c = c
        .wrapping_add(
            (b ^ d & (a ^ b))
                .wrapping_add(*r#in.offset(10isize))
                .wrapping_add(0xffff5bb1 as ::core::ffi::c_uint),
        );
    c = c << 17 as ::core::ffi::c_int
        | c >> 32 as ::core::ffi::c_int - 17 as ::core::ffi::c_int;
    c = c.wrapping_add(d);
    b = b
        .wrapping_add(
            (a ^ c & (d ^ a))
                .wrapping_add(*r#in.offset(11isize))
                .wrapping_add(0x895cd7be as ::core::ffi::c_uint),
        );
    b = b << 22 as ::core::ffi::c_int
        | b >> 32 as ::core::ffi::c_int - 22 as ::core::ffi::c_int;
    b = b.wrapping_add(c);
    a = a
        .wrapping_add(
            (d ^ b & (c ^ d))
                .wrapping_add(*r#in.offset(12isize))
                .wrapping_add(0x6b901122 as ::core::ffi::c_int as ::core::ffi::c_uint),
        );
    a = a << 7 as ::core::ffi::c_int
        | a >> 32 as ::core::ffi::c_int - 7 as ::core::ffi::c_int;
    a = a.wrapping_add(b);
    d = d
        .wrapping_add(
            (c ^ a & (b ^ c))
                .wrapping_add(*r#in.offset(13isize))
                .wrapping_add(0xfd987193 as ::core::ffi::c_uint),
        );
    d = d << 12 as ::core::ffi::c_int
        | d >> 32 as ::core::ffi::c_int - 12 as ::core::ffi::c_int;
    d = d.wrapping_add(a);
    c = c
        .wrapping_add(
            (b ^ d & (a ^ b))
                .wrapping_add(*r#in.offset(14isize))
                .wrapping_add(0xa679438e as ::core::ffi::c_uint),
        );
    c = c << 17 as ::core::ffi::c_int
        | c >> 32 as ::core::ffi::c_int - 17 as ::core::ffi::c_int;
    c = c.wrapping_add(d);
    b = b
        .wrapping_add(
            (a ^ c & (d ^ a))
                .wrapping_add(*r#in.offset(15isize))
                .wrapping_add(0x49b40821 as ::core::ffi::c_int as ::core::ffi::c_uint),
        );
    b = b << 22 as ::core::ffi::c_int
        | b >> 32 as ::core::ffi::c_int - 22 as ::core::ffi::c_int;
    b = b.wrapping_add(c);
    a = a
        .wrapping_add(
            (c ^ d & (b ^ c))
                .wrapping_add(*r#in.offset(1isize))
                .wrapping_add(0xf61e2562 as ::core::ffi::c_uint),
        );
    a = a << 5 as ::core::ffi::c_int
        | a >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int;
    a = a.wrapping_add(b);
    d = d
        .wrapping_add(
            (b ^ c & (a ^ b))
                .wrapping_add(*r#in.offset(6isize))
                .wrapping_add(0xc040b340 as ::core::ffi::c_uint),
        );
    d = d << 9 as ::core::ffi::c_int
        | d >> 32 as ::core::ffi::c_int - 9 as ::core::ffi::c_int;
    d = d.wrapping_add(a);
    c = c
        .wrapping_add(
            (a ^ b & (d ^ a))
                .wrapping_add(*r#in.offset(11isize))
                .wrapping_add(0x265e5a51 as ::core::ffi::c_int as ::core::ffi::c_uint),
        );
    c = c << 14 as ::core::ffi::c_int
        | c >> 32 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    c = c.wrapping_add(d);
    b = b
        .wrapping_add(
            (d ^ a & (c ^ d))
                .wrapping_add(*r#in.offset(0isize))
                .wrapping_add(0xe9b6c7aa as ::core::ffi::c_uint),
        );
    b = b << 20 as ::core::ffi::c_int
        | b >> 32 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    b = b.wrapping_add(c);
    a = a
        .wrapping_add(
            (c ^ d & (b ^ c))
                .wrapping_add(*r#in.offset(5isize))
                .wrapping_add(0xd62f105d as ::core::ffi::c_uint),
        );
    a = a << 5 as ::core::ffi::c_int
        | a >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int;
    a = a.wrapping_add(b);
    d = d
        .wrapping_add(
            (b ^ c & (a ^ b))
                .wrapping_add(*r#in.offset(10isize))
                .wrapping_add(0x2441453 as ::core::ffi::c_int as ::core::ffi::c_uint),
        );
    d = d << 9 as ::core::ffi::c_int
        | d >> 32 as ::core::ffi::c_int - 9 as ::core::ffi::c_int;
    d = d.wrapping_add(a);
    c = c
        .wrapping_add(
            (a ^ b & (d ^ a))
                .wrapping_add(*r#in.offset(15isize))
                .wrapping_add(0xd8a1e681 as ::core::ffi::c_uint),
        );
    c = c << 14 as ::core::ffi::c_int
        | c >> 32 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    c = c.wrapping_add(d);
    b = b
        .wrapping_add(
            (d ^ a & (c ^ d))
                .wrapping_add(*r#in.offset(4isize))
                .wrapping_add(0xe7d3fbc8 as ::core::ffi::c_uint),
        );
    b = b << 20 as ::core::ffi::c_int
        | b >> 32 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    b = b.wrapping_add(c);
    a = a
        .wrapping_add(
            (c ^ d & (b ^ c))
                .wrapping_add(*r#in.offset(9isize))
                .wrapping_add(0x21e1cde6 as ::core::ffi::c_int as ::core::ffi::c_uint),
        );
    a = a << 5 as ::core::ffi::c_int
        | a >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int;
    a = a.wrapping_add(b);
    d = d
        .wrapping_add(
            (b ^ c & (a ^ b))
                .wrapping_add(*r#in.offset(14isize))
                .wrapping_add(0xc33707d6 as ::core::ffi::c_uint),
        );
    d = d << 9 as ::core::ffi::c_int
        | d >> 32 as ::core::ffi::c_int - 9 as ::core::ffi::c_int;
    d = d.wrapping_add(a);
    c = c
        .wrapping_add(
            (a ^ b & (d ^ a))
                .wrapping_add(*r#in.offset(3isize))
                .wrapping_add(0xf4d50d87 as ::core::ffi::c_uint),
        );
    c = c << 14 as ::core::ffi::c_int
        | c >> 32 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    c = c.wrapping_add(d);
    b = b
        .wrapping_add(
            (d ^ a & (c ^ d))
                .wrapping_add(*r#in.offset(8isize))
                .wrapping_add(0x455a14ed as ::core::ffi::c_int as ::core::ffi::c_uint),
        );
    b = b << 20 as ::core::ffi::c_int
        | b >> 32 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    b = b.wrapping_add(c);
    a = a
        .wrapping_add(
            (c ^ d & (b ^ c))
                .wrapping_add(*r#in.offset(13isize))
                .wrapping_add(0xa9e3e905 as ::core::ffi::c_uint),
        );
    a = a << 5 as ::core::ffi::c_int
        | a >> 32 as ::core::ffi::c_int - 5 as ::core::ffi::c_int;
    a = a.wrapping_add(b);
    d = d
        .wrapping_add(
            (b ^ c & (a ^ b))
                .wrapping_add(*r#in.offset(2isize))
                .wrapping_add(0xfcefa3f8 as ::core::ffi::c_uint),
        );
    d = d << 9 as ::core::ffi::c_int
        | d >> 32 as ::core::ffi::c_int - 9 as ::core::ffi::c_int;
    d = d.wrapping_add(a);
    c = c
        .wrapping_add(
            (a ^ b & (d ^ a))
                .wrapping_add(*r#in.offset(7isize))
                .wrapping_add(0x676f02d9 as ::core::ffi::c_int as ::core::ffi::c_uint),
        );
    c = c << 14 as ::core::ffi::c_int
        | c >> 32 as ::core::ffi::c_int - 14 as ::core::ffi::c_int;
    c = c.wrapping_add(d);
    b = b
        .wrapping_add(
            (d ^ a & (c ^ d))
                .wrapping_add(*r#in.offset(12isize))
                .wrapping_add(0x8d2a4c8a as ::core::ffi::c_uint),
        );
    b = b << 20 as ::core::ffi::c_int
        | b >> 32 as ::core::ffi::c_int - 20 as ::core::ffi::c_int;
    b = b.wrapping_add(c);
    a = a
        .wrapping_add(
            (b ^ c ^ d)
                .wrapping_add(*r#in.offset(5isize))
                .wrapping_add(0xfffa3942 as ::core::ffi::c_uint),
        );
    a = a << 4 as ::core::ffi::c_int
        | a >> 32 as ::core::ffi::c_int - 4 as ::core::ffi::c_int;
    a = a.wrapping_add(b);
    d = d
        .wrapping_add(
            (a ^ b ^ c)
                .wrapping_add(*r#in.offset(8isize))
                .wrapping_add(0x8771f681 as ::core::ffi::c_uint),
        );
    d = d << 11 as ::core::ffi::c_int
        | d >> 32 as ::core::ffi::c_int - 11 as ::core::ffi::c_int;
    d = d.wrapping_add(a);
    c = c
        .wrapping_add(
            (d ^ a ^ b)
                .wrapping_add(*r#in.offset(11isize))
                .wrapping_add(0x6d9d6122 as ::core::ffi::c_int as ::core::ffi::c_uint),
        );
    c = c << 16 as ::core::ffi::c_int
        | c >> 32 as ::core::ffi::c_int - 16 as ::core::ffi::c_int;
    c = c.wrapping_add(d);
    b = b
        .wrapping_add(
            (c ^ d ^ a)
                .wrapping_add(*r#in.offset(14isize))
                .wrapping_add(0xfde5380c as ::core::ffi::c_uint),
        );
    b = b << 23 as ::core::ffi::c_int
        | b >> 32 as ::core::ffi::c_int - 23 as ::core::ffi::c_int;
    b = b.wrapping_add(c);
    a = a
        .wrapping_add(
            (b ^ c ^ d)
                .wrapping_add(*r#in.offset(1isize))
                .wrapping_add(0xa4beea44 as ::core::ffi::c_uint),
        );
    a = a << 4 as ::core::ffi::c_int
        | a >> 32 as ::core::ffi::c_int - 4 as ::core::ffi::c_int;
    a = a.wrapping_add(b);
    d = d
        .wrapping_add(
            (a ^ b ^ c)
                .wrapping_add(*r#in.offset(4isize))
                .wrapping_add(0x4bdecfa9 as ::core::ffi::c_int as ::core::ffi::c_uint),
        );
    d = d << 11 as ::core::ffi::c_int
        | d >> 32 as ::core::ffi::c_int - 11 as ::core::ffi::c_int;
    d = d.wrapping_add(a);
    c = c
        .wrapping_add(
            (d ^ a ^ b)
                .wrapping_add(*r#in.offset(7isize))
                .wrapping_add(0xf6bb4b60 as ::core::ffi::c_uint),
        );
    c = c << 16 as ::core::ffi::c_int
        | c >> 32 as ::core::ffi::c_int - 16 as ::core::ffi::c_int;
    c = c.wrapping_add(d);
    b = b
        .wrapping_add(
            (c ^ d ^ a)
                .wrapping_add(*r#in.offset(10isize))
                .wrapping_add(0xbebfbc70 as ::core::ffi::c_uint),
        );
    b = b << 23 as ::core::ffi::c_int
        | b >> 32 as ::core::ffi::c_int - 23 as ::core::ffi::c_int;
    b = b.wrapping_add(c);
    a = a
        .wrapping_add(
            (b ^ c ^ d)
                .wrapping_add(*r#in.offset(13isize))
                .wrapping_add(0x289b7ec6 as ::core::ffi::c_int as ::core::ffi::c_uint),
        );
    a = a << 4 as ::core::ffi::c_int
        | a >> 32 as ::core::ffi::c_int - 4 as ::core::ffi::c_int;
    a = a.wrapping_add(b);
    d = d
        .wrapping_add(
            (a ^ b ^ c)
                .wrapping_add(*r#in.offset(0isize))
                .wrapping_add(0xeaa127fa as ::core::ffi::c_uint),
        );
    d = d << 11 as ::core::ffi::c_int
        | d >> 32 as ::core::ffi::c_int - 11 as ::core::ffi::c_int;
    d = d.wrapping_add(a);
    c = c
        .wrapping_add(
            (d ^ a ^ b)
                .wrapping_add(*r#in.offset(3isize))
                .wrapping_add(0xd4ef3085 as ::core::ffi::c_uint),
        );
    c = c << 16 as ::core::ffi::c_int
        | c >> 32 as ::core::ffi::c_int - 16 as ::core::ffi::c_int;
    c = c.wrapping_add(d);
    b = b
        .wrapping_add(
            (c ^ d ^ a)
                .wrapping_add(*r#in.offset(6isize))
                .wrapping_add(0x4881d05 as ::core::ffi::c_int as ::core::ffi::c_uint),
        );
    b = b << 23 as ::core::ffi::c_int
        | b >> 32 as ::core::ffi::c_int - 23 as ::core::ffi::c_int;
    b = b.wrapping_add(c);
    a = a
        .wrapping_add(
            (b ^ c ^ d)
                .wrapping_add(*r#in.offset(9isize))
                .wrapping_add(0xd9d4d039 as ::core::ffi::c_uint),
        );
    a = a << 4 as ::core::ffi::c_int
        | a >> 32 as ::core::ffi::c_int - 4 as ::core::ffi::c_int;
    a = a.wrapping_add(b);
    d = d
        .wrapping_add(
            (a ^ b ^ c)
                .wrapping_add(*r#in.offset(12isize))
                .wrapping_add(0xe6db99e5 as ::core::ffi::c_uint),
        );
    d = d << 11 as ::core::ffi::c_int
        | d >> 32 as ::core::ffi::c_int - 11 as ::core::ffi::c_int;
    d = d.wrapping_add(a);
    c = c
        .wrapping_add(
            (d ^ a ^ b)
                .wrapping_add(*r#in.offset(15isize))
                .wrapping_add(0x1fa27cf8 as ::core::ffi::c_int as ::core::ffi::c_uint),
        );
    c = c << 16 as ::core::ffi::c_int
        | c >> 32 as ::core::ffi::c_int - 16 as ::core::ffi::c_int;
    c = c.wrapping_add(d);
    b = b
        .wrapping_add(
            (c ^ d ^ a)
                .wrapping_add(*r#in.offset(2isize))
                .wrapping_add(0xc4ac5665 as ::core::ffi::c_uint),
        );
    b = b << 23 as ::core::ffi::c_int
        | b >> 32 as ::core::ffi::c_int - 23 as ::core::ffi::c_int;
    b = b.wrapping_add(c);
    a = a
        .wrapping_add(
            (c ^ (b | !d))
                .wrapping_add(*r#in.offset(0isize))
                .wrapping_add(0xf4292244 as ::core::ffi::c_uint),
        );
    a = a << 6 as ::core::ffi::c_int
        | a >> 32 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    a = a.wrapping_add(b);
    d = d
        .wrapping_add(
            (b ^ (a | !c))
                .wrapping_add(*r#in.offset(7isize))
                .wrapping_add(0x432aff97 as ::core::ffi::c_int as ::core::ffi::c_uint),
        );
    d = d << 10 as ::core::ffi::c_int
        | d >> 32 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    d = d.wrapping_add(a);
    c = c
        .wrapping_add(
            (a ^ (d | !b))
                .wrapping_add(*r#in.offset(14isize))
                .wrapping_add(0xab9423a7 as ::core::ffi::c_uint),
        );
    c = c << 15 as ::core::ffi::c_int
        | c >> 32 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    c = c.wrapping_add(d);
    b = b
        .wrapping_add(
            (d ^ (c | !a))
                .wrapping_add(*r#in.offset(5isize))
                .wrapping_add(0xfc93a039 as ::core::ffi::c_uint),
        );
    b = b << 21 as ::core::ffi::c_int
        | b >> 32 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    b = b.wrapping_add(c);
    a = a
        .wrapping_add(
            (c ^ (b | !d))
                .wrapping_add(*r#in.offset(12isize))
                .wrapping_add(0x655b59c3 as ::core::ffi::c_int as ::core::ffi::c_uint),
        );
    a = a << 6 as ::core::ffi::c_int
        | a >> 32 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    a = a.wrapping_add(b);
    d = d
        .wrapping_add(
            (b ^ (a | !c))
                .wrapping_add(*r#in.offset(3isize))
                .wrapping_add(0x8f0ccc92 as ::core::ffi::c_uint),
        );
    d = d << 10 as ::core::ffi::c_int
        | d >> 32 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    d = d.wrapping_add(a);
    c = c
        .wrapping_add(
            (a ^ (d | !b))
                .wrapping_add(*r#in.offset(10isize))
                .wrapping_add(0xffeff47d as ::core::ffi::c_uint),
        );
    c = c << 15 as ::core::ffi::c_int
        | c >> 32 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    c = c.wrapping_add(d);
    b = b
        .wrapping_add(
            (d ^ (c | !a))
                .wrapping_add(*r#in.offset(1isize))
                .wrapping_add(0x85845dd1 as ::core::ffi::c_uint),
        );
    b = b << 21 as ::core::ffi::c_int
        | b >> 32 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    b = b.wrapping_add(c);
    a = a
        .wrapping_add(
            (c ^ (b | !d))
                .wrapping_add(*r#in.offset(8isize))
                .wrapping_add(0x6fa87e4f as ::core::ffi::c_int as ::core::ffi::c_uint),
        );
    a = a << 6 as ::core::ffi::c_int
        | a >> 32 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    a = a.wrapping_add(b);
    d = d
        .wrapping_add(
            (b ^ (a | !c))
                .wrapping_add(*r#in.offset(15isize))
                .wrapping_add(0xfe2ce6e0 as ::core::ffi::c_uint),
        );
    d = d << 10 as ::core::ffi::c_int
        | d >> 32 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    d = d.wrapping_add(a);
    c = c
        .wrapping_add(
            (a ^ (d | !b))
                .wrapping_add(*r#in.offset(6isize))
                .wrapping_add(0xa3014314 as ::core::ffi::c_uint),
        );
    c = c << 15 as ::core::ffi::c_int
        | c >> 32 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    c = c.wrapping_add(d);
    b = b
        .wrapping_add(
            (d ^ (c | !a))
                .wrapping_add(*r#in.offset(13isize))
                .wrapping_add(0x4e0811a1 as ::core::ffi::c_int as ::core::ffi::c_uint),
        );
    b = b << 21 as ::core::ffi::c_int
        | b >> 32 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    b = b.wrapping_add(c);
    a = a
        .wrapping_add(
            (c ^ (b | !d))
                .wrapping_add(*r#in.offset(4isize))
                .wrapping_add(0xf7537e82 as ::core::ffi::c_uint),
        );
    a = a << 6 as ::core::ffi::c_int
        | a >> 32 as ::core::ffi::c_int - 6 as ::core::ffi::c_int;
    a = a.wrapping_add(b);
    d = d
        .wrapping_add(
            (b ^ (a | !c))
                .wrapping_add(*r#in.offset(11isize))
                .wrapping_add(0xbd3af235 as ::core::ffi::c_uint),
        );
    d = d << 10 as ::core::ffi::c_int
        | d >> 32 as ::core::ffi::c_int - 10 as ::core::ffi::c_int;
    d = d.wrapping_add(a);
    c = c
        .wrapping_add(
            (a ^ (d | !b))
                .wrapping_add(*r#in.offset(2isize))
                .wrapping_add(0x2ad7d2bb as ::core::ffi::c_int as ::core::ffi::c_uint),
        );
    c = c << 15 as ::core::ffi::c_int
        | c >> 32 as ::core::ffi::c_int - 15 as ::core::ffi::c_int;
    c = c.wrapping_add(d);
    b = b
        .wrapping_add(
            (d ^ (c | !a))
                .wrapping_add(*r#in.offset(9isize))
                .wrapping_add(0xeb86d391 as ::core::ffi::c_uint),
        );
    b = b << 21 as ::core::ffi::c_int
        | b >> 32 as ::core::ffi::c_int - 21 as ::core::ffi::c_int;
    b = b.wrapping_add(c);
    *buf.offset(0isize) = (*buf.offset(0isize)).wrapping_add(a);
    *buf.offset(1isize) = (*buf.offset(1isize)).wrapping_add(b);
    *buf.offset(2isize) = (*buf.offset(2isize)).wrapping_add(c);
    *buf.offset(3isize) = (*buf.offset(3isize)).wrapping_add(d);
}
unsafe extern "C" fn byte_reverse(
    mut buf: *mut ::core::ffi::c_uchar,
    mut longs: ::core::ffi::c_uint,
) {
    let mut t: ::core::ffi::c_uint = 0;
    loop {
        t = vkd3d_make_u32(
            vkd3d_make_u16(
                *buf.offset(0isize) as uint8_t,
                *buf.offset(1isize) as uint8_t,
            ),
            vkd3d_make_u16(
                *buf.offset(2isize) as uint8_t,
                *buf.offset(3isize) as uint8_t,
            ),
        ) as ::core::ffi::c_uint;
        *(buf as *mut ::core::ffi::c_uint) = t;
        buf = buf.offset(4 as ::core::ffi::c_int as isize);
        longs = longs.wrapping_sub(1);
        if longs == 0 {
            break;
        }
    };
}
unsafe extern "C" fn md5_init(mut ctx: *mut md5_ctx) {
    (*ctx).buf[0usize] = 0x67452301 as ::core::ffi::c_int as ::core::ffi::c_uint;
    (*ctx).buf[1usize] = 0xefcdab89 as ::core::ffi::c_uint;
    (*ctx).buf[2usize] = 0x98badcfe as ::core::ffi::c_uint;
    (*ctx).buf[3usize] = 0x10325476 as ::core::ffi::c_int as ::core::ffi::c_uint;
    (*ctx).i[1usize] = 0 as ::core::ffi::c_uint;
    (*ctx).i[0usize] = (*ctx).i[1usize];
}
unsafe extern "C" fn md5_update(
    mut ctx: *mut md5_ctx,
    mut buf: *const ::core::ffi::c_uchar,
    mut len: ::core::ffi::c_uint,
) {
    let mut t: ::core::ffi::c_uint = 0;
    t = (*ctx).i[0usize];
    (*ctx).i[0usize] = t.wrapping_add(len << 3 as ::core::ffi::c_int);
    if (*ctx).i[0usize] < t {
        (*ctx).i[1usize] = (*ctx).i[1usize].wrapping_add(1);
    }
    (*ctx).i[1usize] = (*ctx).i[1usize].wrapping_add(len >> 29 as ::core::ffi::c_int);
    t = t >> 3 as ::core::ffi::c_int & 0x3f as ::core::ffi::c_uint;
    if t != 0 {
        let mut p: *mut ::core::ffi::c_uchar = (&raw mut (*ctx).r#in
            as *mut ::core::ffi::c_uchar)
            .offset(t as isize);
        t = (DXBC_CHECKSUM_BLOCK_SIZE as ::core::ffi::c_uint).wrapping_sub(t);
        if len < t {
            memcpy(
                p as *mut ::core::ffi::c_void,
                buf as *const ::core::ffi::c_void,
                len as size_t,
            );
            return;
        }
        memcpy(
            p as *mut ::core::ffi::c_void,
            buf as *const ::core::ffi::c_void,
            t as size_t,
        );
        byte_reverse(
            &raw mut (*ctx).r#in as *mut ::core::ffi::c_uchar,
            16 as ::core::ffi::c_uint,
        );
        md5_transform(
            &raw mut (*ctx).buf as *mut ::core::ffi::c_uint,
            &raw mut (*ctx).r#in as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_uint,
        );
        buf = buf.offset(t as isize);
        len = len.wrapping_sub(t);
    }
    while len >= DXBC_CHECKSUM_BLOCK_SIZE as ::core::ffi::c_uint {
        memcpy(
            &raw mut (*ctx).r#in as *mut ::core::ffi::c_uchar
                as *mut ::core::ffi::c_void,
            buf as *const ::core::ffi::c_void,
            DXBC_CHECKSUM_BLOCK_SIZE as size_t,
        );
        byte_reverse(
            &raw mut (*ctx).r#in as *mut ::core::ffi::c_uchar,
            16 as ::core::ffi::c_uint,
        );
        md5_transform(
            &raw mut (*ctx).buf as *mut ::core::ffi::c_uint,
            &raw mut (*ctx).r#in as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_uint,
        );
        buf = buf.offset(DXBC_CHECKSUM_BLOCK_SIZE as isize);
        len = len.wrapping_sub(DXBC_CHECKSUM_BLOCK_SIZE as ::core::ffi::c_uint);
    }
    memcpy(
        &raw mut (*ctx).r#in as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        buf as *const ::core::ffi::c_void,
        len as size_t,
    );
}
unsafe extern "C" fn md5_final(mut ctx: *mut md5_ctx, mut variant: vkd3d_md5_variant) {
    let mut padding: ::core::ffi::c_uint = 0;
    let mut count: ::core::ffi::c_uint = 0;
    let mut p: *mut ::core::ffi::c_uchar = ::core::ptr::null_mut::<
        ::core::ffi::c_uchar,
    >();
    count = (*ctx).i[0usize] >> 3 as ::core::ffi::c_int & 0x3f as ::core::ffi::c_uint;
    p = (&raw mut (*ctx).r#in as *mut ::core::ffi::c_uchar).offset(count as isize);
    let c2rust_fresh0 = p;
    p = p.offset(1);
    *c2rust_fresh0 = 0x80 as ::core::ffi::c_uchar;
    count = count.wrapping_add(1);
    padding = (DXBC_CHECKSUM_BLOCK_SIZE as ::core::ffi::c_uint).wrapping_sub(count);
    if padding < 8 as ::core::ffi::c_uint {
        memset(
            p as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            padding as size_t,
        );
        byte_reverse(
            &raw mut (*ctx).r#in as *mut ::core::ffi::c_uchar,
            16 as ::core::ffi::c_uint,
        );
        md5_transform(
            &raw mut (*ctx).buf as *mut ::core::ffi::c_uint,
            &raw mut (*ctx).r#in as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_uint,
        );
        memset(
            &raw mut (*ctx).r#in as *mut ::core::ffi::c_uchar
                as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            DXBC_CHECKSUM_BLOCK_SIZE as size_t,
        );
    } else if variant.0 == vkd3d_md5_variant::VKD3D_MD5_DXBC.0 {
        memmove(
            (&raw mut (*ctx).r#in as *mut ::core::ffi::c_uchar).offset(4isize)
                as *mut ::core::ffi::c_void,
            &raw mut (*ctx).r#in as *mut ::core::ffi::c_uchar
                as *const ::core::ffi::c_void,
            count as size_t,
        );
        memset(
            p.offset(4 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            padding.wrapping_sub(4 as ::core::ffi::c_uint) as size_t,
        );
    } else {
        memset(
            p as *mut ::core::ffi::c_void,
            0 as ::core::ffi::c_int,
            padding.wrapping_sub(8 as ::core::ffi::c_uint) as size_t,
        );
    }
    if variant.0 == vkd3d_md5_variant::VKD3D_MD5_DXBC.0 {
        let mut length: ::core::ffi::c_uint = 0;
        length = (*ctx).i[0usize];
        memcpy(
            (&raw mut (*ctx).r#in as *mut ::core::ffi::c_uchar).offset(0isize)
                as *mut ::core::ffi::c_void,
            &raw mut length as *const ::core::ffi::c_void,
            ::core::mem::size_of::<::core::ffi::c_uint>(),
        );
        byte_reverse(
            (&raw mut (*ctx).r#in as *mut ::core::ffi::c_uchar).offset(4isize),
            14 as ::core::ffi::c_uint,
        );
        length = (*ctx).i[0usize] >> 2 as ::core::ffi::c_int
            | 0x1 as ::core::ffi::c_uint;
        memcpy(
            (&raw mut (*ctx).r#in as *mut ::core::ffi::c_uchar)
                .offset((DXBC_CHECKSUM_BLOCK_SIZE - 4 as ::core::ffi::c_int) as isize)
                as *mut ::core::ffi::c_void,
            &raw mut length as *const ::core::ffi::c_void,
            ::core::mem::size_of::<::core::ffi::c_uint>(),
        );
    } else {
        byte_reverse(
            &raw mut (*ctx).r#in as *mut ::core::ffi::c_uchar,
            14 as ::core::ffi::c_uint,
        );
        *(&raw mut (*ctx).r#in as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_uint)
            .offset(14isize) = (*ctx).i[0usize];
        *(&raw mut (*ctx).r#in as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_uint)
            .offset(15isize) = (*ctx).i[1usize];
    }
    md5_transform(
        &raw mut (*ctx).buf as *mut ::core::ffi::c_uint,
        &raw mut (*ctx).r#in as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_uint,
    );
    byte_reverse(
        &raw mut (*ctx).buf as *mut ::core::ffi::c_uint as *mut ::core::ffi::c_uchar,
        4 as ::core::ffi::c_uint,
    );
    memcpy(
        &raw mut (*ctx).digest as *mut ::core::ffi::c_uchar as *mut ::core::ffi::c_void,
        &raw mut (*ctx).buf as *mut ::core::ffi::c_uint as *const ::core::ffi::c_void,
        16 as size_t,
    );
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vkd3d_compute_md5(
    mut data: *const ::core::ffi::c_void,
    mut size: size_t,
    mut checksum: *mut uint32_t,
    mut variant: vkd3d_md5_variant,
) {
    let mut ptr: *const uint8_t = data as *const uint8_t;
    let mut ctx: md5_ctx = md5_ctx {
        i: [0; 2],
        buf: [0; 4],
        r#in: [0; 64],
        digest: [0; 16],
    };
    md5_init(&raw mut ctx);
    md5_update(
        &raw mut ctx,
        ptr as *const ::core::ffi::c_uchar,
        size as ::core::ffi::c_uint,
    );
    md5_final(&raw mut ctx, variant);
    memcpy(
        checksum as *mut ::core::ffi::c_void,
        &raw mut ctx.digest as *mut ::core::ffi::c_uchar as *const ::core::ffi::c_void,
        ::core::mem::size_of::<[::core::ffi::c_uchar; 16]>(),
    );
}
