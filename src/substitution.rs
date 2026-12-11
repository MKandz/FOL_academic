use crate::syntax::{Atom, Clause, Formula::{self, And, Atomic, Close, Ifaif, Implies, Not, Or}, Literal::{self, Minus, Plus}, Substitution, Term::{self, Func, Var}};
use std::collections::BTreeSet;

pub fn create_variable(counter: &mut usize, prefix: String) -> String {
    let new_var = format!("{}{}",prefix, counter);
    *counter +=1;
    new_var
}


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

    pub fn new_sub_for_term(&self, counter: &mut usize, new_sub: &mut Substitution) {
        match self {
            Var(var) => {new_sub.subs.entry(var.clone()).or_insert_with(|| Var(create_variable(counter, String::from("u_"))));},
            Func(_, f_term) => {
                for term in f_term.iter(){
                    term.new_sub_for_term(counter, new_sub);
                }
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

    pub fn new_sub_for_clause(&self, counter: &mut usize) -> Substitution {
        let mut new_sub = Substitution::default();
        let literals = self.literals.iter();
        for literal in literals{
            let atom = match literal {
                Plus(atom)| Minus(atom) => atom,              
            };
            for term in atom.terms.iter(){
                term.new_sub_for_term(counter, &mut new_sub);
            }
        }
        new_sub

    }

    pub fn rename_clause_resolution(&self, counter: &mut usize) -> Clause {
        let sub = self.new_sub_for_clause(counter);
        self.clause_substitution(&sub)
    }
}
