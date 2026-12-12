// Test di normal_form.rs: eliminate_implies, push_negation, distribution_or, pull_quantifiers.
// Lancia solo questo file con:  cargo test --test normal_form

use fol::syntax::*;
use fol::syntax::Formula::*;
use fol::syntax::Quantifier::{Exists, Forall};
use fol::syntax::Term::Var;

// ---------------- eliminate_implies ----------------

#[test]
fn eliminate_implies_implicazione() {
    let p = Atomic(Atom { predicative: "P".to_string(), terms: vec![] });
    let q = Atomic(Atom { predicative: "Q".to_string(), terms: vec![] });
    let f = Implies(Box::new(p), Box::new(q));
    assert_eq!(f.eliminate_implies().to_string(), "(¬P∨Q)");
}

#[test]
fn eliminate_implies_bicondizionale() {
    let p = Atomic(Atom { predicative: "P".to_string(), terms: vec![] });
    let q = Atomic(Atom { predicative: "Q".to_string(), terms: vec![] });
    let f = Ifaif(Box::new(p), Box::new(q));
    assert_eq!(f.eliminate_implies().to_string(), "((¬P∨Q)∧(¬Q∨P))");
}

#[test]
fn eliminate_implies_annidata_e_sotto_quantificatore() {
    // ∀x (P(x) → (Q → P(x)))
    let px = Atomic(Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string())] });
    let q = Atomic(Atom { predicative: "Q".to_string(), terms: vec![] });
    let f = Close(
        Forall("x".to_string()),
        Box::new(Implies(Box::new(px.clone()), Box::new(Implies(Box::new(q), Box::new(px))))),
    );
    assert_eq!(f.eliminate_implies().to_string(), "∀x((¬P(x)∨(¬Q∨P(x))))");
}

#[test]
fn eliminate_implies_senza_implicazioni_non_cambia() {
    let p = Atomic(Atom { predicative: "P".to_string(), terms: vec![] });
    let q = Atomic(Atom { predicative: "Q".to_string(), terms: vec![] });
    let f = Not(Box::new(And(Box::new(p), Box::new(Or(Box::new(q.clone()), Box::new(q))))));
    assert_eq!(f.clone().eliminate_implies(), f);
}

// ---------------- push_negation ----------------

#[test]
fn push_negation_doppia_negazione() {
    let p = Atomic(Atom { predicative: "P".to_string(), terms: vec![] });
    let f = Not(Box::new(Not(Box::new(Not(Box::new(Not(Box::new(p.clone()))))))));
    assert_eq!(f.push_negation(), p);
}

#[test]
fn push_negation_de_morgan() {
    let p = Atomic(Atom { predicative: "P".to_string(), terms: vec![] });
    let q = Atomic(Atom { predicative: "Q".to_string(), terms: vec![] });
    let f_and = Not(Box::new(And(Box::new(p.clone()), Box::new(q.clone()))));
    let f_or = Not(Box::new(Or(Box::new(p), Box::new(q))));
    assert_eq!(f_and.push_negation().to_string(), "(¬P∨¬Q)");
    assert_eq!(f_or.push_negation().to_string(), "(¬P∧¬Q)");
}

#[test]
fn push_negation_sui_quantificatori() {
    let px = Atomic(Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string())] });
    let f1 = Not(Box::new(Close(Forall("x".to_string()), Box::new(px.clone()))));
    let f2 = Not(Box::new(Close(Exists("x".to_string()), Box::new(px))));
    assert_eq!(f1.push_negation().to_string(), "∃x(¬P(x))");
    assert_eq!(f2.push_negation().to_string(), "∀x(¬P(x))");
}

#[test]
fn push_negation_in_profondita() {
    // ¬∀x (P(x) ∧ ¬∃y Q(y))  ->  ∃x (¬P(x) ∨ ∃y Q(y))
    let px = Atomic(Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string())] });
    let qy = Atomic(Atom { predicative: "Q".to_string(), terms: vec![Var("y".to_string())] });
    let f = Not(Box::new(Close(
        Forall("x".to_string()),
        Box::new(And(Box::new(px), Box::new(Not(Box::new(Close(Exists("y".to_string()), Box::new(qy))))))),
    )));
    assert_eq!(f.push_negation().to_string(), "∃x((¬P(x)∨∃y(Q(y))))");
}

#[test]
#[should_panic]
fn push_negation_rifiuta_implies() {
    let p = Atomic(Atom { predicative: "P".to_string(), terms: vec![] });
    let f = Implies(Box::new(p.clone()), Box::new(p));
    let _ = f.push_negation();
}

#[test]
#[should_panic]
fn push_negation_rifiuta_ifaif_negato() {
    let p = Atomic(Atom { predicative: "P".to_string(), terms: vec![] });
    let f = Not(Box::new(Ifaif(Box::new(p.clone()), Box::new(p))));
    let _ = f.push_negation();
}

// ---------------- distribution_or ----------------

#[test]
fn distribution_or_and_a_sinistra() {
    let p = Atomic(Atom { predicative: "P".to_string(), terms: vec![] });
    let q = Atomic(Atom { predicative: "Q".to_string(), terms: vec![] });
    let r = Atomic(Atom { predicative: "R".to_string(), terms: vec![] });
    let f = Or(Box::new(And(Box::new(p), Box::new(q))), Box::new(r));
    assert_eq!(f.distribution_or().to_string(), "((P∨R)∧(Q∨R))");
}

#[test]
fn distribution_or_and_a_destra() {
    let p = Atomic(Atom { predicative: "P".to_string(), terms: vec![] });
    let q = Atomic(Atom { predicative: "Q".to_string(), terms: vec![] });
    let r = Atomic(Atom { predicative: "R".to_string(), terms: vec![] });
    let f = Or(Box::new(r), Box::new(And(Box::new(p), Box::new(q))));
    assert_eq!(f.distribution_or().to_string(), "((P∨R)∧(Q∨R))");
}

#[test]
fn distribution_or_doppia() {
    // (P ∧ Q) ∨ (R ∧ S): quattro disgiunzioni, nessun ∧ sotto un ∨
    let p = Atomic(Atom { predicative: "P".to_string(), terms: vec![] });
    let q = Atomic(Atom { predicative: "Q".to_string(), terms: vec![] });
    let r = Atomic(Atom { predicative: "R".to_string(), terms: vec![] });
    let s = Atomic(Atom { predicative: "S".to_string(), terms: vec![] });
    let f = Or(Box::new(And(Box::new(p), Box::new(q))), Box::new(And(Box::new(r), Box::new(s))));
    assert_eq!(f.distribution_or().to_string(), "(((R∨P)∧(S∨P))∧((R∨Q)∧(S∨Q)))");
}

#[test]
fn distribution_or_senza_and_non_cambia() {
    let p = Atomic(Atom { predicative: "P".to_string(), terms: vec![] });
    let q = Atomic(Atom { predicative: "Q".to_string(), terms: vec![] });
    let f = Or(Box::new(p), Box::new(Not(Box::new(q))));
    assert_eq!(f.clone().distribution_or(), f);
}

// ---------------- pull_quantifiers ----------------

#[test]
fn pull_quantifiers_senza_quantificatori() {
    let p = Atomic(Atom { predicative: "P".to_string(), terms: vec![] });
    let pnf = p.clone().pull_quantifiers();
    assert!(pnf.prefixes.is_empty());
    assert_eq!(pnf.formula, p);
}

#[test]
fn pull_quantifiers_ordine_forall_exists() {
    let pxy = Atomic(Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string()), Var("y".to_string())] });
    let f = Close(Forall("x".to_string()), Box::new(Close(Exists("y".to_string()), Box::new(pxy.clone()))));
    let pnf = f.pull_quantifiers();
    assert_eq!(pnf.prefixes, vec![Forall("x".to_string()), Exists("y".to_string())]);
    assert_eq!(pnf.formula, pxy);
}

#[test]
fn pull_quantifiers_ordine_exists_forall() {
    let pxy = Atomic(Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string()), Var("y".to_string())] });
    let f = Close(Exists("y".to_string()), Box::new(Close(Forall("x".to_string()), Box::new(pxy))));
    let pnf = f.pull_quantifiers();
    assert_eq!(pnf.prefixes, vec![Exists("y".to_string()), Forall("x".to_string())]);
}

#[test]
fn pull_quantifiers_da_and_prima_sinistra_poi_destra() {
    // (∀x P(x)) ∧ (∃y Q(y))  ->  [∀x, ∃y] (P(x) ∧ Q(y))
    let px = Atomic(Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string())] });
    let qy = Atomic(Atom { predicative: "Q".to_string(), terms: vec![Var("y".to_string())] });
    let f = And(
        Box::new(Close(Forall("x".to_string()), Box::new(px))),
        Box::new(Close(Exists("y".to_string()), Box::new(qy))),
    );
    let pnf = f.pull_quantifiers();
    assert_eq!(pnf.prefixes, vec![Forall("x".to_string()), Exists("y".to_string())]);
    assert_eq!(pnf.formula.to_string(), "(P(x)∧Q(y))");
}

#[test]
fn pull_quantifiers_da_or_annidato() {
    // ∀x (P(x) ∨ (∃y Q(y) ∧ ∀z R(z)))  ->  [∀x, ∃y, ∀z]
    let px = Atomic(Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string())] });
    let qy = Atomic(Atom { predicative: "Q".to_string(), terms: vec![Var("y".to_string())] });
    let rz = Atomic(Atom { predicative: "R".to_string(), terms: vec![Var("z".to_string())] });
    let f = Close(
        Forall("x".to_string()),
        Box::new(Or(
            Box::new(px),
            Box::new(And(
                Box::new(Close(Exists("y".to_string()), Box::new(qy))),
                Box::new(Close(Forall("z".to_string()), Box::new(rz))),
            )),
        )),
    );
    let pnf = f.pull_quantifiers();
    assert_eq!(pnf.prefixes, vec![Forall("x".to_string()), Exists("y".to_string()), Forall("z".to_string())]);
    assert_eq!(pnf.formula.to_string(), "(P(x)∨(Q(y)∧R(z)))");
}

#[test]
fn pull_quantifiers_lascia_i_letterali_negati() {
    let px = Atomic(Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string())] });
    let f = Close(Forall("x".to_string()), Box::new(Not(Box::new(px))));
    let pnf = f.pull_quantifiers();
    assert_eq!(pnf.prefixes, vec![Forall("x".to_string())]);
    assert_eq!(pnf.formula.to_string(), "¬P(x)");
}

#[test]
#[should_panic]
fn pull_quantifiers_rifiuta_implies() {
    let p = Atomic(Atom { predicative: "P".to_string(), terms: vec![] });
    let _ = Implies(Box::new(p.clone()), Box::new(p)).pull_quantifiers();
}
