use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::{
    generated::{
        arid_mesa, baylen_the_haymaker, bello_bard_of_the_brambles, birds_of_paradise,
        bloodstained_mire, city_of_brass, command_tower, exploration, farseek, forest,
        foundry_inspector, grove_of_the_burnwillows, karplusan_forest, lotus_petal,
        mana_confluence, misty_rainforest, mountain, mox_diamond, natures_lore, prismatic_vista,
        rampant_growth, scalding_tarn, sol_ring, spire_garden, stone_calendar, taiga, thran_dynamo,
        three_visits, verdant_catacombs, windswept_heath, wooded_foothills,
    },
    ir::CardDefinition,
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CardMetadata {
    pub name: String,
    pub slug: String,
    pub xmage_class: String,
    pub xmage_package: String,
    pub xmage_test_package: String,
    #[serde(default = "default_test_base_class")]
    pub xmage_test_base_class: String,
    pub xmage_commit: String,
    pub source_sha256: String,
    pub generated_module: String,
    pub adapter_class: String,
}

pub fn default_test_base_class() -> String {
    "CardTestPlayerBase".into()
}

pub struct CardBundle {
    pub metadata_json: &'static str,
    pub source: &'static str,
    pub scenario_manifest: &'static str,
    pub live_reference: &'static str,
    pub adapter_source: &'static str,
    pub adapter_guidance: &'static str,
    pub definition: fn() -> &'static CardDefinition,
}

impl CardBundle {
    pub fn metadata(&self) -> Result<CardMetadata> {
        serde_json::from_str(self.metadata_json).context("card metadata must parse")
    }

    pub fn prompt_source(&self) -> String {
        format!("{}\n{}", BASE_ADAPTER_PROMPT, self.adapter_guidance)
    }
}

const BASE_ADAPTER_PROMPT: &str = include_str!("../copilot/prompt.md");

static BAYLEN: CardBundle = CardBundle {
    metadata_json: include_str!("../references/xmage/cards/baylen-the-haymaker/card.json"),
    source: include_str!("../references/xmage/cards/baylen-the-haymaker/source.java"),
    scenario_manifest: include_str!("../references/xmage/cards/baylen-the-haymaker/scenarios.json"),
    live_reference: include_str!("../references/xmage/cards/baylen-the-haymaker/live.json"),
    adapter_source: include_str!("../xmage-adapter/src/CicGeneratedBaylenTest.java"),
    adapter_guidance: include_str!(
        "../references/xmage/cards/baylen-the-haymaker/adapter-guidance.md"
    ),
    definition: baylen_the_haymaker::definition,
};

static BELLO: CardBundle = CardBundle {
    metadata_json: include_str!("../references/xmage/cards/bello-bard-of-the-brambles/card.json"),
    source: include_str!("../references/xmage/cards/bello-bard-of-the-brambles/source.java"),
    scenario_manifest: include_str!(
        "../references/xmage/cards/bello-bard-of-the-brambles/scenarios.json"
    ),
    live_reference: include_str!("../references/xmage/cards/bello-bard-of-the-brambles/live.json"),
    adapter_source: include_str!("../xmage-adapter/src/CicGeneratedBelloTest.java"),
    adapter_guidance: include_str!(
        "../references/xmage/cards/bello-bard-of-the-brambles/adapter-guidance.md"
    ),
    definition: bello_bard_of_the_brambles::definition,
};

pub fn card_bundle(name_or_slug: &str) -> Result<&'static CardBundle> {
    for bundle in all_cards() {
        let metadata = bundle.metadata()?;
        if name_or_slug == metadata.name || name_or_slug == metadata.slug {
            return Ok(bundle);
        }
    }
    bail!("unknown card {name_or_slug}")
}

pub fn all_cards() -> [&'static CardBundle; 31] {
    [
        &BAYLEN,
        &BELLO,
        &CITY_OF_BRASS,
        &COMMAND_TOWER,
        &FOREST,
        &MOUNTAIN,
        &SOL_RING,
        &LOTUS_PETAL,
        &TAIGA,
        &THRAN_DYNAMO,
        &MANA_CONFLUENCE,
        &BIRDS_OF_PARADISE,
        &NATURES_LORE,
        &THREE_VISITS,
        &RAMPANT_GROWTH,
        &FARSEEK,
        &MOX_DIAMOND,
        &SPIRE_GARDEN,
        &ARID_MESA,
        &BLOODSTAINED_MIRE,
        &MISTY_RAINFOREST,
        &SCALDING_TARN,
        &VERDANT_CATACOMBS,
        &WINDSWEPT_HEATH,
        &WOODED_FOOTHILLS,
        &PRISMATIC_VISTA,
        &KARPLUSAN_FOREST,
        &GROVE_OF_THE_BURNWILLOWS,
        &EXPLORATION,
        &FOUNDRY_INSPECTOR,
        &STONE_CALENDAR,
    ]
}

static FOUNDRY_INSPECTOR: CardBundle = CardBundle {
    metadata_json: include_str!("../references/xmage/cards/foundry-inspector/card.json"),
    source: include_str!("../references/xmage/cards/foundry-inspector/source.java"),
    scenario_manifest: include_str!("../references/xmage/cards/foundry-inspector/scenarios.json"),
    live_reference: include_str!("../references/xmage/cards/foundry-inspector/live.json"),
    adapter_source: include_str!("../xmage-adapter/src/CicGeneratedFoundryInspectorTest.java"),
    adapter_guidance: include_str!(
        "../references/xmage/cards/foundry-inspector/adapter-guidance.md"
    ),
    definition: foundry_inspector::definition,
};

static STONE_CALENDAR: CardBundle = CardBundle {
    metadata_json: include_str!("../references/xmage/cards/stone-calendar/card.json"),
    source: include_str!("../references/xmage/cards/stone-calendar/source.java"),
    scenario_manifest: include_str!("../references/xmage/cards/stone-calendar/scenarios.json"),
    live_reference: include_str!("../references/xmage/cards/stone-calendar/live.json"),
    adapter_source: include_str!("../xmage-adapter/src/CicGeneratedStoneCalendarTest.java"),
    adapter_guidance: include_str!("../references/xmage/cards/stone-calendar/adapter-guidance.md"),
    definition: stone_calendar::definition,
};

static EXPLORATION: CardBundle = CardBundle {
    metadata_json: include_str!("../references/xmage/cards/exploration/card.json"),
    source: include_str!("../references/xmage/cards/exploration/source.java"),
    scenario_manifest: include_str!("../references/xmage/cards/exploration/scenarios.json"),
    live_reference: include_str!("../references/xmage/cards/exploration/live.json"),
    adapter_source: include_str!("../xmage-adapter/src/CicGeneratedExplorationTest.java"),
    adapter_guidance: include_str!("../references/xmage/cards/exploration/adapter-guidance.md"),
    definition: exploration::definition,
};

static GROVE_OF_THE_BURNWILLOWS: CardBundle = CardBundle {
    metadata_json: include_str!("../references/xmage/cards/grove-of-the-burnwillows/card.json"),
    source: include_str!("../references/xmage/cards/grove-of-the-burnwillows/source.java"),
    scenario_manifest: include_str!(
        "../references/xmage/cards/grove-of-the-burnwillows/scenarios.json"
    ),
    live_reference: include_str!("../references/xmage/cards/grove-of-the-burnwillows/live.json"),
    adapter_source: include_str!("../xmage-adapter/src/CicGeneratedGroveOfTheBurnwillowsTest.java"),
    adapter_guidance: include_str!(
        "../references/xmage/cards/grove-of-the-burnwillows/adapter-guidance.md"
    ),
    definition: grove_of_the_burnwillows::definition,
};

static ARID_MESA: CardBundle = CardBundle {
    metadata_json: include_str!("../references/xmage/cards/arid-mesa/card.json"),
    source: include_str!("../references/xmage/cards/arid-mesa/source.java"),
    scenario_manifest: include_str!("../references/xmage/cards/arid-mesa/scenarios.json"),
    live_reference: include_str!("../references/xmage/cards/arid-mesa/live.json"),
    adapter_source: include_str!("../xmage-adapter/src/CicGeneratedAridMesaTest.java"),
    adapter_guidance: include_str!("../references/xmage/cards/arid-mesa/adapter-guidance.md"),
    definition: arid_mesa::definition,
};

static BLOODSTAINED_MIRE: CardBundle = CardBundle {
    metadata_json: include_str!("../references/xmage/cards/bloodstained-mire/card.json"),
    source: include_str!("../references/xmage/cards/bloodstained-mire/source.java"),
    scenario_manifest: include_str!("../references/xmage/cards/bloodstained-mire/scenarios.json"),
    live_reference: include_str!("../references/xmage/cards/bloodstained-mire/live.json"),
    adapter_source: include_str!("../xmage-adapter/src/CicGeneratedBloodstainedMireTest.java"),
    adapter_guidance: include_str!(
        "../references/xmage/cards/bloodstained-mire/adapter-guidance.md"
    ),
    definition: bloodstained_mire::definition,
};

static MISTY_RAINFOREST: CardBundle = CardBundle {
    metadata_json: include_str!("../references/xmage/cards/misty-rainforest/card.json"),
    source: include_str!("../references/xmage/cards/misty-rainforest/source.java"),
    scenario_manifest: include_str!("../references/xmage/cards/misty-rainforest/scenarios.json"),
    live_reference: include_str!("../references/xmage/cards/misty-rainforest/live.json"),
    adapter_source: include_str!("../xmage-adapter/src/CicGeneratedMistyRainforestTest.java"),
    adapter_guidance: include_str!(
        "../references/xmage/cards/misty-rainforest/adapter-guidance.md"
    ),
    definition: misty_rainforest::definition,
};

static SCALDING_TARN: CardBundle = CardBundle {
    metadata_json: include_str!("../references/xmage/cards/scalding-tarn/card.json"),
    source: include_str!("../references/xmage/cards/scalding-tarn/source.java"),
    scenario_manifest: include_str!("../references/xmage/cards/scalding-tarn/scenarios.json"),
    live_reference: include_str!("../references/xmage/cards/scalding-tarn/live.json"),
    adapter_source: include_str!("../xmage-adapter/src/CicGeneratedScaldingTarnTest.java"),
    adapter_guidance: include_str!("../references/xmage/cards/scalding-tarn/adapter-guidance.md"),
    definition: scalding_tarn::definition,
};

static VERDANT_CATACOMBS: CardBundle = CardBundle {
    metadata_json: include_str!("../references/xmage/cards/verdant-catacombs/card.json"),
    source: include_str!("../references/xmage/cards/verdant-catacombs/source.java"),
    scenario_manifest: include_str!("../references/xmage/cards/verdant-catacombs/scenarios.json"),
    live_reference: include_str!("../references/xmage/cards/verdant-catacombs/live.json"),
    adapter_source: include_str!("../xmage-adapter/src/CicGeneratedVerdantCatacombsTest.java"),
    adapter_guidance: include_str!(
        "../references/xmage/cards/verdant-catacombs/adapter-guidance.md"
    ),
    definition: verdant_catacombs::definition,
};

static WINDSWEPT_HEATH: CardBundle = CardBundle {
    metadata_json: include_str!("../references/xmage/cards/windswept-heath/card.json"),
    source: include_str!("../references/xmage/cards/windswept-heath/source.java"),
    scenario_manifest: include_str!("../references/xmage/cards/windswept-heath/scenarios.json"),
    live_reference: include_str!("../references/xmage/cards/windswept-heath/live.json"),
    adapter_source: include_str!("../xmage-adapter/src/CicGeneratedWindsweptHeathTest.java"),
    adapter_guidance: include_str!("../references/xmage/cards/windswept-heath/adapter-guidance.md"),
    definition: windswept_heath::definition,
};

static WOODED_FOOTHILLS: CardBundle = CardBundle {
    metadata_json: include_str!("../references/xmage/cards/wooded-foothills/card.json"),
    source: include_str!("../references/xmage/cards/wooded-foothills/source.java"),
    scenario_manifest: include_str!("../references/xmage/cards/wooded-foothills/scenarios.json"),
    live_reference: include_str!("../references/xmage/cards/wooded-foothills/live.json"),
    adapter_source: include_str!("../xmage-adapter/src/CicGeneratedWoodedFoothillsTest.java"),
    adapter_guidance: include_str!(
        "../references/xmage/cards/wooded-foothills/adapter-guidance.md"
    ),
    definition: wooded_foothills::definition,
};

static PRISMATIC_VISTA: CardBundle = CardBundle {
    metadata_json: include_str!("../references/xmage/cards/prismatic-vista/card.json"),
    source: include_str!("../references/xmage/cards/prismatic-vista/source.java"),
    scenario_manifest: include_str!("../references/xmage/cards/prismatic-vista/scenarios.json"),
    live_reference: include_str!("../references/xmage/cards/prismatic-vista/live.json"),
    adapter_source: include_str!("../xmage-adapter/src/CicGeneratedPrismaticVistaTest.java"),
    adapter_guidance: include_str!("../references/xmage/cards/prismatic-vista/adapter-guidance.md"),
    definition: prismatic_vista::definition,
};

static KARPLUSAN_FOREST: CardBundle = CardBundle {
    metadata_json: include_str!("../references/xmage/cards/karplusan-forest/card.json"),
    source: include_str!("../references/xmage/cards/karplusan-forest/source.java"),
    scenario_manifest: include_str!("../references/xmage/cards/karplusan-forest/scenarios.json"),
    live_reference: include_str!("../references/xmage/cards/karplusan-forest/live.json"),
    adapter_source: include_str!("../xmage-adapter/src/CicGeneratedKarplusanForestTest.java"),
    adapter_guidance: include_str!(
        "../references/xmage/cards/karplusan-forest/adapter-guidance.md"
    ),
    definition: karplusan_forest::definition,
};

static CITY_OF_BRASS: CardBundle = CardBundle {
    metadata_json: include_str!("../references/xmage/cards/city-of-brass/card.json"),
    source: include_str!("../references/xmage/cards/city-of-brass/source.java"),
    scenario_manifest: include_str!("../references/xmage/cards/city-of-brass/scenarios.json"),
    live_reference: include_str!("../references/xmage/cards/city-of-brass/live.json"),
    adapter_source: include_str!("../xmage-adapter/src/CicGeneratedCityOfBrassTest.java"),
    adapter_guidance: include_str!("../references/xmage/cards/city-of-brass/adapter-guidance.md"),
    definition: city_of_brass::definition,
};

static COMMAND_TOWER: CardBundle = CardBundle {
    metadata_json: include_str!("../references/xmage/cards/command-tower/card.json"),
    source: include_str!("../references/xmage/cards/command-tower/source.java"),
    scenario_manifest: include_str!("../references/xmage/cards/command-tower/scenarios.json"),
    live_reference: include_str!("../references/xmage/cards/command-tower/live.json"),
    adapter_source: include_str!("../xmage-adapter/src/CicGeneratedCommandTowerTest.java"),
    adapter_guidance: include_str!("../references/xmage/cards/command-tower/adapter-guidance.md"),
    definition: command_tower::definition,
};

static FOREST: CardBundle = CardBundle {
    metadata_json: include_str!("../references/xmage/cards/forest/card.json"),
    source: include_str!("../references/xmage/cards/forest/source.java"),
    scenario_manifest: include_str!("../references/xmage/cards/forest/scenarios.json"),
    live_reference: include_str!("../references/xmage/cards/forest/live.json"),
    adapter_source: include_str!("../xmage-adapter/src/CicGeneratedForestTest.java"),
    adapter_guidance: include_str!("../references/xmage/cards/forest/adapter-guidance.md"),
    definition: forest::definition,
};

static MOUNTAIN: CardBundle = CardBundle {
    metadata_json: include_str!("../references/xmage/cards/mountain/card.json"),
    source: include_str!("../references/xmage/cards/mountain/source.java"),
    scenario_manifest: include_str!("../references/xmage/cards/mountain/scenarios.json"),
    live_reference: include_str!("../references/xmage/cards/mountain/live.json"),
    adapter_source: include_str!("../xmage-adapter/src/CicGeneratedMountainTest.java"),
    adapter_guidance: include_str!("../references/xmage/cards/mountain/adapter-guidance.md"),
    definition: mountain::definition,
};

static SOL_RING: CardBundle = CardBundle {
    metadata_json: include_str!("../references/xmage/cards/sol-ring/card.json"),
    source: include_str!("../references/xmage/cards/sol-ring/source.java"),
    scenario_manifest: include_str!("../references/xmage/cards/sol-ring/scenarios.json"),
    live_reference: include_str!("../references/xmage/cards/sol-ring/live.json"),
    adapter_source: include_str!("../xmage-adapter/src/CicGeneratedSolRingTest.java"),
    adapter_guidance: include_str!("../references/xmage/cards/sol-ring/adapter-guidance.md"),
    definition: sol_ring::definition,
};

static LOTUS_PETAL: CardBundle = CardBundle {
    metadata_json: include_str!("../references/xmage/cards/lotus-petal/card.json"),
    source: include_str!("../references/xmage/cards/lotus-petal/source.java"),
    scenario_manifest: include_str!("../references/xmage/cards/lotus-petal/scenarios.json"),
    live_reference: include_str!("../references/xmage/cards/lotus-petal/live.json"),
    adapter_source: include_str!("../xmage-adapter/src/CicGeneratedLotusPetalTest.java"),
    adapter_guidance: include_str!("../references/xmage/cards/lotus-petal/adapter-guidance.md"),
    definition: lotus_petal::definition,
};

static TAIGA: CardBundle = CardBundle {
    metadata_json: include_str!("../references/xmage/cards/taiga/card.json"),
    source: include_str!("../references/xmage/cards/taiga/source.java"),
    scenario_manifest: include_str!("../references/xmage/cards/taiga/scenarios.json"),
    live_reference: include_str!("../references/xmage/cards/taiga/live.json"),
    adapter_source: include_str!("../xmage-adapter/src/CicGeneratedTaigaTest.java"),
    adapter_guidance: include_str!("../references/xmage/cards/taiga/adapter-guidance.md"),
    definition: taiga::definition,
};

static THRAN_DYNAMO: CardBundle = CardBundle {
    metadata_json: include_str!("../references/xmage/cards/thran-dynamo/card.json"),
    source: include_str!("../references/xmage/cards/thran-dynamo/source.java"),
    scenario_manifest: include_str!("../references/xmage/cards/thran-dynamo/scenarios.json"),
    live_reference: include_str!("../references/xmage/cards/thran-dynamo/live.json"),
    adapter_source: include_str!("../xmage-adapter/src/CicGeneratedThranDynamoTest.java"),
    adapter_guidance: include_str!("../references/xmage/cards/thran-dynamo/adapter-guidance.md"),
    definition: thran_dynamo::definition,
};

static MANA_CONFLUENCE: CardBundle = CardBundle {
    metadata_json: include_str!("../references/xmage/cards/mana-confluence/card.json"),
    source: include_str!("../references/xmage/cards/mana-confluence/source.java"),
    scenario_manifest: include_str!("../references/xmage/cards/mana-confluence/scenarios.json"),
    live_reference: include_str!("../references/xmage/cards/mana-confluence/live.json"),
    adapter_source: include_str!("../xmage-adapter/src/CicGeneratedManaConfluenceTest.java"),
    adapter_guidance: include_str!("../references/xmage/cards/mana-confluence/adapter-guidance.md"),
    definition: mana_confluence::definition,
};

static BIRDS_OF_PARADISE: CardBundle = CardBundle {
    metadata_json: include_str!("../references/xmage/cards/birds-of-paradise/card.json"),
    source: include_str!("../references/xmage/cards/birds-of-paradise/source.java"),
    scenario_manifest: include_str!("../references/xmage/cards/birds-of-paradise/scenarios.json"),
    live_reference: include_str!("../references/xmage/cards/birds-of-paradise/live.json"),
    adapter_source: include_str!("../xmage-adapter/src/CicGeneratedBirdsOfParadiseTest.java"),
    adapter_guidance: include_str!(
        "../references/xmage/cards/birds-of-paradise/adapter-guidance.md"
    ),
    definition: birds_of_paradise::definition,
};

static NATURES_LORE: CardBundle = CardBundle {
    metadata_json: include_str!("../references/xmage/cards/natures-lore/card.json"),
    source: include_str!("../references/xmage/cards/natures-lore/source.java"),
    scenario_manifest: include_str!("../references/xmage/cards/natures-lore/scenarios.json"),
    live_reference: include_str!("../references/xmage/cards/natures-lore/live.json"),
    adapter_source: include_str!("../xmage-adapter/src/CicGeneratedNaturesLoreTest.java"),
    adapter_guidance: include_str!("../references/xmage/cards/natures-lore/adapter-guidance.md"),
    definition: natures_lore::definition,
};

static THREE_VISITS: CardBundle = CardBundle {
    metadata_json: include_str!("../references/xmage/cards/three-visits/card.json"),
    source: include_str!("../references/xmage/cards/three-visits/source.java"),
    scenario_manifest: include_str!("../references/xmage/cards/three-visits/scenarios.json"),
    live_reference: include_str!("../references/xmage/cards/three-visits/live.json"),
    adapter_source: include_str!("../xmage-adapter/src/CicGeneratedThreeVisitsTest.java"),
    adapter_guidance: include_str!("../references/xmage/cards/three-visits/adapter-guidance.md"),
    definition: three_visits::definition,
};

static RAMPANT_GROWTH: CardBundle = CardBundle {
    metadata_json: include_str!("../references/xmage/cards/rampant-growth/card.json"),
    source: include_str!("../references/xmage/cards/rampant-growth/source.java"),
    scenario_manifest: include_str!("../references/xmage/cards/rampant-growth/scenarios.json"),
    live_reference: include_str!("../references/xmage/cards/rampant-growth/live.json"),
    adapter_source: include_str!("../xmage-adapter/src/CicGeneratedRampantGrowthTest.java"),
    adapter_guidance: include_str!("../references/xmage/cards/rampant-growth/adapter-guidance.md"),
    definition: rampant_growth::definition,
};

static FARSEEK: CardBundle = CardBundle {
    metadata_json: include_str!("../references/xmage/cards/farseek/card.json"),
    source: include_str!("../references/xmage/cards/farseek/source.java"),
    scenario_manifest: include_str!("../references/xmage/cards/farseek/scenarios.json"),
    live_reference: include_str!("../references/xmage/cards/farseek/live.json"),
    adapter_source: include_str!("../xmage-adapter/src/CicGeneratedFarseekTest.java"),
    adapter_guidance: include_str!("../references/xmage/cards/farseek/adapter-guidance.md"),
    definition: farseek::definition,
};

static MOX_DIAMOND: CardBundle = CardBundle {
    metadata_json: include_str!("../references/xmage/cards/mox-diamond/card.json"),
    source: include_str!("../references/xmage/cards/mox-diamond/source.java"),
    scenario_manifest: include_str!("../references/xmage/cards/mox-diamond/scenarios.json"),
    live_reference: include_str!("../references/xmage/cards/mox-diamond/live.json"),
    adapter_source: include_str!("../xmage-adapter/src/CicGeneratedMoxDiamondTest.java"),
    adapter_guidance: include_str!("../references/xmage/cards/mox-diamond/adapter-guidance.md"),
    definition: mox_diamond::definition,
};

static SPIRE_GARDEN: CardBundle = CardBundle {
    metadata_json: include_str!("../references/xmage/cards/spire-garden/card.json"),
    source: include_str!("../references/xmage/cards/spire-garden/source.java"),
    scenario_manifest: include_str!("../references/xmage/cards/spire-garden/scenarios.json"),
    live_reference: include_str!("../references/xmage/cards/spire-garden/live.json"),
    adapter_source: include_str!("../xmage-adapter/src/CicGeneratedSpireGardenTest.java"),
    adapter_guidance: include_str!("../references/xmage/cards/spire-garden/adapter-guidance.md"),
    definition: spire_garden::definition,
};
