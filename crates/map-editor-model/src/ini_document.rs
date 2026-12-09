//! Ordered, case-insensitive INI document primitives for the map editor.
//!
//! This is a host-neutral port of the lexical/document layer in the pinned
//! MobiusEditor.Utility.INI implementation. Reflection-based TypeDescriptor
//! conversion and INIDiff are deliberately separate follow-up work.

use std::fmt::Write as _;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IniKeyValue {
    pub key: String,
    pub value: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IniKeyValueCollection {
    entries: Vec<IniKeyValue>,
}

impl IniKeyValueCollection {
    pub fn len(&self) -> usize { self.entries.len() }
    pub fn is_empty(&self) -> bool { self.entries.is_empty() }
    pub fn contains(&self, key: &str) -> bool {
        self.entries.iter().any(|entry| entry.key.eq_ignore_ascii_case(key))
    }
    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries.iter().find(|entry| entry.key.eq_ignore_ascii_case(key)).map(|entry| entry.value.as_str())
    }
    /// Replacing a key preserves its original spelling and insertion position,
    /// matching OrderedDictionary's case-insensitive indexer behavior.
    pub fn insert(&mut self, key: impl Into<String>, value: impl Into<String>) -> Option<String> {
        let key = key.into();
        let value = value.into();
        if let Some(entry) = self.entries.iter_mut().find(|entry| entry.key.eq_ignore_ascii_case(&key)) {
            return Some(std::mem::replace(&mut entry.value, value));
        }
        self.entries.push(IniKeyValue { key, value });
        None
    }
    pub fn remove(&mut self, key: &str) -> bool {
        if let Some(index) = self.entries.iter().position(|entry| entry.key.eq_ignore_ascii_case(key)) {
            self.entries.remove(index);
            true
        } else { false }
    }
    pub fn iter(&self) -> impl ExactSizeIterator<Item = (&str, &str)> {
        self.entries.iter().map(|entry| (entry.key.as_str(), entry.value.as_str()))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IniSection {
    pub name: String,
    pub keys: IniKeyValueCollection,
}

impl IniSection {
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into(), keys: IniKeyValueCollection::default() }
    }
    pub fn is_empty(&self) -> bool { self.keys.is_empty() }
    pub fn parse_lines(&mut self, input: &str) {
        for line in input.lines() {
            if let Some((key, value)) = parse_key_value(line) {
                self.keys.insert(key, value);
            }
        }
    }
    pub fn encode(&self) -> String {
        let mut output = String::new();
        for (key, value) in self.keys.iter() {
            let _ = writeln!(output, "{key}={value}");
        }
        if output.ends_with('\n') { output.pop(); }
        output
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IniSectionCollection {
    sections: Vec<IniSection>,
}

impl IniSectionCollection {
    pub fn len(&self) -> usize { self.sections.len() }
    pub fn is_empty(&self) -> bool { self.sections.is_empty() }
    pub fn contains(&self, name: &str) -> bool {
        self.sections.iter().any(|section| section.name.eq_ignore_ascii_case(name))
    }
    pub fn get(&self, name: &str) -> Option<&IniSection> {
        self.sections.iter().find(|section| section.name.eq_ignore_ascii_case(name))
    }
    pub fn get_mut(&mut self, name: &str) -> Option<&mut IniSection> {
        self.sections.iter_mut().find(|section| section.name.eq_ignore_ascii_case(name))
    }
    /// Returns the existing section when a case-insensitive duplicate is added.
    pub fn add(&mut self, name: impl Into<String>) -> &mut IniSection {
        let name = name.into();
        if let Some(index) = self.sections.iter().position(|section| section.name.eq_ignore_ascii_case(&name)) {
            return &mut self.sections[index];
        }
        self.sections.push(IniSection::new(name));
        self.sections.last_mut().expect("just inserted")
    }
    /// Adds a section only if its name is not already present.
    pub fn add_section(&mut self, section: IniSection) -> bool {
        if self.contains(&section.name) { return false; }
        self.sections.push(section);
        true
    }
    pub fn remove(&mut self, name: &str) -> bool {
        if let Some(index) = self.sections.iter().position(|section| section.name.eq_ignore_ascii_case(name)) {
            self.sections.remove(index);
            true
        } else { false }
    }
    pub fn extract(&mut self, name: &str) -> Option<IniSection> {
        let index = self.sections.iter().position(|section| section.name.eq_ignore_ascii_case(name))?;
        Some(self.sections.remove(index))
    }
    pub fn iter(&self) -> impl ExactSizeIterator<Item = &IniSection> { self.sections.iter() }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IniDocument {
    pub sections: IniSectionCollection,
}

impl IniDocument {
    pub fn new() -> Self { Self::default() }
    /// Parses the source editor's section/key syntax. Preamble lines are ignored;
    /// repeated section headers merge into the first section, preserving order.
    pub fn parse(input: &str) -> Self {
        let mut document = Self::new();
        let mut current: Option<String> = None;
        for line in input.lines() {
            if let Some(name) = parse_section_header(line) {
                document.sections.add(name.clone());
                current = Some(name);
            }
            if let Some(name) = current.as_deref() {
                if is_comment(line) { continue; }
                if let Some(section) = document.sections.get_mut(name) {
                    if let Some((key, value)) = parse_key_value(line) {
                        section.keys.insert(key, value);
                    }
                }
            }
        }
        document
    }
    pub fn encode(&self) -> String {
        let mut output = String::new();
        for (index, section) in self.sections.iter().enumerate() {
            if index > 0 { output.push_str("\n\n"); }
            let _ = write!(output, "[{}]", section.name);
            if !section.is_empty() {
                output.push('\n');
                output.push_str(&section.encode());
            }
        }
        output.push('\n');
        output
    }
}

fn trim_start_ascii_space(line: &str) -> &str {
    line.trim_start_matches(|ch: char| ch.is_ascii_whitespace())
}

fn parse_section_header(line: &str) -> Option<String> {
    let line = trim_start_ascii_space(line);
    let rest = line.strip_prefix('[')?;
    let end = rest.find(']')?;
    Some(rest[..end].to_owned())
}

fn is_comment(line: &str) -> bool {
    matches!(trim_start_ascii_space(line).chars().next(), Some('#' | ';'))
}

/// Mirrors ^\\s*(.*?)\\s*=([^;]*) without trimming the captured value.
fn parse_key_value(line: &str) -> Option<(String, String)> {
    let line = trim_start_ascii_space(line);
    let equals = line.find('=')?;
    let raw_key = &line[..equals];
    let key = raw_key.trim_end_matches(|ch: char| ch.is_ascii_whitespace());
    let value = line[equals + 1..].split(';').next().unwrap_or("");
    Some((key.to_owned(), value.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_section_and_key_order_and_case_insensitive_replacement() {
        let mut ini = IniDocument::parse("[Basic]\nName=first\nname=second\n[Map]\nWidth=64\n");
        assert_eq!(ini.sections.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Basic", "Map"]);
        let basic = ini.sections.get("BASIC").unwrap();
        assert_eq!(basic.keys.iter().collect::<Vec<_>>(), [("Name", "second")]);
        assert_eq!(ini.sections.get("basic").unwrap().name, "Basic");
    }

    #[test]
    fn ignores_preamble_and_comments_and_merges_repeated_sections() {
        let ini = IniDocument::parse("outside=x\n[Basic]\n; note\nA=1\n[Other]\nB=2\n[bASIC]\nC=3\n");
        assert_eq!(ini.sections.len(), 2);
        let basic = ini.sections.get("basic").unwrap();
        assert_eq!(basic.keys.iter().collect::<Vec<_>>(), [("A", "1"), ("C", "3")]);
    }

    #[test]
    fn values_stop_at_semicolon_but_keep_whitespace() {
        let ini = IniDocument::parse("[S]\nK= value  ; comment\n");
        assert_eq!(ini.sections.get("s").unwrap().keys.get("k"), Some(" value  "));
    }

    #[test]
    fn section_header_accepts_trailing_text_like_source_regex() {
        let ini = IniDocument::parse(" [S] ignored\nK=V\n");
        assert_eq!(ini.sections.get("s").unwrap().keys.get("k"), Some("V"));
    }

    #[test]
    fn extract_and_remove_are_case_insensitive() {
        let mut sections = IniSectionCollection::default();
        sections.add("Alpha").keys.insert("x", "1");
        assert_eq!(sections.extract("ALPHA").unwrap().keys.get("x"), Some("1"));
        assert!(!sections.remove("missing"));
    }
}
