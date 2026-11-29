use std::fmt;
use std::fmt::write;
use std::os::linux::raw::stat;
use crate::model::{DrawResult, Effect, GameState};

#[derive(Debug,Clone)]
pub enum Action{
    PlayCard(usize),
    EndTurn,
}

#[derive(Debug, Clone)]
pub enum GameError {
    InvalidCardIndex,
    NotEnoughMana {needed: u32, have: u32},
    GameOver,
}

pub fn apply(state: &GameState, action: Action) -> Result<GameState, GameError>{
    if state.winner.is_some(){
        return Err(GameError::GameOver);
    }
    let mut next = state.clone();
    next.log.clear();
    match action {
        Action::PlayCard(index) => play_card(&mut next, index)?,
        Action::EndTurn => end_turn(&mut next),
    }
    Ok(next)
}

fn play_card(state: &mut GameState, index: usize) -> Result<(), GameError> {
    let cur = state.current;
    let opp = 1 - cur;
    if index >= state.players[cur].hand.len(){
        return Err(GameError::InvalidCardIndex)
    }
    let cost = state.players[cur].hand[index].cost;
    if state.players[cur].mana < cost {
        return Err(GameError::NotEnoughMana {needed: cost, have: state.players[cur].mana})
    }
    let card = state.players[cur].hand.remove(index);
    state.players[cur].mana -= cost;
    state.log.push(format!("{} casts {}.", state.players[cur].name,card.name));
    apply_effect(state,cur,opp,card.effects);
    check_winner(state);
    Ok(())
}
fn apply_effect(state: &mut GameState, cur: usize, opp: usize, effect: Effect){
    match effect {
        Effect::Damage(amount) => {
            let blocked = state.players[opp].take_damage(amount);
            let mut line = format!(" {} takes {} damage", state.players[opp].name,amount - blocked);
            if(blocked > 0){
                line.push_str(&format!(" ({} blocked by shield)", blocked));
            }
            line.push_str(&format!(". ({} HP)", state.players[opp].hp.max(0)));
            state.log.push(line);
        }
        Effect::Draw(count) => {
            let mut drawn = 0;
            for _ in 0..count {
                if state.players[cur].draw_card() == DrawResult::Drawn {
                    drawn += 1;
                }
            }
            let line = format!(" {} draws {} card(s).", state.players[cur].name, drawn);
            state.log.push(line);
        }
        Effect::Heal(amount) => {
            let healed = state.players[cur].heal(amount);
            let line = format!(
                " {} restores {} HP. ({}) HP",
                state.players[cur].name,
                healed,
                state.players[cur].hp
            );
            state.log.push(line);
        }
        Effect::Shield(ammount) => {
            state.players[cur].shield += ammount;
            let line = format!(
                " {} gains {} shield. (shield {})",
                state.players[cur].name,
                ammount,
                state.players[cur].shield
            );
            state.log.push(line);
        }
        Effect::Burn {damage,turns} => {
            state.players[opp].burn_damage = damage;
            state.players[opp].burn_turns = turns;
            let line = format!(
                " {} is burning: {} damage for {} turns.",
                state.players[opp].name,
                damage,
                turns
            );
            state.log.push(line);
        }

    }
}
fn tick_burn(state: &mut GameState) {
     let cur = state.current;
    if state.players[cur].burn_turns == 0 {
        return;
    }
    let damage = state.players[cur].burn_damage;
    state.players[cur].hp -= damage;
    state.players[cur].burn_turns -= 1;
    let line = format!(
        "Burn ticks: {} takes {}. ({} HP, {} turns left)",
        state.players[cur].name,
        damage,
        state.players[cur].hp.max(0),
        state.players[cur].burn_turns
    );
    state.log.push(line);
}
fn end_turn(state: &mut GameState){
    state.current = 1 - state.current;
    if state.current == 0 {
        state.turn += 1;
    }
    tick_burn(state);
    check_winner(state);
    if state.winner.is_none() {
        state.start_turn();
    }
}
fn check_winner(state: &mut GameState){
    if state.players[0].hp <= 0 {
        state.winner = Some(1);
    } else if state.players[1].hp <= 0 {
        state.winner     = Some(0);
    }
}
impl fmt::Display for GameError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            GameError::InvalidCardIndex => write!(f, "There is no such card in your hand."),
            GameError::NotEnoughMana { needed, have } => write!(f, "Not enough mana: the card costs {} but you have {}.", needed, have),
            GameError::GameOver => write!(f, "The game is over."),
        }
    }
}