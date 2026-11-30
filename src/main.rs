#[path = "./syntax.rs"]
mod syntax;
#[path = "./lexer.rs"]
mod lexer;
#[path = "./parser.rs"]
mod parser;
use syntax::*;

fn main() {
    let nonterminal = Symbol::Nonterminal('S');
    let terminal = Symbol::Terminal('f');
    
    let ab_disjunct = Disjunct::Sequences(
    vec![
        Symbol::Terminal('a'),
        Symbol::Terminal('b'),
        Symbol::Nonterminal('S'),
        Symbol::Terminal('b'),
        Symbol::Terminal('a')
    ]);
    
    let foobar_disjunct = Disjunct::Sequences(vec![terminal.clone()]);
    let production_rule = ProductionRule::new(
        'S',
        &vec![
            ab_disjunct.clone(),
            foobar_disjunct.clone()
        ]
    );

    println!("Nonterminal: {}", nonterminal);
    println!("Terminal: {}", terminal);
    println!("ab Disjunct: {}", ab_disjunct);
    println!("foobar Disjunct: {}", foobar_disjunct);
    println!("Production Rule: {}", production_rule);

    let tokens = lexer::lex("S->abSba | A\nA->aAa|a").expect("this lexer example should be valid");
    let token_strings: Vec<String> = tokens.iter().map(|token| token.to_string()).collect();
    println!("Lexer tokens: {}", token_strings.join(" "));
    
    match parser::parse(&tokens) {
        Ok(langauge) => println!("{}", langauge),
        Err(error) => println!("{}", error)
    };
}
