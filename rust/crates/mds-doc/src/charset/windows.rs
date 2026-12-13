use std::ffi::{c_char, c_int, c_void, CStr};
use std::ptr::{null, null_mut};

// src/app/late_ports.cpp の初期値。旧テストが注入する .1250 等とは別にする。
const PRODUCT: [&CStr; 4] = [c"", c".OCP", c".ACP", c"JPN"];
thread_local! {
    static LOCALES: Locales = Locales::new(PRODUCT);
}
const LC_ALL: c_int = 0;
const TRUNCATE: usize = usize::MAX;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn MultiByteToWideChar(
        page: u32,
        flags: u32,
        source: *const c_char,
        bytes: c_int,
        dest: *mut u16,
        words: c_int,
    ) -> c_int;
    fn WideCharToMultiByte(
        page: u32,
        flags: u32,
        source: *const u16,
        words: c_int,
        dest: *mut c_char,
        bytes: c_int,
        default: *const c_char,
        substituted: *mut c_int,
    ) -> c_int;
}

// 個別のロケールだけを使い、プロセスの setlocale は変更しない。
// MSVC では通常ビルドと静的 CRT 版で、それぞれの CRT に 3 関数を解決させる。
#[cfg_attr(not(target_env = "msvc"), link(name = "ucrtbase", kind = "raw-dylib"))]
unsafe extern "C" {
    fn mbstowcs_s(
        written: *mut usize,
        dest: *mut u16,
        words: usize,
        source: *const c_char,
        count: usize,
    ) -> c_int;
    fn _mbstowcs_s_l(
        written: *mut usize,
        dest: *mut u16,
        words: usize,
        source: *const c_char,
        count: usize,
        locale: *mut c_void,
    ) -> c_int;
    fn _create_locale(category: c_int, locale: *const c_char) -> *mut c_void;
    fn _free_locale(locale: *mut c_void);
    fn _wcstombs_s_l(
        written: *mut usize,
        dest: *mut c_char,
        bytes: usize,
        source: *const u16,
        count: usize,
        locale: *mut c_void,
    ) -> c_int;
}

struct Locales([*mut c_void; 4]);

impl Locales {
    fn new(names: [&CStr; 4]) -> Self {
        // SAFETY: 名前はすべて NUL 終端。成功したロケールは Drop で解放する。
        Self(names.map(|name| unsafe { _create_locale(LC_ALL, name.as_ptr()) }))
    }

    fn convert(&self, source: &[u16], bytes: &mut [u8]) {
        assert_eq!(source.last(), Some(&0));
        for &locale in &self.0 {
            if locale.is_null() {
                continue;
            }
            // SAFETY: source は NUL 終端で、出力長は実バッファと同じ。
            // locale は self が保持し、別のスレッドとは共有しない。
            let result = unsafe {
                _wcstombs_s_l(
                    null_mut(),
                    bytes.as_mut_ptr().cast(),
                    bytes.len(),
                    source.as_ptr(),
                    TRUNCATE,
                    locale,
                )
            };
            // STRUNCATE も失敗。最後まで失敗したときは最後の変換先を使う。
            if result == 0 {
                break;
            }
        }
    }
}

impl Drop for Locales {
    fn drop(&mut self) {
        for &locale in &self.0 {
            if !locale.is_null() {
                // SAFETY: _create_locale で得た所有権を持ち、解放はこの 1 回だけ。
                unsafe { _free_locale(locale) };
            }
        }
    }
}

pub(super) fn decode(source: &[u8], dest: &mut [u16], startup: bool) {
    let mut terminated = Vec::with_capacity(source.len() + 1);
    terminated.extend_from_slice(source);
    terminated.push(0);
    let src = terminated.as_ptr().cast();
    // SAFETY: CP_ACP は 0。終端を含む必要な長さを先に問い合わせる。
    let count = unsafe { MultiByteToWideChar(0, 0, src, -1, null_mut(), 0) };
    if count > 0 {
        let mut buf = vec![0; count as usize];
        // SAFETY: 入出力は独立し、配列の長さは UTF-16 単位。
        let n = unsafe { MultiByteToWideChar(0, 0, src, -1, buf.as_mut_ptr(), count) };
        if n > 0 {
            super::copy_wide(dest, buf.into_iter().take(n as usize - 1));
            return;
        }
    }
    // SAFETY: src は終端付き。dest は空ではなく、ロケールはスレッド内で所有。
    unsafe {
        if startup {
            mbstowcs_s(null_mut(), dest.as_mut_ptr(), dest.len(), src, TRUNCATE);
        } else {
            LOCALES.with(|table| {
                for &locale in &table.0 {
                    if !locale.is_null()
                        && _mbstowcs_s_l(
                            null_mut(),
                            dest.as_mut_ptr(),
                            dest.len(),
                            src,
                            TRUNCATE,
                            locale,
                        ) == 0
                    {
                        break;
                    }
                }
            });
        }
    }
}

pub(super) fn encode(text: &str, dest: &mut [u8]) {
    encode_with(text, dest, |source, dest| {
        LOCALES.with(|table| table.convert(source, dest))
    })
}

fn encode_with(text: &str, dest: &mut [u8], fallback: impl FnOnce(&[u16], &mut [u8])) {
    let source: Vec<u16> = text.encode_utf16().chain([0]).collect();
    // SAFETY: source は終端 NUL を含み、両方の呼び出し中有効。最初に必要な
    // バイト数を問い合わせてから、その長さの出力バッファを渡す。
    let mut substituted = 0;
    unsafe {
        let n = WideCharToMultiByte(
            932,
            0,
            source.as_ptr(),
            -1,
            null_mut(),
            0,
            null(),
            null_mut(),
        );
        if n > 0 {
            let mut bytes = vec![0u8; n as usize];
            let written = WideCharToMultiByte(
                932,
                0,
                source.as_ptr(),
                -1,
                bytes.as_mut_ptr().cast(),
                n,
                null(),
                &mut substituted,
            );
            if written > 0 && substituted == 0 {
                super::put(dest, &bytes[..written as usize - 1]);
                return;
            }
        }
    }
    // CP932 で 1 文字でも既定文字に置換されたら、文字列全体を先頭から試す。
    fallback(&source, dest)
}

#[cfg(test)]
mod tests {
    use super::*;

    // tests/charset_conv_test.cpp が試験用に差し替えた候補。
    const INJECTED: [&CStr; 4] = [c".1250", c".1254", c".1255", c".1256"];

    fn injected(text: &str, dest: &mut [u8], locales: [&CStr; 4]) {
        let table = Locales::new(locales);
        assert!(table.0.iter().all(|p| !p.is_null()));
        let mut attempted = false;
        encode_with(text, dest, |source, dest| {
            attempted = true;
            table.convert(source, dest);
        });
        assert!(attempted, "{text} が CP932 で代替候補に進まなかった");
    }

    fn wine() -> bool {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetModuleHandleA(name: *const c_char) -> *mut c_void;
            fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
        }
        // SAFETY: どちらも NUL 終端の定数。手続きの有無だけを照会する。
        unsafe {
            let ntdll = GetModuleHandleA(c"ntdll.dll".as_ptr());
            !ntdll.is_null() && !GetProcAddress(ntdll, c"wine_get_version".as_ptr()).is_null()
        }
    }

    #[test]
    fn product_locales_are_separate_and_cp932_wins_without_fallback() {
        assert_eq!(PRODUCT, [c"", c".OCP", c".ACP", c"JPN"]);
        let mut dest = [0; 5];
        encode_with("初音", &mut dest, |_, _| {
            panic!("CP932 で変換できるのに代替候補へ進んだ")
        });
        assert_eq!(dest, [0x8f, 0x89, 0x89, 0xb9, 0]);
    }

    #[test]
    fn first_success_wins_and_all_failures_leave_an_empty_string() {
        // Windows の CP1250 は Ğ を G に近似する。Wine 9 は CP1254 まで進む。
        let g = if wine() { 0xd0 } else { 0x47 };
        let mut dest = [0; 32];
        for (text, byte) in [("Ł", 0xa3), ("Ğ", g), ("א", 0xe0), ("ع", 0xda)] {
            injected(text, &mut dest, INJECTED);
            assert_eq!(dest[..2], [byte, 0], "{text}");
        }
        // Ş は両方で成功し、先に置いたコードページで結果が変わる。
        let mut order = INJECTED;
        injected("Ş", &mut dest, order);
        assert_eq!(dest[..2], [0xaa, 0]);
        order.swap(0, 1);
        injected("Ş", &mut dest, order);
        assert_eq!(dest[..2], [0xde, 0]);

        for text in ["😀", "A😀B"] {
            injected(text, &mut dest, INJECTED);
            assert_eq!(dest[0], 0);
        }
        injected("ŁŁ", &mut dest[..2], INJECTED);
        assert_eq!(dest[0], 0, "STRUNCATE は次の候補に進む");
    }

    #[test]
    fn every_position_can_be_the_first_success() {
        let mut dest = [0; 32];
        for i in 0..4 {
            let mut locales = [c"C"; 4];
            locales[i] = c".1250";
            dest.fill(0);
            injected("Ł", &mut dest, locales);
            assert_eq!(dest[..2], [0xa3, 0], "先頭から {i} 番の候補");
        }
    }
}
