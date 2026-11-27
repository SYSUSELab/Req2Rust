use crate::adapter::{OutputAdapter, InputAdapter, ReaderError};

// ---------------------------------------------------------------------------
// Growable extension: forward/backward compatible serialization
// ---------------------------------------------------------------------------

// unit_id: unit.rust.ext.growable.growable
#[derive(Debug, Clone)]
pub struct Growable;

impl Growable {
    /// Serialize an object with a 4-byte size prefix, allowing future
    /// deserializers to skip unknown trailing data.
    /// The user-provided `func` is expected to serialize the object body.
    /// Returns any error from `func` or adapter operations.
    pub fn serialize<A, C, T, F>(
        &self,
        ser: &mut crate::serializer::Serializer<A, C>,
        obj: &T,
        func: F,
    ) -> Result<(), ReaderError>
    where
        A: OutputAdapter,
        T: crate::traits::Serialize,
        F: FnOnce(&mut crate::serializer::Serializer<A, C>, &T) -> Result<(), ReaderError>,
    {
        let start_pos = ser.adapter.current_write_pos();
        ser.adapter.write_bytes(&[0u8; 4]);
        func(ser, obj)?;
        let end_pos = ser.adapter.current_write_pos();
        let size = (end_pos - start_pos) as u32;
        ser.adapter.set_write_pos(start_pos);
        ser.adapter.write_bytes(&size.to_le_bytes());
        ser.adapter.set_write_pos(end_pos);
        Ok(())
    }

    /// Deserialize an object that was written by `serialize`.
    /// The user-provided `func` should deserialize the object body.
    /// Unread bytes (e.g. from future versions) are skipped.
    pub fn deserialize<A: InputAdapter, C, T: crate::traits::Deserialize, F>(
        &self,
        deser: &mut crate::deserializer::Deserializer<A, C>,
        obj: &mut T,
        func: F,
    ) -> Result<(), ReaderError>
    where
        F: FnOnce(&mut crate::deserializer::Deserializer<A, C>, &mut T) -> Result<(), ReaderError>,
    {
        let (original_end, new_end) = {
            let adapter = deser.adapter_mut();
            let original_end = adapter.current_read_end_pos();
            let start_pos = adapter.current_read_pos();
            let mut size_buf = [0u8; 4];
            adapter.read_bytes(&mut size_buf)?;
            let size = u32::from_le_bytes(size_buf);
            if size < 4 {
                return Err(ReaderError::InvalidData);
            }
            let total_size = size as usize;
            // checked_add for safety
            let new_end = start_pos.checked_add(total_size).ok_or(ReaderError::DataOverflow)?;
            adapter.set_read_end_pos(new_end);
            (original_end, new_end)
        };

        let res = func(deser, obj);

        let adapter = deser.adapter_mut();
        if res.is_ok() {
            adapter.set_read_pos(new_end);
        }
        adapter.set_read_end_pos(original_end);
        res
    }
}

// Extension impl removed due to stricter trait requirements; use Growable::serialize/deserialize directly.
