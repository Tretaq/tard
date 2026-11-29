# Tard

A fantasy card duel for two players on one keyboard, played in terminal and written in rust.

This is my first rust project. For Terra <3 theme: Fantasy

![img.png](img.png)

## How to play 

Players take turns on the same keyboard. At the start of your turn draw a card and your mana refills. Type:

- a **number** to play that card from your hand
- `end` to end your turn 

When a turn ends, the screen clears and asks you to pass the keyboard, so the next player doesn't see your hand.

### Turn rules

- mana equals turn number, capped at 10
- play as many cards as you can afford
- hold up to 5 cards
- lose when reaches 0 hp

### Cards 


| Card              | Cost | Effect                                              |
|-------------------|------|-----------------------------------------------------|
| Goblin Stab       | 1    | Deal 2 damage                                       |
| Fireball          | 4    | Deal 6 damage                                       |
| Healing Spring    | 3    | Restore 5 HP (up to the 20 HP maximum)              |
| Stone Shield      | 2    | Block the next 4 damage                             |
| Ember Curse       | 3    | Burn: 2 damage per turn for 3 turns                 |
| Scholar's Insight | 2    | Draw 2 cards   

## Run it 

You need a recent stable rust toolchain

```bash
git clone https://github.com/Tretaq/tard.git
cd tard 
cargo run --release
```

## TODO 

- More cards (rn this game is practically unplayable with the dopamine spam of today's word)
- Ai opponent 
- Colors 
- LAN 