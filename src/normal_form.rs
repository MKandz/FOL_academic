use crate::syntax::{Formula, PNF, Quantifier};
use crate::syntax::Formula::*;

impl Formula {
    pub fn eliminate_implies(self) -> Formula {        
        match self {
            Implies(a, b) => {
                Or(Box::new(Not(Box::new(a.eliminate_implies()))), Box::new(b.eliminate_implies()))
            },
            Ifaif(a, b) => {
                And(Box::new(Or(Box::new(Not(Box::new(a.clone().eliminate_implies()))), Box::new(b.clone().eliminate_implies()))), Box::new(Or(Box::new(Not(Box::new(b.eliminate_implies()))), Box::new(a.eliminate_implies()))))
            },
            Atomic(a) => Atomic(a),
            Not(a) => Not(Box::new(a.eliminate_implies())),
            And(a, b) => And(Box::new(a.eliminate_implies()), Box::new(b.eliminate_implies())),
            Or(a, b) => Or(Box::new(a.eliminate_implies()), Box::new(b.eliminate_implies())),
            Close(a, b) => Close(a, Box::new(b.eliminate_implies())),    
                        
        }
    }

    pub fn distribution_or(self) -> Formula{
        match self {
            Or(f1, f2) => {
                match (f1.distribution_or(), f2.distribution_or()) {
                    (And(f1_1, f1_2), f2) => And(Box::new(Or(f1_1, Box::new(f2.clone())).distribution_or()), Box::new(Or(f1_2, Box::new(f2)).distribution_or())),
                    (f1, And(f2_1, f2_2)) => And(Box::new(Or(f2_1, Box::new(f1.clone())).distribution_or()), Box::new(Or(f2_2, Box::new(f1)).distribution_or())),
                    (f1,f2) => Or(Box::new(f1), Box::new(f2)),
                    
                }                
            },
            Atomic(a) => Atomic(a),
            Not(a) => Not(Box::new(a.distribution_or())),
            And(a, b) => And(Box::new(a.distribution_or()), Box::new(b.distribution_or())),
            Close(a, b) => Close(a, Box::new(b.distribution_or())),
            Implies(a, b) => Implies(Box::new(a.distribution_or()), Box::new(b.distribution_or())),
            Ifaif(a, b) => Ifaif(Box::new(a.distribution_or()), Box::new(b.distribution_or())),                 
        }
    }

    pub fn push_negation(self) -> Formula {   //doesnt work with implies and ifaif, will propagate error
        match self {
            Atomic(a) => Atomic(a),
            And(a, b) => And(Box::new(a.push_negation()), Box::new(b.push_negation())),
            Or(a,b) => Or(Box::new(a.push_negation()), Box::new(b.push_negation())),
            Close(quant, a) => Close(quant, Box::new(a.push_negation())),
            Not(a) => {
                match *a {
                    Not(b) => b.push_negation(),
                    And(b, c) => Or(Box::new(Not(b).push_negation()), Box::new(Not(c).push_negation())),
                    Or(b, c) => And(Box::new(Not(b).push_negation()), Box::new(Not(c).push_negation())),
                    Close(quant, b) => {
                        match quant {
                            Quantifier::Exists(var) => Close(Quantifier::Forall(var), Box::new(Not(b).push_negation())),
                            Quantifier::Forall(var) => Close(Quantifier::Exists(var), Box::new(Not(b).push_negation())),
                        }
                    },
                    Atomic(b) => Not(Box::new(Atomic(b))),
                    _ => panic!("Implies detected"),
                    
                }
            },
            _ => panic!("Implies detected"),

        }
    }

    pub fn pull_quantifiers(self) -> PNF { //will work only on "and" and "or" because of the position on the pipeline
        match self {
            And(a, b) => {
                let mut a_new = a.pull_quantifiers();
                let mut b_new = b.pull_quantifiers();
                a_new.prefixes.append(&mut b_new.prefixes);
                PNF { prefixes: a_new.prefixes, formula: (And(Box::new(a_new.formula), Box::new(b_new.formula))) }
            },
            Or(a, b) => {
                let mut a_new = a.pull_quantifiers();
                let mut b_new = b.pull_quantifiers();
                a_new.prefixes.append(&mut b_new.prefixes);
                PNF { prefixes: a_new.prefixes, formula: (Or(Box::new(a_new.formula), Box::new(b_new.formula))) }
            },
            Close(quant, form) => {
                let mut new_form = form.pull_quantifiers();
                new_form.prefixes.insert(0, quant);
                PNF { prefixes: new_form.prefixes, formula: new_form.formula }
            }


            Not(a) => PNF { prefixes: Vec::new(), formula: Not(a) },
            Atomic(a) => PNF { prefixes: Vec::new(), formula: Atomic(a) },
            _ => panic!("Not all implies and if and only if eliminated "),

        }
    }


    
}

