# Talisman of Dominance: complete live mana behavior

Implement all 10 manifest methods as independent JUnit 4 tests extending
CardTestPlayerBase. The pinned source has three separate mana abilities:
`{T}: Add {C}`, `{T}: Add {U}` and `{T}: Add {B}`. Blue and black each also deal
one damage to the source's controller in the same mana-ability resolution (no
stack, no trigger). Activation prefixes: "{T}: Add {C}", "{T}: Add {U}",
"{T}: Add {B}".

Fixtures: one Talisman on playerA's battlefield, both players at 20 life,
strict choose mode, act in turn-1 PRECOMBAT_MAIN, stop at BEGIN_COMBAT, and
include Upwelling so mana persists for assertManaPool. Assert the exact mana,
zero other colors, tapped state and both life totals.

Cast scenario: Talisman in hand, two Wastes on the battlefield; cast it,
waitStackResolved for playerA, then activate blue in the same main phase.
Untap scenario: use Twiddle (funded by an Island) with setChoice(playerA, true)
to untap, then activate black. Ownership: playerB owns a Talisman that playerA
gains control of with Act of Treason is not possible on a noncreature, so use
Steal Artifact cast by playerA (funded by Islands) and then activate blue: the
damage goes to playerA. Removal: Shatter (funded by Mountains) destroys it;
then all three abilities are unplayable for playerA (checkPlayableAbility with
six arguments). Use player-specific waitStackResolved only.
