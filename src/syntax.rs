use core::fmt;
use std::{collections::{BTreeMap, BTreeSet}, fmt::Display};

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Term {
    Var(String),
    Func(String, Vec<Term>),
}
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Atom {
    pub predicative: String,
    pub terms: Vec<Term>,    
}
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Formula {
    Atomic(Atom),    
    Not(Box<Formula>),    
    And(Box<Formula>, Box<Formula>),
    Or(Box<Formula>, Box<Formula>),
    Implies(Box<Formula>, Box<Formula>),
    Ifaif(Box<Formula>, Box<Formula>),
    Close(Quantifier, Box<Formula>),
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Quantifier {
    Forall(String),
    Exists(String),    
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PNF{
    pub prefixes: Vec<Quantifier>,
    pub formula: Formula,   
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Literal {
    Plus(Atom),
    Minus(Atom),
}
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Clause {
    pub literals: BTreeSet<Literal>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct ClauseSet {
    pub clauses: BTreeSet<Clause>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Substitution {
    pub subs: BTreeMap<String, Term>, 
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
            let mut literals_iterator = self.literals.iter(); 
            let _ = write!(f, "{{{}", literals_iterator.next().unwrap());            
            for literal in literals_iterator {
                let _ = write!(f, " ∨ {}", literal);
            }
            write!(f, "}}")
        }
    }    
}

impl Display for ClauseSet  {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let _ = write!(f, "{{");
        
        let mut clauses_iterator = self.clauses.iter();
        if !self.clauses.is_empty() {
            let _ = write!(f, "{}", clauses_iterator.next().unwrap());
        }        
        
        for c in clauses_iterator{
            let _ = write!(f, " ∧ {}", c);
        }
        write!(f, "}}")
    }
    
}

impl fmt::Display for Quantifier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Quantifier::Exists(var) => write!(f, "∃{}", var),
            Quantifier::Forall(var) => write!(f, "∀{}", var),            
        }
    }
}

impl Display for Formula  {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Formula::Not(f1) => write!(f, "¬{}", f1),
            Formula::And(f1, f2) => write!(f, "({}∧{})",f1,f2 ),
            Formula::Atomic(f1) => write!(f, "{}", f1),
            Formula::Or(f1, f2) => write!(f, "({}∨{})", f1, f2),
            Formula::Implies(f1,f2) => write!(f, "({}→{})", f1,f2),
            Formula::Ifaif(f1,f2) => write!(f, "({}↔{})", f1,f2),  
            Formula::Close(quant, f1) => write!(f, "{}({})", quant, f1),                     
        }
    }    
}


