use std::fmt;
use std::clone;
use std::collections::{HashMap, HashSet};
use std::cmp;

/// Represents a single piece of some disjunct.
/// Note that tokens cannot be used to directly represent languages.
/// Instead, they are created by the lexer and then used by the parser to create languages.
pub enum Token {
    /// Represents a symbol like a terminal or nonterminal.
    Symbol(Symbol),
    /// Represents an empty string like epsilon or lambda.
    Empty,
    /// Represents a disjunction like '|'.
    /// This is used by the parser to seperate disjuncts.
    Disjunction,
    /// Represents a new line like '\n'.
    /// This is used by the parser to seperate product rules.
    NewLine,
    /// Represents a production arrow like `->`.
    Arrow,
    /// Represents the end of a lexxed text.
    End
}

impl cmp::PartialEq for Token {
    fn eq(&self, right: &Token) -> bool {
        match (self, right) {
            (Self::Symbol(left_symbol), Self::Symbol(right_symbol)) => left_symbol == right_symbol,
            (Self::Empty, Self::Empty) => true,
            (Self::Disjunction, Self::Disjunction) => true,
            (Self::NewLine, Self::NewLine) => true,
            (Self::Arrow, Self::Arrow) => true,
            (Self::End, Self::End) => true,
            (_, _) => false
        }
    }
}

impl clone::Clone for Token {
    fn clone(&self) -> Self {
        match self {
            Self::Symbol(symbol) => Self::Symbol(symbol.clone()),
            Self::Empty => Self::Empty,
            Self::Disjunction => Self::Disjunction,
            Self::NewLine => Self::NewLine,
            Self::Arrow => Self::Arrow,
            Self::End => Self::End
        }
    }
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Symbol(symbol) => write!(f, "{}", symbol),
            Self::Empty => write!(f, "Empty"),
            Self::Disjunction => write!(f, "|"),
            Self::NewLine => write!(f, "\\n"),
            Self::Arrow => write!(f, "->"),
            Self::End => write!(f, "End")
        }
    }
}

/// Represents a nonterminal or terminal symbol.
pub enum Symbol {
    /// A nonterminal character in a context free grammar.
    Nonterminal(char),
    /// A terminal character in a context free grammar.
    Terminal(char)
}

impl cmp::PartialEq for Symbol {
    fn eq(&self, right: &Symbol) -> bool {
        match (self, right) {
            (Self::Nonterminal(left_ch), Self::Nonterminal(right_ch)) => left_ch == right_ch,
            (Self::Terminal(left_ch), Self::Terminal(right_ch)) => left_ch == right_ch,
            (_, _) => false
        }
    }
}

impl clone::Clone for Symbol {
    fn clone(&self) -> Self {
        match self {
            Self::Nonterminal(ch) => Self::Nonterminal(*ch),
            Self::Terminal(ch) => Self::Terminal(*ch)
        }
    }
}

impl fmt::Display for Symbol {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Nonterminal(ch) => write!(f, "{}", ch),
            Self::Terminal(st) => write!(f, "{}", st)
        }
    }
}

/// Represents a disjunct of a production rule.
/// This is mainly used to store a series of symbols or an empty string.
#[derive(PartialEq)]
pub enum Disjunct {
    /// A series of symbols.
    Sequences(Vec<Symbol>),
    /// An empty string with no symbols/characters.
    Empty,
    /// A null string that signifies the disjunct cannot be evaluated.
    Null
}

impl Disjunct {
    /// Computes the derivative of a single disjunct with respect to `ch`.
    /// Note: For leading nonterminals, `ContextFreeLanguage::get_derivative` handles
    /// full grammar expansion; this handles direct terminal/empty/null reductions.
    /// Commented out as it's not used.
    /*pub fn get_derivative(&self, ch: char) -> Self {
        match self {
            Disjunct::Empty | Disjunct::Null => Disjunct::Null,
            Disjunct::Sequences(symbols) => {
                if symbols.is_empty() {
                    return Disjunct::Null;
                }
                match &symbols[0] {
                    Symbol::Terminal(t) => {
                        if *t == ch {
                            if symbols.len() == 1 {
                                Disjunct::Empty
                            } else {
                                Disjunct::Sequences(symbols[1..].to_vec())
                            }
                        } else {
                            Disjunct::Null
                        }
                    }
                    // Without full grammar context, a single nonterminal stays as a sequence
                    Symbol::Nonterminal(_) => Disjunct::Sequences(symbols.clone()),
                }
            }
        }
    }*/

    /// Helper to check if this disjunct is nullable given a set of known nullable nonterminals.
    fn is_nullable(&self, nullable_nts: &HashSet<char>) -> bool {
        match self {
            Disjunct::Empty => true,
            Disjunct::Null => false,
            Disjunct::Sequences(symbols) => symbols.iter().all(|sym| match sym {
                Symbol::Terminal(_) => false,
                Symbol::Nonterminal(nt) => nullable_nts.contains(nt),
            }),
        }
    }
}

impl clone::Clone for Disjunct {
    fn clone(&self) -> Self {
        match self {
            Self::Sequences(symbols) => Self::Sequences(symbols.clone()),
            Self::Empty => Self::Empty,
            Self::Null => Self::Null
        }
    }
}

impl fmt::Display for Disjunct {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::Sequences(symbols) => {
                let mut display_str = String::from("");

                for symbol in symbols.iter() {
                    display_str.push_str(&format!("{}", symbol));
                }

                write!(f, "{}", display_str)
            },
            Self::Empty => write!(f, "Empty"),
            Self::Null => write!(f, "Null")
        }
    }
}

/// Represents a production rule of a nonterminal symbol.
pub struct ProductionRule {
    /// The nonterminal that points to the production rule.
    nonterminal: char,
    /// The disjuncts that make up the production rule.
    disjuncts: Vec<Disjunct>
}

impl ProductionRule {
    /// Creates a new production rule.
    pub fn new(nonterminal: char, disjuncts: &Vec<Disjunct>) -> Self {
        ProductionRule {
            nonterminal: nonterminal,
            disjuncts: disjuncts.clone()
        }
    }

    /// Gets the nonterminal affilated with the rule.
    pub fn get_nonterminal(&self) -> char {
        self.nonterminal
    }

    // Unused
    /*
    pub fn get_derivative(&self, ch: char) -> Self {
        let mut derived_disjuncts = Vec::new();

        for disjunct in &self.disjuncts {
            let d = disjunct.get_derivative(ch);
            if d != Disjunct::Null && !derived_disjuncts.contains(&d) {
                derived_disjuncts.push(d);
            }
        }

        if derived_disjuncts.is_empty() {
            derived_disjuncts.push(Disjunct::Null);
        }
        
        ProductionRule { 
            nonterminal: self.nonterminal,
            disjuncts: derived_disjuncts,
        }
    }
    */

    // Unused
    /*pub fn contains_empty_string(&self) -> bool {
        self.disjuncts.iter().any(|d| match d {
            Disjunct::Empty => true,
            Disjunct::Sequences(syms) => syms.is_empty(),
            Disjunct::Null => false,
        })
    }*/
    
    /// Determines whether or not this production rule is null.
    pub fn is_null(&self) -> bool {
        self.disjuncts.is_empty() || self.disjuncts.iter().all(|d| *d == Disjunct::Null)
    }
}

impl clone::Clone for ProductionRule {
    fn clone(&self) -> Self {
        ProductionRule {
            nonterminal: self.nonterminal,
            disjuncts: self.disjuncts.clone()
        }
    }
}

impl fmt::Display for ProductionRule {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut display_str = String::from(&format!("{}->", self.nonterminal));
        
        for disjunct in &self.disjuncts.iter().as_slice()[0..self.disjuncts.len() - 1] {
            display_str.push_str(&format!("{}", disjunct));
            display_str.push('|');
        }
        
        display_str.push_str(&match self.disjuncts.last() {
            Some(value) => format!("{}", value),
            None => String::from("NONE")
        });

        write!(f, "{}", display_str)
    }
}

/// Represents a context free language that can be matched with strings.
pub struct ContextFreeLanguage {
    /// The starting symbol/nonterminal for the language.
    start_symbol: char,
    /// The hashmap of production rules in which the keys are nonterminals
    /// that points to its correlated value which is a production rule.
    production_rules_map: HashMap<char, ProductionRule>
}

impl ContextFreeLanguage {
    /// Creates a new context free language.
    pub fn new(production_rules_map: &HashMap<char, ProductionRule>) -> Self {
        ContextFreeLanguage {
            start_symbol: 'S',
            production_rules_map: production_rules_map.clone()
        }
    }

    /// Computes all nullable nonterminals in the grammar using fixed-point iteration.
    fn get_nullable_nonterminals(&self) -> HashSet<char> {
        let mut nullable = HashSet::new();
        let mut changed = true;

        while changed {
            changed = false;
            for (&nt, rule) in &self.production_rules_map {
                if !nullable.contains(&nt) {
                    if rule.disjuncts.iter().any(|d| d.is_nullable(&nullable)) {
                        nullable.insert(nt);
                        changed = true;
                    }
                }
            }
        }

        nullable
    }

    /// Recursively computes the derivative of a disjunct within the full grammar context.
    fn derive_disjunct(
        &self,
        disjunct: &Disjunct,
        ch: char,
        nullable: &HashSet<char>,
        deriv_map: &mut HashMap<char, char>,
        used_chars: &mut HashSet<char>,
        new_rules: &mut HashMap<char, ProductionRule>,
    ) -> Vec<Disjunct> {
        match disjunct {
            Disjunct::Empty | Disjunct::Null => vec![],
            Disjunct::Sequences(symbols) => {
                if symbols.is_empty() {
                    return vec![];
                }

                match &symbols[0] {
                    Symbol::Terminal(t) => {
                        if *t == ch {
                            if symbols.len() == 1 {
                                vec![Disjunct::Empty]
                            } else {
                                vec![Disjunct::Sequences(symbols[1..].to_vec())]
                            }
                        } else {
                            vec![]
                        }
                    }
                    Symbol::Nonterminal(nt) => {
                        let mut results = Vec::new();
                        let rest = &symbols[1..];

                        // Part 1: D_c(nt) * rest
                        let derived_nt = self.derive_nonterminal(
                            *nt,
                            ch,
                            nullable,
                            deriv_map,
                            used_chars,
                            new_rules,
                        );

                        let mut seq = vec![Symbol::Nonterminal(derived_nt)];
                        seq.extend_from_slice(rest);
                        results.push(Disjunct::Sequences(seq));

                        // Part 2: If nt is nullable, also include D_c(rest)
                        if nullable.contains(nt) && !rest.is_empty() {
                            let rest_disjunct = Disjunct::Sequences(rest.to_vec());
                            let rest_derivs = self.derive_disjunct(
                                &rest_disjunct,
                                ch,
                                nullable,
                                deriv_map,
                                used_chars,
                                new_rules,
                            );
                            for d in rest_derivs {
                                if !results.contains(&d) {
                                    results.push(d);
                                }
                            }
                        }

                        results
                    }
                }
            }
        }
    }
    
    /// Create a new nonterminal for the language.
    fn allocate_fresh_nonterminal(used_chars: &mut HashSet<char>) -> char {
    ('\u{E000}'..='\u{F8FF}')
        .find(|symbol| used_chars.insert(*symbol))
        .expect("Ran out of nonterminal symbols")
    }

    /// Computes or retrieves the derivative production rule for a given nonterminal `nt`.
    fn derive_nonterminal(
        &self,
        nt: char,
        ch: char,
        nullable: &HashSet<char>,
        deriv_map: &mut HashMap<char, char>,
        used_chars: &mut HashSet<char>,
        new_rules: &mut HashMap<char, ProductionRule>,
    ) -> char {
        if let Some(&existing_derived_nt) = deriv_map.get(&nt) {
            return existing_derived_nt;
        }

        let derived_nt = Self::allocate_fresh_nonterminal(used_chars);
        deriv_map.insert(nt, derived_nt);

        let mut derived_disjuncts = Vec::new();

        if let Some(rule) = self.production_rules_map.get(&nt) {
            for disjunct in &rule.disjuncts {
                let d_list = self.derive_disjunct(
                    disjunct,
                    ch,
                    nullable,
                    deriv_map,
                    used_chars,
                    new_rules,
                );
                for d in d_list {
                    if d != Disjunct::Null && !derived_disjuncts.contains(&d) {
                        derived_disjuncts.push(d);
                    }
                }
            }
        }

        if derived_disjuncts.is_empty() {
            derived_disjuncts.push(Disjunct::Null);
        }

        new_rules.insert(
            derived_nt,
            ProductionRule::new(derived_nt, &derived_disjuncts),
        );

        derived_nt
    }

    /// Gets the derivative of this language in relation to the given character.
    pub fn get_derivative(&self, ch: char) -> Self {
        if !self.production_rules_map.contains_key(&self.start_symbol) {
            return Self::new(&HashMap::new());
        }

        let nullable = self.get_nullable_nonterminals();
        let mut new_rules = self.production_rules_map.clone();
        let mut used_chars: HashSet<char> = self.production_rules_map.keys().cloned().collect();
        let mut deriv_map: HashMap<char, char> = HashMap::new();

        // Keep the existing start rule for recursive references in the derivative.
        let start_symbol = self.derive_nonterminal(
            self.start_symbol,
            ch,
            &nullable,
            &mut deriv_map,
            &mut used_chars,
            &mut new_rules,
        );

        ContextFreeLanguage {
            start_symbol,
            production_rules_map: new_rules,
        }
    }

    /// Determines whether or not this language contains/accepts an empty string.
    pub fn contains_empty_string(&self) -> bool {
        let nullable = self.get_nullable_nonterminals();
        nullable.contains(&self.start_symbol)
    }

    /// Determines if this language is null or not.
    pub fn is_null(&self) -> bool {
        match self.production_rules_map.get(&self.start_symbol) {
            None => true,
            Some(start_rule) => start_rule.is_null(),
        }
    }

    /// Determines if the given string is within this language.
    pub fn matches(&self, string: &String) -> bool {
        let mut current_lang = self.clone();

        for ch in string.chars() {
            if current_lang.is_null() {
                return false;
            }
            current_lang = current_lang.get_derivative(ch);
        }

        current_lang.contains_empty_string()
    }
}

impl clone::Clone for ContextFreeLanguage {
    fn clone(&self) -> Self {
        ContextFreeLanguage {
            start_symbol: self.start_symbol,
            production_rules_map: self.production_rules_map.clone()
        }
    }
}

impl fmt::Display for ContextFreeLanguage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut display_string = String::from("");

        for (_, production_rule) in self.production_rules_map.iter() {
            display_string.push_str(&format!("{}\n", production_rule));
        }

        write!(f, "{}", display_string)
    }
}

#[cfg(test)]
mod tests {
    use crate::{lexer, parser};

    #[test]
    fn matches_recursive_references_to_the_start_rule() {
        let tokens = lexer::lex("S->aSb|ab").unwrap();
        let language = parser::parse(&tokens).unwrap_or_else(|error| panic!("{error}"));

        for candidate in ["ab", "aabb", "aaabbb"] {
            assert!(language.matches(&candidate.to_owned()), "rejected {candidate}");
        }
        assert!(!language.matches(&String::from("abb")));
    }
}
