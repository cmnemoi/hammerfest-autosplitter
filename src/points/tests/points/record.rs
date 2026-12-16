use hammerfest_points::{Kept, PointsByLevel, Record};

use crate::player::{a_player, a_player_for_points, level, Player};

/// One second without a reading.
const ONE_SECOND: usize = 120;

fn a_record_at(total: i64) -> Kept {
    Kept {
        record: Some(Record {
            total,
            totals_on_leaving: PointsByLevel::from_iter([(level(0), 1_000), (level(1), total)]),
        }),
        ..Kept::default()
    }
}

/// A game from level 0 that goes through level 10 and dies with a total.
fn plays_until_a_game_over_at(player: Player, total: i64) -> Player {
    player
        .starts_a_game()
        .enters(level(10))
        .has(total)
        .enters(level(11))
        .dies_for_good()
}

// -- which game is judged ----------------------------------------------------

/// @spec points.count::the-menus
#[test]
fn judges_nothing_before_the_first_game() {
    a_player_for_points()
        .waits_in_the_menus()
        .then_there_is_no_record()
        .then_nothing_was_saved();
}

/// @spec points.count::a-game-over
#[test]
fn a_game_over_can_make_a_record() {
    let player = a_player_for_points().who_kept(a_record_at(70_000));

    plays_until_a_game_over_at(player, 80_000).then_the_record_is(80_000);
}

#[test]
fn saves_a_record_once() {
    a_player_for_points()
        .starts_a_game()
        .has(80_000)
        .dies_for_good()
        .plays_for(50)
        .then_it_was_saved(1);
}

/// @spec points.count::the-elevator
#[test]
fn the_elevator_can_make_a_record() {
    a_player_for_points()
        .who_kept(a_record_at(70_000))
        .starts_a_game()
        .enters(level(103))
        .has(80_000)
        .takes_the_elevator()
        .then_the_record_is(80_000)
        .then_the_record_left(level(103), Some(80_000));
}

/// @spec points.count::one-after-the-other
#[test]
fn keeps_the_best_of_several_games() {
    let mut player = a_player_for_points();
    for total in [10_000, 30_000, 20_000] {
        player = plays_until_a_game_over_at(player, total);
    }
    player.then_the_record_is(30_000);
}

/// @spec points.count::points-in-the-last-frame
#[test]
fn counts_the_points_read_with_the_game_over() {
    a_player_for_points()
        .starts_a_game()
        .has(1_000)
        .game_says(|state| {
            state.score = Some(1_500);
            state.game_over = true;
        })
        .then_the_record_is(1_500)
        .then_sees("Score", "1 500");
}

/// @spec points.count::a-game-left
#[test]
fn a_game_left_in_the_middle_makes_no_record() {
    a_player_for_points()
        .who_kept(a_record_at(70_000))
        .starts_a_game()
        .has(80_000)
        .waits_without_a_game(3 * ONE_SECOND)
        .starts_a_game()
        .then_the_record_is(70_000);
}

/// @spec points.count::the-game-is-lost-for-a-moment
#[test]
fn judges_once_a_game_that_was_lost_for_a_moment() {
    a_player_for_points()
        .starts_a_game()
        .has(5_000)
        .enters(level(1))
        .loses_sight_of_the_game_for(ONE_SECOND)
        .has(6_000)
        .enters(level(2))
        .dies_for_good()
        .then_the_record_is(6_000)
        .then_the_record_left(level(0), Some(5_000))
        .then_the_record_left(level(1), Some(6_000));
}

/// @spec points.count::judged-once
#[test]
fn judges_once_a_game_that_ends_at_the_elevator_then_at_the_game_over() {
    a_player_for_points()
        .starts_a_game()
        .has(5_000)
        .takes_the_elevator()
        .forgets_the_saves()
        .plays_for(50)
        .has(9_000)
        .dies_for_good()
        .then_the_record_is(5_000)
        .then_nothing_was_saved();
}

/// @spec points.count::closed-after-the-elevator
#[test]
fn judges_a_game_closed_after_the_elevator() {
    a_player_for_points()
        .starts_a_game()
        .has(5_000)
        .takes_the_elevator()
        .waits_without_a_game(3 * ONE_SECOND)
        .then_the_record_is(5_000);
}

/// @spec points.count::a-new-game-unseen
#[test]
fn gives_nothing_of_an_unseen_end_to_the_next_game() {
    a_player_for_points()
        .starts_a_game()
        .has(90_000)
        .enters(level(10))
        .joins_a_game_in(level(0), 0)
        .has(200)
        .dies_for_good()
        .then_the_record_is(200)
        .then_the_record_left(level(0), None);
}

/// @spec points.count::found-in-the-middle
#[test]
fn judges_a_game_found_in_the_middle() {
    a_player_for_points()
        .joins_a_game_in(level(12), 60_000)
        .has(80_000)
        .enters(level(13))
        .dies_for_good()
        .then_the_record_is(80_000)
        .then_the_record_left(level(11), None)
        .then_the_record_left(level(12), Some(80_000));
}

#[test]
fn a_race_makes_no_record() {
    plays_until_a_game_over_at(a_player(), 80_000).then_there_is_no_record();
}

// -- which game wins ---------------------------------------------------------

/// @spec points.record::the-first-game
#[test]
fn the_first_game_is_the_record() {
    plays_until_a_game_over_at(a_player_for_points(), 12_000)
        .then_the_record_is(12_000)
        .then_the_record_left(level(0), Some(0))
        .then_the_record_left(level(10), Some(12_000))
        .then_the_record_left(level(11), None);
}

/// @spec points.record::a-game-without-a-point
#[test]
fn a_game_without_a_point_is_no_record() {
    plays_until_a_game_over_at(a_player_for_points(), 0).then_there_is_no_record();
}

/// @spec points.record::a-better-game
#[test]
fn a_better_game_replaces_the_record() {
    let player = a_player_for_points().who_kept(a_record_at(70_000));

    plays_until_a_game_over_at(player, 70_005).then_the_record_is(70_005);
}

/// @spec points.record::the-same-total
#[test]
fn the_latest_of_two_equal_games_is_the_record() {
    let player = a_player_for_points().who_kept(a_record_at(70_000));

    plays_until_a_game_over_at(player, 70_000)
        .then_the_record_is(70_000)
        .then_the_record_left(level(1), None)
        .then_the_record_left(level(10), Some(70_000));
}

/// @spec points.record::just-below
#[test]
fn a_game_just_below_leaves_the_record() {
    let player = a_player_for_points().who_kept(a_record_at(70_000));

    plays_until_a_game_over_at(player, 69_995)
        .then_the_record_is(70_000)
        .then_the_record_left(level(1), Some(70_000));
}

/// @spec points.record::never-a-mix
#[test]
fn a_record_never_mixes_two_games() {
    let player = a_player_for_points().who_kept(a_record_at(70_000));

    plays_until_a_game_over_at(player, 80_000)
        .then_the_record_left(level(0), Some(0))
        .then_the_record_left(level(1), None);
}

/// @spec points.record::never-a-score
#[test]
fn does_not_judge_a_game_whose_score_was_never_read() {
    a_player_for_points()
        .who_kept(a_record_at(-50))
        .joins_a_game_without_a_score()
        .enters(level(1))
        .dies_for_good()
        .then_the_record_is(-50)
        .then_nothing_was_saved();
}

/// @spec points.record::further-but-poorer
#[test]
fn a_game_that_goes_further_with_fewer_points_is_no_record() {
    a_player_for_points()
        .who_kept(a_record_at(70_000))
        .starts_a_game()
        .has(40_000)
        .enters(level(80))
        .dies_for_good()
        .then_the_record_is(70_000);
}

/// @spec points.record::a-peak-is-not-a-total
#[test]
fn a_peak_spent_before_the_end_is_no_record() {
    a_player_for_points()
        .who_kept(a_record_at(70_000))
        .starts_a_game()
        .has(90_000)
        .has(60_000)
        .dies_for_good()
        .then_the_record_is(70_000);
}

#[test]
fn keeps_the_last_total_of_a_level_left_twice() {
    a_player_for_points()
        .starts_a_game()
        .enters(level(5))
        .has(100)
        .enters(level(6))
        .enters(level(5))
        .has(300)
        .enters(level(6))
        .dies_for_good()
        .then_the_record_left(level(5), Some(300));
}
