# REDALERT/FLY.H — header audit

Upstream pin: `f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae`
Blob: `b02163e4640749cef92eeed26d7696a6962bb255` · 74 lines.

## Contract

- `ImpactType : unsigned char`: IMPACT_NONE, IMPACT_NORMAL, IMPACT_EDGE.
- `FlyClass` is a public base for flying objects.
- Normal constructor initializes private SpeedAccum=0 and SpeedAdd=MPH_IMMOBILE.
- NoInit constructor's inline body intentionally leaves both fields untouched. The exact containing-object load/fixup path was not traced in this tranche; consumers must establish valid state before calling Physics.
- Destructor is empty.

## Public API

| Signature | Behavior |
|---|---|
| `void Fly_Speed(int speed, MPHType maximum)` | Set throttle-derived fixed-point speed increment. |
| `ImpactType Physics(COORDINATE &coord, DirType facing)` | Mutate coordinate and return movement/edge result. |
| `MPHType Get_Speed() const` | Return SpeedAdd. |

## Private members

- `unsigned SpeedAccum`: residual lepton accumulator.
- `MPHType SpeedAdd`: per-frame movement increment.

Both are private. Header status: **Header reviewed**. No integrated Rust equivalent or executed verification.
