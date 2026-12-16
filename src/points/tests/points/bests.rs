use hammerfest_points::{Kept, PointsByLevel};

use crate::player::{a_player, a_player_for_points, dimension, level};

/// Level 11 was once worth 4 000 points.
fn a_best_of_4_000_in_level_11() -> Kept {
    Kept {
        bests: PointsByLevel::from_iter([(level(11), 4_000)]),
        ..Kept::default()
    }
}

/// @spec points.best::a-level-never-left
#[test]
fn shows_a_dash_for_a_level_never_left() {
    a_player_for_points()
        .starts_a_game()
        .then_sees("Level best", "-")
        .enters(level(11))
        .then_sees("Level best", "-");
}

/// @spec points.best::no-point-won
#[test]
fn keeps_a_best_of_zero() {
    a_player_for_points()
        .starts_a_game()
        .enters(level(11))
        .then_the_best_of(level(0), Some(0));
}

/// @spec points.best::a-better-level
#[test]
fn keeps_the_better_of_two_visits() {
    a_player_for_points()
        .who_kept(a_best_of_4_000_in_level_11())
        .starts_a_game()
        .enters(level(11))
        .has(4_500)
        .forgets_the_saves()
        .enters(level(12))
        .then_the_best_of(level(11), Some(4_500))
        .then_it_was_saved(1);
}

/// @spec points.best::just-below
#[test]
fn leaves_a_best_that_was_not_beaten() {
    for points in [3_995, 4_000] {
        a_player_for_points()
            .who_kept(a_best_of_4_000_in_level_11())
            .starts_a_game()
            .enters(level(11))
            .has(points)
            .forgets_the_saves()
            .enters(level(12))
            .then_the_best_of(level(11), Some(4_000))
            .then_nothing_was_saved();
    }
}

/// @spec points.best::from-several-games
#[test]
fn takes_each_best_from_its_own_game() {
    a_player_for_points()
        .starts_a_game()
        .has(1_000)
        .enters(level(1))
        .has(1_200)
        .enters(level(2))
        .dies_for_good()
        .starts_a_game()
        .has(300)
        .enters(level(1))
        .has(5_300)
        .enters(level(2))
        .then_the_best_of(level(0), Some(1_000))
        .then_the_best_of(level(1), Some(5_000));
}

/// @spec points.best::shown-on-its-row
#[test]
fn shows_the_best_to_beat_on_the_row_that_beats_it() {
    a_player_for_points()
        .who_kept(a_best_of_4_000_in_level_11())
        .starts_a_game()
        .enters(level(11))
        .then_sees("Level best", "4 000")
        .has(4_500)
        .then_sees("Level best", "4 000")
        .enters(level(12))
        .then_sees("Level best", "-")
        .then_row(1)
        .shows("Level best", "4 000")
        .starts_a_game()
        .enters(level(11))
        .then_sees("Level best", "4 500");
}

#[test]
fn shows_the_best_of_the_level_where_a_game_is_found() {
    a_player_for_points()
        .who_kept(a_best_of_4_000_in_level_11())
        .joins_a_game_in(level(11), 500)
        .then_sees("Level best", "4 000");
}

/// @spec points.best::a-game-left
#[test]
fn keeps_the_bests_of_a_game_left_in_the_middle() {
    a_player_for_points()
        .starts_a_game()
        .enters(level(11))
        .has(4_500)
        .enters(level(12))
        .has(6_000)
        .waits_without_a_game(300)
        .starts_a_game()
        .then_the_best_of(level(11), Some(4_500))
        .then_the_best_of(level(12), None)
        .then_there_is_no_record();
}

/// @spec points.best::a-game-over
#[test]
fn gives_no_best_to_the_level_where_the_player_dies() {
    a_player_for_points()
        .starts_a_game()
        .enters(level(34))
        .has(9_000)
        .dies_for_good()
        .then_the_best_of(level(34), None);
}

#[test]
fn gives_a_best_to_the_level_of_the_elevator() {
    a_player_for_points()
        .starts_a_game()
        .enters(level(103))
        .has(9_000)
        .takes_the_elevator()
        .then_the_best_of(level(103), Some(9_000));
}

/// @spec points.best::found-in-the-middle
#[test]
fn gives_no_best_to_a_level_found_in_the_middle() {
    a_player_for_points()
        .joins_a_game_in(level(12), 60_000)
        .has(61_000)
        .enters(level(13))
        .has(61_500)
        .enters(level(14))
        .then_the_best_of(level(12), None)
        .then_the_best_of(level(13), Some(500));
}

/// @spec points.best::a-poor-game
#[test]
fn keeps_the_one_great_level_of_a_poor_game() {
    a_player_for_points()
        .starts_a_game()
        .has(90_000)
        .enters(level(11))
        .dies_for_good()
        .starts_a_game()
        .enters(level(11))
        .has(4_500)
        .enters(level(12))
        .dies_for_good()
        .then_the_record_is(90_000)
        .then_the_best_of(level(11), Some(4_500));
}

/// @spec points.best::the-same-number-in-another-world
#[test]
fn never_mixes_two_worlds() {
    a_player_for_points()
        .starts_a_game()
        .enters(dimension(34))
        .has(200)
        .enters(level(34))
        .has(1_000)
        .enters(level(35))
        .then_the_best_of(dimension(34), Some(200))
        .then_the_best_of(level(34), Some(800));
}

/// @spec points.best::a-level-jumped-over
#[test]
fn gives_no_best_to_a_level_jumped_over() {
    a_player_for_points()
        .starts_a_game()
        .enters(level(42))
        .has(500)
        .enters(level(45))
        .then_the_best_of(level(42), Some(500))
        .then_the_best_of(level(43), None)
        .then_the_best_of(level(44), None);
}

/// @spec points.best::points-are-taken-back
#[test]
fn leaves_a_best_when_the_game_takes_points_back() {
    a_player_for_points()
        .who_kept(a_best_of_4_000_in_level_11())
        .starts_a_game()
        .has(3_000)
        .enters(level(11))
        .has(1_000)
        .enters(level(12))
        .then_the_best_of(level(11), Some(4_000));
}

/// @spec points.best::sent-back
#[test]
fn gives_no_best_to_a_row_that_covers_two_levels() {
    a_player_for_points()
        .starts_a_game()
        .enters(level(10))
        .has(100)
        .enters(level(5))
        .has(900)
        .enters(level(6))
        .has(950)
        .enters(level(7))
        .then_the_best_of(level(10), None)
        .then_the_best_of(level(5), None)
        .then_the_best_of(level(6), Some(50));
}

/// The game freezes for a second, as it does in a window in the background.
#[test]
fn keeps_the_best_of_a_level_where_the_game_froze() {
    a_player_for_points()
        .starts_a_game()
        .enters(level(5))
        .has(100)
        .freezes_for(120)
        .plays_for(5)
        .has(900)
        .enters(level(6))
        .then_the_best_of(level(5), Some(900));
}

#[test]
fn a_race_gives_no_best() {
    a_player()
        .starts_a_game()
        .has(100)
        .enters(level(1))
        .then_the_best_of(level(0), None);
}
