use crate::board::*;
use crate::eval::evaluate;
use crate::game::Game;
use std::time::{Duration, Instant};

#[derive(Debug)]
pub struct SearchResult {
    pub mv: Option<Pos>,
    pub score: i32,
    pub depth: i32,
    pub nodes: i64,
    pub elapsed: Duration,
}

pub const INF: i32 = 1_000_000_000;

pub const WIN: i32 = 1_000_000;

fn detect_proxi_cell(x: usize, y: usize, game: &Game) -> bool {
    for dy in -2..=2 {
        for dx in -2..=2 {
            if let Some((nx, ny)) = step(x, y, dx, dy, 1)
                && game.board[ny][nx] != Cell::Empty
            {
                return true;
            }
        }
    }
    false
}

pub fn candidates(game: &Game) -> Vec<Pos> {
    let mut moves = Vec::new();

    for y in 0..SIZE {
        for x in 0..SIZE {
            if game.board[y][x] != Cell::Empty {
                continue;
            }
            if !detect_proxi_cell(x, y, game) {
                continue;
            }
            if !game.is_valid_move(x, y) {
                continue;
            }
            moves.push((x, y));
        }
    }

    if game.board.iter().flatten().all(|&cell| cell == Cell::Empty) {
        moves.push((SIZE / 2, SIZE / 2));
    }
    moves
}

pub fn maxi(game: &mut Game, depth: i32, ai: Stone, mut alpha: i32, beta: i32) -> i32 {
    game.nodes += 1;

    if depth <= 0 {
        return evaluate(game, ai);
    }
    let mut max: i32 = -INF;

    for (x, y) in candidates(game) {
        let score = match game.play(x, y) {
            Some(w) if w == ai => WIN + depth,
            Some(_) => -WIN - depth,
            None => mini(game, depth - 1, ai, alpha, beta),
        };

        game.undo();

        max = max.max(score);
        alpha = alpha.max(max);
        if alpha >= beta {
            break;
        }
    }
    max
}

pub fn mini(game: &mut Game, depth: i32, ai: Stone, alpha: i32, mut beta: i32) -> i32 {
    game.nodes += 1;

    if depth <= 0 {
        return evaluate(game, ai);
    }
    let mut min: i32 = INF;

    for (x, y) in candidates(game) {
        let score = match game.play(x, y) {
            Some(w) if w == ai => WIN + depth,
            Some(_) => -WIN - depth,
            None => maxi(game, depth - 1, ai, alpha, beta),
        };

        game.undo();

        min = min.min(score);
        beta = beta.min(min);
        if beta <= alpha {
            break;
        }
    }
    min
}

pub fn best_move(game: &mut Game, depth: i32) -> SearchResult {
    let start = Instant::now();
    let mut best_score = -INF;
    let mut best: Option<Pos> = None;
    let ai = game.turn;
    game.nodes = 1;
    let mut alpha = -INF;

    for (x, y) in candidates(game) {
        let score = match game.play(x, y) {
            Some(w) if w == ai => WIN + depth,
            Some(_) => -WIN - depth,
            None => mini(game, depth - 1, ai, alpha, INF),
        };
        game.undo();
        if score > best_score {
            best_score = score;
            best = Some((x, y));
        }
        if best_score > alpha {
            alpha = best_score;
        }
    }
    SearchResult {
        mv: best,
        score: best_score,
        depth,
        nodes: game.nodes,
        elapsed: start.elapsed(),
    }
}
