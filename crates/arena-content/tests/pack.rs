//! Content validation: what a malformed pack must be told, and when.
//!
//! `ContentPack::try_new` is a gatekeeper. Everything downstream — a crate that
//! forbids panicking, indexing and unwrapping — depends on nothing malformed
//! getting past it, so these tests are as much about the *messages* as the
//! rejections. An error that does not name the id to fix is not much better than
//! no error at all.

use nexus_arena::formulas::ConfigurableFormulas;
use nexus_arena::item::{ItemDef, ItemPassive};
use nexus_arena::Stats;
use nexus_arena_content::{
    check_pricing, check_recipe_cycles, check_stat_monotonicity, ContentError, ContentPack,
};

fn item(id: &str, cost: i32, components: Vec<String>, stats: Stats) -> ItemDef {
    ItemDef {
        id: id.into(),
        name: id.into(),
        total_cost: cost,
        components,
        stats,
        passive: ItemPassive::None,
        allow_stat_downgrade: false,
    }
}

/// The shipped pack must load. If this fails, `cargo run` is broken for everyone.
#[test]
#[ignore = "Phase 2: implement load_embedded"]
fn the_embedded_pack_loads_and_validates() {
    let pack = nexus_arena_content::load_embedded().expect("the shipped pack must be valid");
    assert!(pack.heroes().len() >= 4, "the pack ships four heroes");
    assert!(pack.items().len() >= 12, "the pack ships a two-tier item tree");
    assert_ne!(pack.content_hash(), 0, "a validated pack must be fingerprinted");
}

/// A recursive descent over a cyclic tree is exactly the input that overflows the
/// stack — turning a content typo into a process abort, in a crate that bans
/// panicking. Detection must be iterative.
#[test]
#[ignore = "Phase 2: implement check_recipe_cycles"]
fn a_cyclic_build_tree_is_rejected_by_name() {
    let items = vec![
        item("alpha", 100, vec!["beta".into()], Stats::ZERO),
        item("beta", 100, vec!["alpha".into()], Stats::ZERO),
    ];
    let error = check_recipe_cycles(&items).expect_err("a cycle must be caught");
    assert!(matches!(error, ContentError::CyclicRecipe { .. }), "got {error:?}");
    let rendered = error.to_string();
    assert!(
        rendered.contains("alpha") || rendered.contains("beta"),
        "the message must name a participating item: {rendered}"
    );
}

#[test]
#[ignore = "Phase 2: implement check_recipe_cycles"]
fn an_item_that_builds_from_itself_is_rejected() {
    let items = vec![item("ouroboros", 100, vec!["ouroboros".into()], Stats::ZERO)];
    assert!(check_recipe_cycles(&items).is_err());
}

#[test]
#[ignore = "Phase 2: implement check_recipe_cycles"]
fn an_acyclic_tree_passes() {
    let items = vec![
        item("part", 100, vec![], Stats::ZERO),
        item("built", 300, vec!["part".into(), "part".into()], Stats::ZERO),
    ];
    assert!(check_recipe_cycles(&items).is_ok());
}

/// Buy the parts, combine, sell. With a refund below 100% this is only profitable
/// when the completed item costs less than its components, so rejecting that
/// closes the loop.
#[test]
#[ignore = "Phase 2: implement check_pricing"]
fn a_recipe_cheaper_than_its_parts_is_rejected() {
    let items = vec![
        item("part", 500, vec![], Stats::ZERO),
        item("bargain", 400, vec!["part".into(), "part".into()], Stats::ZERO),
    ];
    let error = check_pricing(&items, 600).expect_err("arbitrage must be caught");
    assert!(matches!(error, ContentError::ArbitrageRecipe { .. }), "got {error:?}");
    assert!(error.to_string().contains("bargain"));
}

#[test]
#[ignore = "Phase 2: implement check_pricing"]
fn a_full_refund_rate_is_rejected() {
    let error = check_pricing(&[], 1_000).expect_err("a 100% refund makes selling free");
    assert!(matches!(error, ContentError::ArbitrageRefund { value: 1_000 }), "got {error:?}");
}

/// A completed item weaker than its parts is nearly always a typo.
#[test]
#[ignore = "Phase 2: implement check_stat_monotonicity"]
fn a_stat_downgrade_is_rejected_by_default() {
    let items = vec![
        item("part", 100, vec![], Stats { attack_damage: 20, ..Stats::ZERO }),
        item(
            "worse",
            500,
            vec!["part".into(), "part".into()],
            Stats { attack_damage: 30, ..Stats::ZERO },
        ),
    ];
    let error = check_stat_monotonicity(&items).expect_err("a downgrade must be caught");
    assert!(matches!(error, ContentError::StatDowngrade { .. }), "got {error:?}");
    let rendered = error.to_string();
    assert!(rendered.contains("worse"), "{rendered}");
    assert!(
        rendered.contains("allow_stat_downgrade"),
        "the message must say how to opt out: {rendered}"
    );
}

/// Trading raw stats for a strong passive is a legitimate design. The check is a
/// default, not a law — but opting out has to be written down, where a reviewer
/// sees it.
#[test]
#[ignore = "Phase 2: implement check_stat_monotonicity"]
fn an_explicit_opt_out_permits_a_deliberate_trade() {
    let items = vec![
        item("part", 100, vec![], Stats { attack_damage: 20, ..Stats::ZERO }),
        ItemDef {
            allow_stat_downgrade: true,
            ..item(
                "traded",
                500,
                vec!["part".into(), "part".into()],
                Stats { attack_damage: 30, ..Stats::ZERO },
            )
        },
    ];
    assert!(check_stat_monotonicity(&items).is_ok());
}

/// Hashing the parsed structure rather than the file text is what makes a replay
/// portable. Reordering two items changes the bytes and changes nothing else —
/// as does a CRLF checkout, or an added comment.
#[test]
#[ignore = "Phase 2: implement ContentPack::try_new and fingerprint"]
fn writing_items_in_a_different_order_does_not_change_the_fingerprint() {
    let pack = nexus_arena_content::load_embedded().expect("valid");
    let formulas = ConfigurableFormulas::default();

    let ascending =
        vec![item("aaa", 100, vec![], Stats::ZERO), item("bbb", 100, vec![], Stats::ZERO)];
    let mut descending = ascending.clone();
    descending.reverse();

    let a = ContentPack::try_new(pack.heroes().to_vec(), ascending, pack.rules().clone(), formulas)
        .expect("valid");
    let b =
        ContentPack::try_new(pack.heroes().to_vec(), descending, pack.rules().clone(), formulas)
            .expect("valid");

    assert_eq!(
        a.content_hash(),
        b.content_hash(),
        "the fingerprint must track behaviour, not the order lines were written in"
    );
}

/// Saturating arithmetic downstream stops a modded pack from overflowing, but it
/// turns absurd input into quietly wrong output. The author needs to hear about it
/// at load time, not at tick 300.
#[test]
#[ignore = "Phase 2: implement ContentPack::try_new range checks"]
fn out_of_range_numbers_are_rejected_with_the_field_named() {
    let pack = nexus_arena_content::load_embedded().expect("valid");
    let mut heroes = pack.heroes().to_vec();
    if let Some(hero) = heroes.first_mut() {
        hero.base_stats.attack_damage = nexus_arena::stats::limits::MAX_ATTACK_DAMAGE + 1;
    }

    let error =
        ContentPack::try_new(heroes, pack.items().to_vec(), pack.rules().clone(), *pack.formulas())
            .expect_err("out-of-range stats must be rejected");

    assert!(matches!(error, ContentError::OutOfRange { .. }), "got {error:?}");
}

#[test]
#[ignore = "Phase 2: implement ContentPack::try_new"]
fn a_pack_with_no_heroes_is_rejected() {
    let pack = nexus_arena_content::load_embedded().expect("valid");
    let error = ContentPack::try_new(
        Vec::new(),
        pack.items().to_vec(),
        pack.rules().clone(),
        *pack.formulas(),
    )
    .expect_err("a match needs at least one hero");
    assert!(matches!(error, ContentError::NoHeroes), "got {error:?}");
}
