//! Portable state for the original editor's NewMapDialog selection semantics.
use rts_core::GameVariant;

/// Position of one of the three theater radio buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TheaterSlot { First, Second, Third }

/// Game and theater choice collected by the original NewMapDialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewMapSelection {
    variant: GameVariant,
    theater: Option<TheaterSlot>,
}

impl Default for NewMapSelection {
    fn default() -> Self { Self::new() }
}

impl NewMapSelection {
    /// Original defaults: Tiberian Dawn and the first theater radio.
    pub const fn new() -> Self {
        Self { variant: GameVariant::TiberianDawn, theater: Some(TheaterSlot::First) }
    }

    pub const fn variant(self) -> GameVariant { self.variant }

    /// The original setter relabels controls but retains the selected radio slot.
    pub fn set_variant(&mut self, variant: GameVariant) { self.variant = variant; }

    /// None represents the original getter's null result if all radios are cleared.
    pub fn set_theater_slot(&mut self, theater: Option<TheaterSlot>) { self.theater = theater; }

    pub const fn theater_slot(self) -> Option<TheaterSlot> { self.theater }

    /// Exact label text returned by the pinned C# dialog.
    pub const fn theater_name(self) -> Option<&'static str> {
        let labels = match self.variant {
            GameVariant::TiberianDawn => ["Desert", "Temperate", "Winter"],
            GameVariant::RedAlert => ["Temperate", "Snow", "Interior"],
        };
        match self.theater {
            Some(TheaterSlot::First) => Some(labels[0]),
            Some(TheaterSlot::Second) => Some(labels[1]),
            Some(TheaterSlot::Third) => Some(labels[2]),
            None => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_td_desert() {
        let s = NewMapSelection::default();
        assert_eq!(s.variant(), GameVariant::TiberianDawn);
        assert_eq!(s.theater_name(), Some("Desert"));
    }

    #[test]
    fn maps_all_ra_labels_in_radio_order() {
        let mut s = NewMapSelection::new();
        s.set_variant(GameVariant::RedAlert);
        assert_eq!(s.theater_name(), Some("Temperate"));
        s.set_theater_slot(Some(TheaterSlot::Second));
        assert_eq!(s.theater_name(), Some("Snow"));
        s.set_theater_slot(Some(TheaterSlot::Third));
        assert_eq!(s.theater_name(), Some("Interior"));
    }

    #[test]
    fn changing_variant_preserves_radio_slot() {
        let mut s = NewMapSelection::new();
        s.set_theater_slot(Some(TheaterSlot::Third));
        s.set_variant(GameVariant::RedAlert);
        assert_eq!(s.theater_name(), Some("Interior"));
        s.set_variant(GameVariant::TiberianDawn);
        assert_eq!(s.theater_name(), Some("Winter"));
    }

    #[test]
    fn no_selected_radio_returns_none() {
        let mut s = NewMapSelection::new();
        s.set_theater_slot(None);
        assert_eq!(s.theater_name(), None);
    }
}
