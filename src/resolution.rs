
use std::collections::{BTreeSet, VecDeque};

use crate::{ resolution::FinalResult::{ Satisfiable, Unknown, Unsatisfiable}, syntax::{Clause, ClauseSet, Literal::{self, Minus, Plus}}, unification::unify};



pub enum FinalResult {
    Satisfiable,
    Unsatisfiable,
    Unknown,
}

impl ClauseSet {
    pub fn prover(self, limit_time: usize, limit_size: usize) -> FinalResult {
        let mut counter = 0;
        let mut clauses_set = ClauseSet::default();
        for clause in self.clauses.into_iter(){
            clauses_set.clauses.insert(clause.rename_clause_resolution(&mut counter)); // general rename

        }

        let mut fifo_vec: VecDeque<Clause> = VecDeque::new();
        let mut processed_set: BTreeSet<Clause> = BTreeSet::new();
        let mut iteration=0;

        for clause in clauses_set.clauses.iter(){
            fifo_vec.push_back(clause.clone());
        }

        while let Some(clause) = fifo_vec.pop_front(){
            if clause.literals.is_empty() {return Unsatisfiable;}
            if iteration > limit_time {return Unknown;}
            iteration +=1;
            if fifo_vec.len() + processed_set.len() > limit_size {return Unknown;}

            let factor_iter = clause.factorization().clauses;
            for factor in factor_iter.iter() {
                fifo_vec.push_back(factor.rename_clause_resolution(&mut counter));
            }

            for processed in processed_set.iter() {
                let resolvents_clause_set = resolvents(&clause, processed);
                for res_clause in resolvents_clause_set.clauses.iter(){
                    if res_clause.literals.is_empty() {return Unsatisfiable;}
                    fifo_vec.push_back(res_clause.rename_clause_resolution(&mut counter));
                }
            }
            let self_resolvent_set = resolvents(&clause, &clause.clone().rename_clause_resolution(&mut counter));

            for self_resolvent in self_resolvent_set.clauses.iter(){
                if self_resolvent.literals.is_empty() {return Unsatisfiable;}
                fifo_vec.push_back(self_resolvent.rename_clause_resolution(&mut counter));
            }
        
            processed_set.insert(clause);
            
        }
        Satisfiable
    }    
}

fn resolvents(clause_1: &Clause, clause_2: &Clause) -> ClauseSet {
    let mut resolvent_set = ClauseSet::default();
    let literals_1 = clause_1.literals.iter();
    
    for literal_1 in literals_1 {
        for literal_2 in clause_2.literals.iter() {
            match (literal_1, literal_2) {
                (Plus(atom_1), Minus(atom_2)) | (Minus(atom_1), Plus(atom_2)) =>  {
                    let op_sub = unify(atom_1, atom_2);
                    let sub = match op_sub {
                        Some(s) => s,
                        None => continue,                      
                    };
                    let mut resolvent_1 = clause_1.clone();
                    let mut resolvent_2 = clause_2.clone();
                    resolvent_1.literals.remove(literal_1);
                    resolvent_2.literals.remove(literal_2);
                    let mut res_sx = resolvent_1.clause_substitution(&sub);
                    let res_dx = resolvent_2.clause_substitution(&sub);
                    res_sx.literals.extend(res_dx.literals);
                    resolvent_set.clauses.insert(res_sx);
                },
                (_, _) => continue,             
            }
        }
    }
    resolvent_set
}

impl Clause {
    fn factorization(&self) -> ClauseSet {
        let mut factor_set = ClauseSet::default();
        let vec_literal: Vec<&Literal> = self.literals.iter().collect();
        for i in 0..vec_literal.len(){
            for j in i+1..vec_literal.len(){
                match (vec_literal[i], vec_literal[j]) {
                    (Plus(atom_1), Plus(atom_2)) | (Minus(atom_1), Minus(atom_2)) => {
                        let sub = match unify(atom_1, atom_2) {
                            Some(s) => s,
                            None => continue,                            
                        };
                        let new_factor = self.clone().clause_substitution(&sub);
                        factor_set.clauses.insert(new_factor);
                    },
                    (_,_) => continue,                    
                }
            }
        }
        factor_set
    }    
}