use hitokoto_bundle_parser::{Expected, Limits, ParseError, SentenceDecoder};
use hitokoto_bundle_schema::v1::Sentence;
use serde::Serialize;
use wasm_bindgen::prelude::*;

fn error(e: ParseError) -> JsError {
    JsError::new(&format!("{e:?}"))
}

#[wasm_bindgen]
pub struct Decoder {
    inner: Option<SentenceDecoder>,
}
#[wasm_bindgen]
impl Decoder {
    #[wasm_bindgen(constructor)]
    pub fn new(limit: usize, key: Option<String>) -> Result<Decoder, JsError> {
        let limits = Limits {
            max_element_bytes: limit,
            ..Limits::default()
        };
        Ok(Self {
            inner: Some(
                SentenceDecoder::try_new("chunk", limits, Expected::default(), key)
                    .map_err(error)?,
            ),
        })
    }
    pub fn push_obj(&mut self, chunk: &[u8]) -> Result<JsValue, JsError> {
        self.rows(chunk)?
            .serialize(&serde_wasm_bindgen::Serializer::new().serialize_missing_as_null(true))
            .map_err(|e| JsError::new(&e.to_string()))
    }
    pub fn push_json(&mut self, chunk: &[u8]) -> Result<String, JsError> {
        serde_json::to_string(&self.rows(chunk)?).map_err(|e| JsError::new(&e.to_string()))
    }
    pub fn finish(&mut self) -> Result<(), JsError> {
        self.inner
            .take()
            .ok_or_else(|| JsError::new("finished"))?
            .finish()
            .map_err(error)?;
        Ok(())
    }
}
impl Decoder {
    fn rows(&mut self, mut bytes: &[u8]) -> Result<Vec<Sentence>, JsError> {
        let inner = self
            .inner
            .as_mut()
            .ok_or_else(|| JsError::new("finished"))?;
        let mut rows = Vec::new();
        while !bytes.is_empty() {
            if let Some(row) = inner.next_element(&mut bytes).map_err(error)? {
                rows.push(row);
            }
        }
        Ok(rows)
    }
}
