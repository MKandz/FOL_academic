use crate::syntax::{Atom, Clause, Formula::{self, And, Atomic, Close, Ifaif, Implies, Not, Or}, Literal, Substitution, Term};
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

    impl Formula {
        pub fn formula_substitution(&self, subs_set: &Substitution) -> Formula {
            match self {
                Self::Atomic(a) => {
                    let old_terms = a.terms.iter();
                    let mut new_terms: Vec<Term> = Vec::new();
                    for term in old_terms {
                        new_terms.push(term.term_substitution(subs_set));
                    }
                    Atomic(Atom { predicative: a.predicative.clone(), terms: new_terms })
                },
                Self::And(a, b) => And(Box::new(a.formula_substitution(subs_set)), Box::new(b.formula_substitution(subs_set))),
                Self::Or(a, b) => Or(Box::new(a.formula_substitution(subs_set)), Box::new(b.formula_substitution(subs_set))),
                Self::Not(a) => Not(Box::new(a.formula_substitution(subs_set))),
                Self::Close(q, a) => Close(q.clone(), Box::new(a.formula_substitution(subs_set))),
                Self::Ifaif(a, b) => Ifaif(Box::new(a.formula_substitution(subs_set)), Box::new(b.formula_substitution(subs_set))), 
                Self::Implies(a, b) => Implies(Box::new(a.formula_substitution(subs_set)), Box::new(b.formula_substitution(subs_set))),                    
                                    
            }
        }
    }

impl Clause {
    pub fn clause_substitution(&self, subs_set: &Substitution) -> Clause {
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