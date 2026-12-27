//! The application-wide typed state container.
//!
//! Split out of `app.rs` as part of ARCH-001; `app` re-exports the type, so
//! `aether::app::AppStateContainer` and the prelude are unchanged.

use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::Arc;

/// حاوية الحالة العامة المشتركة للتطبيق والآمنة للاستخدام عبر الـ Threads المتعددة (Thread-Safe Dependency Container).
///
/// تستخدم لتطبيق نمط حقن التبعيات (Dependency Injection) بالاعتماد على `TypeId`،
/// مما يسمح بمشاركة اتصالات قواعد البيانات، المخازن المؤقتة، والخدمات المشتركة بين جميع المعالجات.
#[derive(Default, Clone)]
pub struct AppStateContainer {
    items: HashMap<TypeId, Arc<dyn Any + Send + Sync>>,
}

impl AppStateContainer {
    /// إنشاء حاوية جديدة فارغة لتسجيل التبعيات والخدمات.
    pub fn new() -> Self {
        Self {
            items: HashMap::new(),
        }
    }

    /// تسجيل خدمة أو كائن حالة جديد داخل الحاوية مع تغليفه بـ `Arc`.
    pub fn insert<T: Send + Sync + 'static>(&mut self, value: T) {
        self.items.insert(TypeId::of::<T>(), Arc::new(value));
    }

    /// استرجاع مرجع ذري `Arc<T>` للخدمة المطلوبة بناءً على نوعها في وقت التشغيل بـ $O(1)$.
    pub fn get<T: Send + Sync + 'static>(&self) -> Option<Arc<T>> {
        self.items
            .get(&TypeId::of::<T>())
            .and_then(|any| any.clone().downcast::<T>().ok())
    }

    /// Does this container hold nothing? A group that registered no state costs its routes
    /// nothing, which is what keeps a scoped registration equal to a plain one.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}
