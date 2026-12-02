use std::cmp::PartialEq;
use std::collections::HashMap;
use std::env::current_exe;
use crate::exercise10::solution::Symbol::Specific;

type state = usize;

#[derive(Copy, Clone)]
enum Symbol {
    Specific(u8),
    All                 // means .
}

impl Symbol {
    fn new (symbol: u8) -> Symbol {
        match symbol {
            b'.' => Symbol::All,
            _ => Symbol::Specific(symbol)
        }
    }
}


struct Token {
    symbol: Symbol,
    is_star: bool       // means appending * operator
}

impl Token {
    fn new(c: u8, is_star: bool) -> Token {
        Token { symbol : Symbol::new(c), is_star } // why i cant delete symbol : here?
    }
}

struct Transition {
    next_state: state,
    symbol: Option<Symbol>, // => None means epsilon transition
}

impl Transition {
    fn new(next: state, sym: Option<Symbol>) -> Transition {
        Transition { next_state: next, symbol: sym }
    }

    fn is_appliable(&self, c: u8) -> bool {
        match self.symbol {
            Some(Symbol::All) => true,
            Some(Symbol::Specific(v)) => v == c,
            None => false
        }
    }
}


//Todo combine same star tokens
fn construct_query(s: &String) -> Vec<Token> {
    let mut tokens: Vec<Token> = Vec::new();
    let mut index = 0;
    while index < s.len() {
        let c = s.as_bytes()[index];
        let mut is_star = false;
        if index + 1 < s.len() {
            if s.as_bytes()[index+1] == '*' as u8 {
                is_star = true;
                index += 1;
            }
        }
        tokens.push(Token::new(c, is_star));
        index += 1;
        while index < s.len()  && s.as_bytes()[index] == '*' as u8 {
            index += 1;
        }
    }
    tokens
}

impl PartialEq for Symbol {
    fn eq(&self, other: &Self) -> bool {
        match self {
            Symbol::All => {
                match other {
                    Symbol::All => true,
                    _ => false
                }
            },
            Symbol::Specific(v) => {
                match other {
                    Symbol::Specific(v2) => v == v2,
                    _ => false
                }
            }
        }
    }
}

fn simplify_query(tokens: &mut Vec<Token>) {
    for i in (1..tokens.len()).rev() {
        let a = &tokens[i];
        let b = &tokens[i - 1];
        if a.is_star && b.is_star && a.symbol == b.symbol {
            tokens.remove(i);
        }
    }
}

struct NFA<> {
    state_count: usize,
    start_state: state,
    accepting_states: Vec<state>,
    transitions: Vec<Vec<Transition>>
}

impl NFA {

    pub fn new() -> NFA {
        NFA {state_count: 0, start_state: 0, accepting_states: vec![], transitions: vec![vec![]]}
    }

    pub fn add_and_get_new_state(&mut self) -> state {
        self.state_count += 1;
        self.transitions.push(vec![]);
        self.state_count
    }

    pub fn add_accepting_state(&mut self, state: state) {
        if !self.accepting_states.contains(&state) {
            self.accepting_states.push(state);
        }
    }

    pub fn add_transition(&mut self, from: state, transition: Transition) {
        self.transitions[from].push(transition);
    }

    pub fn find_next_states(&self, from: &state, c: u8) -> Vec<&state> {
        let mut next_states: Vec<&state> = Vec::new();
        for t in self.transitions[*from].iter() {
            if t.is_appliable(c) {
                next_states.push(&t.next_state);
            }
        }
        next_states
    }

    pub fn eclose(&self, s: &state) -> Vec<state> {
        let mut result = vec![*s];
        for t in self.transitions.get(*s).unwrap() {
            if t.symbol.is_none() {
                let mut a = self.eclose(&t.next_state);
                result.append(&mut a);
            }
        }
        result
    }
}

fn construct_nfa(tokens: Vec<Token>) -> NFA {
    let mut nfa = NFA::new();
    let mut current_state = nfa.start_state;
    for i in 0..tokens.len() {
        let token = &tokens[i];
        let new_state = nfa.add_and_get_new_state();
        if token.is_star {
            let t = Transition::new(new_state, None);
            nfa.add_transition(current_state, t);
            let t2 = Transition::new(new_state, Some(token.symbol));
            nfa.add_transition(new_state, t2);
        }
        else {
            let t = Transition::new(new_state, Some(token.symbol));
            nfa.add_transition(current_state, t);
        }
        if (i == tokens.len() - 1) {
            nfa.add_accepting_state(new_state);
        }
        current_state = new_state;
    }
    nfa
}


pub struct Solution {}

impl Solution {

    pub fn is_match(s: String, p: String) -> bool {
        let mut tokens = construct_query(&p);
        simplify_query(&mut tokens);
        let nfa = construct_nfa(tokens);
        let mut current_states = nfa.eclose(&nfa.start_state);
        let mut next_states: Vec<&state> = Vec::new();
        for c in s.as_bytes() {
            for s in current_states.iter() {
                let mut a = nfa.find_next_states(s, *c);
                next_states.append(&mut a);
            }
            if next_states.is_empty() {
                return false;
            }
            current_states.clear();
            for x in next_states.iter() {
                for y in nfa.eclose(x) {
                    current_states.push(y); //contains duplicates now
                }
            }
            next_states.clear();
        }
        for s in current_states.iter() {
            if nfa.accepting_states.contains(&s) {
                return true;
            }
        }
        false
    }
}