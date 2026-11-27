use crate::adapter::{OutputAdapter, InputAdapter, ReaderError};
use crate::serializer::Serializer;
use crate::deserializer::Deserializer;

// ---------------------------------------------------------------------------
// StdOptional
// ---------------------------------------------------------------------------

pub struct StdOptional<T> {
    pub align_before_data: bool,
    _marker: std::marker::PhantomData<T>,
}

impl<T> StdOptional<T> {
    pub fn new() -> Self {
        Self {
            align_before_data: false,
            _marker: std::marker::PhantomData,
        }
    }

    pub fn serialize<A: OutputAdapter, C, F>(
        &self,
        ser: &mut Serializer<A, C>,
        obj: &Option<T>,
        f: F,
    ) -> Result<(), ReaderError>
    where
        F: FnOnce(&mut Serializer<A, C>, &T) -> Result<(), ReaderError>,
    {
        let flag: u8 = obj.is_some() as u8;
        ser.adapter.write_bytes(&[flag]);
        if self.align_before_data && obj.is_some() {
            ser.adapter.align();
        }
        if let Some(val) = obj {
            f(ser, val)?;
        }
        Ok(())
    }

    pub fn deserialize<A: InputAdapter, C, F>(
        &self,
        deser: &mut Deserializer<A, C>,
        obj: &mut Option<T>,
        f: F,
    ) -> Result<(), ReaderError>
    where
        T: Default,
        F: FnOnce(&mut Deserializer<A, C>, &mut T) -> Result<(), ReaderError>,
    {
        let mut flag = [0u8; 1];
        deser.adapter.read_bytes(&mut flag)?;
        if flag[0] == 0x01 {
            if obj.is_none() {
                *obj = Some(T::default());
            }
            let val = obj.as_mut().unwrap();
            if self.align_before_data {
                deser.adapter.align();
            }
            f(deser, val)?;
        } else if flag[0] == 0x00 {
            *obj = None;
        } else {
            return Err(ReaderError::InvalidData);
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// The following Extensions are not yet implemented or use older designs.
// Uncomment when ready.
// ---------------------------------------------------------------------------

/*
pub trait Variant: 'static { ... }
pub struct StdVariant; ... impl Extension<Variant> for StdVariant ...

pub struct StdTuple; ... macro_rules! impl_extension_for_tuple ...

pub struct StdSmartPtr<T, Ptr>(std::marker::PhantomData<(T, Ptr)>);
pub trait SmartPointer<T> { ... }
*/
