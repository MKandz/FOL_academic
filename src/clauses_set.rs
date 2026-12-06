use std::collections::BTreeSet;

use crate::syntax::Formula::*;
use crate::syntax::*;

impl PNF {
    pub fn to_clause_set(self) -> ClauseSet {
        if !self.prefixes.is_empty() {
            panic!("Formula is not skolem form");
        }
        
        let mut new_clause_set : ClauseSet = ClauseSet { clauses: BTreeSet::new() };
        self.formula.distribution_or().create_clause_set(&mut new_clause_set);
        new_clause_set
    }

    
}

impl Formula {
    fn create_literal(self) -> Literal {
        match self {
            Atomic(a) => Literal::Plus(a),
            Not(a) => {
                match *a {
                    Atomic(b) => Literal::Minus(b),
                    _ => panic!("Formula not skolem form"),                  
                }                
            },
            _ => panic!("Formula not skolem form"),   
        }
    }

    fn create_clause(self, new_clause:&mut Clause) {
        match self {
            Or(a, b) => {
                a.create_clause(new_clause);
                b.create_clause(new_clause);
            },
            _ => {
                new_clause.literals.insert(self.create_literal());
            }
        }    
    }

    fn create_clause_set(self, new_clause_set: &mut ClauseSet) {
        
        match self {
            And(a, b) => {
                a.create_clause_set(new_clause_set);
                b.create_clause_set(new_clause_set);
            }
            _ => {
                let mut new_clause: Clause = Clause { literals: BTreeSet::new() };
                self.create_clause(&mut new_clause);
                new_clause_set.clauses.insert(new_clause);            

            }
        }
    }
}







