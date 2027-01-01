//! `metrics-report`: the passive goldfish and the versus benchmark on the same seeds, side by
//! side, as machine-readable JSON and a Markdown report (`reports/archive/metrics.md`).
//!
//! The groups follow the shape of DeckCheck's Threat Index (resources, access, pressure,
//! interaction, resilience), but every number is measured from simulated games, not scored;
//! this is not DeckCheck's index and does not try to reproduce it.

use std::{fmt::Write as _, path::Path};

use anyhow::Result;
use serde::Serialize;

use super::metrics::{DeckMetrics, MeanMedian, TurnDistribution};
use super::{GoldfishBenchmark, VersusBenchmark, benchmark_compiled_deck, benchmark_versus};

#[derive(Clone, Debug, Serialize)]
pub struct MetricsRun {
    pub games: usize,
    pub max_turns: u8,
    pub goldfish: GoldfishBenchmark,
    pub versus: VersusBenchmark,
    pub deltas: VersusDeltas,
}

/// Versus minus goldfish on the same seeds.
#[derive(Clone, Debug, Serialize)]
pub struct VersusDeltas {
    pub win_rate: f64,
    pub mean_win_turn: f64,
    pub mean_first_knockout_turn: f64,
    pub mean_second_knockout_turn: f64,
    pub commander_left_battlefield_mean: f64,
}

#[derive(Clone, Debug, Serialize)]
pub struct MetricsReport {
    pub commander: String,
    pub runs: Vec<MetricsRun>,
}

pub fn metrics_report(
    compiled_deck: &Path,
    commander: &str,
    games: &[usize],
    max_turns: u8,
) -> Result<MetricsReport> {
    let mut runs = Vec::new();
    for &count in games {
        let goldfish = benchmark_compiled_deck(compiled_deck, commander, count, max_turns)?;
        let versus = benchmark_versus(compiled_deck, commander, count, max_turns)?;
        let (g, v) = (&goldfish.deck_metrics, &versus.deck_metrics);
        let deltas = VersusDeltas {
            win_rate: versus.win_rate - goldfish_win_rate(&goldfish),
            mean_win_turn: versus.mean_win_turn - g.third_knockout_turn.mean,
            mean_first_knockout_turn: v.first_knockout_turn.mean - g.first_knockout_turn.mean,
            mean_second_knockout_turn: v.second_knockout_turn.mean - g.second_knockout_turn.mean,
            commander_left_battlefield_mean: v.commander_left_battlefield_mean
                - g.commander_left_battlefield_mean,
        };
        runs.push(MetricsRun {
            games: count,
            max_turns,
            goldfish,
            versus,
            deltas,
        });
    }
    Ok(MetricsReport {
        commander: commander.to_owned(),
        runs,
    })
}

fn goldfish_win_rate(goldfish: &GoldfishBenchmark) -> f64 {
    goldfish.outcome_counts.opponents_defeated as f64 / goldfish.games.max(1) as f64
}

/// Turns shown in the by-turn tables.
const SHOWN_TURNS: usize = 14;

fn pct(rate: f64) -> String {
    format!("{:.1}%", rate * 100.0)
}

fn mm(value: MeanMedian) -> String {
    format!("{:.2} / {}", value.mean, trim(value.median))
}

fn trim(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{value:.0}")
    } else {
        format!("{value:.1}")
    }
}

fn dist(distribution: &TurnDistribution) -> String {
    format!(
        "{:.4} | {} | {} | {}",
        distribution.mean, distribution.median, distribution.p95, distribution.never
    )
}

fn rate_at(distribution: &TurnDistribution, turn: usize) -> String {
    distribution
        .by_turn_rate
        .get(turn - 1)
        .map_or_else(|| "-".to_owned(), |rate| pct(*rate))
}

fn counter(versus: &VersusBenchmark, name: &str) -> usize {
    versus
        .mana_utilization
        .versus_counts
        .get(name)
        .copied()
        .unwrap_or(0)
}

/// Markdown for one report (no document title; the caller frames it).
pub fn render_markdown(report: &MetricsReport) -> String {
    let mut out = String::new();
    for run in &report.runs {
        render_run(&mut out, run);
    }
    out
}

fn render_run(out: &mut String, run: &MetricsRun) {
    let (g, v) = (&run.goldfish.deck_metrics, &run.versus.deck_metrics);
    let games = run.games as f64;
    let _ = writeln!(
        out,
        "## {} games (seeds 1..{}, --max-turns {})\n",
        run.games, run.games, run.max_turns
    );
    let _ = writeln!(
        out,
        "Result hashes (unchanged by the metrics): goldfish `{}`, versus `{}`.\n",
        &run.goldfish.result_sha256[..8],
        &run.versus.result_sha256[..8]
    );

    let _ = writeln!(
        out,
        "### Knockouts (own turn of each opponent's knockout)\n"
    );
    let _ = writeln!(
        out,
        "| Mode | Knockout | Mean | Median | p95 | Games without |\n|---|---|---:|---:|---:|---:|"
    );
    for (mode, metrics) in [("goldfish", g), ("versus", v)] {
        for (label, distribution) in [
            ("first", &metrics.first_knockout_turn),
            ("second", &metrics.second_knockout_turn),
            ("third (win)", &metrics.third_knockout_turn),
        ] {
            let _ = writeln!(out, "| {mode} | {label} | {} |", dist(distribution));
        }
    }
    let _ = writeln!(
        out,
        "\nShare of games with the knockout done by the end of own turn N:\n"
    );
    let turns: Vec<usize> = (3..=12).collect();
    let _ = write!(out, "| Mode | Knockout |");
    for turn in &turns {
        let _ = write!(out, " T{turn} |");
    }
    let _ = write!(out, "\n|---|---|");
    for _ in &turns {
        let _ = write!(out, "---:|");
    }
    let _ = writeln!(out);
    for (mode, metrics) in [("goldfish", g), ("versus", v)] {
        for (label, distribution) in [
            ("first", &metrics.first_knockout_turn),
            ("second", &metrics.second_knockout_turn),
            ("all three", &metrics.third_knockout_turn),
            ("lethal on board", &metrics.first_lethal_on_board_turn),
        ] {
            let _ = write!(out, "| {mode} | {label} |");
            for turn in &turns {
                let _ = write!(out, " {} |", rate_at(distribution, *turn));
            }
            let _ = writeln!(out);
        }
    }

    for (mode, metrics) in [("goldfish", g), ("versus", v)] {
        let _ = writeln!(
            out,
            "\n### Pressure by own turn, {mode} (mean / median)\n\n\
             | Turn | Games alive | Opponent life lost (cum., capped 40 each) | Combat damage (cum.) | \
             Board power (alive) | Lethal on board by turn |\n|---:|---:|---:|---:|---:|---:|"
        );
        for row in metrics.per_turn.iter().take(SHOWN_TURNS) {
            let _ = writeln!(
                out,
                "| {} | {} | {} | {} | {} | {} |",
                row.turn,
                row.games_alive,
                mm(row.opponent_life_lost_cumulative),
                mm(row.combat_damage_cumulative),
                mm(row.board_power_live),
                pct(row.lethal_on_board_rate_by_turn)
            );
        }
    }

    for (mode, metrics) in [("goldfish", g), ("versus", v)] {
        let _ = writeln!(
            out,
            "\n### Resources and access by own turn, {mode} (mean / median)\n\n\
             | Turn | Mana produced | Mana spent on spells | Mana produced (cum.) | \
             Mana spent (cum.) | Cards drawn (cum.) | Lands on battlefield | Land drop made |\n\
             |---:|---:|---:|---:|---:|---:|---:|---:|"
        );
        for row in metrics.per_turn.iter().take(SHOWN_TURNS) {
            let _ = writeln!(
                out,
                "| {} | {} | {} | {} | {} | {} | {} | {} |",
                row.turn,
                mm(row.mana_produced_live),
                mm(row.mana_spent_on_spells_live),
                mm(row.mana_produced_cumulative),
                mm(row.mana_spent_on_spells_cumulative),
                mm(row.cards_drawn_cumulative),
                mm(row.lands_on_battlefield_live),
                pct(row.land_drop_hit_rate_live)
            );
        }
    }

    let _ = writeln!(
        out,
        "\n### Commander, mulligans, resilience\n\n| Metric | Goldfish | Versus |\n|---|---:|---:|"
    );
    let row = |out: &mut String, label: &str, a: String, b: String| {
        let _ = writeln!(out, "| {label} | {a} | {b} |");
    };
    let both = |f: &dyn Fn(&DeckMetrics) -> String| (f(g), f(v));
    let (a, b) = both(&|m| format!("{:.4}", m.commander_first_cast_turn.mean));
    row(out, "Commander first cast, mean turn", a, b);
    let (a, b) = both(&|m| m.commander_first_cast_turn.median.to_string());
    row(out, "Commander first cast, median turn", a, b);
    for turn in [2, 3, 4] {
        let (a, b) = both(&|m| rate_at(&m.commander_first_cast_turn, turn));
        row(out, &format!("Commander cast by turn {turn}"), a, b);
    }
    let (a, b) = both(&|m| m.commander_first_cast_turn.never.to_string());
    row(out, "Games commander never cast", a, b);
    let (a, b) = both(&|m| format!("{:.4}", m.commander_casts_mean));
    row(out, "Commander casts per game", a, b);
    let (a, b) = both(&|m| format!("{:.4}", m.commander_recasts_mean));
    row(out, "Commander recasts per game", a, b);
    let (a, b) = both(&|m| format!("{:.4}", m.commander_left_battlefield_mean));
    row(
        out,
        "Commander left the battlefield per game (removals suffered)",
        a,
        b,
    );
    let (a, b) = both(&|m| pct(m.games_commander_left_battlefield_rate));
    row(out, "Games where the commander left the battlefield", a, b);
    let (a, b) = both(&|m| pct(m.keep_seven_rate));
    row(out, "Kept seven (no mulligan)", a, b);
    let (a, b) = both(&|m| format!("{:.4}", m.mean_mulligans));
    row(out, "Mulligans per game", a, b);
    let (a, b) = both(&|m| {
        m.mulligan_histogram
            .iter()
            .map(|(steps, count)| format!("{steps}: {count}"))
            .collect::<Vec<_>>()
            .join(", ")
    });
    row(out, "Mulligan steps (steps: games)", a, b);
    let (a, b) = both(&|m| pct(m.deck_out_rate));
    row(out, "Deck-out rate", a, b);
    row(
        out,
        "Win rate",
        pct(goldfish_win_rate(&run.goldfish)),
        pct(run.versus.win_rate),
    );
    row(
        out,
        "Losses (deck player defeated)",
        run.goldfish.outcome_counts.deck_player_defeated.to_string(),
        run.versus.losses.to_string(),
    );

    let interaction = counter(&run.versus, "interaction_cast");
    let _ = writeln!(
        out,
        "\n### Interaction (versus only)\n\n| Metric | Value |\n|---|---:|"
    );
    let _ = writeln!(
        out,
        "| Bello-deck interaction spells cast | {interaction} ({:.4} per game) |",
        interaction as f64 / games
    );
    let mut cards: Vec<(&String, &usize)> = run
        .versus
        .mana_utilization
        .versus_counts
        .iter()
        .filter(|(name, _)| {
            name.starts_with("interaction_cast_")
                && *name != "interaction_cast_precombat"
                && *name != "interaction_cast_burgeoning"
        })
        .collect();
    cards.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    for (name, count) in cards {
        let _ = writeln!(
            out,
            "| &nbsp;&nbsp;{} | {count} |",
            name.trim_start_matches("interaction_cast_")
                .replace('_', " ")
        );
    }
    let _ = writeln!(
        out,
        "| &nbsp;&nbsp;of which precombat | {} |",
        counter(&run.versus, "interaction_cast_precombat")
    );
    let per_game = |name: &str| {
        let value = counter(&run.versus, name);
        format!("{value} ({:.4} per game)", value as f64 / games)
    };
    for (label, name) in [
        (
            "Opponent permanents destroyed or removed by Bello-deck interaction",
            "interaction_opponent_permanents_destroyed",
        ),
        (
            "Bello-deck permanents destroyed by its own interaction (symmetric effects)",
            "interaction_goldfish_permanents_destroyed",
        ),
        (
            "Burgeoning cast (ramp; cast by the same chooser, not counted above)",
            "interaction_cast_burgeoning",
        ),
    ] {
        let _ = writeln!(out, "| {label} | {} |", per_game(name));
    }
    let _ = writeln!(
        out,
        "| Opponent interaction spells cast | 0 (approximation V3: held, never cast) |"
    );
    for (label, name) in [
        ("Damage dealt to the Bello player", "damage_to_goldfish"),
        (
            "Bello-deck creatures died in combat",
            "goldfish_creatures_died_in_combat",
        ),
        (
            "Opponent creatures died in combat",
            "opponent_creatures_died_in_combat",
        ),
        ("Opponent blocks", "opponent_blocks"),
    ] {
        let _ = writeln!(out, "| {label} | {} |", per_game(name));
    }
    let held = counter(&run.versus, "opponent_drawn_held_interaction");
    let _ = writeln!(
        out,
        "| Opponent interaction cards drawn (held) | {held} ({:.4} per game) |",
        held as f64 / games
    );
    let _ = writeln!(
        out,
        "| Opponent spells cast | {} ({:.4} per game) |",
        counter(&run.versus, "opponent_spells_cast"),
        counter(&run.versus, "opponent_spells_cast") as f64 / games
    );
    let _ = writeln!(
        out,
        "| Opponent attacks | {} ({:.4} per game) |",
        counter(&run.versus, "opponent_attacks"),
        counter(&run.versus, "opponent_attacks") as f64 / games
    );

    let d = &run.deltas;
    let _ = writeln!(
        out,
        "\n### Versus minus goldfish (same seeds)\n\n| Metric | Delta |\n|---|---:|\n\
         | Win rate | {:+.2} pp |\n| Mean win turn | {:+.4} |\n| Mean first-knockout turn | {:+.4} |\n\
         | Mean second-knockout turn | {:+.4} |\n| Commander left the battlefield per game | {:+.4} |\n",
        d.win_rate * 100.0,
        d.mean_win_turn,
        d.mean_first_knockout_turn,
        d.mean_second_knockout_turn,
        d.commander_left_battlefield_mean
    );
}
