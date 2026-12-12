// Test di syntax.rs: stampa (Display) di termini, atomi, letterali, clausole, insiemi e formule.
// Lancia solo questo file con:  cargo test --test syntax

use std::collections::BTreeSet;
use fol::syntax::*;
use fol::syntax::Formula::*;
use fol::syntax::Quantifier::{Exists, Forall};
use fol::syntax::Term::{Func, Var};

#[test]
fn stampa_variabile_e_costante() {
    assert_eq!(Var("x".to_string()).to_string(), "x");
    assert_eq!(Func("a".to_string(), vec![]).to_string(), "a");
}

#[test]
fn stampa_funzione_annidata() {
    let t = Func("f".to_string(), vec![
        Var("x".to_string()),
        Func("g".to_string(), vec![Func("a".to_string(), vec![]), Var("y".to_string())]),
    ]);
    assert_eq!(t.to_string(), "f(x,g(a,y))");
}

#[test]
fn stampa_atomi() {
    let senza_argomenti = Atom { predicative: "P".to_string(), terms: vec![] };
    let con_argomenti = Atom { predicative: "Ama".to_string(), terms: vec![Var("x".to_string()), Func("a".to_string(), vec![])] };
    assert_eq!(senza_argomenti.to_string(), "P");
    assert_eq!(con_argomenti.to_string(), "Ama(x,a)");
}

#[test]
fn stampa_letterali() {
    let p = Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string())] };
    assert_eq!(Literal::Plus(p.clone()).to_string(), "P(x)");
    assert_eq!(Literal::Minus(p).to_string(), "¬P(x)");
}

#[test]
fn stampa_clausola_vuota() {
    assert_eq!(Clause::default().to_string(), "□");
}

#[test]
fn stampa_clausola_con_piu_letterali() {
    let p = Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string())] };
    let q = Atom { predicative: "Q".to_string(), terms: vec![Var("x".to_string())] };
    let mut c = Clause::default();
    c.literals.insert(Literal::Minus(q));
    c.literals.insert(Literal::Plus(p));
    // ordine del BTreeSet: Plus prima di Minus
    assert_eq!(c.to_string(), "{P(x) ∨ ¬Q(x)}");
}

#[test]
fn stampa_insiemi_di_clausole() {
    assert_eq!(ClauseSet::default().to_string(), "{}");

    let p = Atom { predicative: "P".to_string(), terms: vec![] };
    let q = Atom { predicative: "Q".to_string(), terms: vec![] };
    let mut c1 = Clause::default();
    c1.literals.insert(Literal::Plus(p));
    let mut c2 = Clause::default();
    c2.literals.insert(Literal::Minus(q));
    let mut insieme = ClauseSet::default();
    insieme.clauses.insert(c1);
    insieme.clauses.insert(c2);
    assert_eq!(insieme.to_string(), "{{P} ∧ {¬Q}}");
}

#[test]
fn clausola_non_contiene_duplicati() {
    let p = Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string())] };
    let mut c = Clause::default();
    c.literals.insert(Literal::Plus(p.clone()));
    c.literals.insert(Literal::Plus(p));
    assert_eq!(c.literals.len(), 1);
}

#[test]
fn stampa_quantificatori() {
    assert_eq!(Forall("x".to_string()).to_string(), "∀x");
    assert_eq!(Exists("y".to_string()).to_string(), "∃y");
}

#[test]
fn stampa_formula_con_tutti_i_connettivi() {
    let p = Atomic(Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string())] });
    let q = Atomic(Atom { predicative: "Q".to_string(), terms: vec![] });
    let f = Close(
        Forall("x".to_string()),
        Box::new(Implies(
            Box::new(And(Box::new(p.clone()), Box::new(Not(Box::new(q.clone()))))),
            Box::new(Ifaif(Box::new(q.clone()), Box::new(Or(Box::new(p), Box::new(q))))),
        )),
    );
    assert_eq!(f.to_string(), "∀x(((P(x)∧¬Q)→(Q↔(P(x)∨Q))))");
}

#[test]
fn insieme_di_formule_fonde_le_uguali() {
    let p = Atomic(Atom { predicative: "P".to_string(), terms: vec![] });
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(p.clone());
    insieme.insert(p);
    assert_eq!(insieme.len(), 1);
}
