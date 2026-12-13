//! Pinned card-local classes of Finale of Devastation and Subterranean Tremors at the pinned
//! XMage commit, verified token-for-token (`xmage_mana::verify_local_class`, comments
//! stripped) before either spell is extracted.

pub(crate) const FINALE_EFFECT_NAME: &str = "FinaleOfDevastationEffect";
pub(crate) const FINALE_EFFECT: &str = r#"class FinaleOfDevastationEffect extends OneShotEffect {

    FinaleOfDevastationEffect() {
        super(Outcome.Benefit);
        staticText = "If X is 10 or more, creatures you control get +X/+X and gain haste until end of turn.";
    }

    private FinaleOfDevastationEffect(final FinaleOfDevastationEffect effect) {
        super(effect);
    }

    @Override
    public FinaleOfDevastationEffect copy() {
        return new FinaleOfDevastationEffect(this);
    }

    @Override
    public boolean apply(Game game, Ability source) {
        int xValue = CardUtil.getSourceCostsTag(game, source, "X", 0);
        if (xValue >= 10) {
            ContinuousEffect effect1 = new BoostControlledEffect(xValue, xValue, Duration.EndOfTurn);
            game.addEffect(effect1, source);
            ContinuousEffect effect2 = new GainAbilityControlledEffect(HasteAbility.getInstance(), Duration.EndOfTurn, new FilterCreaturePermanent());
            game.addEffect(effect2, source);
        }
        return true;
    }
}
"#;

pub(crate) const TREMORS_EFFECT_NAME: &str = "SubterraneanTremorsEffect";
pub(crate) const TREMORS_EFFECT: &str = r#"class SubterraneanTremorsEffect extends OneShotEffect {

    private static final FilterCreaturePermanent filterCreatures = new FilterCreaturePermanent("creature without flying");
    private static final FilterArtifactPermanent filterArtifacts = new FilterArtifactPermanent("all artifacts");

    static {
        filterCreatures.add(Predicates.not(new AbilityPredicate(FlyingAbility.class)));
    }

    public SubterraneanTremorsEffect() {
        super(Outcome.Damage);
        staticText = "{this} deals X damage to each creature without flying. If X is 4 or more, destroy all artifacts. If X is 8 or more, create an 8/8 red Lizard creature token.";
    }

    private SubterraneanTremorsEffect(final SubterraneanTremorsEffect effect) {
        super(effect);
    }

    @Override
    public SubterraneanTremorsEffect copy() {
        return new SubterraneanTremorsEffect(this);
    }

    @Override
    public boolean apply(Game game, Ability source) {
        int damage = CardUtil.getSourceCostsTag(game, source, "X", 0);
        UUID sourceId = source != null ? source.getSourceId() : null;
        UUID controllerId = source.getControllerId();
        List<Permanent> creaturePermanents = game.getBattlefield().getActivePermanents(filterCreatures, controllerId, game);
        for (Permanent permanent : creaturePermanents) {
            permanent.damage(damage, sourceId, source, game, false, true);
        }
        if (damage >= 4) {
            List<Permanent> artifactPermanents = game.getBattlefield().getActivePermanents(filterArtifacts, controllerId, game);
            for (Permanent permanent : artifactPermanents) {
                permanent.destroy(source, game, false);
            }
        }
        if (damage >= 8) {
            SubterraneanTremorsLizardToken lizardToken = new SubterraneanTremorsLizardToken();
            lizardToken.putOntoBattlefield(1, game, source, controllerId);
        }

        return true;
    }
}
"#;
