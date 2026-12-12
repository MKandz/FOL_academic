// Test di fresh_var.rs: rinomina delle variabili legate con il prefisso x_.
// Lancia solo questo file con:  cargo test --test fresh_var

use fol::syntax::*;
use fol::syntax::Formula::*;
use fol::syntax::Quantifier::{Exists, Forall};
use fol::syntax::Term::{Func, Var};

#[test]
fn formula_senza_quantificatori_non_cambia() {
    let mut counter = 0;
    let f = And(
        Box::new(Atomic(Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string())] })),
        Box::new(Atomic(Atom { predicative: "Q".to_string(), terms: vec![Func("a".to_string(), vec![])] })),
    );
    assert_eq!(f.clone().fresh_var(&mut counter), f);
    assert_eq!(counter, 0);
}

#[test]
fn un_quantificatore() {
    let mut counter = 0;
    let f = Close(Forall("x".to_string()), Box::new(Atomic(Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string())] })));
    assert_eq!(f.fresh_var(&mut counter).to_string(), "∀x_0(P(x_0))");
    assert_eq!(counter, 1);
}

#[test]
fn variabile_libera_non_toccata() {
    let mut counter = 0;
    let f = Close(
        Exists("x".to_string()),
        Box::new(Atomic(Atom { predicative: "R".to_string(), terms: vec![Var("x".to_string()), Var("z".to_string())] })),
    );
    assert_eq!(f.fresh_var(&mut counter).to_string(), "∃x_0(R(x_0,z))");
}

#[test]
fn quantificatori_annidati() {
    let mut counter = 0;
    let f = Close(
        Forall("x".to_string()),
        Box::new(Close(
            Exists("y".to_string()),
            Box::new(Atomic(Atom { predicative: "Ama".to_string(), terms: vec![Var("x".to_string()), Var("y".to_string())] })),
        )),
    );
    assert_eq!(f.fresh_var(&mut counter).to_string(), "∀x_0(∃x_1(Ama(x_0,x_1)))");
    assert_eq!(counter, 2);
}

#[test]
fn stesso_nome_in_due_rami_diventa_diverso() {
    // (∀x P(x)) ∧ (∃x Q(x))
    let mut counter = 0;
    let f = And(
        Box::new(Close(Forall("x".to_string()), Box::new(Atomic(Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string())] })))),
        Box::new(Close(Exists("x".to_string()), Box::new(Atomic(Atom { predicative: "Q".to_string(), terms: vec![Var("x".to_string())] })))),
    );
    assert_eq!(f.fresh_var(&mut counter).to_string(), "(∀x_0(P(x_0))∧∃x_1(Q(x_1)))");
}

#[test]
fn oscuramento_della_variabile() {
    // ∀x (P(x) ∨ ∃x Q(x)): la x interna è un'altra variabile
    let mut counter = 0;
    let f = Close(
        Forall("x".to_string()),
        Box::new(Or(
            Box::new(Atomic(Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string())] })),
            Box::new(Close(Exists("x".to_string()), Box::new(Atomic(Atom { predicative: "Q".to_string(), terms: vec![Var("x".to_string())] })))),
        )),
    );
    assert_eq!(f.fresh_var(&mut counter).to_string(), "∀x_0((P(x_0)∨∃x_1(Q(x_1))))");
}

#[test]
fn dopo_l_oscuramento_torna_la_variabile_esterna() {
    // ∀x ((∃x Q(x)) ∧ P(x)): la P(x) dopo il blocco interno è di nuovo la x esterna
    let mut counter = 0;
    let f = Close(
        Forall("x".to_string()),
        Box::new(And(
            Box::new(Close(Exists("x".to_string()), Box::new(Atomic(Atom { predicative: "Q".to_string(), terms: vec![Var("x".to_string())] })))),
            Box::new(Atomic(Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string())] })),
        )),
    );
    assert_eq!(f.fresh_var(&mut counter).to_string(), "∀x_0((∃x_1(Q(x_1))∧P(x_0)))");
}

#[test]
fn rinomina_dentro_termini_annidati() {
    let mut counter = 0;
    let f = Close(
        Forall("x".to_string()),
        Box::new(Atomic(Atom { predicative: "P".to_string(), terms: vec![
            Func("f".to_string(), vec![Var("x".to_string()), Func("g".to_string(), vec![Var("x".to_string())])]),
        ] })),
    );
    assert_eq!(f.fresh_var(&mut counter).to_string(), "∀x_0(P(f(x_0,g(x_0))))");
}

#[test]
fn implies_e_ifaif_mantengono_il_connettivo() {
    let mut counter = 0;
    let px = Atomic(Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string())] });
    let qx = Atomic(Atom { predicative: "Q".to_string(), terms: vec![Var("x".to_string())] });
    let f = Close(
        Forall("x".to_string()),
        Box::new(Implies(Box::new(px.clone()), Box::new(Ifaif(Box::new(qx), Box::new(Not(Box::new(px))))))),
    );
    assert_eq!(f.fresh_var(&mut counter).to_string(), "∀x_0((P(x_0)→(Q(x_0)↔¬P(x_0))))");
}

#[test]
fn contatore_condiviso_tra_due_chiamate() {
    let mut counter = 0;
    let f = Close(Forall("x".to_string()), Box::new(Atomic(Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string())] })));
    assert_eq!(f.clone().fresh_var(&mut counter).to_string(), "∀x_0(P(x_0))");
    assert_eq!(f.fresh_var(&mut counter).to_string(), "∀x_1(P(x_1))");
    assert_eq!(counter, 2);
}
