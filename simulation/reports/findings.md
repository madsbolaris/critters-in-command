# Measured policy changes

[Reports](README.md) · [Source data](oracle/findings.jsonl) · [Bello audit](research/bello/mulligan-oracle-audit.md#changes-tried-from-the-gap-data) · [Baylen audit](research/baylen/baylen-oracle-audit.md)

Negative deltas mean earlier wins. Bello deltas compare the reported 9,999-game means on the legacy runtime. Baylen deltas use paired planner games. A dash means the comparison or standard error was unavailable. Verdicts apply to the measured revision.

## Bello

| ID | Change | Verdict | Games | Delta | SE |
|---|---|---|---|---|---|
| B01 | Moonsilver Key: rank mana artifacts by `{T}` yield, then lowest mana value | rejected | 9999 | +0.0060 | - |
| B02 | Discard fallback: highest mana value nonland card instead of the oldest card | rejected | 9999 | +0.0121 | - |
| B03 | Horizon of Progress as a mana source (Critic A, round 1) | adopted | 9999 | -0.0366 | - |
| B04 | Tutor picks (Key, Inventors' Fair, search-to-hand) ranked by the hand model's card weight | rejected | 9999 | +0.0017 | - |
| B05 | Key: Forsaken Monument ranks above Coveted Jewel | adopted | 9999 | -0.0150 | - |
| B06 | Land: play Urza's Saga first only when no land is in play (`CIC_SAGA_ARM` experiment) | rejected | - | - | - |
| B07 | Cleanup discard: per-card score table fit on the gap discard decisions (`scripts/discard_table.py`, `src/goldfish/discard_table.rs`; shrunk mean, k = 5, of each card's centred win turn when discarded); discard the lowest score when below the default pick | adopted | 9999 | -0.0103 | - |
| B08 | Yavimaya counts {G} in the land ranking (Critic B 4a, `land_mana_profile` read only the card's own mana abilities) | superseded | - | - | - |
| B09 | Land drop: first Forest (Forest-typed land, Yavimaya, or a fetch that finds one) just below "enters untapped" while no Forest is controlled and Utopia Sprawl is in hand or library | adopted | 9999 | -0.0120 | - |
| B10 | Cast oracle hook moved before mana is tapped (Critic A round 2, finding 1) | fixed | - | - | - |
| B11 | Jeska's Will / Commune cast early (Critic A round 2, finding 2) | rejected | - | - | - |
| B12 | Finale of Devastation as tutor: hold for min X 3 / 5 (Critic B finding 5) | rejected | - | - | - |
| B13 | Engine-first tier: Cosmic Cube, Blinkmoth Urn, Mole Module, Stone Calendar cast before ramp (with Immortal Sun / Forsaken Monument) | adopted | 9999 | -0.0644 | - |
| B14 | Mana planner: sacrifice-for-mana sources (Lotus Petal) and Urza's Saga planned after the other renewable sources | adopted | 9999 | -0.0059 | - |
| B15 | Cosmic Cube top six: the best opening-hand-model weight instead of the highest mana value | rejected | - | - | - |
| B16 | Every tutor (Moonsilver Key, free Demonic Tutor, Inventors' Fair, search-to-hand, Gamble, Finale's pick, ...) takes Forsaken Monument whenever it is a candidate, else The Immortal Sun (`preferred_tutor_pick`; Gamble's lethal-burn pick exempt) | adopted | 9999 | -0.0433 | - |
| B17 | Etali, Primal Conqueror joins the engine-first cast tier (`is_engine_first_card`; mana value 7, so it was cast first within the tier until Mole Module was moved ahead of it in 62a2812) | adopted | 9999 | -0.0078 | - |
| B18 | Thran Dynamo and Blinkmoth Urn cast before Bello while Bello is in the command zone (`is_before_commander_card`, both cast sites; in oracle mode they lead the candidates, so option 0 stays the policy's pick) | adopted | 9999 | -0.0092 | - |
| B19 | Mole Module first within the engine-first tier (before the higher mana value engines) | adopted | - | - | - |
| B20 | Four cast-order rules: Rings of Brighthearth never cast (`cast_priority_order` drops it); Ghalta, Stampede Tyrant moved just before Etali when Etali would come first; Coveted Jewel and Bonehoard Dracosaur join Thran Dynamo / Blinkmoth Urn in `is_before_commander_card` | adopted | 9999 | -0.0218 | - |
| B21 | The One Ring and / or Sol Ring cast before Bello (`is_before_commander_card`) | rejected | - | - | - |

## Baylen

| ID | Change | Verdict | Games | Delta | SE |
|---|---|---|---|---|---|
| T01 | Allow attacker draws and pump only for lethal vs p24 | superseded | 2000 | -0.2280 | 0.025 |
| T02 | Pump only for lethal vs always with attacker draws | adopted | 2000 | -0.0480 | 0.017 |
| T03 | Protect lethal attacks from token draws vs catt | adopted | 7599 | -0.0200 | 0.002 |
| T04 | Guarded attacker draws and lethal pump vs slice 43 | adopted | 7598 | -0.3470 | 0.011 |
