//small description: first taking two clauses and pairing two literals (resolution does this), then calling unification on these



use crate::syntax::{Atom, Substitution, Term::{self, Func, Var}};



pub fn unify(atom_1: &Atom, atom_2: &Atom) -> Option<Substitution>{
    if atom_1.predicative != atom_2.predicative || atom_1.terms.len() != atom_2.terms.len() {
        return None;
    }
    let atom_1_iter = atom_1.terms.iter();
    let atom_2_iter = atom_2.terms.iter();
    let term_iter = atom_1_iter.cloned().zip(atom_2_iter.cloned());
    let vec_terms: Vec<(Term, Term)> = term_iter.collect();
    martelli(vec_terms)
}

fn martelli(terms: Vec<(Term, Term)>) -> Option<Substitution> {
    let mut new_sub = Substitution::default();
    let mut terms = terms;

    while let Some((term_1, term_2)) = terms.pop(){
        if term_1 == term_2 {continue;}
        match (term_1, term_2) {
            (Var(var_sx), term_dx) => {
                if !contains_var(&var_sx, &term_dx) {
                    let mut small_sub = Substitution::default();
                    small_sub.subs.insert(var_sx.clone(), term_dx.clone());

                    for (t_sx, t_dx) in terms.iter_mut(){
                        *t_sx = t_sx.term_substitution(&small_sub);
                        *t_dx = t_dx.term_substitution(&small_sub);
                    }

                    for old_sub in new_sub.subs.iter_mut(){
                        *old_sub.1 = old_sub.1.term_substitution(&small_sub);
                    }


                    new_sub.subs.insert(var_sx, term_dx);
                }
                else {
                    return None;
                }              
            },
            (term_sx, Var(var_dx)) => terms.push((Var(var_dx), term_sx)),
            (Func(f_sx, terms_sx), Func(f_dx, terms_dx)) => {
                if f_sx != f_dx || terms_sx.len() != terms_dx.len() {return None;}
                let iter = terms_sx.iter().cloned().zip(terms_dx.iter().cloned());
                terms.extend(iter);
            }           
        }
        
    }
    Some(new_sub)
        
}

fn contains_var(var_sx: &String, term: &Term) -> bool {
    match term {
        Var(var_dx) => {
            if var_sx == var_dx {return true;}
            else {return false;}
        }
        Func(_, vec_term) => {
            for term in vec_term.iter(){
                let ret = contains_var(var_sx, term);
                if ret == true {return true;}          
                
            }
            return false;
        }     
    }
}




