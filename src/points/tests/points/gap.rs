use hammerfest_core::Level;
use hammerfest_points::{Kept, Record};

use crate::player::{a_player_for_points, dimension, level, Player};

/// A player whose record left these levels with these totals.
fn a_player_with_a_record(total: i64, totals_on_leaving: &[(Level, i64)]) -> Player {
    a_player_for_points().who_kept(Kept {
        record: Some(Record {
            total,
            totals_on_leaving: totals_on_leaving.iter().copied().collect(),
        }),
        ..Kept::default()
    })
}

/// @spec points.gap::no-record
#[test]
fn shows_a_dash_without_a_record() {
    a_player_for_points()
        .starts_a_game()
        .then_sees("Gap", "-")
        .has(500)
        .enters(level(1))
        .then_sees("Gap", "-")
        .then_row(0)
        .shows("Gap", "-");
}

/// @spec points.gap::ahead
#[test]
fn shows_how_far_ahead_of_the_record_the_player_is() {
    a_player_with_a_record(90_000, &[(level(11), 30_750), (level(12), 45_050)])
        .starts_a_game()
        .enters(level(11))
        .has(32_000)
        .enters(level(12))
        .then_row(1)
        .shows("Gap", "+1 250");
}

/// @spec points.gap::behind
#[test]
fn shows_how_far_behind_the_record_the_player_is() {
    a_player_with_a_record(90_000, &[(level(11), 30_750), (level(12), 45_050)])
        .starts_a_game()
        .enters(level(12))
        .has(44_250)
        .enters(level(13))
        .then_row(1)
        .shows("Gap", "−800");
}

/// @spec points.gap::level-with-it
#[test]
fn shows_a_zero_without_a_sign() {
    a_player_with_a_record(90_000, &[(level(0), 1_000), (level(12), 45_050)])
        .starts_a_game()
        .has(1_000)
        .enters(level(1))
        .then_row(0)
        .shows("Gap", "0");
}

/// @spec points.gap::an-umbrella-in-this-game
#[test]
fn compares_again_after_an_umbrella() {
    a_player_with_a_record(
        90_000,
        &[
            (level(42), 100),
            (level(43), 200),
            (level(44), 300),
            (level(45), 400),
        ],
    )
    .starts_a_game()
    .enters(level(42))
    .has(150)
    .enters(level(45))
    .has(600)
    .enters(level(46))
    .then_row(1)
    .shows("Gap", "+50")
    .then_row(2)
    .shows_nothing()
    .then_row(3)
    .shows_nothing()
    .then_row(4)
    .shows("Gap", "+200");
}

/// @spec points.gap::an-umbrella-in-the-record
#[test]
fn compares_nothing_on_a_level_the_record_jumped_over() {
    a_player_with_a_record(90_000, &[(level(42), 100), (level(44), 300)])
        .starts_a_game()
        .enters(level(43))
        .has(250)
        .enters(level(44))
        .enters(level(45))
        .then_row(1)
        .shows("Gap", "-")
        .then_row(2)
        .shows("Gap", "−50");
}

/// @spec points.gap::past-the-record
#[test]
fn compares_with_the_final_total_past_the_end_of_the_record() {
    a_player_with_a_record(70_000, &[(level(33), 69_000)])
        .starts_a_game()
        .enters(level(34))
        .has(69_500)
        .enters(level(35))
        .has(71_000)
        .enters(level(36))
        .then_row(1)
        .shows("Gap", "−500")
        .then_row(2)
        .shows("Gap", "+1 000");
}

/// @spec points.gap::between-two-crossings
#[test]
fn shows_the_gap_of_the_last_level_left() {
    a_player_with_a_record(90_000, &[(level(0), 1_000), (level(1), 5_000)])
        .starts_a_game()
        .has(1_250)
        .then_sees("Gap", "-")
        .enters(level(1))
        .then_sees("Gap", "+250")
        .has(9_000)
        .then_sees("Gap", "+250");
}

#[test]
fn shows_the_gap_of_the_last_level_at_the_elevator() {
    a_player_with_a_record(70_000, &[(level(0), 70_000)])
        .starts_a_game()
        .has(70_005)
        .takes_the_elevator()
        .then_row(0)
        .shows("Gap", "+5");
}

/// @spec points.gap::the-same-number-in-another-world
#[test]
fn never_compares_two_worlds() {
    a_player_with_a_record(70_000, &[(level(33), 1_000), (level(34), 2_000)])
        .starts_a_game()
        .enters(dimension(34))
        .has(5_000)
        .enters(dimension(35))
        .then_row(1)
        .shows("Gap", "-");
}

/// @spec points.gap::a-dimension-the-record-missed
#[test]
fn compares_again_after_a_dimension_the_record_missed() {
    a_player_with_a_record(70_000, &[(level(6), 1_000), (level(7), 2_000)])
        .starts_a_game()
        .enters(level(6))
        .enters(dimension(34))
        .has(5_000)
        .enters(level(7))
        .enters(level(8))
        .then_row(1)
        .shows("Gap", "−1 000")
        .then_row(2)
        .shows("Gap", "-")
        .then_row(3)
        .shows("Gap", "+3 000");
}

#[test]
fn compares_a_dimension_the_record_visited() {
    a_player_with_a_record(70_000, &[(level(6), 1_000), (dimension(34), 2_000)])
        .starts_a_game()
        .enters(dimension(34))
        .has(2_300)
        .enters(level(7))
        .then_row(1)
        .shows("Gap", "+300");
}

/// @spec points.gap::the-record-falls-in-the-middle
#[test]
fn compares_with_the_old_record_until_the_game_ends() {
    a_player_with_a_record(5_000, &[(level(0), 1_000), (level(1), 5_000)])
        .starts_a_game()
        .has(20_000)
        .enters(level(1))
        .enters(level(2))
        .then_sees("Gap", "+15 000")
        .dies_for_good()
        .then_the_record_is(20_000)
        .then_sees("Gap", "+15 000")
        .starts_a_game()
        .then_sees("Gap", "-")
        .enters(level(1))
        .then_sees("Gap", "−20 000");
}

/// @spec points.gap::a-level-left-twice
#[test]
fn compares_each_leaving_of_a_level_with_the_last_of_the_record() {
    a_player_with_a_record(5_000, &[(level(5), 300), (level(6), 400)])
        .starts_a_game()
        .enters(level(5))
        .has(100)
        .enters(level(6))
        .then_sees("Gap", "−200")
        .enters(level(5))
        .has(350)
        .enters(level(6))
        .then_sees("Gap", "+50");
}

#[test]
fn knows_no_gap_while_no_score_was_read() {
    a_player_with_a_record(5_000, &[(level(0), 300)])
        .joins_a_game_without_a_score()
        .enters(level(1))
        .then_sees("Gap", "-");
}

/// A record that died on its first level left none.
#[test]
fn compares_with_a_record_that_left_no_level() {
    a_player_with_a_record(200, &[])
        .starts_a_game()
        .has(900)
        .enters(level(1))
        .then_sees("Gap", "+700");
}

#[test]
fn forgets_the_gap_of_the_level_before_when_there_is_nothing_to_compare() {
    a_player_with_a_record(90_000, &[(level(0), 100), (level(44), 300)])
        .starts_a_game()
        .has(150)
        .enters(level(43))
        .then_sees("Gap", "+50")
        .enters(level(44))
        .then_sees("Gap", "-");
}
