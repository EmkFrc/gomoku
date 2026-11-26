use crate::board::*;
use crate::cli::*;
use crate::game::*;
use crate::minmax::*;
use crate::rules::*;

const B: Option<Stone> = Some(Stone::Black);
const W: Option<Stone> = Some(Stone::White);

fn board(black: &[(usize, usize)], white: &[(usize, usize)]) -> Board {
    let mut b = empty_board();
    for &(x, y) in black {
        b[y][x] = Cell::Black;
    }
    for &(x, y) in white {
        b[y][x] = Cell::White;
    }
    b
}

fn game(black: &[(usize, usize)], white: &[(usize, usize)]) -> Game {
    let mut g = Game::new();
    g.board = board(black, white);
    g
}

fn sorted(mut v: Vec<(usize, usize)>) -> Vec<(usize, usize)> {
    v.sort();
    v
}

fn row(xs: std::ops::Range<usize>, y: usize) -> Vec<(usize, usize)> {
    xs.map(|x| (x, y)).collect()
}

mod chapitre_1_alignement {
    use super::*;

    fn lines(b: &Board, x: usize, y: usize) -> Vec<Vec<(usize, usize)>> {
        find_lines(b, x, y).into_iter().map(sorted).collect()
    }

    #[test]
    fn cinq_horizontaux_pose_au_milieu() {
        let h = row(3..8, 5);
        assert_eq!(lines(&board(&h, &[]), 5, 5), vec![h]);
    }

    #[test]
    fn cinq_horizontaux_pose_aux_deux_bouts() {
        let h = row(3..8, 5);
        assert_eq!(lines(&board(&h, &[]), 3, 5), vec![h.clone()]);
        assert_eq!(lines(&board(&h, &[]), 7, 5), vec![h]);
    }

    #[test]
    fn cinq_verticaux() {
        let v: Vec<_> = (2..7).map(|y| (9, y)).collect();
        assert_eq!(lines(&board(&v, &[]), 9, 4), vec![v]);
    }

    #[test]
    fn cinq_en_diagonale() {
        let d: Vec<_> = (0..5).map(|k| (4 + k, 4 + k)).collect();
        assert_eq!(lines(&board(&d, &[]), 6, 6), vec![d]);
    }

    #[test]
    fn cinq_en_anti_diagonale() {
        let a: Vec<_> = (0..5).map(|k| (10 - k, 2 + k)).collect();
        assert_eq!(lines(&board(&a, &[]), 8, 4), vec![sorted(a)]);
    }

    #[test]
    fn six_alignes_gagnent_aussi() {
        let six = row(2..8, 9);
        assert_eq!(lines(&board(&six, &[]), 4, 9), vec![six]);
    }

    #[test]
    fn quatre_ne_suffisent_pas() {
        assert!(find_lines(&board(&row(3..7, 5), &[]), 5, 5).is_empty());
    }

    #[test]
    fn un_trou_coupe_la_ligne() {
        let mut b = row(3..5, 5);
        b.extend(row(6..9, 5));
        assert!(find_lines(&board(&b, &[]), 4, 5).is_empty());
    }

    #[test]
    fn contre_le_bord_du_plateau() {
        let e = row(14..19, 0);
        assert_eq!(lines(&board(&e, &[]), 18, 0), vec![e]);
    }

    #[test]
    fn croix_donne_deux_lignes() {
        let h = row(3..8, 5);
        let v: Vec<_> = (3..8).map(|y| (5, y)).collect();
        let mut stones = h.clone();
        stones.extend(v.iter().filter(|&&p| p != (5, 5)));
        assert_eq!(lines(&board(&stones, &[]), 5, 5), vec![h, v]);
    }

    #[test]
    fn case_vide_aucune_ligne() {
        assert!(find_lines(&board(&[], &[]), 5, 5).is_empty());
    }
}

mod chapitre_2_captures {
    use super::*;

    fn caps(b: &Board, x: usize, y: usize) -> Vec<(usize, usize)> {
        sorted(find_captures(b, x, y, Cell::Black, Cell::White))
    }

    #[test]
    fn paire_horizontale_des_deux_cotes() {
        let b = board(&[(3, 3), (6, 3)], &[(4, 3), (5, 3)]);
        assert_eq!(caps(&b, 3, 3), vec![(4, 3), (5, 3)]);
        assert_eq!(caps(&b, 6, 3), vec![(4, 3), (5, 3)]);
    }

    #[test]
    fn paire_verticale() {
        let b = board(&[(5, 5), (5, 2)], &[(5, 4), (5, 3)]);
        assert_eq!(caps(&b, 5, 5), vec![(5, 3), (5, 4)]);
    }

    #[test]
    fn paire_en_diagonale_et_anti_diagonale() {
        let d = board(&[(2, 2), (5, 5)], &[(3, 3), (4, 4)]);
        assert_eq!(caps(&d, 2, 2), vec![(3, 3), (4, 4)]);
        let a = board(&[(6, 2), (3, 5)], &[(5, 3), (4, 4)]);
        assert_eq!(caps(&a, 6, 2), vec![(4, 4), (5, 3)]);
    }

    #[test]
    fn double_capture_en_un_coup() {
        let b = board(&[(3, 3), (6, 3), (3, 6)], &[(4, 3), (5, 3), (3, 4), (3, 5)]);
        assert_eq!(caps(&b, 3, 3), vec![(3, 4), (3, 5), (4, 3), (5, 3)]);
    }

    #[test]
    fn trois_pierres_ne_se_capturent_pas() {
        let b = board(&[(3, 3), (7, 3)], &[(4, 3), (5, 3), (6, 3)]);
        assert!(caps(&b, 3, 3).is_empty());
    }

    #[test]
    fn une_seule_pierre_ne_se_capture_pas() {
        let b = board(&[(3, 3), (5, 3)], &[(4, 3)]);
        assert!(caps(&b, 3, 3).is_empty());
    }

    #[test]
    fn il_faut_ma_pierre_au_bout() {
        let b = board(&[(3, 3)], &[(4, 3), (5, 3)]);
        assert!(caps(&b, 3, 3).is_empty());
    }

    #[test]
    fn bord_du_plateau_sans_plantage() {
        assert!(caps(&board(&[(16, 0)], &[(17, 0), (18, 0)]), 16, 0).is_empty());
        assert!(caps(&board(&[(0, 0)], &[]), 0, 0).is_empty());
    }

    #[test]
    fn capture_depuis_la_colonne_zero() {
        let b = board(&[(0, 0), (3, 0)], &[(1, 0), (2, 0)]);
        assert_eq!(caps(&b, 0, 0), vec![(1, 0), (2, 0)]);
    }

    #[test]
    fn se_placer_entre_deux_adverses_est_sans_danger() {
        let b = board(&[(4, 3)], &[(3, 3), (5, 3), (6, 3)]);
        assert!(caps(&b, 4, 3).is_empty());
    }
}

mod chapitre_3_partie {
    use super::*;

    #[test]
    fn le_tour_alterne() {
        let mut g = Game::new();
        assert!(g.turn == Stone::Black);
        g.play(3, 3);
        assert!(g.turn == Stone::White);
        g.play(4, 4);
        assert!(g.turn == Stone::Black);
    }

    #[test]
    fn play_retire_les_pierres_et_compte() {
        let mut g = Game::new();
        for &(x, y) in &[(3, 3), (4, 3), (10, 10), (5, 3), (6, 3)] {
            g.play(x, y);
        }
        assert!(g.board[3][4] == Cell::Empty && g.board[3][5] == Cell::Empty);
        assert_eq!(g.captured_black, 2);
        assert_eq!(g.captured_white, 0);
        assert_eq!(
            sorted(g.history.last().unwrap().captures.clone()),
            vec![(4, 3), (5, 3)]
        );
    }

    #[test]
    fn historique_contient_le_coup_gagnant() {
        let mut g = Game::new();
        let mut winner = None;
        for &(x, y) in &[
            (0, 0),
            (0, 5),
            (1, 0),
            (0, 6),
            (2, 0),
            (0, 7),
            (3, 0),
            (0, 8),
            (4, 0),
        ] {
            winner = g.play(x, y);
        }
        assert_eq!(winner, B);
        assert_eq!(g.history.len(), 9);
        let last = g.history.last().unwrap();
        assert_eq!((last.x, last.y), (4, 0));
    }

    #[test]
    fn plateau_plein() {
        let mut g = Game::new();
        g.board = [[Cell::Black; SIZE]; SIZE];
        assert!(g.is_full());
        g.board[9][9] = Cell::Empty;
        assert!(!g.is_full());
    }
}

mod chapitre_4_annulation {
    use super::*;

    #[test]
    fn chaque_undo_retrouve_l_etat_exact() {
        let moves = [
            (3, 3),
            (4, 3),
            (10, 10),
            (5, 3),
            (6, 3),
            (7, 7),
            (7, 8),
            (0, 0),
            (7, 9),
            (7, 10),
            (6, 12),
            (4, 12),
            (3, 15),
            (5, 12),
            (15, 0),
            (3, 13),
            (15, 2),
            (3, 14),
            (3, 12),
        ];
        let mut g = Game::new();
        let mut snaps = Vec::new();
        for &(x, y) in moves.iter() {
            snaps.push((
                g.board,
                g.turn == Stone::Black,
                g.captured_black,
                g.captured_white,
            ));
            g.play(x, y);
        }
        assert_eq!((g.captured_black, g.captured_white), (6, 2));
        for i in (0..moves.len()).rev() {
            assert!(g.undo());
            let (b, black, cb, cw) = snaps[i];
            assert!(
                g.board == b,
                "plateau différent après l'annulation du coup {}",
                i
            );
            assert_eq!(g.turn == Stone::Black, black);
            assert_eq!((g.captured_black, g.captured_white), (cb, cw));
        }
    }

    #[test]
    fn undo_sans_historique_renvoie_false() {
        let mut g = Game::new();
        assert!(!g.undo());
    }

    #[test]
    fn undo_rend_le_tour_a_celui_qui_avait_joue() {
        let mut g = Game::new();
        g.play(3, 3);
        g.play(4, 4);
        g.undo();
        assert!(g.turn == Stone::White);
        assert!(g.board[4][4] == Cell::Empty);
    }
}

mod chapitre_5_victoire_par_capture {
    use super::*;

    fn cinq_captures(g: &mut Game) -> Vec<Option<Stone>> {
        let mut wins = Vec::new();
        for r in 0..5usize {
            let seq = [
                (2 * r, r),
                (2 * r + 1, r),
                (18, 2 * r),
                (2 * r + 2, r),
                (2 * r + 3, r),
                (16, 3 * r),
            ];
            for (k, &(x, y)) in seq.iter().enumerate() {
                if r == 4 && k == 5 {
                    break;
                }
                let w = g.play(x, y);
                if k == 4 {
                    wins.push(w);
                }
            }
        }
        wins
    }

    #[test]
    fn dix_pierres_capturees_gagnent() {
        let mut g = Game::new();
        assert_eq!(cinq_captures(&mut g), vec![None, None, None, None, B]);
        assert_eq!(g.captured_black, 10);
    }

    #[test]
    fn undo_de_la_victoire_puis_rejouer() {
        let mut g = Game::new();
        cinq_captures(&mut g);
        g.undo();
        assert_eq!(g.captured_black, 8);
        assert!(g.board[4][9] == Cell::White && g.board[4][10] == Cell::White);
        assert_eq!(g.play(11, 4), B);
    }
}

mod chapitre_6_ligne_cassable {
    use super::*;

    fn four() -> Vec<(usize, usize)> {
        row(3..7, 5)
    }

    #[test]
    fn ligne_impossible_a_casser_gagne_tout_de_suite() {
        assert_eq!(game(&four(), &[]).play(7, 5), B);
    }

    #[test]
    fn paire_de_la_ligne_capturable_la_partie_continue() {
        let mut b = four();
        b.push((4, 6));
        assert_eq!(game(&b, &[(4, 7)]).play(7, 5), None);
    }

    #[test]
    fn paire_capturable_hors_de_la_ligne_ne_sauve_pas() {
        let mut b = four();
        b.extend([(12, 12), (12, 13)]);
        assert_eq!(game(&b, &[(12, 14)]).play(7, 5), B);
    }

    #[test]
    fn ligne_de_six_capturer_le_bout_laisse_cinq() {
        let mut b = row(3..8, 5);
        b.push((3, 6));
        assert_eq!(game(&b, &[(3, 7)]).play(8, 5), B);
    }

    #[test]
    fn adversaire_a_huit_pierres_et_peut_capturer() {
        let mut b = four();
        b.extend([(12, 12), (12, 13)]);
        let mut g = game(&b, &[(12, 14)]);
        g.captured_white = 8;
        assert_eq!(g.play(7, 5), None);
    }

    #[test]
    fn adversaire_a_six_pierres_seulement() {
        let mut b = four();
        b.extend([(12, 12), (12, 13)]);
        let mut g = game(&b, &[(12, 14)]);
        g.captured_white = 6;
        assert_eq!(g.play(7, 5), B);
    }

    #[test]
    fn adversaire_a_huit_mais_aucune_capture_possible() {
        let mut g = game(&four(), &[]);
        g.captured_white = 8;
        assert_eq!(g.play(7, 5), B);
    }

    #[test]
    fn croix_une_seule_ligne_cassee_gagne() {
        let b = [
            (3, 5),
            (4, 5),
            (6, 5),
            (7, 5),
            (5, 3),
            (5, 4),
            (5, 6),
            (5, 7),
            (3, 6),
        ];
        assert_eq!(game(&b, &[(3, 7)]).play(5, 5), B);
    }

    #[test]
    fn croix_une_capture_casse_les_deux_lignes() {
        let b = [
            (3, 5),
            (4, 5),
            (6, 5),
            (7, 5),
            (5, 3),
            (5, 4),
            (5, 6),
            (5, 7),
            (4, 6),
        ];
        assert_eq!(game(&b, &[(4, 7)]).play(5, 5), None);
    }
}

mod chapitre_7_ligne_en_attente {
    use super::*;

    fn breakable() -> Game {
        let mut b = row(3..7, 5);
        b.push((4, 6));
        game(&b, &[(4, 7)])
    }

    #[test]
    fn adversaire_ne_casse_pas_l_aligneur_gagne() {
        let mut g = breakable();
        assert_eq!(g.play(7, 5), None);
        assert_eq!(g.play(15, 15), B);
    }

    #[test]
    fn adversaire_casse_la_partie_continue() {
        let mut g = breakable();
        g.play(7, 5);
        assert_eq!(g.play(4, 4), None);
        assert!(g.board[5][4] == Cell::Empty);
        assert_eq!(g.play(0, 18), None);
    }

    #[test]
    fn undo_puis_casser() {
        let mut g = breakable();
        g.play(7, 5);
        g.play(15, 15);
        g.undo();
        assert!(g.turn == Stone::White);
        assert_eq!(g.play(4, 4), None);
    }

    #[test]
    fn adversaire_a_huit_capture_et_gagne() {
        let mut b = row(3..7, 5);
        b.extend([(12, 12), (12, 13)]);
        let mut g = game(&b, &[(12, 14)]);
        g.captured_white = 8;
        g.play(7, 5);
        assert_eq!(g.play(12, 11), W);
        assert_eq!(g.captured_white, 10);
    }

    #[test]
    fn adversaire_a_huit_ne_capture_pas_l_aligneur_gagne() {
        let mut b = row(3..7, 5);
        b.extend([(12, 12), (12, 13)]);
        let mut g = game(&b, &[(12, 14)]);
        g.captured_white = 8;
        g.play(7, 5);
        assert_eq!(g.play(15, 15), B);
    }

    #[test]
    fn la_premiere_ligne_gagne_si_l_adversaire_aligne_au_lieu_de_casser() {
        let mut b = row(3..7, 5);
        b.push((4, 6));
        let mut g = game(&b, &[(4, 7), (10, 0), (11, 0), (12, 0), (13, 0)]);
        g.play(7, 5);
        assert_eq!(g.play(14, 0), B);
    }
}

mod chapitre_8_trois_libre {
    use super::*;

    fn free_threes(
        black: &[(usize, usize)],
        white: &[(usize, usize)],
        x: usize,
        y: usize,
    ) -> usize {
        let mut b = board(black, white);
        b[y][x] = Cell::Black;
        count_free_threes(&b, x, y, Cell::Black)
    }

    #[test]
    fn trois_colles() {
        assert_eq!(free_threes(&[(5, 9), (6, 9)], &[], 7, 9), 1);
    }

    #[test]
    fn trois_avec_trou() {
        assert_eq!(free_threes(&[(5, 9), (7, 9)], &[], 8, 9), 1);
        assert_eq!(free_threes(&[(5, 9), (6, 9)], &[], 8, 9), 1);
    }

    #[test]
    fn trois_en_diagonale() {
        assert_eq!(free_threes(&[(5, 5), (6, 6)], &[], 7, 7), 1);
    }

    #[test]
    fn bloque_aux_deux_bouts_eloignes_pas_libre() {
        assert_eq!(free_threes(&[(5, 9), (6, 9)], &[(3, 9), (9, 9)], 7, 9), 0);
    }

    #[test]
    fn bloque_d_un_cote_pas_libre() {
        assert_eq!(free_threes(&[(5, 9), (6, 9)], &[(4, 9)], 7, 9), 0);
    }

    #[test]
    fn contre_le_bord_pas_libre() {
        assert_eq!(free_threes(&[(0, 9), (1, 9)], &[], 2, 9), 0);
    }

    #[test]
    fn quatre_n_est_pas_un_trois() {
        assert_eq!(free_threes(&[(5, 9), (6, 9), (7, 9)], &[], 8, 9), 0);
    }

    #[test]
    fn deux_pierres_ou_trou_trop_grand() {
        assert_eq!(free_threes(&[(5, 9)], &[], 6, 9), 0);
        assert_eq!(free_threes(&[(4, 9), (7, 9)], &[], 8, 9), 0);
    }
}

mod chapitre_9_double_trois {
    use super::*;

    const SUJET: [(usize, usize); 4] = [(6, 6), (7, 7), (10, 9), (11, 9)];

    #[test]
    fn exemple_du_sujet_interdit() {
        let g = game(&SUJET, &[]);
        assert!(g.is_double_three(9, 9));
        assert!(!g.is_valid_move(9, 9));
    }

    #[test]
    fn exemple_du_sujet_avec_pierre_en_b_legal() {
        assert!(game(&SUJET, &[(8, 9)]).is_valid_move(9, 9));
    }

    #[test]
    fn double_trois_qui_capture_est_autorise() {
        let mut black = SUJET.to_vec();
        black.push((9, 12));
        assert!(game(&black, &[(9, 10), (9, 11)]).is_valid_move(9, 9));
    }

    #[test]
    fn croix_de_deux_trois_interdite() {
        assert!(!game(&[(5, 9), (6, 9), (7, 7), (7, 8)], &[]).is_valid_move(7, 9));
    }

    #[test]
    fn un_seul_trois_libre_legal() {
        assert!(game(&[(5, 9), (6, 9)], &[]).is_valid_move(7, 9));
        assert!(game(&[(5, 9), (6, 9), (5, 2), (6, 2), (7, 2)], &[]).is_valid_move(7, 9));
    }

    #[test]
    fn double_quatre_et_quatre_trois_autorises() {
        assert!(game(&[(4, 9), (5, 9), (6, 9), (7, 6), (7, 7), (7, 8)], &[]).is_valid_move(7, 9));
        assert!(game(&[(4, 9), (5, 9), (6, 9), (7, 7), (7, 8)], &[]).is_valid_move(7, 9));
        assert!(
            game(
                &[(5, 9), (6, 9), (8, 9), (9, 9), (7, 6), (7, 7), (7, 8)],
                &[]
            )
            .is_valid_move(7, 9)
        );
    }

    #[test]
    fn la_regle_ne_vise_que_le_joueur_qui_joue() {
        let mut g = game(&SUJET, &[]);
        g.turn = Stone::White;
        assert!(g.is_valid_move(9, 9));
    }

    #[test]
    fn case_occupee_ou_hors_plateau() {
        assert!(!game(&[(5, 5)], &[]).is_valid_move(5, 5));
        assert!(!game(&[], &[]).is_valid_move(19, 3));
    }
}

mod chapitre_10_saisie {
    use super::*;

    #[test]
    fn coordonnees() {
        assert_eq!(parse_input("3 4\n"), Some(Input::Move(3, 4)));
        assert_eq!(parse_input("  5    6  "), Some(Input::Move(5, 6)));
    }

    #[test]
    fn annuler() {
        assert_eq!(parse_input("return\n"), Some(Input::Undo));
    }

    #[test]
    fn entrees_invalides() {
        for line in ["", "\n", "abc", "3", "3 4 5", "-1 2", "3 x", "return 2"] {
            assert_eq!(parse_input(line), None, "entrée {:?}", line);
        }
    }
}

mod chapitre_11_candidats {
    use super::*;

    #[test]
    fn plateau_vide_on_joue_au_centre() {
        assert_eq!(candidates(&Game::new()), vec![(9, 9)]);
    }

    #[test]
    fn une_pierre_au_centre_donne_24_cases() {
        let c = candidates(&game(&[(9, 9)], &[]));
        assert_eq!(c.len(), 24);
        assert!(
            c.iter()
                .all(|&(x, y)| x.abs_diff(9) <= 2 && y.abs_diff(9) <= 2)
        );
        assert!(!c.contains(&(9, 9)));
    }

    #[test]
    fn une_pierre_dans_le_coin_reste_dans_le_plateau() {
        assert_eq!(candidates(&game(&[(0, 0)], &[])).len(), 8);
    }

    #[test]
    fn deux_pierres_proches_pas_de_doublon() {
        let c = candidates(&game(&[(9, 9)], &[(10, 9)]));
        let mut uniq = c.clone();
        uniq.sort();
        uniq.dedup();
        assert_eq!(c.len(), uniq.len());
        assert_eq!(c.len(), 6 * 5 - 2);
    }

    #[test]
    fn jamais_de_case_occupee() {
        let g = game(&[(9, 9), (10, 10)], &[(9, 10), (10, 9)]);
        assert!(
            candidates(&g)
                .iter()
                .all(|&(x, y)| g.board[y][x] == Cell::Empty)
        );
    }

    #[test]
    fn le_double_trois_n_est_pas_propose() {
        let g = game(&[(6, 6), (7, 7), (10, 9), (11, 9)], &[]);
        let c = candidates(&g);
        assert!(!c.contains(&(9, 9)));
        assert!(c.contains(&(8, 9)));
    }
}

mod chapitre_12_evaluation {
    use super::*;
    use crate::eval::evaluate;

    #[test]
    fn plateau_vide_note_nulle() {
        assert_eq!(evaluate(&Game::new(), Stone::Black), 0);
    }

    #[test]
    fn la_note_change_de_signe_avec_le_point_de_vue() {
        let mut g = game(&[(3, 3), (6, 3), (9, 9)], &[(4, 3), (5, 3), (10, 10)]);
        g.captured_black = 4;
        g.captured_white = 2;
        assert_eq!(evaluate(&g, Stone::Black), -evaluate(&g, Stone::White));
    }

    #[test]
    fn plus_de_captures_meilleure_note() {
        let mut g = Game::new();
        g.captured_black = 4;
        assert!(evaluate(&g, Stone::Black) > 0);
        assert!(evaluate(&g, Stone::White) < 0);
    }
}

mod chapitre_13_minmax {
    use super::*;
    use crate::eval::evaluate;

    fn capture_possible() -> Game {
        game(&[(3, 3), (9, 9)], &[(4, 3), (5, 3), (10, 10)])
    }

    #[test]
    fn profondeur_0_renvoie_evaluate() {
        let mut g = capture_possible();
        assert_eq!(
            maxi(
                &mut g,
                &mut Search::new(ALL, None),
                0,
                Stone::Black,
                -INF,
                INF
            ),
            evaluate(&g, Stone::Black)
        );
    }

    #[test]
    fn profondeur_1_trouve_la_capture() {
        let mut g = capture_possible();
        assert_eq!(
            maxi(
                &mut g,
                &mut Search::new(ALL, None),
                1,
                Stone::Black,
                -INF,
                INF
            ),
            200
        );
    }

    #[test]
    fn la_recherche_ne_laisse_aucune_trace() {
        let mut g = capture_possible();
        let (board, turn, history) = (g.board, g.turn, g.history.len());
        maxi(
            &mut g,
            &mut Search::new(ALL, None),
            2,
            Stone::Black,
            -INF,
            INF,
        );
        assert!(g.board == board);
        assert!(g.turn == turn);
        assert_eq!(g.history.len(), history);
        assert_eq!((g.captured_black, g.captured_white), (0, 0));
    }

    fn cinq_cassable() -> Game {
        let mut b = row(3..7, 5);
        b.push((4, 6));
        let mut g = game(&b, &[(4, 7)]);
        assert_eq!(g.play(7, 5), None);
        g
    }

    #[test]
    fn un_coup_perdant_ne_cache_pas_le_coup_qui_sauve() {
        let mut g = cinq_cassable();
        assert_eq!(
            maxi(
                &mut g,
                &mut Search::new(ALL, None),
                1,
                Stone::White,
                -INF,
                INF
            ),
            200
        );
    }

    #[test]
    fn victoire_immediate_preferee_a_une_victoire_lointaine() {
        let mut g = game(
            &[(3, 5), (4, 5), (5, 5), (6, 5)],
            &[(0, 18), (2, 18), (4, 18), (6, 18)],
        );
        assert_eq!(
            maxi(
                &mut g,
                &mut Search::new(ALL, None),
                3,
                Stone::Black,
                -INF,
                INF
            ),
            WIN + 3
        );
    }

    #[test]
    fn coup_gagnant_ne_laisse_aucune_trace() {
        let mut g = game(
            &[(3, 5), (4, 5), (5, 5), (6, 5)],
            &[(0, 18), (2, 18), (4, 18), (6, 18)],
        );
        let (board, turn, history) = (g.board, g.turn, g.history.len());
        maxi(
            &mut g,
            &mut Search::new(ALL, None),
            2,
            Stone::Black,
            -INF,
            INF,
        );
        assert!(g.board == board);
        assert!(g.turn == turn);
        assert_eq!(g.history.len(), history);
    }

    #[test]
    fn mini_note_la_defaite_de_l_ia() {
        let mut g = game(
            &[(3, 5), (4, 5), (5, 5), (6, 5)],
            &[(0, 18), (2, 18), (4, 18), (6, 18)],
        );
        assert_eq!(
            mini(
                &mut g,
                &mut Search::new(ALL, None),
                3,
                Stone::White,
                -INF,
                INF
            ),
            -WIN - 3
        );
    }
}

mod chapitre_14_best_move {
    use super::*;

    #[test]
    fn plateau_vide_on_joue_au_centre() {
        assert_eq!(best_move(&mut Game::new(), 2).mv, Some((9, 9)));
    }

    #[test]
    fn gagne_en_un_coup() {
        let mut g = game(&row(3..7, 5), &[(0, 18), (2, 18), (4, 18), (6, 18)]);
        let m = best_move(&mut g, 2).mv;
        assert!(
            m == Some((2, 5)) || m == Some((7, 5)),
            "coup joué : {:?}",
            m
        );
    }

    #[test]
    fn bloque_un_quatre_ferme() {
        let mut g = game(&[(2, 5)], &row(3..7, 5));
        assert_eq!(best_move(&mut g, 2).mv, Some((7, 5)));
    }

    #[test]
    fn prend_une_paire_a_capturer() {
        let mut g = game(&[(3, 3), (9, 9)], &[(4, 3), (5, 3), (10, 10)]);
        assert_eq!(best_move(&mut g, 1).mv, Some((6, 3)));
    }

    #[test]
    fn aucun_coup_possible_renvoie_none() {
        let mut g = Game::new();
        g.board = [[Cell::Black; SIZE]; SIZE];
        assert_eq!(best_move(&mut g, 2).mv, None);
    }

    #[test]
    fn la_recherche_ne_laisse_aucune_trace() {
        let mut g = game(&[(3, 3), (9, 9)], &[(4, 3), (5, 3), (10, 10)]);
        let (board, turn, history) = (g.board, g.turn, g.history.len());
        best_move(&mut g, 2);
        assert!(g.board == board);
        assert!(g.turn == turn);
        assert_eq!(g.history.len(), history);
        assert_eq!((g.captured_black, g.captured_white), (0, 0));
    }

    #[test]
    fn la_fiche_est_remplie() {
        let mut g = game(&[(3, 3), (9, 9)], &[(4, 3), (5, 3), (10, 10)]);
        let r = best_move(&mut g, 2);
        assert_eq!(r.mv, Some((6, 3)));
        assert_eq!(r.depth, 2);
        assert!(r.nodes > 1);
        assert!(r.score > 0);
        assert!(r.elapsed > std::time::Duration::ZERO);
    }

    #[test]
    fn la_fiche_sans_coup_possible() {
        let mut g = Game::new();
        g.board = [[Cell::Black; SIZE]; SIZE];
        let r = best_move(&mut g, 2);
        assert_eq!(r.mv, None);
        assert_eq!(r.nodes, 1);
    }

    #[test]
    fn meme_position_meme_coup() {
        let mut g = game(&[(3, 3), (9, 9)], &[(4, 3), (5, 3), (10, 10)]);
        assert_eq!(best_move(&mut g, 2).mv, best_move(&mut g, 2).mv);
    }
}

mod chapitre_15_alpha_beta {
    use super::*;
    use crate::eval::evaluate;

    fn mx(g: &mut Game, d: i32, ai: Stone, n: &mut i64) -> i32 {
        *n += 1;
        if d <= 0 {
            return evaluate(g, ai);
        }
        let mut best = -INF;
        for (x, y) in candidates(g) {
            let s = match g.play(x, y) {
                Some(w) if w == ai => WIN + d,
                Some(_) => -WIN - d,
                None => mn(g, d - 1, ai, n),
            };
            g.undo();
            best = best.max(s);
        }
        best
    }

    fn mn(g: &mut Game, d: i32, ai: Stone, n: &mut i64) -> i32 {
        *n += 1;
        if d <= 0 {
            return evaluate(g, ai);
        }
        let mut best = INF;
        for (x, y) in candidates(g) {
            let s = match g.play(x, y) {
                Some(w) if w == ai => WIN + d,
                Some(_) => -WIN - d,
                None => mx(g, d - 1, ai, n),
            };
            g.undo();
            best = best.min(s);
        }
        best
    }

    fn plain_best_move(g: &mut Game, d: i32) -> (Option<Pos>, i32, i64) {
        let ai = g.turn;
        let mut n = 1;
        let mut best_score = -INF;
        let mut best = None;
        for (x, y) in candidates(g) {
            let s = match g.play(x, y) {
                Some(w) if w == ai => WIN + d,
                Some(_) => -WIN - d,
                None => mn(g, d - 1, ai, &mut n),
            };
            g.undo();
            if s > best_score {
                best_score = s;
                best = Some((x, y));
            }
        }
        (best, best_score, n)
    }

    fn positions() -> Vec<Game> {
        vec![
            game(&[(3, 3), (9, 9)], &[(4, 3), (5, 3), (10, 10)]),
            game(&[(9, 9), (10, 9), (11, 9)], &[(9, 10), (10, 10)]),
            game(&[(5, 5), (6, 6), (7, 8)], &[(6, 5), (7, 7), (8, 8), (4, 4)]),
        ]
    }

    fn meme_note(g: &mut Game, depth: i32) {
        let (_, attendu, _) = plain_best_move(g, depth);
        let r = search(g, depth, ALL);
        assert_eq!(r.score, attendu);
        let (x, y) = r.mv.unwrap();
        let note_du_coup = match g.play(x, y) {
            Some(w) if w == g.turn => WIN + depth,
            Some(_) => -WIN - depth,
            None => {
                let ai = g.turn.other();
                let mut n = 0;
                mn(g, depth - 1, ai, &mut n)
            }
        };
        g.undo();
        assert_eq!(note_du_coup, attendu);
    }

    #[test]
    fn meme_note_que_min_max() {
        for depth in 1..=2 {
            for mut g in positions() {
                meme_note(&mut g, depth);
            }
        }
    }

    #[test]
    fn meme_note_que_min_max_profondeur_3() {
        let mut g = positions().remove(0);
        meme_note(&mut g, 3);
    }

    #[test]
    fn profondeur_1_aucune_coupure() {
        for mut g in positions() {
            let (_, _, plain_nodes) = plain_best_move(&mut g, 1);
            assert_eq!(search(&mut g, 1, ALL).nodes, plain_nodes);
        }
    }

    #[test]
    fn moins_de_noeuds_que_min_max() {
        for mut g in positions() {
            let (_, _, plain_nodes) = plain_best_move(&mut g, 2);
            let nodes = search(&mut g, 2, ALL).nodes;
            println!(
                "profondeur 2 : Min-Max {} noeuds, alpha-bêta {}",
                plain_nodes, nodes
            );
            assert!(nodes * 5 < plain_nodes);
        }
    }

    #[test]
    fn le_compteur_repart_de_1_a_chaque_recherche() {
        let mut g = positions().remove(0);
        let premier = best_move(&mut g, 2).nodes;
        assert_eq!(best_move(&mut g, 2).nodes, premier);
    }
}

mod chapitre_16_note_rapide {
    use super::*;
    use crate::order::*;

    fn all(g: &Game) -> Vec<Pos> {
        ordered_candidates(g, SIZE * SIZE)
    }

    #[test]
    fn le_coup_gagnant_est_premier() {
        let g = game(&row(3..7, 5), &[(0, 18), (2, 18), (4, 18), (6, 18)]);
        let first = all(&g)[0];
        assert!(first == (2, 5) || first == (7, 5), "premier : {:?}", first);
    }

    #[test]
    fn bloquer_une_victoire_passe_en_premier() {
        let mut g = game(&row(3..7, 5), &[(2, 5), (0, 18), (2, 18), (4, 18)]);
        g.turn = Stone::White;
        assert_eq!(all(&g)[0], (7, 5));
    }

    #[test]
    fn gagner_passe_avant_bloquer() {
        let g = game(&row(3..7, 5), &row(3..7, 9));
        let first = all(&g)[0];
        assert!(first == (2, 5) || first == (7, 5), "premier : {:?}", first);
    }

    #[test]
    fn la_capture_est_bien_notee() {
        let g = game(&[(3, 3), (9, 9)], &[(4, 3), (5, 3), (10, 10)]);
        assert_eq!(all(&g)[0], (6, 3));
    }

    #[test]
    fn la_cinquieme_capture_vaut_une_victoire() {
        let mut g = game(&[(3, 3)], &[(4, 3), (5, 3)]);
        g.captured_black = 8;
        assert!(score_cell(&g, 6, 3) >= 1_000_000);
    }

    #[test]
    fn empecher_une_capture_est_note() {
        let g = game(&[(4, 3), (5, 3)], &[(3, 3)]);
        assert!(score_cell(&g, 6, 3) > score_cell(&g, 6, 5));
    }

    #[test]
    fn trois_ouvert_vaut_plus_que_trois_ferme() {
        let g = game(&[(9, 9), (10, 9), (0, 13), (1, 13)], &[]);
        assert!(score_cell(&g, 11, 9) > score_cell(&g, 2, 13));
    }

    #[test]
    fn la_limite_garde_les_meilleurs() {
        let g = game(&row(3..7, 5), &[(0, 18), (2, 18), (4, 18), (6, 18)]);
        let top = ordered_candidates(&g, 5);
        assert_eq!(top.len(), 5);
        assert_eq!(top, all(&g)[..5]);
    }

    #[test]
    fn sans_limite_memes_cases_que_candidates() {
        let g = game(&[(9, 9), (10, 10)], &[(9, 10)]);
        assert_eq!(sorted(all(&g)), sorted(candidates(&g)));
    }

    #[test]
    fn plateau_vide_le_centre() {
        assert_eq!(all(&Game::new()), vec![(9, 9)]);
    }
}

mod chapitre_17_catalogue {
    use super::*;
    use crate::order::*;
    use crate::rules::{count_free_threes, find_lines};

    fn first(g: &Game) -> Pos {
        ordered_candidates(g, ALL)[0]
    }

    const FAR_B: [(usize, usize); 2] = [(0, 18), (2, 18)];
    const FAR_W: [(usize, usize); 2] = [(18, 0), (16, 0)];

    fn with(stones: &[(usize, usize)], far: &[(usize, usize)]) -> Vec<(usize, usize)> {
        stones.iter().chain(far).copied().collect()
    }

    #[test]
    fn a1_cinq() {
        let g = game(&with(&row(5..9, 9), &FAR_B), &FAR_W);
        assert!([(4, 9), (9, 9)].contains(&first(&g)));
    }

    #[test]
    fn a1_cinq_a_trou() {
        let g = game(&with(&[(7, 9), (8, 9), (10, 9), (11, 9)], &FAR_B), &FAR_W);
        assert_eq!(first(&g), (9, 9));
        assert!(score_cell(&g, 9, 9) >= WIN_MOVE);
    }

    #[test]
    fn a1_cinq_au_bord() {
        let g = game(&with(&row(0..4, 5), &FAR_B), &FAR_W);
        assert_eq!(first(&g), (4, 5));
    }

    #[test]
    fn a1_cinq_aux_blancs() {
        let mut g = game(&FAR_B, &with(&row(5..9, 9), &FAR_W));
        g.turn = Stone::White;
        assert!([(4, 9), (9, 9)].contains(&first(&g)));
    }

    #[test]
    fn a2_cinquieme_capture() {
        let mut g = game(&[(3, 3), (9, 9)], &[(4, 3), (5, 3), (12, 12)]);
        g.captured_black = 8;
        assert_eq!(first(&g), (6, 3));
        assert!(score_cell(&g, 6, 3) >= WIN_MOVE);
    }

    #[test]
    fn d1_bloquer_un_cinq_a_trou() {
        let g = game(&FAR_B, &with(&[(7, 9), (8, 9), (10, 9), (11, 9)], &FAR_W));
        assert_eq!(first(&g), (9, 9));
        assert!(score_cell(&g, 9, 9) >= BLOCK_WIN);
    }

    #[test]
    fn d1_gagner_passe_avant_bloquer() {
        let g = game(&with(&row(5..9, 3), &FAR_B), &with(&row(5..9, 12), &FAR_W));
        assert!([(4, 3), (9, 3)].contains(&first(&g)));
    }

    #[test]
    fn d2_empecher_la_cinquieme_capture() {
        let mut g = game(&[(4, 3), (5, 3), (12, 12)], &[(3, 3), (14, 14)]);
        g.captured_white = 8;
        assert_eq!(first(&g), (6, 3));
        assert!(score_cell(&g, 6, 3) >= BLOCK_WIN);
    }

    #[test]
    fn d3_casser_un_quatre_par_capture() {
        let g = game(
            &with(&[(9, 6)], &FAR_B),
            &with(&[(10, 5), (10, 6), (10, 7), (10, 8), (11, 6)], &FAR_W),
        );
        assert_eq!(first(&g), (12, 6));
    }

    #[test]
    fn a3_quatre_ouvert() {
        let g = game(&with(&row(8..11, 9), &FAR_B), &FAR_W);
        assert!([(7, 9), (11, 9)].contains(&first(&g)));
        assert!(score_cell(&g, 11, 9) >= OPEN_FOUR);
    }

    #[test]
    fn a3_quatre_ouvert_a_trou() {
        let g = game(&with(&[(8, 9), (10, 9), (11, 9)], &FAR_B), &FAR_W);
        assert_eq!(first(&g), (9, 9));
    }

    #[test]
    fn a4_double_quatre() {
        let g = game(
            &with(&[(6, 9), (7, 9), (8, 9), (9, 6), (9, 7), (9, 8)], &FAR_B),
            &with(&[(5, 9), (9, 5)], &FAR_W),
        );
        assert_eq!(first(&g), (9, 9));
        assert!(score_cell(&g, 9, 9) >= DOUBLE_FOUR);
    }

    #[test]
    fn a5_quatre_et_trois_ouvert() {
        let g = game(
            &with(&[(6, 9), (7, 9), (8, 9), (9, 10), (9, 11)], &FAR_B),
            &with(&[(5, 9)], &FAR_W),
        );
        assert_eq!(first(&g), (9, 9));
        assert!(score_cell(&g, 9, 9) >= FOUR_THREE);
    }

    #[test]
    fn d4_bloquer_un_trois_ouvert() {
        let g = game(&FAR_B, &with(&row(8..11, 9), &FAR_W));
        assert!([(7, 9), (11, 9)].contains(&first(&g)));
    }

    #[test]
    fn d4_bloquer_un_trois_ouvert_a_trou() {
        let g = game(&FAR_B, &with(&[(8, 9), (10, 9), (11, 9)], &FAR_W));
        assert_eq!(first(&g), (9, 9));
    }

    #[test]
    fn d4_aux_blancs() {
        let mut g = game(&with(&row(8..11, 9), &FAR_B), &FAR_W);
        g.turn = Stone::White;
        assert!([(7, 9), (11, 9)].contains(&first(&g)));
    }

    #[test]
    fn d5_bloquer_quatre_et_trois() {
        let g = game(
            &with(&[(5, 9)], &FAR_B),
            &with(&[(6, 9), (7, 9), (8, 9), (9, 10), (9, 11)], &FAR_W),
        );
        assert_eq!(first(&g), (9, 9));
    }

    #[test]
    fn d6_d7_bloquer_vaut_plus_que_rien() {
        let g = game(&FAR_B, &with(&row(8..11, 9), &FAR_W));
        assert!(score_cell(&g, 11, 9) >= BLOCK_OPEN_THREE);
        assert!(score_cell(&g, 11, 9) > score_cell(&g, 9, 12));
    }

    #[test]
    fn d8_double_trois_adverse_rien_a_bloquer() {
        let double = game(&FAR_B, &with(&[(9, 11), (9, 12), (11, 9), (12, 9)], &FAR_W));
        assert!(score_cell(&double, 9, 9) < BLOCK_OPEN_THREE);
        let single = game(&FAR_B, &with(&[(9, 11), (9, 12)], &FAR_W));
        assert!(score_cell(&single, 9, 9) >= BLOCK_OPEN_THREE);
    }

    #[test]
    fn a6_quatre_simple() {
        let g = game(
            &with(&[(6, 9), (7, 9), (8, 9)], &FAR_B),
            &with(&[(5, 9)], &FAR_W),
        );
        assert!(score_cell(&g, 9, 9) >= FOUR);
    }

    #[test]
    fn a6_quatre_simple_a_trou() {
        let g = game(
            &with(&[(5, 9), (6, 9), (8, 9)], &FAR_B),
            &with(&[(4, 9)], &FAR_W),
        );
        assert!(score_cell(&g, 9, 9) >= FOUR);
    }

    #[test]
    fn a7_trois_ouvert() {
        let g = game(&with(&[(9, 9), (10, 9)], &FAR_B), &FAR_W);
        assert!(score_cell(&g, 11, 9) >= OPEN_THREE);
    }

    #[test]
    fn a7_trois_ouvert_a_trou() {
        let g = game(&with(&[(8, 9), (10, 9)], &FAR_B), &FAR_W);
        assert!(score_cell(&g, 11, 9) >= OPEN_THREE);
    }

    #[test]
    fn c1_capturer() {
        let g = game(&[(3, 3), (9, 9)], &[(4, 3), (5, 3), (12, 12)]);
        assert!(score_cell(&g, 6, 3) >= CAPTURE);
    }

    #[test]
    fn c2_proteger_une_paire() {
        let g = game(&[(4, 3), (5, 3), (12, 12)], &[(3, 3), (14, 14)]);
        assert!(score_cell(&g, 6, 3) >= PROTECT_PAIR);
    }

    #[test]
    fn c3_menacer_une_capture() {
        let g = game(&with(&[(12, 12)], &FAR_B), &with(&[(6, 3), (7, 3)], &FAR_W));
        assert!(score_cell(&g, 5, 3) >= BLOCK_OPEN_THREE + THREATEN_CAPTURE);
    }

    #[test]
    fn p1_ne_pas_se_creer_une_paire_capturable() {
        let g = game(&with(&[(9, 9)], &FAR_B), &with(&[(8, 9)], &FAR_W));
        assert!(score_cell(&g, 10, 9) < score_cell(&g, 9, 10));
        assert!(score_cell(&g, 10, 9) < 0);
    }

    #[test]
    fn ligne_morte_ne_vaut_rien() {
        let g = game(
            &with(&[(6, 9), (7, 9), (8, 9)], &FAR_B),
            &with(&[(5, 9), (10, 9)], &FAR_W),
        );
        assert!(score_cell(&g, 9, 9) < OPEN_THREE);
    }

    fn random_positions() -> Vec<Game> {
        let mut seed: u64 = 2024;
        let mut next = move |n: usize| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) as usize % n
        };
        (0..60)
            .map(|_| {
                let mut b = empty_board();
                for _ in 0..(10 + next(30)) {
                    let (x, y) = (5 + next(9), 5 + next(9));
                    b[y][x] = if next(2) == 0 {
                        Cell::Black
                    } else {
                        Cell::White
                    };
                }
                let mut g = Game::new();
                g.board = b;
                g
            })
            .collect()
    }

    #[test]
    fn trois_ouvert_comme_la_regle() {
        for g in random_positions() {
            for (x, y) in (0..SIZE).flat_map(|y| (0..SIZE).map(move |x| (x, y))) {
                if g.board[y][x] != Cell::Empty {
                    continue;
                }
                for me in [Cell::Black, Cell::White] {
                    let ours = DIRECTIONS
                        .iter()
                        .filter(|&&d| free_three_at(&g.board, x, y, d, me))
                        .count();
                    let mut b = g.board;
                    b[y][x] = me;
                    assert_eq!(ours, count_free_threes(&b, x, y, me), "({x}, {y})");
                }
            }
        }
    }

    #[test]
    fn cinq_comme_la_regle() {
        for g in random_positions() {
            for (x, y) in (0..SIZE).flat_map(|y| (0..SIZE).map(move |x| (x, y))) {
                if g.board[y][x] != Cell::Empty {
                    continue;
                }
                for me in [Cell::Black, Cell::White] {
                    let ours = DIRECTIONS
                        .iter()
                        .any(|&d| shape_at(&g.board, x, y, d, me) == Shape::Five);
                    let mut b = g.board;
                    b[y][x] = me;
                    assert_eq!(ours, !find_lines(&b, x, y).is_empty(), "({x}, {y})");
                }
            }
        }
    }
}

mod chapitre_18_double_trois_differe {
    use super::*;
    use crate::order::*;
    use std::cmp::Reverse;

    fn old_way(g: &Game, limit: usize) -> Vec<Pos> {
        let mut moves = candidates(g);
        moves.sort_by_cached_key(|&(x, y)| Reverse(score_cell(g, x, y)));
        moves.truncate(limit);
        moves
    }

    fn positions() -> Vec<Game> {
        let mut seed: u64 = 99;
        let mut next = move |n: usize| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) as usize % n
        };
        (0..80)
            .map(|_| {
                let mut g = Game::new();
                for _ in 0..(5 + next(40)) {
                    let (x, y) = (4 + next(11), 4 + next(11));
                    g.board[y][x] = if next(2) == 0 {
                        Cell::Black
                    } else {
                        Cell::White
                    };
                }
                if next(2) == 0 {
                    g.turn = Stone::White;
                }
                g
            })
            .collect()
    }

    #[test]
    fn meme_liste_que_l_ancienne_facon() {
        for g in positions() {
            for limit in [1, 4, 8, 12, 20, ALL] {
                assert_eq!(ordered_candidates(&g, limit), old_way(&g, limit));
            }
        }
    }

    #[test]
    fn un_double_trois_n_est_jamais_garde() {
        let g = game(&[(9, 11), (9, 12), (11, 9), (12, 9)], &[(0, 18)]);
        assert!(g.is_double_three(9, 9));
        assert!(!ordered_candidates(&g, ALL).contains(&(9, 9)));
    }

    #[test]
    fn nearby_cells_contient_les_candidats() {
        for g in positions() {
            let near = nearby_cells(&g);
            assert!(candidates(&g).iter().all(|m| near.contains(m)));
        }
    }
}

mod chapitre_19_approfondissement_iteratif {
    use super::*;
    use std::time::{Duration, Instant};

    const LONG: Duration = Duration::from_secs(60);

    fn milieu_de_partie() -> Game {
        game(
            &[(9, 9), (10, 10), (8, 10), (11, 8), (7, 7)],
            &[(10, 9), (9, 10), (8, 8), (11, 11), (12, 9)],
        )
    }

    #[test]
    fn meme_note_que_la_recherche_a_profondeur_fixe() {
        for depth in 1..=3 {
            let mut g = milieu_de_partie();
            let fixe = search(&mut g, depth, WIDTH);
            let iter = think(&mut g, LONG, depth);
            assert_eq!(iter.depth, depth);
            assert_eq!(iter.score, fixe.score, "profondeur {depth}");
        }
    }

    #[test]
    fn limite_nulle_un_coup_quand_meme() {
        let mut g = milieu_de_partie();
        let r = think(&mut g, Duration::ZERO, MAX_DEPTH);
        assert_eq!(r.depth, 1);
        let (x, y) = r.mv.unwrap();
        assert!(g.is_valid_move(x, y));
    }

    #[test]
    fn rend_la_main_a_temps() {
        let mut g = milieu_de_partie();
        let start = Instant::now();
        let r = think(&mut g, Duration::from_millis(50), 30);
        assert!(
            start.elapsed() < Duration::from_millis(250),
            "{:?}",
            start.elapsed()
        );
        assert!(r.mv.is_some());
        assert!(r.depth >= 1 && r.depth < 30);
    }

    const LIMITES_MS: [u64; 6] = [1, 5, 20, 80, 200, 400];

    #[test]
    fn une_recherche_interrompue_ne_laisse_aucune_trace() {
        for ms in LIMITES_MS {
            let mut g = milieu_de_partie();
            let (board, turn, history) = (g.board, g.turn, g.history.len());
            think(&mut g, Duration::from_millis(ms), 30);
            assert!(g.board == board, "{ms} ms");
            assert!(g.turn == turn, "{ms} ms");
            assert_eq!(g.history.len(), history, "{ms} ms");
            assert_eq!((g.captured_black, g.captured_white), (0, 0), "{ms} ms");
        }
    }

    #[test]
    fn le_resultat_vient_d_une_profondeur_terminee() {
        for ms in LIMITES_MS {
            let mut g = milieu_de_partie();
            let r = think(&mut g, Duration::from_millis(ms), 30);
            let complete = search(&mut g, r.depth, WIDTH);
            assert_eq!(r.score, complete.score, "{ms} ms, profondeur {}", r.depth);
        }
    }

    #[test]
    fn victoire_en_un_coup_arrete_tout_de_suite() {
        let mut g = game(&row(3..7, 5), &[(0, 18), (2, 18), (4, 18), (6, 18)]);
        let r = think(&mut g, LONG, MAX_DEPTH);
        assert!(r.mv == Some((2, 5)) || r.mv == Some((7, 5)));
        assert_eq!(r.depth, 1);
        assert!(r.score >= WIN);
    }

    #[test]
    fn plateau_plein_aucun_coup() {
        let mut g = Game::new();
        g.board = [[Cell::Black; SIZE]; SIZE];
        let r = think(&mut g, LONG, MAX_DEPTH);
        assert_eq!(r.mv, None);
        assert_eq!(r.depth, 0);
    }

    #[test]
    fn les_noeuds_de_toutes_les_profondeurs_sont_comptes() {
        let mut g = milieu_de_partie();
        let total: i64 = (1..=3).map(|d| search(&mut g, d, WIDTH).nodes).sum();
        assert_eq!(think(&mut g, LONG, 3).nodes, total);
    }
}

mod chapitre_20_tactique {
    use super::*;
    use std::time::Duration;

    const LONG: Duration = Duration::from_secs(120);
    const FAR_B: [(usize, usize); 2] = [(0, 18), (2, 18)];
    const FAR_W: [(usize, usize); 2] = [(18, 0), (16, 0)];

    fn with(stones: &[(usize, usize)], far: &[(usize, usize)]) -> Vec<(usize, usize)> {
        stones.iter().chain(far).copied().collect()
    }

    fn saved(score: i32) -> bool {
        score > -WIN / 2
    }

    #[test]
    fn gagner_en_1_aux_blancs() {
        let mut g = game(&FAR_B, &with(&row(5..9, 9), &FAR_W));
        g.turn = Stone::White;
        let r = think(&mut g, LONG, 4);
        assert!([(4, 9), (9, 9)].contains(&r.mv.unwrap()));
        assert!(r.score >= WIN);
    }

    #[test]
    fn gagner_en_2_par_un_quatre_ouvert() {
        let mut g = game(&with(&row(8..11, 9), &FAR_B), &FAR_W);
        let r = think(&mut g, LONG, 4);
        assert!(r.score >= WIN, "note {}", r.score);
        assert_eq!(r.depth, 3);
        assert!([(7, 9), (11, 9)].contains(&r.mv.unwrap()), "{:?}", r.mv);
    }

    #[test]
    fn gagner_en_2_par_un_double_quatre() {
        let mut g = game(
            &with(&[(6, 9), (7, 9), (8, 9), (9, 5), (9, 6), (9, 7)], &FAR_B),
            &with(&[(5, 9)], &FAR_W),
        );
        let r = think(&mut g, LONG, 4);
        assert!(r.score >= WIN, "note {}", r.score);
        assert_eq!(r.depth, 3);
        assert_eq!(r.mv, Some((9, 9)));
    }

    #[test]
    fn un_double_quatre_retarde_par_une_menace_de_capture() {
        let pos = || {
            game(
                &with(&[(6, 9), (7, 9), (8, 9), (9, 6), (9, 7), (9, 8)], &FAR_B),
                &with(&[(5, 9), (9, 5)], &FAR_W),
            )
        };
        assert!(search(&mut pos(), 3, WIDTH).score < WIN);
        assert_eq!(search(&mut pos(), 5, WIDTH).score, WIN + 1);
    }

    #[test]
    fn gagner_en_3_par_quatre_et_trois() {
        let mut g = game(
            &with(&[(5, 9), (6, 9), (7, 9), (9, 11), (9, 12)], &FAR_B),
            &with(&[(4, 9)], &FAR_W),
        );
        let r = think(&mut g, LONG, 5);
        assert!(r.score >= WIN, "note {}", r.score);
        assert_eq!(r.depth, 5);
        assert_eq!(r.mv, Some((9, 9)));
    }

    #[test]
    fn la_cinquieme_capture_gagne() {
        let mut g = game(&[(3, 3), (9, 9)], &[(4, 3), (5, 3), (12, 12)]);
        g.captured_black = 8;
        let r = think(&mut g, LONG, 4);
        assert_eq!(r.mv, Some((6, 3)));
        assert!(r.score >= WIN);
        assert_eq!(r.depth, 1);
    }

    #[test]
    fn gagner_plutot_que_bloquer() {
        let mut g = game(&with(&row(5..9, 3), &FAR_B), &with(&row(5..9, 12), &FAR_W));
        let r = think(&mut g, LONG, 4);
        assert!([(4, 3), (9, 3)].contains(&r.mv.unwrap()));
        assert_eq!(r.depth, 1);
    }

    #[test]
    fn bloquer_un_quatre() {
        let mut g = game(&with(&[(4, 9)], &FAR_B), &with(&row(5..9, 9), &FAR_W));
        let r = think(&mut g, LONG, 4);
        assert_eq!(r.mv, Some((9, 9)));
        assert!(saved(r.score), "note {}", r.score);
    }

    #[test]
    fn bloquer_un_quatre_a_trou() {
        let mut g = game(&FAR_B, &with(&[(5, 9), (6, 9), (8, 9), (9, 9)], &FAR_W));
        let r = think(&mut g, LONG, 4);
        assert_eq!(r.mv, Some((7, 9)));
        assert!(saved(r.score), "note {}", r.score);
    }

    #[test]
    fn bloquer_un_trois_libre() {
        let mut g = game(&FAR_B, &with(&row(8..11, 9), &FAR_W));
        let r = think(&mut g, LONG, 4);
        assert!(saved(r.score), "note {}", r.score);
        assert!([(7, 9), (11, 9)].contains(&r.mv.unwrap()), "{:?}", r.mv);
    }

    #[test]
    fn empecher_la_cinquieme_capture_adverse() {
        let mut g = game(&[(4, 3), (5, 3), (12, 12)], &[(3, 3), (14, 14)]);
        g.captured_white = 8;
        let r = think(&mut g, LONG, 4);
        assert!(saved(r.score), "note {}", r.score);
        assert_eq!(r.mv, Some((6, 3)));
    }

    #[test]
    fn casser_un_cinq_par_capture() {
        let mut g = game(
            &with(&[(9, 6)], &FAR_B),
            &with(&[(10, 5), (10, 6), (10, 7), (10, 8), (11, 6)], &FAR_W),
        );
        g.turn = Stone::White;
        assert_eq!(
            g.play(10, 9),
            None,
            "le cinq est cassable : pas encore de gagnant"
        );
        let r = think(&mut g, LONG, 3);
        assert_eq!(r.mv, Some((12, 6)));
        assert!(r.score > -WIN - 3, "note {}", r.score);
    }

    #[test]
    fn jamais_de_double_trois() {
        let mut g = game(&with(&[(9, 11), (9, 12), (11, 9), (12, 9)], &FAR_B), &FAR_W);
        assert!(g.is_double_three(9, 9));
        let (x, y) = think(&mut g, LONG, 3).mv.unwrap();
        assert!(g.is_valid_move(x, y));
        assert_ne!((x, y), (9, 9));
    }
}

mod chapitre_21_coups_forces {
    use super::*;
    use crate::order::*;

    const FAR_B: [(usize, usize); 2] = [(0, 18), (2, 18)];
    const FAR_W: [(usize, usize); 2] = [(18, 0), (16, 0)];

    fn with(stones: &[(usize, usize)], far: &[(usize, usize)]) -> Vec<(usize, usize)> {
        stones.iter().chain(far).copied().collect()
    }

    #[test]
    fn une_victoire_seule() {
        let mut g = game(&with(&row(5..9, 9), &FAR_B), &FAR_W);
        let moves = search_moves(&mut g, WIDTH);
        assert_eq!(moves.len(), 1);
        assert!([(4, 9), (9, 9)].contains(&moves[0]));
    }

    #[test]
    fn la_dixieme_pierre_seule() {
        let mut g = game(&[(3, 3), (9, 9)], &[(4, 3), (5, 3), (12, 12)]);
        g.captured_black = 8;
        assert_eq!(search_moves(&mut g, WIDTH), vec![(6, 3)]);
    }

    #[test]
    fn un_cinq_cassable_n_est_pas_une_victoire() {
        let mut g = game(
            &with(&[(5, 9), (6, 9), (7, 9), (8, 9), (8, 10)], &FAR_B),
            &with(&[(8, 8)], &FAR_W),
        );
        assert_eq!(g.play(9, 9), None, "cinq cassable : pas de gagnant");
        g.undo();
        assert!(search_moves(&mut g, WIDTH).len() > 1);
    }

    #[test]
    fn contre_un_quatre_seulement_les_defenses() {
        let mut g = game(&with(&[(4, 9)], &FAR_B), &with(&row(5..9, 9), &FAR_W));
        assert_eq!(search_moves(&mut g, WIDTH), vec![(9, 9)]);
    }

    #[test]
    fn un_quatre_cassable_n_est_pas_une_menace() {
        let mut g = game(
            &with(&[(9, 6), (10, 4)], &FAR_B),
            &with(&[(10, 5), (10, 6), (10, 7), (10, 8), (11, 6)], &FAR_W),
        );
        let moves = search_moves(&mut g, WIDTH);
        assert_eq!(moves, ordered_candidates(&g, WIDTH));
        assert!(
            moves[..2].contains(&(12, 6)) && moves[..2].contains(&(10, 9)),
            "{moves:?}"
        );
    }

    #[test]
    fn la_menace_de_capture_sur_le_quatre_est_gardee() {
        let mut g = game(
            &with(
                &[(6, 9), (7, 9), (8, 9), (9, 9), (9, 6), (9, 7), (9, 8)],
                &FAR_B,
            ),
            &with(&[(5, 9), (9, 5)], &FAR_W),
        );
        g.turn = Stone::White;
        let moves = search_moves(&mut g, WIDTH);
        assert!(moves.contains(&(10, 7)), "{moves:?}");
        assert!(
            moves.contains(&(10, 9)) && moves.contains(&(9, 10)),
            "{moves:?}"
        );
    }

    #[test]
    fn sans_menace_comme_ordered_candidates() {
        let mut g = game(&[(9, 9), (10, 10), (8, 10)], &[(10, 9), (9, 10)]);
        assert_eq!(search_moves(&mut g, WIDTH), ordered_candidates(&g, WIDTH));
    }

    #[test]
    fn jamais_de_double_trois_meme_en_defense() {
        let mut g = game(
            &with(&[(9, 4), (11, 9), (12, 9), (11, 11), (12, 12)], &FAR_B),
            &with(&[(9, 5), (9, 6), (9, 7), (9, 8)], &FAR_W),
        );
        assert!(g.is_double_three(9, 9));
        for (x, y) in search_moves(&mut g, WIDTH) {
            assert!(g.is_valid_move(x, y), "({x}, {y})");
        }
    }

    #[test]
    fn la_partie_n_est_pas_modifiee() {
        let mut g = game(&with(&row(5..9, 9), &FAR_B), &with(&row(5..9, 12), &FAR_W));
        let (board, history) = (g.board, g.history.len());
        search_moves(&mut g, WIDTH);
        assert!(g.board == board);
        assert_eq!(g.history.len(), history);
    }
}

mod chapitre_22_parties_completes {
    use super::*;
    use std::time::{Duration, Instant};

    struct Coup {
        temps: Duration,
        profondeur: i32,
        noeuds: i64,
        decide: bool,
    }

    struct Partie {
        gagnant: Option<Stone>,
        coups: Vec<Coup>,
        captures: (usize, usize),
    }

    fn ouvertures(n: usize) -> Vec<Vec<Pos>> {
        let mut seed: u64 = 31415;
        let mut next = move |m: usize| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) as usize % m
        };
        (0..n)
            .map(|_| {
                let mut o = vec![(9, 9)];
                while o.len() < 3 {
                    let m = (7 + next(5), 7 + next(5));
                    if !o.contains(&m) {
                        o.push(m);
                    }
                }
                o
            })
            .collect()
    }

    fn jouer(ouverture: &[Pos], limite: Duration, max_coups: usize) -> Partie {
        let mut g = Game::new();
        for &(x, y) in ouverture {
            assert_eq!(g.play(x, y), None);
        }
        let mut coups = Vec::new();
        let mut gagnant = None;
        for _ in 0..max_coups {
            let start = Instant::now();
            let r = think(&mut g, limite, MAX_DEPTH);
            let temps = start.elapsed();
            let Some((x, y)) = r.mv else {
                assert!(
                    g.is_full(),
                    "aucun coup alors que le plateau n'est pas plein"
                );
                break;
            };
            assert!(g.is_valid_move(x, y), "coup illégal ({x}, {y})");
            coups.push(Coup {
                temps,
                profondeur: r.depth,
                noeuds: r.nodes,
                decide: r.score >= WIN || r.score <= -WIN,
            });
            if let Some(w) = g.play(x, y) {
                gagnant = Some(w);
                break;
            }
        }
        Partie {
            gagnant,
            coups,
            captures: (g.captured_black, g.captured_white),
        }
    }

    #[test]
    fn une_partie_courte_sans_plantage() {
        let p = jouer(&ouvertures(1)[0], Duration::from_millis(5), 30);
        assert!(!p.coups.is_empty());
        assert!(p.coups.iter().all(|c| c.profondeur >= 1));
    }

    #[test]
    #[ignore]
    fn mesure_parties_completes() {
        let parties: Vec<Partie> = ouvertures(8)
            .iter()
            .map(|o| jouer(o, TIME_LIMIT, 200))
            .collect();

        println!(
            "\npartie | gagnant | coups | captures N/B | temps moyen | temps max | profondeur moyenne"
        );
        for (i, p) in parties.iter().enumerate() {
            let n = p.coups.len().max(1) as f64;
            let moy = p.coups.iter().map(|c| c.temps.as_secs_f64()).sum::<f64>() / n;
            let max = p.coups.iter().map(|c| c.temps).max().unwrap_or_default();
            let prof = p.coups.iter().map(|c| c.profondeur as f64).sum::<f64>() / n;
            let (cb, cw) = p.captures;
            println!(
                "{:6} | {:7} | {:5} | {:5}/{:<6} | {:8.0} ms | {:6.0} ms | {:.1}",
                i + 1,
                match p.gagnant {
                    Some(Stone::Black) => "noirs",
                    Some(Stone::White) => "blancs",
                    None => "aucun",
                },
                p.coups.len(),
                cb,
                cw,
                moy * 1000.0,
                max.as_secs_f64() * 1000.0,
                prof
            );
        }

        let tous: Vec<&Coup> = parties.iter().flat_map(|p| &p.coups).collect();
        let n = tous.len() as f64;
        let moy = tous.iter().map(|c| c.temps.as_secs_f64()).sum::<f64>() / n;
        let mut temps: Vec<Duration> = tous.iter().map(|c| c.temps).collect();
        temps.sort();
        let p95 = temps[(temps.len() * 95 / 100).min(temps.len() - 1)];
        let calmes: Vec<&&Coup> = tous.iter().filter(|c| !c.decide).collect();
        let mut prof: Vec<i32> = calmes.iter().map(|c| c.profondeur).collect();
        prof.sort();
        let dix = tous.iter().filter(|c| c.profondeur >= 10).count();
        let noeuds = tous.iter().map(|c| c.noeuds).sum::<i64>() as f64 / n;

        println!(
            "\nTOTAL {} coups de l'IA sur {} parties",
            tous.len(),
            parties.len()
        );
        println!(
            "  temps moyen par coup : {:.0} ms (limite du sujet : 500 ms)",
            moy * 1000.0
        );
        println!(
            "  temps max : {:.0} ms ; 95 % des coups sous {:.0} ms",
            temps[temps.len() - 1].as_secs_f64() * 1000.0,
            p95.as_secs_f64() * 1000.0
        );
        println!("  nœuds par coup : {:.0} en moyenne", noeuds);
        println!(
            "  coups décidés (gain ou perte forcée vue) : {}",
            tous.len() - calmes.len()
        );
        if !prof.is_empty() {
            println!(
                "  coups calmes : profondeur min {} / médiane {} / max {}",
                prof[0],
                prof[prof.len() / 2],
                prof[prof.len() - 1]
            );
        }
        println!("  coups à profondeur 10 : {} sur {}", dix, tous.len());

        assert!(moy < 0.5, "temps moyen {:.0} ms", moy * 1000.0);
    }
}
