use crate::syntax::{Term, Atom, Clause, Literal, Substitution};
use std::collections::BTreeSet;

impl Term {
    pub fn term_substitution(&self, subs_set: &Substitution) -> Term {
        match self {
            Self::Var(var) => {
                if let Some(new_var) = subs_set.subs.get(var) {new_var.clone()}
                else {
                    Term::Var(var.clone())
                }                
            },

            Self::Func(f, terms) => {                
                
                let mut new_term_vec: Vec<Term> = Vec::new();
                for term in terms.iter(){
                    let new_term = term.term_substitution(subs_set);
                    new_term_vec.push(new_term);
                }
                Term::Func(f.clone(), new_term_vec)
                
                
            }        
        }
    }

}

impl Clause {
    pub fn substitution(&self, subs_set: &Substitution) -> Clause {
        let mut new_clause = Clause { literals: BTreeSet::new() };
        let mut new_literal: Literal;
        
        for current_literal in self.literals.iter(){
            let (current_atomic, sign) = match current_literal {
                Literal::Plus(f) => (f, 0),
                Literal::Minus(f) => (f, 1),                
            };
            let mut new_atomic_vec: Vec<Term> = Vec::new();
            for term in current_atomic.terms.iter(){
                let new_term = term.term_substitution(subs_set);
                new_atomic_vec.push(new_term);                
            }
            if sign == 0 {
                new_literal = Literal::Plus(Atom { predicative: current_atomic.predicative.clone(), terms: new_atomic_vec })
            }
            else {
                new_literal = Literal::Minus(Atom { predicative: current_atomic.predicative.clone(), terms: new_atomic_vec })
            }

            new_clause.literals.insert(new_literal);                       
        }
        new_clause      
        
    }
}