use fol::syntax::*;

fn main() {
    let x = Term::Var("x".to_string());
    let socrate = Term::Func("socrate".to_string(), vec![]);

    let uomo_x = Atom { predicative: "Uomo".to_string(), terms: vec![x.clone()] };
    let mortale_x = Atom { predicative: "Mortale".to_string(), terms: vec![x.clone()] };
    let uomo_s = Atom { predicative: "Uomo".to_string(), terms: vec![socrate.clone()] };
    let mortale_s = Atom { predicative: "Mortale".to_string(), terms: vec![socrate.clone()] };

    // 1) sillogismo
    let sillogismo = PNF {
        prefixes: vec![],
        formula: Formula::And(
            Box::new(Formula::And(
                Box::new(Formula::Implies(
                    Box::new(Formula::Atomic(uomo_x.clone())),
                    Box::new(Formula::Atomic(mortale_x.clone())),
                )),
                Box::new(Formula::Atomic(uomo_s.clone())),
            )),
            Box::new(Formula::Not(Box::new(Formula::Atomic(mortale_s.clone())))),
        ),
    };
    println!("1) sillogismo");
    println!("formula: {}", sillogismo.formula);
    println!("clausole: {}\n", sillogismo.skolem_to_clause_set());

    // 2) duplicati
    let duplicati = PNF {
        prefixes: vec![],
        formula: Formula::And(
            Box::new(Formula::Or(
                Box::new(Formula::Atomic(uomo_x.clone())),
                Box::new(Formula::Atomic(mortale_x.clone())),
            )),
            Box::new(Formula::Or(
                Box::new(Formula::Atomic(mortale_x.clone())),
                Box::new(Formula::Atomic(uomo_x.clone())),
            )),
        ),
    };
    println!("2) duplicati");
    println!("formula: {}", duplicati.formula);
    println!("clausole: {}\n", duplicati.skolem_to_clause_set());

    // 3) distribuzione
    let distribuzione = PNF {
        prefixes: vec![],
        formula: Formula::Or(
            Box::new(Formula::And(
                Box::new(Formula::Atomic(uomo_x.clone())),
                Box::new(Formula::Atomic(mortale_x.clone())),
            )),
            Box::new(Formula::Atomic(uomo_s.clone())),
        ),
    };
    println!("3) distribuzione");
    println!("formula: {}", distribuzione.formula);
    println!("clausole: {}\n", distribuzione.skolem_to_clause_set());

    // 4) De Morgan
    let de_morgan = PNF {
        prefixes: vec![],
        formula: Formula::Not(Box::new(Formula::And(
            Box::new(Formula::Atomic(uomo_x)),
            Box::new(Formula::Atomic(mortale_x)),
        ))),
    };
    println!("4) de morgan");
    println!("formula: {}", de_morgan.formula);
    println!("clausole: {}", de_morgan.skolem_to_clause_set());
}