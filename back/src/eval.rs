use crate::board::Stone;
use crate::game::Game;

pub fn evaluate(game: &Game, ai: Stone) -> i32 {
    let mine = game.captured(ai) as i32;
    let theirs = game.captured(ai.other()) as i32;
    (mine - theirs) * 100
}
