

use std::collections::BTreeSet;

use crate::{resolution::FinalResult::{ self, Satisfiable, Unknown, Unsatisfiable}, syntax::{ClauseSet, Formula::{self, Not}}};



pub fn pipeline(formula_set:BTreeSet<Formula>) -> ClauseSet {
    let mut final_clause_set = ClauseSet::default();
    let mut var_counter = 0;
    let mut func_counter = 0;
    for formula in formula_set {
        let new_clause_set = formula.eliminate_implies().push_negation().fresh_var(&mut var_counter).pull_quantifiers().to_skolem(&mut func_counter).to_clause_set();
        final_clause_set.clauses.extend(new_clause_set.clauses);
    }
    final_clause_set
}

pub fn theorem_prover(hypothesis:BTreeSet<Formula>, thesis: Formula, limit_time: usize, limit_size: usize) -> FinalResult{
    let negation_thesis = Not(Box::new(thesis));
    let mut formula_set = hypothesis;
    formula_set.insert(negation_thesis);
    let final_result = pipeline(formula_set).prover(limit_time, limit_size);
    match final_result {
        Unknown => println!("Exceeded limit"),
        Satisfiable => println!("Theorem cannot be proven from the hypotheses"),
        Unsatisfiable => println!("Theorem is proven"),      
    }
    final_result
}