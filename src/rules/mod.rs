//! Lint rules. One file per rule, all behind the [`Rule`] trait.

mod description;
mod length;
mod links;
mod name;

pub use description::DescriptionRule;
pub use length::{LengthRule, MAX_BODY_LINES};
pub use links::LinksRule;
pub use name::NameRule;

use crate::finding::Finding;
use crate::skill::Skill;

/// A single check that can be run against a loaded [`Skill`].
pub trait Rule {
    /// Short stable id, used in output (`error[name]`) and in JSON.
    fn id(&self) -> &'static str;

    /// Inspect `skill` and return every problem found. An empty vector means
    /// the skill passes this rule.
    fn check(&self, skill: &Skill) -> Vec<Finding>;
}

/// Every rule `skillcheck` runs, in reporting order.
pub fn all() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(NameRule),
        Box::new(DescriptionRule),
        Box::new(LengthRule),
        Box::new(LinksRule),
    ]
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn all_returns_four_rules_with_unique_ids() {
        let rules = all();
        assert_eq!(rules.len(), 4);
        let ids: HashSet<_> = rules.iter().map(|r| r.id()).collect();
        assert_eq!(ids.len(), 4);
    }
}
