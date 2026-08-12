//! Temporary effects, and the stacking rules that keep them bounded.
//!
//! ## Why a stacking policy is mandatory
//!
//! Pushing every incoming buff onto a list has two failure modes, and both show
//! up quickly in real play. The list grows without bound as long as an effect
//! keeps landing; and if stat aggregation multiplies each entry, ten applications
//! of a 30% slow drive a hero's movement speed to essentially zero — a permanent
//! root from a skill that was meant to be a brief inconvenience.
//!
//! So the write phase never appends blindly. It looks the buff up by [`BuffId`]
//! and merges according to [`StackPolicy`]. Stats then contribute **once per
//! buff**, scaled by stack count, additively.
//!
//! ## Hard crowd control interrupts channels immediately
//!
//! A stun that lands during the write phase must clear the target's
//! [`ChannelState`] in that same phase. Deferring it to the next tick's read
//! phase would let a recall or an ultimate complete after the stun landed —
//! a 50 ms window at 20 Hz, which is exactly the window players notice.

use serde::{Deserialize, Serialize};

use crate::geometry::Tick;
use crate::stats::Stats;

/// Identifies a buff for stacking purposes. Two buffs with the same id are the
/// same effect and must merge rather than coexist.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct BuffId(pub String);

/// What happens when a buff lands on a unit that already has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "policy")]
pub enum StackPolicy {
    /// Reset the duration; keep one instance. The common case for slows and DoTs.
    Refresh,
    /// Add a stack up to `max`, refreshing the duration. Stats scale linearly
    /// with stack count — never multiplicatively.
    Stack { max: u8 },
    /// Keep whichever instance has the larger magnitude; drop the other.
    KeepStrongest,
    /// First application wins; later ones are discarded until it expires.
    Ignore,
}

/// The category of an effect, which decides what it prevents.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuffKind {
    /// Pure stat modification.
    Stat,
    /// Movement speed reduction. Still allows acting.
    Slow,
    /// Cannot move, act or cast.
    Stun,
    /// Cannot cast; may still move and auto-attack.
    Silence,
    /// Cannot move; may still act.
    Root,
    /// Damage over time, applied on a fixed interval.
    DamageOverTime,
    /// Healing over time.
    HealOverTime,
}

impl BuffKind {
    /// Does this effect interrupt a channel and stop a unit from acting?
    #[must_use]
    pub const fn is_hard_cc(self) -> bool {
        matches!(self, Self::Stun | Self::Silence | Self::Root)
    }

    /// Does this effect stop movement?
    #[must_use]
    pub const fn blocks_movement(self) -> bool {
        matches!(self, Self::Stun | Self::Root)
    }

    /// Does this effect stop casting?
    #[must_use]
    pub const fn blocks_casting(self) -> bool {
        matches!(self, Self::Stun | Self::Silence)
    }
}

/// A live effect on a unit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Buff {
    pub id: BuffId,
    pub kind: BuffKind,
    pub policy: StackPolicy,
    /// Stat delta contributed by **one** stack.
    pub modifier: Stats,
    /// Damage or healing per interval, for the over-time kinds.
    pub tick_amount: i32,
    /// Ticks between over-time applications; 0 disables them.
    pub tick_interval: Tick,
    pub next_tick_at: Tick,
    pub expires_at: Tick,
    pub stacks: u8,
    /// Who applied it, so damage-over-time kills attribute correctly.
    pub source: crate::unit::UnitId,
}

impl Buff {
    #[must_use]
    pub const fn is_hard_cc(&self) -> bool {
        self.kind.is_hard_cc()
    }

    /// Total stat contribution: one stack's modifier, applied `stacks` times.
    ///
    /// Additive by construction. This is the function that makes "ten slows do
    /// not equal a root" true.
    ///
    /// TODO(Phase 2): implement by folding [`Stats::add`] `stacks` times, or by
    /// multiplying each field with saturation. Zero stacks contributes nothing.
    #[must_use]
    pub fn total_modifier(&self) -> Stats {
        todo!("Phase 2: modifier scaled linearly by stack count")
    }
}

/// Merges an incoming buff into a unit's buff list according to its policy.
///
/// The single entry point for adding a buff. The write phase calls this and
/// nothing else; there is deliberately no `buffs.push` anywhere in the crate.
///
/// TODO(Phase 2): implement.
/// - No existing buff with this id: insert it.
/// - [`StackPolicy::Refresh`]: overwrite duration and modifier, keep one entry.
/// - [`StackPolicy::Stack`]: `stacks = (stacks + 1).min(max)`, refresh duration.
/// - [`StackPolicy::KeepStrongest`]: keep the entry whose `tick_amount` and
///   modifier magnitude are larger; refresh its duration if the incoming one wins.
/// - [`StackPolicy::Ignore`]: leave the existing entry untouched.
///
/// The list must never grow beyond one entry per distinct id.
pub fn merge_buff(buffs: &mut Vec<Buff>, incoming: Buff) {
    let _ = (buffs, incoming);
    todo!("Phase 2: policy-driven buff merge; never a blind push")
}

/// Drops buffs whose `expires_at` has passed.
///
/// TODO(Phase 2): implement with `retain`, which preserves order — buff order
/// feeds stat aggregation and must stay deterministic.
pub fn expire_buffs(buffs: &mut Vec<Buff>, now: Tick) {
    let _ = (buffs, now);
    todo!("Phase 2: retain un-expired buffs, preserving order")
}

/// Whether a unit is mid-cast, and what it is casting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "channel")]
pub enum ChannelState {
    #[default]
    None,
    /// Returning to the fountain. Interrupted by any damage or hard CC.
    Recalling { completes_at: Tick },
    /// Casting a channelled skill.
    Channelling { slot: u8, completes_at: Tick },
}

impl ChannelState {
    #[must_use]
    pub const fn is_active(self) -> bool {
        !matches!(self, Self::None)
    }

    #[must_use]
    pub const fn completes_at(self) -> Option<Tick> {
        match self {
            Self::None => None,
            Self::Recalling { completes_at } | Self::Channelling { completes_at, .. } => {
                Some(completes_at)
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use crate::unit::UnitId;

    #[test]
    fn hard_cc_is_stun_silence_and_root() {
        assert!(BuffKind::Stun.is_hard_cc());
        assert!(BuffKind::Silence.is_hard_cc());
        assert!(BuffKind::Root.is_hard_cc());
        assert!(!BuffKind::Slow.is_hard_cc());
        assert!(!BuffKind::Stat.is_hard_cc());
        assert!(!BuffKind::DamageOverTime.is_hard_cc());
    }

    #[test]
    fn silence_blocks_casting_but_not_movement() {
        assert!(BuffKind::Silence.blocks_casting());
        assert!(!BuffKind::Silence.blocks_movement());
    }

    #[test]
    fn root_blocks_movement_but_not_casting() {
        assert!(BuffKind::Root.blocks_movement());
        assert!(!BuffKind::Root.blocks_casting());
    }

    #[test]
    fn a_channel_knows_when_it_finishes() {
        assert!(!ChannelState::None.is_active());
        assert_eq!(ChannelState::None.completes_at(), None);
        assert_eq!(ChannelState::Recalling { completes_at: 90 }.completes_at(), Some(90));
        assert_eq!(
            ChannelState::Channelling { slot: 2, completes_at: 40 }.completes_at(),
            Some(40)
        );
    }

    /// The regression this module exists for. Ten applications of one slow must
    /// leave one entry, not ten, and must not compound.
    #[test]
    #[ignore = "Phase 2: implement merge_buff"]
    fn repeated_slows_neither_grow_the_list_nor_compound() {
        let mut buffs = Vec::new();
        for _ in 0..10 {
            merge_buff(&mut buffs, slow(StackPolicy::Refresh));
        }
        assert_eq!(buffs.len(), 1, "a refreshing buff must never accumulate entries");
        let total = buffs.first().expect("one buff").total_modifier();
        assert_eq!(total.move_speed, -100_000, "refresh must not compound the modifier");
    }

    #[test]
    #[ignore = "Phase 2: implement merge_buff"]
    fn stacking_respects_its_ceiling() {
        let mut buffs = Vec::new();
        for _ in 0..10 {
            merge_buff(&mut buffs, slow(StackPolicy::Stack { max: 3 }));
        }
        assert_eq!(buffs.len(), 1);
        let buff = buffs.first().expect("one buff");
        assert_eq!(buff.stacks, 3);
        assert_eq!(buff.total_modifier().move_speed, -300_000, "stacks add, never multiply");
    }

    #[test]
    #[ignore = "Phase 2: implement merge_buff"]
    fn ignore_policy_keeps_the_first_application() {
        let mut buffs = Vec::new();
        merge_buff(&mut buffs, Buff { expires_at: 100, ..slow(StackPolicy::Ignore) });
        merge_buff(&mut buffs, Buff { expires_at: 500, ..slow(StackPolicy::Ignore) });
        assert_eq!(buffs.first().expect("one buff").expires_at, 100);
    }

    #[test]
    #[ignore = "Phase 2: implement merge_buff"]
    fn distinct_ids_coexist() {
        let mut buffs = Vec::new();
        merge_buff(&mut buffs, slow(StackPolicy::Refresh));
        merge_buff(&mut buffs, Buff { id: BuffId("chill".into()), ..slow(StackPolicy::Refresh) });
        assert_eq!(buffs.len(), 2);
    }

    #[test]
    #[ignore = "Phase 2: implement expire_buffs"]
    fn expiry_drops_only_the_elapsed() {
        let mut buffs = vec![
            Buff { expires_at: 10, ..slow(StackPolicy::Refresh) },
            Buff { id: BuffId("late".into()), expires_at: 100, ..slow(StackPolicy::Refresh) },
        ];
        expire_buffs(&mut buffs, 50);
        assert_eq!(buffs.len(), 1);
        assert_eq!(buffs.first().expect("one buff").id, BuffId("late".into()));
    }

    fn slow(policy: StackPolicy) -> Buff {
        Buff {
            id: BuffId("slow".into()),
            kind: BuffKind::Slow,
            policy,
            modifier: Stats { move_speed: -100_000, ..Stats::ZERO },
            tick_amount: 0,
            tick_interval: 0,
            next_tick_at: 0,
            expires_at: 60,
            stacks: 1,
            source: UnitId(0),
        }
    }
}
