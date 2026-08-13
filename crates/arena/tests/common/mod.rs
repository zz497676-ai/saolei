//! Shared fixtures for the integration tests.
//!
//! Integration tests are separate crates, so this module is `include!`d rather
//! than imported. Each test file declares `mod common;`.

#![allow(dead_code, clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use std::sync::Arc;

use nexus_arena::formulas::{ConfigurableFormulas, Formulas};
use nexus_arena::geometry::{Bounds, Lane, Vec2};
use nexus_arena::hero::HeroDef;
use nexus_arena::item::ItemDef;
use nexus_arena::rules::{
    seconds, BotTuning, Escalation, MinionDef, RuleSet, StructureDef, TICK_MS,
};
use nexus_arena::sim::{Content, Simulation};
use nexus_arena::stats::{Growth, Stats};
use nexus_arena::unit::Team;

/// A minimal but complete ruleset: one lane, one tower and nexus per side.
///
/// Deliberately smaller and faster than the shipped pack so a headless match
/// resolves in a few thousand ticks rather than tens of thousands.
pub fn test_rules() -> RuleSet {
    RuleSet {
        bounds: Bounds::tiles(96, 32),
        lane: Lane::new(vec![Vec2::tiles(8, 6), Vec2::tiles(48, 16), Vec2::tiles(88, 26)])
            .expect("three waypoints"),
        blue_fountain: Vec2::tiles(5, 4),
        red_fountain: Vec2::tiles(91, 28),
        blue_tower: tower(Vec2::tiles(26, 11)),
        red_tower: tower(Vec2::tiles(70, 21)),
        blue_nexus: nexus(Vec2::tiles(8, 6)),
        red_nexus: nexus(Vec2::tiles(88, 26)),
        wave: vec![MinionDef {
            id: "melee".into(),
            stats: Stats {
                max_hp: 460,
                attack_damage: 26,
                armor: 8,
                move_speed: 128_000,
                attack_range: 900_000,
                ..Stats::ZERO
            },
            attack_interval: 20,
            projectile_speed: 0,
            radius: 260_000,
            gold: 32,
            experience: 30,
            count: 3,
        }],
        first_wave_at: seconds(10),
        wave_interval: seconds(30),
        jungle: Vec::new(),
        starting_gold: 600,
        gold_per_tick_milli: 120,
        sell_refund_permille: 600,
        assist_share_permille: 500,
        experience_radius: 9_000_000,
        respawn_base: seconds(8),
        respawn_per_level: seconds(2),
        escalation: Escalation {
            minion_growth_permille_per_wave: 28,
            super_minion_after: Some(seconds(600)),
            super_minion_bonus: Stats { max_hp: 900, attack_damage: 55, ..Stats::ZERO },
            tower_regen_stops_after: Some(seconds(600)),
            nexus_decay_after: None,
            nexus_decay_per_tick: 0,
        },
        bot: BotTuning {
            reaction_ticks: 4,
            aim_error_permille: 45,
            retreat_hp_permille: 280,
            safe_recall_idle_ticks: seconds(3),
            min_state_ticks: 12,
        },
        max_ticks: seconds(1200),
    }
}

fn tower(position: Vec2) -> StructureDef {
    StructureDef {
        position,
        stats: Stats {
            max_hp: 3_200,
            attack_damage: 175,
            armor: 60,
            magic_resist: 60,
            attack_range: 6_400_000,
            ..Stats::ZERO
        },
        attack_interval: 22,
        regen_milli_per_tick: 2_400,
        regen_delay: 160,
        radius: 900_000,
    }
}

fn nexus(position: Vec2) -> StructureDef {
    StructureDef {
        position,
        stats: Stats {
            max_hp: 4_800,
            attack_damage: 140,
            armor: 45,
            magic_resist: 45,
            attack_range: 5_600_000,
            ..Stats::ZERO
        },
        attack_interval: 26,
        regen_milli_per_tick: 1_600,
        regen_delay: 200,
        radius: 1_300_000,
    }
}

/// Two plain heroes and two items, enough to exercise the systems.
pub fn test_content() -> Content {
    Content {
        heroes: vec![test_hero("alpha"), test_hero("beta")],
        items: vec![
            ItemDef {
                id: "dagger".into(),
                name: "Dagger".into(),
                total_cost: 350,
                components: Vec::new(),
                stats: Stats { attack_damage: 15, ..Stats::ZERO },
                passive: nexus_arena::item::ItemPassive::None,
                allow_stat_downgrade: false,
            },
            ItemDef {
                id: "twin_blades".into(),
                name: "Twin Blades".into(),
                total_cost: 1_100,
                // Two of the same component: the multiset case.
                components: vec!["dagger".into(), "dagger".into()],
                stats: Stats { attack_damage: 40, ..Stats::ZERO },
                passive: nexus_arena::item::ItemPassive::None,
                allow_stat_downgrade: false,
            },
        ],
        content_hash: 0xC0FFEE,
    }
}

pub fn test_hero(id: &str) -> HeroDef {
    HeroDef {
        id: id.to_owned(),
        name: id.to_owned(),
        role: "fighter".into(),
        base_stats: Stats {
            max_hp: 700,
            max_mana: 300,
            hp_regen_milli_per_tick: 900,
            mana_regen_milli_per_tick: 600,
            attack_damage: 65,
            armor: 30,
            magic_resist: 26,
            move_speed: 182_000,
            attack_range: 1_600_000,
            crit_bonus_permille: 750,
            ..Stats::ZERO
        },
        growth: Growth {
            max_hp: 100,
            attack_damage: 6,
            armor: 4,
            magic_resist: 3,
            ..Growth::default()
        },
        base_attack_interval: 18,
        attack_projectile_speed: 0,
        radius: 320_000,
        vision_range: 8_500_000,
        skills: Vec::new(),
        recommended_build: vec!["dagger".into(), "twin_blades".into()],
    }
}

pub fn formulas() -> Arc<dyn Formulas> {
    Arc::new(ConfigurableFormulas { model_id: 0xF0, ..ConfigurableFormulas::default() })
}

/// A ready-to-step simulation.
pub fn simulation(seed: u64) -> Simulation {
    Simulation::new(test_rules(), test_content(), formulas(), seed, "alpha", "beta")
        .expect("fixture content is well formed")
}

/// The fingerprint the fixtures produce.
pub fn fingerprint() -> nexus_arena::SimFingerprint {
    nexus_arena::SimFingerprint::new(0xC0FFEE, 0xF0, TICK_MS)
}

pub const BLUE: Team = Team::Blue;
pub const RED: Team = Team::Red;
