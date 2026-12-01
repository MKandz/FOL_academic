use core::fmt;
use std::{collections::{BTreeMap, BTreeSet}, fmt::Display};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Term {
    Var(String),
    Func(String, Vec<Term>),
}
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Atom {
    predicative: String,
    terms: Vec<Term>,    
}
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Formula {
    Atomic(Atom),    
    Not(Box<Formula>),    
    And(Box<Formula>, Box<Formula>),
    Or(Box<Formula>, Box<Formula>),
    Implies(Box<Formula>, Box<Formula>),
    Ifaif(Box<Formula>, Box<Formula>),
    Forall(String, Box<Formula>),
    Exists(String, Box<Formula>),
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Literal {
    Plus(Atom),
    Minus(Atom),
}
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Clause {
    literals: BTreeSet<Literal>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Substitution {
    subs: BTreeMap<String, Term>, 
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

impl fmt::Display for Term {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Term::Var(var) => write!(f, "{}", var),
            Term::Func(fun, vars) => {
                if vars.is_empty() { write!(f, "{}", fun) }
                else {
                    let mut vars_iterator = vars.iter();
                    let _ = write!(f, "{}({}", fun, vars_iterator.next().unwrap());
                    
                    for var in vars_iterator{
                        let _ = write!(f, ",{}", var);
                    }
                    write!(f, ")")
                }
            }           
        }        
    }    
}

impl fmt::Display for Atom {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.terms.is_empty() {write!(f, "{}", self.predicative)}
        else {
            let mut args_iterator = self.terms.iter();
            let _ = write!(f, "{}({}", self.predicative, args_iterator.next().unwrap());
            for arg in args_iterator{
            let _ = write!(f, ",{}", arg);
            }
            
          
            write!(f, ")")

        }
    }
}

impl fmt::Display for  Literal{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Literal::Minus(atomic) => write!(f, "¬{}", atomic),
            Literal::Plus(atomic) => write!(f, "{}", atomic),            
        }                        
    }    
}

impl fmt::Display for Clause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.literals.is_empty() {write!(f, "□")}
        else {            
            for literal in self.literals.iter() {
                let _ = write!(f, "{{{}}}", literal);
            }
            write!(f, "")
        }
    }    
}

impl Display for Formula  {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Formula::Not(f1) => write!(f, "¬{}", f1),
            Formula::And(f1, f2) => write!(f, "{}∧{}",f1,f2 ),
            Formula::Atomic(f1) => write!(f, "{}", f1),
            Formula::Or(f1, f2) => write!(f, "{}∨{}", f1, f2),
            Formula::Implies(f1,f2) => write!(f, "{}→{}", f1,f2),
            Formula::Ifaif(f1,f2) => write!(f, "{}↔{}", f1,f2),
            Formula::Exists(var, f1) => write!(f, "∃{}{}", var, f1),
            Formula::Forall(var, f1) => write!(f, "∀{}{}", var, f1),                        
        }
    }    
}


