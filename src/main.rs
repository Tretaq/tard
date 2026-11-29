mod model;
mod rules;
mod ui;

use model::{Card, Effect, GameState};
use rules::{apply, Action};
fn main() {
     let mut state = GameState::new();

     loop {
          ui::render(&state);

          let line = match ui::read_input() {
               Some(line) => line,
               None => break,
          };
          let action = match ui::parse_command(&line){
               Some(action) => action,
               None => {
                    println!("Type a card number or 'end'.");
                    continue;
               }
          };
          let ended_turn = matches!(action, Action::EndTurn);

          match apply(&state, action){
               Ok(next) => {
                    state = next;
                    if ended_turn && state.winner.is_none(){
                         ui::pass_screen(&state.players[state.current].name);
                    }
               }
               Err(e) => {
                    state.log.clear();
                    println!("{}",e);
               }
          }

          if let Some(w) = state.winner {
                ui::render(&state);
               println!("{} wins!", state.players[w].name);
               break;
          }
     }
}