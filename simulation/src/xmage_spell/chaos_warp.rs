//! Pinned card-local classes of Chaos Warp at the pinned XMage commit, verified token-for-token
//! (`xmage_mana::verify_local_class`) before the spell is extracted.

pub(crate) const SHUFFLE_EFFECT_NAME: &str = "ChaosWarpShuffleIntoLibraryEffect";
pub(crate) const SHUFFLE_EFFECT: &str = r#"class ChaosWarpShuffleIntoLibraryEffect extends OneShotEffect {

    ChaosWarpShuffleIntoLibraryEffect() {
        super(Outcome.Detriment);
        this.staticText = "The owner of target permanent shuffles it into their library";
    }

    private ChaosWarpShuffleIntoLibraryEffect(final ChaosWarpShuffleIntoLibraryEffect effect) {
        super(effect);
    }

    @Override
    public ChaosWarpShuffleIntoLibraryEffect copy() {
        return new ChaosWarpShuffleIntoLibraryEffect(this);
    }

    @Override
    public boolean apply(Game game, Ability source) {
        Permanent permanent = game.getPermanent(getTargetPointer().getFirst(game, source));
        if (permanent != null) {
            Player owner = game.getPlayer(permanent.getOwnerId());
            if (owner != null) {
                owner.moveCardToLibraryWithInfo(permanent, source, game, Zone.BATTLEFIELD, true, true);
                owner.shuffleLibrary(source, game);
                return true;
            }
        }
        return false;
    }
}"#;

pub(crate) const REVEAL_EFFECT_NAME: &str = "ChaosWarpRevealEffect";
pub(crate) const REVEAL_EFFECT: &str = r#"class ChaosWarpRevealEffect extends OneShotEffect {

    ChaosWarpRevealEffect() {
        super(Outcome.PutCardInPlay);
        this.staticText = ", then reveals the top card of their library. If it's a permanent card, they put it onto the battlefield";
    }

    private ChaosWarpRevealEffect(final ChaosWarpRevealEffect effect) {
        super(effect);
    }

    @Override
    public ChaosWarpRevealEffect copy() {
        return new ChaosWarpRevealEffect(this);
    }

    @Override
    public boolean apply(Game game, Ability source) {
        Permanent permanent = (Permanent) game.getLastKnownInformation(getTargetPointer().getFirst(game, source), Zone.BATTLEFIELD);
        if (permanent == null) {
            return false;
        }
        Player owner = game.getPlayer(permanent.getOwnerId());
        MageObject sourceObject = game.getObject(source);
        if (owner == null || sourceObject == null) {
            return false;
        }

        if (owner.getLibrary().hasCards()) {
            Card card = owner.getLibrary().getFromTop(game);
            if (card != null) {
                Cards cards = new CardsImpl(card);
                owner.revealCards(sourceObject.getIdName(), cards, game);
                if (new FilterPermanentCard().match(card, game)) {
                    owner.moveCards(card, Zone.BATTLEFIELD, source, game);
                }
            }
        }
        return true;
    }
}"#;
