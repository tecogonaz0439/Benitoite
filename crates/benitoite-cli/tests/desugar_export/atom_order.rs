//! Lean の自然数符号に従う交換原子の順序（設計書 07-04「Exchange format versions」）。

use serde_json::Value;
use std::cmp::Ordering;

// Cantor の対は IPv6 の 128 ビットからも幅を増すため、固定幅整数へ丸めない。
// 基数 2^32 の下位桁から保持し、交換の整列だけに必要な演算を使う。
#[derive(Clone, Debug, PartialEq, Eq)]
struct Nat(Vec<u32>);

impl Nat {
    fn new(mut n: u128) -> Self {
        let mut digits = Vec::new();
        while n != 0 {
            let [a, b, c, d, ..] = n.to_le_bytes();
            digits.push(u32::from_le_bytes([a, b, c, d]));
            n >>= 32;
        }
        Self(digits)
    }

    fn normalize(&mut self) {
        while self.0.last() == Some(&0) {
            self.0.pop();
        }
    }

    fn add(&self, other: &Self) -> Self {
        let mut result = Vec::new();
        let mut carry = 0u64;
        for i in 0..self.0.len().max(other.0.len()) {
            // 短い被加数には上位桁がなく、その桁の値は 0 である。
            let a = self.0.get(i).map_or(0, |digit| u64::from(*digit));
            let b = other.0.get(i).map_or(0, |digit| u64::from(*digit));
            let n = a.wrapping_add(b).wrapping_add(carry);
            result.push(lo_digit(n));
            carry = n >> 32;
        }
        if carry != 0 {
            result.push(lo_digit(carry));
        }
        Self(result)
    }

    fn mul(&self, other: &Self) -> Result<Self, String> {
        let len = self
            .0
            .len()
            .checked_add(other.0.len())
            .ok_or("natural product length overflow")?;
        let mut result = vec![0u32; len];
        for (i, &a) in self.0.iter().enumerate() {
            let mut carry = 0u64;
            let mut digits = result.iter_mut().skip(i);
            for &b in &other.0 {
                let at = digits.next().ok_or("missing natural product digit")?;
                // 最大は (2^32 - 1)^2 + 2 (2^32 - 1) で、u64 に収まる。
                let n = u64::from(a)
                    .wrapping_mul(u64::from(b))
                    .wrapping_add(u64::from(*at))
                    .wrapping_add(carry);
                *at = lo_digit(n);
                carry = n >> 32;
            }
            *digits.next().ok_or("missing natural product carry")? = lo_digit(carry);
        }
        let mut result = Self(result);
        result.normalize();
        Ok(result)
    }

    fn half(&mut self) {
        let mut carry = 0u32;
        for digit in self.0.iter_mut().rev() {
            let next = *digit & 1;
            *digit = (*digit >> 1) | (carry << 31);
            carry = next;
        }
        self.normalize();
    }

    fn affine(&self, multiplier: u32, offset: u32) -> Result<Self, String> {
        Ok(self
            .mul(&Self::new(u128::from(multiplier)))?
            .add(&Self::new(u128::from(offset))))
    }
}

impl Ord for Nat {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0
            .len()
            .cmp(&other.0.len())
            .then_with(|| self.0.iter().rev().cmp(other.0.iter().rev()))
    }
}

impl PartialOrd for Nat {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn lo_digit(n: u64) -> u32 {
    let [a, b, c, d, ..] = n.to_le_bytes();
    u32::from_le_bytes([a, b, c, d])
}

// 以下は Release/Order/Range.lean と Order/Atoms.lean の自然数符号。
fn pair(a: &Nat, b: &Nat) -> Result<Nat, String> {
    let sum = a.add(b);
    let mut triangle = sum.mul(&sum.affine(1, 1)?)?;
    triangle.half();
    Ok(triangle.add(a))
}

fn string(s: &str) -> Result<Nat, String> {
    s.chars().rev().try_fold(Nat::new(0), |tail, c| {
        // Unicode のスカラー値は 0x10_FFFF 以下である。
        tail.affine(1_114_113, u32::from(c).wrapping_add(1))
    })
}

fn word(parts: &Value) -> Result<Nat, String> {
    parts
        .as_array()
        .ok_or("invalid name components")?
        .iter()
        .rev()
        .try_fold(Nat::new(0), |tail, s| {
            let part = string(s.as_str().ok_or("invalid name component")?)?;
            pair(&part, &tail)?.affine(1, 1)
        })
}

fn number(value: &Value) -> Result<Nat, String> {
    Ok(Nat::new(
        value
            .as_str()
            .map_or_else(|| value.to_string(), str::to_owned)
            .parse()
            .map_err(|error| format!("invalid natural exchange index: {error}"))?,
    ))
}

fn family(value: &Value) -> Result<Nat, String> {
    match value.as_str() {
        Some("v4") => Ok(Nat::new(0)),
        Some("v6") => Ok(Nat::new(1)),
        _ => Err(format!("unknown IP family: {value}")),
    }
}

fn field<'a>(value: &'a Value, name: &str) -> Result<&'a Value, String> {
    value
        .get(name)
        .ok_or_else(|| format!("missing atom field {name}"))
}

fn host(value: &Value) -> Result<Nat, String> {
    if let Some(name) = value.get("name") {
        for (tag, offset) in [("exact", 0), ("one", 1), ("many", 2)] {
            if let Some(parts) = name.get(tag) {
                return word(parts)?.affine(3, offset)?.affine(2, 0);
            }
        }
        return Err(format!("unknown host name pattern: {name}"));
    }
    let ip = field(value, "ip")?;
    let pattern = if let Some(a) = ip.get("exact") {
        pair(&family(field(a, "family")?)?, &number(field(a, "bits")?)?)?.affine(2, 0)?
    } else if let Some(c) = ip.get("cidr") {
        pair(
            &family(field(c, "family")?)?,
            &pair(
                &number(field(c, "network")?)?,
                &number(field(c, "prefixLen")?)?,
            )?,
        )?
        .affine(2, 1)?
    } else {
        return Err(format!("unknown IP pattern: {ip}"));
    };
    pattern.affine(2, 1)
}

fn path(value: &Value) -> Result<Nat, String> {
    for (tag, offset) in [("exact", 0), ("tree", 1)] {
        if let Some(parts) = value.get(tag) {
            return word(parts)?.affine(2, offset);
        }
    }
    Err(format!("unknown path pattern: {value}"))
}

fn old_range(value: &Value) -> Result<Nat, String> {
    if value == "top" {
        return Ok(Nat::new(0));
    }
    if let Some(pattern) = value.get("path") {
        return path(pattern)?.affine(4, 1);
    }
    if let Some(h) = value.get("host") {
        return host(h)?.affine(4, 2);
    }
    if let Some(e) = value.get("endpoint") {
        let ports = field(e, "ports")?;
        let ports = pair(&number(field(ports, "lo")?)?, &number(field(ports, "hi")?)?)?;
        return pair(&host(field(e, "host")?)?, &ports)?.affine(4, 3);
    }
    Err(format!("unknown range: {value}"))
}

// RangeIx.code と Atom.code は旧の符号を偶数、Refinement.code を奇数にする。
// Atom.code の内側には添字の偶奇を付ける前の符号を使うため、由来を分けて保持する
// （設計書 07-04「Exchange format versions」）。
enum Code {
    Old(Nat),
    Refinement(Nat),
}

impl Code {
    fn ordered(&self) -> Result<Nat, String> {
        match self {
            Self::Old(n) => n.affine(2, 0),
            Self::Refinement(n) => n.affine(2, 1),
        }
    }
}

fn index(value: &Value) -> Result<Code, String> {
    let Some(fixed) = value.get("fixed") else {
        return Ok(Code::Old(number(field(value, "rvar")?)?.affine(2, 1)?));
    };
    let zero = Nat::new(0);
    let range = if fixed == "secrets" {
        pair(&Nat::new(2), &zero)?
    } else if let Some(based) = fixed.get("based") {
        let base = match field(based, "base")?.as_str() {
            Some("root") => 0,
            Some("cwd") => 1,
            Some("home") => 2,
            Some("work") => 3,
            Some("tmp") => 4,
            _ => return Err(format!("unknown path base: {based}")),
        };
        pair(
            &Nat::new(1),
            &pair(
                &pair(&Nat::new(base), &zero)?,
                &pair(&path(field(based, "pattern")?)?, &zero)?,
            )?,
        )?
    } else {
        return Ok(Code::Old(old_range(fixed)?.affine(2, 0)?));
    };
    Ok(Code::Refinement(pair(&zero, &pair(&range, &zero)?)?))
}

fn code(atom: &Value) -> Result<Nat, String> {
    let atom = if let Some(name) = atom.get("name") {
        let label = string(field(name, "value")?.as_str().ok_or("invalid atom name")?)?;
        match index(field(name, "ix")?)? {
            Code::Old(ix) => Code::Old(pair(&label, &ix)?.affine(2, 0)?),
            Code::Refinement(ix) => Code::Refinement(pair(&Nat::new(0), &pair(&label, &ix)?)?),
        }
    } else {
        Code::Old(number(field(field(atom, "rho")?, "index")?)?.affine(2, 1)?)
    };
    atom.ordered()
}

/// 名前と行の原子を、Lean の任意精度の自然数符号の昇順へそろえる。
pub(super) fn sort(atoms: &mut [Value]) -> Result<(), String> {
    if atoms.len() < 2 {
        return Ok(());
    }
    // 全ての符号を読めたときだけ原子列を書き換える。
    let mut sorted = atoms
        .iter()
        .map(|atom| Ok((code(atom)?, atom.clone())))
        .collect::<Result<Vec<_>, String>>()?;
    sorted.sort_by(|(left, _), (right, _)| left.cmp(right));
    for (target, (_, atom)) in atoms.iter_mut().zip(sorted) {
        *target = atom;
    }
    Ok(())
}
