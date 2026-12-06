use std::collections::BTreeSet;

use crate::syntax::{ClauseSet, Formula};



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