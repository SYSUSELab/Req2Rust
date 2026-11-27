pub use crate::*;

// 提供确定性伪随机数生成器 trait 及默认实现（SplitMix, Xoshiro），支持不同宽度和浮点输出。


// unit_id: unit.rust.random.rng
// description: 定义随机数生成器的公共接口。所有具体生成器必须实现此 trait，提供确定性的伪随机整数和浮点数输出。该 trait 是 crate 公共 API 的一部分，其他模块通过 Box<dyn Rng> 使用动态分派。
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_shared_random_hpp
// BEGIN GENERATED BODY unit.rust.random.rng
pub trait Rng {
    fn next_f32(&mut self) -> f32;
    fn next_f64(&mut self) -> f64;
    fn next_u32(&mut self) -> u32;
    fn next_u64(&mut self) -> u64;
}
// END GENERATED BODY unit.rust.random.rng

// unit_id: unit.rust.random.simple
// description: 实现 SplitMix 算法的简单随机数生成器，用于种子扩展和基础整数输出。内部状态为一个机器字（u64 或 u32），由初始种子决定，整个输出序列完全确定。
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_shared_random_hpp
// BEGIN GENERATED BODY unit.rust.random.simple
#[cfg(target_pointer_width = "64")]
pub struct SimpleRandom {
    state: u64,
}

#[cfg(not(target_pointer_width = "64"))]
pub struct SimpleRandom {
    state: u32,
}

#[cfg(target_pointer_width = "64")]
impl SimpleRandom {
    pub fn new(seed: u64) -> Self {
        SimpleRandom { state: seed }
    }

    fn raw64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }

    pub fn next_u64(&mut self) -> u64 {
        loop {
            let val = self.raw64();
            if val != 0 {
                return val;
            }
        }
    }

    pub fn next_u32(&mut self) -> u32 {
        self.next_u64() as u32
    }
}

#[cfg(not(target_pointer_width = "64"))]
impl SimpleRandom {
    pub fn new(seed: u32) -> Self {
        SimpleRandom { state: seed }
    }

    fn raw32(&mut self) -> u32 {
        self.state = self.state.wrapping_add(0x9e3779b9);
        let mut z = self.state;
        z = (z ^ (z >> 16)).wrapping_mul(0x85ebca6b);
        z = (z ^ (z >> 13)).wrapping_mul(0xc2b2ae35);
        z ^ (z >> 16)
    }

    pub fn next_u32(&mut self) -> u32 {
        loop {
            let val = self.raw32();
            if val != 0 {
                return val;
            }
        }
    }

    pub fn next_u64(&mut self) -> u64 {
        let lo = self.next_u32() as u64;
        let hi = self.next_u32() as u64;
        (hi << 32) | lo
    }
}

#[cfg(target_pointer_width = "64")]
impl Default for SimpleRandom {
    fn default() -> Self {
        SimpleRandom { state: 0 }
    }
}

#[cfg(not(target_pointer_width = "64"))]
impl Default for SimpleRandom {
    fn default() -> Self {
        SimpleRandom { state: 0 }
    }
}
// END GENERATED BODY unit.rust.random.simple

// unit_id: unit.rust.random.base
// description: 实现 BaseRandom 结构体，维护四个状态的数组（[u64; 4] 或 [u32; 4]），提供从 SimpleRandom、标量种子和数组种子初始化的能力，作为 FloatRandom 和 IntRandom 的共享基础。
// calls: unit.rust.random.simple
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_shared_random_hpp
// BEGIN GENERATED BODY unit.rust.random.base
#[cfg(target_pointer_width = "64")]
pub struct BaseRandom {
    pub(crate) state: [u64; 4],
}

#[cfg(not(target_pointer_width = "64"))]
pub struct BaseRandom {
    pub(crate) state: [u32; 4],
}

#[cfg(target_pointer_width = "64")]
impl BaseRandom {
    pub fn from_simple(random: &mut SimpleRandom) -> Self {
        let mut state = [0u64; 4];
        for i in 0..4 {
            state[i] = random.next_u64();
        }
        BaseRandom { state }
    }

    pub fn from_seed(seed: u64) -> Self {
        let mut simple = SimpleRandom::new(seed);
        Self::from_simple(&mut simple)
    }

    pub fn from_seed_array(seeds: [u64; 4]) -> Self {
        BaseRandom { state: seeds }
    }
}

#[cfg(not(target_pointer_width = "64"))]
impl BaseRandom {
    pub fn from_simple(random: &mut SimpleRandom) -> Self {
        let mut state = [0u32; 4];
        for i in 0..4 {
            state[i] = random.next_u32();
        }
        BaseRandom { state }
    }

    pub fn from_seed(seed: u32) -> Self {
        let mut simple = SimpleRandom::new(seed);
        Self::from_simple(&mut simple)
    }

    pub fn from_seed_array(seeds: [u32; 4]) -> Self {
        BaseRandom { state: seeds }
    }
}

#[cfg(target_pointer_width = "64")]
impl Default for BaseRandom {
    fn default() -> Self {
        Self::from_seed(0u64)
    }
}

#[cfg(not(target_pointer_width = "64"))]
impl Default for BaseRandom {
    fn default() -> Self {
        Self::from_seed(0u32)
    }
}
// END GENERATED BODY unit.rust.random.base

// unit_id: unit.rust.random.uniform
// description: 内部辅助函数，将无符号整数转换为 [0.0, 1.0) 区间内的浮点数。使用位重组构造标准浮点格式，保证均匀分布。
// BEGIN GENERATED BODY unit.rust.random.uniform
fn uniform32(x: u32) -> f32 {
    f32::from_bits((0x7f << 23) | (x >> 9)) - 1.0
}

fn uniform64(x: u64) -> f64 {
    f64::from_bits((0x3ff << 52) | (x >> 12)) - 1.0
}
// END GENERATED BODY unit.rust.random.uniform

// unit_id: unit.rust.random.float_int
// description: 实现 FloatRandom (xoshiro+ 算法) 和 IntRandom (xoshiro** 算法)，分别提供高性能的整数和浮点伪随机数输出。两者都包装 BaseRandom 并实现 Rng trait。
// calls: unit.rust.random.base, unit.rust.random.uniform
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_shared_random_hpp
// BEGIN GENERATED BODY unit.rust.random.float_int
pub struct FloatRandom {
    inner: BaseRandom,
}

pub struct IntRandom {
    inner: BaseRandom,
}

#[cfg(target_pointer_width = "64")]
impl FloatRandom {
    pub fn new(inner: BaseRandom) -> Self {
        Self { inner }
    }

    fn raw64(&mut self) -> u64 {
        let s = &mut self.inner.state;
        let result = s[0].wrapping_add(s[3]);
        let t = s[1] << 17;
        s[2] ^= s[0];
        s[3] ^= s[1];
        s[1] ^= s[2];
        s[0] ^= s[3];
        s[2] ^= t;
        s[3] = s[3].rotate_left(45);
        result
    }
}

#[cfg(target_pointer_width = "64")]
impl Rng for FloatRandom {
    fn next_u32(&mut self) -> u32 {
        self.raw64() as u32
    }

    fn next_u64(&mut self) -> u64 {
        self.raw64()
    }

    fn next_f32(&mut self) -> f32 {
        uniform32(self.raw64() as u32)
    }

    fn next_f64(&mut self) -> f64 {
        uniform64(self.raw64())
    }
}

#[cfg(target_pointer_width = "64")]
impl IntRandom {
    pub fn new(inner: BaseRandom) -> Self {
        Self { inner }
    }

    fn raw64(&mut self) -> u64 {
        let s = &mut self.inner.state;
        let result = s[1].wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = s[1] << 17;
        s[2] ^= s[0];
        s[3] ^= s[1];
        s[1] ^= s[2];
        s[0] ^= s[3];
        s[2] ^= t;
        s[3] = s[3].rotate_left(45);
        result
    }
}

#[cfg(target_pointer_width = "64")]
impl Rng for IntRandom {
    fn next_u32(&mut self) -> u32 {
        self.raw64() as u32
    }

    fn next_u64(&mut self) -> u64 {
        self.raw64()
    }

    fn next_f32(&mut self) -> f32 {
        uniform32(self.raw64() as u32)
    }

    fn next_f64(&mut self) -> f64 {
        uniform64(self.raw64())
    }
}

#[cfg(not(target_pointer_width = "64"))]
impl FloatRandom {
    pub fn new(inner: BaseRandom) -> Self {
        Self { inner }
    }

    fn raw32(&mut self) -> u32 {
        let s = &mut self.inner.state;
        let result = s[0].wrapping_add(s[3]);
        let t = s[1] << 9;
        s[2] ^= s[0];
        s[3] ^= s[1];
        s[1] ^= s[2];
        s[0] ^= s[3];
        s[2] ^= t;
        s[3] = s[3].rotate_left(11);
        result
    }
}

#[cfg(not(target_pointer_width = "64"))]
impl Rng for FloatRandom {
    fn next_u32(&mut self) -> u32 {
        self.raw32()
    }

    fn next_u64(&mut self) -> u64 {
        let lo = self.raw32() as u64;
        let hi = self.raw32() as u64;
        (hi << 32) | lo
    }

    fn next_f32(&mut self) -> f32 {
        uniform32(self.raw32())
    }

    fn next_f64(&mut self) -> f64 {
        uniform64(self.next_u64())
    }
}

#[cfg(not(target_pointer_width = "64"))]
impl IntRandom {
    pub fn new(inner: BaseRandom) -> Self {
        Self { inner }
    }

    fn raw32(&mut self) -> u32 {
        let s = &mut self.inner.state;
        let result = s[1].wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = s[1] << 9;
        s[2] ^= s[0];
        s[3] ^= s[1];
        s[1] ^= s[2];
        s[0] ^= s[3];
        s[2] ^= t;
        s[3] = s[3].rotate_left(11);
        result
    }
}

#[cfg(not(target_pointer_width = "64"))]
impl Rng for IntRandom {
    fn next_u32(&mut self) -> u32 {
        self.raw32()
    }

    fn next_u64(&mut self) -> u64 {
        let lo = self.raw32() as u64;
        let hi = self.raw32() as u64;
        (hi << 32) | lo
    }

    fn next_f32(&mut self) -> f32 {
        uniform32(self.raw32())
    }

    fn next_f64(&mut self) -> f64 {
        uniform64(self.next_u64())
    }
}
// END GENERATED BODY unit.rust.random.float_int

// unit_id: unit.rust.random.rng_type
// description: 根据目标指针宽度选择默认随机数生成器类型：64 位平台上 RngType 为 FloatRandom，32 位平台上为 IntRandom。
// requirements_refs: requirements://HFSM2/files/development_hfsm2_detail_shared_random_hpp
// BEGIN GENERATED BODY unit.rust.random.rng_type
#[cfg(target_pointer_width = "64")]
pub type RngType = FloatRandom;

#[cfg(not(target_pointer_width = "64"))]
pub type RngType = IntRandom;
// END GENERATED BODY unit.rust.random.rng_type
