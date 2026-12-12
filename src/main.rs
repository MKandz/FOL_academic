use std::{collections::BTreeSet, io::{self, Write}};

use fol::{parser::parse_formula, pipeline::theorem_prover, syntax::Formula};

fn main() {
    let mut hypothesis: BTreeSet<Formula> = BTreeSet::new();
    println!("Welcome to my FOL theorem prover written in rust");
    println!("Syntax rules:");
    println!("  not            ~F");
    println!("  and            F & G");
    println!("  or             F | G");
    println!("  implies        F -> G       (right associative)");
    println!("  if and only if F <-> G      (left associative)");
    println!("  for all        forall x. F");
    println!("  exists         exists x. F");
    println!("  parentheses    (F)");
    println!("  atom           P   or   P(t1, t2, ...)");
    println!("  term           c   or   f(t1, t2, ...)");
    println!("Precedence, from strongest to weakest: ~, &, |, ->, <->.");
    println!("The body of forall/exists extends as far to the right as possible,");
    println!("so use parentheses to limit it: (forall x. P(x)) & Q");
    println!("A name is a variable only inside the quantifier that binds it,");
    println!("anywhere else it is a constant (or a function if it has arguments).");
    println!("Names can contain letters and digits, but not '_'.");
    println!("Examples:");
    println!("  forall x. Man(x) -> Mortal(x)");
    println!("  exists x. forall y. R(x, y)");
    println!("  P(a) & ~Q(f(a))");
    println!("Please write your formulas for the hypothesis, when you are done just press enter on an empty line");
    loop {
        print!("Formula: ");
        io::stdout().flush().expect("error");
        let mut formula_input = String::new();
        let bytes = io::stdin().read_line(&mut formula_input).expect("error");
        if bytes == 0 || formula_input.trim().is_empty() {
            break;
        }
        match parse_formula(&formula_input) {
            Ok(f) => {
                hypothesis.insert(f);
            }
            Err(e) => {
                println!("{}, riprova", e);
            }
        }
    }
    println!("Now write your conjecture");
    loop {
        print!("Thesis: ");
        io::stdout().flush().expect("error");
        let mut thesis_string = String::new();
        let bytes = io::stdin().read_line(&mut thesis_string).expect("error");
        if bytes == 0 {
            return;
        }
        match parse_formula(&thesis_string) {
            Ok(t) => {
                theorem_prover(hypothesis, t, 2000, 100000);
                break;
            }
            Err(e) => {
                println!("{}, riprova", e);
            }
        }
    }
}