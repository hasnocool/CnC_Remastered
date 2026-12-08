//! Source-compatible INI section/key diff model.
//!
//! INISectionDiff key lookup is case-sensitive in the original source even
//! though INI section/key collections themselves are case-insensitive.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(i32)]
pub enum IniDiffType {
    #[default]
    None = 0,
    Added = 1,
    Removed = 2,
    Updated = 4,
    AddedOrUpdated = 5,
}

impl IniDiffType {
    pub const ADDED_OR_UPDATED: u8 = Self::Added as u8 | Self::Updated as u8;

    pub const fn prefix(self) -> &'static str {
        match self {
            Self::Added => "+",
            Self::Removed => "-",
            Self::Updated => "@",
            Self::None | Self::AddedOrUpdated => "",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IniKeyDiff {
    pub key: String,
    pub diff_type: IniDiffType,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IniSectionDiff {
    diff_type: IniDiffType,
    keys: Vec<IniKeyDiff>,
}

impl IniSectionDiff {
    pub fn diff_type(&self) -> IniDiffType {
        self.diff_type
    }

    pub fn get(&self, key: &str) -> IniDiffType {
        self.keys
            .iter()
            .find(|entry| entry.key == key)
            .map_or(IniDiffType::None, |entry| entry.diff_type)
    }

    pub fn contains(&self, key: &str) -> bool {
        self.keys.iter().any(|entry| entry.key == key)
    }

    pub fn keys(&self) -> impl ExactSizeIterator<Item = &IniKeyDiff> {
        self.keys.iter()
    }

    fn whole_section(diff_type: IniDiffType, section: &IniSection) -> Self {
        Self {
            diff_type,
            keys: section
                .iter()
                .map(|(key, _)| IniKeyDiff {
                    key: key.to_owned(),
                    diff_type,
                })
                .collect(),
        }
    }

    fn between(left: &IniSection, right: &IniSection) -> Self {
        let mut keys = left
            .iter()
            .map(|(key, _)| IniKeyDiff {
                key: key.to_owned(),
                diff_type: IniDiffType::Removed,
            })
            .collect::<Vec<_>>();

        for (right_key, right_value) in right.iter() {
            if let Some(index) = keys.iter().position(|entry| entry.key == right_key) {
                if left.get(right_key) == Some(right_value) {
                    keys.remove(index);
                } else {
                    keys[index].diff_type = IniDiffType::Updated;
                }
            } else {
                keys.push(IniKeyDiff {
                    key: right_key.to_owned(),
                    diff_type: IniDiffType::Added,
                });
            }
        }

        let diff_type = if keys.is_empty() {
            IniDiffType::None
        } else {
            IniDiffType::Updated
        };
        Self { diff_type, keys }
    }

    pub fn to_ini_diff_string_with_newline(&self, newline: &str) -> String {
        let mut output = String::new();
        for entry in &self.keys {
            output.push_str(entry.diff_type.prefix());
            output.push(' ');
            output.push_str(&entry.key);
            output.push_str(newline);
        }
        output
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IniSectionDiffEntry {
    pub section: String,
    pub diff: IniSectionDiff,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IniDiff {
    sections: Vec<IniSectionDiffEntry>,
}

impl IniDiff {
    pub fn new(left: &IniDocument, right: &IniDocument) -> Self {
        let mut sections = Vec::new();

        for left_section in left.sections() {
            let diff = match right.section(left_section.name()) {
                Some(right_section) => IniSectionDiff::between(left_section, right_section),
                None => IniSectionDiff::whole_section(IniDiffType::Removed, left_section),
            };
            if diff.diff_type() != IniDiffType::None {
                sections.push(IniSectionDiffEntry {
                    section: left_section.name().to_owned(),
                    diff,
                });
            }
        }

        for right_section in right.sections() {
            if left.section(right_section.name()).is_none() {
                sections.push(IniSectionDiffEntry {
                    section: right_section.name().to_owned(),
                    diff: IniSectionDiff::whole_section(IniDiffType::Added, right_section),
                });
            }
        }

        Self { sections }
    }

    pub fn contains(&self, section: &str) -> bool {
        self.sections
            .iter()
            .any(|entry| entry.section == section)
    }

    pub fn get(&self, section: &str) -> Option<&IniSectionDiff> {
        self.sections
            .iter()
            .find(|entry| entry.section == section)
            .map(|entry| &entry.diff)
    }

    pub fn sections(&self) -> impl ExactSizeIterator<Item = &IniSectionDiffEntry> {
        self.sections.iter()
    }

    pub fn to_ini_diff_string_with_newline(&self, newline: &str) -> String {
        let mut output = String::new();
        for entry in &self.sections {
            output.push_str(entry.diff.diff_type().prefix());
            output.push(' ');
            output.push_str(&entry.section);
            output.push_str(newline);
            for line in entry
                .diff
                .to_ini_diff_string_with_newline(newline)
                .split_terminator(newline)
            {
                output.push('\t');
                output.push_str(line);
                output.push_str(newline);
            }
        }
        output
    }
}

use crate::IniSection;
use crate::IniDocument;

#[cfg(test)]
mod tests {
    use super::*;

    fn document(text: &str) -> IniDocument {
        IniDocument::parse(text)
    }

    #[test]
    fn diff_type_preserves_source_flag_values_and_composite() {
        assert_eq!(IniDiffType::None as i32, 0);
        assert_eq!(IniDiffType::Added as i32, 1);
        assert_eq!(IniDiffType::Removed as i32, 2);
        assert_eq!(IniDiffType::Updated as i32, 4);
        assert_eq!(IniDiffType::AddedOrUpdated as i32, 5);
    }

    #[test]
    fn detects_added_removed_updated_and_unchanged_keys() {
        let left = document("[Basic]\nSame=1\nChanged=old\nRemoved=x\n");
        let right = document("[Basic]\nSame=1\nChanged=new\nAdded=y\n");
        let diff = IniDiff::new(&left, &right);
        let section = diff.get("basic").unwrap();
        assert_eq!(section.diff_type(), IniDiffType::Updated);
        assert_eq!(section.get("Same"), IniDiffType::None);
        assert_eq!(section.get("Changed"), IniDiffType::Updated);
        assert_eq!(section.get("Removed"), IniDiffType::Removed);
        assert_eq!(section.get("Added"), IniDiffType::Added);
        assert!(!section.contains("same"));
    }

    #[test]
    fn detects_whole_section_additions_and_removals_case_insensitively() {
        let left = document("[Old]\nA=1\n");
        let right = document("[New]\nB=2\n");
        let diff = IniDiff::new(&left, &right);
        assert_eq!(diff.sections().len(), 2);
        assert_eq!(diff.get("Old").unwrap().diff_type(), IniDiffType::Removed);
        assert_eq!(diff.get("New").unwrap().diff_type(), IniDiffType::Added);
        assert_eq!(diff.get("Old").unwrap().get("A"), IniDiffType::Removed);
        assert_eq!(diff.get("New").unwrap().get("B"), IniDiffType::Added);
    }

    #[test]
    fn identical_documents_produce_no_diff() {
        let left = document("[Basic]\nName=Map\n");
        let right = document("[basic]\nname=Map\n");
        assert!(IniDiff::new(&left, &right).sections().next().is_none());
    }

    #[test]
    fn diff_preserves_left_then_new_right_key_order() {
        let left = document("[Basic]\nA=1\nB=2\nC=3\n");
        let right = document("[Basic]\nB=2\nD=4\n");
        let diff = IniDiff::new(&left, &right);
        let keys = diff.get("Basic").unwrap().keys().map(|entry| entry.key.as_str()).collect::<Vec<_>>();
        assert_eq!(keys, vec!["A", "C", "D"]);
    }

    #[test]
    fn changed_key_casing_is_a_remove_plus_add_like_the_source_dictionary() {
        let left = document("[Basic]\nName=Map\n");
        let right = document("[Basic]\nname=Map\n");
        let section = IniDiff::new(&left, &right).get("Basic").unwrap();
        assert_eq!(section.get("Name"), IniDiffType::Removed);
        assert_eq!(section.get("name"), IniDiffType::Added);
    }

    #[test]
    fn section_lookup_is_case_sensitive_after_source_todictionary_rebuild() {
        let left = document("[Basic]\\nA=1\\n");
        let right = document("[Basic]\\nA=2\\n");
        let diff = IniDiff::new(&left, &right);
        assert!(diff.contains("Basic"));
        assert!(!diff.contains("basic"));
        assert!(diff.get("Basic").is_some());
        assert!(diff.get("basic").is_none());
    }

    #[test]
    fn diff_report_uses_source_prefixes_tabs_and_trailing_newlines() {
        let left = document("[Basic]\nOld=1\n");
        let right = document("[Basic]\nNew=2\n");
        let diff = IniDiff::new(&left, &right);
        assert_eq!(
            diff.to_ini_diff_string_with_newline("\n"),
            "@ Basic\n\t- Old\n\t+ New\n"
        );
    }
}
