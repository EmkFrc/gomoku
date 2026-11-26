use crate::board::*;
use crate::eval::evaluate;
use crate::game::Game;
use crate::order::search_moves;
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

pub const WIDTH: usize = 20;
pub const ALL: usize = SIZE * SIZE;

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

pub fn nearby_cells(game: &Game) -> Vec<Pos> {
    let mut moves = Vec::new();

    for y in 0..SIZE {
        for x in 0..SIZE {
            if game.board[y][x] != Cell::Empty {
                continue;
            }
            if !detect_proxi_cell(x, y, game) {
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

pub fn candidates(game: &Game) -> Vec<Pos> {
    nearby_cells(game)
        .into_iter()
        .filter(|&(x, y)| game.is_valid_move(x, y))
        .collect()
}

pub struct Search {
    pub nodes: i64,
    pub width: usize,
    deadline: Option<Instant>,
    can_stop: bool,
    pub stopped: bool,
}

impl Search {
    pub fn new(width: usize, deadline: Option<Instant>) -> Search {
        Search {
            nodes: 0,
            width,
            deadline,
            can_stop: true,
            stopped: false,
        }
    }

    fn visit(&mut self) -> bool {
        self.nodes += 1;
        if self.can_stop
            && !self.stopped
            && let Some(deadline) = self.deadline
        {
            self.stopped = Instant::now() >= deadline;
        }
        self.stopped
    }
}

pub const MAX_DEPTH: i32 = 10;
pub const TIME_LIMIT: Duration = Duration::from_millis(500);

pub fn maxi(
    game: &mut Game,
    s: &mut Search,
    depth: i32,
    ai: Stone,
    mut alpha: i32,
    beta: i32,
) -> i32 {
    if s.visit() {
        return 0;
    }
    if depth <= 0 {
        return evaluate(game, ai);
    }
    let mut max: i32 = -INF;

    for (x, y) in search_moves(game, s.width) {
        let score = match game.play(x, y) {
            Some(w) if w == ai => WIN + depth,
            Some(_) => -WIN - depth,
            None => mini(game, s, depth - 1, ai, alpha, beta),
        };

        game.undo();
        if s.stopped {
            return max;
        }

        max = max.max(score);
        alpha = alpha.max(max);
        if alpha >= beta {
            break;
        }
    }
    max
}

pub fn mini(
    game: &mut Game,
    s: &mut Search,
    depth: i32,
    ai: Stone,
    alpha: i32,
    mut beta: i32,
) -> i32 {
    if s.visit() {
        return 0;
    }
    if depth <= 0 {
        return evaluate(game, ai);
    }
    let mut min: i32 = INF;

    for (x, y) in search_moves(game, s.width) {
        let score = match game.play(x, y) {
            Some(w) if w == ai => WIN + depth,
            Some(_) => -WIN - depth,
            None => maxi(game, s, depth - 1, ai, alpha, beta),
        };

        game.undo();
        if s.stopped {
            return min;
        }

        min = min.min(score);
        beta = beta.min(min);
        if beta <= alpha {
            break;
        }
    }
    min
}

fn root(game: &mut Game, s: &mut Search, depth: i32, first: Option<Pos>) -> Option<(Pos, i32)> {
    s.visit();
    let ai = game.turn;
    let mut moves = search_moves(game, s.width);
    if let Some(i) = first.and_then(|m| moves.iter().position(|&c| c == m)) {
        let m = moves.remove(i);
        moves.insert(0, m);
    }

    let mut best: Option<(Pos, i32)> = None;
    let mut alpha = -INF;
    for (x, y) in moves {
        let score = match game.play(x, y) {
            Some(w) if w == ai => WIN + depth,
            Some(_) => -WIN - depth,
            None => mini(game, s, depth - 1, ai, alpha, INF),
        };
        game.undo();
        if s.stopped {
            return None;
        }
        if best.is_none_or(|(_, b)| score > b) {
            best = Some(((x, y), score));
        }
        alpha = alpha.max(score);
    }
    best
}

pub fn best_move(game: &mut Game, depth: i32) -> SearchResult {
    search(game, depth, WIDTH)
}

pub fn search(game: &mut Game, depth: i32, width: usize) -> SearchResult {
    let start = Instant::now();
    let mut s = Search::new(width, None);
    let found = root(game, &mut s, depth, None);
    SearchResult {
        mv: found.map(|(m, _)| m),
        score: found.map_or(-INF, |(_, v)| v),
        depth,
        nodes: s.nodes,
        elapsed: start.elapsed(),
    }
}

pub fn think(game: &mut Game, limit: Duration, max_depth: i32) -> SearchResult {
    let start = Instant::now();
    let mut s = Search::new(WIDTH, Some(start + limit));
    let mut result = SearchResult {
        mv: None,
        score: -INF,
        depth: 0,
        nodes: 0,
        elapsed: Duration::ZERO,
    };

    for depth in 1..=max_depth.max(1) {
        s.can_stop = depth > 1;
        let Some((mv, score)) = root(game, &mut s, depth, result.mv) else {
            break;
        };
        result.mv = Some(mv);
        result.score = score;
        result.depth = depth;
        if score >= WIN {
            break;
        }
    }
    result.nodes = s.nodes;
    result.elapsed = start.elapsed();
    result
}
