use std::{fs, path::PathBuf, process::ExitCode, time::Instant};

use anyhow::{Context, Result, bail};
use cic_sim::{
    catalog::{CardBundle, all_cards, card_bundle},
    codegen::generate_rust,
    engine::{ColoredMana, GameState, Permanent},
    goldfish::{
        GapConfig, MulliganAuditConfig, OracleConfig, benchmark_compiled_deck, benchmark_versus,
        gap_compiled_deck, metrics_report, mulligan_audit_compiled_deck, oracle_compiled_deck,
        render_markdown,
    },
    importer::{audit_repository_cards, compile_deck, import_xmage_card},
    mutation::{baylen_mutations, bello_mutations, mana_permanent_mutations},
    scenario::generate_scenarios,
    verifier::{
        XmageLiveReference, XmageScenarioManifest, XmageVerification, verify_definition,
        verify_scenarios,
    },
    xmage::{extract_card, verify_pinned_source},
};
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "cic-sim", about = "Critters in Command card compiler")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    ImportCard {
        #[arg(default_value = "Baylen, the Haymaker")]
        name: String,
        #[arg(long)]
        output: Option<PathBuf>,
        #[arg(long)]
        rust_output: Option<PathBuf>,
    },
    GenerateCardTests {
        #[arg(default_value = "Baylen, the Haymaker")]
        name: String,
    },
    VerifyCard {
        #[arg(default_value = "Baylen, the Haymaker")]
        name: String,
    },
    MutateCard {
        #[arg(default_value = "Baylen, the Haymaker")]
        name: String,
    },
    BenchmarkCard {
        #[arg(default_value_t = 100_000)]
        iterations: usize,
    },
    AuditDecks {
        #[arg(long)]
        xmage: PathBuf,
        #[arg(long, default_value = ".")]
        repository: PathBuf,
        #[arg(long, default_value = "simulation/reports/card-coverage.json")]
        output: PathBuf,
    },
    ImportXmageCard {
        name: String,
        #[arg(long)]
        xmage: PathBuf,
        #[arg(long, default_value = "simulation/references/xmage/cards")]
        references: PathBuf,
        #[arg(long, default_value = "simulation/src/generated")]
        generated: PathBuf,
    },
    CompileDeck {
        #[arg(long)]
        xmage: PathBuf,
        decklist: PathBuf,
        #[arg(long, default_value = "simulation/reports/compiled-deck.json")]
        output: PathBuf,
    },
    BenchmarkGoldfish {
        compiled_deck: PathBuf,
        #[arg(long, default_value = "Bello, Bard of the Brambles")]
        commander: String,
        #[arg(long, default_value_t = 10_000)]
        games: usize,
        #[arg(long, default_value_t = 10)]
        max_turns: u8,
    },
    /// The deck against the three opponent-profile agents (versus mode, stage 1): opponents
    /// take turns, cast supported cards, attack, and block. Same seeds as benchmark-goldfish.
    BenchmarkVersus {
        compiled_deck: PathBuf,
        #[arg(long, default_value = "Bello, Bard of the Brambles")]
        commander: String,
        #[arg(long, default_value_t = 2_000)]
        games: usize,
        #[arg(long, default_value_t = 40)]
        max_turns: u8,
    },
    /// Head-to-head games on the verified engine: two compiled decks, each driven by its own
    /// planner (`goldfish::planner::duel`); seeds 1..=games, the first seat alternating.
    HeadToHead {
        seat0: PathBuf,
        seat1: PathBuf,
        #[arg(long, default_value = "Bello, Bard of the Brambles")]
        commander0: String,
        #[arg(long, default_value = "Baylen, the Haymaker")]
        commander1: String,
        #[arg(long, default_value_t = 200)]
        games: usize,
        #[arg(long, default_value_t = 40)]
        max_turns: u8,
    },
    /// The passive goldfish on the verified engine with the planner layer
    /// (`goldfish::planner`); refuses a deck with any card the planner does not drive.
    BenchmarkPlanner {
        compiled_deck: PathBuf,
        /// Report documented Baylen P59 failures separately, aggregating valid games only.
        #[arg(long)]
        report_p59: bool,
        #[arg(long, default_value = "Bello, Bard of the Brambles")]
        commander: String,
        #[arg(long, default_value_t = 2_000)]
        games: usize,
        #[arg(long, default_value_t = 40)]
        max_turns: u8,
    },
    /// Diagnostic: every seed whose planner game stops fail-closed, grouped by error (JSON on
    /// stdout). Reports no benchmark numbers.
    PlannerFailures {
        compiled_deck: PathBuf,
        #[arg(long, default_value = "Bello, Bard of the Brambles")]
        commander: String,
        #[arg(long, default_value_t = 2_000)]
        games: usize,
        #[arg(long, default_value_t = 40)]
        max_turns: u8,
    },
    /// Diagnostic: the listed seeds' planner games, each with its result and turn log.
    PlannerSeeds {
        compiled_deck: PathBuf,
        #[arg(long, default_value = "Bello, Bard of the Brambles")]
        commander: String,
        #[arg(long, value_delimiter = ',', required = true)]
        seeds: Vec<u64>,
        #[arg(long, default_value_t = 40)]
        max_turns: u8,
    },
    /// The engine planner's fail-closed coverage of a compiled deck, per distinct card
    /// (JSON on stdout, Markdown with --markdown).
    PlannerCoverage {
        compiled_deck: PathBuf,
        #[arg(long, default_value = "Bello, Bard of the Brambles")]
        commander: String,
        #[arg(long)]
        markdown: Option<PathBuf>,
    },
    /// Knockout, pressure, resource, interaction and resilience metrics: benchmark-goldfish and
    /// benchmark-versus on the same seeds, side by side (JSON on stdout or --json, Markdown
    /// with --markdown). Measured from games, not DeckCheck's scored Threat Index.
    MetricsReport {
        compiled_deck: PathBuf,
        #[arg(long, default_value = "Bello, Bard of the Brambles")]
        commander: String,
        /// Game counts to run (repeatable), seeds 1..N each.
        #[arg(long, default_values_t = [2_000usize])]
        games: Vec<usize>,
        #[arg(long, default_value_t = 40)]
        max_turns: u8,
        #[arg(long)]
        json: Option<PathBuf>,
        #[arg(long)]
        markdown: Option<PathBuf>,
    },
    /// Full-information oracle line search per seed (beam over deviations from the policy).
    OracleGoldfish {
        compiled_deck: PathBuf,
        #[arg(long, default_value = "Bello, Bard of the Brambles")]
        commander: String,
        #[arg(long, default_value_t = 1)]
        first_seed: u64,
        #[arg(long, default_value_t = 200)]
        seeds: usize,
        #[arg(long, default_value_t = 6)]
        beam: usize,
        #[arg(long, default_value_t = 3)]
        depth: usize,
        #[arg(long, default_value_t = 3000)]
        budget: usize,
        #[arg(long, default_value_t = 4)]
        threads: usize,
        #[arg(long, default_value_t = 16)]
        salts: u64,
        #[arg(long)]
        output: PathBuf,
    },
    /// Per-decision information-state gap: sampled policy decisions per kind, every option
    /// scored with the unseen library resampled after the decision.
    OracleGap {
        compiled_deck: PathBuf,
        #[arg(long, default_value = "Bello, Bard of the Brambles")]
        commander: String,
        #[arg(long, default_value_t = 1)]
        first_seed: u64,
        #[arg(long, default_value_t = 200)]
        seeds: usize,
        #[arg(long, default_value_t = 2)]
        per_kind: usize,
        #[arg(long, default_value_t = 6)]
        max_options: usize,
        #[arg(long, default_value_t = 8)]
        salts: u64,
        #[arg(long, default_value_t = 4)]
        threads: usize,
        #[arg(long)]
        output: PathBuf,
    },
    /// Mulligan audit: no-foresight EV of keeping each hand (library resampled per salt), every
    /// distinct bottom choice, and the full-knowledge result; one JSON line per (seed, step).
    MulliganAudit {
        compiled_deck: PathBuf,
        #[arg(long, default_value = "Bello, Bard of the Brambles")]
        commander: String,
        #[arg(long, default_value_t = 1)]
        first_seed: u64,
        #[arg(long, default_value_t = 500)]
        seeds: usize,
        #[arg(long, value_delimiter = ',', default_value = "0,1,2")]
        steps: Vec<usize>,
        #[arg(long, default_value_t = 16)]
        salts: u64,
        #[arg(long, default_value_t = 1)]
        max_alternative_bottoms: usize,
        #[arg(long, default_value_t = 4)]
        threads: usize,
        #[arg(long, default_value_t = 25)]
        max_turns: u8,
        #[arg(long)]
        output: PathBuf,
    },
    /// Extract the card types of every opponent profile decklist card from the pinned XMage
    /// source (Etali's opponent libraries).
    OpponentLibraryTypes {
        #[arg(long)]
        xmage: PathBuf,
        #[arg(long, default_value = "simulation/opponents")]
        opponents: PathBuf,
        #[arg(long, default_value = "simulation/opponents/library-types.json")]
        output: PathBuf,
    },
    VerifyPhase1,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::ImportCard {
            name,
            output,
            rust_output,
        } => {
            let bundle = card_bundle(&name)?;
            let metadata = bundle.metadata()?;
            verify_pinned_source(bundle.source, &metadata.source_sha256)?;
            let extraction = extract_card(bundle.source, &metadata.name, &metadata.xmage_class)?;
            let json = serde_json::to_string_pretty(&extraction.card)?;
            if let Some(path) = output {
                fs::write(&path, format!("{json}\n"))
                    .with_context(|| format!("write {}", path.display()))?;
            } else {
                println!("{json}");
            }
            if let Some(path) = rust_output {
                fs::write(&path, generate_rust(&extraction.card)?)
                    .with_context(|| format!("write {}", path.display()))?;
            }
            println!(
                "semantic_nodes={} mapped_constructors={} source_sha256={}",
                extraction.semantic_nodes,
                extraction.mapped_constructors.len(),
                extraction.source_sha256
            );
        }
        Command::GenerateCardTests { name } => {
            let bundle = card_bundle(&name)?;
            let metadata = bundle.metadata()?;
            verify_pinned_source(bundle.source, &metadata.source_sha256)?;
            let extraction = extract_card(bundle.source, &metadata.name, &metadata.xmage_class)?;
            let scenarios = generate_scenarios(&extraction.card);
            println!(
                "card={} scenarios={} semantic_nodes={}",
                extraction.card.name,
                scenarios.len(),
                extraction.semantic_nodes
            );
            for scenario in scenarios {
                println!("{} [{}]", scenario.id, scenario.semantic_nodes.join(","));
            }
        }
        Command::VerifyCard { name } => {
            verify_card(card_bundle(&name)?)?;
        }
        Command::MutateCard { name } => {
            verify_mutations(card_bundle(&name)?)?;
        }
        Command::BenchmarkCard { iterations } => benchmark(iterations)?,
        Command::AuditDecks {
            xmage,
            repository,
            output,
        } => {
            let report = audit_repository_cards(&repository, &xmage, &output)?;
            println!(
                "cards={} supported={} unsupported={} missing={} ambiguous={} report={}",
                report.total_cards,
                report.supported_cards,
                report.unsupported_cards,
                report.missing_cards,
                report.ambiguous_cards,
                output.display()
            );
            let mut frequencies = report
                .unsupported_constructor_frequency
                .iter()
                .collect::<Vec<_>>();
            frequencies.sort_by(|(left_name, left_count), (right_name, right_count)| {
                right_count
                    .cmp(left_count)
                    .then_with(|| left_name.cmp(right_name))
            });
            for (constructor, count) in frequencies.into_iter().take(20) {
                println!("{count:>4} {constructor}");
            }
        }
        Command::ImportXmageCard {
            name,
            xmage,
            references,
            generated,
        } => {
            let metadata = import_xmage_card(&xmage, &name, &references, &generated)?;
            println!("{}", serde_json::to_string_pretty(&metadata)?);
        }
        Command::CompileDeck {
            xmage,
            decklist,
            output,
        } => {
            let deck = compile_deck(&decklist, &xmage, &output)?;
            println!(
                "cards={} supported={} unsupported={} report={}",
                deck.total_cards,
                deck.supported_cards,
                deck.unsupported_cards,
                output.display()
            );
            if deck.unsupported_cards != 0 {
                bail!(
                    "deck compilation incomplete: {} of {} cards have not passed verification; see {}",
                    deck.unsupported_cards,
                    deck.total_cards,
                    output.display()
                );
            }
        }
        Command::BenchmarkGoldfish {
            compiled_deck,
            commander,
            games,
            max_turns,
        } => {
            let report = benchmark_compiled_deck(&compiled_deck, &commander, games, max_turns)?;
            println!("{}", serde_json::to_string_pretty(&report)?);
        }
        Command::BenchmarkPlanner {
            compiled_deck,
            report_p59,
            commander,
            games,
            max_turns,
        } => {
            let report = cic_sim::goldfish::planner::benchmark_planner_report(
                &compiled_deck,
                &commander,
                games,
                max_turns,
                report_p59,
            )?;
            println!("{}", serde_json::to_string_pretty(&report)?);
        }
        Command::HeadToHead {
            seat0,
            seat1,
            commander0,
            commander1,
            games,
            max_turns,
        } => {
            let report = cic_sim::goldfish::planner::duel::benchmark(
                (&seat0, &commander0),
                (&seat1, &commander1),
                games,
                max_turns,
            )?;
            println!("{}", serde_json::to_string_pretty(&report)?);
        }
        Command::PlannerFailures {
            compiled_deck,
            commander,
            games,
            max_turns,
        } => {
            let report = cic_sim::goldfish::planner::planner_failures(
                &compiled_deck,
                &commander,
                games,
                max_turns,
            )?;
            println!("{}", serde_json::to_string_pretty(&report)?);
        }
        Command::PlannerSeeds {
            compiled_deck,
            commander,
            seeds,
            max_turns,
        } => {
            for (result, turns) in cic_sim::goldfish::planner::planner_seeds(
                &compiled_deck,
                &commander,
                &seeds,
                max_turns,
            )? {
                println!("{}", serde_json::to_string(&result)?);
                print!("{turns}");
            }
        }
        Command::PlannerCoverage {
            compiled_deck,
            commander,
            markdown,
        } => {
            let report =
                cic_sim::goldfish::planner::coverage_of_compiled_deck(&compiled_deck, &commander)?;
            println!("{}", serde_json::to_string_pretty(&report)?);
            if let Some(path) = markdown {
                let name = compiled_deck
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default();
                std::fs::write(
                    &path,
                    cic_sim::goldfish::planner::coverage::render_markdown(&name, &report),
                )?;
            }
        }
        Command::BenchmarkVersus {
            compiled_deck,
            commander,
            games,
            max_turns,
        } => {
            let report = benchmark_versus(&compiled_deck, &commander, games, max_turns)?;
            println!("{}", serde_json::to_string_pretty(&report)?);
        }
        Command::MetricsReport {
            compiled_deck,
            commander,
            games,
            max_turns,
            json,
            markdown,
        } => {
            let report = metrics_report(&compiled_deck, &commander, &games, max_turns)?;
            let text = serde_json::to_string_pretty(&report)?;
            match json {
                Some(path) => fs::write(&path, text + "\n")
                    .with_context(|| format!("write {}", path.display()))?,
                None => println!("{text}"),
            }
            if let Some(path) = markdown {
                fs::write(&path, render_markdown(&report))
                    .with_context(|| format!("write {}", path.display()))?;
            }
        }
        Command::OracleGoldfish {
            compiled_deck,
            commander,
            first_seed,
            seeds,
            beam,
            depth,
            budget,
            threads,
            salts,
            output,
        } => {
            let config = OracleConfig {
                first_seed,
                seeds,
                beam,
                depth,
                budget,
                threads,
                salts,
            };
            oracle_compiled_deck(&compiled_deck, &commander, &config, &output)?;
        }
        Command::OracleGap {
            compiled_deck,
            commander,
            first_seed,
            seeds,
            per_kind,
            max_options,
            salts,
            threads,
            output,
        } => {
            let config = GapConfig {
                first_seed,
                seeds,
                per_kind,
                max_options,
                salts,
                threads,
            };
            gap_compiled_deck(&compiled_deck, &commander, &config, &output)?;
        }
        Command::MulliganAudit {
            compiled_deck,
            commander,
            first_seed,
            seeds,
            steps,
            salts,
            max_alternative_bottoms,
            threads,
            max_turns,
            output,
        } => {
            let config = MulliganAuditConfig {
                first_seed,
                seeds,
                steps,
                salts,
                max_alternative_bottoms,
                threads,
                max_turns,
            };
            mulligan_audit_compiled_deck(&compiled_deck, &commander, &config, &output)?;
        }
        Command::OpponentLibraryTypes {
            xmage,
            opponents,
            output,
        } => {
            let profiles = ["ur-dragon", "yuriko", "atraxa"]
                .map(|id| (id.to_owned(), opponents.join(format!("{id}.txt"))));
            let types = cic_sim::importer::opponent_library_types(&profiles, &xmage, &output)?;
            for (id, cards) in &types.profiles {
                let nonland: usize = cards
                    .iter()
                    .filter(|card| !card.card_types.contains(&cic_sim::ir::CardType::Land))
                    .map(|card| card.quantity)
                    .sum();
                let total: usize = cards.iter().map(|card| card.quantity).sum();
                println!("{id}: cards={total} nonland={nonland}");
            }
        }
        Command::VerifyPhase1 => {
            for bundle in all_cards() {
                verify_card(bundle)?;
                verify_mutations(bundle)?;
            }
            benchmark(100_000)?;
        }
    }
    Ok(())
}

fn verify_card(bundle: &CardBundle) -> Result<()> {
    let metadata = bundle.metadata()?;
    verify_pinned_source(bundle.source, &metadata.source_sha256)?;
    let extraction = extract_card(bundle.source, &metadata.name, &metadata.xmage_class)?;
    let live_reference: XmageLiveReference = serde_json::from_str(bundle.live_reference)?;
    let manifest: XmageScenarioManifest = serde_json::from_str(bundle.scenario_manifest)?;
    let scenarios = generate_scenarios(&extraction.card);
    let prompt_source = bundle.prompt_source();
    let report = verify_definition(
        &extraction.card,
        (bundle.definition)(),
        &XmageVerification {
            live_reference: &live_reference,
            manifest: &manifest,
            adapter_source: bundle.adapter_source,
            prompt_source: &prompt_source,
            expected_commit: &metadata.xmage_commit,
            expected_source_sha256: &metadata.source_sha256,
        },
        &scenarios,
    );
    println!("{}", serde_json::to_string_pretty(&report)?);
    if !report.is_success() {
        bail!("{} verification failed", metadata.name);
    }
    Ok(())
}

fn verify_mutations(bundle: &CardBundle) -> Result<()> {
    let metadata = bundle.metadata()?;
    let extraction = extract_card(bundle.source, &metadata.name, &metadata.xmage_class)?;
    let scenarios = generate_scenarios(&extraction.card);
    let behavioral: Vec<_> = scenarios
        .iter()
        .filter(|scenario| scenario.id != "definition")
        .cloned()
        .collect();
    let mutations = match metadata.slug.as_str() {
        "baylen-the-haymaker" => baylen_mutations(&extraction.card),
        "bello-bard-of-the-brambles" => bello_mutations(&extraction.card),
        _ => mana_permanent_mutations(&extraction.card),
    };
    if mutations.is_empty() {
        bail!("no semantic mutations for {}", metadata.name);
    }
    let surviving: Vec<_> = mutations
        .iter()
        .filter(|mutation| {
            let suite = if mutation.requires_behavioral_kill {
                &behavioral
            } else {
                &scenarios
            };
            verify_scenarios(&mutation.card, suite).is_empty()
        })
        .map(|mutation| mutation.description)
        .collect();
    println!(
        "card={} mutations={} killed={} surviving={}",
        metadata.name,
        mutations.len(),
        mutations.len() - surviving.len(),
        surviving.len()
    );
    if !surviving.is_empty() {
        bail!("surviving mutations: {surviving:?}");
    }
    Ok(())
}

fn benchmark(iterations: usize) -> Result<()> {
    let bundle = card_bundle("baylen-the-haymaker")?;
    let metadata = bundle.metadata()?;
    let card = extract_card(bundle.source, &metadata.name, &metadata.xmage_class)?.card;
    let start = Instant::now();
    for _ in 0..iterations {
        let mut state = GameState::new(4);
        state.permanents.insert(1, Permanent::token(1, 0, 0));
        for id in 10..14 {
            state.permanents.insert(id, Permanent::token(id, 0, 0));
        }
        state
            .activate(&card, 0, 0, 1, &[10, 11], &[], Some(ColoredMana::Green))
            .map_err(|error| anyhow::anyhow!("{error:?}"))?;
        state
            .activate(&card, 1, 0, 1, &[10, 11, 12], &[], None)
            .err();
    }
    let elapsed = start.elapsed();
    println!(
        "iterations={} elapsed_ms={} iterations_per_second={:.0}",
        iterations,
        elapsed.as_millis(),
        iterations as f64 / elapsed.as_secs_f64()
    );
    if iterations >= 100_000 && elapsed.as_secs_f64() > 5.0 {
        bail!(
            "Baylen semantic benchmark exceeded 5 seconds: {:.3}s",
            elapsed.as_secs_f64()
        );
    }
    Ok(())
}
