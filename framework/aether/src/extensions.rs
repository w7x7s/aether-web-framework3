//! Request-scoped values: a type-keyed map that travels with one request.
//!
//! A middleware that decides something the handler needs to know — an authenticated principal, a
//! tenant id, a feature flag resolved for this call — has no place to put it today except shared
//! state, which is process-wide and therefore wrong for per-request facts. This map is that place,
//! and it is the same mechanism Axum's `http::Extensions` and Actix's `req.extensions()` provide.
//!
//! Values are keyed by their `TypeId`, so two middlewares storing different types cannot collide and
//! one overwriting another's type is an explicit `insert`, not a string-name typo. A request has one
//! owner at a time (`RequestContext` moves through the middleware chain into the handler), which is
//! why nothing here is locked and why the map is `Send` but not shared.

use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::fmt;

type Values = HashMap<TypeId, Box<dyn Any + Send + Sync>>;

/// A type-map of values attached to one request.
///
/// Empty costs nothing: the map is boxed lazily on the first `insert`, so a request that never uses
/// extensions allocates no more than it did before this feature existed.
///
/// Values are *not* priced by the scheduler's memory budget, which accounts for socket buffers and
/// request bodies. A handler that attaches a multi-megabyte value to a request is therefore
/// accountable for its own size, the same way a handler that builds a large response is.
///
/// ```rust,no_run
/// use aether::prelude::*;
///
/// /// What the auth middleware decided about the caller of *this* request.
/// struct Principal(String);
///
/// let mut app = AetherApp::new();
/// app.use_middleware(|mut req: RequestContext, next: Next| async move {
///     let name = req.header("authorization").unwrap_or("anonymous").to_string();
///     req.insert_extension(Principal(name));
///     next(req).await
/// });
/// app.get_async("/whoami", |req: RequestContext| async move {
///     match req.extension::<Principal>() {
///         Some(principal) => Response::text_dynamic(principal.0.clone()),
///         None => Response::text_dynamic("anonymous".to_string()),
///     }
/// });
/// ```
///
/// The same map reached as a typed handler argument. `Extension<T>` clones the value out of a map
/// that has one owner, so it requires `Clone` — the same bound Axum's `Extension<T>` carries; a
/// value deliberately left non-`Clone` is reachable by borrow through
/// [`RequestContext::extension`](crate::app::RequestContext::extension).
///
/// ```rust,no_run
/// use aether::prelude::*;
///
/// #[derive(Clone)]
/// struct Tenant(u32);
///
/// # fn example(app: &mut AetherApp) {
/// app.use_middleware(|mut req: RequestContext, next: Next| async move {
///     req.insert_extension(Tenant(7));
///     next(req).await
/// });
/// app.get_async("/plan", |Extension(tenant): Extension<Tenant>| async move {
///     format!("tenant {}", tenant.0)
/// });
/// # }
/// ```
#[derive(Default)]
pub struct Extensions {
    values: Option<Box<Values>>,
}

impl Extensions {
    /// An empty map, without allocating.
    #[inline]
    pub fn new() -> Self {
        Self { values: None }
    }

    /// Store `value` under its own type, returning the value previously stored there.
    pub fn insert<T: Send + Sync + 'static>(&mut self, value: T) -> Option<T> {
        let values = self.values.get_or_insert_with(|| Box::new(Values::new()));
        values
            .insert(TypeId::of::<T>(), Box::new(value))
            .and_then(|previous| previous.downcast::<T>().ok())
            .map(|previous| *previous)
    }

    /// The value stored under `T`'s type, if any.
    pub fn get<T: Send + Sync + 'static>(&self) -> Option<&T> {
        self.values
            .as_ref()?
            .get(&TypeId::of::<T>())
            .and_then(|stored| stored.downcast_ref::<T>())
    }

    /// The value stored under `T`'s type, for in-place mutation.
    pub fn get_mut<T: Send + Sync + 'static>(&mut self) -> Option<&mut T> {
        self.values
            .as_mut()?
            .get_mut(&TypeId::of::<T>())
            .and_then(|stored| stored.downcast_mut::<T>())
    }

    /// Remove and return the value stored under `T`'s type — the way a middleware hands ownership
    /// of one parsed structure onward without copying it.
    pub fn remove<T: Send + Sync + 'static>(&mut self) -> Option<T> {
        self.values
            .as_mut()?
            .remove(&TypeId::of::<T>())
            .and_then(|stored| stored.downcast::<T>().ok())
            .map(|stored| *stored)
    }

    /// How many values are stored.
    pub fn len(&self) -> usize {
        self.values.as_ref().map_or(0, |values| values.len())
    }

    /// Whether nothing is stored — equivalent to `len() == 0`, and true for a fresh map.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl fmt::Debug for Extensions {
    /// Reports the count only. The values are arbitrary application types, so there is no
    /// correctness-preserving way to print them and a wrong one would leak request data into logs.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Extensions")
            .field("count", &self.len())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::Extensions;

    #[derive(Debug, PartialEq)]
    struct Principal(&'static str);

    #[derive(Debug, PartialEq)]
    struct Tenant(u32);

    #[test]
    fn a_fresh_map_holds_nothing_and_has_not_allocated() {
        let map = Extensions::new();
        assert!(map.is_empty());
        assert_eq!(map.len(), 0);
        assert_eq!(map.get::<Principal>(), None);
        // The lazy box is the whole cost of the feature on an unused request.
        assert!(map.values.is_none());
    }

    #[test]
    fn values_are_keyed_by_type_not_by_name() {
        let mut map = Extensions::new();
        map.insert(Principal("hamza"));
        map.insert(Tenant(42));
        assert_eq!(map.get::<Principal>(), Some(&Principal("hamza")));
        assert_eq!(map.get::<Tenant>(), Some(&Tenant(42)));
        assert_eq!(map.len(), 2);
        assert_eq!(map.get::<String>(), None);
    }

    #[test]
    fn inserting_a_type_twice_returns_the_previous_value() {
        let mut map = Extensions::new();
        assert_eq!(map.insert(Tenant(1)), None);
        assert_eq!(map.insert(Tenant(2)), Some(Tenant(1)));
        assert_eq!(map.get::<Tenant>(), Some(&Tenant(2)));
        assert_eq!(map.len(), 1);
    }

    #[test]
    fn remove_hands_over_ownership_and_leaves_nothing() {
        let mut map = Extensions::new();
        map.insert(Principal("hamza"));
        assert_eq!(map.remove::<Principal>(), Some(Principal("hamza")));
        assert_eq!(map.remove::<Principal>(), None);
        assert!(map.is_empty());
    }

    #[test]
    fn get_mut_writes_through_to_the_stored_value() {
        let mut map = Extensions::new();
        map.insert(Tenant(1));
        if let Some(tenant) = map.get_mut::<Tenant>() {
            tenant.0 = 7;
        }
        assert_eq!(map.get::<Tenant>(), Some(&Tenant(7)));
    }

    #[test]
    fn a_stored_value_can_be_a_owned_allocation_and_survives_the_map_being_moved() {
        let mut map = Extensions::new();
        map.insert(vec![1u8, 2, 3]);
        let moved = map;
        assert_eq!(moved.get::<Vec<u8>>().map(Vec::len), Some(3));
    }

    #[test]
    fn debug_reports_a_count_and_not_the_values() {
        let mut map = Extensions::new();
        map.insert(Principal("secret-principal"));
        let rendered = format!("{map:?}");
        assert!(rendered.contains("count"), "{rendered}");
        assert!(!rendered.contains("secret-principal"), "{rendered}");
    }

    #[test]
    fn the_map_is_send_and_sync_because_a_request_crosses_threads() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<Extensions>();
    }
}
