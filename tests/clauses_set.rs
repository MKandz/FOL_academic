// Test di clauses_set.rs: to_clause_set (da forma di Skolem a insieme di clausole).
// Lancia solo questo file con:  cargo test --test clauses_set

use fol::syntax::*;
use fol::syntax::Formula::*;
use fol::syntax::Quantifier::Forall;
use fol::syntax::Term::Var;

#[test]
fn atomo_singolo() {
    let p = Atomic(Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string())] });
    let pnf = PNF { prefixes: vec![], formula: p };
    assert_eq!(pnf.to_clause_set().to_string(), "{{P(x)}}");
}

#[test]
fn letterale_negato() {
    let p = Atomic(Atom { predicative: "P".to_string(), terms: vec![] });
    let pnf = PNF { prefixes: vec![], formula: Not(Box::new(p)) };
    assert_eq!(pnf.to_clause_set().to_string(), "{{¬P}}");
}

#[test]
fn disgiunzione_diventa_una_clausola() {
    let p = Atomic(Atom { predicative: "P".to_string(), terms: vec![] });
    let q = Atomic(Atom { predicative: "Q".to_string(), terms: vec![] });
    let r = Atomic(Atom { predicative: "R".to_string(), terms: vec![] });
    let f = Or(Box::new(p), Box::new(Or(Box::new(Not(Box::new(q))), Box::new(r))));
    let insieme = PNF { prefixes: vec![], formula: f }.to_clause_set();
    assert_eq!(insieme.clauses.len(), 1);
    assert_eq!(insieme.to_string(), "{{P ∨ R ∨ ¬Q}}");
}

#[test]
fn congiunzione_diventa_piu_clausole() {
    let p = Atomic(Atom { predicative: "P".to_string(), terms: vec![] });
    let q = Atomic(Atom { predicative: "Q".to_string(), terms: vec![] });
    let r = Atomic(Atom { predicative: "R".to_string(), terms: vec![] });
    let f = And(Box::new(p), Box::new(And(Box::new(q), Box::new(Not(Box::new(r))))));
    let insieme = PNF { prefixes: vec![], formula: f }.to_clause_set();
    assert_eq!(insieme.clauses.len(), 3);
    assert_eq!(insieme.to_string(), "{{P} ∧ {Q} ∧ {¬R}}");
}

#[test]
fn distribuisce_prima_di_estrarre() {
    // (P ∧ Q) ∨ R  ->  {P ∨ R}, {Q ∨ R}
    let p = Atomic(Atom { predicative: "P".to_string(), terms: vec![] });
    let q = Atomic(Atom { predicative: "Q".to_string(), terms: vec![] });
    let r = Atomic(Atom { predicative: "R".to_string(), terms: vec![] });
    let f = Or(Box::new(And(Box::new(p), Box::new(q))), Box::new(r));
    assert_eq!(PNF { prefixes: vec![], formula: f }.to_clause_set().to_string(), "{{P ∨ R} ∧ {Q ∨ R}}");
}

#[test]
fn letterali_duplicati_si_fondono() {
    let p = Atomic(Atom { predicative: "P".to_string(), terms: vec![] });
    let f = Or(Box::new(p.clone()), Box::new(p));
    assert_eq!(PNF { prefixes: vec![], formula: f }.to_clause_set().to_string(), "{{P}}");
}

#[test]
fn clausole_duplicate_si_fondono() {
    // (P ∨ Q) ∧ (Q ∨ P): la stessa clausola
    let p = Atomic(Atom { predicative: "P".to_string(), terms: vec![] });
    let q = Atomic(Atom { predicative: "Q".to_string(), terms: vec![] });
    let f = And(
        Box::new(Or(Box::new(p.clone()), Box::new(q.clone()))),
        Box::new(Or(Box::new(q), Box::new(p))),
    );
    let insieme = PNF { prefixes: vec![], formula: f }.to_clause_set();
    assert_eq!(insieme.clauses.len(), 1);
}

#[test]
fn tautologia_resta() {
    // P ∨ ¬P: nessuna ottimizzazione, la clausola rimane
    let p = Atomic(Atom { predicative: "P".to_string(), terms: vec![] });
    let f = Or(Box::new(p.clone()), Box::new(Not(Box::new(p))));
    assert_eq!(PNF { prefixes: vec![], formula: f }.to_clause_set().to_string(), "{{P ∨ ¬P}}");
}

#[test]
#[should_panic]
fn rifiuta_prefisso_non_vuoto() {
    let p = Atomic(Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string())] });
    let _ = PNF { prefixes: vec![Forall("x".to_string())], formula: p }.to_clause_set();
}

#[test]
#[should_panic]
fn rifiuta_negazione_non_su_atomo() {
    let p = Atomic(Atom { predicative: "P".to_string(), terms: vec![] });
    let q = Atomic(Atom { predicative: "Q".to_string(), terms: vec![] });
    let f = Not(Box::new(Or(Box::new(p), Box::new(q))));
    let _ = PNF { prefixes: vec![], formula: f }.to_clause_set();
}
