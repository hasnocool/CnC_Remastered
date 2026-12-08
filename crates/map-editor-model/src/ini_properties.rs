//! Typed, explicit counterpart to source INI ParseSection/WriteSection.
//! C# discovers properties at runtime through TypeDescriptor and reflection.
//! Rust declares a typed schema once instead of claiming runtime reflection.

use std::fmt;
use std::sync::Arc;
use crate::IniSection;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IniConversionContext {
    pub culture_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IniConversionError {
    Format(String),
    MissingKey(String),
    Unsupported(String),
    Other(String),
}

impl fmt::Display for IniConversionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Format(s) | Self::MissingKey(s) | Self::Unsupported(s) | Self::Other(s) => f.write_str(s),
        }
    }
}
impl std::error::Error for IniConversionError {}

pub trait IniValueCodec: Sized + Send + Sync + 'static {
    fn can_parse_ini(_context: &IniConversionContext) -> bool { true }
    fn can_format_ini(_context: &IniConversionContext) -> bool { true }
    fn parse_ini(value: &str, context: &IniConversionContext) -> Result<Self, IniConversionError>;
    fn format_ini(&self, context: &IniConversionContext) -> Result<String, IniConversionError>;
}

impl IniValueCodec for String {
    fn parse_ini(value: &str, _: &IniConversionContext) -> Result<Self, IniConversionError> {
        Ok(value.to_owned())
    }
    fn format_ini(&self, _: &IniConversionContext) -> Result<String, IniConversionError> {
        Ok(self.clone())
    }
}

impl IniValueCodec for bool {
    fn parse_ini(value: &str, _: &IniConversionContext) -> Result<Self, IniConversionError> {
        if value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("yes") {
            Ok(true)
        } else if value.eq_ignore_ascii_case("false") || value.eq_ignore_ascii_case("no") {
            Ok(false)
        } else {
            Err(IniConversionError::Format(format!("invalid Boolean value: {value}")))
        }
    }
    fn format_ini(&self, _: &IniConversionContext) -> Result<String, IniConversionError> {
        Ok(if *self { "True" } else { "False" }.to_owned())
    }
}

macro_rules! impl_integer_codec {
    ($($type:ty),* $(,)?) => {$(
        impl IniValueCodec for $type {
            fn parse_ini(value: &str, _: &IniConversionContext) -> Result<Self, IniConversionError> {
                value.parse::<Self>().map_err(|error| IniConversionError::Format(error.to_string()))
            }
            fn format_ini(&self, _: &IniConversionContext) -> Result<String, IniConversionError> {
                Ok(self.to_string())
            }
        }
    )*};
}
impl_integer_codec!(i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize);

macro_rules! impl_float_codec {
    ($($type:ty),* $(,)?) => {$(
        impl IniValueCodec for $type {
            fn parse_ini(value: &str, _: &IniConversionContext) -> Result<Self, IniConversionError> {
                value.parse::<Self>().map_err(|error| IniConversionError::Format(error.to_string()))
            }
            fn format_ini(&self, _: &IniConversionContext) -> Result<String, IniConversionError> {
                Ok(self.to_string())
            }
        }
    )*};
}
impl_float_codec!(f32, f64);

type Parser<T> = Arc<dyn Fn(&mut T, &str, &IniConversionContext) -> Result<(), IniConversionError> + Send + Sync>;
type Writer<T> = Arc<dyn Fn(&T, &IniConversionContext) -> Result<Option<String>, IniConversionError> + Send + Sync>;

pub struct IniProperty<T> {
    name: &'static str,
    serialized: bool,
    parser: Option<Parser<T>>,
    writer: Option<Writer<T>>,
}

impl<T: 'static> IniProperty<T> {
    pub fn field<V: IniValueCodec>(
        name: &'static str,
        getter: fn(&T) -> V,
        setter: fn(&mut T, V),
    ) -> Self {
        Self {
            name,
            serialized: true,
            parser: Some(Arc::new(move |target, value, context| {
                if V::can_parse_ini(context) {
                    setter(target, V::parse_ini(value, context)?);
                }
                Ok(())
            })),
            writer: Some(Arc::new(move |target, context| {
                if V::can_format_ini(context) {
                    Ok(Some(getter(target).format_ini(context)?))
                } else {
                    Ok(None)
                }
            })),
        }
    }

    pub fn optional_field<V: IniValueCodec>(
        name: &'static str,
        getter: fn(&T) -> Option<V>,
        setter: fn(&mut T, V),
    ) -> Self {
        Self {
            name,
            serialized: true,
            parser: Some(Arc::new(move |target, value, context| {
                if V::can_parse_ini(context) {
                    setter(target, V::parse_ini(value, context)?);
                }
                Ok(())
            })),
            writer: Some(Arc::new(move |target, context| {
                if !V::can_format_ini(context) {
                    return Ok(None);
                }
                getter(target).map(|value| value.format_ini(context)).transpose()
            })),
        }
    }

    pub fn non_serialized(mut self) -> Self {
        self.serialized = false;
        self
    }

    pub fn write_only<V: IniValueCodec>(name: &'static str, getter: fn(&T) -> V) -> Self {
        Self {
            name,
            serialized: true,
            parser: None,
            writer: Some(Arc::new(move |target, context| {
                if V::can_format_ini(context) {
                    Ok(Some(getter(target).format_ini(context)?))
                } else {
                    Ok(None)
                }
            })),
        }
    }

    pub fn read_only<V: IniValueCodec>(name: &'static str, setter: fn(&mut T, V)) -> Self {
        Self {
            name,
            serialized: true,
            parser: Some(Arc::new(move |target, value, context| {
                if V::can_parse_ini(context) {
                    setter(target, V::parse_ini(value, context)?);
                }
                Ok(())
            })),
            writer: None,
        }
    }
}

pub struct IniSectionSchema<T> {
    properties: Vec<IniProperty<T>>,
}

impl<T: 'static> IniSectionSchema<T> {
    pub fn new(properties: impl IntoIterator<Item = IniProperty<T>>) -> Self {
        Self { properties: properties.into_iter().collect() }
    }

    pub fn parse_section(
        &self,
        context: &IniConversionContext,
        section: &IniSection,
        target: &mut T,
    ) -> Result<(), IniConversionError> {
        for property in &self.properties {
            if !property.serialized || !section.contains(property.name) {
                continue;
            }
            if let Some(parser) = &property.parser {
                parser(target, section.get(property.name).expect("contains key"), context)?;
            }
        }
        Ok(())
    }

    pub fn write_section(
        &self,
        context: &IniConversionContext,
        section: &mut IniSection,
        source: &T,
    ) -> Result<(), IniConversionError> {
        for property in &self.properties {
            if !property.serialized {
                continue;
            }
            if let Some(writer) = &property.writer {
                if let Some(value) = writer(source, context)? {
                    section.set(property.name, value);
                }
            }
        }
        Ok(())
    }

    pub fn property_names(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.properties.iter().filter(|property| property.serialized).map(|property| property.name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Default, PartialEq)]
    struct Sample { name: String, enabled: bool, count: i32, optional: Option<String>, transient: String }
    fn get_name(v: &Sample) -> String { v.name.clone() }
    fn set_name(v: &mut Sample, x: String) { v.name = x; }
    fn get_enabled(v: &Sample) -> bool { v.enabled }
    fn set_enabled(v: &mut Sample, x: bool) { v.enabled = x; }
    fn get_count(v: &Sample) -> i32 { v.count }
    fn set_count(v: &mut Sample, x: i32) { v.count = x; }
    fn get_optional(v: &Sample) -> Option<String> { v.optional.clone() }
    fn set_optional(v: &mut Sample, x: String) { v.optional = Some(x); }
    fn get_transient(v: &Sample) -> String { v.transient.clone() }
    fn set_transient(v: &mut Sample, x: String) { v.transient = x; }

    fn schema() -> IniSectionSchema<Sample> {
        IniSectionSchema::new([
            IniProperty::field("Name", get_name, set_name),
            IniProperty::field("Enabled", get_enabled, set_enabled),
            IniProperty::field("Count", get_count, set_count),
            IniProperty::optional_field("Optional", get_optional, set_optional),
            IniProperty::field("Transient", get_transient, set_transient).non_serialized(),
        ])
    }

    #[test]
    fn parses_properties_case_insensitively_and_accepts_yes_no_booleans() {
        let section = IniSection::from_records("Sample", vec![
            ("nAME".into(), "Map".into()), ("enabled".into(), "yes".into()), ("COUNT".into(), "42".into()),
        ]);
        let mut value = Sample::default();
        schema().parse_section(&IniConversionContext::default(), &section, &mut value).unwrap();
        assert_eq!(value.name, "Map");
        assert!(value.enabled);
        assert_eq!(value.count, 42);
    }

    #[test]
    fn writer_omits_null_and_nonserialized_properties_but_preserves_other_keys() {
        let mut section = IniSection::from_records("Sample", vec![("Other".into(), "preserve".into())]);
        let value = Sample { name: "Map".into(), enabled: true, count: 7, optional: None, transient: "private".into() };
        schema().write_section(&IniConversionContext::default(), &mut section, &value).unwrap();
        assert_eq!(section.get("Other"), Some("preserve"));
        assert_eq!(section.get("Name"), Some("Map"));
        assert_eq!(section.get("Enabled"), Some("True"));
        assert_eq!(section.get("Count"), Some("7"));
        assert_eq!(section.get("Optional"), None);
        assert_eq!(section.get("Transient"), None);
    }

    #[test]
    fn parser_returns_conversion_errors_without_silent_defaulting() {
        let section = IniSection::from_records("Sample", vec![("Count".into(), "not-an-integer".into())]);
        let mut value = Sample::default();
        assert!(schema().parse_section(&IniConversionContext::default(), &section, &mut value).is_err());
        assert_eq!(value.count, 0);
    }

    #[test]
    fn unsupported_converter_capabilities_are_skipped_like_type_descriptor() {
        struct UnsupportedValue;
        impl IniValueCodec for UnsupportedValue {
            fn can_parse_ini(_: &IniConversionContext) -> bool { false }
            fn can_format_ini(_: &IniConversionContext) -> bool { false }
            fn parse_ini(_: &str, _: &IniConversionContext) -> Result<Self, IniConversionError> {
                unreachable!("unsupported converters are not invoked")
            }
            fn format_ini(&self, _: &IniConversionContext) -> Result<String, IniConversionError> {
                unreachable!("unsupported converters are not invoked")
            }
        }
        #[derive(Default)]
        struct Model { value: bool }
        fn get(_: &Model) -> UnsupportedValue { UnsupportedValue }
        fn set(model: &mut Model, _: UnsupportedValue) { model.value = true; }
        let schema = IniSectionSchema::new([
            IniProperty::field("Unsupported", get, set),
        ]);
        let input = IniSection::from_records(
            "Model",
            vec![("Unsupported".into(), "anything".into())],
        );
        let mut model = Model::default();
        schema.parse_section(&IniConversionContext::default(), &input, &mut model).unwrap();
        assert!(!model.value);
        let mut output = IniSection::new("Model");
        schema.write_section(&IniConversionContext::default(), &mut output, &model).unwrap();
        assert!(!output.contains("Unsupported"));
    }

    #[test]
    fn read_only_and_write_only_properties_are_supported() {
        #[derive(Default)]
        struct Partial { read: i32, write: i32 }
        fn set_read(v: &mut Partial, x: i32) { v.read = x; }
        fn get_write(v: &Partial) -> i32 { v.write }
        let schema = IniSectionSchema::new([
            IniProperty::read_only("Read", set_read),
            IniProperty::write_only("Write", get_write),
        ]);
        let mut value = Partial { read: 0, write: 9 };
        let input = IniSection::from_records("Partial", vec![("Read".into(), "3".into())]);
        schema.parse_section(&IniConversionContext::default(), &input, &mut value).unwrap();
        let mut output = IniSection::new("Partial");
        schema.write_section(&IniConversionContext::default(), &mut output, &value).unwrap();
        assert_eq!(output.get("Read"), None);
        assert_eq!(output.get("Write"), Some("9"));
    }
}
