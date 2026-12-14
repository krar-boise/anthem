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

pub(crate) fn bernays_schonfinkel_ramsey(formula: Formula) -> Formula {
    todo!()
}

#[cfg(test)]
mod tests {
    use {
        super::bernays_schonfinkel_ramsey,
        crate::{
            convenience::apply::Apply as _,
            syntax_tree::{asp::mini_gringo as asp, fol::sigma_0::Formula},
            translating::{
                classical_reduction::gamma::Gamma, formula_representation::natural::natural_rule,
            },
        },
    };

    #[test]
    fn test_bernays_schonfinkel_ramsey() {
        for (src, target) in [(
            "q(X+1) :- p(X).",
            "forall X$i ((hp(X$i) -> hq(X$i + 1)) and (tp(X$i) -> tq(X$i + 1))).",
        )] {
            let rule: asp::Rule = src.parse().unwrap();
            let src_formula = bernays_schonfinkel_ramsey(natural_rule(&rule).unwrap().gamma());
            assert_eq!(src_formula, target.parse().unwrap())
        }
    }
}
