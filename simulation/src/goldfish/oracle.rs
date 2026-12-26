//! Decision tape for oracle (full-information) line search.
//!
//! The goldfish policy makes its choices at a fixed set of decision points (`DecisionKind`).
//! At each one it lists its options with its own choice first (option 0) and asks
//! `decide`. With no tape installed (the benchmark), `decide` returns 0 without building any
//! labels, so the policy is unchanged and pays nothing. With a tape installed on this thread,
//! `decide` replays an override script: decision `i` takes `script[i]` (clamped to the options
//! present), and every decision past the script takes the policy's choice. Because all
//! randomness is a pure function of the seed (`crate::game::DeterministicRng` streams), a
//! script determines the whole game: same seed + same script = identical game.
//!
//! The oracle search (`search_seed`) therefore represents a line as a script prefix and
//! evaluates it by replay, knowing the library order only through the replays themselves.

use std::cell::RefCell;

use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum DecisionKind {
    /// Keep or mulligan an opening hand (option 0 = the policy's call).
    Mulligan,
    /// Which card to put on the bottom after a mulligan.
    Bottom,
    /// Which land to play for the land drop.
    Land,
    /// Which affordable spell (commander included) to cast next, or hold the rest of the phase.
    Cast,
    /// Which matching library card a search finds.
    Search,
    /// Which card to discard to hand size.
    Discard,
    /// Do or skip a policy action this phase (`gate` kinds below carry the action name).
    Gate,
    /// Which card a policy tutor fetches (Demonic Tutor cast free by Etali, Moonsilver Key,
    /// Inventors' Fair, Finale of Devastation, Gamble).
    Tutor,
    /// Which opponent the attackers attack (the policy's split, or all at one opponent).
    AttackTarget,
    /// Utopia Sprawl's as-enters color.
    Color,
    /// Force (or decline) an action the policy rule declines (or takes) whose do/skip is not
    /// a plain gate: a `{T}` activation over the source's attack, a Rings of Brighthearth
    /// copy, Finale of Devastation's non-lethal pump, Coercive Portal, crew.
    Force,
    /// Which object an ability or trigger picks: equip target, Aura land, Urza's Saga
    /// chapter III artifact, Voltaic Key untap, put-from-hand card, Cosmic Cube top-six cast.
    Target,
    /// Discover's hit: cast it free or put it into the hand.
    FreeCast,
    /// Finale of Devastation's X in tutor mode (one X per distinct creature it reaches).
    FinaleX,
    /// Timing: crack a fetch land now or hold it this phase; a shock land's 2 life or tapped.
    Timing,
    /// Which mana sources pay a cast: the planner's plan, or the plan keeping one of its
    /// sources untapped (at most `PAYMENT_ALTERNATIVES`).
    Payment,
    /// Versus mode: the goldfish's blocks (the predictor's, none, or one block dropped).
    Block,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Decision {
    pub kind: DecisionKind,
    /// Goldfish own turn the decision was made in (0 = opening hand).
    pub turn: u8,
    /// Option labels, the policy's choice first.
    pub options: Vec<String>,
    pub chosen: u16,
}

#[derive(Debug, Default)]
struct Tape {
    script: Vec<u16>,
    log: Vec<Decision>,
    turn: u8,
    /// Suspended (probe): every decision takes the policy choice and nothing is recorded.
    suspended: usize,
    /// Per main phase: casting held, and gate actions skipped.
    hold_casts: bool,
    skipped_gates: Vec<&'static str>,
    /// Per main phase: individual activations skipped (`skip_named`).
    skipped_named: Vec<String>,
    /// The Cast decision made before mana was tapped (`activate_available_mana`): the name of
    /// the spell `cast_next_permanent` casts next, or `Some(None)` when the oracle took the
    /// policy's option, so the cast is the policy's own pick.
    cast_pick: Option<Option<String>>,
    /// Damage-progress score at the end of each own turn (`record_progress`).
    progress: Vec<u32>,
    /// Library shuffles so far at the end of each own turn (`record_progress`).
    shuffles: Vec<u64>,
    /// Library order (card ids, top first) at the end of each own turn.
    libraries: Vec<Vec<u64>>,
    /// Counterfactual resampling: once decision `.0` is made, the library is reshuffled with
    /// salt `.1` at the next point the policy holds the game state (`take_resample`), and
    /// every later library shuffle is salted too.
    resample: Option<(usize, u64)>,
    resample_pending: Option<u64>,
}

thread_local! {
    static TAPE: RefCell<Option<Tape>> = const { RefCell::new(None) };
}

/// Install a tape replaying `script` on this thread (replacing any previous one), optionally
/// resampling the unknown library after decision `resample.0` with
/// salt `resample.1` (expected-value evaluation of a decision without future knowledge).
pub(super) fn install_resampled(script: Vec<u16>, resample: Option<(usize, u64)>) {
    TAPE.with(|tape| {
        *tape.borrow_mut() = Some(Tape {
            script,
            resample,
            ..Tape::default()
        });
    });
}

/// A resample salt that became due (the resample decision was just made), at most once.
pub(super) fn take_resample() -> Option<u64> {
    TAPE.with(|tape| {
        tape.borrow_mut()
            .as_mut()
            // A suspended probe must not consume a pending salt: the real line would then
            // never be resampled (Critic A round 4, finding 1).
            .filter(|tape| tape.suspended == 0)
            .and_then(|tape| tape.resample_pending.take())
    })
}

/// What a finished tape recorded.
pub(super) struct Recording {
    pub decisions: Vec<Decision>,
    pub progress: Vec<u32>,
    pub shuffles: Vec<u64>,
    pub libraries: Vec<Vec<u64>>,
}

/// Remove this thread's tape, returning what it recorded.
pub(super) fn take() -> Option<Recording> {
    TAPE.with(|tape| tape.borrow_mut().take())
        .map(|tape| Recording {
            decisions: tape.log,
            progress: tape.progress,
            shuffles: tape.shuffles,
            libraries: tape.libraries,
        })
}

/// True when a tape is recording (oracle mode) and not suspended by a probe.
pub(super) fn active() -> bool {
    TAPE.with(|tape| {
        tape.borrow()
            .as_ref()
            .is_some_and(|tape| tape.suspended == 0)
    })
}

/// Ask for a decision among `count` options (option 0 = the policy's choice). `labels` is
/// called only in oracle mode and must return `count` labels.
pub(super) fn decide(
    kind: DecisionKind,
    count: usize,
    labels: impl FnOnce() -> Vec<String>,
) -> usize {
    if count <= 1 {
        return 0;
    }
    TAPE.with(|tape| {
        let mut tape = tape.borrow_mut();
        let Some(tape) = tape.as_mut().filter(|tape| tape.suspended == 0) else {
            return 0;
        };
        let index = tape.log.len();
        let chosen = tape
            .script
            .get(index)
            .map_or(0, |choice| usize::from(*choice).min(count - 1));
        let options = labels();
        debug_assert_eq!(options.len(), count);
        tape.log.push(Decision {
            kind,
            turn: tape.turn,
            options,
            chosen: u16::try_from(chosen).unwrap_or(u16::MAX),
        });
        if let Some((position, salt)) = tape.resample
            && position == index
        {
            tape.resample_pending = Some(salt);
        }
        chosen
    })
}

/// Start of a goldfish own turn.
pub(super) fn begin_turn(turn: u8) {
    with_tape(|tape| tape.turn = turn);
}

/// Start of a main phase: clears held casting and skipped gates.
pub(super) fn begin_main_phase() {
    with_tape(|tape| {
        tape.hold_casts = false;
        tape.skipped_gates.clear();
        tape.skipped_named.clear();
        tape.cast_pick = None;
    });
}

/// Record the spell the oracle picked before mana was tapped for it; `None` when it took the
/// policy's option. The policy may then cast a different spell than the one it tapped for (one
/// that became affordable with the floating mana), and the oracle line must do the same.
pub(super) fn set_cast_pick(name: Option<String>) {
    with_tape(|tape| tape.cast_pick = Some(name));
}

/// Take the spell the oracle picked before mana was tapped, if any.
pub(super) fn take_cast_pick() -> Option<Option<String>> {
    TAPE.with(|tape| {
        tape.borrow_mut()
            .as_mut()
            .filter(|tape| tape.suspended == 0)
            .and_then(|tape| tape.cast_pick.take())
    })
}

pub(super) fn hold_casts() {
    with_tape(|tape| tape.hold_casts = true);
}

pub(super) fn casts_held() -> bool {
    TAPE.with(|tape| {
        tape.borrow()
            .as_ref()
            .is_some_and(|tape| tape.suspended == 0 && tape.hold_casts)
    })
}

pub(super) fn skip_gate(name: &'static str) {
    with_tape(|tape| tape.skipped_gates.push(name));
}

pub(super) fn gate_skipped(name: &'static str) -> bool {
    TAPE.with(|tape| {
        tape.borrow()
            .as_ref()
            .is_some_and(|tape| tape.suspended == 0 && tape.skipped_gates.contains(&name))
    })
}

/// Skip one named action (an individual activation) for the rest of this main phase.
pub(super) fn skip_named(name: String) {
    with_tape(|tape| tape.skipped_named.push(name));
}

pub(super) fn named_skipped(name: &str) -> bool {
    TAPE.with(|tape| {
        tape.borrow().as_ref().is_some_and(|tape| {
            tape.suspended == 0 && tape.skipped_named.iter().any(|skipped| skipped == name)
        })
    })
}

/// Run `probe` with the tape suspended (policy choices only, nothing recorded).
pub(super) fn suspended<T>(probe: impl FnOnce() -> T) -> T {
    with_tape(|tape| tape.suspended += 1);
    let result = probe();
    with_tape(|tape| tape.suspended -= 1);
    result
}

/// End of an own turn: the damage progress, the library shuffle count so far, and the
/// library order.
pub(super) fn record_progress(progress: impl FnOnce() -> (u32, u64, Vec<u64>)) {
    if active() {
        let (value, shuffles, library) = progress();
        with_tape(|tape| {
            tape.progress.push(value);
            tape.shuffles.push(shuffles);
            tape.libraries.push(library);
        });
    }
}

fn with_tape(update: impl FnOnce(&mut Tape)) {
    TAPE.with(|tape| {
        if let Some(tape) = tape.borrow_mut().as_mut() {
            update(tape);
        }
    });
}
