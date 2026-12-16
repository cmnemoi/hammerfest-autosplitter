use hammerfest_core::Command::{Reset, SkipSplit, Split, Start};

use crate::player::{a_player, a_player_for_points, dimension, level};

/// Long enough without a game for a race to count it as abandoned.
const A_LONG_TIME: usize = 300;
const A_SHORT_TIME: usize = 100;

/// @spec points.end::a-game-over
#[test]
fn leaves_the_table_on_the_screen_after_a_game_over() {
    a_player_for_points()
        .starts_a_game()
        .has(1_000)
        .enters(level(34))
        .has(80_000)
        .dies_for_good()
        .then_the_timer_was_asked(&[Start, Split])
        .then_sees("Score", "80 000")
        .then_sees("Level points", "79 000")
        .then_row(0)
        .shows("Score", "1 000");
}

#[test]
fn resets_the_timer_of_a_race_at_the_game_over() {
    a_player()
        .starts_a_game()
        .enters(level(34))
        .dies_for_good()
        .then_the_timer_was_asked(&[Start, Split, Reset]);
}

/// @spec points.end::the-next-game
#[test]
fn empties_the_table_when_the_next_game_starts() {
    a_player_for_points()
        .starts_a_game()
        .enters(level(34))
        .has(80_000)
        .dies_for_good()
        .starts_a_game()
        .then_the_timer_was_asked(&[Start, Split, Reset, Start])
        .then_the_table_is_empty()
        .then_sees("Score", "0")
        .then_sees("Level points", "0");
}

#[test]
fn starts_once_after_a_black_screen() {
    a_player_for_points()
        .starts_a_game()
        .enters(level(34))
        .dies_for_good()
        .waits_behind_a_black_screen()
        .then_the_timer_was_asked(&[Start, Split])
        .sees_the_first_level_appear()
        .then_the_timer_was_asked(&[Start, Split, Reset, Start]);
}

#[test]
fn empties_the_table_of_a_game_over_even_for_a_race() {
    a_player_for_points()
        .starts_a_game()
        .enters(level(34))
        .turns_the_mode_off()
        .dies_for_good()
        .starts_a_game()
        .then_the_timer_was_asked(&[Start, Split, Reset, Start]);
}

/// @spec points.end::a-game-over-on-the-first-level
#[test]
fn keeps_the_score_of_a_game_that_dies_on_its_first_level() {
    a_player_for_points()
        .starts_a_game()
        .has(250)
        .dies_for_good()
        .then_the_timer_was_asked(&[Start])
        .then_the_table_is_empty()
        .then_sees("Score", "250")
        .starts_a_game()
        .then_the_timer_was_asked(&[Start, Reset, Start]);
}

/// @spec points.end::the-player-closes-the-game
#[test]
fn resets_the_timer_when_the_player_closes_the_game() {
    a_player_for_points()
        .starts_a_game()
        .has(900)
        .enters(level(1))
        .waits_without_a_game(A_LONG_TIME)
        .then_the_timer_was_asked(&[Start, Split, Reset])
        .then_the_table_is_empty()
        .starts_a_game()
        .then_the_timer_was_asked(&[Start, Split, Reset, Start]);
}

/// @spec points.end::closed-after-a-game-over
#[test]
fn keeps_the_table_of_a_game_over_when_the_player_closes_the_game() {
    a_player_for_points()
        .starts_a_game()
        .enters(level(34))
        .has(80_000)
        .dies_for_good()
        .waits_without_a_game(A_LONG_TIME)
        .then_the_timer_was_asked(&[Start, Split])
        .then_sees("Score", "80 000");
}

/// @spec points.end::closed-after-the-elevator
#[test]
fn keeps_the_table_of_a_finished_game_when_the_player_closes_it() {
    a_player_for_points()
        .starts_a_game()
        .has(80_000)
        .takes_the_elevator()
        .waits_without_a_game(A_LONG_TIME)
        .then_the_timer_was_asked(&[Start, Split])
        .then_sees("Score", "80 000")
        .starts_a_game()
        .then_the_timer_was_asked(&[Start, Split, Reset, Start]);
}

#[test]
fn resets_the_timer_of_a_race_when_the_player_closes_the_game() {
    a_player()
        .starts_a_game()
        .waits_without_a_game(A_LONG_TIME)
        .then_the_timer_was_asked(&[Start, Reset]);
}

#[test]
fn starts_once_when_the_game_left_was_long() {
    a_player_for_points()
        .starts_a_game()
        .enters(level(1))
        .plays_for(1_000)
        .waits_without_a_game(A_LONG_TIME)
        .starts_a_game()
        .plays_for(10)
        .then_the_timer_was_asked(&[Start, Split, Reset, Start]);
}

#[test]
fn starts_once_when_another_game_follows_at_once() {
    a_player_for_points()
        .starts_a_game()
        .enters(level(1))
        .plays_for(1_000)
        .waits_without_a_game(A_SHORT_TIME)
        .starts_a_game()
        .plays_for(10)
        .then_the_timer_was_asked(&[Start, Split, Reset, Start]);
}

#[test]
fn goes_on_counting_a_game_that_was_lost_for_a_long_time() {
    a_player_for_points()
        .starts_a_game()
        .enters(level(1))
        .loses_sight_of_the_game_for(A_LONG_TIME)
        .has(900)
        .then_the_timer_was_asked(&[Start, Split, Reset])
        .then_sees("Score", "900");
}

#[test]
fn empties_the_table_of_a_game_that_ended_at_the_elevator() {
    a_player_for_points()
        .starts_a_game()
        .takes_the_elevator()
        .plays_for(10)
        .dies_for_good()
        .starts_a_game()
        .then_the_timer_was_asked(&[Start, Split, Reset, Start]);
}

#[test]
fn empties_a_table_that_is_full() {
    a_player_for_points()
        .with_segments(1)
        .starts_a_game()
        .takes_the_elevator()
        .dies_for_good()
        .starts_a_game()
        .then_the_timer_was_asked(&[Start, Split, Reset, Start]);
}

/// @spec points.end::the-corpse-still-reads
#[test]
fn does_not_follow_a_game_that_is_over() {
    a_player_for_points()
        .starts_a_game()
        .has(80_000)
        .sees_the_game_over()
        .has(95_000)
        .then_sees("Score", "80 000");
}

#[test]
fn does_not_follow_a_game_past_the_elevator() {
    a_player_for_points()
        .starts_a_game()
        .has(80_000)
        .takes_the_elevator()
        .has(95_000)
        .then_sees("Score", "80 000");
}

/// @spec points.end::the-player-resets-by-hand
#[test]
fn waits_for_the_next_game_when_the_player_resets_by_hand() {
    a_player_for_points()
        .starts_a_game()
        .resets_by_hand()
        .forgets_the_orders()
        .has(500)
        .enters(level(1))
        .has(700)
        .then_the_timer_was_asked(&[])
        .then_sees("Score", "700")
        .then_sees("Level points", "200")
        .dies_for_good()
        .starts_a_game()
        .then_the_timer_was_asked(&[Start]);
}

/// @spec points.end::the-splits-run-out
#[test]
fn goes_on_counting_when_the_splits_run_out() {
    a_player_for_points()
        .with_segments(1)
        .starts_a_game()
        .enters(level(1))
        .has(700)
        .enters(level(2))
        .has(950)
        .then_the_timer_was_asked(&[Start, Split])
        .then_sees("Score", "950")
        .then_sees("Level points", "250");
}

#[test]
fn skips_the_levels_of_a_warp_zone() {
    a_player_for_points()
        .starts_a_game()
        .enters(dimension(34))
        .enters(dimension(37))
        .then_the_timer_was_asked(&[Start, Split, Split, SkipSplit, SkipSplit]);
}

// -- what the player is told -------------------------------------------------

/// @spec points.told::in-progress
#[test]
fn says_the_game_is_in_progress() {
    a_player_for_points()
        .starts_a_game()
        .has(500)
        .then_sees("Game", "Partie en cours");
}

/// @spec points.told::against-the-record
#[test]
fn says_the_game_is_over_and_how_it_compares() {
    for (total, text) in [
        (1_250, "Partie terminée : nouveau record, +250"),
        (1_000, "Partie terminée : record égalé"),
        (400, "Partie terminée : record manqué, −600"),
    ] {
        a_player_for_points()
            .starts_a_game()
            .has(1_000)
            .dies_for_good()
            .starts_a_game()
            .then_sees("Game", "Partie en cours")
            .has(total)
            .dies_for_good()
            .then_sees("Game", text);
    }
}

/// @spec points.told::the-first-record
#[test]
fn says_the_first_record_is_one() {
    a_player_for_points()
        .starts_a_game()
        .has(1_000)
        .dies_for_good()
        .then_sees("Game", "Partie terminée : premier record");
}

/// @spec points.told::no-point-and-no-record
#[test]
fn says_only_that_a_game_without_a_point_is_over() {
    a_player_for_points()
        .starts_a_game()
        .dies_for_good()
        .then_sees("Game", "Partie terminée");
}

/// @spec points.told::no-score
#[test]
fn says_only_that_a_game_without_a_score_is_over() {
    a_player_for_points()
        .waits_in_the_menus()
        .joins_a_game_without_a_score()
        .dies_for_good()
        .then_sees("Game", "Partie terminée");
}

/// @spec points.told::the-elevator
#[test]
fn says_the_game_is_over_at_the_elevator() {
    a_player_for_points()
        .starts_a_game()
        .has(1_000)
        .takes_the_elevator()
        .then_sees("Game", "Partie terminée : premier record");
}
