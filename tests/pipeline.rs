// Test di pipeline.rs: da insieme di formule a insieme di clausole.
// Lancia solo questo file con:  cargo test --test pipeline

use std::collections::BTreeSet;
use fol::pipeline::pipeline;
use fol::syntax::*;
use fol::syntax::Formula::*;
use fol::syntax::Quantifier::{Exists, Forall};
use fol::syntax::Term::{Func, Var};

#[test]
fn insieme_vuoto() {
    let insieme: BTreeSet<Formula> = BTreeSet::new();
    assert_eq!(pipeline(insieme).to_string(), "{}");
}

#[test]
fn implicazione() {
    let a = Func("a".to_string(), vec![]);
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(Implies(
        Box::new(Atomic(Atom { predicative: "P".to_string(), terms: vec![a.clone()] })),
        Box::new(Atomic(Atom { predicative: "Q".to_string(), terms: vec![a.clone()] })),
    ));
    assert_eq!(pipeline(insieme).to_string(), "{{Q(a) ∨ ¬P(a)}}");
}

#[test]
fn bicondizionale() {
    let a = Func("a".to_string(), vec![]);
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(Ifaif(
        Box::new(Atomic(Atom { predicative: "P".to_string(), terms: vec![a.clone()] })),
        Box::new(Atomic(Atom { predicative: "Q".to_string(), terms: vec![a.clone()] })),
    ));
    assert_eq!(pipeline(insieme).to_string(), "{{P(a) ∨ ¬Q(a)} ∧ {Q(a) ∨ ¬P(a)}}");
}

#[test]
fn negazione_di_bicondizionale() {
    let a = Func("a".to_string(), vec![]);
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(Not(Box::new(Ifaif(
        Box::new(Atomic(Atom { predicative: "P".to_string(), terms: vec![a.clone()] })),
        Box::new(Atomic(Atom { predicative: "Q".to_string(), terms: vec![a.clone()] })),
    ))));
    assert_eq!(pipeline(insieme).to_string(), "{{P(a) ∨ Q(a)} ∧ {P(a) ∨ ¬P(a)} ∧ {Q(a) ∨ ¬Q(a)} ∧ {¬P(a) ∨ ¬Q(a)}}");
}

#[test]
fn sillogismo() {
    let x = Var("x".to_string());
    let socrate = Func("socrate".to_string(), vec![]);
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(Close(
        Forall("x".to_string()),
        Box::new(Implies(
            Box::new(Atomic(Atom { predicative: "Uomo".to_string(), terms: vec![x.clone()] })),
            Box::new(Atomic(Atom { predicative: "Mortale".to_string(), terms: vec![x.clone()] })),
        )),
    ));
    insieme.insert(Atomic(Atom { predicative: "Uomo".to_string(), terms: vec![socrate.clone()] }));
    insieme.insert(Not(Box::new(Atomic(Atom { predicative: "Mortale".to_string(), terms: vec![socrate.clone()] }))));
    assert_eq!(pipeline(insieme).to_string(), "{{Mortale(x_0) ∨ ¬Uomo(x_0)} ∧ {Uomo(socrate)} ∧ {¬Mortale(socrate)}}");
}

#[test]
fn negazione_di_forall_diventa_costante() {
    let x = Var("x".to_string());
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(Not(Box::new(Close(
        Forall("x".to_string()),
        Box::new(Atomic(Atom { predicative: "P".to_string(), terms: vec![x.clone()] })),
    ))));
    assert_eq!(pipeline(insieme).to_string(), "{{¬P(sk_0)}}");
}

#[test]
fn quantificatore_dentro_or_con_and() {
    // (∀x (P(x) ∧ Q(x))) ∨ R(a)
    let x = Var("x".to_string());
    let a = Func("a".to_string(), vec![]);
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(Or(
        Box::new(Close(
            Forall("x".to_string()),
            Box::new(And(
                Box::new(Atomic(Atom { predicative: "P".to_string(), terms: vec![x.clone()] })),
                Box::new(Atomic(Atom { predicative: "Q".to_string(), terms: vec![x.clone()] })),
            )),
        )),
        Box::new(Atomic(Atom { predicative: "R".to_string(), terms: vec![a.clone()] })),
    ));
    assert_eq!(pipeline(insieme).to_string(), "{{P(x_0) ∨ R(a)} ∧ {Q(x_0) ∨ R(a)}}");
}

#[test]
fn forall_exists_e_exists_forall() {
    let x = Var("x".to_string());
    let y = Var("y".to_string());
    let mut insieme_1: BTreeSet<Formula> = BTreeSet::new();
    insieme_1.insert(Close(
        Forall("x".to_string()),
        Box::new(Close(Exists("y".to_string()), Box::new(Atomic(Atom { predicative: "Ama".to_string(), terms: vec![x.clone(), y.clone()] })))),
    ));
    let mut insieme_2: BTreeSet<Formula> = BTreeSet::new();
    insieme_2.insert(Close(
        Exists("y".to_string()),
        Box::new(Close(Forall("x".to_string()), Box::new(Atomic(Atom { predicative: "Ama".to_string(), terms: vec![x.clone(), y.clone()] })))),
    ));
    assert_eq!(pipeline(insieme_1).to_string(), "{{Ama(x_0,sk_0(x_0))}}");
    assert_eq!(pipeline(insieme_2).to_string(), "{{Ama(x_1,sk_0)}}");
}

#[test]
fn oscuramento() {
    // ∀x (P(x) → ∃x Q(x))
    let x = Var("x".to_string());
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(Close(
        Forall("x".to_string()),
        Box::new(Implies(
            Box::new(Atomic(Atom { predicative: "P".to_string(), terms: vec![x.clone()] })),
            Box::new(Close(Exists("x".to_string()), Box::new(Atomic(Atom { predicative: "Q".to_string(), terms: vec![x.clone()] })))),
        )),
    ));
    assert_eq!(pipeline(insieme).to_string(), "{{Q(sk_0(x_0)) ∨ ¬P(x_0)}}");
}

#[test]
fn contatori_condivisi_tra_formule() {
    let x = Var("x".to_string());
    let y = Var("y".to_string());
    let z = Var("z".to_string());
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(Close(
        Forall("x".to_string()),
        Box::new(Close(Exists("y".to_string()), Box::new(Atomic(Atom { predicative: "R".to_string(), terms: vec![x.clone(), y.clone()] })))),
    ));
    insieme.insert(Close(Exists("z".to_string()), Box::new(Atomic(Atom { predicative: "S".to_string(), terms: vec![z.clone()] }))));
    assert_eq!(pipeline(insieme).to_string(), "{{R(x_0,sk_0(x_0))} ∧ {S(sk_1)}}");
}

#[test]
fn formula_grande() {
    // ∀x ∀y (Ama(x,y) → ∃z (Ama(y,z) ∧ ¬Odia(x,z)))
    let x = Var("x".to_string());
    let y = Var("y".to_string());
    let z = Var("z".to_string());
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(Close(
        Forall("x".to_string()),
        Box::new(Close(
            Forall("y".to_string()),
            Box::new(Implies(
                Box::new(Atomic(Atom { predicative: "Ama".to_string(), terms: vec![x.clone(), y.clone()] })),
                Box::new(Close(
                    Exists("z".to_string()),
                    Box::new(And(
                        Box::new(Atomic(Atom { predicative: "Ama".to_string(), terms: vec![y.clone(), z.clone()] })),
                        Box::new(Not(Box::new(Atomic(Atom { predicative: "Odia".to_string(), terms: vec![x.clone(), z.clone()] })))),
                    )),
                )),
            )),
        )),
    ));
    assert_eq!(
        pipeline(insieme).to_string(),
        "{{Ama(x_1,sk_0(x_0,x_1)) ∨ ¬Ama(x_0,x_1)} ∧ {¬Ama(x_0,x_1) ∨ ¬Odia(x_0,sk_0(x_0,x_1))}}"
    );
}

#[test]
fn barbiere() {
    // ∃x ∀y (Rade(x,y) ↔ ¬Rade(y,y))
    let x = Var("x".to_string());
    let y = Var("y".to_string());
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(Close(
        Exists("x".to_string()),
        Box::new(Close(
            Forall("y".to_string()),
            Box::new(Ifaif(
                Box::new(Atomic(Atom { predicative: "Rade".to_string(), terms: vec![x.clone(), y.clone()] })),
                Box::new(Not(Box::new(Atomic(Atom { predicative: "Rade".to_string(), terms: vec![y.clone(), y.clone()] })))),
            )),
        )),
    ));
    assert_eq!(
        pipeline(insieme).to_string(),
        "{{Rade(x_1,x_1) ∨ Rade(sk_0,x_1)} ∧ {¬Rade(x_1,x_1) ∨ ¬Rade(sk_0,x_1)}}"
    );
}

#[test]
fn nessun_quantificatore_resta_nell_output() {
    // ogni nome nell'output è x_N, sk_N, una costante o un predicato: mai i nomi originali x, y
    let x = Var("x".to_string());
    let y = Var("y".to_string());
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(Close(
        Forall("x".to_string()),
        Box::new(Or(
            Box::new(Atomic(Atom { predicative: "P".to_string(), terms: vec![x.clone()] })),
            Box::new(Close(Exists("y".to_string()), Box::new(Atomic(Atom { predicative: "Q".to_string(), terms: vec![x.clone(), y.clone()] })))),
        )),
    ));
    let risultato = pipeline(insieme).to_string();
    assert!(!risultato.contains('∀') && !risultato.contains('∃'));
    assert!(!risultato.contains("(x)") && !risultato.contains(",y)"));
}
