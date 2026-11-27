use std::any::TypeId;
use std::any::Any;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use crate::adapter::{OutputAdapter, InputAdapter, ReaderError};
use crate::serializer::Serializer;
use crate::deserializer::Deserializer;
use crate::traits::{SizeWrite, SizeRead, VarSize};

// ---------------------------------------------------------------------------
// PointerPolicy
// ---------------------------------------------------------------------------

pub trait PointerPolicy {
    type Ptr<T>;
    const NULLABLE: bool;
    fn as_raw<T>(ptr: &Self::Ptr<T>) -> *const T;
    fn as_mut_ptr<T>(ptr: &mut Self::Ptr<T>) -> *mut T;
    fn is_null<T>(ptr: &Self::Ptr<T>) -> bool;
    fn new_null<T>() -> Self::Ptr<T>;

    // Safe wrappers
    fn as_ref<T>(ptr: &Self::Ptr<T>) -> &T {
        unsafe { &*Self::as_raw(ptr) }
    }
    fn as_mut_ref<T>(ptr: &mut Self::Ptr<T>) -> &mut T {
        unsafe { &mut *Self::as_mut_ptr(ptr) }
    }
    fn drop_ptr_safe<T>(ptr: Self::Ptr<T>) {
        unsafe { Self::drop_ptr(ptr); }
    }

    /// # Safety
    /// The returned pointer points to uninitialized memory when `allocate_uninit` is used.
    unsafe fn allocate_uninit<T: Default>() -> Self::Ptr<T>;
    unsafe fn from_raw<T>(ptr: *mut T) -> Self::Ptr<T>;
    unsafe fn drop_ptr<T>(ptr: Self::Ptr<T>);
    /// Shared ownership: clone the pointer (default panics).
    fn clone_ptr<T>(_ptr: &Self::Ptr<T>) -> Self::Ptr<T> {
        panic!("PointerPolicy::clone_ptr not supported for this policy")
    }
    fn allow_shared_ownership() -> bool {
        false
    }
    /// Optional shared storage methods for policies that support shared ownership.
    fn shared_type_id() -> TypeId { TypeId::of::<()>() }
    fn store_shared<T: 'static>(_ptr: &Self::Ptr<T>) -> Box<dyn Any> {
        panic!("PointerPolicy::store_shared not supported for this policy")
    }
    fn load_shared<T: 'static>(_shared: &dyn Any) -> Option<Self::Ptr<T>> {
        None
    }
}

pub struct BoxPolicy;
impl PointerPolicy for BoxPolicy {
    type Ptr<T> = Box<T>;
    const NULLABLE: bool = false;
    fn as_raw<T>(ptr: &Box<T>) -> *const T {
        &**ptr as *const T
    }
    fn as_mut_ptr<T>(ptr: &mut Box<T>) -> *mut T {
        &mut **ptr as *mut T
    }
    fn is_null<T>(_ptr: &Box<T>) -> bool {
        false
    }
    fn new_null<T>() -> Box<T> {
        unreachable!("Box cannot be null")
    }
    unsafe fn allocate_uninit<T: Default>() -> Box<T> {
        Box::new(T::default())
    }
    unsafe fn from_raw<T>(ptr: *mut T) -> Box<T> {
        Box::from_raw(ptr)
    }
    unsafe fn drop_ptr<T>(ptr: Box<T>) {
        drop(ptr);
    }
}

pub struct NullableBoxPolicy;
impl PointerPolicy for NullableBoxPolicy {
    type Ptr<T> = Option<Box<T>>;
    const NULLABLE: bool = true;
    fn as_raw<T>(ptr: &Option<Box<T>>) -> *const T {
        match ptr {
            Some(b) => &**b as *const T,
            None => std::ptr::null(),
        }
    }
    fn as_mut_ptr<T>(ptr: &mut Option<Box<T>>) -> *mut T {
        match ptr {
            Some(b) => &mut **b as *mut T,
            None => std::ptr::null_mut(),
        }
    }
    fn is_null<T>(ptr: &Option<Box<T>>) -> bool {
        ptr.is_none()
    }
    fn new_null<T>() -> Option<Box<T>> {
        None
    }
    unsafe fn allocate_uninit<T: Default>() -> Option<Box<T>> {
        Some(BoxPolicy::allocate_uninit())
    }
    unsafe fn from_raw<T>(ptr: *mut T) -> Option<Box<T>> {
        if ptr.is_null() {
            None
        } else {
            Some(Box::from_raw(ptr))
        }
    }
    unsafe fn drop_ptr<T>(ptr: Option<Box<T>>) {
        if let Some(b) = ptr {
            drop(b);
        }
    }
}

pub struct RcPolicy;
impl PointerPolicy for RcPolicy {
    type Ptr<T> = Rc<T>;
    const NULLABLE: bool = false;
    fn as_raw<T>(ptr: &Rc<T>) -> *const T {
        &**ptr as *const T
    }
    fn as_mut_ptr<T>(ptr: &mut Rc<T>) -> *mut T {
        Rc::get_mut(ptr)
            .map(|p| p as *mut T)
            .expect("Cannot mutate shared Rc")
    }
    fn is_null<T>(_ptr: &Rc<T>) -> bool {
        false
    }
    fn new_null<T>() -> Rc<T> {
        unreachable!()
    }
    unsafe fn allocate_uninit<T: Default>() -> Rc<T> {
        Rc::new(T::default())
    }
    unsafe fn from_raw<T>(ptr: *mut T) -> Rc<T> {
        Rc::from_raw(ptr)
    }
    unsafe fn drop_ptr<T>(ptr: Rc<T>) {
        drop(ptr);
    }
    fn allow_shared_ownership() -> bool {
        true
    }
    fn clone_ptr<T>(ptr: &Rc<T>) -> Rc<T> {
        Rc::clone(ptr)
    }
    fn shared_type_id() -> TypeId { TypeId::of::<Rc<()>>() }
    fn store_shared<T: 'static>(ptr: &Rc<T>) -> Box<dyn Any> {
        Box::new(Rc::clone(ptr))
    }
    fn load_shared<T: 'static>(shared: &dyn Any) -> Option<Rc<T>> {
        shared.downcast_ref::<Rc<T>>().cloned()
    }
}

pub struct RawPtrPolicy;
impl PointerPolicy for RawPtrPolicy {
    type Ptr<T> = *mut T;
    const NULLABLE: bool = true;
    fn as_raw<T>(ptr: &*mut T) -> *const T {
        *ptr as *const T
    }
    fn as_mut_ptr<T>(ptr: &mut *mut T) -> *mut T {
        *ptr
    }
    fn is_null<T>(ptr: &*mut T) -> bool {
        ptr.is_null()
    }
    fn new_null<T>() -> *mut T {
        std::ptr::null_mut()
    }
    unsafe fn allocate_uninit<T: Default>() -> *mut T {
        use std::alloc::{alloc, Layout};
        let layout = Layout::new::<T>();
        let p = alloc(layout) as *mut T;
        if p.is_null() {
            std::alloc::handle_alloc_error(layout);
        }
        p
    }
    unsafe fn from_raw<T>(ptr: *mut T) -> *mut T {
        ptr
    }
    unsafe fn drop_ptr<T>(ptr: *mut T) {
        if !ptr.is_null() {
            std::ptr::drop_in_place(ptr);
            use std::alloc::{dealloc, Layout};
            dealloc(ptr as *mut u8, Layout::new::<T>());
        }
    }
}

pub struct ArcPolicy;
impl PointerPolicy for ArcPolicy {
    type Ptr<T> = Arc<Mutex<T>>;
    const NULLABLE: bool = false;
    fn as_raw<T>(ptr: &Arc<Mutex<T>>) -> *const T {
        // for deduplication, use the Arc's pointer (control block) as identifier
        Arc::as_ptr(ptr) as *const T
    }
    fn as_mut_ptr<T>(ptr: &mut Arc<Mutex<T>>) -> *mut T {
        // only safe during deserialization when unique ownership is guaranteed
        Arc::get_mut(ptr).expect("ArcPolicy::as_mut_ptr requires unique ownership")
            .get_mut().unwrap() as *mut T
    }
    fn is_null<T>(_ptr: &Arc<Mutex<T>>) -> bool {
        false
    }
    fn new_null<T>() -> Arc<Mutex<T>> {
        unreachable!("ArcPolicy cannot be null")
    }
    unsafe fn allocate_uninit<T: Default>() -> Arc<Mutex<T>> {
        Arc::new(Mutex::new(T::default()))
    }
    unsafe fn from_raw<T>(_ptr: *mut T) -> Arc<Mutex<T>> {
        unreachable!("ArcPolicy does not support from_raw")
    }
    unsafe fn drop_ptr<T>(ptr: Arc<Mutex<T>>) {
        drop(ptr);
    }
    fn clone_ptr<T>(ptr: &Arc<Mutex<T>>) -> Arc<Mutex<T>> {
        Arc::clone(ptr)
    }
    fn allow_shared_ownership() -> bool {
        true
    }
    fn shared_type_id() -> TypeId { TypeId::of::<Arc<Mutex<()>>>() }
    fn store_shared<T: 'static>(ptr: &Arc<Mutex<T>>) -> Box<dyn Any> {
        Box::new(Arc::clone(ptr))
    }
    fn load_shared<T: 'static>(shared: &dyn Any) -> Option<Arc<Mutex<T>>> {
        shared.downcast_ref::<Arc<Mutex<T>>>().cloned()
    }
}

pub struct NullableArcPolicy;
impl PointerPolicy for NullableArcPolicy {
    type Ptr<T> = Option<Arc<Mutex<T>>>;
    const NULLABLE: bool = true;
    fn as_raw<T>(ptr: &Option<Arc<Mutex<T>>>) -> *const T {
        match ptr {
            Some(a) => ArcPolicy::as_raw(a),
            None => std::ptr::null(),
        }
    }
    fn as_mut_ptr<T>(ptr: &mut Option<Arc<Mutex<T>>>) -> *mut T {
        match ptr {
            Some(a) => ArcPolicy::as_mut_ptr(a),
            None => std::ptr::null_mut(),
        }
    }
    fn is_null<T>(ptr: &Option<Arc<Mutex<T>>>) -> bool {
        ptr.is_none()
    }
    fn new_null<T>() -> Option<Arc<Mutex<T>>> {
        None
    }
    unsafe fn allocate_uninit<T: Default>() -> Option<Arc<Mutex<T>>> {
        Some(ArcPolicy::allocate_uninit())
    }
    unsafe fn from_raw<T>(ptr: *mut T) -> Option<Arc<Mutex<T>>> {
        if ptr.is_null() {
            None
        } else {
            unreachable!()
        }
    }
    unsafe fn drop_ptr<T>(ptr: Option<Arc<Mutex<T>>>) {
        if let Some(a) = ptr {
            ArcPolicy::drop_ptr(a);
        }
    }
    fn clone_ptr<T>(ptr: &Option<Arc<Mutex<T>>>) -> Option<Arc<Mutex<T>>> {
        ptr.as_ref().map(|a| ArcPolicy::clone_ptr(a))
    }
    fn allow_shared_ownership() -> bool {
        true
    }
    fn store_shared<T: 'static>(ptr: &Option<Arc<Mutex<T>>>) -> Box<dyn Any> {
        match ptr {
            Some(a) => ArcPolicy::store_shared(a),
            None => unreachable!(),
        }
    }
    fn load_shared<T: 'static>(shared: &dyn Any) -> Option<Option<Arc<Mutex<T>>>> {
        shared.downcast_ref::<Arc<Mutex<T>>>().cloned().map(Some)
    }
}

// ---------------------------------------------------------------------------
// PointerContext – accessor trait for context types
// ---------------------------------------------------------------------------

pub trait PointerContext {
    fn get_pointer_context(&self) -> &PointerLinkingContext;
    fn get_pointer_context_mut(&mut self) -> &mut PointerLinkingContext;
}

// ---------------------------------------------------------------------------
// PointerLinkingContext
// ---------------------------------------------------------------------------

#[derive(PartialEq, Eq, Clone, Copy)]
pub enum PointerLinkingRole {
    Owner,
    Observer,
}

#[allow(dead_code)]
struct SerializeEntry {
    id: usize,
    role: PointerLinkingRole,
}

pub struct PointerInfo {
    pub owner_ptr: Option<*mut ()>,
    pub type_id: TypeId,
    pub observer_list: Vec<ObserverRef>,
    pub shared_obj: Option<Box<dyn Any>>,
}

pub struct ObserverRef {
    pub target: *mut *mut (),  // pointer to the observer’s pointer variable
    pub base_type_id: TypeId,
    pub resolve_shared: Option<fn(target: *mut *mut (), shared: &dyn Any) -> Result<(), ReaderError>>,
}

impl ObserverRef {
    pub fn new(target: *mut *mut (), type_id: TypeId) -> Self {
        Self {
            target,
            base_type_id: type_id,
            resolve_shared: None,
        }
    }

    pub fn with_shared_resolver(
        target: *mut *mut (), 
        type_id: TypeId,
        resolver: fn(*mut *mut (), &dyn Any) -> Result<(), ReaderError>,
    ) -> Self {
        Self {
            target,
            base_type_id: type_id,
            resolve_shared: Some(resolver),
        }
    }
}

impl PointerInfo {
    pub fn add_observer(&mut self, obs: ObserverRef) {
        self.observer_list.push(obs);
    }

    pub fn resolve_observers(&mut self, owner_ptr: *mut ()) -> Result<(), ReaderError> {
        let shared_ref = self.shared_obj.as_deref();
        for obs in &self.observer_list {
            if let Some(resolver) = obs.resolve_shared {
                if let Some(shared) = shared_ref {
                    resolver(obs.target, shared)?;
                    continue;
                }
            }
            unsafe {
                *obs.target = owner_ptr;
            }
        }
        self.observer_list.clear();
        Ok(())
    }
}

pub struct PointerLinkingContext {
    serialize_map: HashMap<*const (), SerializeEntry>,
    next_id: usize,
    deserialize_map: HashMap<usize, PointerInfo>,
}

impl PointerContext for PointerLinkingContext {
    fn get_pointer_context(&self) -> &PointerLinkingContext {
        self
    }
    fn get_pointer_context_mut(&mut self) -> &mut PointerLinkingContext {
        self
    }
}

impl PointerLinkingContext {
    pub fn new() -> Self {
        Self {
            serialize_map: HashMap::new(),
            next_id: 1,
            deserialize_map: HashMap::new(),
        }
    }

    pub fn register_serialize(
        &mut self,
        ptr: *const (),
        role: PointerLinkingRole,
    ) -> (usize, bool) {
        if let Some(entry) = self.serialize_map.get(&ptr) {
            return (entry.id, false);
        }
        let id = self.next_id;
        self.next_id += 1;
        self.serialize_map.insert(ptr, SerializeEntry { id, role });
        (id, true)
    }

    pub fn resolve_deserialize(
        &mut self,
        id: usize,
        type_id: TypeId,
    ) -> &mut PointerInfo {
        self.deserialize_map
            .entry(id)
            .or_insert_with(|| PointerInfo {
                owner_ptr: None,
                type_id,
                observer_list: Vec::new(),
                shared_obj: None,
            })
    }

    pub fn get_deserialize_info_mut(
        &mut self,
        id: usize,
    ) -> Option<&mut PointerInfo> {
        self.deserialize_map.get_mut(&id)
    }

    pub fn is_valid(&self) -> bool {
        for info in self.deserialize_map.values() {
            if info.shared_obj.is_some() {
                // shared object present, ok
                continue;
            }
            if info.owner_ptr.is_none() {
                return false;
            }
        }
        true
    }
}

// ---------------------------------------------------------------------------
// PointerOwner
// ---------------------------------------------------------------------------

pub struct PointerOwner<U, P: PointerPolicy> {
    _phantom: std::marker::PhantomData<(U, P)>,
}

impl<U: Default + 'static, P: PointerPolicy> PointerOwner<U, P> {
    pub fn new() -> Self {
        Self {
            _phantom: std::marker::PhantomData,
        }
    }

    pub fn serialize<A: OutputAdapter, C: PointerContext, F>(
        &self,
        ser: &mut Serializer<A, C>,
        ptr: &P::Ptr<U>,
        f: F,
    ) -> Result<(), ReaderError>
    where
        F: FnOnce(&mut Serializer<A, C>, &U) -> Result<(), ReaderError>,
    {
        let raw = P::as_raw(ptr);
        if raw.is_null() {
            if P::NULLABLE {
                <VarSize as SizeWrite>::write_size(ser.adapter_mut(), 0);
                return Ok(());
            } else {
                return Err(ReaderError::InvalidPointer);
            }
        }
        // For shared ownership, we use a different identity: the pointer of the smart pointer itself,
        // not the pointee. Because two Arc<Mutex<T>> might point to the same control block but different
        // inner object? Actually they point to the same object, but we want to deduplicate based on the
        // pointee address. However, for Arc, as_raw returns the inner T pointer, which is the same for
        // the same object. So it works.
        let key = raw as *const ();
        let ctx = ser.context.get_pointer_context_mut();
        let (id, is_new) =
            ctx.register_serialize(key, PointerLinkingRole::Owner);
        <VarSize as SizeWrite>::write_size(ser.adapter_mut(), id);
        if is_new {
            let obj: &U = P::as_ref(ptr);
            f(ser, obj)?;
        }
        Ok(())
    }

    pub fn deserialize<A: InputAdapter, C: PointerContext, F>(
        &self,
        deser: &mut Deserializer<A, C>,
        ptr: &mut P::Ptr<U>,
        f: F,
    ) -> Result<(), ReaderError>
    where
        F: FnOnce(&mut Deserializer<A, C>, &mut U) -> Result<(), ReaderError>,
    {
        let id = <VarSize as SizeRead>::read_size(deser.adapter_mut())?;
        if id == 0 {
            if P::NULLABLE {
                let old = std::mem::replace(ptr, P::new_null());
                P::drop_ptr_safe(old);
                return Ok(());
            } else {
                return Err(ReaderError::InvalidPointer);
            }
        }
        let type_id = TypeId::of::<U>();
        {
            let ctx = deser.context.get_pointer_context_mut();
            let info = ctx.resolve_deserialize(id as usize, type_id);
            // If shared object already exists (from a previous owner deserialization),
            // clone it and replace the pointer.
            if let Some(ref shared) = info.shared_obj {
                if let Some(new_ptr) = P::load_shared::<U>(shared.as_ref()) {
                    let old = std::mem::replace(ptr, new_ptr);
                    P::drop_ptr_safe(old);
                    return Ok(());
                } else {
                    return Err(ReaderError::InvalidPointer);
                }
            }
            // If owner_ptr already set, but not shared, error.
            if info.owner_ptr.is_some() {
                if !P::allow_shared_ownership() {
                    return Err(ReaderError::InvalidPointer);
                }
                // For shared ownership we expect shared_obj to be set; fallthrough.
                return Err(ReaderError::InvalidPointer);
            }
        }
        let mut new_ptr = unsafe { P::allocate_uninit::<U>() };
        // Initialize memory to default to ensure it's valid before creating &mut.
        if std::mem::size_of::<U>() > 0 {
            unsafe { std::ptr::write(P::as_mut_ptr(&mut new_ptr), U::default()) };
        }
        let obj_mut: &mut U = P::as_mut_ref(&mut new_ptr);
        f(deser, obj_mut)?;
        let raw_owner = P::as_mut_ptr(&mut new_ptr) as *mut ();
        let old = std::mem::replace(ptr, new_ptr);
        P::drop_ptr_safe(old);
        {
            let ctx = deser.context.get_pointer_context_mut();
            let info = ctx.resolve_deserialize(id as usize, type_id);
            // Store shared object for future owners/observers if policy supports it.
            if P::allow_shared_ownership() {
                info.shared_obj = Some(P::store_shared(ptr)); // ptr now holds the new Arc.
            }
            info.owner_ptr = Some(raw_owner);
            info.resolve_observers(raw_owner)?;
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// PointerObserver
// ---------------------------------------------------------------------------

pub struct PointerObserver<U, P: PointerPolicy> {
    _phantom: std::marker::PhantomData<(U, P)>,
}

impl<U: Default + 'static, P: PointerPolicy> PointerObserver<U, P> {
    pub fn new() -> Self {
        Self {
            _phantom: std::marker::PhantomData,
        }
    }

    pub fn serialize<A: OutputAdapter, C: PointerContext, F>(
        &self,
        ser: &mut Serializer<A, C>,
        ptr: &P::Ptr<U>,
        _f: F,
    ) -> Result<(), ReaderError>
    where
        F: FnOnce(&mut Serializer<A, C>, &U) -> Result<(), ReaderError>,
    {
        let raw = P::as_raw(ptr);
        if raw.is_null() {
            if P::NULLABLE {
                <VarSize as SizeWrite>::write_size(ser.adapter_mut(), 0);
                return Ok(());
            } else {
                return Err(ReaderError::InvalidPointer);
            }
        }
        let ctx = ser.context.get_pointer_context_mut();
        let (id, _) =
            ctx.register_serialize(raw as *const (), PointerLinkingRole::Observer);
        <VarSize as SizeWrite>::write_size(ser.adapter_mut(), id);
        Ok(())
    }

    pub fn deserialize<A: InputAdapter, C: PointerContext, F>(
        &self,
        deser: &mut Deserializer<A, C>,
        ptr: &mut P::Ptr<U>,
        _f: F,
    ) -> Result<(), ReaderError>
    where
        F: FnOnce(&mut Deserializer<A, C>, &mut U) -> Result<(), ReaderError>,
    {
        let id = <VarSize as SizeRead>::read_size(deser.adapter_mut())?;
        if id == 0 {
            if P::NULLABLE {
                let old = std::mem::replace(ptr, P::new_null());
                P::drop_ptr_safe(old);
                return Ok(());
            } else {
                return Err(ReaderError::InvalidPointer);
            }
        }
        let type_id = TypeId::of::<U>();
        let ctx = deser.context.get_pointer_context_mut();
        let info = ctx.resolve_deserialize(id as usize, type_id);
        // For shared ownership, prefer cloning from shared object.
        if let Some(ref shared) = info.shared_obj {
            if let Some(new_ptr) = P::load_shared::<U>(shared.as_ref()) {
                let old = std::mem::replace(ptr, new_ptr);
                P::drop_ptr_safe(old);
                return Ok(());
            }
        }
        if let Some(owner_ptr) = info.owner_ptr {
            let new_ptr = unsafe { P::from_raw(owner_ptr as *mut U) };
            let old = std::mem::replace(ptr, new_ptr);
            P::drop_ptr_safe(old);
        } else {
            if P::allow_shared_ownership() {
                // provide a resolver that uses load_shared to clone the shared Arc
                fn resolve_shared<U: 'static, P: PointerPolicy>(target: *mut *mut (), shared: &dyn Any) -> Result<(), ReaderError> {
                    if let Some(new_ptr) = P::load_shared::<U>(shared) {
                        unsafe {
                            *(target as *mut P::Ptr<U>) = new_ptr;
                        }
                        Ok(())
                    } else {
                        Err(ReaderError::InvalidPointer)
                    }
                }
                let obs = ObserverRef::with_shared_resolver(
                    ptr as *mut P::Ptr<U> as *mut *mut (),
                    type_id,
                    resolve_shared::<U, P>,
                );
                info.add_observer(obs);
            } else {
                let obs = ObserverRef::new(
                    ptr as *mut P::Ptr<U> as *mut *mut (),
                    type_id,
                );
                info.add_observer(obs);
            }
        }
        Ok(())
    }
}

// Extension impl removed due to stricter trait requirements; use PointerObserver::serialize/deserialize directly.

// ---------------------------------------------------------------------------
// Polymorphic helpers kept minimal (they are not needed for the current QIDs)
// and are commented out due to object safety issues.
// ---------------------------------------------------------------------------

/*
pub trait PolymorphicBase {
    fn as_any(&self) -> &dyn std::any::Any;
    fn as_mut_any(&mut self) -> &mut dyn std::any::Any;
}

pub trait PolymorphicHandler {
    fn serialize(
        &self,
        ser: &Serializer<impl OutputAdapter, impl PointerContext>,
        derived: *const (),
    ) -> Result<(), ReaderError>;
    fn deserialize(
        &self,
        deser: &mut Deserializer<impl InputAdapter, impl PointerContext>,
        derived: *mut (),
    ) -> Result<(), ReaderError>;
    fn get_type_id(&self) -> TypeId;
    fn destroy(&self, ptr: *mut ());
    fn create(&self) -> *mut ();
    fn to_base_ptr(&self, derived: *mut ()) -> Result<*mut (), ReaderError>;
}

pub struct PolymorphicContext {
    map: HashMap<TypeId, Vec<(TypeId, Box<dyn PolymorphicHandler + 'static>)>>,
}

impl PolymorphicContext {
    pub fn new() -> Self {
        PolymorphicContext {
            map: HashMap::new(),
        }
    }
}
*/
