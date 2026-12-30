use super::{MAX_IMPORT_BYTES, MAX_JSON_DEPTH, MAX_JSON_VALUES, MAX_TEXT_LEN};
use serde::Deserializer;
use serde_json::Value;
use std::{collections::BTreeMap, fmt};
// ---------------------------------------------------------------------------
// Strict standalone JSON reader (PH10 import support)
// ---------------------------------------------------------------------------

struct StrictJson<'a> {
    depth: usize,
    count: &'a mut usize,
}

impl<'de> serde::de::Visitor<'de> for StrictJson<'_> {
    type Value = Value;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("valid plan JSON")
    }

    fn visit_bool<E: serde::de::Error>(self, v: bool) -> Result<Value, E> {
        self.scalar(Value::Bool(v))
    }
    fn visit_i64<E: serde::de::Error>(self, v: i64) -> Result<Value, E> {
        self.scalar(Value::Number(v.into()))
    }
    fn visit_u64<E: serde::de::Error>(self, v: u64) -> Result<Value, E> {
        self.scalar(Value::Number(v.into()))
    }
    fn visit_f64<E: serde::de::Error>(self, v: f64) -> Result<Value, E> {
        serde_json::Number::from_f64(v)
            .map(Value::Number)
            .ok_or_else(|| E::custom("不接受非有限数字"))
            .and_then(|value| self.scalar(value))
    }
    fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Value, E> {
        if v.len() > MAX_TEXT_LEN * 4 {
            return Err(E::custom("单个文本字段过长"));
        }
        self.scalar(Value::String(v.to_owned()))
    }
    fn visit_string<E: serde::de::Error>(self, v: String) -> Result<Value, E> {
        if v.len() > MAX_TEXT_LEN * 4 {
            return Err(E::custom("单个文本字段过长"));
        }
        self.scalar(Value::String(v))
    }
    fn visit_none<E: serde::de::Error>(self) -> Result<Value, E> {
        self.scalar(Value::Null)
    }
    fn visit_unit<E: serde::de::Error>(self) -> Result<Value, E> {
        self.scalar(Value::Null)
    }

    fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut seq: A) -> Result<Value, A::Error> {
        if self.depth >= MAX_JSON_DEPTH {
            return Err(serde::de::Error::custom("JSON 嵌套超过 64 层上限"));
        }
        *self.count += 1;
        let mut items = Vec::new();
        while let Some(value) = seq.next_element_seed(StrictSeed {
            depth: self.depth + 1,
            count: self.count,
        })? {
            items.push(value);
        }
        Ok(Value::Array(items))
    }

    fn visit_map<A: serde::de::MapAccess<'de>>(self, mut map: A) -> Result<Value, A::Error> {
        if self.depth >= MAX_JSON_DEPTH {
            return Err(serde::de::Error::custom("JSON 嵌套超过 64 层上限"));
        }
        *self.count += 1;
        let mut entries = BTreeMap::new();
        while let Some(key) = map.next_key::<String>()? {
            if key.len() > 256 {
                return Err(serde::de::Error::custom("JSON 键过长"));
            }
            let value = map.next_value_seed(StrictSeed {
                depth: self.depth + 1,
                count: self.count,
            })?;
            if entries.insert(key, value).is_some() {
                return Err(serde::de::Error::custom("JSON 包含重复键，已拒绝导入"));
            }
        }
        Ok(Value::Object(entries.into_iter().collect()))
    }
}

impl StrictJson<'_> {
    fn scalar<E: serde::de::Error>(self, value: Value) -> Result<Value, E> {
        *self.count += 1;
        if *self.count > MAX_JSON_VALUES {
            return Err(E::custom("JSON 值数量超过 50,000 上限"));
        }
        Ok(value)
    }
}

struct StrictSeed<'a> {
    depth: usize,
    count: &'a mut usize,
}

impl<'de> serde::de::DeserializeSeed<'de> for StrictSeed<'_> {
    type Value = Value;

    fn deserialize<D: serde::Deserializer<'de>>(self, deserializer: D) -> Result<Value, D::Error> {
        let count = &mut *self.count;
        let result = deserializer.deserialize_any(StrictJson {
            depth: self.depth,
            count,
        });
        if *self.count > MAX_JSON_VALUES {
            return Err(serde::de::Error::custom("JSON 值数量超过 50,000 上限"));
        }
        result
    }
}

pub(super) fn parse_strict_json(bytes: &[u8]) -> Result<Value, &'static str> {
    if bytes.is_empty() {
        return Err("计划文件为空。");
    }
    if bytes.len() > MAX_IMPORT_BYTES {
        return Err("计划文件超过 4 MiB 上限，未读取。");
    }
    let mut deserializer = serde_json::Deserializer::from_slice(bytes);
    let mut count = 0usize;
    let value = deserializer
        .deserialize_any(StrictJson {
            depth: 0,
            count: &mut count,
        })
        .map_err(
            |_| "计划文件不是有效的 UTF-8 JSON，或包含重复键、非有限数、超深嵌套、过多取值。",
        )?;
    deserializer
        .end()
        .map_err(|_| "计划文件末尾存在多余内容。")?;
    Ok(value)
}
