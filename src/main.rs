use std::collections::BTreeSet;
use fol::pipeline::pipeline;
use fol::syntax::Formula::*;
use fol::syntax::Quantifier::{Exists, Forall};
use fol::syntax::Term::{Func, Var};
use fol::syntax::*;

fn main() {
    // ---- termini e formule atomiche usati in più esempi ----
    let x = Var("x".to_string());
    let y = Var("y".to_string());
    let z = Var("z".to_string());
    let a = Func("a".to_string(), vec![]);
    let socrate = Func("socrate".to_string(), vec![]);

    let pa = Atomic(Atom { predicative: "P".to_string(), terms: vec![a.clone()] });
    let qa = Atomic(Atom { predicative: "Q".to_string(), terms: vec![a.clone()] });
    let ra = Atomic(Atom { predicative: "R".to_string(), terms: vec![a.clone()] });
    let sa = Atomic(Atom { predicative: "S".to_string(), terms: vec![a.clone()] });
    let px = Atomic(Atom { predicative: "P".to_string(), terms: vec![x.clone()] });
    let qx = Atomic(Atom { predicative: "Q".to_string(), terms: vec![x.clone()] });

    let mut coincidenze = 0;
    let mut totale = 0;

    // =====================================================================
    // PARTE 1: solo connettivi (nessun quantificatore)
    // =====================================================================

    // 1) atomo semplice
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(pa.clone());
    println!("Esempio 1: atomo semplice");
    for f in &insieme { println!("input: {}", f); }
    let atteso = "{{P(a)}}";
    let risultato = pipeline(insieme).to_string();
    println!("atteso: {}\nrisultato: {}\n", atteso, risultato);
    totale += 1; if atteso == risultato { coincidenze += 1; }

    // 2) atomo negato
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(Not(Box::new(pa.clone())));
    println!("Esempio 2: atomo negato");
    for f in &insieme { println!("input: {}", f); }
    let atteso = "{{¬P(a)}}";
    let risultato = pipeline(insieme).to_string();
    println!("atteso: {}\nrisultato: {}\n", atteso, risultato);
    totale += 1; if atteso == risultato { coincidenze += 1; }

    // 3) doppia negazione
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(Not(Box::new(Not(Box::new(pa.clone())))));
    println!("Esempio 3: doppia negazione ¬¬P(a)");
    for f in &insieme { println!("input: {}", f); }
    let atteso = "{{P(a)}}";
    let risultato = pipeline(insieme).to_string();
    println!("atteso: {}\nrisultato: {}\n", atteso, risultato);
    totale += 1; if atteso == risultato { coincidenze += 1; }

    // 4) implicazione
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(Implies(Box::new(pa.clone()), Box::new(qa.clone())));
    println!("Esempio 4: implicazione P(a) → Q(a)");
    for f in &insieme { println!("input: {}", f); }
    let atteso = "{{Q(a) ∨ ¬P(a)}}";
    let risultato = pipeline(insieme).to_string();
    println!("atteso: {}\nrisultato: {}\n", atteso, risultato);
    totale += 1; if atteso == risultato { coincidenze += 1; }

    // 5) bicondizionale
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(Ifaif(Box::new(pa.clone()), Box::new(qa.clone())));
    println!("Esempio 5: bicondizionale P(a) ↔ Q(a)");
    for f in &insieme { println!("input: {}", f); }
    let atteso = "{{P(a) ∨ ¬Q(a)} ∧ {Q(a) ∨ ¬P(a)}}";
    let risultato = pipeline(insieme).to_string();
    println!("atteso: {}\nrisultato: {}\n", atteso, risultato);
    totale += 1; if atteso == risultato { coincidenze += 1; }

    // 6) De Morgan su ∧
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(Not(Box::new(And(Box::new(pa.clone()), Box::new(qa.clone())))));
    println!("Esempio 6: De Morgan ¬(P(a) ∧ Q(a))");
    for f in &insieme { println!("input: {}", f); }
    let atteso = "{{¬P(a) ∨ ¬Q(a)}}";
    let risultato = pipeline(insieme).to_string();
    println!("atteso: {}\nrisultato: {}\n", atteso, risultato);
    totale += 1; if atteso == risultato { coincidenze += 1; }

    // 7) De Morgan su ∨
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(Not(Box::new(Or(Box::new(pa.clone()), Box::new(qa.clone())))));
    println!("Esempio 7: De Morgan ¬(P(a) ∨ Q(a))");
    for f in &insieme { println!("input: {}", f); }
    let atteso = "{{¬P(a)} ∧ {¬Q(a)}}";
    let risultato = pipeline(insieme).to_string();
    println!("atteso: {}\nrisultato: {}\n", atteso, risultato);
    totale += 1; if atteso == risultato { coincidenze += 1; }

    // 8) distribuzione semplice
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(Or(
        Box::new(And(Box::new(pa.clone()), Box::new(qa.clone()))),
        Box::new(ra.clone()),
    ));
    println!("Esempio 8: distribuzione (P(a) ∧ Q(a)) ∨ R(a)");
    for f in &insieme { println!("input: {}", f); }
    let atteso = "{{P(a) ∨ R(a)} ∧ {Q(a) ∨ R(a)}}";
    let risultato = pipeline(insieme).to_string();
    println!("atteso: {}\nrisultato: {}\n", atteso, risultato);
    totale += 1; if atteso == risultato { coincidenze += 1; }

    // 9) distribuzione doppia: quattro clausole
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(Or(
        Box::new(And(Box::new(pa.clone()), Box::new(qa.clone()))),
        Box::new(And(Box::new(ra.clone()), Box::new(sa.clone()))),
    ));
    println!("Esempio 9: distribuzione doppia (P ∧ Q) ∨ (R ∧ S)");
    for f in &insieme { println!("input: {}", f); }
    let atteso = "{{P(a) ∨ R(a)} ∧ {P(a) ∨ S(a)} ∧ {Q(a) ∨ R(a)} ∧ {Q(a) ∨ S(a)}}";
    let risultato = pipeline(insieme).to_string();
    println!("atteso: {}\nrisultato: {}\n", atteso, risultato);
    totale += 1; if atteso == risultato { coincidenze += 1; }

    // 10) duplicati: l'insieme li fonde
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(And(
        Box::new(Or(Box::new(pa.clone()), Box::new(pa.clone()))),
        Box::new(Or(Box::new(pa.clone()), Box::new(pa.clone()))),
    ));
    println!("Esempio 10: duplicati (P ∨ P) ∧ (P ∨ P)");
    for f in &insieme { println!("input: {}", f); }
    let atteso = "{{P(a)}}";
    let risultato = pipeline(insieme).to_string();
    println!("atteso: {}\nrisultato: {}\n", atteso, risultato);
    totale += 1; if atteso == risultato { coincidenze += 1; }

    // 11) negazione di un bicondizionale: restano le tautologie (nessuna ottimizzazione)
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(Not(Box::new(Ifaif(Box::new(pa.clone()), Box::new(qa.clone())))));
    println!("Esempio 11: ¬(P(a) ↔ Q(a)), le tautologie restano");
    for f in &insieme { println!("input: {}", f); }
    let atteso = "{{P(a) ∨ Q(a)} ∧ {P(a) ∨ ¬P(a)} ∧ {Q(a) ∨ ¬Q(a)} ∧ {¬P(a) ∨ ¬Q(a)}}";
    let risultato = pipeline(insieme).to_string();
    println!("atteso: {}\nrisultato: {}\n", atteso, risultato);
    totale += 1; if atteso == risultato { coincidenze += 1; }

    // 12) insieme di due formule contraddittorie
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(pa.clone());
    insieme.insert(Not(Box::new(pa.clone())));
    println!("Esempio 12: insieme {{P(a), ¬P(a)}}");
    for f in &insieme { println!("input: {}", f); }
    let atteso = "{{P(a)} ∧ {¬P(a)}}";
    let risultato = pipeline(insieme).to_string();
    println!("atteso: {}\nrisultato: {}\n", atteso, risultato);
    totale += 1; if atteso == risultato { coincidenze += 1; }

    // =====================================================================
    // PARTE 2: quantificatori universali e negazioni
    // =====================================================================

    // 13) sillogismo (tre formule)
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
    println!("Esempio 13: sillogismo (premessa, fatto, tesi negata)");
    for f in &insieme { println!("input: {}", f); }
    let atteso = "{{Mortale(x_0) ∨ ¬Uomo(x_0)} ∧ {Uomo(socrate)} ∧ {¬Mortale(socrate)}}";
    let risultato = pipeline(insieme).to_string();
    println!("atteso: {}\nrisultato: {}\n", atteso, risultato);
    totale += 1; if atteso == risultato { coincidenze += 1; }

    // 14) ¬∃x P(x)  ≡  ∀x ¬P(x)
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(Not(Box::new(Close(Exists("x".to_string()), Box::new(px.clone())))));
    println!("Esempio 14: ¬∃x P(x)");
    for f in &insieme { println!("input: {}", f); }
    let atteso = "{{¬P(x_0)}}";
    let risultato = pipeline(insieme).to_string();
    println!("atteso: {}\nrisultato: {}\n", atteso, risultato);
    totale += 1; if atteso == risultato { coincidenze += 1; }

    // 15) ¬∀x P(x)  ≡  ∃x ¬P(x)  ->  costante di Skolem
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(Not(Box::new(Close(Forall("x".to_string()), Box::new(px.clone())))));
    println!("Esempio 15: ¬∀x P(x)");
    for f in &insieme { println!("input: {}", f); }
    let atteso = "{{¬P(sk_0)}}";
    let risultato = pipeline(insieme).to_string();
    println!("atteso: {}\nrisultato: {}\n", atteso, risultato);
    totale += 1; if atteso == risultato { coincidenze += 1; }

    // 16) bicondizionale sotto un ∀
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(Close(
        Forall("x".to_string()),
        Box::new(Ifaif(Box::new(px.clone()), Box::new(qx.clone()))),
    ));
    println!("Esempio 16: ∀x (P(x) ↔ Q(x))");
    for f in &insieme { println!("input: {}", f); }
    let atteso = "{{P(x_0) ∨ ¬Q(x_0)} ∧ {Q(x_0) ∨ ¬P(x_0)}}";
    let risultato = pipeline(insieme).to_string();
    println!("atteso: {}\nrisultato: {}\n", atteso, risultato);
    totale += 1; if atteso == risultato { coincidenze += 1; }

    // 17) distribuzione con un quantificatore in mezzo
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(Or(
        Box::new(Close(
            Forall("x".to_string()),
            Box::new(And(Box::new(px.clone()), Box::new(qx.clone()))),
        )),
        Box::new(ra.clone()),
    ));
    println!("Esempio 17: (∀x (P(x) ∧ Q(x))) ∨ R(a)");
    for f in &insieme { println!("input: {}", f); }
    let atteso = "{{P(x_0) ∨ R(a)} ∧ {Q(x_0) ∨ R(a)}}";
    let risultato = pipeline(insieme).to_string();
    println!("atteso: {}\nrisultato: {}\n", atteso, risultato);
    totale += 1; if atteso == risultato { coincidenze += 1; }

    // 18) variabile libera: resta com'è
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(And(
        Box::new(Atomic(Atom { predicative: "P".to_string(), terms: vec![z.clone()] })),
        Box::new(Close(
            Forall("x".to_string()),
            Box::new(Atomic(Atom { predicative: "Q".to_string(), terms: vec![x.clone(), z.clone()] })),
        )),
    ));
    println!("Esempio 18: P(z) ∧ ∀x Q(x,z), con z libera");
    for f in &insieme { println!("input: {}", f); }
    let atteso = "{{P(z)} ∧ {Q(x_0,z)}}";
    let risultato = pipeline(insieme).to_string();
    println!("atteso: {}\nrisultato: {}\n", atteso, risultato);
    totale += 1; if atteso == risultato { coincidenze += 1; }

    // =====================================================================
    // PARTE 3: skolemizzazione
    // =====================================================================

    // 19) ∃x P(x)  ->  costante
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(Close(Exists("x".to_string()), Box::new(px.clone())));
    println!("Esempio 19: ∃x P(x)");
    for f in &insieme { println!("input: {}", f); }
    let atteso = "{{P(sk_0)}}";
    let risultato = pipeline(insieme).to_string();
    println!("atteso: {}\nrisultato: {}\n", atteso, risultato);
    totale += 1; if atteso == risultato { coincidenze += 1; }

    // 20) ∀x ∃y Ama(x,y)  ->  funzione di x
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(Close(
        Forall("x".to_string()),
        Box::new(Close(
            Exists("y".to_string()),
            Box::new(Atomic(Atom { predicative: "Ama".to_string(), terms: vec![x.clone(), y.clone()] })),
        )),
    ));
    println!("Esempio 20: ∀x ∃y Ama(x,y)");
    for f in &insieme { println!("input: {}", f); }
    let atteso = "{{Ama(x_0,sk_0(x_0))}}";
    let risultato = pipeline(insieme).to_string();
    println!("atteso: {}\nrisultato: {}\n", atteso, risultato);
    totale += 1; if atteso == risultato { coincidenze += 1; }

    // 21) ∃y ∀x Ama(x,y)  ->  costante (l'ordine dei quantificatori conta)
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(Close(
        Exists("y".to_string()),
        Box::new(Close(
            Forall("x".to_string()),
            Box::new(Atomic(Atom { predicative: "Ama".to_string(), terms: vec![x.clone(), y.clone()] })),
        )),
    ));
    println!("Esempio 21: ∃y ∀x Ama(x,y)");
    for f in &insieme { println!("input: {}", f); }
    let atteso = "{{Ama(x_1,sk_0)}}";
    let risultato = pipeline(insieme).to_string();
    println!("atteso: {}\nrisultato: {}\n", atteso, risultato);
    totale += 1; if atteso == risultato { coincidenze += 1; }

    // 22) ∀x ∃y (P(x,y) ∧ Q(y))  ->  due clausole con lo stesso termine di Skolem
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(Close(
        Forall("x".to_string()),
        Box::new(Close(
            Exists("y".to_string()),
            Box::new(And(
                Box::new(Atomic(Atom { predicative: "P".to_string(), terms: vec![x.clone(), y.clone()] })),
                Box::new(Atomic(Atom { predicative: "Q".to_string(), terms: vec![y.clone()] })),
            )),
        )),
    ));
    println!("Esempio 22: ∀x ∃y (P(x,y) ∧ Q(y))");
    for f in &insieme { println!("input: {}", f); }
    let atteso = "{{P(x_0,sk_0(x_0))} ∧ {Q(sk_0(x_0))}}";
    let risultato = pipeline(insieme).to_string();
    println!("atteso: {}\nrisultato: {}\n", atteso, risultato);
    totale += 1; if atteso == risultato { coincidenze += 1; }

    // 23) ∀x (Uomo(x) → ∃y Genitore(y,x))
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(Close(
        Forall("x".to_string()),
        Box::new(Implies(
            Box::new(Atomic(Atom { predicative: "Uomo".to_string(), terms: vec![x.clone()] })),
            Box::new(Close(
                Exists("y".to_string()),
                Box::new(Atomic(Atom { predicative: "Genitore".to_string(), terms: vec![y.clone(), x.clone()] })),
            )),
        )),
    ));
    println!("Esempio 23: ∀x (Uomo(x) → ∃y Genitore(y,x))");
    for f in &insieme { println!("input: {}", f); }
    let atteso = "{{Genitore(sk_0(x_0),x_0) ∨ ¬Uomo(x_0)}}";
    let risultato = pipeline(insieme).to_string();
    println!("atteso: {}\nrisultato: {}\n", atteso, risultato);
    totale += 1; if atteso == risultato { coincidenze += 1; }

    // 24) oscuramento: ∀x (P(x) → ∃x Q(x))
    //     la x interna è un'altra variabile, ma l'∃ sta comunque nel campo d'azione
    //     del ∀ esterno: la funzione di Skolem dipende da x_0 anche se Q non la usa
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(Close(
        Forall("x".to_string()),
        Box::new(Implies(
            Box::new(px.clone()),
            Box::new(Close(Exists("x".to_string()), Box::new(qx.clone()))),
        )),
    ));
    println!("Esempio 24: oscuramento ∀x (P(x) → ∃x Q(x))");
    for f in &insieme { println!("input: {}", f); }
    let atteso = "{{Q(sk_0(x_0)) ∨ ¬P(x_0)}}";
    let risultato = pipeline(insieme).to_string();
    println!("atteso: {}\nrisultato: {}\n", atteso, risultato);
    totale += 1; if atteso == risultato { coincidenze += 1; }

    // 25) due formule con ∃: i nomi di Skolem non si ripetono
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(Close(Exists("x".to_string()), Box::new(px.clone())));
    insieme.insert(Close(
        Exists("y".to_string()),
        Box::new(Atomic(Atom { predicative: "Q".to_string(), terms: vec![y.clone()] })),
    ));
    println!("Esempio 25: insieme {{∃x P(x), ∃y Q(y)}}");
    for f in &insieme { println!("input: {}", f); }
    let atteso = "{{P(sk_0)} ∧ {Q(sk_1)}}";
    let risultato = pipeline(insieme).to_string();
    println!("atteso: {}\nrisultato: {}\n", atteso, risultato);
    totale += 1; if atteso == risultato { coincidenze += 1; }

    // 26) due formule, la prima con ∀∃ e la seconda con ∃: contatori condivisi
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(Close(
        Forall("x".to_string()),
        Box::new(Close(
            Exists("y".to_string()),
            Box::new(Atomic(Atom { predicative: "R".to_string(), terms: vec![x.clone(), y.clone()] })),
        )),
    ));
    insieme.insert(Close(
        Exists("z".to_string()),
        Box::new(Atomic(Atom { predicative: "S".to_string(), terms: vec![z.clone()] })),
    ));
    println!("Esempio 26: insieme {{∀x ∃y R(x,y), ∃z S(z)}}");
    for f in &insieme { println!("input: {}", f); }
    let atteso = "{{R(x_0,sk_0(x_0))} ∧ {S(sk_1)}}";
    let risultato = pipeline(insieme).to_string();
    println!("atteso: {}\nrisultato: {}\n", atteso, risultato);
    totale += 1; if atteso == risultato { coincidenze += 1; }

    // =====================================================================
    // PARTE 4: formule grandi
    // =====================================================================

    // 27) ∀x ∀y (Ama(x,y) → ∃z (Ama(y,z) ∧ ¬Odia(x,z)))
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
    println!("Esempio 27: ∀x ∀y (Ama(x,y) → ∃z (Ama(y,z) ∧ ¬Odia(x,z)))");
    for f in &insieme { println!("input: {}", f); }
    let atteso = "{{Ama(x_1,sk_0(x_0,x_1)) ∨ ¬Ama(x_0,x_1)} ∧ {¬Ama(x_0,x_1) ∨ ¬Odia(x_0,sk_0(x_0,x_1))}}";
    let risultato = pipeline(insieme).to_string();
    println!("atteso: {}\nrisultato: {}\n", atteso, risultato);
    totale += 1; if atteso == risultato { coincidenze += 1; }

    // 28) ∀x (Studente(x) → ((∃y (Corso(y) ∧ Frequenta(x,y))) ∨ Iscritto(x)))
    let mut insieme: BTreeSet<Formula> = BTreeSet::new();
    insieme.insert(Close(
        Forall("x".to_string()),
        Box::new(Implies(
            Box::new(Atomic(Atom { predicative: "Studente".to_string(), terms: vec![x.clone()] })),
            Box::new(Or(
                Box::new(Close(
                    Exists("y".to_string()),
                    Box::new(And(
                        Box::new(Atomic(Atom { predicative: "Corso".to_string(), terms: vec![y.clone()] })),
                        Box::new(Atomic(Atom { predicative: "Frequenta".to_string(), terms: vec![x.clone(), y.clone()] })),
                    )),
                )),
                Box::new(Atomic(Atom { predicative: "Iscritto".to_string(), terms: vec![x.clone()] })),
            )),
        )),
    ));
    println!("Esempio 28: ∀x (Studente(x) → ((∃y (Corso(y) ∧ Frequenta(x,y))) ∨ Iscritto(x)))");
    for f in &insieme { println!("input: {}", f); }
    let atteso = "{{Corso(sk_0(x_0)) ∨ Iscritto(x_0) ∨ ¬Studente(x_0)} ∧ {Frequenta(x_0,sk_0(x_0)) ∨ Iscritto(x_0) ∨ ¬Studente(x_0)}}";
    let risultato = pipeline(insieme).to_string();
    println!("atteso: {}\nrisultato: {}\n", atteso, risultato);
    totale += 1; if atteso == risultato { coincidenze += 1; }

    // 29) paradosso del barbiere: ∃x ∀y (Rade(x,y) ↔ ¬Rade(y,y))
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
    println!("Esempio 29: barbiere ∃x ∀y (Rade(x,y) ↔ ¬Rade(y,y))");
    for f in &insieme { println!("input: {}", f); }
    let atteso = "{{Rade(x_1,x_1) ∨ Rade(sk_0,x_1)} ∧ {¬Rade(x_1,x_1) ∨ ¬Rade(sk_0,x_1)}}";
    let risultato = pipeline(insieme).to_string();
    println!("atteso: {}\nrisultato: {}\n", atteso, risultato);
    totale += 1; if atteso == risultato { coincidenze += 1; }

    println!("==== {} esempi su {} coincidono con l'atteso ====", coincidenze, totale);
}