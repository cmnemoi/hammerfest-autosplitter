use hammerfest_core::{EndSequence, Policy, State, TimerState};
use hammerfest_points::{Kept, Mode, Order, Session};

use crate::player::{a_player, a_player_for_points, level};

/// @spec points.mode::never-set
#[test]
fn shows_no_points_until_the_player_asks() {
    a_player().starts_a_game().has(1_200).then_sees_no_points();
}

/// @spec points.mode::on
#[test]
fn shows_the_score_of_a_game_played_for_points() {
    a_player_for_points()
        .starts_a_game()
        .has(1_200)
        .then_sees("Score", "1 200");
}

/// @spec points.level::thousands-are-spaced
#[test]
fn groups_the_digits_by_three() {
    for (total, text) in [
        (999, "999"),
        (1_000, "1 000"),
        (999_995, "999 995"),
        (1_234_567, "1 234 567"),
        (-250, "−250"),
        (-123_456, "−123 456"),
    ] {
        a_player_for_points()
            .joins_a_game_in(level(0), total)
            .then_sees("Score", text);
    }
}

/// The font of the layout reads a number to the end only when no space can
/// break it.
///
/// @spec points.shown::a-number-is-never-broken
#[test]
fn keeps_the_digits_of_a_number_together() {
    a_player_for_points()
        .starts_a_game()
        .has(1_234_567)
        .then_is_sent("Level points", "1\u{a0}234\u{a0}567");
}

/// @spec points.shown::the-score-is-marked
#[test]
fn marks_the_score_for_the_font_to_show_it_large() {
    a_player_for_points()
        .waits_in_the_menus()
        .joins_a_game_without_a_score()
        .then_is_sent("Score", "\u{2060}-")
        .has(1_200)
        .then_is_sent("Score", "\u{2060}1\u{a0}200");
}

#[test]
fn shows_a_dash_while_no_score_was_read() {
    a_player_for_points()
        .waits_in_the_menus()
        .joins_a_game_without_a_score()
        .then_sees("Score", "-");
}

/// @spec points.mode::switched-in-the-middle
#[test]
fn waits_for_the_next_game_to_turn_the_mode_on() {
    a_player()
        .starts_a_game()
        .enters(level(12))
        .turns_the_mode_on()
        .has(5_000)
        .then_sees_no_points()
        .dies_for_good()
        .starts_a_game()
        .then_sees("Score", "0");
}

#[test]
fn waits_for_the_next_game_to_turn_the_mode_off() {
    a_player_for_points()
        .starts_a_game()
        .turns_the_mode_off()
        .has(5_000)
        .then_sees("Score", "5 000")
        .dies_for_good()
        .starts_a_game()
        .has(7_000)
        .then_sees("Score", "5 000");
}

#[test]
fn does_not_take_a_pause_for_another_game() {
    a_player()
        .starts_a_game()
        .turns_the_mode_on()
        .pauses()
        .then_sees_no_points();
}

#[test]
fn does_not_take_the_end_of_a_game_for_another_game() {
    a_player()
        .starts_a_game()
        .turns_the_mode_on()
        .sees_the_game_over()
        .then_sees_no_points();
}

#[test]
fn sees_another_game_start_without_seeing_the_end_of_the_first() {
    a_player()
        .starts_a_game()
        .turns_the_mode_on()
        .joins_a_game_in(level(0), 300)
        .then_sees("Score", "300");
}

#[test]
fn sees_another_game_that_is_already_longer_than_the_first() {
    a_player()
        .starts_a_game()
        .turns_the_mode_on()
        .sees_the_game_over()
        .game_says(|state| {
            state.game_over = false;
            state.duration_ms += 60_000;
        })
        .then_sees("Score", "0");
}

/// @spec points.mode::off-changes-nothing
#[test]
fn leaves_a_race_as_it_was() {
    for game in [
        a_race_to_the_elevator(),
        a_race_that_ends_in_a_game_over(),
        a_race_the_player_leaves(),
    ] {
        for timer in [
            TimerState::NotRunning,
            TimerState::Running,
            TimerState::Ended,
        ] {
            let mut policy = Policy::new();
            let mut session = Session::new(Kept::default());
            for read in &game {
                let actions = policy.tick(timer, *read);
                let turn = session.tick(timer, *read, || Mode::Race);

                assert_eq!(turn.actions, actions);
                let commands: Vec<Order> = actions.commands().iter().map(Order::Timer).collect();
                assert_eq!(turn.orders, commands);
            }
        }
    }
}

fn a_race_to_the_elevator() -> Vec<Option<State>> {
    let mut reads = a_race_through([0, 10, 13, 14]);
    let last = reads.last().copied().flatten().expect("a race with reads");
    let elevator = State {
        end_sequence: EndSequence::from_cycles(EndSequence::FULL_CYCLES),
        ..last
    };
    reads.extend([Some(elevator), Some(elevator)]);
    reads.extend(a_game_over_after(last));
    reads.extend(a_race_through([0, 1]));
    reads
}

fn a_race_that_ends_in_a_game_over() -> Vec<Option<State>> {
    let mut reads = a_race_through([0, 10]);
    let last = reads.last().copied().flatten().expect("a race with reads");
    reads.extend(a_game_over_after(last));
    reads.extend(a_race_through([0, 1]));
    reads
}

fn a_race_the_player_leaves() -> Vec<Option<State>> {
    let mut reads = a_race_through([0, 10]);
    reads.extend([None; 300]);
    reads.extend(a_race_through([0, 1]));
    reads
}

fn a_game_over_after(last: State) -> [Option<State>; 3] {
    let game_over = State {
        game_over: true,
        ..last
    };
    [Some(game_over), None, None]
}

/// Each level is read for ten ticks, with points won all along.
fn a_race_through<const LEVELS: usize>(levels: [i64; LEVELS]) -> Vec<Option<State>> {
    let mut reads = vec![None, None];
    for tick in 0..LEVELS * 10 {
        let played_ms = tick as i64 * 8;
        reads.push(Some(State {
            level: level(levels[tick / 10]),
            chrono_ms: 550 + played_ms,
            frame_timer: 10_000 + played_ms,
            duration_ms: played_ms,
            score: Some(tick as i64 * 100),
            ..State::default()
        }));
    }
    reads
}
