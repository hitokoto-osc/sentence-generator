use std::borrow::Cow;

use specta::{
    Format, FormatError, Type, Types,
    datatype::{DataType, Primitive},
};
use specta_util::Remapper;

// Protocol milliseconds are well within JS's safe integer range.
pub struct TsFormat(Remapper);

impl Default for TsFormat {
    fn default() -> Self {
        Self(
            Remapper::new()
                .rule(
                    DataType::Primitive(Primitive::i64),
                    specta_typescript::Number::<()>::definition(&mut Types::default()),
                )
                .rule(
                    DataType::Primitive(Primitive::u64),
                    specta_typescript::Number::<()>::definition(&mut Types::default()),
                ),
        )
    }
}

impl Format for TsFormat {
    fn map_types(&self, types: &Types) -> Result<Cow<'_, Types>, FormatError> {
        let types = specta_serde::Format.map_types(types)?;
        Ok(Cow::Owned(self.0.remap_types(types.into_owned())))
    }
    fn map_type(&self, types: &Types, dt: &DataType) -> Result<Cow<'_, DataType>, FormatError> {
        let dt = specta_serde::Format.map_type(types, dt)?;
        Ok(Cow::Owned(self.0.remap_dt(dt.into_owned())))
    }
}
