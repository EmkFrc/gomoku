use crate::board::*;
use crate::game::Game;
use crate::minmax::nearby_cells;
use crate::rules::{CAPTURES_TO_WIN, find_captures};
use std::cmp::Reverse;
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shape {
    Five,
    OpenFour,
    Four,
    OpenThree,
    Three,
    OpenTwo,
    Two,
    Nothing,
}

const EMPTY: u8 = 0;
const MINE: u8 = 1;
const WALL: u8 = 2;
const CENTER: usize = 4;
type Row = [u8; 9];

fn is_five(row: &Row) -> bool {
    (0..=CENTER).any(|start| row[start..start + 5].iter().all(|&c| c == MINE))
}

fn winning_cells(row: &Row) -> usize {
    let mut count = 0;
    for i in 0..row.len() {
        if row[i] == EMPTY {
            let mut r = *row;
            r[i] = MINE;
            if is_five(&r) {
                count += 1;
            }
        }
    }
    count
}

fn is_open_three(row: &Row) -> bool {
    (1..=7).any(|i| {
        if row[i] != EMPTY {
            return false;
        }
        let mut r = *row;
        r[i] = MINE;
        let mut lo = CENTER;
        while lo > 0 && r[lo - 1] == MINE {
            lo -= 1;
        }
        let mut hi = CENTER;
        while hi < 8 && r[hi + 1] == MINE {
            hi += 1;
        }
        hi - lo + 1 == 4
            && (lo..=hi).contains(&i)
            && lo > 0
            && hi < 8
            && r[lo - 1] == EMPTY
            && r[hi + 1] == EMPTY
    })
}

fn one_more(row: &Row, test: impl Fn(&Row) -> bool) -> bool {
    (0..row.len()).any(|i| {
        if row[i] != EMPTY {
            return false;
        }
        let mut r = *row;
        r[i] = MINE;
        test(&r)
    })
}

fn classify(row: &Row) -> Shape {
    if is_five(row) {
        return Shape::Five;
    }
    match winning_cells(row) {
        0 => {}
        1 => return Shape::Four,
        _ => return Shape::OpenFour,
    }
    if is_open_three(row) {
        Shape::OpenThree
    } else if one_more(row, |r| winning_cells(r) > 0) {
        Shape::Three
    } else if one_more(row, is_open_three) {
        Shape::OpenTwo
    } else if (0..=CENTER).any(|s| {
        let w = &row[s..s + 5];
        !w.contains(&WALL) && w.iter().filter(|&&c| c == MINE).count() >= 2
    }) {
        Shape::Two
    } else {
        Shape::Nothing
    }
}

const ROWS: usize = 6561;

fn table() -> &'static [(Shape, bool); ROWS] {
    static TABLE: OnceLock<[(Shape, bool); ROWS]> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut table = [(Shape::Nothing, false); ROWS];
        for (code, entry) in table.iter_mut().enumerate() {
            let mut row = [EMPTY; 9];
            let mut rest = code;
            for i in (0..9).filter(|&i| i != CENTER) {
                row[i] = (rest % 3) as u8;
                rest /= 3;
            }
            row[CENTER] = MINE;
            *entry = (classify(&row), is_open_three(&row));
        }
        table
    })
}

fn row_code(board: &Board, x: usize, y: usize, (dx, dy): (i32, i32), owner: Cell) -> usize {
    let mut code = 0;
    let mut weight = 1;
    for k in (-4..=4).filter(|&k| k != 0) {
        let digit = match cell_at(board, x, y, dx, dy, k) {
            Some(Cell::Empty) => EMPTY,
            Some(c) if c == owner => MINE,
            _ => WALL,
        };
        code += digit as usize * weight;
        weight *= 3;
    }
    code
}

pub fn shape_at(board: &Board, x: usize, y: usize, dir: (i32, i32), owner: Cell) -> Shape {
    table()[row_code(board, x, y, dir, owner)].0
}

pub fn free_three_at(board: &Board, x: usize, y: usize, dir: (i32, i32), owner: Cell) -> bool {
    table()[row_code(board, x, y, dir, owner)].1
}

#[derive(Default)]
struct Shapes {
    five: i32,
    open_four: i32,
    four: i32,
    open_three: i32,
    three: i32,
    open_two: i32,
    two: i32,
    free_three: i32,
}

impl Shapes {
    fn at(board: &Board, x: usize, y: usize, owner: Cell) -> Shapes {
        let mut s = Shapes::default();
        for dir in DIRECTIONS {
            let (shape, free_three) = table()[row_code(board, x, y, dir, owner)];
            s.free_three += free_three as i32;
            match shape {
                Shape::Five => s.five += 1,
                Shape::OpenFour => s.open_four += 1,
                Shape::Four => s.four += 1,
                Shape::OpenThree => s.open_three += 1,
                Shape::Three => s.three += 1,
                Shape::OpenTwo => s.open_two += 1,
                Shape::Two => s.two += 1,
                Shape::Nothing => {}
            }
        }
        s
    }

    fn fours(&self) -> i32 {
        self.open_four + self.four
    }
}

pub const WIN_MOVE: i32 = 1_000_000;
pub const BLOCK_WIN: i32 = 500_000;
pub const OPEN_FOUR: i32 = 50_000;
pub const DOUBLE_FOUR: i32 = 50_000;
pub const FOUR_THREE: i32 = 40_000;
pub const BLOCK_OPEN_FOUR: i32 = 10_000;
pub const BLOCK_FOUR_THREE: i32 = 10_000;
pub const FOUR: i32 = 5_000;
pub const CAPTURE: i32 = 5_000;
pub const PROTECT_PAIR: i32 = 4_000;
pub const OPEN_THREE: i32 = 1_000;
pub const BLOCK_FOUR: i32 = 500;
pub const BLOCK_OPEN_THREE: i32 = 500;
pub const THREATEN_CAPTURE: i32 = 300;
pub const THREE: i32 = 100;
pub const OPEN_TWO: i32 = 100;
pub const BLOCK_SMALL: i32 = 50;
pub const TWO: i32 = 10;
pub const PAIR_IN_DANGER: i32 = -2_000;
pub const STRONG: i32 = BLOCK_OPEN_FOUR;

fn attack(s: &Shapes) -> i32 {
    let mut score = s.five * WIN_MOVE
        + s.open_four * OPEN_FOUR
        + s.four * FOUR
        + s.open_three * OPEN_THREE
        + s.three * THREE
        + s.open_two * OPEN_TWO
        + s.two * TWO;
    if s.fours() >= 2 {
        score += DOUBLE_FOUR;
    } else if s.fours() == 1 && s.open_three >= 1 {
        score += FOUR_THREE;
    }
    score
}

fn defense(s: &Shapes, opp_captures: bool) -> i32 {
    if s.free_three >= 2 && !opp_captures {
        return 0;
    }
    let mut score = s.five * BLOCK_WIN
        + s.open_four * BLOCK_OPEN_FOUR
        + s.four * BLOCK_FOUR
        + s.open_three * BLOCK_OPEN_THREE
        + (s.three + s.open_two) * BLOCK_SMALL;
    if s.fours() >= 2 || (s.fours() == 1 && s.open_three >= 1) {
        score += BLOCK_FOUR_THREE;
    }
    score
}

fn in_four(board: &Board, sx: usize, sy: usize, owner: Cell) -> bool {
    DIRECTIONS.iter().any(|&dir| {
        matches!(
            shape_at(board, sx, sy, dir, owner),
            Shape::Five | Shape::OpenFour | Shape::Four
        )
    })
}

fn pairs_in_danger(board: &Board, x: usize, y: usize, me: Cell, opp: Cell) -> i32 {
    let mut count = 0;
    for (dx, dy) in DIRECTIONS {
        for (dx, dy) in [(dx, dy), (-dx, -dy)] {
            if cell_at(board, x, y, dx, dy, 1) != Some(me) {
                continue;
            }
            let behind = cell_at(board, x, y, dx, dy, -1);
            let beyond = cell_at(board, x, y, dx, dy, 2);
            if (behind == Some(opp) && beyond == Some(Cell::Empty))
                || (behind == Some(Cell::Empty) && beyond == Some(opp))
            {
                count += 1;
            }
        }
    }
    count
}

fn capture_threats(board: &Board, x: usize, y: usize, opp: Cell) -> Vec<[Pos; 2]> {
    let mut pairs = Vec::new();
    for (dx, dy) in DIRECTIONS {
        for (dx, dy) in [(dx, dy), (-dx, -dy)] {
            if cell_at(board, x, y, dx, dy, 1) == Some(opp)
                && cell_at(board, x, y, dx, dy, 2) == Some(opp)
                && cell_at(board, x, y, dx, dy, 3) == Some(Cell::Empty)
                && let (Some(a), Some(b)) = (step(x, y, dx, dy, 1), step(x, y, dx, dy, 2))
            {
                pairs.push([a, b]);
            }
        }
    }
    pairs
}

pub fn score_cell(game: &Game, x: usize, y: usize) -> i32 {
    rate_cell(game, x, y).score
}

struct Rating {
    score: i32,
    threat: bool,
    vital: bool,
}

fn rate_cell(game: &Game, x: usize, y: usize) -> Rating {
    let board = &game.board;
    let (me, opp) = (game.turn, game.turn.other());
    let (me_c, opp_c) = (me.cell(), opp.cell());

    let mine = find_captures(board, x, y, me_c, opp_c);
    let theirs = find_captures(board, x, y, opp_c, me_c);

    let mut score = attack(&Shapes::at(board, x, y, me_c));
    let opp_shapes = Shapes::at(board, x, y, opp_c);
    let block = defense(&opp_shapes, !theirs.is_empty());
    score += block;
    let mut threat = opp_shapes.five > 0 && block > 0;
    let mut vital = threat;

    if !mine.is_empty() {
        if game.captured(me) + mine.len() >= CAPTURES_TO_WIN {
            score += WIN_MOVE;
        } else {
            score += CAPTURE * (mine.len() / 2) as i32;
        }
        if mine.iter().any(|&(sx, sy)| in_four(board, sx, sy, opp_c)) {
            score += BLOCK_WIN;
            vital = true;
        }
    }

    if !theirs.is_empty() {
        if game.captured(opp) + theirs.len() >= CAPTURES_TO_WIN {
            score += BLOCK_WIN;
            threat = true;
            vital = true;
        } else {
            score += PROTECT_PAIR * (theirs.len() / 2) as i32;
        }
    }

    let threats = capture_threats(board, x, y, opp_c);
    score += THREATEN_CAPTURE * threats.len() as i32;
    if threats
        .iter()
        .flatten()
        .any(|&(sx, sy)| in_four(board, sx, sy, opp_c))
    {
        vital = true;
    }

    if score < STRONG && mine.is_empty() {
        score += PAIR_IN_DANGER * pairs_in_danger(board, x, y, me_c, opp_c);
    }

    let center = SIZE / 2;
    let dist = x.abs_diff(center).max(y.abs_diff(center));
    Rating {
        score: score + (center - dist) as i32,
        threat,
        vital,
    }
}

fn rated_cells(game: &Game) -> Vec<(Rating, Pos)> {
    let mut cells: Vec<(Rating, Pos)> = nearby_cells(game)
        .into_iter()
        .map(|(x, y)| (rate_cell(game, x, y), (x, y)))
        .collect();
    cells.sort_by_key(|(r, _)| Reverse(r.score));
    cells
}

fn wins_now(game: &mut Game, x: usize, y: usize, stone: Stone) -> bool {
    let turn = game.turn;
    game.turn = stone;
    let wins = game.is_valid_move(x, y) && {
        let winner = game.play(x, y);
        game.undo();
        winner == Some(stone)
    };
    game.turn = turn;
    wins
}

pub fn ordered_candidates(game: &Game, limit: usize) -> Vec<Pos> {
    rated_cells(game)
        .into_iter()
        .map(|(_, m)| m)
        .filter(|&(x, y)| game.is_valid_move(x, y))
        .take(limit.max(1))
        .collect()
}

pub fn search_moves(game: &mut Game, limit: usize) -> Vec<Pos> {
    let cells = rated_cells(game);
    let (me, opp) = (game.turn, game.turn.other());

    for &(_, (x, y)) in cells.iter().take_while(|c| c.0.score >= WIN_MOVE) {
        if wins_now(game, x, y, me) {
            return vec![(x, y)];
        }
    }

    let real_threat = cells
        .iter()
        .any(|&(ref r, (x, y))| r.threat && wins_now(game, x, y, opp));
    if real_threat {
        let defenses: Vec<Pos> = cells
            .iter()
            .filter(|(r, _)| r.vital || r.score >= WIN_MOVE)
            .map(|&(_, m)| m)
            .filter(|&(x, y)| game.is_valid_move(x, y))
            .collect();
        if !defenses.is_empty() {
            return defenses;
        }
    }

    cells
        .into_iter()
        .map(|(_, m)| m)
        .filter(|&(x, y)| game.is_valid_move(x, y))
        .take(limit.max(1))
        .collect()
}
