use hammerfest_core::{Command, Level, World};
use hammerfest_points::Order;

use crate::player::{a_player_for_points, dimension, level, Player};
use crate::random::Random;

/// @spec points.level::no-point-won
#[test]
fn shows_zero_for_a_level_crossed_without_a_point() {
    a_player_for_points()
        .starts_a_game()
        .enters(level(1))
        .then_row(0)
        .shows("Level points", "0");
}

/// @spec points.level::one-level
#[test]
fn shows_the_points_won_in_a_level() {
    a_player_for_points()
        .starts_a_game()
        .has(27_500)
        .enters(level(11))
        .has(32_000)
        .enters(level(12))
        .then_row(1)
        .shows("Level points", "4 500")
        .shows("Score", "32 000");
}

#[test]
fn counts_the_level_in_progress() {
    a_player_for_points()
        .starts_a_game()
        .has(1_000)
        .enters(level(1))
        .then_sees("Level points", "0")
        .has(1_250)
        .then_sees("Level points", "250")
        .then_sees("Score", "1 250");
}

/// @spec points.level::a-warp-zone
#[test]
fn leaves_the_levels_of_a_warp_zone_empty() {
    a_player_for_points()
        .starts_a_game()
        .enters(level(42))
        .has(900)
        .enters(level(45))
        .then_sees("Level points", "0")
        .then_row(1)
        .shows("Level points", "900")
        .then_row(2)
        .shows_nothing()
        .then_row(3)
        .shows_nothing();
}

/// @spec points.level::a-dimension-has-its-row
#[test]
fn gives_a_dimension_its_own_row() {
    a_player_for_points()
        .starts_a_game()
        .enters(level(6))
        .has(100)
        .enters(dimension(34))
        .has(350)
        .enters(level(7))
        .has(351)
        .enters(level(8))
        .then_row(1)
        .shows("Level points", "100")
        .then_row(2)
        .shows("Level points", "250")
        .then_row(3)
        .shows("Level points", "1");
}

/// @spec points.level::points-in-the-frame-of-the-crossing
#[test]
fn gives_the_points_won_with_the_crossing_to_the_level_entered() {
    a_player_for_points()
        .starts_a_game()
        .has(1_000)
        .game_says(|state| {
            state.level = level(1);
            state.score = Some(1_500);
        })
        .then_sees("Level points", "500")
        .then_row(0)
        .shows("Level points", "1 000")
        .shows("Score", "1 000");
}

/// @spec points.level::the-last-level
#[test]
fn gives_the_last_level_its_row_at_the_elevator() {
    a_player_for_points()
        .starts_a_game()
        .has(1_000)
        .enters(level(103))
        .game_says(|state| state.score = Some(8_000))
        .takes_the_elevator()
        .then_row(1)
        .shows("Level points", "7 000")
        .shows("Score", "8 000");
}

#[test]
fn counts_the_points_won_in_the_frame_of_the_elevator() {
    a_player_for_points()
        .starts_a_game()
        .game_says_once(|state| state.score = Some(50))
        .takes_the_elevator_with(8_000)
        .then_row(0)
        .shows("Score", "8 000");
}

/// @spec points.level::published-before-the-split
#[test]
fn shows_the_level_left_before_its_split_and_the_level_entered_after() {
    let player = a_player_for_points()
        .starts_a_game()
        .has(700)
        .forgets_the_orders()
        .enters(level(1));

    let orders = &player.livesplit.orders;
    let split = position_of(orders, &Order::Timer(Command::Split));
    let level_left = position_of(orders, &shows("Level points", "700"));
    let level_entered = position_of(orders, &shows("Level points", "0"));
    assert!(level_left < split);
    assert!(split < level_entered);
}

fn shows(name: &'static str, text: &str) -> Order {
    Order::Show(hammerfest_points::Variable {
        name,
        text: text.to_string(),
    })
}

/// The last time LiveSplit received this order.
fn position_of(orders: &[Order], wanted: &Order) -> usize {
    orders
        .iter()
        .rposition(|order| order == wanted)
        .unwrap_or_else(|| panic!("{wanted:?} was not sent"))
}

/// @spec points.level::unknown-at-the-crossing
#[test]
fn uses_the_last_total_read_when_the_crossing_hides_it() {
    a_player_for_points()
        .starts_a_game()
        .has(600)
        .game_says(|state| {
            state.level = level(1);
            state.score = None;
        })
        .then_row(0)
        .shows("Level points", "600")
        .has(700)
        .then_sees("Level points", "100");
}

/// @spec points.level::found-in-the-middle
#[test]
fn does_not_know_the_points_of_a_level_found_in_the_middle() {
    a_player_for_points()
        .waits_in_the_menus()
        .joins_a_game_in(level(12), 27_500)
        .then_sees("Score", "27 500")
        .then_sees("Level points", "-")
        .enters(level(13))
        .has(28_000)
        .then_row(0)
        .shows("Level points", "-")
        .shows("Score", "27 500")
        .then_sees("Level points", "500");
}

#[test]
fn does_not_take_the_level_0_of_a_dimension_for_the_start_of_a_game() {
    a_player_for_points()
        .joins_a_game_in(dimension(0), 27_500)
        .then_sees("Level points", "-");
}

/// @spec points.level::points-are-taken-back
#[test]
fn shows_the_points_a_game_takes_back() {
    a_player_for_points()
        .starts_a_game()
        .has(5_000)
        .enters(level(1))
        .has(3_000)
        .enters(level(2))
        .then_row(1)
        .shows("Level points", "−2 000")
        .shows("Score", "3 000");
}

/// @spec points.level::one-false-zero
#[test]
fn does_not_believe_a_lower_total_read_once() {
    a_player_for_points()
        .starts_a_game()
        .has(5_000)
        .game_says_once(|state| state.score = Some(0))
        .then_sees("Score", "5 000")
        .game_says_once(|state| state.score = Some(5_000))
        .game_says_once(|state| state.score = Some(0))
        .then_sees("Score", "5 000");
}

#[test]
fn believes_a_higher_total_at_once() {
    a_player_for_points()
        .starts_a_game()
        .game_says_once(|state| state.score = Some(5_000))
        .then_sees("Score", "5 000");
}

/// @spec points.level::the-flash-of-the-entrance
#[test]
fn makes_no_row_for_the_entrance_shown_on_the_way_out_of_a_dimension() {
    let player = a_player_for_points()
        .starts_a_game()
        .enters(level(6))
        .enters(dimension(34))
        .has(300)
        .enters(level(6))
        .then_sees("Level points", "300")
        .enters(level(7));

    assert_eq!(player.livesplit.rows.len(), 3);
    player.then_row(2).shows("Level points", "300");
}

/// @spec points.level::the-game-crosses-itself
#[test]
fn gives_level_0_one_row_when_the_game_writes_three_levels_in_a_frame() {
    let player = a_player_for_points()
        .starts_a_game()
        .has(40)
        .game_says_once(|state| state.level = level(1))
        .game_says_once(|state| state.level = level(0))
        .enters(level(10));

    assert_eq!(player.livesplit.rows.len(), 1);
    player.then_row(0).shows("Level points", "40");
}

/// @spec points.level::sent-back
#[test]
fn goes_on_with_the_same_row_when_a_game_sends_the_player_back() {
    let player = a_player_for_points()
        .starts_a_game()
        .enters(level(10))
        .has(100)
        .enters(level(5))
        .has(150)
        .then_sees("Level points", "150")
        .enters(level(6));

    assert_eq!(player.livesplit.rows.len(), 2);
    player.then_row(1).shows("Level points", "150");
}

/// @spec points.level::the-sum-is-the-total
#[test]
fn never_loses_nor_doubles_a_point() {
    for seed in 0..300 {
        let mut random = Random::new(seed);
        let mut player = a_player_for_points().starts_a_game();
        let mut here = level(0);
        let mut last_adventure_level = 0;
        let mut total = 0;
        for _ in 0..40 {
            total += random.between(-500, 5_000);
            here = somewhere_after(here, last_adventure_level, &mut random);
            if here.world == World::Adventure {
                last_adventure_level = here.id;
            }
            player = player.plays_something(here, total, &mut random);
        }
        let player = player.has(total).enters(here);

        let on_the_rows: i64 = player
            .livesplit
            .rows
            .iter()
            .filter_map(|row| row.get("Level points"))
            .map(|text| points_in(text))
            .sum();
        let in_progress = points_in(&player.livesplit.variables["Level points"]);
        assert_eq!(on_the_rows + in_progress, total, "seed {seed}");
    }
}

impl Player {
    /// Points, a crossing, both at once, or a score that hides.
    fn plays_something(self, here: Level, total: i64, random: &mut Random) -> Self {
        match random.between(0, 3) {
            0 => self.has(total).enters(here),
            1 => self.enters(here).has(total),
            2 => self.game_says(|state| {
                state.level = here;
                state.score = Some(total);
            }),
            _ => self.game_says(|state| {
                state.level = here;
                state.score = None;
            }),
        }
    }
}

/// The same level, a later one, or a dimension. The way out of a dimension
/// always leads past the level that opened it.
fn somewhere_after(here: Level, last_adventure_level: i64, random: &mut Random) -> Level {
    match (here.world, random.between(0, 5)) {
        (_, 0) => here,
        (World::Adventure, 1) => dimension(1_000 - last_adventure_level),
        (_, steps) => level(last_adventure_level + steps),
    }
}

fn points_in(text: &str) -> i64 {
    text.replace('\u{a0}', "")
        .replace('−', "-")
        .parse()
        .expect("points")
}
