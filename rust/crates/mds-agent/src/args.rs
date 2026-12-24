//! Arguments declared once. [`args!`](crate::args!) turns a declaration into a Rust type, its
//! reader, its JSON Schema and its one-line form.
//!
//! The reader and the Schema must accept the same values, apart from the few conditions that a
//! Schema cannot express; those are [`Check`]s whose `schema` is `true`.

use crate::error::{At, Code, Errors, OpError};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;

#[doc(hidden)]
pub use serde_json;

/// The named types that a one-line form mentions, with their own forms. In a debug build, two
/// different types of one name are a panic, so a test that writes every operation into the same
/// `Types` finds them.
pub type Types = BTreeMap<&'static str, String>;

/// A kind of value. The implementing type only names the kind; `Out` is what a reader gets, so
/// `Int<1, 125>` is read as a plain integer.
pub trait Arg {
    type Out;
    fn schema() -> Value;
    /// How other forms write this kind: `int[1..125]`, or a name that it adds to `types`.
    fn label(types: &mut Types) -> String;
    /// The form behind a name.
    fn define(types: &mut Types) -> String {
        Self::label(types)
    }
    /// Whether the JSON type is right, which decides what a wrong value was meant to be.
    fn takes(v: &Value) -> bool;
    /// Adds an error exactly when `v` is wrong. The result counts only if none was added.
    fn parse(v: &Value, at: &At, errors: &mut Errors) -> Option<Self::Out>;
    fn json(out: &Self::Out) -> Value;
    /// The value of a missing field; `None` makes the field required.
    fn absent() -> Option<Self::Out> {
        None
    }
    fn put(out: &Self::Out, name: &str, map: &mut Map<String, Value>) {
        map.insert(name.into(), Self::json(out));
    }
}

/// Reads the arguments of the operation `op`, which is at `at` in the request. `v` is the object
/// without its `op` field.
pub fn read<T: Arg>(op: &str, v: &Value, at: &At, errors: &mut Errors) -> Option<T::Out> {
    let (listed, total) = (errors.list().len(), errors.total());
    let out = T::parse(v, at, errors);
    if errors.total() == total {
        return out;
    }
    // A full list counts the problems of all later operations without a form for each.
    if errors.list().len() > listed {
        errors.set_usage(listed, &usage::<T>(op, &mut Types::new()));
    }
    None
}

/// `keys.set(model?:Model, track:Track, keys:[KeyValue])`
pub fn usage<T: Arg>(op: &str, types: &mut Types) -> String {
    let form = T::define(types);
    let fields = form.strip_prefix('{').and_then(|f| f.strip_suffix('}'));
    format!("{op}({})", fields.unwrap_or(&form))
}

fn bad(message: impl Into<String>) -> OpError {
    OpError::new(Code::BadArgs, message)
}

fn expected<T: Arg + ?Sized>(v: &Value) -> OpError {
    bad(format!("{} が必要です", T::define(&mut Types::new()))).got(v)
}

/// A finite number from `LO` to `HI`, both the bits of an `f64`; see [`real!`](crate::real!).
pub struct Num<const LO: u64, const HI: u64>;

/// The largest number an argument may have. Every such number is finite as an `f32`.
pub const REAL_MAX: f64 = 3.4e38;
/// As a lower bound: more than 0.
pub const POSITIVE: f64 = f32::MIN_POSITIVE as f64;

/// `real!(0.0, 1.0)` is the kind of the numbers from 0 to 1.
#[macro_export]
macro_rules! real {
    ($lo:expr, $hi:expr) => {
        $crate::args::Num<{ f64::to_bits($lo) }, { f64::to_bits($hi) }>
    };
}
pub type Real = real!(-REAL_MAX, REAL_MAX);

impl<const LO: u64, const HI: u64> Arg for Num<LO, HI> {
    type Out = f32;
    fn schema() -> Value {
        json!({ "type": "number", "minimum": f64::from_bits(LO), "maximum": f64::from_bits(HI) })
    }
    fn label(_: &mut Types) -> String {
        let (lo, hi) = (f64::from_bits(LO), f64::from_bits(HI));
        let lo = match lo {
            _ if lo == -REAL_MAX => String::new(),
            _ if lo == POSITIVE => ">0".into(),
            _ => lo.to_string(),
        };
        let hi = match hi {
            _ if hi == REAL_MAX => String::new(),
            _ => hi.to_string(),
        };
        range("real", &lo, &hi)
    }
    fn takes(v: &Value) -> bool {
        v.is_number()
    }
    fn parse(v: &Value, at: &At, errors: &mut Errors) -> Option<f32> {
        match v.as_f64() {
            Some(n) if n >= f64::from_bits(LO) && n <= f64::from_bits(HI) => Some(n as f32),
            Some(_) => out_of_range::<Self, _>(v, at, errors),
            None => wrong::<Self, _>(v, at, errors),
        }
    }
    /// The short decimal of the `f32`: 0.1, not 0.10000000149011612.
    fn json(out: &f32) -> Value {
        let short = out.to_string().parse().unwrap_or(f64::from(*out));
        json!(if short as f32 == *out {
            short
        } else {
            f64::from(*out)
        })
    }
}

/// An integer from `LO` to `HI`.
pub struct Int<const LO: i64, const HI: i64>;
/// The bounds of an integer that the editor keeps in 32 bits.
pub const INT_MIN: i64 = i32::MIN as i64;
pub const INT_MAX: i64 = i32::MAX as i64;

impl<const LO: i64, const HI: i64> Arg for Int<LO, HI> {
    type Out = i64;
    fn schema() -> Value {
        json!({ "type": "integer", "minimum": LO, "maximum": HI })
    }
    fn label(_: &mut Types) -> String {
        let end = |n: i64, open: i64| {
            if n == open {
                String::new()
            } else {
                n.to_string()
            }
        };
        range("int", &end(LO, INT_MIN), &end(HI, INT_MAX))
    }
    fn takes(v: &Value) -> bool {
        v.is_number()
    }
    fn parse(v: &Value, at: &At, errors: &mut Errors) -> Option<i64> {
        // JSON Schema counts 30.0 as an integer, and Python clients send it.
        let whole = v.as_i64().or_else(|| {
            let n = v.as_f64()?;
            (n.fract() == 0.0).then_some(n as i64)
        });
        match whole {
            Some(n) if (LO..=HI).contains(&n) => Some(n),
            Some(_) => out_of_range::<Self, _>(v, at, errors),
            None => wrong::<Self, _>(v, at, errors),
        }
    }
    fn json(out: &i64) -> Value {
        json!(out)
    }
}

fn range(name: &str, lo: &str, hi: &str) -> String {
    match (lo, hi) {
        ("", "") => name.into(),
        _ => format!("{name}[{lo}..{hi}]"),
    }
}

fn out_of_range<T: Arg, R>(v: &Value, at: &At, errors: &mut Errors) -> Option<R> {
    errors.add(at, || {
        bad(format!("{} の範囲外です", T::label(&mut Types::new()))).got(v)
    });
    None
}

fn wrong<T: Arg, R>(v: &Value, at: &At, errors: &mut Errors) -> Option<R> {
    errors.add(at, || expected::<T>(v));
    None
}

impl Arg for bool {
    type Out = bool;
    fn schema() -> Value {
        json!({ "type": "boolean" })
    }
    fn label(_: &mut Types) -> String {
        "bool".into()
    }
    fn takes(v: &Value) -> bool {
        v.is_boolean()
    }
    fn parse(v: &Value, at: &At, errors: &mut Errors) -> Option<bool> {
        v.as_bool().or_else(|| wrong::<Self, _>(v, at, errors))
    }
    fn json(out: &bool) -> Value {
        json!(out)
    }
}

impl Arg for String {
    type Out = String;
    fn schema() -> Value {
        json!({ "type": "string" })
    }
    fn label(_: &mut Types) -> String {
        "str".into()
    }
    fn takes(v: &Value) -> bool {
        v.is_string()
    }
    fn parse(v: &Value, at: &At, errors: &mut Errors) -> Option<String> {
        match v.as_str() {
            Some(s) => Some(s.into()),
            None => wrong::<Self, _>(v, at, errors),
        }
    }
    fn json(out: &String) -> Value {
        json!(out)
    }
}

/// A field that may be missing.
impl<T: Arg> Arg for Option<T> {
    type Out = Option<T::Out>;
    fn schema() -> Value {
        T::schema()
    }
    fn label(types: &mut Types) -> String {
        T::label(types)
    }
    fn takes(v: &Value) -> bool {
        T::takes(v)
    }
    fn parse(v: &Value, at: &At, errors: &mut Errors) -> Option<Self::Out> {
        T::parse(v, at, errors).map(Some)
    }
    fn json(out: &Self::Out) -> Value {
        out.as_ref().map_or(Value::Null, T::json)
    }
    fn absent() -> Option<Self::Out> {
        Some(None)
    }
    fn put(out: &Self::Out, name: &str, map: &mut Map<String, Value>) {
        if let Some(out) = out {
            T::put(out, name, map);
        }
    }
}

/// `null` or a value.
pub struct Nullable<T>(std::marker::PhantomData<T>);
impl<T: Arg> Arg for Nullable<T> {
    type Out = Option<T::Out>;
    fn schema() -> Value {
        json!({ "anyOf": [T::schema(), { "type": "null" }] })
    }
    fn label(types: &mut Types) -> String {
        format!("{}|null", T::label(types))
    }
    fn takes(v: &Value) -> bool {
        v.is_null() || T::takes(v)
    }
    fn parse(v: &Value, at: &At, errors: &mut Errors) -> Option<Self::Out> {
        match v {
            Value::Null => Some(None),
            _ if T::takes(v) => T::parse(v, at, errors).map(Some),
            _ => wrong::<Self, _>(v, at, errors),
        }
    }
    fn json(out: &Self::Out) -> Value {
        out.as_ref().map_or(Value::Null, T::json)
    }
}

/// From `LO` to `HI` values.
pub struct List<T, const LO: usize, const HI: usize>(std::marker::PhantomData<T>);
impl<T: Arg, const LO: usize, const HI: usize> Arg for List<T, LO, HI> {
    type Out = Vec<T::Out>;
    fn schema() -> Value {
        json!({ "type": "array", "items": T::schema(), "minItems": LO, "maxItems": HI })
    }
    fn label(types: &mut Types) -> String {
        format!("[{}]({LO}..{HI} 個)", T::label(types))
    }
    fn takes(v: &Value) -> bool {
        v.is_array()
    }
    fn parse(v: &Value, at: &At, errors: &mut Errors) -> Option<Self::Out> {
        let list = v.as_array();
        if list.is_some_and(|l| !(LO..=HI).contains(&l.len())) {
            return wrong::<Self, _>(v, at, errors);
        }
        Vec::<T>::parse(v, at, errors)
    }
    fn json(out: &Self::Out) -> Value {
        Vec::<T>::json(out)
    }
}

impl<T: Arg> Arg for Vec<T> {
    type Out = Vec<T::Out>;
    fn schema() -> Value {
        json!({ "type": "array", "items": T::schema() })
    }
    fn label(types: &mut Types) -> String {
        format!("[{}]", T::label(types))
    }
    fn takes(v: &Value) -> bool {
        v.is_array()
    }
    fn parse(v: &Value, at: &At, errors: &mut Errors) -> Option<Self::Out> {
        let Some(list) = v.as_array() else {
            return wrong::<Self, _>(v, at, errors);
        };
        // Every item is read, so that every problem is reported.
        let mut out = Some(Vec::new());
        for (i, v) in list.iter().enumerate() {
            match (T::parse(v, &At::Index(at, i), errors), &mut out) {
                (Some(item), Some(out)) => out.push(item),
                _ => out = None,
            }
        }
        out
    }
    fn json(out: &Self::Out) -> Value {
        out.iter().map(T::json).collect()
    }
}

impl<T: Arg, const N: usize> Arg for [T; N] {
    type Out = [T::Out; N];
    fn schema() -> Value {
        List::<T, N, N>::schema()
    }
    fn label(types: &mut Types) -> String {
        format!("[{}]", vec![T::label(types); N].join(","))
    }
    fn takes(v: &Value) -> bool {
        v.is_array()
    }
    fn parse(v: &Value, at: &At, errors: &mut Errors) -> Option<Self::Out> {
        if v.as_array().is_none_or(|list| list.len() != N) {
            return wrong::<Self, _>(v, at, errors);
        }
        Vec::<T>::parse(v, at, errors)?.try_into().ok()
    }
    fn json(out: &Self::Out) -> Value {
        out.iter().map(T::json).collect()
    }
}

/// A condition of its own.
pub struct Check {
    /// The same condition as a JSON Schema, or `true` if a Schema cannot express it.
    pub schema: &'static str,
    /// Values of the wrong JSON type have their own error and count as right here.
    pub holds: fn(&Value) -> bool,
    pub message: &'static str,
}
impl Check {
    fn schema(&self) -> Value {
        serde_json::from_str(self.schema).expect("the schema of a check is JSON")
    }
    #[doc(hidden)]
    pub fn add_to(&self, schema: Value) -> Value {
        json!({ "allOf": [schema, self.schema()] })
    }
    #[doc(hidden)]
    pub fn run(&self, v: &Value, at: &At, errors: &mut Errors) {
        if !(self.holds)(v) {
            errors.add(at, || bad(self.message).got(v));
        }
    }
}

/// A condition on which fields an object has.
pub enum Rule {
    /// Not both.
    Exclusive(&'static str, &'static str),
    /// At least one.
    AnyOf(&'static [&'static str]),
    /// The first field needs all the others.
    Needs(&'static str, &'static [&'static str]),
    /// While `field` is the word `is`, or is missing and `or_absent`: the `needs` are required
    /// and the `bars` are forbidden.
    When {
        field: &'static str,
        is: &'static str,
        or_absent: bool,
        needs: &'static [&'static str],
        bars: &'static [&'static str],
    },
    Check(Check),
}
/// Stops the build if a rule names a field that the object does not have.
///
/// ```compile_fail
/// mds_agent::args! {
///     /// 例
///     pub struct Typo where [mds_agent::args::Rule::Exclusive("a", "bb")] {
///         /// a
///         a: Option<bool>,
///         /// b
///         b: Option<bool>,
///     }
/// }
/// # fn main() {}
/// ```
#[doc(hidden)]
pub const fn check_names(rules: &[Rule], fields: &[&str]) {
    const fn same(a: &[u8], b: &[u8]) -> bool {
        match (a, b) {
            ([], []) => true,
            ([x, a @ ..], [y, b @ ..]) => *x == *y && same(a, b),
            _ => false,
        }
    }
    const fn known(names: &[&str], fields: &[&str]) {
        if let [name, names @ ..] = names {
            let mut i = 0;
            while i < fields.len() && !same(name.as_bytes(), fields[i].as_bytes()) {
                i += 1;
            }
            assert!(i < fields.len(), "a rule names an unknown field");
            known(names, fields);
        }
    }
    if let [rule, rules @ ..] = rules {
        match rule {
            Rule::Exclusive(a, b) => known(&[*a, *b], fields),
            Rule::AnyOf(names) => known(names, fields),
            Rule::Needs(field, others) => {
                known(&[*field], fields);
                known(others, fields);
            }
            Rule::When {
                field, needs, bars, ..
            } => {
                known(&[*field], fields);
                known(needs, fields);
                known(bars, fields);
            }
            Rule::Check(_) => {}
        }
        check_names(rules, fields);
    }
}
impl Rule {
    fn schema(&self) -> Value {
        let has = |f: &&str| json!({ "required": [f] });
        match self {
            Rule::Exclusive(a, b) => json!({ "not": { "required": [a, b] } }),
            Rule::AnyOf(fields) => json!({ "anyOf": fields.iter().map(has).collect::<Vec<_>>() }),
            Rule::Needs(field, others) => json!({ "dependentRequired": { *field: others } }),
            Rule::When {
                field,
                is,
                or_absent,
                needs,
                bars,
            } => {
                let mut when = json!({ "properties": { *field: { "const": is } } });
                if !or_absent {
                    when["required"] = json!([field]);
                }
                let mut then = json!({ "required": needs });
                if !bars.is_empty() {
                    then["not"] = json!({ "anyOf": bars.iter().map(has).collect::<Vec<_>>() });
                }
                json!({ "if": when, "then": then })
            }
            Rule::Check(check) => check.schema(),
        }
    }
    fn run(&self, v: &Value, at: &At, errors: &mut Errors) {
        let has = |f: &str| v.get(f).is_some();
        let mut fail = |f: &str, message: String| errors.add(&At::Key(at, f), || bad(message));
        match self {
            Rule::Exclusive(a, b) => {
                if has(a) && has(b) {
                    fail(b, format!("{a} と同時に渡せません"));
                }
            }
            Rule::AnyOf(fields) => {
                if !fields.iter().any(|f| has(f)) {
                    let message = format!("{} のどれかが必要です", fields.join("、"));
                    errors.add(at, || bad(message));
                }
            }
            Rule::Needs(field, others) => {
                if has(field) {
                    for f in others.iter().filter(|f| !has(f)) {
                        fail(f, format!("{field} を渡すときは必要です"));
                    }
                }
            }
            Rule::When {
                field,
                is,
                or_absent,
                needs,
                bars,
            } => {
                if v.get(field).map_or(*or_absent, |v| v == is) {
                    for f in needs.iter().filter(|f| !has(f)) {
                        fail(f, format!("{field} が {is} のときは必要です"));
                    }
                    for f in bars.iter().filter(|f| has(f)) {
                        fail(f, format!("{field} が {is} のときは渡せません"));
                    }
                }
            }
            Rule::Check(check) => check.run(v, at, errors),
        }
    }
}

/// One field of an object, for its Schema and its form.
#[doc(hidden)]
pub struct Field {
    pub name: &'static str,
    pub doc: &'static str,
    pub schema: fn() -> Value,
    pub label: fn(&mut Types) -> String,
    pub reads: fn(&Value) -> bool,
    pub default: Option<fn() -> Value>,
    pub required: bool,
}
impl Field {
    pub fn of<T: Arg>(
        name: &'static str,
        doc: &'static str,
        default: Option<fn() -> Value>,
    ) -> Self {
        let reads = |v: &Value| {
            let mut errors = Errors::default();
            T::parse(v, &At::Root, &mut errors);
            errors.total() == 0
        };
        Self {
            name,
            doc,
            schema: T::schema,
            label: T::label,
            reads,
            default,
            required: default.is_none() && T::absent().is_none(),
        }
    }
}

/// The name of a field without the `r#` of a Rust keyword.
#[doc(hidden)]
pub const fn bare(name: &'static str) -> &'static str {
    match name.as_bytes() {
        [b'r', b'#', ..] => name.split_at(2).1,
        _ => name,
    }
}

/// Panics if a default, or the word that a rule waits for, is not a value of its field. Nobody
/// but the author of the declaration can cause that, and every test of a Schema comes here.
#[doc(hidden)]
pub fn object_schema(about: &str, fields: &[Field], rules: &[Rule]) -> Value {
    let mut properties = Map::new();
    for f in fields {
        let mut schema = (f.schema)();
        // The type may have a description too: what the value means comes before how to write it.
        let own = schema["description"].as_str().map(|own| format!("。{own}"));
        schema["description"] = format!("{}{}", f.doc.trim(), own.unwrap_or_default()).into();
        if let Some(default) = f.default {
            let default = default();
            assert!((f.reads)(&default), "{} cannot be {default}", f.name);
            schema["default"] = default;
        }
        properties.insert(f.name.into(), schema);
    }
    for rule in rules {
        if let Rule::When { field, is, .. } = rule {
            let reads = |f: &Field| f.name == *field && (f.reads)(&json!(is));
            assert!(fields.iter().any(reads), "{field} cannot be {is}");
        }
    }
    let required: Vec<_> = fields
        .iter()
        .filter(|f| f.required)
        .map(|f| f.name)
        .collect();
    let mut out = json!({ "type": "object", "description": about.trim(), "properties": properties,
        "required": required, "additionalProperties": false });
    if !rules.is_empty() {
        out["allOf"] = rules.iter().map(Rule::schema).collect();
    }
    out
}

/// A written default could break a rule that the missing field does not, such as `from` next to
/// `frames`.
#[doc(hidden)]
pub fn drop_defaults(map: &mut Map<String, Value>, fields: &[Field]) {
    for (f, default) in fields.iter().filter_map(|f| Some((f, f.default?))) {
        if map.get(f.name).is_some_and(|v| same(v, &default())) {
            map.remove(f.name);
        }
    }
}

/// Equal as JSON Schema sees it: 1 is 1.0.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b))
        }
        _ => a == b,
    }
}

#[doc(hidden)]
pub fn object_form(fields: &[Field], types: &mut Types) -> String {
    let forms: Vec<_> = fields
        .iter()
        .map(|f| {
            let default = f.default.map(|v| format!("={}", plain(&v())));
            format!(
                "{}{}:{}{}",
                f.name,
                if f.required { "" } else { "?" },
                (f.label)(types),
                default.unwrap_or_default()
            )
        })
        .collect();
    format!("{{{}}}", forms.join(", "))
}

/// A default as the forms write it: words without quotes.
fn plain(v: &Value) -> String {
    match v {
        Value::String(s) if s.bytes().all(|b| b.is_ascii_lowercase() || b == b'_') => s.clone(),
        Value::Array(list) => format!("[{}]", list.iter().map(plain).collect::<Vec<_>>().join(",")),
        _ => v.to_string(),
    }
}

/// The object of a declaration; reports each field that is not in `known`.
#[doc(hidden)]
pub fn object<'v, T: Arg>(
    v: &'v Value,
    at: &At,
    known: &[&str],
    errors: &mut Errors,
) -> Option<&'v Map<String, Value>> {
    let Some(map) = v.as_object() else {
        return wrong::<T, _>(v, at, errors);
    };
    for key in map.keys().filter(|k| !known.contains(&k.as_str())) {
        errors.add(&At::Key(at, key), || {
            match near(key, known.iter().copied()) {
                Some(k) => {
                    bad(format!("知らない項目です。{k} の間違いではありませんか")).candidates([k])
                }
                None if known.is_empty() => bad("知らない項目です。ここに書ける項目はありません"),
                None => bad("知らない項目です。使える項目は candidates にあります")
                    .candidates(known.to_vec()),
            }
        });
    }
    Some(map)
}

#[doc(hidden)]
pub fn member<T: Arg>(
    map: &Map<String, Value>,
    name: &str,
    default: Option<fn() -> Value>,
    at: &At,
    errors: &mut Errors,
) -> Option<T::Out> {
    let at = At::Key(at, name);
    match (map.get(name), default) {
        (Some(v), _) => T::parse(v, &at, errors),
        (None, Some(default)) => T::parse(&default(), &at, errors),
        (None, None) => T::absent().or_else(|| missing(&at, errors)),
    }
}

pub(crate) fn missing<R>(at: &At, errors: &mut Errors) -> Option<R> {
    errors.add(at, || bad("必須の項目がありません"));
    None
}

#[doc(hidden)]
pub fn check(rules: &[Rule], v: &Value, at: &At, errors: &mut Errors) {
    for rule in rules {
        rule.run(v, at, errors);
    }
}

/// The label of a named type.
#[doc(hidden)]
pub fn named<T: Arg>(name: &'static str, about: &str, types: &mut Types) -> String {
    if cfg!(debug_assertions) || !types.contains_key(name) {
        let form = format!("{} — {}", T::define(types), about.trim());
        let old = types.insert(name, form.clone());
        assert!(
            old.is_none_or(|old| old == form),
            "two types are called {name}"
        );
    }
    name.into()
}

/// The name in `known` that `text` most likely stands for.
pub(crate) fn near<'k>(text: &str, known: impl Iterator<Item = &'k str>) -> Option<&'k str> {
    let close = |k: &str| {
        let (short, long) = (text.len().min(k.len()), text.len().max(k.len()));
        if long > 64 {
            return None;
        }
        let distance = distance(text, k);
        let starts = short >= 3 && (text.starts_with(k) || k.starts_with(text));
        (starts || is_typo(text, k)).then_some(distance)
    };
    let found = known.filter_map(|k| Some((close(k)?, k)));
    found.min_by_key(|(distance, _)| *distance).map(|(_, k)| k)
}

fn is_typo(text: &str, word: &str) -> bool {
    distance(text, word) <= text.len().max(word.len()) / 3
}

/// Levenshtein distance in bytes.
fn distance(a: &str, b: &str) -> usize {
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.bytes().enumerate() {
        let mut corner = std::mem::replace(&mut row[0], i + 1);
        for (j, y) in b.bytes().enumerate() {
            let cost = (corner + usize::from(x != y))
                .min(row[j] + 1)
                .min(row[j + 1] + 1);
            corner = std::mem::replace(&mut row[j + 1], cost);
        }
    }
    row[b.len()]
}

/// Keeps the reading of a wrong value that has the fewest problems, and among equals the one
/// that can name what was meant.
pub(crate) fn closer(best: &mut Option<Errors>, tried: Errors) {
    let rank = |e: &Errors| {
        let hints = e.list().iter().filter(|e| e.candidates.len() == 1).count();
        (e.total(), std::cmp::Reverse(hints))
    };
    if best.as_ref().is_none_or(|b| rank(&tried) < rank(b)) {
        *best = Some(tried);
    }
}

/// Reads a value as one alternative of a choice, on its own list of errors.
#[doc(hidden)]
pub fn attempt<T: Arg>(
    v: &Value,
    at: &At,
    errors: &Errors,
    best: &mut Option<Errors>,
) -> Option<T::Out> {
    if !T::takes(v) {
        return None;
    }
    let mut tried = errors.branch();
    let out = T::parse(v, at, &mut tried);
    if tried.total() == 0 {
        return out;
    }
    closer(best, tried);
    None
}

/// A value that a choice lists by itself.
#[doc(hidden)]
#[derive(Clone, Copy)]
pub enum Word {
    Text(&'static str),
    Number(i64),
}
impl From<&'static str> for Word {
    fn from(text: &'static str) -> Self {
        Word::Text(text)
    }
}
impl From<i64> for Word {
    fn from(n: i64) -> Self {
        Word::Number(n)
    }
}
impl std::fmt::Display for Word {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Word::Text(text) => f.write_str(text),
            Word::Number(n) => n.fmt(f),
        }
    }
}
impl Word {
    pub fn json(self) -> Value {
        match self {
            Word::Text(text) => text.into(),
            Word::Number(n) => n.into(),
        }
    }
    pub fn is(self, v: &Value) -> bool {
        match self {
            Word::Text(text) => v == text,
            Word::Number(n) => v.as_f64() == Some(n as f64),
        }
    }
    pub fn takes(self, v: &Value) -> bool {
        match self {
            Word::Text(_) => v.is_string(),
            Word::Number(_) => v.is_number(),
        }
    }
    fn text(self) -> Option<&'static str> {
        match self {
            Word::Text(text) => Some(text),
            Word::Number(_) => None,
        }
    }
}

/// The error of a value that is no alternative of the choice `T`.
#[doc(hidden)]
pub fn no_choice<T: Arg, R>(
    words: &[Word],
    best: Option<Errors>,
    v: &Value,
    at: &At,
    errors: &mut Errors,
) -> Option<R> {
    // An alternative that takes any text knows more about a text that only starts like a word:
    // `current.pmm` is a path that is not absolute, not the word `current`.
    let word = v.as_str().and_then(|s| {
        near(s, words.iter().filter_map(|w| w.text())).filter(|w| best.is_none() || is_typo(s, w))
    });
    match (word, best) {
        (Some(word), _) => errors.add(at, || {
            bad(format!("知らない値です。{word} の間違いではありませんか"))
                .got(v)
                .candidates([word])
        }),
        (None, Some(best)) => errors.absorb(best),
        (None, None) => errors.add(at, || {
            let quoted =
                |w: &&Word| w.text().is_none() && v.as_str() == Some(w.to_string().as_str());
            if let Some(n) = words.iter().find(quoted) {
                return bad(format!("文字列ではなく数値の {n} が必要です")).got(v);
            }
            let e = bad(format!(
                "次のどれかが必要です: {}",
                T::define(&mut Types::new())
            ));
            e.got(v).candidates(words.iter().map(Word::to_string))
        }),
    }
    None
}

#[doc(hidden)]
pub fn choice_schema(words: &[Word], about: &str, mut alternatives: Vec<Value>) -> Value {
    let mut listed = json!({ "enum": words.iter().map(|w| w.json()).collect::<Vec<_>>() });
    if words.iter().all(|w| w.text().is_some()) {
        listed["type"] = "string".into();
    }
    let mut out = match (words, alternatives.is_empty()) {
        (_, true) => listed,
        ([], _) => json!({ "anyOf": alternatives }),
        _ => {
            alternatives.insert(0, listed);
            json!({ "anyOf": alternatives })
        }
    };
    if !about.trim().is_empty() {
        out["description"] = about.trim().into();
    }
    out
}

/// Declares arguments. The doc comments become the descriptions that a caller reads.
///
/// ```
/// use mds_agent::{args, args::{Int, Rule}, spec::{Frame, Vec3}};
/// args! {
///     /// どの軸か
///     pub enum Axis { "x" => X, "y" => Y, }
///     /// 1 秒あたりの回数。数値の選択肢は引用符なしで渡す
///     pub enum Rate { 30 => Half, 60 => Full, "unlimited" => Unlimited, }
///     /// 向き
///     pub type Direction = Vec3;
///     /// 軸か向き
///     pub enum Around { "camera" => Camera, _ => Axis(Axis), _ => Direction(Direction), }
///     /// 回す
///     pub struct Turn where [Rule::Exclusive("frame", "from")] {
///         /// 回す軸
///         around: Around,
///         /// 度
///         angle_deg: Int<-180, 180> = 90,
///         /// 登録するフレーム
///         frame: Option<Frame>,
///         /// 始めのフレーム
///         from: Option<Frame>,
///     }
/// }
/// # fn main() {}
/// ```
#[macro_export]
macro_rules! args {
    () => {};

    ($(#[doc = $about:literal])+ pub struct $name:ident $(where [$($rule:expr),+ $(,)?])? {
        $($(#[doc = $doc:literal])+ $f:ident: $t:ty $(= $default:expr)?,)*
    } $($rest:tt)*) => {
        $(#[doc = $about])+
        #[derive(Clone, Debug, PartialEq)]
        pub struct $name { $($(#[doc = $doc])+ pub $f: <$t as $crate::args::Arg>::Out,)* }
        impl $name {
            const RULES: &'static [$crate::args::Rule] = &[$($($rule),+)?];
            fn fields() -> Vec<$crate::args::Field> {
                vec![$($crate::args::Field::of::<$t>(
                    $crate::args::bare(stringify!($f)),
                    concat!($($doc),+),
                    None$(.or(Some(|| $crate::args::serde_json::json!($default))))?,
                )),*]
            }
        }
        const _: () =
            $crate::args::check_names($name::RULES, &[$($crate::args::bare(stringify!($f))),*]);
        impl $crate::args::Arg for $name {
            type Out = Self;
            fn schema() -> $crate::args::serde_json::Value {
                $crate::args::object_schema(concat!($($about),+), &Self::fields(), Self::RULES)
            }
            fn label(types: &mut $crate::args::Types) -> String {
                $crate::args::named::<Self>(stringify!($name), concat!($($about),+), types)
            }
            fn define(types: &mut $crate::args::Types) -> String {
                $crate::args::object_form(&Self::fields(), types)
            }
            fn takes(v: &$crate::args::serde_json::Value) -> bool {
                v.is_object()
            }
            fn parse(
                v: &$crate::args::serde_json::Value,
                at: &$crate::error::At,
                errors: &mut $crate::error::Errors,
            ) -> Option<Self> {
                let known = [$($crate::args::bare(stringify!($f))),*];
                let map = $crate::args::object::<Self>(v, at, &known, errors)?;
                $(let $f = $crate::args::member::<$t>(
                    map,
                    $crate::args::bare(stringify!($f)),
                    None$(.or(Some(|| $crate::args::serde_json::json!($default))))?,
                    at,
                    errors,
                );)*
                $crate::args::check(Self::RULES, v, at, errors);
                Some(Self { $($f: $f?,)* })
            }
            fn json(out: &Self) -> $crate::args::serde_json::Value {
                let mut map = $crate::args::serde_json::Map::new();
                $(<$t as $crate::args::Arg>::put(
                    &out.$f,
                    $crate::args::bare(stringify!($f)),
                    &mut map,
                );)*
                $crate::args::drop_defaults(&mut map, &Self::fields());
                map.into()
            }
        }
        $crate::args! { $($rest)* }
    };

    // Words only: written out wherever they are used.
    ($(#[doc = $about:literal])+ pub enum $name:ident {
        $($text:literal => $word:ident,)+
    } $($rest:tt)*) => {
        $(#[doc = $about])+
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $name { $($word,)+ }
        $crate::args! { @choice $name ($($about)+) ($($text => $word,)+) () }
        $crate::args! { $($rest)* }
    };
    ($(#[doc = $about:literal])+ pub enum $name:ident {
        $($text:literal => $word:ident,)*
        $(_ => $case:ident($t:ty),)+
    } $($rest:tt)*) => {
        $(#[doc = $about])+
        #[derive(Clone, Debug, PartialEq)]
        pub enum $name { $($word,)* $($case(<$t as $crate::args::Arg>::Out),)+ }
        $crate::args! { @choice $name ($($about)+) ($($text => $word,)*) ($($case($t),)+) }
        $crate::args! { $($rest)* }
    };
    (@choice $name:ident ($($about:literal)+) ($($text:literal => $word:ident,)*) ($($case:ident($t:ty),)*)) => {
        impl $crate::args::Arg for $name {
            type Out = Self;
            fn schema() -> $crate::args::serde_json::Value {
                $crate::args::choice_schema(
                    &[$($crate::args::Word::from($text)),*],
                    concat!($($about),+),
                    vec![$(<$t as $crate::args::Arg>::schema()),*],
                )
            }
            fn label(types: &mut $crate::args::Types) -> String {
                const CASES: &[&str] = &[$(stringify!($case)),*];
                if CASES.is_empty() {
                    return Self::define(types);
                }
                $crate::args::named::<Self>(stringify!($name), concat!($($about),+), types)
            }
            #[allow(unused_variables)]
            fn define(types: &mut $crate::args::Types) -> String {
                let forms: Vec<String> =
                    vec![$($text.to_string(),)* $(<$t as $crate::args::Arg>::label(types),)*];
                forms.join("|")
            }
            fn takes(v: &$crate::args::serde_json::Value) -> bool {
                false $(|| $crate::args::Word::from($text).takes(v))*
                    $(|| <$t as $crate::args::Arg>::takes(v))*
            }
            #[allow(unused_mut)]
            fn parse(
                v: &$crate::args::serde_json::Value,
                at: &$crate::error::At,
                errors: &mut $crate::error::Errors,
            ) -> Option<Self> {
                $(if $crate::args::Word::from($text).is(v) {
                    return Some(Self::$word);
                })*
                let mut best = None;
                $(if let Some(out) = $crate::args::attempt::<$t>(v, at, errors, &mut best) {
                    return Some(Self::$case(out));
                })*
                $crate::args::no_choice::<Self, _>(
                    &[$($crate::args::Word::from($text)),*],
                    best,
                    v,
                    at,
                    errors,
                )
            }
            fn json(out: &Self) -> $crate::args::serde_json::Value {
                match out {
                    $(Self::$word => $crate::args::Word::from($text).json(),)*
                    $(Self::$case(out) => <$t as $crate::args::Arg>::json(out),)*
                }
            }
        }
    };

    ($(#[doc = $about:literal])+ pub type $name:ident = $t:ty $(where $check:expr)?; $($rest:tt)*) => {
        $(#[doc = $about])+
        pub struct $name;
        impl $crate::args::Arg for $name {
            type Out = <$t as $crate::args::Arg>::Out;
            fn schema() -> $crate::args::serde_json::Value {
                let schema = <$t as $crate::args::Arg>::schema();
                $(let schema = $crate::args::Check::add_to(&$check, schema);)?
                let mut schema = schema;
                schema["description"] = concat!($($about),+).trim().into();
                schema
            }
            fn label(types: &mut $crate::args::Types) -> String {
                $crate::args::named::<Self>(stringify!($name), concat!($($about),+), types)
            }
            fn define(types: &mut $crate::args::Types) -> String {
                <$t as $crate::args::Arg>::define(types)
            }
            fn takes(v: &$crate::args::serde_json::Value) -> bool {
                <$t as $crate::args::Arg>::takes(v)
            }
            fn parse(
                v: &$crate::args::serde_json::Value,
                at: &$crate::error::At,
                errors: &mut $crate::error::Errors,
            ) -> Option<Self::Out> {
                let out = <$t as $crate::args::Arg>::parse(v, at, errors)?;
                $($crate::args::Check::run(&$check, v, at, errors);)?
                Some(out)
            }
            fn json(out: &Self::Out) -> $crate::args::serde_json::Value {
                <$t as $crate::args::Arg>::json(out)
            }
        }
        $crate::args! { $($rest)* }
    };
}
