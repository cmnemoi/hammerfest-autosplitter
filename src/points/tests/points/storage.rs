use hammerfest_core::{Level, World};
use hammerfest_points::{Kept, PointsByLevel, Record, Stored};

use crate::player::{a_player, a_player_for_points, dimension, level};
use crate::random::Random;

fn a_record(total: i64, totals_on_leaving: &[(Level, i64)]) -> Option<Record> {
    Some(Record {
        total,
        totals_on_leaving: totals_on_leaving.iter().copied().collect(),
    })
}

/// A splits file with these two texts.
fn a_file(record: &str, bests: &str) -> Stored {
    Stored {
        record: Some(record.to_string()),
        bests: Some(bests.to_string()),
    }
}

fn written_then_read(kept: &Kept) -> Kept {
    Kept::read(&kept.written())
}

/// @spec points.store::an-empty-file
#[test]
fn reads_nothing_in_a_file_that_never_held_anything() {
    assert_eq!(Kept::read(&Stored::default()), Kept::default());
    assert_eq!(Kept::read(&a_file("", "")), Kept::default());
}

#[test]
fn writes_no_record_when_there_is_none() {
    assert_eq!(Kept::default().written().record, None);
}

/// @spec points.store::there-and-back
#[test]
fn reads_what_it_wrote() {
    let kept = Kept {
        record: a_record(80_000, &[(level(0), 1_200), (dimension(34), 3_400)]),
        bests: PointsByLevel::from_iter([(level(0), 1_500), (level(1), 0)]),
        ..Kept::default()
    };

    assert_eq!(written_then_read(&kept), kept);
}

#[test]
fn finds_the_record_and_the_bests_again() {
    a_player_for_points()
        .starts_a_game()
        .has(1_000)
        .enters(level(1))
        .has(3_000)
        .enters(level(2))
        .dies_for_good()
        .opens_livesplit_again()
        .then_the_record_is(3_000)
        .then_the_record_left(level(1), Some(3_000))
        .then_the_best_of(level(1), Some(2_000))
        .starts_a_game()
        .enters(level(1))
        .then_sees("Level best", "2 000");
}

/// The texts stay in the splits files of the players: they must not change
/// without a new version.
#[test]
fn writes_a_text_a_player_can_read() {
    let kept = Kept {
        record: a_record(80_000, &[(level(0), 1_200), (dimension(34), 3_400)]),
        bests: PointsByLevel::from_iter([(level(7), -5)]),
        ..Kept::default()
    };

    assert_eq!(
        kept.written(),
        a_file(
            "v1 total=80000 xml_adventure:0=1200 xml_deepnight:34=3400 end",
            "v1 xml_adventure:7=-5 end"
        )
    );
}

/// @spec points.store::every-level-of-a-long-game
#[test]
fn keeps_every_level_of_a_long_game_in_order() {
    let worlds = [
        World::Adventure,
        World::Deepnight,
        World::Hiko,
        World::Ayame,
        World::Hk,
    ];
    let mut random = Random::new(1);
    let totals: Vec<(Level, i64)> = worlds
        .into_iter()
        .flat_map(|world| (0..=103).rev().map(move |id| Level::new(world, id)))
        .map(|level| (level, random.between(0, 1_000_000)))
        .collect();
    let kept = Kept {
        record: a_record(1_000_000, &totals),
        ..Kept::default()
    };

    let read = written_then_read(&kept).record.expect("no record");

    assert_eq!(read.totals_on_leaving.iter().collect::<Vec<_>>(), totals);
}

/// @spec points.store::big-and-negative-totals
#[test]
fn keeps_big_and_negative_totals() {
    for total in [300_000_000, -250, i64::MAX, i64::MIN] {
        let kept = Kept {
            record: a_record(total, &[(level(0), total)]),
            ..Kept::default()
        };

        assert_eq!(written_then_read(&kept), kept);
    }
}

/// @spec points.store::damaged
#[test]
fn ignores_what_is_damaged_and_keeps_the_rest() {
    for (record, bests, kept) in [
        // A text in the place of a number.
        (
            "v1 total=80000 xml_adventure:0=many xml_adventure:1=1200 end",
            "v1 xml_adventure:0=5 end",
            Kept {
                record: a_record(80_000, &[(level(1), 1_200)]),
                bests: PointsByLevel::from_iter([(level(0), 5)]),
                ..Kept::default()
            },
        ),
        // No total at all, and a level with none.
        (
            "v1 xml_adventure:0=1200 end",
            "v1 xml_adventure:0 xml_adventure:1=7 end",
            Kept {
                bests: PointsByLevel::from_iter([(level(1), 7)]),
                ..Kept::default()
            },
        ),
        // A total that is not one.
        (
            "v1 total=lots xml_adventure:0=1200 end",
            "v1 xml_nowhere:0=3 xml_adventure:x=3 = : := end",
            Kept::default(),
        ),
        // Cut short: the last number may have lost digits.
        (
            "v1 total=80000 xml_adventure:0=1200 xml_adventure:1=34",
            "v1 xml_adventure:0=1200 xml_adv",
            Kept {
                record: a_record(80_000, &[(level(0), 1_200)]),
                bests: PointsByLevel::from_iter([(level(0), 1_200)]),
                ..Kept::default()
            },
        ),
        ("v1 total=80", "v1", Kept::default()),
        // Not ours at all.
        ("hello", "v v0 vv1 \u{0} 🎮", Kept::default()),
    ] {
        assert_eq!(Kept::read(&a_file(record, bests)), kept, "{record}");
    }
}

#[test]
fn never_fails_on_a_text_cut_anywhere() {
    let whole = "v1 total=80000 xml_adventure:0=1200 xml_adventure:1=3400 end";
    for length in 0..whole.len() {
        let kept = Kept::read(&a_file(&whole[..length], &whole[..length]));

        if let Some(record) = kept.record {
            assert_eq!(record.total, 80_000, "cut at {length}");
            for (level, total) in record.totals_on_leaving.iter() {
                assert_eq!(total, [1_200, 3_400][level.id as usize], "cut at {length}");
            }
        }
    }
}

/// @spec points.store::a-later-format
#[test]
fn neither_reads_nor_overwrites_a_later_format() {
    let file = a_file("v2 total=80000 end", "v1 xml_adventure:0=5 end");

    let player = a_player_for_points()
        .who_kept(Kept::read(&file))
        .then_there_is_no_record()
        .starts_a_game()
        .has(90_000)
        .enters(level(1))
        .dies_for_good();

    let written = player.kept().written();
    assert_eq!(written.record, None, "the later record must stay");
    assert_eq!(
        written.bests.as_deref(),
        Some("v1 xml_adventure:0=90000 end")
    );
}

#[test]
fn overwrites_no_bests_of_a_later_format() {
    let file = a_file("v1 total=70000 end", "v12 whatever");

    let written = Kept::read(&file).written();

    assert_eq!(written.record.as_deref(), Some("v1 total=70000 end"));
    assert_eq!(written.bests, None);
}

/// @spec points.store::another-splits-file
#[test]
fn takes_the_record_of_the_file_that_is_open() {
    let first = Kept::read(&a_file("v1 total=70000 end", ""));
    let second = Kept::read(&a_file("v1 total=500 end", ""));

    a_player_for_points()
        .who_kept(first)
        .then_the_record_is(70_000)
        .who_kept(second)
        .then_the_record_is(500);
}

/// @spec points.mode::off-keeps-the-record
#[test]
fn a_race_leaves_what_was_kept() {
    let file = a_file("v1 total=70000 end", "v1 xml_adventure:0=5 end");

    let player = a_player()
        .who_kept(Kept::read(&file))
        .starts_a_game()
        .has(90_000)
        .enters(level(1))
        .dies_for_good()
        .then_nothing_was_saved();

    assert_eq!(player.kept().written(), file);
}
