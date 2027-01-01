// Legacy interpolation for a Draw=Buffer quad when four actual vertex-shader
// results prove that its first varying is a rectangular, axis-aligned mapping.
use crate::shader::Shader;

struct Arg<'a> {
    location: u32,
    name: &'a str,
    ty: &'a str,
}

struct Entry<'a> {
    prefix: &'a str,
    args: &'a str,
    result: &'a str,
    tail: &'a str,
}

fn entry<'a>(wgsl: &'a str, stage: &str, name: &str) -> Option<Entry<'a>> {
    let (prefix, rest) = wgsl.split_once(stage)?;
    let header = rest
        .trim_start()
        .strip_prefix("fn ")?
        .strip_prefix(name)?
        .strip_prefix('(')?;
    let (args, rest) = header.split_once(") -> ")?;
    let (result, tail) = rest.split_once('{')?;
    Some(Entry {
        prefix,
        args,
        result: result.trim(),
        tail,
    })
}

fn arguments(list: &str) -> Option<Vec<Arg<'_>>> {
    list.split(',')
        .map(|arg| {
            let (loc, declaration) = arg.trim().strip_prefix("@location(")?.split_once(')')?;
            let (name, ty) = declaration.trim().split_once(':')?;
            // Extra attributes or built-ins belong to a different entry shape.
            if !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
                return None;
            }
            Some(Arg {
                location: loc.parse().ok()?,
                name,
                ty: ty.trim(),
            })
        })
        .collect()
}

fn plain_args(args: &[Arg<'_>]) -> String {
    args.iter()
        .map(|a| format!("{}: {}", a.name, a.ty))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Only the compound filter and the scalar phase path need this interpolation
/// adjustment. A direct texture read keeps its existing texel boundary.
pub(super) fn compound_fragment(source: &str) -> bool {
    let Ok(module) = naga::front::wgsl::parse_str(source) else {
        return false;
    };
    let functions = module
        .entry_points
        .iter()
        .map(|entry| &entry.function)
        .chain(module.functions.iter().map(|(_, function)| function));
    let mut sampled = false;
    for (_, expression) in functions.flat_map(|function| function.expressions.iter()) {
        match expression {
            naga::Expression::Math {
                fun: naga::MathFunction::Sin,
                ..
            } => return true,
            naga::Expression::ImageSample { .. } if sampled => return true,
            naga::Expression::ImageSample { .. } => sampled = true,
            _ => {}
        }
    }
    false
}

pub fn pair(vs: &Shader, ps: &Shader, frag: &str) -> Option<(String, String)> {
    if vs
        .outputs
        .iter()
        .chain(&ps.inputs)
        .any(|value| value.location >= 14)
    {
        return None;
    }
    let ve = entry(&vs.wgsl, "@vertex", &vs.entry)?;
    let fragment = scalar_sine(frag);
    let pe = entry(&fragment, "@fragment", &ps.entry)?;
    let va = arguments(ve.args)?;
    let pa = arguments(pe.args)?;
    if va.len() != 2
        || !va.iter().all(|a| a.ty == "vec4<f32>")
        || !pa.iter().any(|a| a.location == 0 && a.ty == "vec4<f32>")
    {
        return None;
    }
    let (pos, uv) = match (
        vs.input_semantics.get(&va[0].location)?,
        vs.input_semantics.get(&va[1].location)?,
    ) {
        ((a, 0), (b, 0)) if a == "position" && b == "texcoord" => (va[0].name, va[1].name),
        _ => return None,
    };
    let (_, structure) = ve.prefix.split_once(&format!("struct {} {{", ve.result))?;
    let (fields, _) = structure.split_once('}')?;
    let mut members = Vec::new();
    let mut position = None;
    let mut texture = None;
    for line in fields.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (kind, member) = line.rsplit_once(" ")?;
        let name = kind.split_whitespace().last()?.strip_suffix(':')?;
        if kind.starts_with("@builtin(position)") {
            position = Some(name);
        }
        if kind.starts_with("@location(0)") && member == "vec4<f32>," {
            texture = Some(name);
        }
        members.push(format!("vertex.{name}"));
    }
    let position = position?;
    let texture = texture?;
    if !ve.tail.contains(" = clip_offset;") {
        return None;
    }
    let original = ve
        .tail
        .replace(" = clip_offset;", " = vec4<f32>(clip_offset.xy, 0.0, 0.0);");
    let mut reset = String::new();
    for line in ve
        .prefix
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("var<private> "))
    {
        let (name, declaration) = line.strip_prefix("var<private> ")?.split_once(':')?;
        let declaration = declaration.trim_end_matches(';').trim();
        let value = if let Some((_, initializer)) = declaration.split_once('=') {
            initializer.trim().to_owned()
        } else {
            format!("{declaration}()")
        };
        reset.push_str(&format!("    {name} = {value};\n"));
    }
    let math = concat!(
        include_str!("../shader/f32_accumulate.wgsl"),
        include_str!("../shader/affine_buffer_exact.wgsl")
    );
    let vv = format!(
        r#"{prefix}
fn mds_evaluate_vertex({declarations}) -> {output} {{
{reset}
{original}
{math}
struct MdsAffineOut {{
{fields}
    @location(14) @interpolate(flat) mds_plane: vec4<f32>,
    @location(15) @interpolate(flat) mds_state: vec4<f32>,
}}
@vertex fn {vs_entry}({vs_args}) -> MdsAffineOut {{
    var plane = vec4<f32>(0.0);
    var state = vec4<f32>(0.0);
    if clip_offset.z >= 0.0 {{
        let inv = vec2<f32>(clip_offset.x, -clip_offset.y);
        let size = round(1.0 / inv);
        let left = -1.0 - 2.0 * inv.x;
        let top = 1.0 + 2.0 * inv.y;
        let q00 = vec4<f32>(left, top, {pos}.zw);
        let q10 = vec4<f32>(1.0, top, {pos}.zw);
        let q01 = vec4<f32>(left, -1.0, {pos}.zw);
        let q11 = vec4<f32>(1.0, -1.0, {pos}.zw);
        let lo = -inv;
        let v00 = mds_evaluate_vertex(q00, vec4<f32>(lo, {uv}.zw));
        let v10 = mds_evaluate_vertex(q10, vec4<f32>(1.0, lo.y, {uv}.zw));
        let v01 = mds_evaluate_vertex(q01, vec4<f32>(lo.x, 1.0, {uv}.zw));
        let v11 = mds_evaluate_vertex(q11, vec4<f32>(1.0, 1.0, {uv}.zw));
        let shift = vec4<f32>(clip_offset.xy, 0.0, 0.0);
        let same_quad = all(v00.{position} == q00 + shift) && all(v10.{position} == q10 + shift)
                     && all(v01.{position} == q01 + shift) && all(v11.{position} == q11 + shift);
        let rectangular =
            all(vec2<f32>(v00.{texture}.x, v00.{texture}.y) == vec2<f32>(v01.{texture}.x, v10.{texture}.y))
            && all(vec2<f32>(v11.{texture}.x, v11.{texture}.y) == vec2<f32>(v10.{texture}.x, v01.{texture}.y));
        if same_quad && rectangular {{
            let start = v00.{texture}.xy;
            let end = v11.{texture}.xy;
            plane = vec4<f32>(start, mds_slope(start.x,end.x,size.x), mds_slope(start.y,end.y,size.y));
            state = vec4<f32>(clip_offset.zw, 1.0, 0.0);
        }}
    }}
    let vertex = mds_evaluate_vertex({pos}, {uv});
    return MdsAffineOut({members}, plane, state);
}}
"#,
        prefix = ve.prefix,
        declarations = plain_args(&va),
        output = ve.result,
        vs_entry = vs.entry,
        vs_args = ve.args,
        members = members.join(", ")
    );
    let call = pa
        .iter()
        .map(|arg| {
            if arg.location == 0 {
                "mds_uv"
            } else {
                arg.name
            }
        })
        .collect::<Vec<_>>()
        .join(", ");
    let name = pa.iter().find(|a| a.location == 0)?.name;
    let ff = format!(
        r#"{prefix}
fn mds_evaluate_fragment({declarations}) -> {inner_output} {{
{original}
{math}
@fragment fn {fragment}({args}, @builtin(position) mds_pixel: vec4<f32>,
    @location(14) @interpolate(flat) mds_plane: vec4<f32>,
    @location(15) @interpolate(flat) mds_state: vec4<f32>) -> {output} {{
    var mds_uv = {name};
    if mds_state.z == 1.0 {{
        let xy = floor(mds_pixel.xy - mds_state.xy);
        mds_uv = vec4<f32>(mds_eval_plane(xy.x,mds_plane.x,mds_plane.z),
            mds_eval_plane(xy.y,mds_plane.y,mds_plane.w), {name}.zw);
    }}
    return mds_evaluate_fragment({call});
}}
"#,
        prefix = pe.prefix,
        declarations = plain_args(&pa),
        output = pe.result,
        inner_output = pe
            .result
            .strip_prefix('@')
            .map_or(Some(pe.result), |result| result
                .split_once(')')
                .map(|(_, ty)| ty.trim()))?,
        original = pe.tail,
        fragment = ps.entry,
        args = pe.args
    );
    Some((vv, ff))
}

// A legacy SINCOS instruction consumes one scalar. Any accumulated scalar
// argument emitted in that expression must be rounded only once. Do not
// rewrite unrelated vector FMA instructions or calls with another identifier.
fn scalar_sine(wgsl: &str) -> String {
    let mut result = String::new();
    let mut cursor = 0;
    for (position, _) in wgsl.match_indices("sin(") {
        if position < cursor
            || position > 0
                && (wgsl.as_bytes()[position - 1].is_ascii_alphanumeric()
                    || wgsl.as_bytes()[position - 1] == b'_')
        {
            continue;
        }
        let argument = position + 4;
        let mut depth = 1;
        let Some(end) = wgsl.as_bytes()[argument..].iter().position(|byte| {
            if *byte == b'(' {
                depth += 1;
            } else if *byte == b')' {
                depth -= 1;
            }
            depth == 0
        }) else {
            break;
        };
        let end = argument + end;
        result.push_str(&wgsl[cursor..position]);
        result.push_str("mds_q37_sin(");
        result.push_str(&wgsl[argument..end].replace("fma(", "mds_exact_rne("));
        result.push(')');
        cursor = end + 1;
    }
    if cursor == 0 {
        return wgsl.to_owned();
    }
    result.push_str(&wgsl[cursor..]);
    result.push_str(include_str!("../shader/q37_sine.wgsl"));
    result
}

#[cfg(test)]
mod tests {
    use super::compound_fragment;

    #[test]
    fn direct_texture_reads_keep_the_existing_buffer_interpolation() {
        let parse = |body: &str| {
            compound_fragment(&format!(
                "@group(0) @binding(0) var src_tex: texture_2d<f32>;
                 @group(0) @binding(1) var src_sampler: sampler;
                 @fragment fn probe_fragment(@location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {{
                     {body}
                 }}"
            ))
        };
        assert!(!parse("return textureSample(src_tex, src_sampler, uv);"));
        assert!(parse(
            "return textureSample(src_tex, src_sampler, uv) + textureSample(src_tex, src_sampler, uv.yx);"
        ));
        assert!(parse("return vec4<f32>(sin(uv.x));"));
    }
}
