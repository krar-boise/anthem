use crate::syntax_tree::fol::sigma_0::Formula;

pub const HT: &[fn(Formula) -> Formula] = &[];

// pub fn remove_double_negation(formula: Formula) -> Formula {
//     // Remove double negation
//     // e.g. not not F => F

//     match formula.unbox() {
//         UnboxedFormula::UnaryFormula {
//             connective: UnaryConnective::Negation,
//             formula:
//                 Formula::UnaryFormula {
//                     connective: UnaryConnective::Negation,
//                     formula: inner,
//                 },
//         } => *inner,

//         x => x.rebox(),
//     }
// }

pub fn bernays_schonfinkel_ramsey(formula: Formula) -> Formula {
    todo!()
}

#[cfg(test)]
mod tests {
    use {
        super::bernays_schonfinkel_ramsey,
        crate::{convenience::apply::Apply as _, syntax_tree::fol::sigma_0::Formula},
    };

    #[test]
    fn test_bernays_schonfinkel_ramsey() {
        for (src, target) in [
            (
                "exists X$g (X$g = 1 and p(X$g))",
                "exists X$g (1 = 1 and p(1))",
            )
        ] {
            assert_eq!(
                src.parse::<Formula>()
                    .unwrap()
                    .apply(&mut bernays_schonfinkel_ramsey),
                target.parse().unwrap()
            )
        }
    }
}
