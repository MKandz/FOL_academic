// parser.rs
//
// Trasforma una stringa in una `Formula`.
//
// Sintassi accettata:
//   negazione        ~F
//   congiunzione     F & G
//   disgiunzione     F | G
//   implicazione     F -> G        (associativa a destra)
//   doppia impl.     F <-> G       (associativa a sinistra)
//   universale       forall x. F   (il corpo si estende il più a destra possibile)
//   esistenziale     exists x. F
//   parentesi        ( F )
//   atomo            P   oppure   P(t1, ..., tn)
//   termine          c   oppure   f(t1, ..., tn)   oppure una variabile legata
//
// Precedenza, dalla più debole alla più forte: <->, ->, |, &, ~ e quantificatori.
//
// Un identificatore è una variabile solo se è legato da un quantificatore che lo racchiude;
// altrimenti è una costante (o una funzione, se ha argomenti).
// I nomi non possono contenere '_' (riservato a x_N, sk_N, u_N).
//
// Assunzioni sulla sintassi dei tipi in `syntax.rs`:
//   Formula::Atomic(Atom), Formula::Not(Box<Formula>),
//   Formula::And / Or / Implies / Ifaif (Box<Formula>, Box<Formula>),
//   Formula::Close(Quantifier, Box<Formula>),
//   Quantifier::Forall(String) / Quantifier::Exists(String),
//   Atom { predicative: String, terms: Vec<Term> },
//   Term::Var(String) / Term::Func(String, Vec<Term>).

use crate::syntax::{Atom, Formula, Quantifier, Term};

#[derive(Debug, Clone, PartialEq)]
pub struct ParseError {
    pub message: String,
    pub position: usize,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "errore alla posizione {}: {}", self.position, self.message)
    }
}

fn fail<T>(message: String, position: usize) -> Result<T, ParseError> {
    Err(ParseError { message, position })
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Ident(String),
    LParen,
    RParen,
    Comma,
    Dot,
    Not,
    And,
    Or,
    Implies,
    Iff,
    Forall,
    Exists,
}

fn tokenize(input: &str) -> Result<Vec<(Token, usize)>, ParseError> {
    let chars: Vec<char> = input.chars().collect();
    let mut tokens: Vec<(Token, usize)> = Vec::new();
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        match c {
            '(' => {
                tokens.push((Token::LParen, i));
                i += 1;
            }
            ')' => {
                tokens.push((Token::RParen, i));
                i += 1;
            }
            ',' => {
                tokens.push((Token::Comma, i));
                i += 1;
            }
            '.' => {
                tokens.push((Token::Dot, i));
                i += 1;
            }
            '~' => {
                tokens.push((Token::Not, i));
                i += 1;
            }
            '&' => {
                tokens.push((Token::And, i));
                i += 1;
            }
            '|' => {
                tokens.push((Token::Or, i));
                i += 1;
            }
            '-' => {
                if i + 1 < chars.len() && chars[i + 1] == '>' {
                    tokens.push((Token::Implies, i));
                    i += 2;
                } else {
                    return fail(String::from("atteso '->'"), i);
                }
            }
            '<' => {
                if i + 2 < chars.len() && chars[i + 1] == '-' && chars[i + 2] == '>' {
                    tokens.push((Token::Iff, i));
                    i += 3;
                } else {
                    return fail(String::from("atteso '<->'"), i);
                }
            }
            _ if c.is_alphabetic() => {
                let start = i;
                let mut name = String::new();
                while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                    name.push(chars[i]);
                    i += 1;
                }
                if name.contains('_') {
                    return fail(
                        format!("il nome '{}' contiene '_', carattere riservato", name),
                        start,
                    );
                }
                let token = if name == "forall" {
                    Token::Forall
                } else if name == "exists" {
                    Token::Exists
                } else {
                    Token::Ident(name)
                };
                tokens.push((token, start));
            }
            _ => {
                return fail(format!("carattere non valido '{}'", c), i);
            }
        }
    }
    Ok(tokens)
}

struct Parser {
    tokens: Vec<(Token, usize)>,
    pos: usize,
    bound: Vec<String>,
    end: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos).map(|(token, _)| token)
    }

    fn position(&self) -> usize {
        match self.tokens.get(self.pos) {
            Some((_, position)) => *position,
            None => self.end,
        }
    }

    fn advance(&mut self) {
        self.pos += 1;
    }

    fn expect(&mut self, expected: Token, what: &str) -> Result<(), ParseError> {
        if self.peek() == Some(&expected) {
            self.advance();
            Ok(())
        } else {
            fail(format!("atteso {}", what), self.position())
        }
    }

    fn parse_formula(&mut self) -> Result<Formula, ParseError> {
        self.parse_iff()
    }

    fn parse_iff(&mut self) -> Result<Formula, ParseError> {
        let mut left = self.parse_implies()?;
        while self.peek() == Some(&Token::Iff) {
            self.advance();
            let right = self.parse_implies()?;
            left = Formula::Ifaif(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_implies(&mut self) -> Result<Formula, ParseError> {
        let left = self.parse_or()?;
        if self.peek() == Some(&Token::Implies) {
            self.advance();
            let right = self.parse_implies()?;
            return Ok(Formula::Implies(Box::new(left), Box::new(right)));
        }
        Ok(left)
    }

    fn parse_or(&mut self) -> Result<Formula, ParseError> {
        let mut left = self.parse_and()?;
        while self.peek() == Some(&Token::Or) {
            self.advance();
            let right = self.parse_and()?;
            left = Formula::Or(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Formula, ParseError> {
        let mut left = self.parse_unary()?;
        while self.peek() == Some(&Token::And) {
            self.advance();
            let right = self.parse_unary()?;
            left = Formula::And(Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Formula, ParseError> {
        match self.peek().cloned() {
            Some(Token::Not) => {
                self.advance();
                let inner = self.parse_unary()?;
                Ok(Formula::Not(Box::new(inner)))
            }
            Some(Token::Forall) => self.parse_quantifier(true),
            Some(Token::Exists) => self.parse_quantifier(false),
            _ => self.parse_primary(),
        }
    }

    fn parse_quantifier(&mut self, universal: bool) -> Result<Formula, ParseError> {
        self.advance(); // forall oppure exists
        let name = match self.peek().cloned() {
            Some(Token::Ident(name)) => name,
            _ => {
                return fail(
                    String::from("atteso il nome di una variabile dopo il quantificatore"),
                    self.position(),
                );
            }
        };
        self.advance();
        self.expect(Token::Dot, "'.' dopo la variabile del quantificatore")?;

        self.bound.push(name.clone());
        let body = self.parse_formula();
        self.bound.pop();
        let body = body?;

        let quantifier = if universal {
            Quantifier::Forall(name)
        } else {
            Quantifier::Exists(name)
        };
        Ok(Formula::Close(quantifier, Box::new(body)))
    }

    fn parse_primary(&mut self) -> Result<Formula, ParseError> {
        match self.peek().cloned() {
            Some(Token::LParen) => {
                self.advance();
                let inner = self.parse_formula()?;
                self.expect(Token::RParen, "')'")?;
                Ok(inner)
            }
            Some(Token::Ident(name)) => {
                let position = self.position();
                self.advance();
                if self.bound.contains(&name) {
                    return fail(
                        format!("'{}' è una variabile, non può essere un predicato", name),
                        position,
                    );
                }
                let terms = self.parse_arguments()?;
                Ok(Formula::Atomic(Atom {
                    predicative: name,
                    terms,
                }))
            }
            _ => fail(String::from("attesa una formula"), self.position()),
        }
    }

    // Se segue '(' legge uno o più termini separati da ',' fino a ')'; altrimenti nessun argomento.
    fn parse_arguments(&mut self) -> Result<Vec<Term>, ParseError> {
        let mut terms: Vec<Term> = Vec::new();
        if self.peek() != Some(&Token::LParen) {
            return Ok(terms);
        }
        self.advance();
        terms.push(self.parse_term()?);
        while self.peek() == Some(&Token::Comma) {
            self.advance();
            terms.push(self.parse_term()?);
        }
        self.expect(Token::RParen, "')' oppure ','")?;
        Ok(terms)
    }

    fn parse_term(&mut self) -> Result<Term, ParseError> {
        match self.peek().cloned() {
            Some(Token::Ident(name)) => {
                let position = self.position();
                self.advance();
                if self.bound.contains(&name) {
                    if self.peek() == Some(&Token::LParen) {
                        return fail(
                            format!("la variabile '{}' non può avere argomenti", name),
                            position,
                        );
                    }
                    return Ok(Term::Var(name));
                }
                let arguments = self.parse_arguments()?;
                Ok(Term::Func(name, arguments))
            }
            _ => fail(String::from("atteso un termine"), self.position()),
        }
    }
}

pub fn parse_formula(input: &str) -> Result<Formula, ParseError> {
    let tokens = tokenize(input)?;
    let mut parser = Parser {
        tokens,
        pos: 0,
        bound: Vec::new(),
        end: input.chars().count(),
    };
    let formula = parser.parse_formula()?;
    if parser.pos < parser.tokens.len() {
        let (token, position) = &parser.tokens[parser.pos];
        return fail(format!("token inatteso {:?}", token), *position);
    }
    Ok(formula)
}