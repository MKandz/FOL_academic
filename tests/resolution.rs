use std::collections::BTreeSet;

// Adatta questi import ai percorsi reali del tuo pacchetto.
use fol::resolution::FinalResult;
use fol::syntax::*;

// Paradosso del barbiere: ∀x (Shaves(b,x) <-> ¬Shaves(x,x)).
// Clausole: {¬S(b,x), ¬S(x,x)} e {S(x,x), S(b,x)}.
// Insoddisfacibile, ma la risoluzione binaria da sola non basta: serve la fattorizzazione.
#[test]
fn barber_paradox() {
    let b = Term::Func(String::from("b"), vec![]);
    let x = Term::Var(String::from("x"));

    let s_b_x = Atom {
        predicative: String::from("S"),
        terms: vec![b, x.clone()],
    };
    let s_x_x = Atom {
        predicative: String::from("S"),
        terms: vec![x.clone(), x],
    };

    let c1 = Clause {
        literals: BTreeSet::from([Literal::Minus(s_b_x.clone()), Literal::Minus(s_x_x.clone())]),
    };
    let c2 = Clause {
        literals: BTreeSet::from([Literal::Plus(s_x_x), Literal::Plus(s_b_x)]),
    };
    let set = ClauseSet {
        clauses: BTreeSet::from([c1, c2]),
    };
    assert!(matches!(set.prover(500, 100000), FinalResult::Unsatisfiable));
}

// Pelletier 18 negato e skolemizzato: {F(y)} e {¬F(g(y))}.
// Le due clausole usano la stessa variabile y: serve la rinomina per unificare.
#[test]
fn pelletier_18_negated() {
    let y = Term::Var(String::from("y"));
    let g_y = Term::Func(String::from("g"), vec![y.clone()]);

    let f_y = Atom {
        predicative: String::from("F"),
        terms: vec![y],
    };
    let f_g_y = Atom {
        predicative: String::from("F"),
        terms: vec![g_y],
    };

    let c1 = Clause {
        literals: BTreeSet::from([Literal::Plus(f_y)]),
    };
    let c2 = Clause {
        literals: BTreeSet::from([Literal::Minus(f_g_y)]),
    };
    let set = ClauseSet {
        clauses: BTreeSet::from([c1, c2]),
    };
    assert!(matches!(set.prover(200, 100000), FinalResult::Unsatisfiable));
}

// Saturazione finita: {P(a)}, {¬P(x),Q(x)}, {¬Q(x),R(x)}, {¬R(b)}.
// I risolventi sono finiti e nessuno è la clausola vuota -> soddisfacibile.
#[test]
fn finite_saturation_is_satisfiable() {
    let a = Term::Func(String::from("a"), vec![]);
    let b = Term::Func(String::from("b"), vec![]);
    let x = Term::Var(String::from("x"));

    let p_a = Atom {
        predicative: String::from("P"),
        terms: vec![a],
    };
    let p_x = Atom {
        predicative: String::from("P"),
        terms: vec![x.clone()],
    };
    let q_x = Atom {
        predicative: String::from("Q"),
        terms: vec![x.clone()],
    };
    let r_x = Atom {
        predicative: String::from("R"),
        terms: vec![x],
    };
    let r_b = Atom {
        predicative: String::from("R"),
        terms: vec![b],
    };

    let c1 = Clause {
        literals: BTreeSet::from([Literal::Plus(p_a)]),
    };
    let c2 = Clause {
        literals: BTreeSet::from([Literal::Minus(p_x), Literal::Plus(q_x.clone())]),
    };
    let c3 = Clause {
        literals: BTreeSet::from([Literal::Minus(q_x), Literal::Plus(r_x)]),
    };
    let c4 = Clause {
        literals: BTreeSet::from([Literal::Minus(r_b)]),
    };
    let set = ClauseSet {
        clauses: BTreeSet::from([c1, c2, c3, c4]),
    };
    assert!(matches!(set.prover(10000, 100000), FinalResult::Satisfiable));
}

// {P(a)} e {¬P(x), P(f(x))}: genera P(f(a)), P(f(f(a))), ... senza fine,
// e nessuna clausola è vuota. Il limite deve fermare il dimostratore -> sconosciuto.
#[test]
fn infinite_derivation_stops_at_limit() {
    let a = Term::Func(String::from("a"), vec![]);
    let x = Term::Var(String::from("x"));
    let f_x = Term::Func(String::from("f"), vec![x.clone()]);

    let p_a = Atom {
        predicative: String::from("P"),
        terms: vec![a],
    };
    let p_x = Atom {
        predicative: String::from("P"),
        terms: vec![x],
    };
    let p_f_x = Atom {
        predicative: String::from("P"),
        terms: vec![f_x],
    };

    let c1 = Clause {
        literals: BTreeSet::from([Literal::Plus(p_a)]),
    };
    let c2 = Clause {
        literals: BTreeSet::from([Literal::Minus(p_x), Literal::Plus(p_f_x)]),
    };
    let set = ClauseSet {
        clauses: BTreeSet::from([c1, c2]),
    };
    assert!(matches!(set.prover(200, 100000), FinalResult::Unknown));
}

// Catena proposizionale: p0, p_i -> p_{i+1} per i = 0..7, ¬p8.
// Insoddisfacibile con 10 clausole di arità zero.
#[test]

fn propositional_chain() {
    let n: usize = 8;
    let mut clauses: BTreeSet<Clause> = BTreeSet::new();

    clauses.insert(Clause {
        literals: BTreeSet::from([Literal::Plus(Atom {
            predicative: String::from("p0"),
            terms: vec![],
        })]),
    });
    for i in 0..n {
        let from = Atom {
            predicative: format!("p{}", i),
            terms: vec![],
        };
        let to = Atom {
            predicative: format!("p{}", i + 1),
            terms: vec![],
        };
        clauses.insert(Clause {
            literals: BTreeSet::from([Literal::Minus(from), Literal::Plus(to)]),
        });
    }
    clauses.insert(Clause {
        literals: BTreeSet::from([Literal::Minus(Atom {
            predicative: format!("p{}", n),
            terms: vec![],
        })]),
    });

    let set = ClauseSet { clauses };
    assert!(matches!(set.prover(20000, 100000), FinalResult::Unsatisfiable));
}

// Transitività su una catena: R(c0,c1), R(c1,c2), R(c2,c3), ∀xyz(R(x,y)∧R(y,z)->R(x,z)), ¬R(c0,c3).
// Insoddisfacibile. Senza sussunzione le clausole con la transitività crescono molto:
// il test può essere lento, ed è per questo che è ignorato.
#[test]

fn transitivity_chain() {
    let n: usize = 3;
    let mut clauses: BTreeSet<Clause> = BTreeSet::new();

    for i in 0..n {
        let from = Term::Func(format!("c{}", i), vec![]);
        let to = Term::Func(format!("c{}", i + 1), vec![]);
        let r = Atom {
            predicative: String::from("R"),
            terms: vec![from, to],
        };
        clauses.insert(Clause {
            literals: BTreeSet::from([Literal::Plus(r)]),
        });
    }

    let x = Term::Var(String::from("x"));
    let y = Term::Var(String::from("y"));
    let z = Term::Var(String::from("z"));
    let r_x_y = Atom {
        predicative: String::from("R"),
        terms: vec![x.clone(), y.clone()],
    };
    let r_y_z = Atom {
        predicative: String::from("R"),
        terms: vec![y, z.clone()],
    };
    let r_x_z = Atom {
        predicative: String::from("R"),
        terms: vec![x, z],
    };
    clauses.insert(Clause {
        literals: BTreeSet::from([
            Literal::Minus(r_x_y),
            Literal::Minus(r_y_z),
            Literal::Plus(r_x_z),
        ]),
    });

    let goal = Atom {
        predicative: String::from("R"),
        terms: vec![
            Term::Func(String::from("c0"), vec![]),
            Term::Func(format!("c{}", n), vec![]),
        ],
    };
    clauses.insert(Clause {
        literals: BTreeSet::from([Literal::Minus(goal)]),
    });

    let set = ClauseSet { clauses };
    assert!(matches!(set.prover(20000, 100000), FinalResult::Unsatisfiable));
}

// Principio dei cassetti con 3 piccioni e 2 buche, in forma proposizionale:
// p_ij = "il piccione i sta nella buca j".
// Ogni piccione sta in una buca; due piccioni non stanno nella stessa buca.
// Insoddisfacibile. Test molto pesante senza sussunzione né eliminazione dei duplicati.
#[test]

fn pigeonhole_3_2() {
    let pigeons: usize = 3;
    let holes: usize = 2;
    let mut clauses: BTreeSet<Clause> = BTreeSet::new();

    for i in 0..pigeons {
        let mut literals: BTreeSet<Literal> = BTreeSet::new();
        for j in 0..holes {
            literals.insert(Literal::Plus(Atom {
                predicative: format!("p{}{}", i, j),
                terms: vec![],
            }));
        }
        clauses.insert(Clause { literals });
    }

    for j in 0..holes {
        for i in 0..pigeons {
            for k in (i + 1)..pigeons {
                let first = Atom {
                    predicative: format!("p{}{}", i, j),
                    terms: vec![],
                };
                let second = Atom {
                    predicative: format!("p{}{}", k, j),
                    terms: vec![],
                };
                clauses.insert(Clause {
                    literals: BTreeSet::from([Literal::Minus(first), Literal::Minus(second)]),
                });
            }
        }
    }

    let set = ClauseSet { clauses };
    assert!(matches!(set.prover(100000, 100000), FinalResult::Unsatisfiable));
}