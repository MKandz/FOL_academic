use std::collections::BTreeSet;

// Adatta questi import ai percorsi reali del tuo pacchetto.
use fol::pipeline::theorem_prover;
use fol::resolution::FinalResult;
use fol::syntax::*;

// ASSUNZIONI SULLA TUA SINTASSI (controllale):
// - theorem_prover(hypothesis: BTreeSet<Formula>, thesis: Formula, limit: usize) -> FinalResult
//   (ora stampa e non restituisce niente: va fatta restituire il risultato per poter fare assert)
// - Formula::Atomic(Atom), Formula::Not(Box<Formula>),
//   Formula::And / Or / Implies / Ifaif (Box<Formula>, Box<Formula>),
//   Formula::Close(Quantifier, Box<Formula>)
// - Formula e Atom derivano Clone.
// Tutte le formule usate sono chiuse (nessuna variabile libera).

// ------------------------------------------------------------------
// TEOREMI VERI: la tesi segue dalle ipotesi, risultato atteso Unsatisfiable.
// ------------------------------------------------------------------

// Modus ponens: P, P -> Q |= Q.
#[test]
fn modus_ponens() {
    let p = Formula::Atomic(Atom {
        predicative: String::from("P"),
        terms: vec![],
    });
    let q = Formula::Atomic(Atom {
        predicative: String::from("Q"),
        terms: vec![],
    });
    let hypothesis = BTreeSet::from([
        p.clone(),
        Formula::Implies(Box::new(p), Box::new(q.clone())),
    ]);
    assert!(matches!(
        theorem_prover(hypothesis, q, 1000, 100000),
        FinalResult::Unsatisfiable
    ));
}

// Sillogismo ipotetico: P -> Q, Q -> R, R -> S |= P -> S.
#[test]
fn hypothetical_syllogism() {
    let p = Formula::Atomic(Atom {
        predicative: String::from("P"),
        terms: vec![],
    });
    let q = Formula::Atomic(Atom {
        predicative: String::from("Q"),
        terms: vec![],
    });
    let r = Formula::Atomic(Atom {
        predicative: String::from("R"),
        terms: vec![],
    });
    let s = Formula::Atomic(Atom {
        predicative: String::from("S"),
        terms: vec![],
    });
    let hypothesis = BTreeSet::from([
        Formula::Implies(Box::new(p.clone()), Box::new(q.clone())),
        Formula::Implies(Box::new(q), Box::new(r.clone())),
        Formula::Implies(Box::new(r), Box::new(s.clone())),
    ]);
    let thesis = Formula::Implies(Box::new(p), Box::new(s));
    assert!(matches!(
        theorem_prover(hypothesis, thesis, 5000, 100000),
        FinalResult::Unsatisfiable
    ));
}

// Socrate: ∀x (Man(x) -> Mortal(x)), Man(socrates) |= Mortal(socrates).
#[test]
fn socrates_is_mortal() {
    let socrates = Term::Func(String::from("socrates"), vec![]);
    let x = Term::Var(String::from("x"));

    let man_x = Formula::Atomic(Atom {
        predicative: String::from("Man"),
        terms: vec![x.clone()],
    });
    let mortal_x = Formula::Atomic(Atom {
        predicative: String::from("Mortal"),
        terms: vec![x],
    });
    let rule = Formula::Close(
        Quantifier::Forall(String::from("x")),
        Box::new(Formula::Implies(Box::new(man_x), Box::new(mortal_x))),
    );
    let man_socrates = Formula::Atomic(Atom {
        predicative: String::from("Man"),
        terms: vec![socrates.clone()],
    });
    let mortal_socrates = Formula::Atomic(Atom {
        predicative: String::from("Mortal"),
        terms: vec![socrates],
    });

    let hypothesis = BTreeSet::from([rule, man_socrates]);
    assert!(matches!(
        theorem_prover(hypothesis, mortal_socrates, 1000, 100000),
        FinalResult::Unsatisfiable
    ));
}

// Simmetria: ∀x ∀y (R(x,y) -> R(y,x)), R(a,b) |= R(b,a).
#[test]
fn symmetric_relation() {
    let a = Term::Func(String::from("a"), vec![]);
    let b = Term::Func(String::from("b"), vec![]);
    let x = Term::Var(String::from("x"));
    let y = Term::Var(String::from("y"));

    let r_x_y = Formula::Atomic(Atom {
        predicative: String::from("R"),
        terms: vec![x.clone(), y.clone()],
    });
    let r_y_x = Formula::Atomic(Atom {
        predicative: String::from("R"),
        terms: vec![y, x],
    });
    let rule = Formula::Close(
        Quantifier::Forall(String::from("x")),
        Box::new(Formula::Close(
            Quantifier::Forall(String::from("y")),
            Box::new(Formula::Implies(Box::new(r_x_y), Box::new(r_y_x))),
        )),
    );
    let r_a_b = Formula::Atomic(Atom {
        predicative: String::from("R"),
        terms: vec![a.clone(), b.clone()],
    });
    let r_b_a = Formula::Atomic(Atom {
        predicative: String::from("R"),
        terms: vec![b, a],
    });

    let hypothesis = BTreeSet::from([rule, r_a_b]);
    assert!(matches!(
        theorem_prover(hypothesis, r_b_a, 1000, 100000),
        FinalResult::Unsatisfiable
    ));
}

// Introduzione dell'esistenziale: P(a) |= ∃x P(x).
#[test]
fn existential_introduction() {
    let a = Term::Func(String::from("a"), vec![]);
    let x = Term::Var(String::from("x"));

    let p_a = Formula::Atomic(Atom {
        predicative: String::from("P"),
        terms: vec![a],
    });
    let p_x = Formula::Atomic(Atom {
        predicative: String::from("P"),
        terms: vec![x],
    });
    let thesis = Formula::Close(Quantifier::Exists(String::from("x")), Box::new(p_x));

    let hypothesis = BTreeSet::from([p_a]);
    assert!(matches!(
        theorem_prover(hypothesis, thesis, 1000, 100000),
        FinalResult::Unsatisfiable
    ));
}

// ∀x P(x) |= ∃x P(x) (in FOL classica i domini non sono vuoti).
#[test]
fn forall_implies_exists() {
    let x = Term::Var(String::from("x"));

    let p_x_1 = Formula::Atomic(Atom {
        predicative: String::from("P"),
        terms: vec![x.clone()],
    });
    let p_x_2 = Formula::Atomic(Atom {
        predicative: String::from("P"),
        terms: vec![x],
    });
    let hyp = Formula::Close(Quantifier::Forall(String::from("x")), Box::new(p_x_1));
    let thesis = Formula::Close(Quantifier::Exists(String::from("x")), Box::new(p_x_2));

    let hypothesis = BTreeSet::from([hyp]);
    assert!(matches!(
        theorem_prover(hypothesis, thesis, 1000, 100000),
        FinalResult::Unsatisfiable
    ));
}

// De Morgan per i quantificatori: ¬∃x P(x) |= ∀x ¬P(x).
#[test]
fn not_exists_implies_forall_not() {
    let x = Term::Var(String::from("x"));

    let p_x_1 = Formula::Atomic(Atom {
        predicative: String::from("P"),
        terms: vec![x.clone()],
    });
    let p_x_2 = Formula::Atomic(Atom {
        predicative: String::from("P"),
        terms: vec![x],
    });
    let hyp = Formula::Not(Box::new(Formula::Close(
        Quantifier::Exists(String::from("x")),
        Box::new(p_x_1),
    )));
    let thesis = Formula::Close(
        Quantifier::Forall(String::from("x")),
        Box::new(Formula::Not(Box::new(p_x_2))),
    );

    let hypothesis = BTreeSet::from([hyp]);
    assert!(matches!(
        theorem_prover(hypothesis, thesis, 1000, 100000),
        FinalResult::Unsatisfiable
    ));
}

// Scambio dei quantificatori (verso valido): ∃x ∀y R(x,y) |= ∀y ∃x R(x,y).
#[test]
fn exists_forall_implies_forall_exists() {
    let x = Term::Var(String::from("x"));
    let y = Term::Var(String::from("y"));

    let r_1 = Formula::Atomic(Atom {
        predicative: String::from("R"),
        terms: vec![x.clone(), y.clone()],
    });
    let r_2 = Formula::Atomic(Atom {
        predicative: String::from("R"),
        terms: vec![x, y],
    });
    let hyp = Formula::Close(
        Quantifier::Exists(String::from("x")),
        Box::new(Formula::Close(
            Quantifier::Forall(String::from("y")),
            Box::new(r_1),
        )),
    );
    let thesis = Formula::Close(
        Quantifier::Forall(String::from("y")),
        Box::new(Formula::Close(
            Quantifier::Exists(String::from("x")),
            Box::new(r_2),
        )),
    );

    let hypothesis = BTreeSet::from([hyp]);
    assert!(matches!(
        theorem_prover(hypothesis, thesis, 2000, 100000),
        FinalResult::Unsatisfiable
    ));
}

// Paradosso del bevitore, senza ipotesi: |= ∃x (D(x) -> ∀y D(y)).
#[test]
fn drinker_paradox() {
    let x = Term::Var(String::from("x"));
    let y = Term::Var(String::from("y"));

    let d_x = Formula::Atomic(Atom {
        predicative: String::from("D"),
        terms: vec![x],
    });
    let d_y = Formula::Atomic(Atom {
        predicative: String::from("D"),
        terms: vec![y],
    });
    let all_drink = Formula::Close(Quantifier::Forall(String::from("y")), Box::new(d_y));
    let thesis = Formula::Close(
        Quantifier::Exists(String::from("x")),
        Box::new(Formula::Implies(Box::new(d_x), Box::new(all_drink))),
    );

    let hypothesis: BTreeSet<Formula> = BTreeSet::new();
    assert!(matches!(
        theorem_prover(hypothesis, thesis, 5000, 100000),
        FinalResult::Unsatisfiable
    ));
}

// Ex falso: le ipotesi del barbiere sono contraddittorie, quindi qualsiasi tesi segue.
// Ipotesi: ∀x (S(b,x) <-> ¬S(x,x)). Tesi: P(a), con P estraneo alle ipotesi.
// Richiede la fattorizzazione.
#[test]
fn barber_hypothesis_proves_anything() {
    let b = Term::Func(String::from("b"), vec![]);
    let a = Term::Func(String::from("a"), vec![]);
    let x = Term::Var(String::from("x"));

    let s_b_x = Formula::Atomic(Atom {
        predicative: String::from("S"),
        terms: vec![b, x.clone()],
    });
    let s_x_x = Formula::Atomic(Atom {
        predicative: String::from("S"),
        terms: vec![x.clone(), x],
    });
    let barber = Formula::Close(
        Quantifier::Forall(String::from("x")),
        Box::new(Formula::Ifaif(
            Box::new(s_b_x),
            Box::new(Formula::Not(Box::new(s_x_x))),
        )),
    );
    let thesis = Formula::Atomic(Atom {
        predicative: String::from("P"),
        terms: vec![a],
    });

    let hypothesis = BTreeSet::from([barber]);
    assert!(matches!(
        theorem_prover(hypothesis, thesis, 5000, 100000),
        FinalResult::Unsatisfiable
    ));
}

// Transitività su una catena: ∀x∀y∀z (R(x,y) ∧ R(y,z) -> R(x,z)), R(a,b), R(b,c), R(c,d) |= R(a,d).
// Pesante: senza sussunzione i risolventi della transitività crescono molto.
#[test]

fn transitivity_chain() {
    let a = Term::Func(String::from("a"), vec![]);
    let b = Term::Func(String::from("b"), vec![]);
    let c = Term::Func(String::from("c"), vec![]);
    let d = Term::Func(String::from("d"), vec![]);
    let x = Term::Var(String::from("x"));
    let y = Term::Var(String::from("y"));
    let z = Term::Var(String::from("z"));

    let r_x_y = Formula::Atomic(Atom {
        predicative: String::from("R"),
        terms: vec![x.clone(), y.clone()],
    });
    let r_y_z = Formula::Atomic(Atom {
        predicative: String::from("R"),
        terms: vec![y, z.clone()],
    });
    let r_x_z = Formula::Atomic(Atom {
        predicative: String::from("R"),
        terms: vec![x, z],
    });
    let transitivity = Formula::Close(
        Quantifier::Forall(String::from("x")),
        Box::new(Formula::Close(
            Quantifier::Forall(String::from("y")),
            Box::new(Formula::Close(
                Quantifier::Forall(String::from("z")),
                Box::new(Formula::Implies(
                    Box::new(Formula::And(Box::new(r_x_y), Box::new(r_y_z))),
                    Box::new(r_x_z),
                )),
            )),
        )),
    );
    let r_a_b = Formula::Atomic(Atom {
        predicative: String::from("R"),
        terms: vec![a.clone(), b.clone()],
    });
    let r_b_c = Formula::Atomic(Atom {
        predicative: String::from("R"),
        terms: vec![b, c.clone()],
    });
    let r_c_d = Formula::Atomic(Atom {
        predicative: String::from("R"),
        terms: vec![c, d.clone()],
    });
    let r_a_d = Formula::Atomic(Atom {
        predicative: String::from("R"),
        terms: vec![a, d],
    });

    let hypothesis = BTreeSet::from([transitivity, r_a_b, r_b_c, r_c_d]);
    assert!(matches!(
        theorem_prover(hypothesis, r_a_d, 20000, 100000),
        FinalResult::Unsatisfiable
    ));
}

// ------------------------------------------------------------------
// NON TEOREMI: la tesi NON segue dalle ipotesi, risultato atteso Satisfiable.
// Ho scelto solo casi in cui l'insieme di clausole satura in modo finito,
// così il risultato non dipende dal limite.
// ------------------------------------------------------------------

// P |= Q è falso (atomi indipendenti).
#[test]
fn independent_atoms_not_provable() {
    let p = Formula::Atomic(Atom {
        predicative: String::from("P"),
        terms: vec![],
    });
    let q = Formula::Atomic(Atom {
        predicative: String::from("Q"),
        terms: vec![],
    });
    let hypothesis = BTreeSet::from([p]);
    assert!(matches!(
        theorem_prover(hypothesis, q, 1000, 100000),
        FinalResult::Satisfiable
    ));
}

// Affermazione del conseguente: P -> Q, Q |= P è falso.
#[test]
fn affirming_the_consequent() {
    let p = Formula::Atomic(Atom {
        predicative: String::from("P"),
        terms: vec![],
    });
    let q = Formula::Atomic(Atom {
        predicative: String::from("Q"),
        terms: vec![],
    });
    let hypothesis = BTreeSet::from([
        Formula::Implies(Box::new(p.clone()), Box::new(q.clone())),
        q,
    ]);
    assert!(matches!(
        theorem_prover(hypothesis, p, 1000, 100000),
        FinalResult::Satisfiable
    ));
}

// ∃x P(x) |= ∀x P(x) è falso.
#[test]
fn exists_does_not_imply_forall() {
    let x = Term::Var(String::from("x"));

    let p_x_1 = Formula::Atomic(Atom {
        predicative: String::from("P"),
        terms: vec![x.clone()],
    });
    let p_x_2 = Formula::Atomic(Atom {
        predicative: String::from("P"),
        terms: vec![x],
    });
    let hyp = Formula::Close(Quantifier::Exists(String::from("x")), Box::new(p_x_1));
    let thesis = Formula::Close(Quantifier::Forall(String::from("x")), Box::new(p_x_2));

    let hypothesis = BTreeSet::from([hyp]);
    assert!(matches!(
        theorem_prover(hypothesis, thesis, 1000, 100000),
        FinalResult::Satisfiable
    ));
}

// P(a) |= ∀x P(x) è falso.
#[test]
fn one_instance_does_not_imply_forall() {
    let a = Term::Func(String::from("a"), vec![]);
    let x = Term::Var(String::from("x"));

    let p_a = Formula::Atomic(Atom {
        predicative: String::from("P"),
        terms: vec![a],
    });
    let p_x = Formula::Atomic(Atom {
        predicative: String::from("P"),
        terms: vec![x],
    });
    let thesis = Formula::Close(Quantifier::Forall(String::from("x")), Box::new(p_x));

    let hypothesis = BTreeSet::from([p_a]);
    assert!(matches!(
        theorem_prover(hypothesis, thesis, 1000, 100000),
        FinalResult::Satisfiable
    ));
}

// R(a,b) |= R(b,a) è falso (la relazione non è dichiarata simmetrica).
#[test]
fn symmetry_not_assumed() {
    let a = Term::Func(String::from("a"), vec![]);
    let b = Term::Func(String::from("b"), vec![]);

    let r_a_b = Formula::Atomic(Atom {
        predicative: String::from("R"),
        terms: vec![a.clone(), b.clone()],
    });
    let r_b_a = Formula::Atomic(Atom {
        predicative: String::from("R"),
        terms: vec![b, a],
    });

    let hypothesis = BTreeSet::from([r_a_b]);
    assert!(matches!(
        theorem_prover(hypothesis, r_b_a, 1000, 100000),
        FinalResult::Satisfiable
    ));
}

// Scambio dei quantificatori nel verso non valido: ∀x ∃y R(x,y) |= ∃y ∀x R(x,y) è falso.
#[test]
fn forall_exists_does_not_imply_exists_forall() {
    let x = Term::Var(String::from("x"));
    let y = Term::Var(String::from("y"));

    let r_1 = Formula::Atomic(Atom {
        predicative: String::from("R"),
        terms: vec![x.clone(), y.clone()],
    });
    let r_2 = Formula::Atomic(Atom {
        predicative: String::from("R"),
        terms: vec![x, y],
    });
    let hyp = Formula::Close(
        Quantifier::Forall(String::from("x")),
        Box::new(Formula::Close(
            Quantifier::Exists(String::from("y")),
            Box::new(r_1),
        )),
    );
    let thesis = Formula::Close(
        Quantifier::Exists(String::from("y")),
        Box::new(Formula::Close(
            Quantifier::Forall(String::from("x")),
            Box::new(r_2),
        )),
    );

    let hypothesis = BTreeSet::from([hyp]);
    assert!(matches!(
        theorem_prover(hypothesis, thesis, 2000, 100000),
        FinalResult::Satisfiable
    ));
}

// ------------------------------------------------------------------
// LIMITE
// ------------------------------------------------------------------

// Il caso di Socrate con limite 0: servono più giri, quindi il risultato è Unknown.
#[test]
fn limit_zero_gives_unknown() {
    let socrates = Term::Func(String::from("socrates"), vec![]);
    let x = Term::Var(String::from("x"));

    let man_x = Formula::Atomic(Atom {
        predicative: String::from("Man"),
        terms: vec![x.clone()],
    });
    let mortal_x = Formula::Atomic(Atom {
        predicative: String::from("Mortal"),
        terms: vec![x],
    });
    let rule = Formula::Close(
        Quantifier::Forall(String::from("x")),
        Box::new(Formula::Implies(Box::new(man_x), Box::new(mortal_x))),
    );
    let man_socrates = Formula::Atomic(Atom {
        predicative: String::from("Man"),
        terms: vec![socrates.clone()],
    });
    let mortal_socrates = Formula::Atomic(Atom {
        predicative: String::from("Mortal"),
        terms: vec![socrates],
    });

    let hypothesis = BTreeSet::from([rule, man_socrates]);
    assert!(matches!(
        theorem_prover(hypothesis, mortal_socrates, 0, 100000),
        FinalResult::Unknown
    ));
}