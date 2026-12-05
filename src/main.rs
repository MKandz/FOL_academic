use fol::syntax::*;

fn main() {
    // Termini
    let x = Term::Var("x".to_string());
    let y = Term::Var("y".to_string());
    let z = Term::Var("z".to_string()); // z non è mai quantificata: resta libera
    let f_y = Term::Func("f".to_string(), vec![y.clone()]);

    // Atomi
    let p_x = Atom { predicative: "P".to_string(), terms: vec![x.clone()] };
    let q_xy = Atom { predicative: "Q".to_string(), terms: vec![x.clone(), y.clone()] };
    let r_x_fy = Atom { predicative: "R".to_string(), terms: vec![x.clone(), f_y] };
    let s_x = Atom { predicative: "S".to_string(), terms: vec![x.clone()] };
    let t_z = Atom { predicative: "T".to_string(), terms: vec![z.clone()] };
    let p_y = Atom { predicative: "P".to_string(), terms: vec![y.clone()] };
    let q_yz = Atom { predicative: "Q".to_string(), terms: vec![y.clone(), z.clone()] };

    // Parte A: ∀x ( P(x) → ∃y ( Q(x,y) ∧ ∀x R(x, f(y)) ) )
    //   - la x interna oscura quella esterna (shadowing)
    let corpo_interno = Formula::And(
        Box::new(Formula::Atomic(q_xy)),
        Box::new(Formula::Close(
            Quantifier::Forall("x".to_string()),
            Box::new(Formula::Atomic(r_x_fy)),
        )),
    );
    let parte_a = Formula::Close(
        Quantifier::Forall("x".to_string()),
        Box::new(Formula::Implies(
            Box::new(Formula::Atomic(p_x)),
            Box::new(Formula::Close(
                Quantifier::Exists("y".to_string()),
                Box::new(corpo_interno),
            )),
        )),
    );

    // Parte B: ∃x ( S(x) ↔ T(z) )
    //   - x riusata in un ramo fratello; z libera; Ifaif
    let parte_b = Formula::Close(
        Quantifier::Exists("x".to_string()),
        Box::new(Formula::Ifaif(
            Box::new(Formula::Atomic(s_x)),
            Box::new(Formula::Atomic(t_z)),
        )),
    );

    // Parte C: ¬∀y ( P(y) ∨ ∃y Q(y,z) )
    //   - Not sopra un quantificatore; y oscurata; z libera
    let parte_c = Formula::Not(Box::new(Formula::Close(
        Quantifier::Forall("y".to_string()),
        Box::new(Formula::Or(
            Box::new(Formula::Atomic(p_y)),
            Box::new(Formula::Close(
                Quantifier::Exists("y".to_string()),
                Box::new(Formula::Atomic(q_yz)),
            )),
        )),
    )));

    // Formula completa: A ∧ (B ∧ C)
    let formula = Formula::And(
        Box::new(parte_a),
        Box::new(Formula::And(Box::new(parte_b), Box::new(parte_c))),
    );

    println!("prima : {}", formula);
    println!("dopo  : {}", formula.clone().fresh_var());
}