//! data の型引数の変性と、型変数の出現の極性（設計書 01-12「Refinement normal forms and constraint interpretation」）。
//!
//! Lean の `L/VarianceSyntax.lean` の `Variance`・`Polarity`・`Polarity.flip`・
//! `Polarity.compose`・`Variance.accepts` を写す。変性は、同じ名目の data の型引数を
//! 比較するときの位置の向き（共変・反変・不変）であり、極性は、欄の型を辿るときに
//! 型変数が正の位置に現れたか負の位置に現れたかの集まりである。
//!
//! `Polarity::compose` は Lean と同じく、極性 `p` の位置にある変性 `v` の引数を
//! 辿るときの新しい極性を返す。不変の位置は正負の両方を通るので `Both` になる。
//! `Variance::accepts` は、推論した極性がその変性の位置に収まるかを判定する。

/// data の型引数の変性。非出現の引数も不変である。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Variance {
    Covariant,
    Contravariant,
    Invariant,
}

/// 型変数の出現の極性。
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Polarity {
    Positive,
    Negative,
    Both,
}

impl Polarity {
    /// 位置の向きを反転する（Lean の `Polarity.flip`）。関数の引数の位置で使う。
    pub fn flip(self) -> Polarity {
        match self {
            Polarity::Positive => Polarity::Negative,
            Polarity::Negative => Polarity::Positive,
            Polarity::Both => Polarity::Both,
        }
    }

    /// 極性 `self` の位置にある変性 `v` の引数を辿るときの極性
    /// （Lean の `Polarity.compose`）。共変は極性を保ち、反変は反転し、
    /// 不変は正負の両方を通る。
    pub fn compose(self, v: Variance) -> Polarity {
        match v {
            Variance::Covariant => self,
            Variance::Contravariant => self.flip(),
            Variance::Invariant => Polarity::Both,
        }
    }
}

impl Variance {
    /// 推論した極性 `p` の出現を、この変性が受けるか（Lean の `Variance.accepts`）。
    /// 不変はどの極性も受け、共変は正の出現だけ、反変は負の出現だけを受ける。
    pub fn accepts(self, p: Polarity) -> bool {
        matches!(
            (self, p),
            (Variance::Invariant, _)
                | (Variance::Covariant, Polarity::Positive)
                | (Variance::Contravariant, Polarity::Negative)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{Polarity, Variance};

    // Lean の `L/VarianceSyntax.lean` の `Polarity.flip`・`Polarity.compose`・
    // `Variance.accepts` を、行ごとに対応させて確かめる。
    #[test]
    fn polarity_and_variance_follow_lean() {
        // `Polarity.flip`:
        // | .positive => .negative
        // | .negative => .positive
        // | .both => .both
        let flips = [
            (Polarity::Positive, Polarity::Negative),
            (Polarity::Negative, Polarity::Positive),
            (Polarity::Both, Polarity::Both),
        ];
        for (input, expected) in flips {
            assert_eq!(input.flip(), expected, "flip({input:?})");
        }

        // `Polarity.compose (p : Polarity) : Variance → Polarity`:
        // | .covariant => p
        // | .contravariant => p.flip
        // | .invariant => .both
        let composes = [
            (Polarity::Positive, Variance::Covariant, Polarity::Positive),
            (
                Polarity::Positive,
                Variance::Contravariant,
                Polarity::Negative,
            ),
            (Polarity::Positive, Variance::Invariant, Polarity::Both),
            (Polarity::Negative, Variance::Covariant, Polarity::Negative),
            (
                Polarity::Negative,
                Variance::Contravariant,
                Polarity::Positive,
            ),
            (Polarity::Negative, Variance::Invariant, Polarity::Both),
            (Polarity::Both, Variance::Covariant, Polarity::Both),
            (Polarity::Both, Variance::Contravariant, Polarity::Both),
            (Polarity::Both, Variance::Invariant, Polarity::Both),
        ];
        for (polarity, variance, expected) in composes {
            assert_eq!(
                polarity.compose(variance),
                expected,
                "compose({polarity:?}, {variance:?})"
            );
        }

        // `Variance.accepts : Variance → Polarity → Prop`:
        // | .invariant, _ => True
        // | .covariant, .positive | .contravariant, .negative => True
        // | _, _ => False
        let accepted = [
            (Variance::Invariant, Polarity::Positive, true),
            (Variance::Invariant, Polarity::Negative, true),
            (Variance::Invariant, Polarity::Both, true),
            (Variance::Covariant, Polarity::Positive, true),
            (Variance::Covariant, Polarity::Negative, false),
            (Variance::Covariant, Polarity::Both, false),
            (Variance::Contravariant, Polarity::Positive, false),
            (Variance::Contravariant, Polarity::Negative, true),
            (Variance::Contravariant, Polarity::Both, false),
        ];
        for (variance, polarity, expected) in accepted {
            assert_eq!(
                variance.accepts(polarity),
                expected,
                "accepts({variance:?}, {polarity:?})"
            );
        }
    }
}
