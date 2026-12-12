//! 配布版で Slot を消費する呼び出しを、Rust の構文木から調べる。
//! cargo +1.95.0 run --manifest-path tools/vkd3d-rust-probe/port-format-tests/Cargo.toml --locked --offline
//! 同じ指定で run を test にすると、実際の可変長引数カーソルも試験する。
use quote::ToTokens;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};
use syn::{
    Block, Expr, FnArg, Lit, Signature, Stmt,
    visit::{self, Visit},
};

const SLOT: &str = "crate::c2rust_stable_varargs::Slot";
const SYMBOL: &str = "c2rust_internal_varargs_";
fn text(x: &impl ToTokens) -> String {
    x.to_token_stream().to_string().replace(' ', "")
}

// 引数を消費する順番で記録する。幅と精度の * もそれぞれ int を消費する。
// i は int 昇格後、l は Linux LP64 の長整数、p はポインター、d は double。
fn parse(fmt: &[u8]) -> Result<String, &'static str> {
    let mut output = String::new();
    let mut b = fmt.iter().copied().peekable();
    while let Some(ch) = b.next() {
        if ch == 0 {
            return Err("埋め込みNUL");
        }
        if ch != b'%' {
            continue;
        }
        if b.next_if_eq(&b'%').is_some() {
            continue;
        }
        while b.next_if(|v| b"-+ #0".contains(v)).is_some() {}
        for precision in [false, true] {
            if precision && b.next_if_eq(&b'.').is_none() {
                break;
            }
            if b.next_if_eq(&b'*').is_some() {
                output.push('i');
            } else {
                while b.next_if(u8::is_ascii_digit).is_some() {}
            }
        }
        let length = b.next_if(|v| b"hlz".contains(v));
        output.push(match (length, b.next().ok_or("未完の変換")?) {
            (None, b's' | b'p') => 'p',
            (None, b'c') => 'i',
            (None | Some(b'h'), b'd' | b'u' | b'x' | b'o') => 'i',
            (Some(b'l' | b'z'), b'd' | b'u' | b'x' | b'o') => 'l',
            (None | Some(b'l'), b'f' | b'e' | b'g') => 'd',
            _ => return Err("未対応の変換"),
        });
    }
    Ok(output)
}

fn tail(block: &Block) -> &Expr {
    let [Stmt::Expr(e, None)] = block.stmts.as_slice() else {
        panic!("書式ブロックの形が異なる")
    };
    e
}
fn literal(e: &Expr) -> Vec<u8> {
    match e {
        Expr::Cast(c) => literal(&c.expr),
        Expr::Paren(p) => literal(&p.expr),
        Expr::MethodCall(m) if m.method == "as_ptr" && m.args.is_empty() => literal(&m.receiver),
        Expr::Unary(u) if matches!(u.op, syn::UnOp::Deref(_)) => literal(&u.expr),
        Expr::Unsafe(u) => literal(tail(&u.block)),
        Expr::Call(c)
            if text(&c.func).starts_with("::core::mem::transmute::<") && c.args.len() == 1 =>
        {
            literal(&c.args[0])
        }
        Expr::Block(b) => literal(tail(&b.block)),
        Expr::Lit(l) => match &l.lit {
            Lit::ByteStr(s) => {
                let mut bytes = s.value();
                assert_eq!(bytes.pop(), Some(0));
                bytes
            }
            Lit::CStr(s) => s.value().into_bytes(),
            _ => panic!("書式定数の型が異なる"),
        },
        _ => panic!("未解決の書式 {}", text(e)),
    }
}

fn slots(last: &Expr, declared: bool) -> Option<String> {
    if let Expr::Call(c) = last {
        if (text(&c.func) == "::core::ptr::null::<crate::c2rust_stable_varargs::Slot>"
            || declared && text(&c.func) == "::core::ptr::null")
            && c.args.is_empty()
        {
            return Some(String::new());
        }
    }
    let Expr::MethodCall(m) = last else {
        return None;
    };
    let Expr::Array(a) = &*m.receiver else {
        return None;
    };
    if !matches!(a.elems.first(),Some(Expr::Struct(s)) if text(&s.path)==SLOT) {
        return None;
    }
    assert!(m.method == "as_ptr" && m.args.is_empty());
    let mut types = String::new();
    for e in &a.elems {
        let Expr::Struct(s) = e else {
            panic!("Slot 配列の要素が不正")
        };
        assert_eq!(text(&s.path), SLOT);
        assert_eq!(s.fields.len(), 1);
        let field = &s.fields[0];
        types.push(match text(&field.member).as_str() {
            "integer" => {
                let Expr::Cast(c) = &field.expr else {
                    panic!("整数の格納型が不明")
                };
                assert_eq!(text(&c.ty), "u64");
                if matches!(&*c.expr,Expr::Cast(inner) if text(&inner.ty)=="u32") {
                    'i'
                } else {
                    'l'
                }
            }
            "pointer" => 'p',
            "double" => 'd',
            _ => panic!("Slot の型が不明"),
        });
    }
    Some(types)
}

fn signature(sig: &Signature) -> Option<Vec<String>> {
    let Some(FnArg::Typed(last)) = sig.inputs.last() else {
        return None;
    };
    if text(&last.ty) != "*constcrate::c2rust_stable_varargs::Slot" {
        return None;
    }
    let mut types: Vec<_> = sig
        .inputs
        .iter()
        .map(|p| match p {
            FnArg::Typed(t) => text(&t.ty),
            _ => unreachable!(),
        })
        .collect();
    assert_eq!(types[types.len() - 2], "*const::core::ffi::c_char");
    types.push(text(&sig.output));
    Some(types)
}

#[derive(Default)]
struct Audit {
    unit: String,
    owner: String,
    defs: BTreeMap<String, (String, Vec<String>)>,
    exports: BTreeSet<String>,
    imports: BTreeMap<(String, String), Vec<String>>,
    calls: Vec<(String, String, String, usize, String)>,
    templates: BTreeMap<String, Vec<u8>>,
    dimension: Option<u32>,
    formats: usize,
    dynamic: usize,
    fields: usize,
    starts: usize,
    direct: BTreeMap<String, usize>,
    widened: usize,
    block_names: usize,
    label_writes: Vec<String>,
    label_format: usize,
    guarded_label: bool,
}
impl Audit {
    fn formats(&self, e: &Expr) -> Vec<Vec<u8>> {
        if let Expr::If(i) = e {
            return vec![
                literal(tail(&i.then_branch)),
                literal(&i.else_branch.as_ref().unwrap().1),
            ];
        }
        if let Expr::Cast(c) = e {
            if let Expr::RawAddr(r) = &*c.expr {
                return vec![self.templates[&text(&r.expr)].clone()];
            }
        }
        if matches!(e,Expr::Path(p) if p.path.is_ident("template")) {
            return match self.owner.as_str() {
                "lower_isinf" => [
                    "template_sm2",
                    "template_sm3",
                    "template_sm4",
                    "template_int",
                ]
                .map(|name| self.templates[name].clone())
                .to_vec(),
                "intrinsic_determinant" => {
                    let n = self.dimension.unwrap();
                    vec![self.templates[&format!("determinant{n}x{n}")].clone()]
                }
                _ => panic!("テンプレートの所有者が異なる"),
            };
        }
        vec![literal(e)]
    }
    fn check(&self) {
        assert_eq!(
            (self.defs.len(), self.exports.len(), self.imports.len()),
            (33, 13, 66)
        );
        for ((unit, name), sig) in &self.imports {
            assert!(self.exports.contains(name));
            assert_ne!(self.defs[name].0, *unit);
            assert_eq!(&self.defs[name].1, sig, "{unit} {name}");
        }
        let mut users = BTreeMap::new();
        let facts = std::env::args().nth(1).as_deref() == Some("--facts");
        let mut counts = [0usize; 4];
        for (unit, owner, name, n, slots) in &self.calls {
            let (from, sig) = &self.defs[name];
            assert!(
                from == unit || self.imports.contains_key(&(unit.clone(), name.clone())),
                "{unit} {name}"
            );
            assert_eq!(*n + 1, sig.len(), "{unit} {name}");
            *users.entry(name).or_insert(0usize) += 1;
            for (i, t) in ['i', 'l', 'p', 'd'].iter().enumerate() {
                counts[i] += slots.matches(*t).count();
            }
            if facts {
                println!("{unit}\t{owner}\t{from}\t{name}\t{slots}");
            }
        }
        println!(
            "定義 {} 宣言 {} 呼び出し {} 書式 {} 動的 {} 格納型 (int, long, pointer, double) {:?}",
            self.defs.len(),
            self.imports.len(),
            self.calls.len(),
            self.formats,
            self.dynamic,
            counts
        );
        let mut owners = Vec::new();
        for (name, (unit, sig)) in &self.defs {
            assert_eq!(
                self.direct[name], users[name],
                "{unit} {name} の呼び出しに Slot がありません"
            );
            owners.push(format!(
                "{unit}\t{name}\t{}\t{}",
                sig.len() - 1,
                users[name]
            ));
        }
        owners.sort();
        assert_eq!(
            owners.join("\n"),
            include_str!("port-format-tests/owners.tsv").trim_end(),
            "所有者・固定引数数・呼び出し数"
        );
        assert_eq!(counts, [1896, 176, 2149, 10]);
        assert_eq!(
            (self.formats, self.widened, self.block_names),
            (4159, 1, 10)
        );
        assert_eq!(self.label_format, 1);
        assert_eq!(
            self.label_writes,
            [
                "ir/cf_flattener_create_block_name:(*flattener).block_name_count=block_name_count",
                "ir/cf_flattener_create_block_name:*(*flattener).block_names.offset(block_idasisize)=buffer.buffer",
                "ir/vsir_program_flatten_control_flow_constructs:(*program).block_names=flattener.block_names",
                "ir/vsir_program_flatten_control_flow_constructs:(*program).block_name_count=flattener.block_name_count",
                "spirv/spirv_compiler_generate_spirv:(*crate::required(compiler)).block_names=(*program).block_names",
                "spirv/spirv_compiler_generate_spirv:(*crate::required(compiler)).block_name_count=(*program).block_name_count",
            ],
            "ブロック名または件数の代入経路が異なる"
        );
        println!("icb%zu は u32 を u64 にゼロ拡張。動的な block_names は直接代入経路のみ確認。");
        assert_eq!(
            (self.calls.len(), self.dynamic, self.fields),
            (4151, 1, 4231)
        );
        assert_eq!(counts.iter().sum::<usize>(), self.fields);
    }
}
impl<'a> Visit<'a> for Audit {
    fn visit_item_fn(&mut self, f: &'a syn::ItemFn) {
        self.owner = f.sig.ident.to_string();
        self.templates.clear();
        self.starts = 0;
        let sig = signature(&f.sig);
        if let Some(p) = &sig {
            assert!(
                self.defs
                    .insert(self.owner.clone(), (self.unit.clone(), p.clone()))
                    .is_none()
            );
            if f.attrs.iter().any(|attr| {
                text(attr) == format!("#[unsafe(export_name=\"{SYMBOL}{}\")]", self.owner)
            }) {
                self.exports.insert(self.owner.clone());
            }
        }
        visit::visit_item_fn(self, f);
        assert_eq!(
            self.starts,
            usize::from(sig.is_some()),
            "Cursor 初期化数 {}",
            self.owner
        );
    }
    fn visit_foreign_item_fn(&mut self, f: &'a syn::ForeignItemFn) {
        if let Some(p) = signature(&f.sig) {
            let name = f.sig.ident.to_string();
            assert!(
                f.attrs
                    .iter()
                    .any(|attr| text(attr) == format!("#[link_name=\"{SYMBOL}{name}\"]")),
                "宣言とリンク名が異なる: {name}"
            );
            assert!(self.imports.insert((self.unit.clone(), name), p).is_none());
        }
    }
    fn visit_item_static(&mut self, s: &'a syn::ItemStatic) {
        let name = s.ident.to_string();
        if name.contains("template") && name != "templates" || name.starts_with("determinant") {
            self.templates.insert(name, literal(&s.expr));
        }
        visit::visit_item_static(self, s);
    }
    fn visit_expr_match(&mut self, m: &'a syn::ExprMatch) {
        if self.owner == "intrinsic_determinant" && text(&m.expr) == "dim" {
            for arm in &m.arms {
                self.dimension = text(&arm.pat).parse().ok();
                self.visit_arm(arm);
            }
            self.dimension = None;
        } else {
            visit::visit_expr_match(self, m);
        }
    }
    fn visit_expr_assign(&mut self, assignment: &'a syn::ExprAssign) {
        let target = text(&assignment.left);
        if target.contains(".block_names") || target.contains(".block_name_count") {
            self.label_writes.push(format!(
                "{}/{}:{}={}",
                self.unit,
                self.owner,
                target,
                text(&assignment.right)
            ));
        }
        visit::visit_expr_assign(self, assignment);
    }
    fn visit_expr_if(&mut self, branch: &'a syn::ExprIf) {
        if self.owner == "spirv_compiler_emit_label" {
            let guard: Expr = syn::parse_quote! {
                (block_id as size_t) < (*compiler).block_name_count
                    && !(*(*compiler).block_names.offset(block_id as isize)).is_null()
            };
            if text(&branch.cond) == text(&guard) {
                assert!(branch.else_branch.is_none());
                self.guarded_label = true;
                self.visit_block(&branch.then_branch);
                self.guarded_label = false;
                return;
            }
        }
        visit::visit_expr_if(self, branch);
    }
    fn visit_expr_struct(&mut self, s: &'a syn::ExprStruct) {
        if text(&s.path) == SLOT {
            self.fields += 1;
        }
        visit::visit_expr_struct(self, s)
    }
    fn visit_expr_call(&mut self, c: &'a syn::ExprCall) {
        if self.owner == "cf_flattener_create_block_name"
            && text(&c.func) == "vkd3d_string_buffer_vprintf"
        {
            assert_eq!(text(&c.args), "&rawmutbuffer,fmt,args");
            self.label_format += 1;
        }
        if let Expr::Path(p) = &*c.func {
            if let Some(id) = p.path.get_ident() {
                *self.direct.entry(id.to_string()).or_default() += 1;
            }
            if p.path.segments.last().unwrap().ident == "start"
                && text(&c.func) == "crate::c2rust_stable_varargs::Cursor::start"
            {
                assert_eq!(text(&c.args), "c2rust_args");
                self.starts += 1;
            }
        }
        // 手書きの診断呼び出しでは null() の型を宣言から推論する。
        let inferred = matches!(c.args.last(),Some(Expr::Call(inner)) if text(&inner.func)=="::core::ptr::null")
            && (self
                .imports
                .contains_key(&(self.unit.clone(), text(&c.func)))
                || self.defs.contains_key(&text(&c.func)));
        if let Some(types) = c.args.last().and_then(|e| slots(e, inferred)) {
            let fmt = &c.args[c.args.len() - 2];
            let name = text(&c.func);
            if self.unit == "spirv"
                && self.owner == "spirv_compiler_emit_label"
                && name == "vkd3d_spirv_build_op_name"
                && text(fmt) == "*(*compiler).block_names.offset(block_idasisize)"
            {
                assert!(
                    self.guarded_label,
                    "ラベルの範囲検査または null 検査がありません"
                );
                assert!(types.is_empty());
                self.dynamic += 1;
            } else {
                for bytes in self.formats(fmt) {
                    self.formats += 1;
                    let expected = parse(&bytes).unwrap_or_else(|why| {
                        panic!("{why} {:?}", String::from_utf8_lossy(&bytes))
                    });
                    if name == "cf_flattener_create_block_name" {
                        // SPIR-V ラベルとして再利用される文字列に % が残らないことを生成側で確認する。
                        assert_eq!(self.unit, "ir");
                        assert_eq!(self.owner, "cf_flattener_iterate_instruction_array");
                        let fmt = std::str::from_utf8(&bytes).unwrap().replace("%u", "");
                        assert!(
                            fmt.bytes()
                                .all(|ch| ch.is_ascii_alphanumeric() || ch == b'_')
                        );
                        self.block_names += 1;
                    }
                    if self.unit == "spirv"
                        && self.owner == "spirv_compiler_emit_immediate_constant_buffers"
                        && name == "vkd3d_spirv_build_op_name"
                        && bytes == b"icb%zu"
                    {
                        // register_idx は c_uint。Slot への格納時に size_t の幅までゼロ拡張される。
                        assert_eq!(
                            text(c.args.last().unwrap()),
                            "[crate::c2rust_stable_varargs::Slot{integer:((*icb).register_idx)asu32asu64,},].as_ptr()"
                        );
                        self.widened += 1;
                    } else {
                        assert_eq!(
                            expected,
                            types,
                            "{} {} {} {:?}",
                            self.unit,
                            self.owner,
                            name,
                            String::from_utf8_lossy(&bytes)
                        );
                    }
                }
            }
            self.calls.push((
                self.unit.clone(),
                self.owner.clone(),
                name,
                c.args.len(),
                types,
            ));
        }
        visit::visit_expr_call(self, c);
    }
}
fn audit() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../rust/ports/vkd3d-shader/src");
    let mut a = Audit::default();
    let mut files = Vec::new();
    for dir in ["vkd3d_common", "vkd3d_shader"] {
        for file in fs::read_dir(root.join(dir)).unwrap() {
            files.push(file.unwrap().path());
        }
    }
    files.sort();
    assert_eq!(files.len(), 24);
    for path in files {
        let src = fs::read_to_string(&path).unwrap();
        a.unit = path.file_stem().unwrap().to_str().unwrap().to_string();
        a.visit_file(&syn::parse_file(&src).unwrap());
    }
    a.check();
}
fn main() {
    audit();
}

#[cfg(test)]
#[path = "../../rust/ports/vkd3d-shader/c2rust_stable_varargs.rs"]
mod varargs;

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::{CStr, c_char, c_int};
    use varargs::{Arg, Cursor, Slot};
    unsafe extern "C" {
        fn vsnprintf(out: *mut c_char, capacity: usize, fmt: *const c_char, args: Arg) -> c_int;
    }

    #[test]
    #[should_panic(expected = "宣言とリンク名が異なる")]
    fn wrong_link_owner() {
        let declaration: syn::ForeignItemFn = syn::parse_quote! {
            #[link_name="c2rust_internal_varargs_other"]
            fn log(fmt:*const ::core::ffi::c_char, _: *const crate::c2rust_stable_varargs::Slot);
        };
        Audit::default().visit_foreign_item_fn(&declaration);
    }
    #[test]
    #[should_panic(expected = "Cursor 初期化数")]
    fn no_cursor() {
        let f: syn::ItemFn = syn::parse_quote! {
            fn log(fmt:*const ::core::ffi::c_char,c2rust_args:*const crate::c2rust_stable_varargs::Slot){}
        };
        Audit::default().visit_item_fn(&f);
    }
    #[test]
    #[should_panic(expected = "%u")]
    fn missing_slot() {
        let call: syn::ExprCall = syn::parse_quote! {
            log(b"%u\0".as_ptr(),::core::ptr::null::<crate::c2rust_stable_varargs::Slot>())
        };
        Audit::default().visit_expr_call(&call);
    }
    #[test]
    #[should_panic(expected = "%s")]
    fn wrong_slot_class() {
        let call: syn::ExprCall = syn::parse_quote! {
            log(b"%s\0".as_ptr(),[crate::c2rust_stable_varargs::Slot{integer:0 as u32 as u64}].as_ptr())
        };
        Audit::default().visit_expr_call(&call);
    }
    #[test]
    #[should_panic(expected = "未解決の書式")]
    fn unknown_dynamic_format() {
        let call: syn::ExprCall = syn::parse_quote! {
            log(unknown,::core::ptr::null::<crate::c2rust_stable_varargs::Slot>())
        };
        Audit::default().visit_expr_call(&call);
    }
    #[test]
    fn inferred_slot_null() {
        let null: syn::Expr = syn::parse_quote!(::core::ptr::null());
        assert_eq!(slots(&null, true), Some(String::new()));
        assert_eq!(slots(&null, false), None);
    }
    #[test]
    fn shipped_sources() {
        audit();
    }
    #[test]
    fn width_precision_and_percent() {
        assert_eq!(parse(b"%% %*.*s %zu %c").unwrap(), "iipli");
    }
    #[test]
    fn promoted_arguments() {
        assert_eq!(parse(b"%hd %hu %lf %p %#08lx %d").unwrap(), "iidpli");
    }
    #[test]
    fn malformed() {
        for fmt in [
            "%", "%.", "%n", "%1$s", "%llx", "%Ls", "%*2$d", "%lp", "%s\0%s",
        ] {
            assert!(parse(fmt.as_bytes()).is_err(), "{fmt}");
        }
    }
    #[test]
    fn conditional_arms() {
        let condition: syn::Expr = syn::parse_quote!(if enabled {
            b"%u\0".as_ptr()
        } else {
            b"%s\0".as_ptr()
        });
        let alternatives = Audit::default()
            .formats(&condition)
            .into_iter()
            .map(|v| parse(&v).unwrap())
            .collect::<Vec<_>>();
        assert_eq!(alternatives, ["i", "p"]);
    }
    #[test]
    fn rejected_layouts() {
        for (fmt, args) in [
            ("%d", ""),
            ("%d", "ii"),
            ("%p", "i"),
            ("%f", "p"),
            ("%zu", "i"),
            ("%*s", "p"),
            ("%.*s", "lp"),
            ("%%", "i"),
        ] {
            assert_ne!(parse(fmt.as_bytes()).unwrap(), args);
        }
    }
    // 固定した書式と型が一致する実引数だけを libc に渡す。異常対照は構文検査内で完結する。
    unsafe fn render(fmt: &CStr, slots: &[Slot]) -> String {
        let mut original = Cursor::start(slots.as_ptr());
        let mut cursor = unsafe { varargs::copy_arg(original.as_arg()) };
        let mut out = [0u8; 128];
        let n = unsafe {
            vsnprintf(
                out.as_mut_ptr().cast(),
                out.len(),
                fmt.as_ptr(),
                cursor.as_arg(),
            )
        };
        assert!((0..out.len() as i32).contains(&n));
        String::from_utf8(out[..n as usize].to_vec()).unwrap()
    }
    fn i(integer: u64) -> Slot {
        Slot { integer }
    }
    #[test]
    fn cursor_copy_and_order() {
        let slots = [
            i(7),
            i(3),
            Slot {
                pointer: c"abcdefgh".as_ptr().cast(),
            },
            Slot { double: 1.5 },
            i(255),
        ];
        let result = unsafe { render(c"%*.*s|%.2f|%#x%%", &slots) };
        assert_eq!(result, "    abc|1.50|0xff%");
    }
    #[test]
    fn promoted_widths() {
        let slots = [i(u32::MAX as u64), i(65535), i(65), i(u64::MAX)];
        assert_eq!(
            unsafe { render(c"%d %hu %c %zu", &slots) },
            "-1 65535 A 18446744073709551615"
        );
    }
    #[test]
    fn zero_extended_register_index() {
        for index in [0u32, 1, 0x80000000, u32::MAX] {
            assert_eq!(
                unsafe { render(c"icb%zu", &[i(index as u64)]) },
                format!("icb{index}")
            );
        }
    }
    #[test]
    #[should_panic(expected = "ラベルの範囲検査")]
    fn unguarded_label() {
        let mut audit = Audit {
            unit: "spirv".into(),
            owner: "spirv_compiler_emit_label".into(),
            ..Audit::default()
        };
        let call: syn::ExprCall = syn::parse_quote! {
            vkd3d_spirv_build_op_name(builder, label_id,
                *(*compiler).block_names.offset(block_id as isize),
                ::core::ptr::null::<crate::c2rust_stable_varargs::Slot>())
        };
        audit.visit_expr_call(&call);
    }
    #[test]
    fn block_label() {
        let name = unsafe { render(c"switch%u_case%u", &[i(7), i(12)]) };
        assert_eq!(name, "switch7_case12");
        assert_eq!(parse(name.as_bytes()).unwrap(), "");
        let fmt = std::ffi::CString::new(name.as_str()).unwrap();
        assert_eq!(unsafe { render(&fmt, &[]) }, name);
    }
}
