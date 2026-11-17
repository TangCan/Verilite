//! 四态值与位向量（需求 §7.1、设计 §10.1.1）。

use serde::{Deserialize, Serialize};
use smallvec::SmallVec;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Logic4 {
    Zero,
    One,
    X,
    Z,
}

const AND: [[Logic4; 4]; 4] = [
    [Logic4::Zero, Logic4::Zero, Logic4::Zero, Logic4::Zero],
    [Logic4::Zero, Logic4::One, Logic4::X, Logic4::X],
    [Logic4::Zero, Logic4::X, Logic4::X, Logic4::X],
    [Logic4::Zero, Logic4::X, Logic4::X, Logic4::X],
];

const OR: [[Logic4; 4]; 4] = [
    [Logic4::Zero, Logic4::One, Logic4::X, Logic4::X],
    [Logic4::One, Logic4::One, Logic4::One, Logic4::One],
    [Logic4::X, Logic4::One, Logic4::X, Logic4::X],
    [Logic4::X, Logic4::One, Logic4::X, Logic4::X],
];

const XOR: [[Logic4; 4]; 4] = [
    [Logic4::Zero, Logic4::One, Logic4::X, Logic4::X],
    [Logic4::One, Logic4::Zero, Logic4::X, Logic4::X],
    [Logic4::X, Logic4::X, Logic4::X, Logic4::X],
    [Logic4::X, Logic4::X, Logic4::X, Logic4::X],
];

const NOT: [Logic4; 4] = [Logic4::One, Logic4::Zero, Logic4::X, Logic4::X];

impl Logic4 {
    pub const fn and(self, other: Self) -> Self {
        AND[self as usize][other as usize]
    }

    pub const fn or(self, other: Self) -> Self {
        OR[self as usize][other as usize]
    }

    pub const fn xor(self, other: Self) -> Self {
        XOR[self as usize][other as usize]
    }

    /// 按位取反 `~`；IEEE 1364 规定 `~z = x`。
    pub const fn not(self) -> Self {
        NOT[self as usize]
    }

    pub const fn is_known(self) -> bool {
        matches!(self, Logic4::Zero | Logic4::One)
    }
}

/// `bits[0]` 为最低位（LSB），`bits[width - 1]` 为最高位。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "LogicVecRaw")]
pub struct LogicVec {
    pub width: u32,
    pub bits: SmallVec<[Logic4; 64]>,
}

#[derive(Deserialize)]
struct LogicVecRaw {
    width: u32,
    bits: SmallVec<[Logic4; 64]>,
}

impl TryFrom<LogicVecRaw> for LogicVec {
    type Error = &'static str;

    fn try_from(raw: LogicVecRaw) -> Result<Self, Self::Error> {
        if raw.bits.len() != raw.width as usize {
            return Err("LogicVec: width does not match bits length");
        }
        Ok(Self {
            width: raw.width,
            bits: raw.bits,
        })
    }
}

impl LogicVec {
    pub fn from_bits(bits: SmallVec<[Logic4; 64]>) -> Self {
        let width = bits.len() as u32;
        Self { width, bits }
    }

    pub fn from_slice(bits: &[Logic4]) -> Self {
        Self::from_bits(SmallVec::from_slice(bits))
    }

    pub fn filled(width: u32, bit: Logic4) -> Self {
        Self {
            width,
            bits: SmallVec::from_elem(bit, width as usize),
        }
    }

    fn binary(&self, other: &Self, op: fn(Logic4, Logic4) -> Logic4) -> Self {
        assert_eq!(self.width, other.width, "LogicVec operand width mismatch");
        Self::from_bits(
            self.bits
                .iter()
                .zip(other.bits.iter())
                .map(|(a, b)| op(*a, *b))
                .collect(),
        )
    }

    pub fn and(&self, other: &Self) -> Self {
        self.binary(other, Logic4::and)
    }

    pub fn or(&self, other: &Self) -> Self {
        self.binary(other, Logic4::or)
    }

    pub fn xor(&self, other: &Self) -> Self {
        self.binary(other, Logic4::xor)
    }

    pub fn not(&self) -> Self {
        Self::from_bits(self.bits.iter().map(|b| b.not()).collect())
    }

    /// 逻辑非 `!`：输出恒 1 bit；确定为零 → 1，确定非零 → 0，否则 x。
    pub fn logic_not(&self) -> Self {
        let mut non_zero = false;
        let mut unknown = false;
        for &b in &self.bits {
            match b {
                Logic4::One => non_zero = true,
                Logic4::X | Logic4::Z => unknown = true,
                Logic4::Zero => {}
            }
        }
        let bit = if non_zero {
            Logic4::Zero
        } else if unknown {
            Logic4::X
        } else {
            Logic4::One
        };
        Self::from_slice(&[bit])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Logic4::{One, Zero, X, Z};

    const ALL: [Logic4; 4] = [Zero, One, X, Z];

    // 独立誊自需求 §7.1 的 `&` 表与 IEEE 1364 的 `|` / `^` / `~` 表，行列为 0,1,X,Z。
    const EXPECT_AND: [[Logic4; 4]; 4] = [
        [Zero, Zero, Zero, Zero],
        [Zero, One, X, X],
        [Zero, X, X, X],
        [Zero, X, X, X],
    ];
    const EXPECT_OR: [[Logic4; 4]; 4] = [
        [Zero, One, X, X],
        [One, One, One, One],
        [X, One, X, X],
        [X, One, X, X],
    ];
    const EXPECT_XOR: [[Logic4; 4]; 4] = [
        [Zero, One, X, X],
        [One, Zero, X, X],
        [X, X, X, X],
        [X, X, X, X],
    ];
    const EXPECT_NOT: [Logic4; 4] = [One, Zero, X, X];

    fn table(op: fn(Logic4, Logic4) -> Logic4, expect: [[Logic4; 4]; 4]) {
        for (i, a) in ALL.iter().enumerate() {
            for (j, b) in ALL.iter().enumerate() {
                assert_eq!(op(*a, *b), expect[i][j], "{a:?} op {b:?}");
            }
        }
    }

    #[test]
    fn and_truth_table() {
        table(Logic4::and, EXPECT_AND);
        assert_eq!(Zero.and(X), Zero);
    }

    #[test]
    fn or_truth_table() {
        table(Logic4::or, EXPECT_OR);
        assert_eq!(One.or(X), One);
    }

    #[test]
    fn xor_truth_table() {
        table(Logic4::xor, EXPECT_XOR);
    }

    #[test]
    fn not_truth_table() {
        for (i, a) in ALL.iter().enumerate() {
            assert_eq!(a.not(), EXPECT_NOT[i]);
        }
        assert_eq!(Z.not(), X);
    }

    #[test]
    fn is_known() {
        assert!(Zero.is_known() && One.is_known());
        assert!(!X.is_known() && !Z.is_known());
    }

    fn v(bits: &[Logic4]) -> LogicVec {
        LogicVec::from_slice(bits)
    }

    #[test]
    fn bitwise_ops_are_per_bit() {
        let a = v(&[Zero, One, X, Z]);
        let b = v(&[One, One, Zero, X]);
        assert_eq!(a.and(&b), v(&[Zero, One, Zero, X]));
        assert_eq!(a.or(&b), v(&[One, One, X, X]));
        assert_eq!(a.xor(&b), v(&[One, Zero, X, X]));
        assert_eq!(a.not(), v(&[One, Zero, X, X]));
    }

    #[test]
    fn bitwise_ops_cover_all_sixteen_pairs() {
        for a in ALL {
            for b in ALL {
                let x = v(&[a]);
                let y = v(&[b]);
                assert_eq!(x.and(&y), v(&[a.and(b)]));
                assert_eq!(x.or(&y), v(&[a.or(b)]));
                assert_eq!(x.xor(&y), v(&[a.xor(b)]));
            }
        }
    }

    #[test]
    fn logic_not_is_one_bit() {
        assert_eq!(v(&[Zero, Zero, Zero]).logic_not(), v(&[One]));
        assert_eq!(v(&[Zero, One, Zero]).logic_not(), v(&[Zero]));
        assert_eq!(v(&[One, X, Zero]).logic_not(), v(&[Zero]));
        assert_eq!(v(&[Zero, X, Zero]).logic_not(), v(&[X]));
        assert_eq!(v(&[Zero, Z, Zero]).logic_not(), v(&[X]));
        assert_eq!(v(&[]).logic_not(), v(&[One]));
    }

    #[test]
    fn filled_and_width() {
        let z = LogicVec::filled(4, Zero);
        assert_eq!(z.width, 4);
        assert_eq!(z.bits.len(), 4);
        assert_eq!(z, v(&[Zero; 4]));
        assert_eq!(LogicVec::filled(0, X).width, 0);
    }

    #[test]
    #[should_panic(expected = "width mismatch")]
    fn and_rejects_unequal_width() {
        let _ = LogicVec::filled(4, Zero).and(&LogicVec::filled(8, Zero));
    }

    #[test]
    #[should_panic(expected = "width mismatch")]
    fn or_rejects_unequal_width() {
        let _ = LogicVec::filled(4, Zero).or(&LogicVec::filled(8, Zero));
    }

    #[test]
    #[should_panic(expected = "width mismatch")]
    fn xor_rejects_unequal_width() {
        let _ = LogicVec::filled(4, Zero).xor(&LogicVec::filled(8, Zero));
    }

    #[test]
    fn logic4_json_form() {
        assert_eq!(serde_json::to_string(&Zero).unwrap(), "\"Zero\"");
        assert_eq!(serde_json::to_string(&One).unwrap(), "\"One\"");
        assert_eq!(serde_json::to_string(&X).unwrap(), "\"X\"");
        assert_eq!(serde_json::to_string(&Z).unwrap(), "\"Z\"");
        for b in ALL {
            assert_eq!(
                serde_json::from_str::<Logic4>(&serde_json::to_string(&b).unwrap()).unwrap(),
                b
            );
        }
    }

    #[test]
    fn logicvec_json_form() {
        let x = v(&[Zero, One, Zero, One]);
        assert_eq!(
            serde_json::to_string(&x).unwrap(),
            r#"{"width":4,"bits":["Zero","One","Zero","One"]}"#
        );
        assert_eq!(
            serde_json::from_str::<LogicVec>(&serde_json::to_string(&x).unwrap()).unwrap(),
            x
        );
    }

    #[test]
    fn logicvec_rejects_width_mismatch_on_load() {
        let bad = r#"{"width":4,"bits":["Zero","One","Zero"]}"#;
        assert!(serde_json::from_str::<LogicVec>(bad).is_err());
        let bad2 = r#"{"width":0,"bits":["Zero"]}"#;
        assert!(serde_json::from_str::<LogicVec>(bad2).is_err());
    }

    #[test]
    fn wide_vec_spills_to_heap() {
        let x = LogicVec::filled(128, One);
        assert_eq!(x.width, 128);
        assert!(x.bits.spilled());
        assert_eq!(x.not(), LogicVec::filled(128, Zero));
        let rt: LogicVec = serde_json::from_str(&serde_json::to_string(&x).unwrap()).unwrap();
        assert_eq!(rt, x);
    }
}
