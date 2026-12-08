//! What a conversion notices without stopping on it.

/// Something in a project that converts but plays back differently from how
/// SpriteStudio shows it. A problem never stops the conversion; what does is a
/// [`ConverterError`](crate::ConverterError).
///
/// `Display` writes it as one line, `[code] pack: part "name": message`, which is
/// also how the C-API and the web bindings hand it over.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Problem {
    /// What kind of problem it is.
    pub kind: ProblemKind,
    /// The animation pack it is in, by its name in the project.
    pub anime_pack: String,
    /// The part it is in, when it is in one.
    pub part: Option<String>,
}

/// The kinds of [`Problem`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ProblemKind {
    /// A text part set as a mask. The runtime produces no glyphs for it, so it
    /// draws nothing and masks nothing, where SpriteStudio masks with the text.
    TextMask,
}

impl ProblemKind {
    /// A short name that stays the same between releases, for a host or a script
    /// to match on.
    pub fn code(self) -> &'static str {
        match self {
            ProblemKind::TextMask => "text-mask",
        }
    }

    /// What goes wrong in the players, and what to do instead.
    pub fn message(self) -> &'static str {
        match self {
            ProblemKind::TextMask => "a text part set as a mask draws nothing and masks nothing in the players. Make the mask a shape, 9-slice or Mask part instead",
        }
    }
}

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}] {}", self.kind.code(), self.anime_pack)?;
        if let Some(part) = &self.part {
            write!(f, ": part \"{part}\"")?;
        }
        write!(f, ": {}", self.kind.message())
    }
}

/// Every problem in the project, pack by pack in the project's order and part by
/// part in each pack's order, so the list comes out the same every time.
pub(crate) fn find_problems(sspj: &sspj::sspj::SsProject) -> Vec<Problem> {
    sspj.anime_list.iter().flat_map(pack_problems).collect()
}

fn pack_problems(anime_pack: &sspj::ssae::SsAnimePack) -> impl Iterator<Item = Problem> + '_ {
    anime_pack.model.part_list.iter().filter(|part| part.part_type == sspj::sstypes::SsPartType::Text && part.text_mask).map(|part| Problem { kind: ProblemKind::TextMask, anime_pack: anime_pack.name.clone(), part: Some(part.name.clone()) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use sspj::ssloader::SsLoader;

    fn load_text_pack() -> sspj::ssae::SsAnimePack {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/allPartsV7/text.ssae");
        sspj::ssae::SsAnimePack::load_from_file(&path).expect("failed to load the fixture")
    }

    #[test]
    fn text_parts_that_are_not_masks_are_no_problem() {
        let pack = load_text_pack();
        assert!(pack.model.part_list.iter().any(|part| part.part_type == sspj::sstypes::SsPartType::Text), "the fixture has no text part, so this test checks nothing");
        assert_eq!(pack_problems(&pack).count(), 0);
    }

    #[test]
    fn a_text_part_set_as_a_mask_is_a_problem() {
        let mut pack = load_text_pack();
        let part = pack.model.part_list.iter_mut().find(|part| part.part_type == sspj::sstypes::SsPartType::Text).expect("the fixture has a text part");
        part.text_mask = true;
        let name = part.name.clone();
        let problems = pack_problems(&pack).collect::<Vec<_>>();
        assert_eq!(problems, vec![Problem { kind: ProblemKind::TextMask, anime_pack: pack.name.clone(), part: Some(name.clone()) }]);
        assert_eq!(problems[0].to_string(), format!("[text-mask] {}: part \"{name}\": {}", pack.name, ProblemKind::TextMask.message()));
    }

    #[test]
    fn a_shape_set_as_a_mask_is_no_problem() {
        let mut pack = load_text_pack();
        let part = pack.model.part_list.iter_mut().find(|part| part.part_type == sspj::sstypes::SsPartType::Text).expect("the fixture has a text part");
        part.part_type = sspj::sstypes::SsPartType::Shape;
        part.text_mask = true;
        part.shape_mask = true;
        assert_eq!(pack_problems(&pack).count(), 0, "the runtime masks with a shape");
    }
}
