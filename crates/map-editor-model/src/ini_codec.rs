//! Ordered INI document and section codec matching the map editor's lexical rules.
//!
//! The original editor uses case-insensitive OrderedDictionary collections.
//! This implementation preserves insertion order and key spelling on overwrite.
//! Case-insensitive matching currently covers the ASCII scenario identifier
//! alphabet; full .NET OrdinalIgnoreCase Unicode folding remains a parity gap.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IniKeyValue {
    pub key: String,
    pub value: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IniSection {
    name: String,
    entries: Vec<IniKeyValue>,
}

impl IniSection {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            entries: Vec::new(),
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn contains(&self, key: &str) -> bool {
        self.entries
            .iter()
            .any(|entry| entry.key.eq_ignore_ascii_case(key))
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.entries
            .iter()
            .find(|entry| entry.key.eq_ignore_ascii_case(key))
            .map(|entry| entry.value.as_str())
    }

    /// Inserts or replaces a key. Replacing a case-insensitive match preserves
    /// its original spelling and insertion position, like OrderedDictionary.
    pub fn set(&mut self, key: impl Into<String>, value: impl Into<String>) {
        let key = key.into();
        let value = value.into();
        if let Some(existing) = self
            .entries
            .iter_mut()
            .find(|entry| entry.key.eq_ignore_ascii_case(&key))
        {
            existing.value = value;
        } else {
            self.entries.push(IniKeyValue { key, value });
        }
    }

    pub fn remove(&mut self, key: &str) -> bool {
        let Some(index) = self
            .entries
            .iter()
            .position(|entry| entry.key.eq_ignore_ascii_case(key))
        else {
            return false;
        };
        self.entries.remove(index);
        true
    }

    /// Reads a value through the selected TypeConverter-equivalent codec.
    /// Missing keys are reported separately from conversion failures.
    pub fn get_typed<T: crate::IniValueCodec>(
        &self,
        key: &str,
        context: &crate::IniConversionContext,
    ) -> Result<T, crate::IniConversionError> {
        let value = self
            .get(key)
            .ok_or_else(|| crate::IniConversionError::MissingKey(key.to_owned()))?;
        T::parse_ini(value, context)
    }

    /// Formats and stores a typed value through its converter.
    pub fn set_typed<T: crate::IniValueCodec>(
        &mut self,
        key: impl Into<String>,
        value: &T,
        context: &crate::IniConversionContext,
    ) -> Result<(), crate::IniConversionError> {
        self.set(key, value.format_ini(context)?);
        Ok(())
    }

    /// Copies this ordered section into the record-pair shape used by the
    /// variant-specific TeamTypes and Triggers codecs.
    pub fn records(&self) -> Vec<(String, String)> {
        self.entries
            .iter()
            .map(|entry| (entry.key.clone(), entry.value.clone()))
            .collect()
    }

    pub fn from_records(
        name: impl Into<String>,
        records: impl IntoIterator<Item = (String, String)>,
    ) -> Self {
        let mut section = Self::new(name);
        for (key, value) in records {
            section.set(key, value);
        }
        section
    }

    pub fn iter(&self) -> impl ExactSizeIterator<Item = (&str, &str)> + '_ {
        self.entries
            .iter()
            .map(|entry| (entry.key.as_str(), entry.value.as_str()))
    }

    pub fn to_ini_string_with_newline(&self, newline: &str) -> String {
        self.entries
            .iter()
            .map(|entry| format!("{}={}", entry.key, entry.value))
            .collect::<Vec<_>>()
            .join(newline)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IniDocument {
    sections: Vec<IniSection>,
}

impl IniDocument {
    pub fn new() -> Self {
        Self::default()
    }

    /// Parses text using the original section, comment, and key/value regex
    /// behavior: pre-section lines are ignored, duplicate sections merge,
    /// comments are full-line only, and values end at the first semicolon.
    pub fn parse(input: &str) -> Self {
        let mut document = Self::new();
        let mut current_section: Option<usize> = None;

        // StringReader.ReadLine accepts CR, LF, and CRLF; split on either
        // terminator (the empty segment between CRLF is harmless).
        for line in input.split(|character| character == '\r' || character == '\n') {
            if let Some(name) = parse_section_header(line) {
                document.add_section(name);
                current_section = document
                    .sections
                    .iter()
                    .position(|section| section.name.eq_ignore_ascii_case(name));
            }

            let Some(section_index) = current_section else {
                continue;
            };
            if is_comment_line(line) {
                continue;
            }
            if let Some((key, value)) = parse_key_value(line) {
                document.sections[section_index].set(key, value);
            }
        }

        document
    }

    pub fn len(&self) -> usize {
        self.sections.len()
    }

    pub fn is_empty(&self) -> bool {
        self.sections.is_empty()
    }

    pub fn sections(&self) -> impl ExactSizeIterator<Item = &IniSection> + '_ {
        self.sections.iter()
    }

    pub fn section(&self, name: &str) -> Option<&IniSection> {
        self.sections
            .iter()
            .find(|section| section.name.eq_ignore_ascii_case(name))
    }

    pub fn section_mut(&mut self, name: &str) -> Option<&mut IniSection> {
        self.sections
            .iter_mut()
            .find(|section| section.name.eq_ignore_ascii_case(name))
    }

    /// Adds a named section or returns the existing case-insensitive section.
    /// Duplicate section headers therefore merge into the first section.
    pub fn add_section(&mut self, name: impl Into<String>) -> &mut IniSection {
        let name = name.into();
        let index = match self
            .sections
            .iter()
            .position(|section| section.name.eq_ignore_ascii_case(&name))
        {
            Some(index) => index,
            None => {
                self.sections.push(IniSection::new(name));
                self.sections.len() - 1
            }
        };
        &mut self.sections[index]
    }

    /// Replaces a matching section in place or appends it when absent.
    /// Unrelated sections remain untouched, which lets plugin serializers update
    /// modeled sections without dropping sections they do not understand.
    pub fn upsert_section_preserving_unknown(&mut self, section: IniSection) {
        if let Some(index) = self
            .sections
            .iter()
            .position(|existing| existing.name.eq_ignore_ascii_case(&section.name))
        {
            self.sections[index] = section;
        } else {
            self.sections.push(section);
        }
    }

    pub fn upsert_sections_preserving_unknown(
        &mut self,
        sections: impl IntoIterator<Item = IniSection>,
    ) {
        for section in sections {
            self.upsert_section_preserving_unknown(section);
        }
    }

    /// Adds an existing section only if its name is not already present.
    pub fn insert_section(&mut self, section: IniSection) -> bool {
        if self
            .sections
            .iter()
            .any(|existing| existing.name.eq_ignore_ascii_case(&section.name))
        {
            return false;
        }
        self.sections.push(section);
        true
    }

    /// Adds a sequence of existing sections, skipping duplicate names like
    /// INISectionCollection.AddRange.
    pub fn insert_sections(
        &mut self,
        sections: impl IntoIterator<Item = IniSection>,
    ) -> usize {
        let mut inserted = 0;
        for section in sections {
            if self.insert_section(section) {
                inserted += 1;
            }
        }
        inserted
    }

    pub fn remove_section(&mut self, name: &str) -> bool {
        let Some(index) = self
            .sections
            .iter()
            .position(|section| section.name.eq_ignore_ascii_case(name))
        else {
            return false;
        };
        self.sections.remove(index);
        true
    }

    /// Removes and returns a section, matching INISectionCollection.Extract.
    pub fn extract_section(&mut self, name: &str) -> Option<IniSection> {
        let index = self
            .sections
            .iter()
            .position(|section| section.name.eq_ignore_ascii_case(name))?;
        Some(self.sections.remove(index))
    }

    /// Reproduces the Windows editor's Environment.NewLine output.
    /// Compares this document with another using source-compatible INIDiff rules.
    pub fn diff(&self, other: &IniDocument) -> crate::IniDiff {
        crate::IniDiff::new(self, other)
    }

    /// Applies a typed property schema to an existing named section.
    /// Returns false when the section is absent; conversion errors are propagated.
    pub fn parse_section_into<T: 'static>(
        &self,
        name: &str,
        schema: &crate::IniSectionSchema<T>,
        context: &crate::IniConversionContext,
        target: &mut T,
    ) -> Result<bool, crate::IniConversionError> {
        let Some(section) = self.section(name) else {
            return Ok(false);
        };
        schema.parse_section(context, section, target)?;
        Ok(true)
    }

    /// Writes a typed property schema into a named section, creating the section
    /// when necessary and preserving unrelated keys already present.
    pub fn write_section_from<T: 'static>(
        &mut self,
        name: impl Into<String>,
        schema: &crate::IniSectionSchema<T>,
        context: &crate::IniConversionContext,
        source: &T,
    ) -> Result<(), crate::IniConversionError> {
        schema.write_section(context, self.add_section(name), source)
    }

    pub fn to_ini_string(&self) -> String {
        self.to_ini_string_with_newline("\r\n")
    }

    pub fn to_ini_string_with_newline(&self, newline: &str) -> String {
        let separator = format!("{newline}{newline}");
        let sections = self
            .sections
            .iter()
            .map(|section| {
                let mut text = format!("[{}]", section.name);
                if !section.is_empty() {
                    text.push_str(newline);
                    text.push_str(&section.to_ini_string_with_newline(newline));
                }
                text
            })
            .collect::<Vec<_>>();
        format!("{}{newline}", sections.join(&separator))
    }
}

fn parse_section_header(line: &str) -> Option<&str> {
    let line = line.trim_start_matches(char::is_whitespace);
    let rest = line.strip_prefix('[')?;
    let end = rest.find(']')?;
    Some(&rest[..end])
}

fn is_comment_line(line: &str) -> bool {
    let line = line.trim_start_matches(char::is_whitespace);
    line.starts_with('#') || line.starts_with(';')
}

fn parse_key_value(line: &str) -> Option<(&str, &str)> {
    let line = line.trim_start_matches(char::is_whitespace);
    let separator = line.find('=')?;
    let key = line[..separator].trim_end_matches(char::is_whitespace);
    let value = line[separator + 1..]
        .split_once(';')
        .map_or(&line[separator + 1..], |(value, _)| value);
    Some((key, value))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parser_ignores_pre_section_lines_and_full_line_comments() {
        let document = IniDocument::parse(
            "orphan=value\n# preface\n[Basic]\n; comment\n  # another comment\nName=Map",
        );
        assert_eq!(document.len(), 1);
        assert_eq!(document.section("basic").unwrap().get("name"), Some("Map"));
        assert!(!document.section("Basic").unwrap().contains("orphan"));
    }

    #[test]
    fn typed_key_get_and_set_use_value_codecs() {
        let context = crate::IniConversionContext::default();
        let mut section = IniSection::new("Basic");
        section.set_typed("Enabled", &true, &context).unwrap();
        section.set_typed("Count", &42_i32, &context).unwrap();
        assert_eq!(section.get_typed::<bool>("enabled", &context), Ok(true));
        assert_eq!(section.get_typed::<i32>("COUNT", &context), Ok(42));
        assert!(matches!(
            section.get_typed::<i32>("Missing", &context),
            Err(crate::IniConversionError::MissingKey(_))
        ));
    }

    #[test]
    fn parser_accepts_lone_carriage_return_line_endings() {
        let document = IniDocument::parse("[Basic]\rName=Map\rPlayer=P1");
        let section = document.section("Basic").unwrap();
        assert_eq!(section.get("Name"), Some("Map"));
        assert_eq!(section.get("Player"), Some("P1"));
    }

    #[test]
    fn parser_merges_duplicate_sections_and_overwrites_keys_in_place() {
        let document = IniDocument::parse(
            "[Basic]\nName=First\nPlayer=P1\n[bASIC]\nname=Second\n",
        );
        assert_eq!(document.len(), 1);
        let section = document.section("BASIC").unwrap();
        assert_eq!(section.get("NAME"), Some("Second"));
        assert_eq!(
            section.iter().collect::<Vec<_>>(),
            vec![("Name", "Second"), ("Player", "P1")],
        );
    }

    #[test]
    fn parser_matches_key_and_value_regex_whitespace_and_semicolon_rules() {
        let document = IniDocument::parse(
            "  [Map] trailing\n  Key Name   =  value with spaces ; comment=ignored\nURL=https://example.invalid/a=b\n",
        );
        let section = document.section("Map").unwrap();
        assert_eq!(section.get("Key Name"), Some("  value with spaces "));
        assert_eq!(section.get("URL"), Some("https://example.invalid/a=b"));
    }

    #[test]
    fn section_add_extract_and_remove_are_case_insensitive() {
        let mut document = IniDocument::new();
        document.add_section("TeamTypes").set("ALPHA", "record");
        document.add_section("teamtypes").set("BETA", "record");
        assert_eq!(document.len(), 1);
        assert_eq!(document.section("TEAMTYPES").unwrap().len(), 2);

        let extracted = document.extract_section("teamtypes").unwrap();
        assert_eq!(extracted.name(), "TeamTypes");
        assert!(document.is_empty());

        document.add_section("Trigs");
        assert!(document.remove_section("trigs"));
        assert!(!document.remove_section("TRIGS"));
    }

    #[test]
    fn upsert_preserves_unmodeled_sections_and_their_order() {
        let mut document = IniDocument::parse(
            "[Basic]\nName=Old\n\n[ThirdParty]\nOpaque=Keep\n\n[Map]\nWidth=64\n",
        );
        document.upsert_sections_preserving_unknown(vec![
            IniSection::from_records("Basic", vec![("Name".into(), "New".into())]),
            IniSection::from_records("Triggers", vec![("TRIG1".into(), "record".into())]),
        ]);
        assert_eq!(
            document.sections().map(IniSection::name).collect::<Vec<_>>(),
            vec!["Basic", "ThirdParty", "Map", "Triggers"],
        );
        assert_eq!(document.section("Basic").unwrap().get("Name"), Some("New"));
        assert_eq!(document.section("ThirdParty").unwrap().get("Opaque"), Some("Keep"));
        assert_eq!(document.section("Map").unwrap().get("Width"), Some("64"));
    }

    #[test]
    fn insert_sections_skips_duplicate_names_and_preserves_order() {
        let mut document = IniDocument::new();
        document.add_section("First");
        let inserted = document.insert_sections(vec![
            IniSection::new("Second"),
            IniSection::new("first"),
            IniSection::new("Third"),
        ]);
        assert_eq!(inserted, 2);
        assert_eq!(
            document.sections().map(IniSection::name).collect::<Vec<_>>(),
            vec!["First", "Second", "Third"],
        );
    }

    #[test]
    fn typed_section_writer_creates_section_and_keeps_unrelated_values() {
        #[derive(Default)]
        struct Values { number: i32 }
        fn get(value: &Values) -> i32 { value.number }
        fn set(value: &mut Values, number: i32) { value.number = number; }
        let schema = crate::IniSectionSchema::new([
            crate::IniProperty::field("Number", get, set),
        ]);
        let mut document = IniDocument::new();
        document.write_section_from(
            "Basic",
            &schema,
            &crate::IniConversionContext::default(),
            &Values { number: 12 },
        ).unwrap();
        assert_eq!(document.section("basic").unwrap().get("Number"), Some("12"));

        let mut target = Values::default();
        assert!(document.parse_section_into(
            "BASIC",
            &schema,
            &crate::IniConversionContext::default(),
            &mut target,
        ).unwrap());
        assert_eq!(target.number, 12);
        assert!(!document.parse_section_into(
            "Missing",
            &schema,
            &crate::IniConversionContext::default(),
            &mut target,
        ).unwrap());
    }

    #[test]
    fn serialization_preserves_order_empty_sections_and_final_newline() {
        let mut document = IniDocument::new();
        document.add_section("Basic").set("Name", "Map");
        document.add_section("Empty");
        assert_eq!(
            document.to_ini_string_with_newline("\n"),
            "[Basic]\nName=Map\n\n[Empty]\n"
        );
    }

    #[test]
    fn key_replacement_preserves_first_spelling_and_position() {
        let mut section = IniSection::new("Basic");
        section.set("Player", "P1");
        section.set("Name", "First");
        section.set("player", "P2");
        assert_eq!(
            section.iter().collect::<Vec<_>>(),
            vec![("Player", "P2"), ("Name", "First")],
        );
    }
}
