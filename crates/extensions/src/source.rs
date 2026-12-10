//! Origine d'une extension, commune à Chromium et Firefox (EXT-03, EXT-06).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Store,
    /// Chargée depuis un dossier (Chromium), ou temporaire ou non signée
    /// (Firefox).
    ModeDeveloppeur,
    Strategie,
    /// Installée par un logiciel tiers (registre, fichier de préférences
    /// externe, dossier partagé) : écart assumé à la spec, voir questions
    /// ouvertes n° 8.
    Externe,
    Inconnue,
}

impl Source {
    pub fn code(self) -> &'static str {
        match self {
            Source::Store => "store",
            Source::ModeDeveloppeur => "modeDeveloppeur",
            Source::Strategie => "strategie",
            Source::Externe => "externe",
            Source::Inconnue => "inconnue",
        }
    }
}
