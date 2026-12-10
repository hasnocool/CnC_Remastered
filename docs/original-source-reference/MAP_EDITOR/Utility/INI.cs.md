# Utility/INI.cs — complete source-body guide

Pinned upstream: f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae  
Path: CnCTDRAMapEditor/Utility/INI.cs  
Blob: 644962ee1633100acb4e1c9e5733b480f8bdaa9d

## Purpose and dependencies

This file implements the map editor's INI document model, parser, serializer, reflection-based object-section codec and structural diff representation. Both game plugins use it. It is not the engine INIBIN format and is not equivalent to crates/rts-core/src/inibin.rs.

Dependencies include OrderedDictionary, TypeDescriptor/converters, reflection, regular expressions, LINQ and text readers/writers. The file performs no filesystem I/O: callers supply TextReader/string input and receive in-memory structures or formatted strings.

## Lexical helpers

- SectionRegex: ^\\s*\\[([^\\]]*)\\]; accepts leading whitespace and captures through the first closing bracket. It does not require the remainder of the line to be empty.
- KeyValueRegex: ^\\s*(.*?)\\s*=([^;]*); captures the shortest key before '=', and truncates the value at the first semicolon.
- CommentRegex: ^\\s*(#|;); document parsing skips full-line comments only after a current section exists.
- DiffPrefix maps Added to +, Removed to -, Updated to @, otherwise empty.

## Ordered key/value and section collections

INIKeyValueCollection owns a private readonly OrderedDictionary using OrdinalIgnoreCase. Its indexer throws KeyNotFoundException for a missing read and ArgumentNullException for a null write key; writes replace existing values. Count/Contains/Remove are direct collection operations. Generic Get/Set use TypeDescriptor converters for struct values. Enumeration yields insertion-ordered string tuples.

INISection owns a public readonly Keys collection and a Name with private setter. Parse(TextReader) reads until EOF and applies only KeyValueRegex; it does not itself filter comments. Parse(string) wraps StringReader. ToString emits key=value lines in insertion order without a trailing newline of its own.

INISectionCollection owns an OrdinalIgnoreCase OrderedDictionary. Add(name) returns an existing section or creates one; Add(section) rejects null/duplicate names; AddRange preserves enumeration order; Remove returns false for missing names; Extract removes and returns a section. Its indexer returns null when absent.

## Document parser and formatter

INI.Parse(TextReader) tracks a current section, initially null. For every line it first tests SectionRegex; a match switches to Sections.Add(name), which merges repeated section headers. If no section has yet been seen, the line is ignored. Within a section, full-line #/; comments are skipped; other lines are passed to INISection.Parse. Lines matching neither header nor key/value are silently ignored. Duplicate keys overwrite existing values; lookup is case-insensitive.

INI.Parse(string) wraps and disposes a StringReader. Enumeration follows section insertion order. ToString writes [name], then nonempty key lines, separates sections with two Environment.NewLine sequences, and always appends one final Environment.NewLine. Empty sections are retained.

## Diff model

INIDiffType is a flags enum: None=0, Added=1, Removed=2, Updated=4, AddedOrUpdated=5. INISectionDiff stores a key-to-diff-kind dictionary. Comparing two sections initially marks all left keys Removed, then removes identical right keys, marks differing common keys Updated, and marks right-only keys Added. Its final Type is Updated whenever any key difference remains; an empty difference is None. Its string output uses the helper prefix per key.

INIDiff compares left/right section collections, records removed/changed/added sections, then filters None entries. Confirmed source inconsistency: its field starts as an OrdinalIgnoreCase Dictionary but the final LINQ ToDictionary assignment creates a new dictionary without passing that comparer. Later lookup can therefore become case-sensitive. This should be covered by a regression test before changing compatibility behavior.

## Reflection codec

NonSerializedINIKeyAttribute applies to properties.

INI.ParseSection(context, section, data) obtains TypeDescriptor property descriptors and reflects public instance properties with a public setter. It skips attributed properties and absent keys. For present keys it chooses the descriptor converter if found, otherwise TypeDescriptor.GetConverter(property.PropertyType). If the converter cannot convert from string, the key is ignored. If supported, it calls ConvertFromString(context, value) and sets the property. Only FormatException is caught. For bool properties, the fallback lowercases the text and accepts no/yes; any other text rethrows. Non-bool FormatException rethrows. Other exceptions propagate.

INI.WriteSection(context, section, data) reflects public instance properties with a public getter, skips attributed properties, reads each value, and writes when the declared property type is a value type or the reference value is non-null. It selects the same converter precedence and writes only when CanConvertTo(context, string) succeeds. Unsupported properties are silently omitted. Null reference values are omitted; default value types are still serialized unless caller/converter policy says otherwise.

Convenience overloads pass null context. MapContext-aware converters therefore require callers to use contextual overloads when resolving map-specific values.

## Callers and Rust comparison

Both TD and RA GamePlugin implementations use this codec for scenario sections and preserve unrecognized sections by extracting recognized ones and retaining the remainder. SteamSection and MapSection records rely on TypeDescriptor conversion/default metadata. Rust currently has raw TD BIN and RA MapPack decoders, but no ordered editor INI document, reflection/converter equivalent, unknown-section round-trip model or complete scenario serializer.

## Port requirements and tests

Preserve case-insensitive ordered section/key semantics, duplicate merge/overwrite behavior, lexical parsing separately from variant-specific schemas, explicit converter context, and unknown-section order. Test full-line comments, semicolon truncation, empty/repeated sections, malformed lines, duplicate keys, culture behavior, yes/no bool fallback, unsupported converters, exception propagation, nonserialized properties and INIDiff case handling.

No Rust implementation or tests were changed/executed in this audit. No claim of Rust mapping, testing or completion is made.


## Rust structural-diff mapping — 6U-B-F.5

The pinned source INIDiffType numeric values are preserved as IniDiffType constants (None=0, Added=1, Removed=2, Updated=4, AddedOrUpdated=5). IniSectionDiff stores ordered key/kind pairs. A section comparison starts with every left key marked Removed, removes exact-value matches, marks changed common keys Updated, and appends right-only keys as Added. The resulting section kind is None for no differences and Updated for any key-level difference. A wholly added/removed section marks every contained key with the corresponding kind.

IniDiff::new walks left sections first, omits unchanged sections, then appends right-only sections. Exact source comparer quirk is retained: the constructor initially creates a case-insensitive section dictionary, but the final ToDictionary call creates a default case-sensitive dictionary. Consequently section-diff lookup after construction is case-sensitive. IniSectionDiff key lookup is also case-sensitive because its source dictionary uses the default comparer. encode emits the source prefixes (+, -, @) and indents key lines.

Rust implementation: crates/map-editor-model/src/ini_document.rs, IniDiffType, IniSectionDiff, and IniDiff. Four deterministic tests cover key classifications, section additions/removals/unchanged filtering, comparer behavior, and formatted prefixes. They are authored but have not been executed in this environment.

Still outstanding: TypeDescriptor/PropertyDescriptor converter semantics, contextual conversion, public-property reflection rules, NonSerializedINIKeyAttribute, bool yes/no fallback and exception propagation, and integration into both GamePlugin scenario load/save lifecycles. This tranche does not advance the inventory row to Rust-mapped or Tested.
