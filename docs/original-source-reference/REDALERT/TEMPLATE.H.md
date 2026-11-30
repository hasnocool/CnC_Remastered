# REDALERT/TEMPLATE.H — header reviewed

**Status:** Header reviewed; complete 93-line header inspected. **Blob:** `710e6a56102e5ea01b32b4c814e87a4f383b329e` at [pinned source](https://github.com/electronicarts/CnC_Remastered_Collection/blob/f1f0d42bc2dcd06d5d1df943c6150ab34bf307ae/REDALERT/TEMPLATE.H).

TemplateClass derives from ObjectClass and represents one placed terrain-template object; it is distinct from TemplateTypeClass in CDATA.CPP. Includes object.h and type.h.

Public data: CCPtr<TemplateTypeClass> Class (type descriptor pointer); unsigned char SaveLoadPadding[8] (save/load compatibility padding).

Declared API: pool operator new(size_t), placement new and operator delete(void*); TemplateClass(TemplateType,CELL pos=-1); NoInit copy constructor; inline virtual destructor (Limbo if GameActive, then clear Class); conversion to TemplateType; static Init; Class_Of; Icon_Number(CELL); no-op Draw_It; virtual Mark(MarkType); Load(Straw&) and Save(Pipe&) const.

Load/Save definitions and callers outside TEMPLATE.CPP remain to be traced. See [complete TEMPLATE.CPP body](TEMPLATE.CPP.md). Rust red_alert_template is a partial host-adapted mapping; its row stride and empty value differ from C++. No build/tests executed.
