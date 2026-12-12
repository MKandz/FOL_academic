// Test di skolem.rs: to_skolem su formule già in forma prenessa (PNF).
// Lancia solo questo file con:  cargo test --test skolem

use fol::syntax::*;
use fol::syntax::Formula::*;
use fol::syntax::Quantifier::{Exists, Forall};
use fol::syntax::Term::Var;

#[test]
fn senza_quantificatori_non_cambia() {
    let mut counter = 0;
    let p = Atomic(Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string())] });
    let pnf = PNF { prefixes: vec![], formula: p.clone() };
    let risultato = pnf.to_skolem(&mut counter);
    assert!(risultato.prefixes.is_empty());
    assert_eq!(risultato.formula, p);
    assert_eq!(counter, 0);
}

#[test]
fn solo_universali_restano_variabili() {
    let mut counter = 0;
    let p = Atomic(Atom { predicative: "P".to_string(), terms: vec![Var("x_0".to_string()), Var("x_1".to_string())] });
    let pnf = PNF { prefixes: vec![Forall("x_0".to_string()), Forall("x_1".to_string())], formula: p.clone() };
    let risultato = pnf.to_skolem(&mut counter);
    assert!(risultato.prefixes.is_empty());
    assert_eq!(risultato.formula, p);
    assert_eq!(counter, 0);
}

#[test]
fn esistenziale_da_solo_diventa_costante() {
    let mut counter = 0;
    let p = Atomic(Atom { predicative: "P".to_string(), terms: vec![Var("x_0".to_string())] });
    let pnf = PNF { prefixes: vec![Exists("x_0".to_string())], formula: p };
    let risultato = pnf.to_skolem(&mut counter);
    assert!(risultato.prefixes.is_empty());
    assert_eq!(risultato.formula.to_string(), "P(sk_0)");
    assert_eq!(counter, 1);
}

#[test]
fn forall_exists_diventa_funzione() {
    let mut counter = 0;
    let p = Atomic(Atom { predicative: "Ama".to_string(), terms: vec![Var("x_0".to_string()), Var("x_1".to_string())] });
    let pnf = PNF { prefixes: vec![Forall("x_0".to_string()), Exists("x_1".to_string())], formula: p };
    assert_eq!(pnf.to_skolem(&mut counter).formula.to_string(), "Ama(x_0,sk_0(x_0))");
}

#[test]
fn exists_forall_resta_costante() {
    let mut counter = 0;
    let p = Atomic(Atom { predicative: "Ama".to_string(), terms: vec![Var("x_1".to_string()), Var("x_0".to_string())] });
    let pnf = PNF { prefixes: vec![Exists("x_0".to_string()), Forall("x_1".to_string())], formula: p };
    assert_eq!(pnf.to_skolem(&mut counter).formula.to_string(), "Ama(x_1,sk_0)");
}

#[test]
fn dipende_da_tutti_gli_universali_precedenti() {
    // ∀x_0 ∀x_1 ∃x_2 ∀x_3 ∃x_4 P(x_2, x_4)
    let mut counter = 0;
    let p = Atomic(Atom { predicative: "P".to_string(), terms: vec![Var("x_2".to_string()), Var("x_4".to_string())] });
    let pnf = PNF {
        prefixes: vec![
            Forall("x_0".to_string()), Forall("x_1".to_string()), Exists("x_2".to_string()),
            Forall("x_3".to_string()), Exists("x_4".to_string()),
        ],
        formula: p,
    };
    assert_eq!(pnf.to_skolem(&mut counter).formula.to_string(), "P(sk_0(x_0,x_1),sk_1(x_0,x_1,x_3))");
    assert_eq!(counter, 2);
}

#[test]
fn dipende_anche_dagli_universali_non_usati() {
    // ∀x_0 ∃x_1 Q(x_1): Q non usa x_0, ma sk dipende da x_0
    let mut counter = 0;
    let q = Atomic(Atom { predicative: "Q".to_string(), terms: vec![Var("x_1".to_string())] });
    let pnf = PNF { prefixes: vec![Forall("x_0".to_string()), Exists("x_1".to_string())], formula: q };
    assert_eq!(pnf.to_skolem(&mut counter).formula.to_string(), "Q(sk_0(x_0))");
}

#[test]
fn stessa_variabile_esistenziale_in_piu_punti() {
    // ∀x_0 ∃x_1 (P(x_0, x_1) ∧ ¬Q(x_1))
    let mut counter = 0;
    let f = And(
        Box::new(Atomic(Atom { predicative: "P".to_string(), terms: vec![Var("x_0".to_string()), Var("x_1".to_string())] })),
        Box::new(Not(Box::new(Atomic(Atom { predicative: "Q".to_string(), terms: vec![Var("x_1".to_string())] })))),
    );
    let pnf = PNF { prefixes: vec![Forall("x_0".to_string()), Exists("x_1".to_string())], formula: f };
    assert_eq!(pnf.to_skolem(&mut counter).formula.to_string(), "(P(x_0,sk_0(x_0))∧¬Q(sk_0(x_0)))");
    assert_eq!(counter, 1);
}

#[test]
fn contatore_condiviso_tra_formule() {
    let mut counter = 0;
    let p = Atomic(Atom { predicative: "P".to_string(), terms: vec![Var("x_0".to_string())] });
    let q = Atomic(Atom { predicative: "Q".to_string(), terms: vec![Var("x_1".to_string())] });
    let pnf_1 = PNF { prefixes: vec![Exists("x_0".to_string())], formula: p };
    let pnf_2 = PNF { prefixes: vec![Exists("x_1".to_string())], formula: q };
    assert_eq!(pnf_1.to_skolem(&mut counter).formula.to_string(), "P(sk_0)");
    assert_eq!(pnf_2.to_skolem(&mut counter).formula.to_string(), "Q(sk_1)");
    assert_eq!(counter, 2);
}

#[test]
fn variabile_libera_non_toccata() {
    let mut counter = 0;
    let p = Atomic(Atom { predicative: "R".to_string(), terms: vec![Var("x_0".to_string()), Var("z".to_string())] });
    let pnf = PNF { prefixes: vec![Exists("x_0".to_string())], formula: p };
    assert_eq!(pnf.to_skolem(&mut counter).formula.to_string(), "R(sk_0,z)");
}
