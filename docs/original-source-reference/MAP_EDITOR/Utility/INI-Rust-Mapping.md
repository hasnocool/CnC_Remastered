# Utility/INI.cs — complete source and Rust mapping guide

Pinned upstream: `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`

Source: `CnCTDRAMapEditor/Utility/INI.cs` (18,330 bytes; blob `644962ee1633100acb4e1c9e5733b480f8bdaa9d`).

## Responsibilities

The file implements four related layers: lexical INI parsing and ordered storage; section/document encoding; structural diff reporting; and reflection-based conversion between INI keys and public object properties.

## Lexical rules

- SectionRegex: `^\\s*\\[([^\\]]*)\\]`; leading whitespace is accepted, the first closing bracket ends the name, and trailing text is not rejected.
- KeyValueRegex: `^\\s*(.*?)\\s*=([^;]*)`; leading whitespace is ignored, whitespace immediately before '=' is removed by the lazy key capture, and the value ends at the first semicolon. Value whitespace is otherwise retained.
- CommentRegex: `^\\s*(#|;)`; comments are skipped only once a current section exists.
- Lines before the first section are ignored. Blank and non-key lines are ignored.
- Repeated section names merge using OrdinalIgnoreCase. Repeated keys replace the value while OrderedDictionary retains the original key entry position/spelling.

## Types and operations

- `INIHelpers`: three compiled regexes and diff-prefix mapping Added='+', Removed='-', Updated='@'.
- `INIKeyValueCollection`: case-insensitive OrderedDictionary; indexer throws KeyNotFoundException on missing read and ArgumentNullException on null write key; Contains, Get<T>/Set<T> via TypeDescriptor, Remove and insertion-order enumeration.
- `INISection`: immutable-after-construction Name, public Keys, indexer, Empty, Parse(TextReader/string), ordered enumeration and key=value encoding.
- `INISectionCollection`: ordered case-insensitive sections; Add(name) returns existing or creates; Add(section) rejects null/duplicate; AddRange; Remove; Extract removes and returns; enumeration preserves insertion order.
- `INI`: owns Sections; Parse(TextReader/string) tracks current section and merges repeated headers; ToString emits [name], optional body, blank line between sections and a final Environment.NewLine.
- `INIDiffType`: flags None=0, Added=1, Removed=2, Updated=4, AddedOrUpdated=5.
- `INISectionDiff`: maps keys to change flags; section-level Added/Removed marks every key; comparison removes unchanged keys and marks changed/new keys Updated/Added, with Type None when no differences.
- `INIDiff`: case-insensitive section diff map; compares left and right sections, adds/removes whole sections, then filters unchanged entries. Its key dictionary uses ordinary Dictionary<string,...> for key names, so key comparer behavior differs from the case-insensitive source collections.
- `NonSerializedINIKeyAttribute`: property marker excluded from reflection conversion.

## Reflection conversion

`ParseSection<T>` obtains TypeDescriptor properties and public instance properties with setters. It skips NonSerializedINIKey, looks up matching section keys, selects the descriptor converter (fallback TypeDescriptor converter), and converts from string. FormatException for bool alone falls back to case-insensitive yes/no; other errors propagate. Missing keys leave existing object values unchanged.

`WriteSection<T>` visits public instance properties with getters, skips NonSerializedINIKey, writes value types even when default and reference types only when non-null, and uses TypeDescriptor conversion to string when supported. The overloads without context pass null.

## Rust implementation

`crates/map-editor-model/src/ini_document.rs` implements the lexical/document subset: ordered case-insensitive keys and sections, stable spelling/position on replacement, add/remove/extract, repeated-section merge, source-like lexical scanning and encoding. It is registered as `map_editor_model::ini_document`.

Not yet implemented: generic TypeDescriptor/reflection conversion, typed per-record adapters, NonSerializedINIKey equivalent, INIDiff/INISectionDiff, exact .NET newline behavior, and integration into TD/RA GamePlugin load/save. This is a partial mapping only; inventory status remains Body reviewed.

## Verification

Five unit tests were authored for ordering/case behavior, repeated sections/comments/preamble, value whitespace/semicolon handling, permissive section headers, and extraction/removal. They were not executed in this remote GitHub-only run. No compile, formatting, Clippy or runtime parity result is claimed.
