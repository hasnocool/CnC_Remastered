# Model/Terrain.cs — complete source-body guide

Pinned upstream: f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae  
Path: CnCTDRAMapEditor/Model/Terrain.cs  
Blob: 845243e7379ba35cc8c998d81e45b4a374eacc7b

Terrain is a placed terrain-techno model implementing ICellOverlapper, ICellOccupier, INotifyPropertyChanged and ICloneable. It holds a TerrainType reference, logical icon integer, trigger string (default Trigger.None) and tint (default Color.White).

Type and Icon use SetField and raise PropertyChanged only when EqualityComparer<T>.Default detects a changed value. Trigger uses the same notification path. Tint is an auto-property and does not raise PropertyChanged.

OverlapBounds and OccupyMask delegate directly to the current TerrainType. Dimensions and occupancy are therefore type-defined rather than stored in each instance. A null Type would make those computed properties dereference null; callers must assign a valid type before occupancy/overlap queries.

Clone creates a new Terrain and copies Type, Icon and Trigger. It does not copy Tint, so the clone receives the white default even if the source was tinted. Explicit ICloneable.Clone delegates to the typed Clone method.

Rust CellLayers.terrain currently stores only Option<u16>; it does not represent the typed instance, trigger, tint, occupancy mask, overlap bounds or property notifications. No Rust parity implementation or test was performed in this batch.
