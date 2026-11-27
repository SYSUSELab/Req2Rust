// Copyright (c) 2025 Huawei Device Co., Ltd. Licensed under the Apache License, Version 2.0
// Parcel-like data serialization for IPC.
pub struct Parcel { data: Vec<u8>, read_pos: usize }
impl Parcel {
    pub fn new() -> Self { Self { data: Vec::new(), read_pos: 0 } }
    pub fn write_i32(&mut self, v: i32) { self.data.extend_from_slice(&v.to_le_bytes()); }
    pub fn write_f32(&mut self, v: f32) { self.data.extend_from_slice(&v.to_le_bytes()); }
    pub fn write_u32(&mut self, v: u32) { self.data.extend_from_slice(&v.to_le_bytes()); }
    pub fn write_bool(&mut self, v: bool) { self.data.push(v as u8); }
    pub fn write_bytes(&mut self, bytes: &[u8]) { self.data.extend_from_slice(bytes); }
    pub fn read_i32(&mut self) -> Option<i32> {
        if self.read_pos + 4 > self.data.len() { return None; }
        let v = i32::from_le_bytes([self.data[self.read_pos], self.data[self.read_pos+1], self.data[self.read_pos+2], self.data[self.read_pos+3]]);
        self.read_pos += 4; Some(v)
    }
    pub fn read_f32(&mut self) -> Option<f32> {
        if self.read_pos + 4 > self.data.len() { return None; }
        let v = f32::from_le_bytes([self.data[self.read_pos], self.data[self.read_pos+1], self.data[self.read_pos+2], self.data[self.read_pos+3]]);
        self.read_pos += 4; Some(v)
    }
    pub fn read_u32(&mut self) -> Option<u32> {
        if self.read_pos + 4 > self.data.len() { return None; }
        let v = u32::from_le_bytes([self.data[self.read_pos], self.data[self.read_pos+1], self.data[self.read_pos+2], self.data[self.read_pos+3]]);
        self.read_pos += 4; Some(v)
    }
    pub fn read_bool(&mut self) -> Option<bool> {
        if self.read_pos >= self.data.len() { return None; }
        let v = self.data[self.read_pos] != 0;
        self.read_pos += 1; Some(v)
    }
    pub fn data(&self) -> &[u8] { &self.data }
}
