# ExtensionMethods and BasicSection default initialization — 6U-B-F.9

Upstream: [electronicarts/CnC_Remastered_Collection](https://github.com/electronicarts/CnC_Remastered_Collection/tree/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae)

Pinned source: `CnCTDRAMapEditor/Utility/ExtensionMethods.cs` (blob `d9b78fef43e456a4b377b50bf1e21b7e9dd23645`). Related call sites: TD `GamePlugin.cs` (blob `ae24699eb1e213ad19ba09f55e50f42aa1a809dc`) and RA `GamePlugin.cs` (blob `c7e4f0ef32ceb50c7e31676f98cf01ca62179e57`).

## Scope and inventory

The complete static `ExtensionMethods` class body was inspected. It contains extension methods for sRGB conversion, reflection-based defaults/copying, rectangle enumeration, singleton/hash-set helpers, byte/string chunking, font fitting and bitmap sharpening. The inventory path advances from Inventory only to Body reviewed. This guide does not claim Rust mapping or tests.

## Method contracts

| Method | Actual behavior | Port requirement / risk |
|---|---|---|
| `ToLinear(float)` | Uses the sRGB threshold 0.04045; below it multiplies by 25/323, otherwise raises ((200v+11)/211) to 12/5. | Preserve constants, branch threshold and floating-point precision. |
| `ToLinear(byte)` | Normalizes byte by 255.0 then calls float overload. | Preserve normalization and overload semantics. |
| `ToSRGB(float)` | Uses threshold 0.0031308; low branch multiplies by 323/25, high branch applies power 5/12 and affine transform. | Preserve source constants and avoid integer arithmetic. |
| `SetDefault<T>(T)` | Reflects runtime type's public instance properties with public setters; for each property with DefaultValueAttribute, assigns Attribute.Value through PropertyInfo.SetValue. | Use explicit typed defaults in Rust. Reflection enumeration order and setter exceptions must not be hidden. |
| `CopyTo<T>(T,T)` | Reflects public instance properties with public getter and setter; copies source property value to destination through setter. It retrieves DefaultValueAttribute into a local that is never used. | Copy all eligible properties; do not accidentally filter defaults. Setter notifications are observable. |
| `Rectangle.Points` | Lazy iterator; y from Top to Bottom exclusive, then x from Left to Right exclusive. | Preserve row-major y-outer ordering and exclusive bounds. |
| `Yield<T>` | Lazy one-element iterator. | Ordinary iterator adapter. |
| `ToHashSet<T>` | Constructs HashSet with supplied comparer or null/default comparer. | Preserve caller-provided equality/hash semantics. |
| `Split(byte[], int)` | Lazy slices at offsets 0, length, 2×length…; each segment length is min(requested, remaining). | Add a positive-length validation to avoid non-progress/infinite iteration for zero/negative values; document deliberate safety divergence. |
| `Split(string, int)` | Same chunk progression, using Substring. | Same positive-length validation; preserve UTF-16 code-unit slicing only if compatibility requires it. |
| `GetAdjustedFont` | Throws if minSize>maxSize. Tests sizes descending max→min, constructs Font, measures string and accepts only if width > Convert.ToInt32(measured width). On failure returns a new min-size Font iff smallestOnFail, otherwise originalFont. | Font measurement is platform/font-backend dependent. Preserve strict greater-than comparison and descending search; use explicit resource ownership in Rust. |
| `Sharpen` | Clones bitmap; locks clone as 24bpp RGB; copies stride×height bytes; convolves interior pixels with fixed 5×5 kernel, clamps channels and copies bytes back. | Preserve pixel format/stride and channel ordering; guard lock/unlock with RAII. The current source has a suspicious write placement described below. |

## Reflection default initialization: exact call chain

Both TD and RA `GamePlugin` constructors execute:

1. `var basicSection = new BasicSection();`
2. `basicSection.SetDefault();`
3. Resolve house types.
4. Assign `basicSection.Player = houseTypes.First().Name`.
5. Construct `Map` with that BasicSection.
6. Subscribe to `Map.BasicSection.PropertyChanged`.

This means defaults are applied before the initial Player assignment and before the Map's change subscriber is attached. The SetDefault property assignments still call each property's SetField/OnPropertyChanged implementation, but at that point there is no Map-level subscriber yet.

SetDefault does not inspect NonSerializedINIKey. Consequently BasePlayer's DefaultValue(null) is assigned even though the generic INI writer later excludes BasePlayer. It also applies inherited properties and variant-specific properties because GetType() returns the concrete derived BasicSection type and GetProperties(Public|Instance) includes inherited public properties.

The exact property enumeration order is reflection/runtime-defined and must not be used as a deterministic Rust contract. The source does not catch reflection, conversion or setter exceptions.

## CopyTo behavior

CopyTo enumerates public instance properties requiring public getter and setter, reads each source value and assigns it to the destination through the setter. The local DefaultValueAttribute lookup is unused; therefore the helper does not skip defaults. Changed values can raise destination PropertyChanged notifications. The source performs no null/type compatibility checks beyond what reflection enforces and catches no exceptions.

## BasicSettings integration

Pinned `Controls/BasicSettings.cs` (blob `a6426ff95b55dae5c58b1e41da857d4e8d1f413b`) populates player/base selectors from `plugin.Map.Houses.Select(h => h.Type.Name)` and all movie selectors from `plugin.Map.MovieTypes`. It binds CarryOverMoney, Name, Percent, Player, Author, SoloMission, Intro, Brief, Action, Win and Lose for both variants.

- TD: binds BuildLevel; hides Base and Win2/Win3/Win4 labels/controls.
- RA: hides BuildLevel; binds BasePlayer and Win2/Win3/Win4.
- Initial enablement and CheckedChanged both enable/disable Intro, Brief, Action, Lose and Win1–Win4 according to SoloMission checkbox state.

The constructor uses dynamic BasicSection binding and relies on the correct plugin variant. UI binding errors are not caught in this constructor.

Pinned designer blob `91b4f7dea0aeaa1f33be834fa977c55a5d201d7f`: two-column, seventeen-row TableLayoutPanel, 300×403 initial size, fill docking; selector ComboBoxes are DropDownList; NumericUpDown controls are initialized with BeginInit/EndInit; the checkbox has one CheckedChanged hookup. Dispose(bool) disposes the component container when disposing is true, then calls base.Dispose.

Pinned ResX blob `1af7de150c99c12dd67a509fe57c10d63e4eeb04`: four actual resheaders (resmimetype, version, reader, writer); zero data, metadata and assembly elements. XML schema examples are inside a comment and are not resource payloads.

## Sharpen source anomaly requiring explicit handling

The source loops x/y over the image interior, then loops filterX/filterY. However, destination writeback to `result[x,y]` is placed inside the outer filterX loop, after the filterY loop. Therefore it repeatedly stores partial convolution sums rather than one final sum after all 25 kernel taps. The final stored result is the accumulation through filterX=4, but each filterX iteration re-applies the full bias term. This appears inconsistent with a conventional 5×5 convolution. It is a source-derived defect hypothesis; preserve as an explicit parity decision and verify with a tiny deterministic bitmap fixture before changing behavior.

Only interior pixels are written; border pixels retain the cloned original. LockBits/UnlockBits is not protected by finally, so an exception during processing can leave the bitmap locked. The clone is returned; original bitmap is not modified.

## Rust mapping and evidence

No concrete Rust mapping is claimed for this source file. The existing Rust INI document module is lexical and does not yet implement BasicSection typed defaults or reflection-equivalent property codecs. Required implementation work:

- explicit TD/RA BasicSection records and deterministic default constructors;
- default application before initial Player assignment;
- RA bool converter and percentage codecs with MapContext semantics;
- explicit copy semantics and change-event ordering where UI state depends on it;
- color conversion helpers with source constants;
- bounded byte/string chunk iterators;
- image sharpen implementation with an explicit decision on the source writeback anomaly and RAII pixel lock.

No Cargo, .NET runtime, formatting, Clippy, pixel differential or retail tests were executed in this run. Source review is not parity verification.
