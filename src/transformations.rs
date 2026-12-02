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
}

