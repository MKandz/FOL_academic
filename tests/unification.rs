// Test di unification.rs: unify (e, attraverso di lei, martelli e contains_var).
// Lancia solo questo file con:  cargo test --test unification

use fol::syntax::*;
use fol::syntax::Term::{Func, Var};
use fol::unification::unify;

// Controlla che `sub` sia un unificatore dei due atomi e che sia idempotente.
fn check_unifier(a1: &Atom, a2: &Atom, sub: &Substitution) {
    let mut t1: Vec<Term> = Vec::new();
    for t in a1.terms.iter() { t1.push(t.term_substitution(sub)); }
    let mut t2: Vec<Term> = Vec::new();
    for t in a2.terms.iter() { t2.push(t.term_substitution(sub)); }
    assert_eq!(t1, t2, "dopo la sostituzione gli atomi devono essere uguali");
    for (_, valore) in sub.subs.iter() {
        assert_eq!(&valore.term_substitution(sub), valore, "sostituzione non idempotente su {}", valore);
    }
}

#[test]
fn atomi_identici_senza_variabili() {
    let a1 = Atom { predicative: "P".to_string(), terms: vec![Func("a".to_string(), vec![])] };
    let a2 = a1.clone();
    assert!(unify(&a1, &a2).expect("deve unificare").subs.is_empty());
}

#[test]
fn variabile_contro_costante() {
    let a1 = Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string())] };
    let a2 = Atom { predicative: "P".to_string(), terms: vec![Func("a".to_string(), vec![])] };
    let sub = unify(&a1, &a2).expect("deve unificare");
    check_unifier(&a1, &a2, &sub);
    assert_eq!(sub.subs.len(), 1);
    assert_eq!(sub.subs.get("x"), Some(&Func("a".to_string(), vec![])));
}

#[test]
fn costante_contro_variabile() {
    let a1 = Atom { predicative: "P".to_string(), terms: vec![Func("a".to_string(), vec![])] };
    let a2 = Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string())] };
    let sub = unify(&a1, &a2).expect("deve unificare");
    check_unifier(&a1, &a2, &sub);
    assert_eq!(sub.subs.get("x"), Some(&Func("a".to_string(), vec![])));
}

#[test]
fn due_variabili_diverse() {
    let a1 = Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string())] };
    let a2 = Atom { predicative: "P".to_string(), terms: vec![Var("y".to_string())] };
    let sub = unify(&a1, &a2).expect("deve unificare");
    check_unifier(&a1, &a2, &sub);
    assert_eq!(sub.subs.len(), 1);
}

#[test]
fn stessa_variabile_non_crea_legami() {
    let a1 = Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string())] };
    let a2 = a1.clone();
    assert!(unify(&a1, &a2).expect("deve unificare").subs.is_empty());
}

#[test]
fn costanti_diverse_falliscono() {
    let a1 = Atom { predicative: "P".to_string(), terms: vec![Func("a".to_string(), vec![])] };
    let a2 = Atom { predicative: "P".to_string(), terms: vec![Func("b".to_string(), vec![])] };
    assert_eq!(unify(&a1, &a2), None);
}

#[test]
fn predicati_diversi_falliscono() {
    let a1 = Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string())] };
    let a2 = Atom { predicative: "Q".to_string(), terms: vec![Var("x".to_string())] };
    assert_eq!(unify(&a1, &a2), None);
}

#[test]
fn arita_diversa_fallisce() {
    let a1 = Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string())] };
    let a2 = Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string()), Var("y".to_string())] };
    assert_eq!(unify(&a1, &a2), None);
    assert_eq!(unify(&a2, &a1), None);
}

#[test]
fn predicati_senza_argomenti() {
    let p1 = Atom { predicative: "P".to_string(), terms: vec![] };
    let p2 = Atom { predicative: "P".to_string(), terms: vec![] };
    let q = Atom { predicative: "Q".to_string(), terms: vec![] };
    assert!(unify(&p1, &p2).expect("deve unificare").subs.is_empty());
    assert_eq!(unify(&p1, &q), None);
}

#[test]
fn stessa_variabile_due_valori_diversi() {
    // P(x, x) contro P(a, b)
    let x = Var("x".to_string());
    let a1 = Atom { predicative: "P".to_string(), terms: vec![x.clone(), x.clone()] };
    let a2 = Atom { predicative: "P".to_string(), terms: vec![Func("a".to_string(), vec![]), Func("b".to_string(), vec![])] };
    assert_eq!(unify(&a1, &a2), None);
}

#[test]
fn stessa_variabile_stesso_valore() {
    // P(x, x) contro P(a, a)
    let x = Var("x".to_string());
    let a = Func("a".to_string(), vec![]);
    let a1 = Atom { predicative: "P".to_string(), terms: vec![x.clone(), x.clone()] };
    let a2 = Atom { predicative: "P".to_string(), terms: vec![a.clone(), a.clone()] };
    let sub = unify(&a1, &a2).expect("deve unificare");
    check_unifier(&a1, &a2, &sub);
    assert_eq!(sub.subs.len(), 1);
    assert_eq!(sub.subs.get("x"), Some(&a));
}

#[test]
fn funzioni_annidate() {
    // P(x, f(y)) contro P(a, f(g(z)))
    let a1 = Atom { predicative: "P".to_string(), terms: vec![
        Var("x".to_string()),
        Func("f".to_string(), vec![Var("y".to_string())]),
    ] };
    let a2 = Atom { predicative: "P".to_string(), terms: vec![
        Func("a".to_string(), vec![]),
        Func("f".to_string(), vec![Func("g".to_string(), vec![Var("z".to_string())])]),
    ] };
    let sub = unify(&a1, &a2).expect("deve unificare");
    check_unifier(&a1, &a2, &sub);
    assert_eq!(sub.subs.len(), 2);
    assert_eq!(sub.subs.get("x"), Some(&Func("a".to_string(), vec![])));
    assert_eq!(sub.subs.get("y"), Some(&Func("g".to_string(), vec![Var("z".to_string())])));
}

#[test]
fn nomi_di_funzione_diversi_falliscono() {
    let a1 = Atom { predicative: "P".to_string(), terms: vec![Func("f".to_string(), vec![Var("x".to_string())])] };
    let a2 = Atom { predicative: "P".to_string(), terms: vec![Func("g".to_string(), vec![Var("x".to_string())])] };
    assert_eq!(unify(&a1, &a2), None);
}

#[test]
fn arita_di_funzione_diversa_fallisce() {
    let a1 = Atom { predicative: "P".to_string(), terms: vec![Func("f".to_string(), vec![Var("x".to_string())])] };
    let a2 = Atom { predicative: "P".to_string(), terms: vec![Func("f".to_string(), vec![Var("x".to_string()), Var("y".to_string())])] };
    assert_eq!(unify(&a1, &a2), None);
}

#[test]
fn occurs_check_diretto() {
    // P(x) contro P(f(x))
    let a1 = Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string())] };
    let a2 = Atom { predicative: "P".to_string(), terms: vec![Func("f".to_string(), vec![Var("x".to_string())])] };
    assert_eq!(unify(&a1, &a2), None);
    assert_eq!(unify(&a2, &a1), None);
}

#[test]
fn occurs_check_in_profondita() {
    // P(x) contro P(f(a, g(x)))
    let a1 = Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string())] };
    let a2 = Atom { predicative: "P".to_string(), terms: vec![Func("f".to_string(), vec![
        Func("a".to_string(), vec![]),
        Func("g".to_string(), vec![Var("x".to_string())]),
    ])] };
    assert_eq!(unify(&a1, &a2), None);
}

#[test]
fn occurs_check_indiretto_su_due_argomenti() {
    // P(x, y) contro P(f(y), g(x)): x = f(y), y = g(x)  =>  x = f(g(x)), impossibile
    let a1 = Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string()), Var("y".to_string())] };
    let a2 = Atom { predicative: "P".to_string(), terms: vec![
        Func("f".to_string(), vec![Var("y".to_string())]),
        Func("g".to_string(), vec![Var("x".to_string())]),
    ] };
    assert_eq!(unify(&a1, &a2), None);
}

#[test]
fn propagazione_del_legame() {
    // P(x, g(x)) contro P(a, y): x = a, y = g(a)
    let a = Func("a".to_string(), vec![]);
    let a1 = Atom { predicative: "P".to_string(), terms: vec![
        Var("x".to_string()),
        Func("g".to_string(), vec![Var("x".to_string())]),
    ] };
    let a2 = Atom { predicative: "P".to_string(), terms: vec![a.clone(), Var("y".to_string())] };
    let sub = unify(&a1, &a2).expect("deve unificare");
    check_unifier(&a1, &a2, &sub);
    assert_eq!(sub.subs.get("x"), Some(&a));
    assert_eq!(sub.subs.get("y"), Some(&Func("g".to_string(), vec![a.clone()])));
}

#[test]
fn catena_di_variabili() {
    // P(x, y, z) contro P(y, z, a): tutte e tre diventano a
    let a = Func("a".to_string(), vec![]);
    let a1 = Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string()), Var("y".to_string()), Var("z".to_string())] };
    let a2 = Atom { predicative: "P".to_string(), terms: vec![Var("y".to_string()), Var("z".to_string()), a.clone()] };
    let sub = unify(&a1, &a2).expect("deve unificare");
    check_unifier(&a1, &a2, &sub);
    assert_eq!(sub.subs.get("x"), Some(&a));
    assert_eq!(sub.subs.get("y"), Some(&a));
    assert_eq!(sub.subs.get("z"), Some(&a));
}

#[test]
fn propagazione_su_termini_annidati() {
    // P(f(x, g(y)), h(z)) contro P(f(g(z), g(a)), h(b)): z = b, x = g(b), y = a
    let a = Func("a".to_string(), vec![]);
    let b = Func("b".to_string(), vec![]);
    let a1 = Atom { predicative: "P".to_string(), terms: vec![
        Func("f".to_string(), vec![Var("x".to_string()), Func("g".to_string(), vec![Var("y".to_string())])]),
        Func("h".to_string(), vec![Var("z".to_string())]),
    ] };
    let a2 = Atom { predicative: "P".to_string(), terms: vec![
        Func("f".to_string(), vec![Func("g".to_string(), vec![Var("z".to_string())]), Func("g".to_string(), vec![a.clone()])]),
        Func("h".to_string(), vec![b.clone()]),
    ] };
    let sub = unify(&a1, &a2).expect("deve unificare");
    check_unifier(&a1, &a2, &sub);
    assert_eq!(sub.subs.get("x"), Some(&Func("g".to_string(), vec![b.clone()])));
    assert_eq!(sub.subs.get("y"), Some(&a));
    assert_eq!(sub.subs.get("z"), Some(&b));
}

#[test]
fn variabile_condivisa_tra_i_due_atomi() {
    // P(x, f(x)) contro P(f(y), z): x = f(y), z = f(f(y))
    let a1 = Atom { predicative: "P".to_string(), terms: vec![
        Var("x".to_string()),
        Func("f".to_string(), vec![Var("x".to_string())]),
    ] };
    let a2 = Atom { predicative: "P".to_string(), terms: vec![
        Func("f".to_string(), vec![Var("y".to_string())]),
        Var("z".to_string()),
    ] };
    let sub = unify(&a1, &a2).expect("deve unificare");
    check_unifier(&a1, &a2, &sub);
    let f_y = Func("f".to_string(), vec![Var("y".to_string())]);
    assert_eq!(sub.subs.get("x"), Some(&f_y));
    assert_eq!(sub.subs.get("z"), Some(&Func("f".to_string(), vec![f_y.clone()])));
}

#[test]
fn variabili_incrociate() {
    // P(x, y) contro P(y, x): basta un solo legame
    let a1 = Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string()), Var("y".to_string())] };
    let a2 = Atom { predicative: "P".to_string(), terms: vec![Var("y".to_string()), Var("x".to_string())] };
    let sub = unify(&a1, &a2).expect("deve unificare");
    check_unifier(&a1, &a2, &sub);
    assert_eq!(sub.subs.len(), 1);
}

#[test]
fn stesso_esito_nei_due_ordini() {
    let a1 = Atom { predicative: "P".to_string(), terms: vec![
        Var("x".to_string()),
        Func("f".to_string(), vec![Var("y".to_string())]),
    ] };
    let a2 = Atom { predicative: "P".to_string(), terms: vec![
        Func("a".to_string(), vec![]),
        Func("f".to_string(), vec![Func("b".to_string(), vec![])]),
    ] };
    let r1 = unify(&a1, &a2).expect("deve unificare");
    let r2 = unify(&a2, &a1).expect("deve unificare");
    check_unifier(&a1, &a2, &r1);
    check_unifier(&a2, &a1, &r2);
}
