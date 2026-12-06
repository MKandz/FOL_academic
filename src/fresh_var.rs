use crate::syntax::Quantifier::{Exists, Forall};
use crate::syntax::{Formula, Substitution, Term, Atom};
use crate::syntax::Formula::*;

impl Formula {
    pub fn fresh_var(self, var_counter: &mut usize) -> Formula {
        


        let scope = Substitution::default();
        self.fresh_var_rec(&scope, var_counter)
    }

    fn fresh_var_rec(self, scope: &Substitution, counter: &mut usize) -> Formula {
        match self {
            Close(quant, form) => {
                let mut new_scope = scope.clone();
                let (old_var, flag) = match quant {
                    Exists(var) => (var, 0),
                    Forall(var) => (var, 1),                  
                };
                let new_var = create_variable(counter);
                new_scope.subs.insert(old_var, Term::Var(new_var.clone()));
                let new_quant = match flag {
                    0 => Exists(new_var),
                    1 => Forall(new_var),
                    _ => panic!("strange error"),                    
                };
                Close(new_quant, Box::new(form.fresh_var_rec(&new_scope, counter)))
                
            },
            And(a, b) => {
                And(Box::new(a.fresh_var_rec(scope, counter)), Box::new(b.fresh_var_rec(scope, counter)))
            },
            Or(a, b) => {
                Or(Box::new(a.fresh_var_rec(scope, counter)), Box::new(b.fresh_var_rec(scope, counter)))
            },
            Implies(a, b) => {
                Implies(Box::new(a.fresh_var_rec(scope, counter)), Box::new(b.fresh_var_rec(scope, counter)))
            },
            Ifaif(a, b) => {
                Ifaif(Box::new(a.fresh_var_rec(scope, counter)), Box::new(b.fresh_var_rec(scope, counter)))
            },
            Not(a) => {
                Not(Box::new(a.fresh_var_rec(scope, counter)))
            },
            Atomic(old_atom) => {
                let old_terms = old_atom.terms;
                let mut new_terms = Vec::new();

                for term in old_terms.iter(){
                    new_terms.push(term.term_substitution(scope));
                }
                Atomic(Atom { predicative: (old_atom.predicative), terms: (new_terms) })              
            }

        }
    }    
}
fn create_variable(counter: &mut usize) -> String {
    let new_var = format!("x_{}", counter);
    *counter +=1;
    new_var
}
