use std::any::Any;
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

/// Trait for a cloneable `Any`-compatible type with `Send + Sync + Debug`.
pub trait CloneableAny: Any + Send + Sync + fmt::Debug + 'static {
    fn clone_box(&self) -> Box<dyn CloneableAny + 'static>;
}

/// Trait for a cloneable and comparable `Any`-compatible type.
pub trait ComparableAny: CloneableAny {
    fn eq_box(&self, other: &dyn Any) -> bool;
    fn cmp_box(&self, other: &dyn Any) -> Option<Ordering>;
    fn clone_comparable_box(&self) -> Box<dyn ComparableAny>;
}

/// Blanket implementation for all `Clone + Send + Sync + 'static + Debug` types.
impl<T: Clone + Send + Sync + 'static + fmt::Debug> CloneableAny for T {
    fn clone_box(&self) -> Box<dyn CloneableAny + 'static> {
        Box::new(self.clone())
    }
}

/// Blanket implementation for all `Clone + Send + Sync + 'static + Debug + PartialEq + PartialOrd` types.
impl<T: Clone + Send + Sync + 'static + fmt::Debug + PartialEq + PartialOrd> ComparableAny for T {
    fn eq_box(&self, other: &dyn Any) -> bool {
        other.downcast_ref::<T>().map_or(false, |o| self == o)
    }
    fn cmp_box(&self, other: &dyn Any) -> Option<Ordering> {
        other.downcast_ref::<T>().and_then(|o| self.partial_cmp(o))
    }
    fn clone_comparable_box(&self) -> Box<dyn ComparableAny> {
        Box::new(self.clone())
    }
}

#[derive(Debug)]
pub enum Variant {
    Unknown,
    Bool(bool),
    Int8(i8),
    Int16(i16),
    Int32(i32),
    Int64(i64),
    UInt8(u8),
    UInt16(u16),
    UInt32(u32),
    UInt64(u64),
    Float(f32),
    Double(f64),
    String(String),
    ByteArray(Vec<u8>),
    Vector(Vec<Variant>),
    List(Vec<Variant>),
    Map(BTreeMap<String, Variant>),
    Pair(Box<Variant>, Box<Variant>),
    Custom(Arc<dyn ComparableAny + 'static>),
}

impl Clone for Variant {
    fn clone(&self) -> Self {
        match self {
            Variant::Unknown => Variant::Unknown,
            Variant::Bool(v) => Variant::Bool(*v),
            Variant::Int8(v) => Variant::Int8(*v),
            Variant::Int16(v) => Variant::Int16(*v),
            Variant::Int32(v) => Variant::Int32(*v),
            Variant::Int64(v) => Variant::Int64(*v),
            Variant::UInt8(v) => Variant::UInt8(*v),
            Variant::UInt16(v) => Variant::UInt16(*v),
            Variant::UInt32(v) => Variant::UInt32(*v),
            Variant::UInt64(v) => Variant::UInt64(*v),
            Variant::Float(v) => Variant::Float(*v),
            Variant::Double(v) => Variant::Double(*v),
            Variant::String(v) => Variant::String(v.clone()),
            Variant::ByteArray(v) => Variant::ByteArray(v.clone()),
            Variant::Vector(v) => Variant::Vector(v.clone()),
            Variant::List(v) => Variant::List(v.clone()),
            Variant::Map(v) => Variant::Map(v.clone()),
            Variant::Pair(a, b) => Variant::Pair(a.clone(), b.clone()),
            Variant::Custom(v) => Variant::Custom(Arc::from(v.clone_comparable_box())),
        }
    }
}

impl Variant {
    pub fn new() -> Self {
        Variant::Unknown
    }

    pub fn is_numeric(&self) -> bool {
        matches!(
            self,
            Variant::Int8(_)
                | Variant::Int16(_)
                | Variant::Int32(_)
                | Variant::Int64(_)
                | Variant::UInt8(_)
                | Variant::UInt16(_)
                | Variant::UInt32(_)
                | Variant::UInt64(_)
                | Variant::Float(_)
                | Variant::Double(_)
        )
    }

    pub fn is_bool(&self) -> bool {
        matches!(self, Variant::Bool(_))
    }

    fn is_unsigned_numeric(&self) -> bool {
        matches!(
            self,
            Variant::UInt8(_) | Variant::UInt16(_) | Variant::UInt32(_) | Variant::UInt64(_)
        )
    }

    fn discriminant(&self) -> u32 {
        match self {
            Variant::Unknown => 0,
            Variant::Bool(_) => 1,
            Variant::Int8(_) => 2,
            Variant::Int16(_) => 3,
            Variant::Int32(_) => 4,
            Variant::Int64(_) => 5,
            Variant::UInt8(_) => 6,
            Variant::UInt16(_) => 7,
            Variant::UInt32(_) => 8,
            Variant::UInt64(_) => 9,
            Variant::Float(_) => 10,
            Variant::Double(_) => 11,
            Variant::String(_) => 12,
            Variant::ByteArray(_) => 13,
            Variant::Vector(_) => 14,
            Variant::List(_) => 15,
            Variant::Map(_) => 16,
            Variant::Pair(_, _) => 17,
            Variant::Custom(_) => 18,
        }
    }
}

// --- Conversion methods ---

impl Variant {
    pub fn to_int64(&self) -> i64 {
        match self {
            Variant::Int8(v) => *v as i64,
            Variant::Int16(v) => *v as i64,
            Variant::Int32(v) => *v as i64,
            Variant::Int64(v) => *v,
            Variant::UInt8(v) => *v as i64,
            Variant::UInt16(v) => *v as i64,
            Variant::UInt32(v) => *v as i64,
            Variant::UInt64(v) => *v as i64, // potential wrap
            Variant::Float(v) => *v as i64,
            Variant::Double(v) => *v as i64, // truncates
            Variant::Bool(v) => {
                if *v {
                    1
                } else {
                    0
                }
            }
            Variant::String(ref s) => s.parse::<i64>().unwrap_or(0),
            _ => 0,
        }
    }

    pub fn to_uint64(&self) -> u64 {
        match self {
            Variant::Int8(v) => *v as u64,
            Variant::Int16(v) => *v as u64,
            Variant::Int32(v) => *v as u64,
            Variant::Int64(v) => *v as u64,
            Variant::UInt8(v) => *v as u64,
            Variant::UInt16(v) => *v as u64,
            Variant::UInt32(v) => *v as u64,
            Variant::UInt64(v) => *v,
            Variant::Float(v) => *v as u64,
            Variant::Double(v) => *v as u64, // truncates
            Variant::Bool(v) => {
                if *v {
                    1
                } else {
                    0
                }
            }
            Variant::String(ref s) => s.parse::<u64>().unwrap_or(0),
            _ => 0,
        }
    }

    pub fn to_double(&self) -> f64 {
        match self {
            Variant::Int8(v) => *v as f64,
            Variant::Int16(v) => *v as f64,
            Variant::Int32(v) => *v as f64,
            Variant::Int64(v) => *v as f64, // possible loss of precision
            Variant::UInt8(v) => *v as f64,
            Variant::UInt16(v) => *v as f64,
            Variant::UInt32(v) => *v as f64,
            Variant::UInt64(v) => *v as f64, // possible loss of precision
            Variant::Float(v) => *v as f64,
            Variant::Double(v) => *v,
            Variant::Bool(v) => {
                if *v {
                    1.0
                } else {
                    0.0
                }
            }
            Variant::String(ref s) => s.parse::<f64>().unwrap_or(0.0),
            _ => 0.0,
        }
    }

    pub fn to_bool(&self) -> bool {
        match self {
            Variant::Bool(v) => *v,
            Variant::String(ref s) => {
                if s == "true" {
                    true
                } else {
                    s.parse::<i64>().map(|n| n != 0).unwrap_or(false)
                }
            }
            _ => self.to_int64() != 0,
        }
    }

    pub fn to_string(&self) -> String {
        match self {
            Variant::Unknown => String::new(),
            Variant::Bool(v) => {
                if *v {
                    "true".to_string()
                } else {
                    "false".to_string()
                }
            }
            Variant::Int8(v) => v.to_string(),
            Variant::Int16(v) => v.to_string(),
            Variant::Int32(v) => v.to_string(),
            Variant::Int64(v) => v.to_string(),
            Variant::UInt8(v) => v.to_string(),
            Variant::UInt16(v) => v.to_string(),
            Variant::UInt32(v) => v.to_string(),
            Variant::UInt64(v) => v.to_string(),
            Variant::Float(v) => v.to_string(),
            Variant::Double(v) => v.to_string(),
            Variant::String(ref s) => s.clone(),
            Variant::ByteArray(ref v) => {
                // C++ ByteArray::toString returns the byte array as a string directly
                String::from_utf8_lossy(v).to_string()
            }
            Variant::Vector(ref vec) => {
                let mut s = String::new();
                for (i, item) in vec.iter().enumerate() {
                    if i > 0 {
                        s.push_str(", ");
                    }
                    s.push_str(&item.to_string());
                }
                s
            }
            Variant::List(ref vec) => {
                let mut s = String::new();
                for (i, item) in vec.iter().enumerate() {
                    if i > 0 {
                        s.push_str(", ");
                    }
                    s.push_str(&item.to_string());
                }
                s
            }
            Variant::Map(ref map) => {
                let mut s = String::new();
                for (i, (key, value)) in map.iter().enumerate() {
                    if i > 0 {
                        s.push_str(", ");
                    }
                    s.push_str(&key.to_string());
                    s.push_str("=[");
                    s.push_str(&value.to_string());
                    s.push(']');
                }
                s
            }
            Variant::Pair(ref a, ref b) => {
                format!("({}, {})", a.to_string(), b.to_string())
            }
            Variant::Custom(_) => String::new(), // no meaningful string
        }
    }

    pub fn to_bytearray(&self) -> Vec<u8> {
        match self {
            Variant::Int8(v) => v.to_ne_bytes().to_vec(),
            Variant::Int16(v) => v.to_ne_bytes().to_vec(),
            Variant::Int32(v) => v.to_ne_bytes().to_vec(),
            Variant::Int64(v) => v.to_ne_bytes().to_vec(),
            Variant::UInt8(v) => v.to_ne_bytes().to_vec(),
            Variant::UInt16(v) => v.to_ne_bytes().to_vec(),
            Variant::UInt32(v) => v.to_ne_bytes().to_vec(),
            Variant::UInt64(v) => v.to_ne_bytes().to_vec(),
            Variant::Float(v) => v.to_bits().to_ne_bytes().to_vec(),
            Variant::Double(v) => v.to_bits().to_ne_bytes().to_vec(),
            Variant::Bool(v) => vec![if *v { 0x01 } else { 0x00 }],
            Variant::String(ref s) => s.as_bytes().to_vec(),
            Variant::ByteArray(v) => v.clone(),
            Variant::Vector(ref vec) => {
                let mut result = Vec::new();
                for item in vec.iter() {
                    result.extend(item.to_bytearray());
                }
                result
            }
            Variant::List(ref vec) => {
                let mut result = Vec::new();
                for item in vec.iter() {
                    result.extend(item.to_bytearray());
                }
                result
            }
            Variant::Pair(ref a, ref b) => {
                let mut result = a.to_bytearray();
                result.extend(b.to_bytearray());
                result
            }
            _ => Vec::new(),
        }
    }

    pub fn to_vector<T>(&self, converter: fn(&Variant) -> T) -> Vec<T> {
        match self {
            Variant::Vector(ref v) | Variant::List(ref v) => v.iter().map(converter).collect(),
            _ => Vec::new(),
        }
    }
}

// --- Factory ---

/// Creates a `Variant::Custom` holding the given value, forcing the type to Custom.
pub fn make_custom<T: ComparableAny>(val: T) -> Variant {
    Variant::Custom(Arc::new(val))
}

// --- Comparison operators ---

impl PartialEq for Variant {
    fn eq(&self, other: &Self) -> bool {
        use Variant::*;

        // Same pointer (including both Unknown or same allocated value) – unlikely except via Rc but check.
        if std::ptr::eq(self, other) {
            return true;
        }

        if self.is_numeric() && other.is_numeric() {
            // Numeric promotion as in C++
            let is_float = matches!(self, Double(_) | Float(_)) || matches!(other, Double(_) | Float(_));
            if is_float {
                let a = self.to_double();
                let b = other.to_double();
                (a - b).abs() < 1e-8
            } else {
                let is_unsigned =
                    self.is_unsigned_numeric() || other.is_unsigned_numeric();
                if is_unsigned {
                    self.to_uint64() == other.to_uint64()
                } else {
                    self.to_int64() == other.to_int64()
                }
            }
        } else {
            // Non-numeric: compare types and values
            match (self, other) {
                (Unknown, Unknown) => true,
                (Bool(a), Bool(b)) => a == b,
                (Int8(a), Int8(b)) => a == b,
                (Int16(a), Int16(b)) => a == b,
                (Int32(a), Int32(b)) => a == b,
                (Int64(a), Int64(b)) => a == b,
                (UInt8(a), UInt8(b)) => a == b,
                (UInt16(a), UInt16(b)) => a == b,
                (UInt32(a), UInt32(b)) => a == b,
                (UInt64(a), UInt64(b)) => a == b,
                (Float(a), Float(b)) => a == b,
                (Double(a), Double(b)) => a == b,
                (String(a), String(b)) => a == b,
                (ByteArray(a), ByteArray(b)) => a == b,
                (Vector(a), Vector(b)) => a == b,
                (List(a), List(b)) => a == b,
                (Map(a), Map(b)) => a == b,
                (Pair(a1, a2), Pair(b1, b2)) => a1 == b1 && a2 == b2,
                (Custom(a), Custom(b)) => {
                    a.eq_box(b.as_ref())
                }
                _ => false,
            }
        }
    }
}

impl PartialOrd for Variant {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        use Variant::*;

        if self.is_numeric() && other.is_numeric() {
            let is_float = matches!(self, Double(_) | Float(_)) || matches!(other, Double(_) | Float(_));
            if is_float {
                self.to_double().partial_cmp(&other.to_double())
            } else {
                let is_unsigned =
                    self.is_unsigned_numeric() || other.is_unsigned_numeric();
                if is_unsigned {
                    self.to_uint64().partial_cmp(&other.to_uint64())
                } else {
                    self.to_int64().partial_cmp(&other.to_int64())
                }
            }
        } else {
            let self_disc = self.discriminant();
            let other_disc = other.discriminant();
            if self_disc != other_disc {
                // Different non-numeric types: no natural ordering
                None
            } else {
                // Same variant, compare values.
                match (self, other) {
                    (Unknown, Unknown) => Some(Ordering::Equal),
                    (Bool(a), Bool(b)) => a.partial_cmp(b),
                    (Int8(a), Int8(b)) => a.partial_cmp(b),
                    (Int16(a), Int16(b)) => a.partial_cmp(b),
                    (Int32(a), Int32(b)) => a.partial_cmp(b),
                    (Int64(a), Int64(b)) => a.partial_cmp(b),
                    (UInt8(a), UInt8(b)) => a.partial_cmp(b),
                    (UInt16(a), UInt16(b)) => a.partial_cmp(b),
                    (UInt32(a), UInt32(b)) => a.partial_cmp(b),
                    (UInt64(a), UInt64(b)) => a.partial_cmp(b),
                    (Float(a), Float(b)) => a.partial_cmp(b),
                    (Double(a), Double(b)) => a.partial_cmp(b),
                    (String(a), String(b)) => a.partial_cmp(b),
                    (ByteArray(a), ByteArray(b)) => a.partial_cmp(b),
                    (Vector(a), Vector(b)) => a.partial_cmp(b),
                    (List(a), List(b)) => a.partial_cmp(b),
                    (Custom(a), Custom(b)) => a.cmp_box(b.as_ref()),
                    // Map and Pair do not have a natural ordering; return None.
                    _ => None,
                }
            }
        }
    }

    fn lt(&self, other: &Self) -> bool {
        if self.is_numeric() && other.is_numeric() {
            matches!(self.partial_cmp(other), Some(Ordering::Less))
        } else if self.discriminant() == other.discriminant() {
            matches!(self.partial_cmp(other), Some(Ordering::Less))
        } else {
            true
        }
    }

    fn le(&self, other: &Self) -> bool {
        if self.is_numeric() && other.is_numeric() {
            matches!(self.partial_cmp(other), Some(Ordering::Less | Ordering::Equal))
        } else if self.discriminant() == other.discriminant() {
            matches!(self.partial_cmp(other), Some(Ordering::Less | Ordering::Equal))
        } else {
            true
        }
    }

    fn gt(&self, other: &Self) -> bool {
        if self.is_numeric() && other.is_numeric() {
            matches!(self.partial_cmp(other), Some(Ordering::Greater))
        } else if self.discriminant() == other.discriminant() {
            matches!(self.partial_cmp(other), Some(Ordering::Greater))
        } else {
            false
        }
    }

    fn ge(&self, other: &Self) -> bool {
        if self.is_numeric() && other.is_numeric() {
            matches!(self.partial_cmp(other), Some(Ordering::Greater | Ordering::Equal))
        } else if self.discriminant() == other.discriminant() {
            matches!(self.partial_cmp(other), Some(Ordering::Greater | Ordering::Equal))
        } else {
            false
        }
    }
}

impl fmt::Display for Variant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_non_numeric_cross_type_comparisons() {
        let v_bool = Variant::Bool(true);
        let v_string = Variant::String("hello".into());

        // Bool vs String: different non-numeric types
        assert!(v_bool < v_string);
        assert!(v_bool <= v_string);
        assert!(!(v_bool > v_string));
        assert!(!(v_bool >= v_string));

        // Reverse order
        assert!(v_string < v_bool);
        assert!(v_string <= v_bool);
        assert!(!(v_string > v_bool));
        assert!(!(v_string >= v_bool));

        // Same type non-numeric: String vs String
        let v_str1 = Variant::String("abc".into());
        let v_str2 = Variant::String("xyz".into());
        assert!(v_str1 < v_str2);
        assert!(v_str1 <= v_str2);
        assert!(!(v_str1 > v_str2));
        assert!(!(v_str1 >= v_str2));

        // Unknown vs Unknown
        let v_unk1 = Variant::Unknown;
        let v_unk2 = Variant::Unknown;
        assert!(!(v_unk1 < v_unk2));
        assert!(v_unk1 <= v_unk2);
        assert!(!(v_unk1 > v_unk2));
        assert!(v_unk1 >= v_unk2);

        // Bool vs Unknown
        let v_bool = Variant::Bool(false);
        let v_unk = Variant::Unknown;
        assert!(v_bool < v_unk);
        assert!(v_bool <= v_unk);
        assert!(!(v_bool > v_unk));
        assert!(!(v_bool >= v_unk));

        // Unknown vs Bool
        assert!(v_unk < v_bool);
        assert!(v_unk <= v_bool);
        assert!(!(v_unk > v_bool));
        assert!(!(v_unk >= v_bool));
    }

    #[test]
    fn test_numeric_comparisons() {
        let v1 = Variant::Int32(10);
        let v2 = Variant::Int32(20);
        assert!(v1 < v2);
        assert!(v1 <= v2);
        assert!(!(v1 > v2));
        assert!(!(v1 >= v2));

        // Float vs Int
        let vf = Variant::Float(1.5);
        let vi = Variant::Int8(2);
        assert!(vf < vi);
        assert!(vf <= vi);
        assert!(!(vf > vi));
        assert!(!(vf >= vi));
    }

    #[test]
    fn test_nan_handling() {
        let nan = Variant::Float(f32::NAN);
        let v1 = Variant::Float(1.0);
        assert!(!(nan < v1));
        assert!(!(nan <= v1));
        assert!(!(nan > v1));
        assert!(!(nan >= v1));

        let nan2 = Variant::Double(f64::NAN);
        let vd = Variant::Double(1.0);
        assert!(!(nan2 < vd));
        assert!(!(nan2 <= vd));
        assert!(!(nan2 > vd));
        assert!(!(nan2 >= vd));
    }
}
