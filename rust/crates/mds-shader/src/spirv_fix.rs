//! SPIR-V fixes applied between vkd3d-shader and naga.

use rspirv::binary::Assemble;
use rspirv::dr::{self, Operand};
use rspirv::spirv::{BuiltIn, Decoration, GlslStd450Op as Glsl, Op};

/// Turns SPIR-V bytes into words. Fails when the length is not a multiple of four.
pub fn words(bytes: &[u8]) -> Result<Vec<u32>, String> {
    if !bytes.len().is_multiple_of(4) {
        return Err(format!(
            "SPIR-V of {} bytes is not whole words",
            bytes.len()
        ));
    }
    Ok(bytes
        .chunks_exact(4)
        .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect())
}

fn is_id(op: Option<&Operand>, id: u32) -> bool {
    matches!(op, Some(Operand::IdRef(x)) if *x == id)
}

/// Removes the `PointSize` output that vkd3d-shader adds to every vertex shader: its
/// `OpDecorate ... BuiltIn PointSize`, `OpName`, `OpVariable`, every `OpStore` to it, and its
/// entry in the `OpEntryPoint` interface. naga's WGSL and HLSL writers reject the output.
///
/// Returns the module and whether it held a `PointSize` output.
pub fn strip_point_size(words: &[u32]) -> Result<(Vec<u32>, bool), String> {
    prepare(words, false, false)
}

// D3D9 の rsq は入力の絶対値を使う。sqrt も rsq と rcp に展開される。
// HLSL の定数式エラーを維持するため、コンパイル後の命令だけを補正する。
fn legacy_sqrt(m: &mut dr::Module) -> Result<bool, String> {
    let Some(set) = m
        .ext_inst_imports
        .iter()
        .find_map(|i| match i.operands.first() {
            Some(Operand::LiteralString(name)) if name == "GLSL.std.450" => i.result_id,
            _ => None,
        })
    else {
        return Ok(false);
    };
    let bound = &mut m.header.as_mut().ok_or("missing SPIR-V header")?.bound;
    let first = *bound;
    for block in m.functions.iter_mut().flat_map(|f| &mut f.blocks) {
        let mut out = Vec::with_capacity(block.instructions.len());
        for mut i in block.instructions.drain(..) {
            let sqrt = i.class.opcode == Op::ExtInst
                && matches!(
                    i.operands.as_slice(),
                    [Operand::IdRef(id), Operand::LiteralExtInstInteger(op), Operand::IdRef(_)]
                        if *id == set && matches!(Glsl::from_u32(*op), Some(Glsl::InverseSqrt | Glsl::Sqrt))
                );
            if sqrt {
                let mut abs = i.clone();
                abs.result_id = Some(*bound);
                abs.operands[1] = Operand::LiteralExtInstInteger(Glsl::FAbs as u32);
                out.push(abs);
                i.operands[2] = Operand::IdRef(*bound);
                *bound = bound.checked_add(1).ok_or("SPIR-V id overflow")?;
            }
            out.push(i);
        }
        block.instructions = out;
    }
    Ok(*bound != first)
}

// The two-component dot of the legacy profile rounds the first product
// before accumulating the second. Other vector widths keep their lowering.
fn legacy_dot2(module: &mut dr::Module) -> Result<bool, String> {
    use std::collections::{HashMap, HashSet};
    let Some(set) = module
        .ext_inst_imports
        .iter()
        .find_map(|inst| match inst.operands.first() {
            Some(Operand::LiteralString(name)) if name == "GLSL.std.450" => inst.result_id,
            _ => None,
        })
    else {
        return Ok(false);
    };
    let pairs: HashSet<_> = module
        .types_global_values
        .iter()
        .filter_map(|inst| {
            let [Operand::IdRef(scalar), Operand::LiteralBit32(2)] = inst.operands.as_slice()
            else {
                return None;
            };
            (inst.class.opcode == Op::TypeVector).then_some((inst.result_id?, *scalar))
        })
        .collect();
    let types: HashMap<_, _> = module
        .all_inst_iter()
        .filter_map(|inst| Some((inst.result_id?, inst.result_type?)))
        .collect();
    let bound = &mut module.header.as_mut().ok_or("missing SPIR-V header")?.bound;
    let first = *bound;
    for block in module.functions.iter_mut().flat_map(|f| &mut f.blocks) {
        let mut out = Vec::with_capacity(block.instructions.len());
        for mut inst in block.instructions.drain(..) {
            let (scalar, a, b) = match (
                inst.class.opcode,
                inst.result_type,
                inst.operands.as_slice(),
            ) {
                (Op::Dot, Some(scalar), [Operand::IdRef(a), Operand::IdRef(b)])
                    if types
                        .get(a)
                        .is_some_and(|&ty| pairs.contains(&(ty, scalar)))
                        && types
                            .get(b)
                            .is_some_and(|&ty| pairs.contains(&(ty, scalar))) =>
                {
                    (scalar, *a, *b)
                }
                _ => {
                    out.push(inst);
                    continue;
                }
            };
            let start = *bound;
            *bound = bound.checked_add(5).ok_or("SPIR-V id overflow")?;
            for (index, (operand, component)) in
                [(a, 0), (b, 0), (a, 1), (b, 1)].into_iter().enumerate()
            {
                out.push(dr::Instruction::new(
                    Op::CompositeExtract,
                    Some(scalar),
                    Some(start + index as u32),
                    vec![Operand::IdRef(operand), Operand::LiteralBit32(component)],
                ));
            }
            out.push(dr::Instruction::new(
                Op::FMul,
                Some(scalar),
                Some(start + 4),
                vec![Operand::IdRef(start), Operand::IdRef(start + 1)],
            ));
            inst = dr::Instruction::new(
                Op::ExtInst,
                Some(scalar),
                inst.result_id,
                vec![
                    Operand::IdRef(set),
                    Operand::LiteralExtInstInteger(Glsl::Fma as u32),
                    Operand::IdRef(start + 2),
                    Operand::IdRef(start + 3),
                    Operand::IdRef(start + 4),
                ],
            );
            out.push(inst);
        }
        block.instructions = out;
    }
    Ok(*bound != first)
}

pub(crate) fn prepare(
    words: &[u32],
    legacy: bool,
    legacy_dot: bool,
) -> Result<(Vec<u32>, bool), String> {
    let mut m = dr::load_words(words).map_err(|e| format!("cannot read SPIR-V: {e}"))?;
    let adjusted = legacy && legacy_sqrt(&mut m)?;
    if legacy_dot {
        legacy_dot2(&mut m)?;
    }
    let ids: Vec<u32> = m
        .annotations
        .iter()
        .filter(|i| {
            i.class.opcode == Op::Decorate
                && matches!(
                    i.operands.get(1),
                    Some(Operand::Decoration(Decoration::BuiltIn))
                )
                && matches!(
                    i.operands.get(2),
                    Some(Operand::BuiltIn(BuiltIn::PointSize))
                )
        })
        .filter_map(|i| match i.operands.first() {
            Some(Operand::IdRef(id)) => Some(*id),
            _ => None,
        })
        .collect();
    if ids.is_empty() && !adjusted {
        return Ok((words.to_vec(), false));
    }
    for &id in &ids {
        // A PointSize decoration on a struct member (OpMemberDecorate) is not this case.
        let is_var = m
            .types_global_values
            .iter()
            .any(|i| i.class.opcode == Op::Variable && i.result_id == Some(id));
        if !is_var {
            return Err(format!("PointSize id %{id} is not a global variable"));
        }
        // Only stores may use the variable; anything else would be left dangling.
        for f in &m.functions {
            for b in &f.blocks {
                for i in &b.instructions {
                    let uses = i
                        .operands
                        .iter()
                        .any(|o| matches!(o, Operand::IdRef(x) if *x == id));
                    if uses && !(i.class.opcode == Op::Store && is_id(i.operands.first(), id)) {
                        return Err(format!(
                            "PointSize variable %{id} is used by {:?}",
                            i.class.opcode
                        ));
                    }
                }
            }
        }
        m.annotations.retain(|i| !is_id(i.operands.first(), id));
        m.debug_names.retain(|i| !is_id(i.operands.first(), id));
        m.types_global_values.retain(|i| i.result_id != Some(id));
        for ep in &mut m.entry_points {
            ep.operands
                .retain(|o| !matches!(o, Operand::IdRef(x) if *x == id));
        }
        for f in &mut m.functions {
            for b in &mut f.blocks {
                b.instructions
                    .retain(|i| !(i.class.opcode == Op::Store && is_id(i.operands.first(), id)));
            }
        }
    }
    // rspirv moves an OpLine that sits between OpFunction and the first OpLabel into the
    // global section, where naga rejects it. Line info is debug only, so drop those.
    m.types_global_values
        .retain(|i| !matches!(i.class.opcode, Op::Line | Op::NoLine));
    Ok((m.assemble(), !ids.is_empty()))
}

/// Disassembles a module, for debugging.
pub fn disassemble(words: &[u32]) -> String {
    use rspirv::binary::Disassemble;
    match dr::load_words(words) {
        Ok(m) => m.disassemble(),
        Err(e) => format!("cannot read SPIR-V: {e}"),
    }
}
