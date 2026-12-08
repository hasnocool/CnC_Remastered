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

INIDiff compares left/right section collections, records removed/changed/added sections, then filters None entries. Confirmed source inconsistency: its field starts as an OrdinalIgnoreCase Dictionary but the final LINQ ToDictionary assignment creates a new dictionary without passing that comparer. Later lookup is therefore case-sensitive. The Rust mapping reproduces this behavior and has an authored regression test (not executed).

## Reflection codec

NonSerializedINIKeyAttribute applies to properties.

INI.ParseSection(context, section, data) obtains TypeDescriptor property descriptors and reflects public instance properties with a public setter. It skips attributed properties and absent keys. For present keys it chooses the descriptor converter if found, otherwise TypeDescriptor.GetConverter(property.PropertyType). If the converter cannot convert from string, the key is ignored. If supported, it calls ConvertFromString(context, value) and sets the property. Only FormatException is caught. For bool properties, the fallback lowercases the text and accepts no/yes; any other text rethrows. Non-bool FormatException rethrows. Other exceptions propagate.

INI.WriteSection(context, section, data) reflects public instance properties with a public getter, skips attributed properties, reads each value, and writes when the declared property type is a value type or the reference value is non-null. It selects the same converter precedence and writes only when CanConvertTo(context, string) succeeds. Unsupported properties are silently omitted. Null reference values are omitted; default value types are still serialized unless caller/converter policy says otherwise.

Convenience overloads pass null context. MapContext-aware converters therefore require callers to use contextual overloads when resolving map-specific values.

## Callers and Rust comparison

Both TD and RA GamePlugin implementations use this codec for scenario sections and preserve unrecognized sections by extracting recognized ones and retaining the remainder. SteamSection and MapSection records rely on TypeDescriptor conversion/default metadata. Rust now has `map-editor-model::ini_codec` with ordered sections and keys, ASCII case-insensitive lookup, duplicate section merge, duplicate key overwrite-in-place, source-compatible section/key regex behavior, full-line comment skipping, first-semicolon value truncation, section extraction/removal, AddRange-style ordered insertion, typed Get/Set conversion, unknown-section-preserving upserts, and Windows CRLF formatting. `MapDocument` now bridges TeamTypes and Triggers section records to the separate TD/RA readers and writers, including the RA `[Trigs]` versus TD `[Triggers]` section-name difference. The codec does not yet implement TypeDescriptor/reflection conversion, INIDiff, culture-sensitive typed conversion, or automatic plugin unknown-section preservation.

## Port requirements and tests

Preserve case-insensitive ordered section/key semantics, duplicate merge/overwrite behavior, lexical parsing separately from variant-specific schemas, explicit converter context, and unknown-section order. Test full-line comments, semicolon truncation, empty/repeated sections, malformed lines, duplicate keys, culture behavior, yes/no bool fallback, unsupported converters, exception propagation, nonserialized properties and INIDiff case handling.

Eleven INI codec tests are authored but have not been executed. Exact non-ASCII .NET OrdinalIgnoreCase folding remains open; the current collection comparer matches the ASCII scenario identifier alphabet. Runtime TypeDescriptor discovery, exact culture-sensitive converter parity, full plugin-wide load/save lifecycle, preservation of unmodeled keys inside rewritten known sections, and retail validation remain open. INIDiff now has a partial typed mapping, documented below. No build, test, formatting, or Clippy run is claimed.


## INIDiff and typed section-property schema

The Rust feature branch now contains `map-editor-model::ini_diff`, including `IniDiffType` flags/prefixes, ordered section and key differences, case-insensitive section matching during comparison, but case-sensitive final section lookup after the source's LINQ `ToDictionary` rebuild; per-section key-diff lookup is also case-sensitive. It reports whole-section additions/removals, key additions/removals/updates, and emits the source-style `+`, `-`, and `@` report with tab-indented key lines. Eight INI diff tests are authored but not executed.

The branch also contains `map-editor-model::ini_properties`, a typed schema counterpart to `INI.ParseSection` and `INI.WriteSection`. It supports read/write, read-only and write-only properties, explicit non-serialized fields, custom `IniValueCodec` converters with a context, Boolean yes/no input, and omission of nullable values on write. This is an explicit Rust schema rather than runtime reflection: Rust does not provide the C# TypeDescriptor/property-reflection behavior automatically. Built-in numeric converters currently use invariant Rust parsing/formatting; current-culture TypeConverter behavior, converter discovery/custom TypeDescriptor providers, and exact exception compatibility remain open. Converter capability checks are modeled so unsupported conversions are skipped. Five property-schema tests are authored but not executed.
