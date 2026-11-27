pub use crate::*;

// 实现基类序列化扩展，BaseClass 处理非虚基类，VirtualBaseClass 强制依赖 InheritanceContext 实现虚基类去重。


// unit_id: unit.rust.ext.inheritance.context
// description: 继承上下文状态管理器，跟踪深度、父指针和已访问虚基类地址集合。提供方法以正确支持虚基类去重和跨多继承路径的唯一序列化。
// requirements_refs: requirements://bitsery/files/include_bitsery_ext_inheritance_h
// BEGIN GENERATED BODY unit.rust.ext.inheritance.context
pub struct InheritanceContext {
    depth: usize,
    parent_ptr: *const (),
    visited: std::collections::HashSet<VoidPtr>,
}

struct VoidPtr(*const ());

impl PartialEq for VoidPtr {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl Eq for VoidPtr {}

impl std::hash::Hash for VoidPtr {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        (self.0 as usize).hash(state);
    }
}

impl InheritanceContext {
    pub fn new() -> Self {
        Self {
            depth: 0,
            parent_ptr: std::ptr::null(),
            visited: std::collections::HashSet::new(),
        }
    }

    #[allow(unused_variables)]
    pub fn begin_base(&mut self, obj: *const (), base: *const ()) {
        self.depth += 1;
        if self.depth == 1 && self.parent_ptr != obj {
            self.visited.clear();
            self.parent_ptr = obj;
        }
    }

    pub fn begin_virtual_base(&mut self, obj: *const (), base: *const ()) -> bool {
        self.begin_base(obj, base);
        self.visited.insert(VoidPtr(base))
    }

    pub fn end(&mut self) {
        self.depth -= 1;
    }
}

impl Default for InheritanceContext {
    fn default() -> Self {
        Self::new()
    }
}
// END GENERATED BODY unit.rust.ext.inheritance.context

// unit_id: unit.rust.ext.inheritance.base_class
// description: 非虚基类序列化扩展结构体。实现 Extension trait 提供 object 和 lambda 重载。在序列化/反序列化时对派生对象进行基类引用转换并调用用户闭包；如果存在 InheritanceContext 上下文则自动进行深度跟踪。
// calls: unit.rust.ext.inheritance.context
// requirements_refs: requirements://bitsery/files/include_bitsery_ext_inheritance_h
// BEGIN GENERATED BODY unit.rust.ext.inheritance.base_class
/// Unsafe trait to assert that `Self` is a derived type of `Base`.
/// # Safety
/// Implementing this trait on a type that does not actually inherit from `Base` may cause undefined behavior.
pub trait Inherits<Base: ?Sized> {
    fn as_base_ref(&self) -> &Base {
        unsafe { &*(self as *const Self as *const Base) }
    }
    fn as_base_mut(&mut self) -> &mut Base {
        unsafe { &mut *(self as *mut Self as *mut Base) }
    }
}

pub struct BaseClass<TBase: ?Sized>(std::marker::PhantomData<TBase>);

impl<TBase: ?Sized> BaseClass<TBase> {
    /// Creates a new `BaseClass` extension handler.
    pub fn new() -> Self {
        BaseClass(std::marker::PhantomData)
    }
}

impl<T: Sized + Inherits<TBase>, TBase: Sized> crate::Extension<T> for BaseClass<TBase> {
    const VALUE_OVERLOAD: bool = false;
    const OBJECT_OVERLOAD: bool = true;
    const LAMBDA_OVERLOAD: bool = true;

    fn serialize<Ser: crate::Serializer, F>(&self, ser: &Ser, obj: &T, f: F)
    where
        F: FnOnce(&Ser, &TBase),
    {
        let base_ref: &TBase = obj.as_base_ref();
        if let Some(ctx) = ser.context_or_null::<InheritanceContext>() {
            ctx.begin_base(obj as *const T as *const (), base_ref as *const TBase as *const ());
            f(ser, base_ref);
            ctx.end();
        } else {
            f(ser, base_ref);
        }
    }

    fn deserialize<Des: crate::Deserializer, F>(&self, des: &mut Des, obj: &mut T, f: F)
    where
        F: FnOnce(&mut Des, &mut TBase),
    {
        let base_ref: &mut TBase = obj.as_base_mut();
        // Obtain the inheritance context before calling f so that the borrow does not conflict.
        if let Some(ctx) = des.context_or_null::<InheritanceContext>() {
            ctx.begin_base(obj as *mut T as *const (), base_ref as *mut TBase as *const ());
        }
        f(des, base_ref);
        // End context after f.
        if let Some(ctx) = des.context_or_null::<InheritanceContext>() {
            ctx.end();
        }
    }
}
// END GENERATED BODY unit.rust.ext.inheritance.base_class

// unit_id: unit.rust.ext.inheritance.virtual_base_class
// description: 虚基类序列化扩展结构体。强制要求 InheritanceContext 上下文，通过 visited 集合保证每个虚基类仅序列化一次；禁用 Lambda 重载，仅支持 Object 重载。
// calls: unit.rust.ext.inheritance.context
// requirements_refs: requirements://bitsery/files/include_bitsery_ext_inheritance_h
// BEGIN GENERATED BODY unit.rust.ext.inheritance.virtual_base_class
pub struct VirtualBaseClass<TBase: ?Sized>(core::marker::PhantomData<TBase>);

impl<TBase: ?Sized, T: ?Sized + crate::Inherits<TBase>> crate::Extension<T> for VirtualBaseClass<TBase> {
    type Base = TBase;

    const VALUE_OVERLOAD: bool = false;
    const OBJECT_OVERLOAD: bool = true;
    const LAMBDA_OVERLOAD: bool = false;

    fn serialize<Ser: crate::Serializer, F: FnOnce(&Ser, &TBase)>(&self, ser: &Ser, obj: &T, f: F) {
        let ctx = ser.context::<crate::InheritanceContext>();
        let base_ref: &TBase = obj.as_base_ref();
        if ctx.begin_virtual_base(obj as *const T as *const (), base_ref as *const TBase as *const ()) {
            f(ser, base_ref);
        }
        ctx.end();
    }

    fn deserialize<Des: crate::Deserializer, F: FnOnce(&mut Des, &mut TBase)>(&self, des: &mut Des, obj: &mut T, f: F) {
        let ctx = des.context::<crate::InheritanceContext>();
        let base_ref: &mut TBase = obj.as_base_mut();
        if ctx.begin_virtual_base(obj as *const T as *const (), base_ref as *const TBase as *const ()) {
            f(des, base_ref);
        }
        ctx.end();
    }
}
// END GENERATED BODY unit.rust.ext.inheritance.virtual_base_class
