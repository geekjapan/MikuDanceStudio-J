//! HLSL の数値リテラルと定数式。D3DX は整数式の中間値を 64 ビットで保持し、格納時に 32 ビットへ変換する。

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Number {
    Int(i64),
    Unsigned(u64),
    Float(f32),
    Bool(bool),
}

impl Number {
    pub fn float(self) -> f32 {
        match self {
            Self::Int(n) => n as f32,
            Self::Unsigned(n) => n as f32,
            Self::Float(n) => n,
            Self::Bool(n) => f32::from(n),
        }
    }

    pub fn int(self) -> i32 {
        self.wide() as i32
    }

    fn wide(self) -> i64 {
        match self {
            Self::Int(n) => n,
            Self::Unsigned(n) => n as i64,
            Self::Float(n) => n as i64,
            Self::Bool(n) => i64::from(n),
        }
    }

    pub(crate) fn cast(self, ty: &str) -> Option<Self> {
        Some(match ty {
            "int" => Self::Int(i64::from(self.int())),
            "uint" | "dword" => Self::Unsigned(u64::from(self.int() as u32)),
            "float" | "half" | "double" => Self::Float(self.float()),
            "bool" => Self::Bool(self.float() != 0.0),
            _ => return None,
        })
    }

    fn unary(self, op: &str) -> Option<Self> {
        match op {
            "+" => Some(self),
            "-" => Some(match self {
                Self::Float(n) => Self::Float(-n),
                Self::Unsigned(n) => Self::Unsigned(n.wrapping_neg()),
                _ => Self::Int(self.wide().wrapping_neg()),
            }),
            "~" => Some(match self {
                Self::Unsigned(n) => Self::Unsigned(!n),
                _ => Self::Int(!self.wide()),
            }),
            "!" => Some(Self::Bool(self.float() == 0.0)),
            "abs" => Some(match self {
                Self::Float(n) => Self::Float(n.abs()),
                Self::Unsigned(_) => self,
                _ => Self::Int(self.wide().wrapping_abs()),
            }),
            "sin" => Some(Self::Float(self.float().sin())),
            "cos" => Some(Self::Float(self.float().cos())),
            _ => None,
        }
    }

    fn binary(self, op: &str, other: Self) -> Option<Self> {
        let floating = matches!(self, Self::Float(_)) || matches!(other, Self::Float(_));
        let unsigned = matches!(self, Self::Unsigned(_))
            || (!matches!(op, "<<" | ">>") && matches!(other, Self::Unsigned(_)));
        let (a, b) = (self.wide(), other.wide());
        if matches!(op, "==" | "!=" | "<" | "<=" | ">" | ">=") {
            let order = if floating {
                self.float().partial_cmp(&other.float())?
            } else if unsigned {
                (a as u64).cmp(&(b as u64))
            } else {
                a.cmp(&b)
            };
            return Some(Self::Bool(match op {
                "==" => order.is_eq(),
                "!=" => order.is_ne(),
                "<" => order.is_lt(),
                "<=" => order.is_le(),
                ">" => order.is_gt(),
                _ => order.is_ge(),
            }));
        }
        if matches!(op, "&&" | "||") {
            let (a, b) = (self.float() != 0.0, other.float() != 0.0);
            return Some(Self::Bool(if op == "&&" { a && b } else { a || b }));
        }
        if floating {
            let (a, b) = (self.float(), other.float());
            return Some(Self::Float(match op {
                "+" => a + b,
                "-" => a - b,
                "*" => a * b,
                "/" => a / b,
                "%" => a % b,
                "min" => a.min(b),
                "max" => a.max(b),
                _ => return None,
            }));
        }
        let shift = b as u32 & 31;
        let n = match op {
            "+" => a.wrapping_add(b),
            "-" => a.wrapping_sub(b),
            "*" => a.wrapping_mul(b),
            "/" if unsigned => (a as u64).checked_div(b as u64)? as i64,
            "%" if unsigned => (a as u64).checked_rem(b as u64)? as i64,
            "/" if b != 0 => a.wrapping_div(b),
            "%" if b != 0 => a.wrapping_rem(b),
            "<<" => a.wrapping_shl(shift),
            ">>" if unsigned => (a as u64).wrapping_shr(shift) as i64,
            ">>" => a.wrapping_shr(shift),
            "&" => a & b,
            "^" => a ^ b,
            "|" => a | b,
            "min" if unsigned => (a as u64).min(b as u64) as i64,
            "max" if unsigned => (a as u64).max(b as u64) as i64,
            "min" => a.min(b),
            "max" => a.max(b),
            _ => return None,
        };
        Some(if unsigned {
            Self::Unsigned(n as u64)
        } else {
            Self::Int(n)
        })
    }
}

// 符号は独立したトークン。-2147483648 でも 2147483648 の時点で D3DX の範囲外となる。
pub(crate) fn integer(text: &str) -> Result<Option<Number>, &'static str> {
    const INVALID: &str = "X3000: invalid integer literal";
    let digits = text.trim_end_matches(['u', 'U', 'l', 'L']);
    let suffix = &text[digits.len()..];
    let (base, literal) = if let Some(hex) = digits.strip_prefix("0x") {
        if hex.len() > 16 {
            return Err("X1002: hex value truncated to 64 bits");
        }
        (16, hex)
    } else if digits.starts_with("0X") {
        return Err(INVALID);
    } else if digits.contains(['.', 'e', 'E']) {
        return Ok(None);
    } else if digits.starts_with('0') && digits.len() > 1 {
        (8, digits)
    } else {
        (10, digits)
    };
    let n = u64::from_str_radix(literal, base).map_err(|e| match e.kind() {
        std::num::IntErrorKind::PosOverflow => "X1004: decimal value truncated to 64 bits",
        _ => INVALID,
    })?;
    let unsigned = suffix.contains(['u', 'U']);
    let long = suffix.contains(['l', 'L']);
    if suffix.len() != usize::from(unsigned) + usize::from(long) {
        return Err(INVALID);
    }
    if unsigned {
        Ok(Some(Number::Unsigned(u64::from(n as u32))))
    } else if long || n <= i32::MAX as u64 {
        Ok(Some(Number::Int(i64::from(n as i32))))
    } else if base != 10 && n <= u32::MAX as u64 {
        Ok(Some(Number::Unsigned(n)))
    } else {
        Err(INVALID)
    }
}

fn precedence(op: &str) -> Option<u8> {
    Some(match op {
        "||" => 1,
        "&&" => 2,
        "|" => 3,
        "^" => 4,
        "&" => 5,
        "==" | "!=" => 6,
        ">" | ">=" | "<" | "<=" => 7,
        "<<" | ">>" => 8,
        "+" | "-" => 9,
        "*" | "/" | "%" => 10,
        _ => return None,
    })
}

struct Expression<'a> {
    rest: &'a str,
    defaulted: bool,
    lookup: &'a mut dyn FnMut(&str) -> Option<Number>,
}

impl<'a> Expression<'a> {
    fn token(&mut self) -> Option<&'a str> {
        self.rest = self.rest.trim_start();
        if self.rest.is_empty() {
            return None;
        }
        let (_, end) = crate::lex::scan(self.rest, 0);
        let (token, rest) = self.rest.split_at(end);
        self.rest = rest;
        Some(token)
    }

    fn eval(&mut self, minimum: u8, depth: u8) -> Option<Number> {
        let next = depth.checked_sub(1)?;
        let mut value = match self.token()? {
            op @ ("-" | "+" | "~" | "!") => self.eval(11, next)?.unary(op)?,
            "(" => {
                let saved = self.rest;
                let ty = self.token()?;
                if is_scalar(ty) && self.token()? == ")" {
                    self.eval(11, next)?.cast(ty)?
                } else {
                    self.rest = saved;
                    let inner = self.eval(1, next)?;
                    (self.token()? == ")").then_some(inner)?
                }
            }
            name if is_scalar(name) || matches!(name, "abs" | "cos" | "sin" | "min" | "max") => {
                if self.token()? != "(" {
                    return None;
                }
                let first = self.eval(1, next)?;
                let result = match name {
                    "min" | "max" => {
                        if self.token()? != "," {
                            return None;
                        }
                        first.binary(name, self.eval(1, next)?)?
                    }
                    "abs" | "cos" | "sin" => first.unary(name)?,
                    _ => first.cast(name)?,
                };
                (self.token()? == ")").then_some(result)?
            }
            "true" => Number::Bool(true),
            "false" => Number::Bool(false),
            name if name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_') => {
                (self.lookup)(name)?
            }
            token => match integer(token).ok()? {
                Some(n) => n,
                None => Number::Float(
                    token
                        .trim_end_matches(['f', 'F', 'h', 'H', 'l', 'L'])
                        .parse()
                        .ok()?,
                ),
            },
        };
        loop {
            let saved = self.rest;
            let Some(op) = self.token() else { break };
            let Some(prec) = precedence(op).filter(|p| *p >= minimum) else {
                self.rest = saved;
                break;
            };
            let rhs = self.eval(prec + 1, next)?;
            if matches!(op, "/" | "%") && rhs.float() == 0.0 {
                self.defaulted = true;
                value = Number::Int(0);
            } else {
                value = value.binary(op, rhs)?;
            }
        }
        if minimum == 1 {
            if let Some(rest) = self.rest.trim_start().strip_prefix('?') {
                self.rest = rest;
                self.eval(1, next)?;
                if self.token()? != ":" {
                    return None;
                }
                self.eval(1, next)?;
                self.defaulted = true;
            }
        }
        Some(value)
    }
}

fn is_scalar(name: &str) -> bool {
    matches!(
        name,
        "int" | "uint" | "dword" | "float" | "half" | "double" | "bool"
    )
}

pub(crate) fn fold_with(
    expr: &str,
    lookup: &mut dyn FnMut(&str) -> Option<Number>,
) -> Option<Number> {
    let mut expr = Expression {
        rest: expr,
        lookup,
        defaulted: false,
    };
    let value = expr.eval(1, 64)?;
    (!expr.defaulted && expr.rest.trim().is_empty()).then_some(value)
}

// D3DX は条件式とゼロ除算を含む非 static パラメーターを、読み込み時には全成分ゼロにする。
pub(crate) fn default_on_load(text: &str) -> bool {
    if !text.contains(['?', '/', '%']) {
        return false;
    }
    let mut expr = Expression {
        rest: text,
        lookup: &mut |_| None,
        defaulted: false,
    };
    expr.eval(1, 64).is_some() && expr.defaulted && expr.rest.trim().is_empty()
}

/// 未解決の識別子や定数ではない式には値を与えない。
pub fn fold(expr: &str) -> Option<Number> {
    fold_with(expr, &mut |_| None)
}
#[cfg(test)]
mod tests {
    use super::{fold, Number};
    #[test]
    fn d3dx_integer_expressions() {
        for (source, expected) in [
            ("0x1000000 | 1", 16777217),
            ("1 << 25", 33554432),
            ("010", 8),
            ("0x2e+1", 47),
            ("(1 << 31) >> 1", 1073741824),
            ("(-1 << 31) >> 1", -1073741824),
            ("int(8.5f)", 8),
            ("(int)3.5 | 1", 3),
            ("-2 < 3 && 3 == 3", 1),
            ("7 > 2 && 4 < 1", 0),
            ("min(10,abs(-3))", 3),
            ("max(1,2)", 2),
            ("cos(0.0) + sin(0.0)", 1),
            ("1 | 2 & 4 << 1", 1),
            ("~0 ^ 3", -4),
            ("0xffffffff >> 1", i32::MAX),
            ("-1 >> 1", -1),
            ("0xffffffffu + 1", 0),
            ("2147483647 + 1", i32::MIN),
            ("(-2147483647 - 1)", i32::MIN),
            ("-3 % 2", -1),
        ] {
            assert_eq!(fold(source).map(Number::int), Some(expected), "{source}");
        }
        for source in ["1 / 0", "2 % 0", "x | 1", "(-2147483648)", "09", "1 <<"] {
            assert_eq!(fold(source), None, "{source}");
        }
        assert_eq!(fold(&"(".repeat(5000)), None);
    }
}
