use std::fmt::format;
use std::io::{self, Read, Write};
use crate::model::{Effect, GameState, Player};
use crate::rules::Action;

fn describe_effect(effect: &Effect) -> String {
    match effect {
        Effect::Damage(n) => format!("deal {} damage", n),
        Effect::Heal(n) => format!("heal {} health", n),
        Effect::Draw(n) => format!("draw {} cards",n),
        Effect::Shield(n) => format!("block the next {} damage", n),
        Effect::Burn { damage, turns} => { format!("burn for {} damage each turn, for {} turns",damage, turns)}
    }
}
pub fn render(state: &GameState){
    let me = &state.players[state.current];
    let opp = &state.players[1 - state.current];
    for line in &state.log {
        println!("{}",line)
    }
    println!("\n=== Turn {} === {} | {}", state.turn, status(me), status(opp));
    println!("Mana: {}/{}", me.mana,me.max_mana);
    for(i,card) in me.hand.iter().enumerate() {
        println!(" {}) {} ({}) - {}", i+1, card.name, card.cost, describe_effect(&card.effects));
    }
}
fn status(p: &Player) -> String {
    let mut s = format!("{}: {} HP",p.name, p.hp.max(0));
    if p.shield > 0 {
        s.push_str(&format!(" (shield {})", p.shield));
    }
    if p.burn_turns > 0 {
        s.push_str(&format!(" (burning, {} turns)", p.burn_turns));
    }
    s
}
pub fn read_input() -> Option<String> {
    print!("> ");
    io::stdout().flush().unwrap();
    let mut input = String::new();
    let bytes = io::stdin().read_line(&mut input).expect("failed to read stdin");
    if bytes == 0 {
        None
    } else {
        Some(input)
    }
}
pub fn parse_command(input: &str) -> Option<Action> {
    let text = input.trim().to_lowercase();
    if text == "end" {
        return Some(Action::EndTurn)
    }
    match  text.parse::<usize>() {
        Ok(n) if n >= 1 => Some(Action::PlayCard(n - 1)),
        _ => None,
    }
}

pub fn pass_screen(next_name: &str){
    print!("\x1B[2J\x1B[1;1H");
    println!("Turn over. Pass the keyboard to {}.", next_name);
    print!("Press Enter when ready...");
    io::stdout().flush().unwrap();
    let mut ignored = String::new();
    let _ = io::stdin().read_line(&mut ignored);
}