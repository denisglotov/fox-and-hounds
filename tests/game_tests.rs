use fox_and_hounds::game::ai::find_best_move;
use fox_and_hounds::game::graph::NodeType;
use fox_and_hounds::game::level::{
    build_classic_graph, build_fox_and_dogs_graph, build_fox_and_dogs_maze_graph,
    build_large_hare_game_graph, build_river_crossing_graph, BoardVariant,
};
use fox_and_hounds::game::state::{
    Difficulty, Faction, GamePhase, GameResult, GameState, MoveError, PieceMove,
};

#[test]
fn test_graph_structures_and_metrics() {
    // 1. River Crossing
    let river_g = build_river_crossing_graph();
    assert_eq!(river_g.node_count(), 24);
    let r_m0 = river_g.find_id_by_name("M0").unwrap();
    let r_m6 = river_g.find_id_by_name("M6").unwrap();
    let r_m9 = river_g.find_id_by_name("M9").unwrap();
    assert_eq!(river_g.node(r_m0).unwrap().node_type, NodeType::TargetCoop);
    assert_eq!(river_g.node(r_m6).unwrap().node_type, NodeType::Bottleneck);
    assert_eq!(river_g.node(r_m9).unwrap().node_type, NodeType::FoxStart);
    assert_eq!(river_g.shortest_distance(r_m9, r_m0, &[]).unwrap(), 9);

    // 2. Classic
    let classic_g = build_classic_graph();
    assert_eq!(classic_g.node_count(), 11);
    let c_m0 = classic_g.find_id_by_name("M0").unwrap();
    let c_m4 = classic_g.find_id_by_name("M4").unwrap();
    let c_m2 = classic_g.find_id_by_name("M2").unwrap();
    assert_eq!(
        classic_g.node(c_m0).unwrap().node_type,
        NodeType::TargetCoop
    );
    assert_eq!(classic_g.node(c_m4).unwrap().node_type, NodeType::FoxStart);
    assert_eq!(classic_g.neighbors(c_m2).len(), 8);
    assert_eq!(classic_g.shortest_distance(c_m4, c_m0, &[]).unwrap(), 4);

    // 3. Fox and Dogs
    let arthur_g = build_fox_and_dogs_graph();
    assert_eq!(arthur_g.node_count(), 19);
    let c8 = arthur_g.find_id_by_name("C8").unwrap();
    let c2 = arthur_g.find_id_by_name("C2").unwrap();
    assert_eq!(arthur_g.node(c8).unwrap().node_type, NodeType::FoxStart);
    assert_eq!(arthur_g.node(c2).unwrap().node_type, NodeType::Bottleneck);

    // 4. Fox and Dogs Maze (R4 disconnected from R5)
    let maze_g = build_fox_and_dogs_maze_graph();
    assert_eq!(maze_g.node_count(), 19);
    let m_r4 = maze_g.find_id_by_name("R4").unwrap();
    let m_r5 = maze_g.find_id_by_name("R5").unwrap();
    assert!(!maze_g.neighbors(m_r4).contains(&m_r5));

    // 5. The Red Hunt piece sizing & central corridor clearance
    let red_g = (BoardVariant::TheRedHunt.config().build_graph)();
    assert_eq!(red_g.node_count(), 22);
    let c1 = red_g.find_id_by_name("C1").unwrap();
    let c2 = red_g.find_id_by_name("C2").unwrap();
    let corridor_dist =
        (red_g.node(c1).unwrap().visual_pos - red_g.node(c2).unwrap().visual_pos).length();
    assert!(corridor_dist >= BoardVariant::TheRedHunt.piece_base_size());

    // 6. Large Hare Game (17 nodes, 36 edges from docs/hare1.gif)
    let hare_g = build_large_hare_game_graph();
    assert_eq!(hare_g.node_count(), 17);
    let edge_count: usize = hare_g.adjacency.iter().map(Vec::len).sum::<usize>() / 2;
    assert_eq!(edge_count, 36);
    let h_c0 = hare_g.find_id_by_name("C0").unwrap();
    let h_c2 = hare_g.find_id_by_name("C2").unwrap();
    let h_c3 = hare_g.find_id_by_name("C3").unwrap();
    let h_c4 = hare_g.find_id_by_name("C4").unwrap();
    let h_c6 = hare_g.find_id_by_name("C6").unwrap();
    assert_eq!(hare_g.node(h_c0).unwrap().node_type, NodeType::TargetCoop);
    assert_eq!(hare_g.node(h_c3).unwrap().node_type, NodeType::FoxStart);
    assert_eq!(hare_g.neighbors(h_c0).len(), 3);
    assert_eq!(hare_g.neighbors(h_c2).len(), 8);
    assert_eq!(hare_g.neighbors(h_c3).len(), 4);
    assert_eq!(hare_g.neighbors(h_c4).len(), 8);
    assert_eq!(hare_g.neighbors(h_c6).len(), 3);
    assert_eq!(hare_g.shortest_distance(h_c3, h_c0, &[]).unwrap(), 3);
    assert_eq!(hare_g.shortest_distance(h_c6, h_c0, &[]).unwrap(), 6);
    for (u, neighbors) in hare_g.adjacency.iter().enumerate() {
        let u_pos = hare_g.node(u as u8).unwrap().visual_pos;
        for &v in neighbors {
            let v_pos = hare_g.node(v).unwrap().visual_pos;
            assert!(
                (u_pos - v_pos).length() >= BoardVariant::LargeHareGame.piece_base_size(),
                "Adjacent nodes {} and {} too close for piece_base_size",
                hare_g.node(u as u8).unwrap().name,
                hare_g.node(v).unwrap().name
            );
        }
    }
}

#[test]
fn test_initial_state_legal_moves_and_free_entry() {
    // 1. Classic variant: Fox opening free entry (coop and hound nodes excluded)
    let mut state = GameState::new();
    state.switch_variant(BoardVariant::Classic);
    state.start_game(Faction::Fox, Difficulty::Medium);
    assert_eq!(state.variant, BoardVariant::Classic);
    assert_eq!(state.current_turn, Faction::Fox);
    assert!(state.fox_pending);

    let m0_idx = state.graph.find_id_by_name("M0").unwrap();
    let t1_idx = state.graph.find_id_by_name("T1").unwrap();
    let t2_idx = state.graph.find_id_by_name("T2").unwrap();
    let legal = state.fox_legal_moves();
    assert_eq!(legal.len(), 8);
    assert!(!legal.contains(&m0_idx));
    assert!(!legal.contains(&t1_idx));
    assert!(legal.contains(&t2_idx));

    assert!(state.apply_fox_move(t2_idx).is_ok());
    assert_eq!(state.fox_pos, t2_idx);
    assert!(!state.fox_pending);
    assert_eq!(state.current_turn, Faction::Hounds);

    // 2. River Crossing variant opening
    let mut river = GameState::new();
    river.switch_variant(BoardVariant::RiverCrossing);
    river.start_game(Faction::Fox, Difficulty::Medium);
    let m8_idx = river.graph.find_id_by_name("M8").unwrap();
    assert!(river.apply_fox_move(m8_idx).is_ok());
    assert_eq!(river.fox_pos, m8_idx);
    assert_eq!(river.current_turn, Faction::Hounds);

    // 3. Piece collision & turn order validation
    assert_eq!(river.apply_fox_move(m8_idx), Err(MoveError::NotYourTurn));
    assert_eq!(river.apply_hound_move(99, 0), Err(MoveError::InvalidHound));
}

#[test]
fn test_victory_and_defeat_conditions() {
    // 1. Fox reaches coop in Classic
    let mut classic = GameState::new();
    classic.switch_variant(BoardVariant::Classic);
    classic.start_game(Faction::Fox, Difficulty::Medium);
    let m1 = classic.graph.find_id_by_name("M1").unwrap();
    let m0 = classic.graph.find_id_by_name("M0").unwrap();
    classic.fox_pos = m1;
    classic.fox_pending = false;
    classic.hounds_pos = vec![
        classic.graph.find_id_by_name("T3").unwrap(),
        classic.graph.find_id_by_name("M3").unwrap(),
        classic.graph.find_id_by_name("B3").unwrap(),
    ];
    assert!(classic.apply_fox_move(m0).is_ok());
    assert_eq!(classic.result, GameResult::FoxWon);
    assert_eq!(classic.phase, GamePhase::GameOver);

    // 2. Fox trapped by Hounds (checkmate)
    let mut trapped = GameState::new();
    trapped.switch_variant(BoardVariant::Classic);
    trapped.start_game(Faction::Hounds, Difficulty::Medium);
    trapped.fox_pos = classic.graph.find_id_by_name("M4").unwrap();
    trapped.fox_pending = false;
    trapped.hounds_pos = classic.hounds_pos.clone();
    trapped.current_turn = Faction::Fox;
    assert!(trapped.fox_legal_moves().is_empty());
    trapped.evaluate_game_result();
    assert_eq!(trapped.result, GameResult::HoundsWon);

    // 3. Hound stalemate -> Fox victory
    let mut stale = GameState::new();
    stale.switch_variant(BoardVariant::Classic);
    stale.start_game(Faction::Hounds, Difficulty::Hard);
    stale.hounds_pos = classic.hounds_pos;
    stale.fox_pos = classic.graph.find_id_by_name("M4").unwrap();
    stale.current_turn = Faction::Hounds;
    assert!(stale.all_hound_legal_moves().is_empty());
    stale.evaluate_game_result();
    assert_eq!(stale.result, GameResult::FoxWon);

    // 4. Player victory matching logic
    let check_won = |res: GameResult, fac: Faction| {
        matches!(
            (res, fac),
            (GameResult::FoxWon, Faction::Fox) | (GameResult::HoundsWon, Faction::Hounds)
        )
    };
    assert!(check_won(GameResult::FoxWon, Faction::Fox));
    assert!(check_won(GameResult::HoundsWon, Faction::Hounds));
    assert!(!check_won(GameResult::FoxWon, Faction::Hounds));
    assert!(!check_won(GameResult::HoundsWon, Faction::Fox));
}

#[test]
fn test_movement_rules_and_retreat_restrictions() {
    // 1. Classic: Hounds cannot retreat
    let mut classic = GameState::new();
    classic.switch_variant(BoardVariant::Classic);
    classic.start_game(Faction::Hounds, Difficulty::Medium);
    let m1 = classic.graph.find_id_by_name("M1").unwrap();
    let m2 = classic.graph.find_id_by_name("M2").unwrap();
    let t1 = classic.graph.find_id_by_name("T1").unwrap();
    let b1 = classic.graph.find_id_by_name("B1").unwrap();
    classic.hounds_pos = vec![m2, t1, b1];
    classic.current_turn = Faction::Hounds;
    let moves = classic.hound_legal_moves(0);
    assert!(!moves.contains(&m1), "Retreat forbidden in Classic");

    // 2. River Crossing: Hounds can retreat
    let mut river = GameState::new();
    river.switch_variant(BoardVariant::RiverCrossing);
    river.start_game(Faction::Hounds, Difficulty::Medium);
    let r_m5 = river.graph.find_id_by_name("M5").unwrap();
    let r_m4 = river.graph.find_id_by_name("M4").unwrap();
    let r_m0 = river.graph.find_id_by_name("M0").unwrap();
    river.hounds_pos = vec![
        r_m5,
        river.graph.find_id_by_name("L4").unwrap(),
        river.graph.find_id_by_name("R4").unwrap(),
    ];
    river.current_turn = Faction::Hounds;
    assert!(
        river.hound_legal_moves(0).contains(&r_m4),
        "Retreat allowed in River Crossing"
    );

    // 3. Chicken coop cannot be occupied by Hounds
    for h_idx in 0..river.hounds_pos.len() as u8 {
        assert!(!river.hound_legal_moves(h_idx).contains(&r_m0));
    }
}

#[test]
fn test_hound_ai_pursuit_and_surrounding() {
    let mut state = GameState::new();
    state.switch_variant(BoardVariant::RiverCrossing);
    state.start_game(Faction::Fox, Difficulty::Hard);

    let m8 = state.graph.find_id_by_name("M8").unwrap();
    let m6 = state.graph.find_id_by_name("M6").unwrap();
    assert!(state.apply_fox_move(m8).is_ok());

    // AI Hound advances from start
    let r_best = find_best_move(&state).expect("AI should find a hound move");
    if let PieceMove::HoundMove { from, to, .. } = r_best {
        assert_eq!(state.graph.node(from).unwrap().row, 1);
        assert_eq!(state.graph.node(to).unwrap().row, 2);
    } else {
        panic!("Expected HoundMove");
    }

    // AI Hound seizes bottleneck bridge M6
    state.hounds_pos = vec![
        state.graph.find_id_by_name("L5").unwrap(),
        state.graph.find_id_by_name("M5").unwrap(),
        state.graph.find_id_by_name("R5").unwrap(),
    ];
    state.current_turn = Faction::Hounds;
    let bridge_move = find_best_move(&state).expect("AI should take bridge");
    if let PieceMove::HoundMove { to, .. } = bridge_move {
        assert_eq!(to, m6, "Hound AI should seize bottleneck bridge M6");
    } else {
        panic!("Expected HoundMove");
    }

    // Multi-turn pursuit advances average row
    state.start_game(Faction::Fox, Difficulty::Medium);
    for _ in 0..4 {
        let f_moves = state.fox_legal_moves();
        if f_moves.is_empty() {
            break;
        }
        let chosen = *f_moves
            .iter()
            .max_by_key(|&&m| state.graph.node(m).unwrap().row)
            .unwrap();
        assert!(state.apply_fox_move(chosen).is_ok());
        if let Some(PieceMove::HoundMove { hound_idx, to, .. }) = find_best_move(&state) {
            assert!(state.apply_hound_move(hound_idx, to).is_ok());
        }
    }
    let end_avg_row: f32 = state
        .hounds_pos
        .iter()
        .map(|&p| state.graph.node(p).unwrap().row as f32)
        .sum::<f32>()
        / 3.0;
    assert!(end_avg_row > 2.0);
}

#[test]
fn test_fox_ai_pathfinding_and_goal_seeking() {
    // 1. Fox AI finds immediate winning move
    let mut state = GameState::new();
    state.switch_variant(BoardVariant::Classic);
    state.start_game(Faction::Hounds, Difficulty::Hard);
    let m1 = state.graph.find_id_by_name("M1").unwrap();
    let m0 = state.graph.find_id_by_name("M0").unwrap();
    state.fox_pos = m1;
    state.fox_pending = false;
    state.hounds_pos = vec![
        state.graph.find_id_by_name("T3").unwrap(),
        state.graph.find_id_by_name("M3").unwrap(),
        state.graph.find_id_by_name("B3").unwrap(),
    ];
    state.current_turn = Faction::Fox;
    assert_eq!(find_best_move(&state), Some(PieceMove::FoxMove { to: m0 }));

    // 2. Classic Fox AI chooses entry move close to coop (row <= 2)
    let mut classic = GameState::new();
    classic.switch_variant(BoardVariant::Classic);
    classic.start_game(Faction::Hounds, Difficulty::Medium);
    if let Some(PieceMove::FoxMove { to }) = find_best_move(&classic) {
        assert!(classic.graph.node(to).unwrap().row <= 2);
    } else {
        panic!("Classic Fox AI should choose an entry move");
    }

    // 3. River Crossing Fox advances toward coop
    let mut river = GameState::new();
    river.switch_variant(BoardVariant::RiverCrossing);
    river.start_game(Faction::Hounds, Difficulty::Medium);
    if let Some(PieceMove::FoxMove { to }) = find_best_move(&river) {
        assert_eq!(river.graph.node(to).unwrap().row, 8);
    } else {
        panic!("River Fox AI should advance toward coop");
    }
}

#[test]
fn test_fox_and_dogs_symmetric_and_maze_rules() {
    let config = BoardVariant::FoxAndDogs.config();
    // The fox no longer starts inside its coop: C4 -> C8 is a race, not a return trip
    assert_eq!(config.fox_start_node, "C4");
    assert_eq!(config.target_coop_node, "C8");

    let mut state = GameState::new();
    state.switch_variant(BoardVariant::FoxAndDogs);
    state.start_game(Faction::Fox, Difficulty::Medium);

    let c4 = state.graph.find_id_by_name("C4").unwrap();
    let c5 = state.graph.find_id_by_name("C5").unwrap();
    let c6 = state.graph.find_id_by_name("C6").unwrap();
    let c7 = state.graph.find_id_by_name("C7").unwrap();
    let c8 = state.graph.find_id_by_name("C8").unwrap();
    let l5 = state.graph.find_id_by_name("L5").unwrap();
    let r5 = state.graph.find_id_by_name("R5").unwrap();
    let l7 = state.graph.find_id_by_name("L7").unwrap();
    let r7 = state.graph.find_id_by_name("R7").unwrap();

    // Fox opens the game from C4; dogs hold Row 7
    assert_eq!(state.current_turn, Faction::Fox);
    assert_eq!(state.fox_pos, c4);
    assert_eq!(state.coop_pos, c8);
    assert!(state.hounds_pos.contains(&l7));
    assert!(state.hounds_pos.contains(&c7));
    assert!(state.hounds_pos.contains(&r7));

    // C8 is the Fox's destination, not its den: no dog may enter it, even while it is empty
    assert!(!state.hounds_pos.contains(&c8));
    for h in 0..state.hounds_pos.len() as u8 {
        assert!(!state.hound_legal_moves(h).contains(&c8));
    }

    // Dogs keep their free movement (retreat included) but never onto the coop node
    let c7_idx = state.hounds_pos.iter().position(|&p| p == c7).unwrap() as u8;
    let c7_moves = state.hound_legal_moves(c7_idx);
    assert!(c7_moves.contains(&c6));
    assert!(!c7_moves.contains(&c8));

    // Fox advances toward the coop: C4 -> C5 -> C6 -> C7 -> C8
    assert!(state.apply_fox_move(c5).is_ok());

    // Dog retreats R7 -> R5 to cut the lane
    let r7_idx = state.hounds_pos.iter().position(|&p| p == r7).unwrap() as u8;
    assert!(state.apply_hound_move(r7_idx, r5).is_ok());

    assert!(state.apply_fox_move(c6).is_ok());

    // C7 dog is boxed in by the Fox and its pack: only R7 is left (C8 stays forbidden)
    let c7_dog = state.hounds_pos.iter().position(|&p| p == c7).unwrap() as u8;
    let c7_moves = state.hound_legal_moves(c7_dog);
    assert!(c7_moves.contains(&r7));
    assert!(!c7_moves.contains(&c8));
    assert!(state.apply_hound_move(c7_dog, r7).is_ok());

    assert!(state.apply_fox_move(c7).is_ok());

    // L7 dog steps aside, opening the final approach
    let l7_dog = state.hounds_pos.iter().position(|&p| p == l7).unwrap() as u8;
    assert!(state.apply_hound_move(l7_dog, l5).is_ok());

    // Fox steps onto C8 -> Fox victory
    assert!(state.apply_fox_move(c8).is_ok());
    assert_eq!(state.result, GameResult::FoxWon);
    assert_eq!(state.phase, GamePhase::GameOver);

    // Maze variant opening: the Fox moves first, the AI answers with a fox move,
    // and the dogs are left with a reply of their own
    let mut maze = GameState::new();
    maze.switch_variant(BoardVariant::FoxAndDogsMaze);
    maze.start_game(Faction::Fox, Difficulty::Hard);
    assert_eq!(maze.current_turn, Faction::Fox);
    let fox_ai = find_best_move(&maze).expect("AI should find opening fox move");
    if let PieceMove::FoxMove { to } = fox_ai {
        assert!(maze.apply_fox_move(to).is_ok());
        assert!(!maze.all_hound_legal_moves().is_empty());
    } else {
        panic!("Expected FoxMove");
    }

    // Maze dogs are barred from the coop node just like on the symmetric board
    let maze_c8 = maze.graph.find_id_by_name("C8").unwrap();
    for h in 0..maze.hounds_pos.len() as u8 {
        assert!(!maze.hound_legal_moves(h).contains(&maze_c8));
    }
}

#[test]
fn test_the_red_hunt_rules_and_ai() {
    let mut state = GameState::new();
    state.switch_variant(BoardVariant::TheRedHunt);
    state.start_game(Faction::Fox, Difficulty::Hard);

    let c4 = state.graph.find_id_by_name("C4").unwrap();
    let c0 = state.graph.find_id_by_name("C0").unwrap();
    assert_eq!(state.fox_pos, c4);
    assert_eq!(state.coop_pos, c0);
    assert_eq!(state.current_turn, Faction::Fox);
    assert!(state.variant.config().allow_hound_retreat);

    // Fox has valid opening moves & AI finds move
    assert!(!state.fox_legal_moves().is_empty());
    assert!(find_best_move(&state).is_some());
}

#[test]
fn test_large_hare_game_rules_and_ai() {
    let mut state = GameState::new();
    state.switch_variant(BoardVariant::LargeHareGame);
    state.start_game(Faction::Fox, Difficulty::Hard);

    let c0 = state.graph.find_id_by_name("C0").unwrap();
    let l1 = state.graph.find_id_by_name("L1").unwrap();
    let c1 = state.graph.find_id_by_name("C1").unwrap();
    let r1 = state.graph.find_id_by_name("R1").unwrap();
    let l2 = state.graph.find_id_by_name("L2").unwrap();
    let c2 = state.graph.find_id_by_name("C2").unwrap();
    let c3 = state.graph.find_id_by_name("C3").unwrap();

    assert_eq!(state.fox_pos, c3);
    assert_eq!(state.coop_pos, c0);
    assert_eq!(state.hounds_pos, vec![c0, l1, r1]);
    assert_eq!(state.current_turn, Faction::Fox);
    assert!(!state.fox_pending);
    assert!(!state.variant.config().allow_hound_retreat);
    assert!(!state.variant.config().allow_hounds_in_coop);

    // Fox starts at C3 with 4 adjacent opening moves (L3, R3, C2, C4)
    assert_eq!(state.fox_legal_moves().len(), 4);
    assert!(find_best_move(&state).is_some());

    // Fox steps to C2; Hound 0 moves off C0 -> C1
    assert!(state.apply_fox_move(c2).is_ok());
    assert!(state.apply_hound_move(0, c1).is_ok());

    // Once Hound 0 leaves C0, it cannot retreat back to C0 (or any earlier row)
    state.current_turn = Faction::Hounds;
    assert!(
        !state.hound_legal_moves(0).contains(&c0),
        "Hounds cannot retreat or re-enter coop C0"
    );

    // A hound on Row 2 cannot retreat back to Row 1
    state.hounds_pos = vec![l2, c1, r1];
    assert!(
        !state.hound_legal_moves(0).contains(&l1),
        "Hound retreat from Row 2 to Row 1 must be forbidden"
    );

    // Fox slips behind the hounds into C0 and wins
    state.fox_pos = l1;
    state.current_turn = Faction::Fox;
    assert!(state.apply_fox_move(c0).is_ok());
    assert_eq!(state.result, GameResult::FoxWon);
    assert_eq!(state.phase, GamePhase::GameOver);
}

#[test]
fn test_move_errors_and_display() {
    let mut state = GameState::new();
    state.switch_variant(BoardVariant::RiverCrossing);
    state.start_game(Faction::Fox, Difficulty::Medium);

    // 1. Error Display formatting
    assert_eq!(format!("{}", MoveError::NotYourTurn), "Not your turn");
    assert_eq!(format!("{}", MoveError::IllegalMove), "Illegal move");
    assert_eq!(
        format!("{}", MoveError::InvalidHound),
        "Invalid hound index"
    );

    // 2. NotYourTurn: hounds cannot move during Fox turn
    assert_eq!(state.current_turn, Faction::Fox);
    assert_eq!(state.apply_hound_move(0, 0), Err(MoveError::NotYourTurn));

    // 3. IllegalMove for Fox: trying to jump across the board
    let m0 = state.graph.find_id_by_name("M0").unwrap();
    assert_eq!(state.apply_fox_move(m0), Err(MoveError::IllegalMove));

    // Valid Fox move
    let m8 = state.graph.find_id_by_name("M8").unwrap();
    assert!(state.apply_fox_move(m8).is_ok());
    assert_eq!(state.current_turn, Faction::Hounds);

    // 4. NotYourTurn: Fox cannot move during Hounds turn
    assert_eq!(state.apply_fox_move(m8), Err(MoveError::NotYourTurn));

    // 5. InvalidHound: out-of-bounds hound index
    assert_eq!(state.apply_hound_move(10, 0), Err(MoveError::InvalidHound));

    // 6. IllegalMove for Hound: moving to non-adjacent node
    let m9 = state.graph.find_id_by_name("M9").unwrap();
    assert_eq!(state.apply_hound_move(0, m9), Err(MoveError::IllegalMove));
}

#[test]
fn test_switch_variant_and_set_locale_caching() {
    let mut state = GameState::new();
    // A fresh match uses `BoardVariant::default()`, which is also the first card of the
    // title-screen carousel: the fox-and-dogs labyrinth.
    assert_eq!(state.variant, BoardVariant::default());
    assert_eq!(state.variant, BoardVariant::FoxAndDogsMaze);
    assert_eq!(state.variant, BoardVariant::all()[0]);

    // Switch to River Crossing
    state.switch_variant(BoardVariant::RiverCrossing);
    assert_eq!(state.variant, BoardVariant::RiverCrossing);
    assert_eq!(state.graph.node_count(), 24);

    // Idempotent switch does not re-reset board
    state.turn_count = 5;
    state.switch_variant(BoardVariant::RiverCrossing);
    assert_eq!(state.turn_count, 5);

    // Set locale when game is ongoing: cached_game_over_stats stays None
    state.set_locale("ru-RU");
    assert_eq!(state.locales.locale, "ru-RU");
    assert!(state.cached_game_over_stats.is_none());

    // Finish game by moving fox to coop and evaluating result
    state.fox_pos = state.coop_pos;
    state.fox_has_left_start = true;
    state.evaluate_game_result();
    assert_eq!(state.result, GameResult::FoxWon);
    assert!(state.cached_game_over_stats.is_some());

    state.set_locale("es-ES");
    assert_eq!(state.locales.locale, "es-ES");
    let cached_es = state.cached_game_over_stats.as_ref().unwrap();
    assert!(cached_es.contains(state.variant.localized_name(state.locales)));
}

#[test]
fn test_c8_secret_variant_rules_and_flow() {
    let mut state = GameState::new();
    state.switch_variant(BoardVariant::FoxAndDogsMaze);
    state.start_game(Faction::Fox, Difficulty::Medium);

    // 1. In default Fox and Dogs Maze, Fox starts on C3 and moves first
    let c3 = state.graph.find_id_by_name("C3").unwrap();
    let c8 = state.graph.find_id_by_name("C8").unwrap();
    let c7 = state.graph.find_id_by_name("C7").unwrap();
    let c6 = state.graph.find_id_by_name("C6").unwrap();
    assert_eq!(state.fox_pos, c3);
    assert_eq!(state.current_turn, Faction::Fox);
    assert!(!state.active_config().hounds_start_first);
    assert!(!state.active_config().allow_hounds_in_coop);

    // 2. Enable C8 secret variant
    state.set_c8_mode(true);
    assert!(state.is_c8_mode);
    assert_eq!(state.fox_pos, c8);
    assert_eq!(state.current_turn, Faction::Hounds);
    assert!(state.active_config().hounds_start_first);
    assert!(state.active_config().allow_hounds_in_coop);
    assert!(!state.fox_has_left_start);

    // 3. Dogs cannot jump into C8 while Fox is on C8
    for h in 0..state.hounds_pos.len() as u8 {
        assert!(!state.hound_legal_moves(h).contains(&c8));
    }

    // 4. Dog at C7 moves to C6
    let c7_dog = state.hounds_pos.iter().position(|&p| p == c7).unwrap() as u8;
    assert!(state.apply_hound_move(c7_dog, c6).is_ok());
    assert_eq!(state.current_turn, Faction::Fox);

    // 5. Fox moves C8 -> C7 (leaves start)
    assert!(state.apply_fox_move(c7).is_ok());
    assert_eq!(state.fox_pos, c7);
    assert!(state.fox_has_left_start);
    assert_eq!(state.result, GameResult::Ongoing);

    // 6. C8 is now vacant, so adjacent hounds CAN enter C8 in C8 variant
    assert_eq!(state.current_turn, Faction::Hounds);
    let l7 = state.graph.find_id_by_name("L7").unwrap();
    let l7_dog = state.hounds_pos.iter().position(|&p| p == l7).unwrap() as u8;
    assert!(state.hound_legal_moves(l7_dog).contains(&c8));

    // 7. Hound moves elsewhere (e.g. C6 -> C5)
    let c5 = state.graph.find_id_by_name("C5").unwrap();
    assert!(state.apply_hound_move(c7_dog, c5).is_ok());

    // 8. Fox moves back to C8 -> Fox victory!
    assert_eq!(state.current_turn, Faction::Fox);
    assert!(state.apply_fox_move(c8).is_ok());
    assert_eq!(state.result, GameResult::FoxWon);
    assert_eq!(state.phase, GamePhase::GameOver);

    // 9. Switching variant resets C8 mode
    state.switch_variant(BoardVariant::Classic);
    assert!(!state.is_c8_mode);

    // 10. Resetting the board restores the classic rules
    state.switch_variant(BoardVariant::FoxAndDogsMaze);
    state.set_c8_mode(true);
    assert!(state.is_c8_mode);
    assert_eq!(state.fox_pos, c8);

    state.reset_board();
    assert!(!state.is_c8_mode);
    assert_eq!(state.fox_pos, c3);
    assert_eq!(state.current_turn, Faction::Fox);
    assert!(!state.active_config().hounds_start_first);
    assert!(!state.active_config().allow_hounds_in_coop);
}

#[test]
fn test_hound_ai_mistakes_and_fox_viability() {
    // 1. Difficulty::Hard determinism vs Easy variety in engagement
    let mut state = GameState::new();
    state.switch_variant(BoardVariant::Classic);
    state.start_game(Faction::Fox, Difficulty::Hard);
    // Fox at M2, Hounds at T1, M1, B1 (adjacent / distance <= 3)
    let m2 = state.graph.find_id_by_name("M2").unwrap();
    state.fox_pos = m2;
    state.fox_pending = false;
    state.current_turn = Faction::Hounds;

    // Hard difficulty always produces the exact same move
    let first_hard = find_best_move(&state);
    assert!(first_hard.is_some());
    for _ in 0..15 {
        assert_eq!(find_best_move(&state), first_hard);
    }

    // Easy difficulty with mistakes produces multiple distinct moves over 30 samples
    state.difficulty = Difficulty::Easy;
    let first_easy = find_best_move(&state);
    let has_alternative = (0..30).any(|_| find_best_move(&state) != first_easy);
    assert!(
        has_alternative,
        "Easy hound AI should explore multiple moves due to controlled mistakes"
    );

    // 2. Play matches where Fox (Hard AI) plays against Easy Hounds
    // Ensure that Fox can achieve victory thanks to hound mistakes
    let mut fox_wins = 0;
    for _ in 0..10 {
        let mut sim = GameState::new();
        sim.switch_variant(BoardVariant::Classic);
        sim.start_game(Faction::Fox, Difficulty::Easy); // Hounds use Easy
        let f_entry = find_best_move(&sim).unwrap();
        if let PieceMove::FoxMove { to } = f_entry {
            assert!(sim.apply_fox_move(to).is_ok());
        }

        let mut turn = 0;
        while sim.result == GameResult::Ongoing && turn < 60 {
            turn += 1;
            let current_move = if sim.current_turn == Faction::Fox {
                sim.difficulty = Difficulty::Hard;
                let mv = find_best_move(&sim);
                sim.difficulty = Difficulty::Easy;
                mv
            } else {
                find_best_move(&sim)
            };

            match current_move {
                Some(PieceMove::FoxMove { to }) => {
                    let _ = sim.apply_fox_move(to);
                }
                Some(PieceMove::HoundMove { hound_idx, to, .. }) => {
                    let _ = sim.apply_hound_move(hound_idx, to);
                }
                None => {
                    sim.evaluate_game_result();
                    break;
                }
            }
        }

        if sim.result == GameResult::FoxWon {
            fox_wins += 1;
        }
    }
    assert!(
        fox_wins > 0,
        "Fox should be able to win games against Easy Hounds with mistakes (won {fox_wins}/10)"
    );
}

#[test]
fn test_shortest_distance_target_obstacle() {
    let classic_g = build_classic_graph();
    let c_m0 = classic_g.find_id_by_name("M0").unwrap();
    let c_m4 = classic_g.find_id_by_name("M4").unwrap();

    // Distance without obstacle is 4
    assert_eq!(classic_g.shortest_distance(c_m4, c_m0, &[]), Some(4));

    // When the target is an obstacle, it must be unreachable (None)
    assert_eq!(classic_g.shortest_distance(c_m4, c_m0, &[c_m0]), None);
}

#[test]
fn test_zero_allocation_legal_move_queries() {
    let mut game = GameState::new();
    game.start_game(Faction::Fox, Difficulty::Medium);

    assert!(game.has_legal_fox_moves());
    let legal_fox = game.fox_legal_moves();
    assert!(!legal_fox.is_empty());
    for &mv in &legal_fox {
        assert!(game.is_fox_move_legal(mv));
    }
    assert!(!game.is_fox_move_legal(255));

    // Execute move and verify hound queries
    game.apply_fox_move(legal_fox[0]).unwrap();
    assert!(game.has_legal_hound_moves());
    for h_idx in 0..game.hounds_pos.len() as u8 {
        let legal_h = game.hound_legal_moves(h_idx);
        for &mv in &legal_h {
            assert!(game.is_hound_move_legal(h_idx, mv));
        }
    }
}

#[test]
fn test_turn_count_symmetry_and_c8_mode() {
    let mut game = GameState::new();
    game.switch_variant(BoardVariant::FoxAndDogs);
    game.start_game(Faction::Hounds, Difficulty::Medium);
    game.set_c8_mode(true);

    // In C8 mode, Hounds move first.
    assert_eq!(game.current_turn, Faction::Hounds);
    assert_eq!(game.turn_count, 1);

    // Hound moves first: turn_count should remain 1 until round is completed by Fox
    let legal = game.hound_legal_moves(0);
    assert!(!legal.is_empty());
    game.apply_hound_move(0, legal[0]).unwrap();
    assert_eq!(game.current_turn, Faction::Fox);
    assert_eq!(game.turn_count, 1);

    // Fox moves second: now round 1 completes and turn_count becomes 2
    let legal_fox = game.fox_legal_moves();
    assert!(!legal_fox.is_empty());
    game.apply_fox_move(legal_fox[0]).unwrap();
    assert_eq!(game.current_turn, Faction::Hounds);
    assert_eq!(game.turn_count, 2);
}

#[test]
fn test_ai_transposition_table() {
    use fox_and_hounds::game::ai::{BoardSnapshot, TranspositionTable, FLAG_EXACT};

    let game = GameState::new();
    let snapshot = BoardSnapshot::from_state(&game);

    let mut tt = TranspositionTable::new();
    assert!(tt.lookup(&snapshot).is_none());

    tt.store(snapshot, 4, 1250, FLAG_EXACT);
    let entry = tt.lookup(&snapshot).expect("Must find stored snapshot");
    assert_eq!(entry.depth, 4);
    assert_eq!(entry.score, 1250);
    assert_eq!(entry.flag, FLAG_EXACT);
}
