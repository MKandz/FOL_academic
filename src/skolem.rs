use crate::syntax::{Quantifier::{Exists, Forall}, *};
impl PNF {
    pub fn to_skolem(self, counter: &mut usize) -> PNF {         
        let mut current_sub = Substitution::default();
        let mut u_closed_vars: Vec<Term> = Vec::new();
        for quant in self.prefixes.iter() {
            match quant {
                Forall(var) => u_closed_vars.push(Term::Var(var.clone())),
                Exists(var) => {
                    let sk_func = create_function(counter);
                    current_sub.subs.insert(var.clone(), Term::Func(sk_func, u_closed_vars.clone()));                  
                }             
            }
        }
        let new_formula = self.formula.formula_substitution(&current_sub);
        PNF { prefixes: Vec::new(), formula: new_formula}         
        
    }
}

fn create_function(counter: &mut usize) -> String {
    let new_func = format!("sk_{}", counter);
    *counter += 1;
    new_func
}

