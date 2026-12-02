use crate::syntax::Formula;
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
}

