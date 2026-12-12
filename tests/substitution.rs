// Test di substitution.rs: create_variable, term_substitution, formula_substitution,
// clause_substitution, new_sub_for_term, new_sub_for_clause, rename_clause_resolution.
// Lancia solo questo file con:  cargo test --test substitution

use fol::substitution::create_variable;
use fol::syntax::*;
use fol::syntax::Formula::*;
use fol::syntax::Quantifier::Forall;
use fol::syntax::Term::{Func, Var};

#[test]
fn create_variable_usa_prefisso_e_avanza() {
    let mut counter = 0;
    assert_eq!(create_variable(&mut counter, String::from("x_")), "x_0");
    assert_eq!(create_variable(&mut counter, String::from("sk_")), "sk_1");
    assert_eq!(create_variable(&mut counter, String::from("u_")), "u_2");
    assert_eq!(counter, 3);
}

#[test]
fn term_substitution_su_variabile_legata_e_libera() {
    let mut sub = Substitution::default();
    sub.subs.insert("x".to_string(), Func("a".to_string(), vec![]));
    assert_eq!(Var("x".to_string()).term_substitution(&sub), Func("a".to_string(), vec![]));
    assert_eq!(Var("y".to_string()).term_substitution(&sub), Var("y".to_string()));
}

#[test]
fn term_substitution_scende_nelle_funzioni() {
    let mut sub = Substitution::default();
    sub.subs.insert("x".to_string(), Func("a".to_string(), vec![]));
    let t = Func("f".to_string(), vec![Var("x".to_string()), Func("g".to_string(), vec![Var("x".to_string()), Var("y".to_string())])]);
    assert_eq!(t.term_substitution(&sub).to_string(), "f(a,g(a,y))");
}

#[test]
fn term_substitution_e_simultanea_non_a_catena() {
    // [x -> y, y -> a] applicata a f(x, y) deve dare f(y, a), non f(a, a)
    let mut sub = Substitution::default();
    sub.subs.insert("x".to_string(), Var("y".to_string()));
    sub.subs.insert("y".to_string(), Func("a".to_string(), vec![]));
    let t = Func("f".to_string(), vec![Var("x".to_string()), Var("y".to_string())]);
    assert_eq!(t.term_substitution(&sub).to_string(), "f(y,a)");
}

#[test]
fn sostituzione_vuota_non_cambia_niente() {
    let sub = Substitution::default();
    let t = Func("f".to_string(), vec![Var("x".to_string())]);
    assert_eq!(t.term_substitution(&sub), t);
}

#[test]
fn formula_substitution_mantiene_la_struttura() {
    let mut sub = Substitution::default();
    sub.subs.insert("x".to_string(), Func("a".to_string(), vec![]));
    let px = Atomic(Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string())] });
    let qx = Atomic(Atom { predicative: "Q".to_string(), terms: vec![Var("x".to_string())] });
    let f = Close(
        Forall("y".to_string()),
        Box::new(Ifaif(
            Box::new(Implies(Box::new(px.clone()), Box::new(Not(Box::new(qx.clone()))))),
            Box::new(Or(Box::new(px), Box::new(And(Box::new(qx.clone()), Box::new(qx))))),
        )),
    );
    assert_eq!(f.formula_substitution(&sub).to_string(), "∀y(((P(a)→¬Q(a))↔(P(a)∨(Q(a)∧Q(a)))))");
}

#[test]
fn clause_substitution_mantiene_i_segni() {
    let mut sub = Substitution::default();
    sub.subs.insert("x".to_string(), Func("a".to_string(), vec![]));
    let mut c = Clause::default();
    c.literals.insert(Literal::Plus(Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string())] }));
    c.literals.insert(Literal::Minus(Atom { predicative: "Q".to_string(), terms: vec![Var("x".to_string()), Var("y".to_string())] }));
    assert_eq!(c.clause_substitution(&sub).to_string(), "{P(a) ∨ ¬Q(a,y)}");
}

#[test]
fn clause_substitution_puo_fondere_letterali() {
    // {P(x), P(y)} con [x -> y] diventa {P(y)}
    let mut sub = Substitution::default();
    sub.subs.insert("x".to_string(), Var("y".to_string()));
    let mut c = Clause::default();
    c.literals.insert(Literal::Plus(Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string())] }));
    c.literals.insert(Literal::Plus(Atom { predicative: "P".to_string(), terms: vec![Var("y".to_string())] }));
    let risultato = c.clause_substitution(&sub);
    assert_eq!(risultato.literals.len(), 1);
    assert_eq!(risultato.to_string(), "{P(y)}");
}

#[test]
fn new_sub_for_term_stessa_variabile_stesso_nome() {
    // f(x, g(x, y)): x compare due volte, deve ricevere un solo nome
    let mut counter = 0;
    let mut sub = Substitution::default();
    let t = Func("f".to_string(), vec![Var("x".to_string()), Func("g".to_string(), vec![Var("x".to_string()), Var("y".to_string())])]);
    t.new_sub_for_term(&mut counter, &mut sub);
    assert_eq!(sub.subs.len(), 2);
    assert_eq!(counter, 2);
    assert_ne!(sub.subs.get("x"), sub.subs.get("y"));
}

#[test]
fn new_sub_for_term_costanti_ignorate() {
    let mut counter = 0;
    let mut sub = Substitution::default();
    let t = Func("sk_0".to_string(), vec![Func("a".to_string(), vec![])]);
    t.new_sub_for_term(&mut counter, &mut sub);
    assert!(sub.subs.is_empty());
    assert_eq!(counter, 0);
}

#[test]
fn new_sub_for_term_non_sovrascrive_legami_esistenti() {
    let mut counter = 5;
    let mut sub = Substitution::default();
    sub.subs.insert("x".to_string(), Var("u_0".to_string()));
    Var("x".to_string()).new_sub_for_term(&mut counter, &mut sub);
    assert_eq!(sub.subs.get("x"), Some(&Var("u_0".to_string())));
    assert_eq!(counter, 5);
}

#[test]
fn new_sub_for_clause_condivisa_tra_letterali() {
    // {P(x), ¬Q(f(x), y)}: x nei due letterali riceve lo stesso nome
    let mut counter = 0;
    let mut c = Clause::default();
    c.literals.insert(Literal::Plus(Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string())] }));
    c.literals.insert(Literal::Minus(Atom { predicative: "Q".to_string(), terms: vec![
        Func("f".to_string(), vec![Var("x".to_string())]),
        Var("y".to_string()),
    ] }));
    let sub = c.new_sub_for_clause(&mut counter);
    assert_eq!(sub.subs.len(), 2);
    assert_eq!(counter, 2);
}

#[test]
fn rename_clause_resolution_usa_prefisso_u() {
    let mut counter = 0;
    let mut c = Clause::default();
    c.literals.insert(Literal::Plus(Atom { predicative: "P".to_string(), terms: vec![Var("x_0".to_string())] }));
    c.literals.insert(Literal::Minus(Atom { predicative: "Q".to_string(), terms: vec![Var("x_0".to_string()), Func("a".to_string(), vec![])] }));
    let rinominata = c.rename_clause_resolution(&mut counter);
    assert_eq!(rinominata.to_string(), "{P(u_0) ∨ ¬Q(u_0,a)}");
    assert_eq!(counter, 1);
}

#[test]
fn rename_clause_resolution_due_copie_senza_variabili_comuni() {
    let mut counter = 0;
    let mut c = Clause::default();
    c.literals.insert(Literal::Plus(Atom { predicative: "R".to_string(), terms: vec![Var("x".to_string()), Var("y".to_string())] }));
    let copia_1 = c.rename_clause_resolution(&mut counter);
    let copia_2 = c.rename_clause_resolution(&mut counter);
    assert_eq!(copia_1.to_string(), "{R(u_0,u_1)}");
    assert_eq!(copia_2.to_string(), "{R(u_2,u_3)}");
    assert_eq!(counter, 4);
}

#[test]
fn rename_clause_resolution_non_modifica_l_originale() {
    let mut counter = 0;
    let mut c = Clause::default();
    c.literals.insert(Literal::Plus(Atom { predicative: "P".to_string(), terms: vec![Var("x".to_string())] }));
    let prima = c.clone();
    let _ = c.rename_clause_resolution(&mut counter);
    assert_eq!(c, prima);
}

#[test]
fn rename_clause_resolution_clausola_ground() {
    let mut counter = 0;
    let mut c = Clause::default();
    c.literals.insert(Literal::Plus(Atom { predicative: "P".to_string(), terms: vec![Func("a".to_string(), vec![])] }));
    assert_eq!(c.rename_clause_resolution(&mut counter), c);
    assert_eq!(counter, 0);
}
