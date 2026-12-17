//! Native Marshaling - Convert between Rust types and native arguments

use std::sync::Arc;
use anyhow::Result;
use tracing::{debug, trace};
use serde_json::Value;

use crate::natives::{NativeValue, NativeType};

/// Marshaler - handles argument marshaling for native calls
pub struct Marshaler {
    // String cache to avoid allocations
    string_cache: Arc<parking_lot::RwLock<HashMap<String, usize>>>,
    // Vector buffer
    vector_buffer: Arc<parking_lot::RwLock<Vec<f32>>>,
}

impl Marshaler {
    pub fn new() -> Self {
        Self {
            string_cache: Arc::new(parking_lot::RwLock::new(HashMap::new())),
            vector_buffer: Arc::new(parking_lot::RwLock::new(Vec::with_capacity(16))),
        }
    }

    /// Marshal arguments to native format (array of u64)
    pub async fn marshal_args(&self, args: &[NativeValue]) -> Result<Vec<u64>> {
        let mut marshaled = Vec::with_capacity(args.len());
        
        for arg in args {
            let value = self.marshal_value(arg).await?;
            marshaled.push(value);
        }
        
        Ok(marshaled)
    }

    /// Marshal a single value
    pub async fn marshal_value(&self, value: &NativeValue) -> Result<u64> {
        let result = match value {
            NativeValue::Void => 0,
            NativeValue::Bool(b) => *b as u64,
            NativeValue::Int(i) => *i as u64,
            NativeValue::UInt(u) => *u as u64,
            NativeValue::Int64(i) => *i as u64,
            NativeValue::UInt64(u) => *u,
            NativeValue::Float(f) => f.to_bits() as u64,
            NativeValue::Double(d) => d.to_bits(),
            NativeValue::String(s) => self.marshal_string(s).await?,
            NativeValue::Vector3(x, y, z) => self.marshal_vector3(*x, *y, *z).await?,
            NativeValue::Vector4(x, y, z, w) => self.marshal_vector4(*x, *y, *z, *w).await?,
            NativeValue::Entity(e) => *e as u64,
            NativeValue::Player(p) => *p as u64,
            NativeValue::Ped(p) => *p as u64,
            NativeValue::Vehicle(v) => *v as u64,
            NativeValue::Object(o) => *o as u64,
            NativeValue::Camera(c) => *c as u64,
            NativeValue::Blip(b) => *b as u64,
            NativeValue::Texture(t) => *t as u64,
            NativeValue::Model(m) => *m as u64,
            NativeValue::Array(arr) => self.marshal_array(arr).await?,
            NativeValue::Object(obj) => self.marshal_object(obj).await?,
            NativeValue::Pointer(ptr) => *ptr as u64,
        };
        
        Ok(result)
    }

    /// Marshal string (allocate in game memory and return pointer)
    async fn marshal_string(&self, s: &str) -> Result<u64> {
        // Check cache
        if let Some(ptr) = self.string_cache.read().get(s) {
            return Ok(*ptr as u64);
        }
        
        // Allocate in game memory (would use memory allocator)
        // For now, return a placeholder
        let ptr = 0xDEADBEEFusize;
        
        // Cache it
        self.string_cache.write().insert(s.to_string(), ptr);
        
        Ok(ptr as u64)
    }

    /// Marshal Vector3
    async fn marshal_vector3(&self, x: f32, y: f32, z: f32) -> Result<u64> {
        // Pack into buffer or allocate
        let mut buf = self.vector_buffer.write();
        buf.clear();
        buf.extend_from_slice(&[x, y, z]);
        
        // Return pointer to buffer
        Ok(buf.as_ptr() as u64)
    }

    /// Marshal Vector4
    async fn marshal_vector4(&self, x: f32, y: f32, z: f32, w: f32) -> Result<u64> {
        let mut buf = self.vector_buffer.write();
        buf.clear();
        buf.extend_from_slice(&[x, y, z, w]);
        
        Ok(buf.as_ptr() as u64)
    }

    /// Marshal array
    async fn marshal_array(&self, arr: &[NativeValue]) -> Result<u64> {
        // Allocate array in game memory
        // For now, return placeholder
        Ok(0xDEADBEEF)
    }

    /// Marshal object
    async fn marshal_object(&self, obj: &serde_json::Map<String, NativeValue>) -> Result<u64> {
        // Serialize to JSON and pass as string pointer
        let json = serde_json::to_string(obj)?;
        self.marshal_string(&json).await
    }

    /// Unmarshal result from native call
    pub async fn unmarshal_result(&self, raw: u64, return_type: NativeType) -> Result<NativeValue> {
        let result = match return_type {
            NativeType::Void => NativeValue::Void,
            NativeType::Bool => NativeValue::Bool(raw != 0),
            NativeType::Int => NativeValue::Int(raw as i32),
            NativeType::UInt => NativeValue::UInt(raw as u32),
            NativeType::Int64 => NativeValue::Int64(raw as i64),
            NativeType::UInt64 => NativeValue::UInt64(raw),
            NativeType::Float => NativeValue::Float(f32::from_bits(raw as u32)),
            NativeType::Double => NativeValue::Double(f64::from_bits(raw)),
            NativeType::String => {
                // Read string from game memory at pointer
                NativeValue::String(self.read_string(raw as usize).await?)
            }
            NativeType::Vector3 => {
                // Read vector from game memory
                NativeValue::Vector3(0.0, 0.0, 0.0)
            }
            NativeType::Vector4 => {
                NativeValue::Vector4(0.0, 0.0, 0.0, 0.0)
            }
            NativeType::Entity => NativeValue::Entity(raw as u32),
            NativeType::Player => NativeValue::Player(raw as u32),
            NativeType::Ped => NativeValue::Ped(raw as u32),
            NativeType::Vehicle => NativeValue::Vehicle(raw as u32),
            NativeType::Object => NativeValue::Object(raw as u32),
            NativeType::Camera => NativeValue::Camera(raw as u32),
            NativeType::Blip => NativeValue::Blip(raw as u32),
            NativeType::Texture => NativeValue::Texture(raw as u32),
            NativeType::Model => NativeValue::Model(raw as u32),
            NativeType::Array => NativeValue::Array(Vec::new()),
            NativeType::Object => NativeValue::Object(serde_json::Map::new()),
            NativeType::Any => NativeValue::Pointer(raw as usize),
        };
        
        Ok(result)
    }

    /// Read string from game memory
    async fn read_string(&self, ptr: usize) -> Result<String> {
        // Would read from game memory
        Ok(String::new())
    }

    /// Convert NativeValue to JSON Value for scripting
    pub fn to_json(&self, value: &NativeValue) -> Value {
        match value {
            NativeValue::Void => Value::Null,
            NativeValue::Bool(b) => Value::Bool(*b),
            NativeValue::Int(i) => Value::Number((*i).into()),
            NativeValue::UInt(u) => Value::Number((*u).into()),
            NativeValue::Int64(i) => Value::Number((*i).into()),
            NativeValue::UInt64(u) => Value::Number(serde_json::Number::from(*u)),
            NativeValue::Float(f) => Value::Number(serde_json::Number::from_f64(*f as f64).unwrap()),
            NativeValue::Double(d) => Value::Number(serde_json::Number::from_f64(*d).unwrap()),
            NativeValue::String(s) => Value::String(s.clone()),
            NativeValue::Vector3(x, y, z) => Value::Array(vec![
                Value::Number(serde_json::Number::from_f64(*x as f64).unwrap()),
                Value::Number(serde_json::Number::from_f64(*y as f64).unwrap()),
                Value::Number(serde_json::Number::from_f64(*z as f64).unwrap()),
            ]),
            NativeValue::Vector4(x, y, z, w) => Value::Array(vec![
                Value::Number(serde_json::Number::from_f64(*x as f64).unwrap()),
                Value::Number(serde_json::Number::from_f64(*y as f64).unwrap()),
                Value::Number(serde_json::Number::from_f64(*z as f64).unwrap()),
                Value::Number(serde_json::Number::from_f64(*w as f64).unwrap()),
            ]),
            NativeValue::Entity(e) => Value::Number((*e).into()),
            NativeValue::Player(p) => Value::Number((*p).into()),
            NativeValue::Ped(p) => Value::Number((*p).into()),
            NativeValue::Vehicle(v) => Value::Number((*v).into()),
            NativeValue::Object(o) => Value::Number((*o).into()),
            NativeValue::Camera(c) => Value::Number((*c).into()),
            NativeValue::Blip(b) => Value::Number((*b).into()),
            NativeValue::Texture(t) => Value::Number((*t).into()),
            NativeValue::Model(m) => Value::Number((*m).into()),
            NativeValue::Array(arr) => Value::Array(arr.iter().map(|v| self.to_json(v)).collect()),
            NativeValue::Object(obj) => Value::Object(obj.iter().map(|(k, v)| (k.clone(), self.to_json(v))).collect()),
            NativeValue::Pointer(p) => Value::Number((*p as u64).into()),
        }
    }

    /// Convert JSON Value to NativeValue
    pub fn from_json(&self, value: &Value, expected_type: NativeType) -> Result<NativeValue> {
        let result = match expected_type {
            NativeType::Void => NativeValue::Void,
            NativeType::Bool => NativeValue::Bool(value.as_bool().unwrap_or(false)),
            NativeType::Int => NativeValue::Int(value.as_i64().unwrap_or(0) as i32),
            NativeType::UInt => NativeValue::UInt(value.as_u64().unwrap_or(0) as u32),
            NativeType::Int64 => NativeValue::Int64(value.as_i64().unwrap_or(0)),
            NativeType::UInt64 => NativeValue::UInt64(value.as_u64().unwrap_or(0)),
            NativeType::Float => NativeValue::Float(value.as_f64().unwrap_or(0.0) as f32),
            NativeType::Double => NativeValue::Double(value.as_f64().unwrap_or(0.0)),
            NativeType::String => NativeValue::String(value.as_str().unwrap_or("").to_string()),
            NativeType::Vector3 => {
                if let Some(arr) = value.as_array() {
                    NativeValue::Vector3(
                        arr.get(0).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                        arr.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                        arr.get(2).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                    )
                } else {
                    NativeValue::Vector3(0.0, 0.0, 0.0)
                }
            }
            NativeType::Vector4 => {
                if let Some(arr) = value.as_array() {
                    NativeValue::Vector4(
                        arr.get(0).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                        arr.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                        arr.get(2).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                        arr.get(3).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                    )
                } else {
                    NativeValue::Vector4(0.0, 0.0, 0.0, 0.0)
                }
            }
            NativeType::Entity => NativeValue::Entity(value.as_u64().unwrap_or(0) as u32),
            NativeType::Player => NativeValue::Player(value.as_u64().unwrap_or(0) as u32),
            NativeType::Ped => NativeValue::Ped(value.as_u64().unwrap_or(0) as u32),
            NativeType::Vehicle => NativeValue::Vehicle(value.as_u64().unwrap_or(0) as u32),
            NativeType::Object => NativeValue::Object(value.as_u64().unwrap_or(0) as u32),
            NativeType::Camera => NativeValue::Camera(value.as_u64().unwrap_or(0) as u32),
            NativeType::Blip => NativeValue::Blip(value.as_u64().unwrap_or(0) as u32),
            NativeType::Texture => NativeValue::Texture(value.as_u64().unwrap_or(0) as u32),
            NativeType::Model => NativeValue::Model(value.as_u64().unwrap_or(0) as u32),
            NativeType::Array => {
                if let Some(arr) = value.as_array() {
                    NativeValue::Array(arr.iter().map(|v| self.from_json(v, NativeType::Any).unwrap()).collect())
                } else {
                    NativeValue::Array(Vec::new())
                }
            }
            NativeType::Object => {
                if let Some(obj) = value.as_object() {
                    NativeValue::Object(obj.iter().map(|(k, v)| (k.clone(), self.from_json(v, NativeType::Any).unwrap())).collect())
                } else {
                    NativeValue::Object(serde_json::Map::new())
                }
            }
            NativeType::Any => NativeValue::Pointer(0),
        };
        
        Ok(result)
    }
}

impl Default for Marshaler {
    fn default() -> Self {
        Self::new()
    }
}

use std::collections::HashMap;