// Test del parser: stringa -> Formula.
// Adatta gli import ai percorsi reali del tuo pacchetto.
use fol::parser::parse_formula;
use fol::syntax::*;

// ASSUNZIONI: Formula::Atomic(Atom), Formula::Not(Box<Formula>),
// Formula::And / Or / Implies / Ifaif (Box<Formula>, Box<Formula>),
// Formula::Close(Quantifier, Box<Formula>), e Formula implementa PartialEq.

// Atomo proposizionale, senza argomenti.
#[test]
fn propositional_atom() {
    let expected = Formula::Atomic(Atom {
        predicative: String::from("P"),
        terms: vec![],
    });
    assert!(parse_formula("P").unwrap() == expected);
}

// Atomo con una costante e una funzione annidata.
#[test]
fn atom_with_constant_and_function() {
    let expected = Formula::Atomic(Atom {
        predicative: String::from("R"),
        terms: vec![
            Term::Func(String::from("a"), vec![]),
            Term::Func(
                String::from("f"),
                vec![
                    Term::Func(String::from("b"), vec![]),
                    Term::Func(String::from("g"), vec![Term::Func(String::from("c"), vec![])]),
                ],
            ),
        ],
    });
    assert!(parse_formula("R(a, f(b, g(c)))").unwrap() == expected);
}

// Spazi in più non cambiano il risultato.
#[test]
fn whitespace_is_ignored() {
    let compact = parse_formula("P&Q").unwrap();
    let spaced = parse_formula("  P   &   Q  ").unwrap();
    assert!(compact == spaced);
}

// La negazione lega più forte della congiunzione: ~P & Q = (~P) & Q.
#[test]
fn negation_binds_tighter_than_and() {
    let p = Formula::Atomic(Atom {
        predicative: String::from("P"),
        terms: vec![],
    });
    let q = Formula::Atomic(Atom {
        predicative: String::from("Q"),
        terms: vec![],
    });
    let expected = Formula::And(Box::new(Formula::Not(Box::new(p))), Box::new(q));
    assert!(parse_formula("~P & Q").unwrap() == expected);
}

// La congiunzione lega più forte della disgiunzione: P & Q | R = (P & Q) | R.
#[test]
fn and_binds_tighter_than_or() {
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
    let expected = Formula::Or(
        Box::new(Formula::And(Box::new(p), Box::new(q))),
        Box::new(r),
    );
    assert!(parse_formula("P & Q | R").unwrap() == expected);
}

// L'implicazione è associativa a destra: P -> Q -> R = P -> (Q -> R).
#[test]
fn implication_is_right_associative() {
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
    let expected = Formula::Implies(
        Box::new(p),
        Box::new(Formula::Implies(Box::new(q), Box::new(r))),
    );
    assert!(parse_formula("P -> Q -> R").unwrap() == expected);
}

// La doppia implicazione è associativa a sinistra: P <-> Q <-> R = (P <-> Q) <-> R.
#[test]
fn iff_is_left_associative() {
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
    let expected = Formula::Ifaif(
        Box::new(Formula::Ifaif(Box::new(p), Box::new(q))),
        Box::new(r),
    );
    assert!(parse_formula("P <-> Q <-> R").unwrap() == expected);
}

// Le parentesi cambiano la struttura: P & (Q | R).
#[test]
fn parentheses_override_precedence() {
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
    let expected = Formula::And(
        Box::new(p),
        Box::new(Formula::Or(Box::new(q), Box::new(r))),
    );
    assert!(parse_formula("P & (Q | R)").unwrap() == expected);
}

// Una variabile legata diventa Term::Var.
#[test]
fn bound_variable_is_var() {
    let expected = Formula::Close(
        Quantifier::Forall(String::from("x")),
        Box::new(Formula::Atomic(Atom {
            predicative: String::from("P"),
            terms: vec![Term::Var(String::from("x"))],
        })),
    );
    assert!(parse_formula("forall x. P(x)").unwrap() == expected);
}

// Lo stesso nome senza quantificatore è una costante.
#[test]
fn unbound_name_is_constant() {
    let expected = Formula::Atomic(Atom {
        predicative: String::from("P"),
        terms: vec![Term::Func(String::from("x"), vec![])],
    });
    assert!(parse_formula("P(x)").unwrap() == expected);
}

// Il corpo del quantificatore si estende il più a destra possibile:
// forall x. P(x) & Q = forall x. (P(x) & Q).
#[test]
fn quantifier_body_extends_to_the_right() {
    let p_x = Formula::Atomic(Atom {
        predicative: String::from("P"),
        terms: vec![Term::Var(String::from("x"))],
    });
    let q = Formula::Atomic(Atom {
        predicative: String::from("Q"),
        terms: vec![],
    });
    let expected = Formula::Close(
        Quantifier::Forall(String::from("x")),
        Box::new(Formula::And(Box::new(p_x), Box::new(q))),
    );
    assert!(parse_formula("forall x. P(x) & Q").unwrap() == expected);
}

// Fuori dalle parentesi del quantificatore, x torna a essere una costante.
#[test]
fn variable_scope_ends_with_parentheses() {
    let quantified = Formula::Close(
        Quantifier::Forall(String::from("x")),
        Box::new(Formula::Atomic(Atom {
            predicative: String::from("P"),
            terms: vec![Term::Var(String::from("x"))],
        })),
    );
    let outside = Formula::Atomic(Atom {
        predicative: String::from("Q"),
        terms: vec![Term::Func(String::from("x"), vec![])],
    });
    let expected = Formula::And(Box::new(quantified), Box::new(outside));
    assert!(parse_formula("(forall x. P(x)) & Q(x)").unwrap() == expected);
}

// Quantificatori annidati con due variabili: exists x. forall y. R(x, y).
#[test]
fn nested_quantifiers() {
    let expected = Formula::Close(
        Quantifier::Exists(String::from("x")),
        Box::new(Formula::Close(
            Quantifier::Forall(String::from("y")),
            Box::new(Formula::Atomic(Atom {
                predicative: String::from("R"),
                terms: vec![
                    Term::Var(String::from("x")),
                    Term::Var(String::from("y")),
                ],
            })),
        )),
    );
    assert!(parse_formula("exists x. forall y. R(x, y)").unwrap() == expected);
}

// Una variabile può comparire dentro una funzione.
#[test]
fn variable_inside_function() {
    let expected = Formula::Close(
        Quantifier::Forall(String::from("x")),
        Box::new(Formula::Atomic(Atom {
            predicative: String::from("P"),
            terms: vec![Term::Func(
                String::from("f"),
                vec![Term::Var(String::from("x"))],
            )],
        })),
    );
    assert!(parse_formula("forall x. P(f(x))").unwrap() == expected);
}

// ------------------------------------------------------------------
// ERRORI
// ------------------------------------------------------------------

#[test]
fn empty_input_is_an_error() {
    assert!(parse_formula("").is_err());
    assert!(parse_formula("   ").is_err());
}

#[test]
fn missing_operand_is_an_error() {
    assert!(parse_formula("P &").is_err());
    assert!(parse_formula("| Q").is_err());
    assert!(parse_formula("~").is_err());
}

#[test]
fn unbalanced_parentheses_are_an_error() {
    assert!(parse_formula("(P & Q").is_err());
    assert!(parse_formula("P & Q)").is_err());
    assert!(parse_formula("P(a").is_err());
}

#[test]
fn trailing_tokens_are_an_error() {
    assert!(parse_formula("P Q").is_err());
}

#[test]
fn empty_argument_list_is_an_error() {
    assert!(parse_formula("P()").is_err());
}

#[test]
fn quantifier_without_dot_is_an_error() {
    assert!(parse_formula("forall x P(x)").is_err());
    assert!(parse_formula("forall . P").is_err());
}

#[test]
fn bound_variable_cannot_be_a_predicate_or_function() {
    assert!(parse_formula("forall x. x").is_err());
    assert!(parse_formula("forall x. P(x(a))").is_err());
}

#[test]
fn incomplete_operators_are_an_error() {
    assert!(parse_formula("P - Q").is_err());
    assert!(parse_formula("P < Q").is_err());
}

#[test]
fn invalid_character_is_an_error() {
    assert!(parse_formula("P # Q").is_err());
}

// I nomi con '_' sono riservati: l'errore punta all'inizio del nome.
#[test]
fn underscore_in_name_is_rejected() {
    let error = parse_formula("Q & P_1").unwrap_err();
    assert_eq!(error.position, 4);
    assert!(parse_formula("P(x_1)").is_err());
    assert!(parse_formula("forall x_. P").is_err());
}