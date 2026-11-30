# REDALERT/CDATA.CPP

**Review status:** Partially reviewed — AntHill descriptor, ordered heap registration and theatre initialization inspected; remainder of translation unit remains open.  
**Upstream:** [REDALERT/CDATA.CPP](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/REDALERT/CDATA.CPP)

## Purpose

Defines Red Alert's static game type catalogues, including template type descriptors, and initializes theatre-specific graphics. It is central to understanding which icon-set file belongs to a template and how its map/composition metadata is interpreted.

## Main class: `TemplateTypeClass`

A template type is the reusable definition of a terrain graphic set. It is different from `TemplateClass`, which is one placement in the live map.

## Functions

| Function | Plain-English responsibility |
|---|---|
| `As_Reference` | Returns the registered template type for a given type identifier. |
| `Create_And_Place` | Creates and places an instance of the selected template type. |
| `Create_One_Of` | Creates an instance of the template type. |
| `Display` | Draws the template as a multi-cell composition using its icon-set map; `0xFF` entries are skipped rather than drawn as tiles. |
| `From_Name` | Finds a template type from its text name. |
| `Init` | Loads graphics for template types supported by the chosen theatre and obtains template width/height from icon-set map metadata. |
| `Land_Type` | Determines the land classification for a particular icon/tile within the template. |
| `Occupy_List` | Determines which cells of the template are occupied. |
| `One_Time` | Performs one-time type initialization. |
| `Prep_For_Add` | Prepares a template type for adding to a scenario. |
| `TemplateTypeClass` constructor | Initializes a template type descriptor. |
| `operator new/delete` | Allocate/free template type descriptors using the game's special heap. |

## Critical Red Alert behavior

The Red Alert `Init` path gets each applicable theatre-specific template asset from the MIX archive and reads the template's width and height from the icon-set map metadata. This differs from Tiberian Dawn, where the dimensions are defined by the template type records.

The display/occupancy routines use the icon-set's map of image indices. Empty entries marked `0xFF` are intentional holes. A renderer must preserve these holes and the template's shape; it must not pack every frame into a generic atlas and assume every frame is used.

## Rust port mapping

The Rust port needs a Red Alert-specific template registry/metadata path. A single shared parser can expose semantic icon-set data, but the TD and RA interpretations of dimensions and template metadata must remain variant-aware.


## 6S-C-M — AntHill registration

**Blob:** `572246acc30e1843fc821746d73bb78405c06638`. At lines2461–2468, under FIXIT_ANTS, AntHill uses TEMPLATE_HILL01, THEATERF_TEMPERATE, INI name HILL01 and TXT_ROCK.

Init_Heap (2754–2976) makes209 direct allocations then calls _Watcom_Ugh_Hack (2551–2750), which makes192. Total is401 in enum order when the macro is enabled. AntHill is the final conditional allocation at2748. Its comment incorrectly says TEMPLATE_ROAD36; the expression is AntHill and its descriptor is TEMPLATE_HILL01.

TemplateTypeClass::Init(TheaterType) (3119–3137) clears ImageData, loads only theatre-compatible entries using INI name plus theatre suffix, retrieves ICON data, registers it on Win32 and reads Width/Height from the ICON-set map. As_Reference (3312–3315) directly indexes the type heap without validating the ID.

This is partial body review only. No C++ build, retail HILL01.TEM check or Rust test executed.
