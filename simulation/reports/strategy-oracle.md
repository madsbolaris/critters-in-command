# Goldfish strategy and oracle coverage

[Bello](#bello) · [Baylen](#baylen) · [Decisions](#decision-coverage) · [Experiments](#historical-experiments) · [Run a matrix](#run-a-matrix) · [Run log](#run-log)

Scope: the two compiled player lists at `f1e8683`. Each row gives a proposed play
and its payoff, not a claim of proven optimality. The goal is the earliest win
against three passive opponents using only information available to the pilot.
Interaction rows explain the live-table use so a goldfish hold is distinguishable
from a missing proactive line.

**Implemented** rates the named strategy in the [verified planner](../src/goldfish/planner/mod.rs):
**Yes** = the stated rule or automatic interaction is present; **Partial** = a
simpler rule, only one mode, or missing sequencing; **No** = no policy for that
play; **Held** = deliberately unused against passive opponents. P numbers refer
to the [policy audit](shortcut-audit.md). [Card support](planner-coverage.md)
only establishes that the engine can handle the card.

**Oracle** is scoped to the decision after the code. **L** = Bello's [legacy
line search](oracle-line-analysis.md); **G** = legacy [decision gap and follow-up
experiments](mulligan-oracle-audit.md); **T** = Baylen [policy comparison](baylen-oracle-audit.md),
not an oracle search. **Group** means the decision class was tested, not that
this card was individually tested. **None** = no documented card-specific test
of this play. Even a measured cast order says nothing about alternative uses
of the same card. Neither current deck has exhaustive verified-planner search.

## Bello

[Dumpster Dig](<../../decks/Dumpster Diving/Dumpster Dig/decklist.txt>) · 92 distinct cards, 100 copies.
Prioritize the red and green for Bello, then turn non-Equipment artifacts and
non-Aura enchantments of mana value four or more into hasty attackers. On
Bello's turn a tapped mana rock can cost an attack and a card. Compare the
spell it funds with hitting first and spending mana in the second main phase.

| Qty | Card | Ideal play and interactions | Implemented | Oracle |
|---:|---|---|---|---|
| 1 | Abrade | Save for an artifact that stops activated abilities or a small blocker denying Bello draws. | Held P10 | None |
| 1 | Aggravated Assault | Attack first, then use five mana to untap Bello's animated rocks and attack again; reserve red for repeats. | Partial P32: extra combats, no chain planning | G: Rings copy |
| 1 | Akroma's Memorial | Deploy before combat so Dinosaurs gain haste and evasive attackers connect for Bello draws. | Yes: static combat effects | None |
| 1 | Arid Mesa | Fetch Taiga for green ramp and Bello's red; use Mountain if green is covered and another fetch needs Taiga. | Partial P4/P7: no fetch reservation | Group G: fetch timing |
| 1 | Beast Within | Remove a lock piece; in a race consider turning an expendable Treasure into a Beast before the next attack. | Held P10 | None |
| 1 | Belbe's Portal | Name Dinosaur with expensive Dinosaurs in hand; put Ghalta in first to deploy the rest. | No P46: Raccoon, activation held | None |
| 1 | Bello, Bard of the Brambles | Resolve before sending four-mana engines into combat; lead with Dynamo when it can still fund Bello. | Yes P3/P56 | G: commander order; L: hold |
| 1 | Birds of Paradise | Fix the missing commander color on turn one; preserve as a Flail carrier when land mana suffices. | Partial P5: generic mana use | L: hold candidate |
| 1 | Blinkmoth Urn | Cast before Bello when it accelerates the next turn; build artifacts with Stash and attack to tap it before opponents benefit. | Partial P3: early cast, no denial planning | G: engine tier |
| 1 | Bloodstained Mire | Find Taiga or Stomping Ground to turn a Mountain search into green access for Nature's Lore. | Yes P4/P7 | Group G: fetch timing |
| 1 | Bonehoard Dracosaur | Accelerate into it before Bello for more upkeeps; spend temporary exile permissions before hand cards. | Partial P3/P29: exiled spells limited | G: commander order |
| 1 | Bootleggers' Stash | Bank spare land taps before each untap; spend Treasures to leave animated rocks free to attack. | Partial: no general off-turn banking | None |
| 1 | Boseiju, Who Endures | Play for early green unless channel is needed to remove a lock; Yavimaya can supply green instead. | Partial P11: land only | L: land choice |
| 1 | Burgeoning | Lead with extra lands in hand to accelerate Bello from opponents' land drops. | Held P55: no opposing drops | None |
| 1 | Chaos Warp | Clear a permanent preventing combat or rescue an engine targeted by exile when the replacement risk is acceptable. | Held P10 | None |
| 1 | City of Brass | Use for missing colors, then prefer painless sources to preserve life for The One Ring. | Partial P12: no long-term life budget | None |
| 1 | Coercive Portal | With Bello, count the immediate attack against the risk of a carnage vote; exploit indestructibility on your turn. | No P43: never cast | G: force cast |
| 1 | Command Beacon | Keep as colorless mana until commander tax blocks a Bello recast, then sacrifice to bypass tax. | Partial P11: mana only | None |
| 1 | Command Tower | Fill whichever of red or green the other lands cannot supply for Bello. | Yes P7 | Group L: lands |
| 1 | Commune with Dinosaurs | Dig for a missing land before the drop, otherwise select a deployable Dinosaur for Manual or Amulet. | Partial P15: last resort | G: early cast gate |
| 1 | Conqueror's Flail | Equip before committing to a winning combat; favor an evasive attacker or Bello for commander damage. | Partial P35: generic target | G: equip target |
| 1 | Cosmic Cube | Play before attacking; send a large Dinosaur to raise the free-cast ceiling and take an engine that helps now. | Partial P36: ranked hit | G: top six and cast order |
| 1 | Coveted Jewel | Refill before Bello if three mana can immediately follow; otherwise compare tapping it with attacking for a fourth draw. | Partial P3/P5: no theft planning | L/G: cast order |
| 1 | Cragcrown Pathway | Choose the missing color for the next two turns; lean green for ramp if red is secured. | Partial P7: current demand | None: face A/B only |
| 1 | Deflecting Swat | While Bello is out, redirect targeted removal away from him before combat. | Held P10 | None |
| 1 | Displaced Dinosaurs | Resolve before historic permanents, especially cheap artifacts Bello cannot animate; add Hammer for haste. | Partial: no historic sequencing | None |
| 1 | Etali, Primal Conqueror | Cheat in with Ghalta, cast useful hits and transform when poison closes the game. | Partial P42: own library only, no transform | G: cast tier |
| 1 | Exploration | Play while a second land drop unlocks a cast; save draw spells to sustain later extra drops. | Partial: extra drops only | None |
| 1 | Fanatic of Rhonas | Once Bello animates a four-power permanent tap for four green; eternalize after removal. | Partial P11: no eternalize | G: bottom choice only |
| 1 | Farseek | Find a Mountain dual for both colors when next turn needs Bello; leave a Forest for Lore. | Partial P4: immediate fixing | L: hold |
| 1 | Finale of Devastation | Tutor a creature that advances combat now; spend ten or more on X when haste and the team boost kill. | Partial P20: lethal projection, ranked tutor | G: tutor gate and X |
| 1 | Force of Vigor | Pitch a spare green card on an opponent's turn to remove locks before untapping into Bello. | Held P10 | None |
| 6 | Forest | Secure early green for Wild Growth and Nature's Lore, then use a fetch for red. | Yes P7 | L: land and search |
| 1 | Forsaken Monument | Cast before using Sol Ring or Dynamo and before attacking with Bello's colorless creatures. | Partial P3: early tier, payment may spend rocks | L/G: priority and tutors |
| 1 | Foundry Inspector | Play before a chain of artifacts; spend the generic discounts to fit another animated attacker this turn. | Partial: discounts, no chain valuation | None |
| 1 | Gamble | Tutor while the hand is large enough to dilute discard risk; favor a castable engine over stranded top end. | Partial P19: expected hand value | G: tutor choices |
| 1 | Garruk's Uprising | Resolve before four-power entries; exploit Bello's animation on your turn for draws and trample. | Partial: no draw-chain sequencing | None |
| 1 | Ghalta, Stampede Tyrant | Deploy ahead of Etali so the same entry puts Etali and other large creatures into play. | Yes P28/P3 | G: pair order |
| 1 | Grove of the Burnwillows | Use colorless with Monument when possible; avoid moving an opponent out of lethal range for colored mana. | Partial: no opponent-life pricing | None |
| 1 | Hammer of Purphoros | Give new Dinosaurs haste; convert excess lands into attackers after reserving Assault mana. | Partial P18: idle activation | None |
| 1 | Hanweir Battlements | Grant haste to the strongest fresh threat when that closes combat, otherwise preserve mana. | Yes P33: projected lethal | Group L: activation gate |
| 1 | Heroic Intervention | Protect Bello and engines from a wipe, especially outside your turn when animation ends. | Held P10 | None |
| 1 | Horizon of Progress | Copy missing colors, use surplus mana to put in a land, then cash it in when flooded. | Partial P11: mana only | L/G: land choice |
| 1 | Inventors' Fair | Reach metalcraft with Treasures; tutor a castable engine once the land is expendable. | Yes P13: idle tutor | G: tutor ranking |
| 1 | Jeska's Will | With Bello out take both modes; preserve enough colored mana to use the exiled hits. | Partial P29: exile mode only | G: early cast gate |
| 1 | Karplusan Forest | Take painless colorless with Monument, paying life only for missing commander colors. | Partial: generic payment | None |
| 1 | Krosan Grip | Use split second on artifact or enchantment locks before the Bello turn. | Held P10 | None |
| 1 | Lotus Petal | Keep for a color bottleneck or a turn saved on Bello; spend renewable mana first. | Partial: solver penalizes sacrifice | L/G: hold and payment |
| 1 | Mana Confluence | Unlock multicolor casts now, switching to painless sources once both colors are covered. | Partial P7: demand-based | L: land choice |
| 1 | Misty Rainforest | Fetch a Forest dual for red and a legal Utopia Sprawl target. | Yes P4/P7 | Group G: fetch timing |
| 1 | Mole Module | Deploy before other engines, attack with Bello and put the best permanent from the mill onto the battlefield. | Partial P40: crew held | G: cast order |
| 1 | Monster Manual | Use the adventure to find a creature if short; put Ghalta or Etali in before combat with haste. | Partial P39: no adventure | None |
| 1 | Moonsilver Key | Find a mana artifact such as Monument with a developed board, or a basic to fix a missed land drop. | Yes P13 | G: tutor ranking |
| 4 | Mountain | Complete Bello's red after early green; preserve a second red for Assault. | Partial P7: current demand | L: land and search |
| 1 | Mystic Forge | Cast legal top cards first, exile dead tops on other turns and reuse with Unwinding Clock. | Partial P31: restricted top casts | None |
| 1 | Nature's Lore | Find untapped Taiga for red or Forest for Sprawl; spend the new mana this main phase. | Yes P4/P56 | Group L: search |
| 1 | Nevinyrral's Disk | Activate on your turn with Bello protecting animated engines; account for losing Bello himself. | Held P17 | None |
| 1 | Prismatic Vista | Fetch the missing basic, preferring Forest when Sprawl needs a target. | Yes P4/P7 | Group G: fetch timing |
| 1 | Quicksilver Amulet | Put the biggest otherwise unaffordable creature in, ideally Ghalta with more creatures in hand. | Partial P18: mana value first | Group G: put targets |
| 1 | Rampant Growth | Secure the missing basic a turn before Bello; use untapped ramp instead when mana is needed now. | Partial P4: no sequencing comparison | L: hold |
| 1 | Reckless Handling | Search a castable artifact with enough cards to absorb discard risk; include artifact-discard damage in lethal math. | Partial P19 | Group G: tutor |
| 1 | Ring of Three Wishes | Spend idle mana on the missing engine or finisher; untap with Clock for another search. | Partial P13: highest-value pick | Group G: tutor |
| 1 | Rings of Brighthearth | Copy fetch or Assault activations if the extra land or combat beats deploying another threat. | Partial P37: copies supported, normal cast skipped | G: copies and cast suppression |
| 1 | Scalding Tarn | Find a Mountain dual to supply green for a ramp start. | Yes P4/P7 | Group G: fetch timing |
| 1 | Sokenzan, Crucible of Defiance | Use as red early or channel for the final hasty attackers before an Assault chain. | Partial P11: land only | None |
| 1 | Sol Ring | Accelerate artifacts or Bello's generic cost; exploit Monument before tapping when feasible. | Partial: no deliberate Monument float | G: commander order |
| 1 | Spire Garden | Play while two opponents remain so it enters untapped and fixes both colors. | Partial P7: no elimination forecast | None |
| 1 | Stomping Ground | Pay life when untapped mana unlocks a play, otherwise conserve life for Ring draws. | Partial P7: pays when survivable | G: shock timing |
| 1 | Stone Calendar | Lead an artifact chain with the discount and attack with it once Bello is active. | Yes P3 | G: engine tier |
| 1 | Subterranean Tremors | Clear blockers before combat; at high X weigh losing artifacts against an extra body and Bello's protection. | Held P10 | None |
| 1 | Taiga | Fetch for untapped dual access and a Forest for Sprawl without paying shock life. | Yes P4/P7 | L: land and search |
| 1 | The Immortal Sun | Resolve before other spells and combat for the discount, anthem and future draws. | Yes P3 | L/G: priority and tutors |
| 1 | The Mightstone and Weakstone | Draw two against passive seats; spend its restricted mana on artifacts rather than Bello. | Yes P14 | L: demotion rejected |
| 1 | The One Ring | Attack on Bello's turn; draw between turns with Clock, respecting burden and library size. | Yes P30: life and library floors | G: cast order |
| 1 | Thran Dynamo | Cast before Bello if it can bridge into him; attack instead of tapping when the cast can wait. | Partial P3/P5 | G: commander order |
| 1 | Three Visits | Fetch an untapped Forest dual to cast Bello or deploy a second ramp spell immediately. | Yes P4/P56 | Group L: search |
| 1 | Tibalt's Trickery | In goldfish only, counter expendable fodder for a chance at a large hit when normal development stalls. | Partial P41: restricted flip | None |
| 1 | Trading Post | Cash spare artifact tokens into draws or sacrifice a Goat to recover a key artifact. | Partial P18: fixed mode order | None |
| 1 | Trumpeting Carnosaur | Cheat in for discover; use the discard mode only if removing a blocker is worth the lost body. | Partial P21: no discard mode | L/G: hold and discover |
| 1 | Tyrranax Rex | Close immediately with haste and trample; deploy draw or discount engines first if not lethal. | Partial P3: no poison planning | L: engine first |
| 1 | Untimely Malfunction | Redirect removal or disable two blockers to secure Bello draws. | Held P10 | None |
| 1 | Unwinding Clock | Pair with Ring and Forge to reuse taps on each opponent's turn. | Yes P30/P31 | None |
| 1 | Urza's Saga | Float mana or make a Construct before chapter III; take Sol Ring, then Key when it unlocks Dynamo. | Partial P34: no response to III | G: land, payment, target |
| 1 | Utopia Sprawl | Enchant an untapped Forest and name the color most needed by hand and commander. | Yes P16 | G: color and Aura target |
| 1 | Vandalblast | Overload to remove opposing artifacts without sacrificing Bello's board. | Held P10 | None |
| 1 | Vaultborn Tyrant | Put down before other large creatures so each qualifying entry gains life and draws. | Partial P27: triggers, no chain planning | None |
| 1 | Verdant Catacombs | Fetch an untapped Forest dual to cover red without disabling Sprawl. | Yes P4/P7 | Group G: fetch timing |
| 1 | Voltaic Key | Untap a tapped Dynamo or Jewel when the net mana pays for a waiting spell. | Yes P18 | G: untap target |
| 1 | Wild Growth | Enchant an untapped land and use the extra green immediately to keep ramping. | Yes P16 | Group G: Aura target |
| 1 | Windswept Heath | Fetch Taiga to get both colors and enable Forest-dependent spells. | Yes P4/P7 | Group G: fetch timing |
| 1 | Wooded Foothills | Take the best untapped Forest or Mountain for the next cast; conserve life where possible. | Partial P4: generic fixing | Group G: fetch timing |
| 1 | Yavimaya, Cradle of Growth | Turn utility lands into green sources and potential Sprawl targets while keeping their original abilities. | Yes: land types and mana | G: land ranking |

## Baylen

[Somebunny Brought the Whole Warren](<../../decks/Somebunny Is Having a Party/Somebunny Brought the Whole Warren/decklist.txt>) · 86 distinct cards, 100 copies.
Count tokens separately from creatures ready to attack. Two untapped tokens can
pay for one mana, three draw a card and four pump Baylen. Fresh tokens can pay
these costs even when they cannot attack. Check lethal by opponent before
spending attackers. [Off-turn actions](../src/goldfish/planner/ring.rs) currently
cover neither Baylen activations nor instant casts.

| Qty | Card | Ideal play and interactions | Implemented | Oracle |
|---:|---|---|---|---|
| 1 | Anointed Procession | Resolve before Hare Apparent chains; stack with Parallel Lives for four times the tokens. | Partial: doubling works, no sequence search | None |
| 1 | Arcane Signet | Fix the missing Baylen color and leave creatures untapped for combat or convoke. | Yes: mana solver | None |
| 1 | Arid Mesa | Find Savannah for green and white or Plateau for red and white, based on the other two sources. | Yes P4/P7 | None |
| 1 | Aura Shards | Resolve before a token burst to remove opposing artifacts and enchantments one by one. | Held P44 | None |
| 1 | Awaken the Woods | Cast after doublers; use fresh Dryads for Baylen now and green mana after untapping. | Partial P22: largest X, no follow-up budget | None |
| 1 | Baylen, the Haymaker | Spend Food and nonattackers first, draw into more makers, protect lethal attacks and pump for a kill; repeat on opposing turns. | Partial P24: no off-turn, multi-pump or joint planning | T: draw, pump, mana only |
| 1 | Birds of Paradise | Fix Baylen's missing pip early; later contribute to convoke or Jetmir's count. | Yes: mana, convoke and body | None |
| 1 | Boseiju, Who Endures | Play green early or hold channel against a lock that shuts off token abilities. | Partial P11: land only | None |
| 1 | Bountiful Promenade | Sequence before opponents die to keep untapped green and white for Hare chains. | Partial P7: current state only | None |
| 1 | Branchloft Pathway | Choose white for repeated Hares if green is secured; otherwise support early ramp. | Partial P7: immediate color demand | None |
| 1 | Brushland | Use colorless for generic costs when possible to preserve life for Sylvan Library. | Partial: no shared life budget | None |
| 1 | Burrowguard Mentor | Grow before combat with cheap bodies; convert the high power into a cheaper Great Henge. | Partial: power applies, no Henge sequencing | None |
| 1 | Cabaretti Charm | Use the anthem and trample to close, otherwise make two Citizens for Baylen; remove a blocker in live play. | Partial P38: untargeted modes | None |
| 1 | Caretaker's Talent | Spread token entries across turns for draws; copy a valuable creature token, then level for a wide finish. | Partial P48/P51: greedy levels, own turn | None |
| 1 | Cavern of Souls | Name Rabbit to support Baylen and the twelve Hares; reserve colored mana for matching creatures. | Yes P46: commander's first type | None |
| 1 | Chord of Calling | Convoke with fresh bodies for a key creature at end step or fetch Craterhoof before combat. | Partial P23: own main only | None |
| 1 | City of Brass | Complete red, green and white on schedule, avoiding unnecessary damage before Library draws. | Partial: generic payment | None |
| 1 | Claim Jumper | When behind, fetch Plains duals for color fixing and check if a second search still qualifies. | Held trigger: passive seats play no lands | None |
| 1 | Clever Concealment | Convoke to phase the board out in response to exile or a wipe. | Held P27 | None |
| 1 | Command Tower | Reserve the flexible pip for whichever Baylen color the other sources lack. | Yes P7 | None |
| 1 | Craterhoof Behemoth | Count ready attackers before committing; make more bodies first, then cast or tutor it for lethal. | Partial P27: no hold-for-lethal rule | None |
| 1 | Crop Rotation | Turn a spare land into Three Tree City or Nykthos once the board makes the exchange profitable. | No P44: never cast | None |
| 1 | Deflecting Swat | Redirect removal from Baylen or Jetmir with the commander in play. | Held P10 | None |
| 1 | Delighted Halfling | Accelerate Baylen with colored mana, saving unrestricted sources for nonlegendary Hares. | Yes: conditional mana | None |
| 1 | Eiganjo, Seat of the Empire | Play for white unless channel can remove a critical attacker or blocker. | Partial P27: channel held | None |
| 1 | Eladamri's Call | Tutor Jetmir with a wide board or a token engine when short on bodies, preferably before untapping. | Partial: no off-turn tutor | None |
| 1 | Enduring Vitality | Turn ready creatures into mana, then Vitalize for another use or attack; leave fresh tokens to Baylen. | Partial: no coordinated untap | None |
| 1 | Farmer Cotton | Maximize both Halflings and Food after a doubler; pay Baylen with Food first. | Partial P22/P24: no chain search | None |
| 1 | Finale of Devastation | Compare a small Jetmir tutor with X at least ten for haste and a team pump; include fresh tokens. | Partial P20: projected lethal and tutor ranking | None |
| 1 | Flawless Maneuver | Hold for a destroy effect and cast free with Baylen out; avoid wasting mana on an unthreatened board. | No: no reactive window | None |
| 1 | Flooded Strand | Fetch a Plains dual to complete missing green or red while retaining white. | Yes P4/P7 | None |
| 1 | For the Common Good | Copy the best token, including an offspring Warleader, and use protection before committing attackers. | Partial P53: highest power, largest X | None |
| 2 | Forest | Enable turn-one Sprawl or Birds; use the resulting acceleration to cover red and white. | Yes P7/P16 | None |
| 1 | Generous Gift | Remove an opposing lock when the Elephant matters less than reopening combat or token production. | Held P27 | None |
| 1 | Grand Crescendo | Hold up protection on a developed board; otherwise make Citizens before untapping. | Partial P22: main-phase X spell | None |
| 1 | Halo Fountain | Tap creatures via Baylen, then untap fifteen to win; otherwise recycle tapped creatures for cards or a Citizen. | Partial P52: postcombat only | None |
| 12 | Hare Apparent | Establish the first Hare cheaply; play later copies after doublers or Panharmonicon, tapping new Rabbits to fund the next. | Partial P24/P27: no chain search | None: census only |
| 1 | Harvestrite Host | Play before Rabbits; put boosts on a ready attacker and trigger twice on multiple turns to draw. | Partial P48/P59: no off-turn setup | None: regression tested |
| 1 | Head of the Homestead | Deploy after a doubler for Rabbit entries, enabling Host draws and Baylen mana. | Partial: automatic triggers | None |
| 1 | Heroic Intervention | Save the token board and enchantments from a wipe rather than spending it proactively. | Held P10 | None |
| 1 | Hop to It | Create three Rabbits after Host or a doubler; convert directly to a Baylen draw when safe. | Partial: no order planning | None |
| 1 | Horizon Canopy | Use green or white early; cash in when flooded before a turn with spare mana. | Partial P27: no sacrifice draw | None |
| 1 | Impact Tremors | Play before multiplying entries; check noncombat kills before committing to combat. | Partial: damage works, no ordering rule | None |
| 1 | Jacked Rabbit | Aim for X at least five to draw via ravenous; boost its power before attacking to make more Rabbits. | Partial P22: largest affordable X | None |
| 1 | Jetmir, Nexus of Revels | Reach three, six or nine creatures before attacking; protect the nine-body double-strike kill from Baylen taps. | Partial P24: draw guard, incomplete pump valuation | T: lethal guard only |
| 1 | Karplusan Forest | Supply red for Baylen without consuming the white source needed for another Hare. | Yes: color solver | None |
| 1 | Mana Confluence | Cover the last missing pip for Baylen; switch to painless fixing when available. | Partial: no Library life planning | None |
| 1 | March of the Multitudes | Convoke end step with bodies that would otherwise untap unused; compare Baylen mana with direct convoke. | Partial P22: own main, fixed reservations | None |
| 1 | Misty Rainforest | Fetch Taiga or Savannah for the missing color and a Forest for Sprawl. | Yes P4/P7 | None |
| 1 | Nykthos, Shrine to Nyx | Count white devotion from Hares before paying two; spend the burst on a large X spell. | Partial P44: plain mana only | None |
| 1 | Panharmonicon | Resolve before multiple Hares or Craterhoof to double relevant entry triggers, then exploit both resolutions. | Partial: no setup valuation | None |
| 1 | Parallel Lives | Stack with Procession before a large X spell or Hare chain. | Partial: automatic doubling only | None |
| 1 | Path to Exile | Exile a blocker or engine when the opposing land is acceptable; consider converting a spare token into a basic. | Held P27 | None |
| 1 | Pawpatch Formation | In goldfish, draw and make Food to tap with Baylen; retain removal modes for live threats. | Partial P38: draw and Food only | None |
| 3 | Plains | Support repeated white costs and retain a target for basic searches. | Yes P7 | None |
| 1 | Plateau | Fetch untapped white and red when a green opener already covers the third color. | Yes P4/P7 | None |
| 1 | Pollen-Shield Hare | Use the adventure to boost a large attack, then cast the Hare from exile for the token anthem. | Partial P39: creature only | None |
| 1 | Raise the Past | Return several cheap Hares together for cross-counted entry triggers; wait if the graveyard is thin. | Partial P27: one target suffices | None |
| 1 | Reflecting Pool | Lead with a multicolor land so Pool supplies the second pip rather than stranding it alone. | Partial: source-aware, no future planning | None |
| 1 | Regal Bunnicorn | Grow with Food and creatures alike, then discount Great Henge or grant trample through Jetmir. | Partial: size, no sequencing | None |
| 1 | Sacred Foundry | Fetch for red and white; pay life only to unlock an immediate play. | Partial P7: pays when survivable | None |
| 1 | Savannah | Combine with a red source for Baylen, retaining Forest typing for Sprawl. | Yes P4/P7 | None |
| 1 | Second Harvest | Wait for a developed token board; copy Food and bodies before spending or sacrificing them. | Partial P27: two-token threshold | None |
| 1 | Secure the Wastes | Use spare mana on the last opponent's end step; untap with ready attackers and Baylen resources. | No off-turn play; P22 main-phase only | None |
| 1 | Seedborn Muse | Spend tokens on draws and mana before each untap; use instant makers and repeat on all opposing turns. | Partial: untaps work, no Baylen window | None |
| 1 | Skullclamp | Cash one-toughness tokens into cards before anthem effects, prioritizing bodies that cannot attack. | Yes P50: one-toughness rule | None |
| 1 | Sol Ring | Fund Procession or Panharmonicon early; keep colored lands available for Hares and Baylen. | Yes: generic payment | None |
| 1 | Spectator Seating | Play before the second knockout to retain untapped white and red. | Partial P7: no elimination forecast | None |
| 1 | Spire Garden | Secure the nonwhite commander colors early while two opponents remain. | Partial P7: current state only | None |
| 1 | Springleaf Parade | Make changelings after Host or Questcaller, then use ready tokens for any color and fresh ones for Baylen. | Partial P24: excludes mana tokens from spare pool | None |
| 1 | Stomping Ground | Fetch for green and red; pay two only if the immediate spell justifies it. | Partial P7: pays when survivable | None |
| 1 | Sungrass Prairie | Turn excess colorless mana from Sol Ring into green and white when needed. | No P44: filter not used | None |
| 1 | Swords to Plowshares | Exile a blocker when the extra damage outweighs the life granted. | Held P27 | None |
| 1 | Sylvan Library | Buy high-value cards with life; put weak cards back before a fetch shuffle. | Partial P26: valuation and life floor, no shuffle plan | None |
| 1 | Taiga | Fetch early for green and red while preserving white lands for Hares. | Yes P4/P7 | None |
| 1 | Temple Garden | Find with Three Visits and pay life when immediate white or green continues the chain. | Partial P4/P7: pays when survivable | None |
| 1 | The Great Henge | Discount with a large Bunnicorn, then cast nontoken Hares to draw and grow them. | Partial: no chain ordering | None |
| 1 | Three Tree City | Choose Rabbit and activate once the count beats the activation cost; spend on X or repeated Hares. | Partial P44/P46: paid mana unused | None |
| 1 | Three Visits | Find an untapped Forest dual that supplies Baylen's missing red or white. | Yes P4/P56 | None |
| 1 | Utopia Sprawl | Enchant an untapped Forest and name the most needed color, including the commander. | Yes P16 | None |
| 1 | Valley Questcaller | Land before distinct Rabbit entry events; use each scry to find the missing engine or payoff. | Partial P25: simple scry rule | None |
| 1 | Vitalize | Tap creatures for mana or Baylen draws first, reserve green, then untap to reuse bodies or attack. Hold if no profitable reset. | No: ordinary main-phase cast, no benefit check | None |
| 1 | Warren Warleader | Pay offspring when both attacks can leverage it; use the pump on wide attacks or add attacking Rabbits. | Partial P49: fixed attacker threshold | None |
| 1 | Windswept Heath | Find the untapped dual completing Baylen's colors, preferring Forest typing for Sprawl. | Yes P4/P7 | None |
| 1 | Wooded Bastion | Convert green into double white for successive Hares while retaining other colors. | Partial P44: plain mana only | None |
| 1 | Wooded Foothills | Find Savannah or Temple Garden when red is covered and white limits the Hare chain. | Yes P4/P7 | None |

## Decision coverage

| Decision | Bello evidence | Baylen evidence and gaps |
|---|---|---|
| London mulligan and bottoms | G: fitted keep model and bottom ranking, retested after fixes. L: future-aware alternatives. | Same opening routine, no Baylen keep or bottom audit. Test color access, first Hare vs multiples and enabler density. |
| Lands and payments | L/G: land order, search, Aura colors, fetch and shock timing, preserving Saga and Petal. | No oracle. Compare white demand, filter activation and convoke vs Baylen mana. |
| Cast, hold or pass | L/G: engine priority, ramp vs commander, forced casts, cleanup discard. | No oracle. Compare maker first vs doubler first, hold X mana and wait for Vitalize value. |
| Tutors and abilities | G: sampled search targets, Finale X, equip, untap and copy decisions. Random discard is chance, not a player choice. | T: commander draw, pump and mana rules. No individual tap-target, Chord target or Halo Fountain search. |
| Combat | G: attack targets, extra-combat gate; versus block census found no alternatives. | T: preserving an already lethal attack. No attacker allocation, repeated pump or blocker-aware search. |
| Other turns and interaction | Ring and Forge have upkeep actions. No general priority or removal oracle. | No study of Muse cycles, end-step makers, Vitalize timing or responses to removal. |

## Historical experiments

Ranges below use **first seed × requested seeds**. A salt rerolls unseen cards
from the chosen decision. The [legacy runtime](../src/goldfish.rs) can replay
alternate decisions; the [verified planner](../src/goldfish/planner/) does not
expose that tape. Historical recipes describe the audited revisions. Rerunning
on a later revision can change both eligible options and results.

| ID and source | Seeds | Permutations and limits | What was measured |
|---|---|---|---|
| [L](oracle-line-analysis.md) | 1 × 200, four blocks of 50 | Depth 4, beam 8, budget 3,000, 16 salts; mulligan, bottom, land, cast, search, discard, gate | First deviations across exposed options, deeper beam bounded. Policy 9.030 vs best found 7.655 turns with foresight. No full 2k or 10k sweep. |
| [G opening](mulligan-oracle-audit.md) | 100001 × 2,000 | Steps 0 and 1, 24 salts | Initial seven and free redraw, before model fix. |
| G bottoms | 100001 × 1,000 | Step 2, 16 salts, bottom cap 1 | 891 usable hands; alternative single bottoms. |
| G continuation | 100001 × 2,000 | Steps 2,3,4,5, zero salts, bottom cap 0 | Known-order continuation values only. |
| G retest | 300001 × 400 | Steps 0,1,2, 12 salts, cap 1 | Post-fix keep and bottom audit. |
| G early gap | 400001 × 150; 500001 × 200 | 2 samples/kind/seed, 6 options, 12 salts | Single decision changed, then policy resumes. Early cast hook missed choices before payment. |
| G fixed cast | 600001; 700001 | Cast after hook fix, 4 samples/seed in first screen | 2,399 decisions combined; promoted four engines. |
| G stratified | 800001 × 200; 900001 × 300 | 12 salts; separate zero-salt census up to 1,000/kind | Gap by turn and decision frequency. |
| G expanded | 910001 × 400 | Force, target, free-cast, finale-x, timing, payment; 3/kind, 6 options, 12 salts | Includes Portal, Cube, discover, equip, fetch and payment alternatives. |
| G versus | 930001 × 300 | Zero salts, 1,000/kind | Zero multi-option blocks; no block quality estimate. |
| G later screens | 960001 × 300 census; 961001 and 962001 cast; 962001 × 300 all kinds | 2,697 cast decisions combined; all kinds 3/kind, 12 salts | Etali priority. Further cast screens at 980001 and 1010001 tested Module and pair ordering. |
| G follow-up | 1300001 × 300 census; 1310001 × 400 cast | 6 cast samples, 12 salts | 2,386 decisions; Ring before Bello variants rejected. |
| G independent | 3000001 × 300 census; 3010001 × 300 all; 3020001 × 300 cast | 3/kind all, 6 cast-only, 12 salts | 13,107 census rows; 7,542 all-kind and 1,789 cast-only samples. |

See the [gap audit](mulligan-oracle-audit.md#changes-tried-from-the-gap-data)
for per-rule holdouts, rejected variants and revisions. Unreported settings
are left unspecified. Uncovered branches include Mightstone mode selection,
arbitrary Etali cast subsets, Trading Post discard and Belbe's Portal puts.

| [T: Baylen policy screens](baylen-oracle-audit.md) | Seeds | Exact arms or comparisons |
|---|---|---|
| Early, pump broken | 1 × 400 | Baseline vs earlier draw at 3 or 6, empty hand, reserve 2 or 4, allow attackers, postcombat only, mana penalty 0 or 20, mana off; attacker draw + lethal pump + early draw at 3 or 6. Historical switches partly retired. |
| Working pump | 1 × 400 | Spare or attackers × always, never or lethal pump; normal mana. Spare/always = p24, attackers/always = datt, attackers/lethal = catt. |
| Finalists | 401 × 2,000 | p24 vs datt vs catt. |
| Guard | 1 × 400; 401 × 2,000 | catt vs guarded/lethal: keep attackers if the current attack kills all opponents. |
| Confirmation | 1 × 9,999; untouched subset 2401 × 7,599 | Guarded/lethal vs catt and slice 43. Guard saved 0.020 turns vs catt on the untouched subset. Slice 43 missing seed 7729. Historical P59 failures resolved at `f1e8683`; these are the original comparisons. |

## Run a matrix

From the repository root, preview first. Add `--run` to execute locally.
Comma lists form a Cartesian product, including separate steps or kinds.
`--kinds all` samples every available kind in one pass. Use `gap --help` for
the vocabulary. Start small: the six-arm token example costs 2,400 games.

```sh
python3 scripts/oracle_matrix.py mulligan --steps 0,1,2 --bottoms 0,1 --salts 4,12 --seeds 5
python3 scripts/oracle_matrix.py gap --kinds cast,land,payment --first 400001 --seeds 10 --salts 4,12
python3 scripts/oracle_matrix.py gap --mode versus --kinds block --per-kind 1000 --salts 0
python3 scripts/oracle_matrix.py line --beam 4,8 --depth 1,2 --budget 3000 --seeds 5
python3 scripts/oracle_matrix.py tokens --draw spare,attackers --pump always,never,lethal --seeds 400
python3 scripts/oracle_matrix.py tokens --draw attackers,guarded --pump lethal --first 401 --seeds 2000
python3 scripts/oracle_matrix.py tokens --mana normal,0,20,off --seeds 10
```

- `line` explores combinations of deviations. Its budget limits deeper search;
  first-level alternatives and resampling can exceed it. `gap` samples individual
  decisions spaced along the policy line. Cast can include hold beyond the
  option cap. Zero gap salts count opportunities only.
- `mulligan --steps 2 --bottoms 1` tries all distinct one-card bottoms.
  The cap controls how many required bottoms qualify for enumeration;
  zero keeps the policy choice. Zero salts gives known-order results only.
- `tokens` compares fixed Baylen policies on identical seeds. Pair TSVs by
  seed and check outcomes before comparing turns. Use new seeds for confirmation.
- Each successful arm appends its recipe and observed coverage below. Commit the
  report to share the log. Raw files and command records stay local under
  `simulation/target/oracle/` (UTC directory). Use [oracle_analysis.py](../../scripts/oracle_analysis.py)
  for line results and [mulligan_analysis.py](../../scripts/mulligan_analysis.py)
  for hands and gaps. Review actual alternatives before updating card evidence.
  A run with no matching decisions adds no evidence.

## Run log

Replay with `python3 scripts/oracle_matrix.py <recipe> --run`. `+dirty` means
local code changes were present; retain that diff for exact reproduction.
The initial `f1e8683+dirty` entries are CLI smoke tests with the unchanged
simulator and the new wrapper. They verify logging, not strategy quality.

| Revision | Recipe | Observed coverage | Local output |
|---|---|---|---|
| `f1e8683+dirty` | `line --first 1 --seeds 1 --salts 2 --beam 2 --depth 1 --budget 15 --threads 4` | rows: 1, total turns saved: 1, depth 1 reached: 1, evaluations: 146, budget exhausted: 0, depth 1 complete: 1 | `20270101T163657300414Z/1.jsonl` |
| `f1e8683+dirty` | `gap --first 1 --seeds 1 --salts 0 --kinds cast --per-kind 1 --max-options 6 --mode passive --threads 4` | Census only: rows: 1, cast: 1, options: 2 | `20270101T163658059762Z/1.jsonl` |
| `f1e8683+dirty` | `gap --first 1 --seeds 1 --salts 0 --kinds land --per-kind 1 --max-options 6 --mode passive --threads 4` | Census only: rows: 1, land: 1, options: 3 | `20270101T163658059762Z/2.jsonl` |
| `f1e8683+dirty` | `gap --first 1 --seeds 1 --salts 2 --kinds cast --per-kind 1 --max-options 6 --mode passive --threads 4` | rows: 1, cast: 1, options: 2 | `20270101T163658059762Z/3.jsonl` |
| `f1e8683+dirty` | `gap --first 1 --seeds 1 --salts 2 --kinds land --per-kind 1 --max-options 6 --mode passive --threads 4` | rows: 1, land: 1, options: 3 | `20270101T163658059762Z/4.jsonl` |
| `f1e8683+dirty` | `mulligan --first 1 --seeds 1 --salts 2 --steps 0 --bottoms 1 --max-turns 25 --threads 4` | rows: 1, keep choices: 1, forced: 0 | `20270101T163658469545Z/1.jsonl` |
| `f1e8683+dirty` | `mulligan --first 1 --seeds 1 --salts 2 --steps 2 --bottoms 1 --max-turns 25 --threads 4` | rows: 1, keep choices: 7, forced: 0 | `20270101T163658469545Z/2.jsonl` |
| `f1e8683+dirty` | `tokens --first 1 --seeds 2 --draw spare --pump lethal --mana normal --max-turns 40 --threads 4` | 2 games, 2 wins, mean turns 10.5000 | `20270101T163658837166Z/1.json` |
| `f1e8683+dirty` | `tokens --first 1 --seeds 2 --draw guarded --pump lethal --mana normal --max-turns 40 --threads 4` | 2 games, 2 wins, mean turns 10.5000 | `20270101T163658837166Z/2.json` |
