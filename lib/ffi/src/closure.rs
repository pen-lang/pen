use crate::Arc;
use core::{
    mem::{ManuallyDrop, transmute},
    ops::Deref,
    sync::atomic::{AtomicPtr, Ordering},
};

#[repr(C)]
struct ClosureMetadata<T> {
    drop: extern "C" fn(&mut ClosureInner<T>),
    synchronize: extern "C" fn(&ClosureInner<T>),
}

#[repr(C)]
#[derive(Clone)]
pub struct Closure<T = ()>(Arc<ClosureInner<T>>);

#[repr(C)]
struct ClosureInner<T> {
    entry_function: AtomicPtr<u8>,
    metadata: AtomicPtr<ClosureMetadata<T>>,
    payload: ManuallyDrop<T>,
}

impl<T> Closure<T> {
    const METADATA: ClosureMetadata<T> = ClosureMetadata {
        drop: drop_closure::<T>,
        synchronize: synchronize_closure::<T>,
    };

    pub fn new(entry_function: *const u8, payload: T) -> Self {
        Self(
            ClosureInner {
                entry_function: AtomicPtr::new(entry_function as *mut u8),
                metadata: AtomicPtr::new(&Self::METADATA as *const _ as *mut _),
                payload: ManuallyDrop::new(payload),
            }
            .into(),
        )
    }

    pub fn entry_function(&self) -> *const u8 {
        self.0.entry_function.load(Ordering::Relaxed)
    }

    pub fn payload(&self) -> *const T {
        self.0.payload.deref()
    }

    /// Synchronizes a closure and values it captures so that threads can share
    /// it.
    ///
    /// Closures must be synchronized before they are shared with other threads.
    pub fn synchronize(&self) {
        self.0.synchronize_with(|closure| {
            let metadata = unsafe { &*closure.metadata.load(Ordering::Relaxed) };

            (metadata.synchronize)(closure);
        });
    }

    pub fn into_opaque(self) -> Closure<()> {
        unsafe { transmute(self) }
    }
}

extern "C" fn drop_closure<T>(closure: &mut ClosureInner<T>) {
    unsafe { ManuallyDrop::drop(&mut closure.payload) }
}

// All closures created in Rust should implement Sync already.
extern "C" fn synchronize_closure<T>(_: &ClosureInner<T>) {}

impl<T> Drop for ClosureInner<T> {
    fn drop(&mut self) {
        let metadata = unsafe { &*self.metadata.load(Ordering::Relaxed) };

        (metadata.drop)(self);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::boxed::Box;
    use core::{
        ptr::null,
        sync::atomic::{AtomicBool, AtomicUsize},
    };

    fn spawn<T: Send + 'static>(_: impl (FnOnce() -> T) + Send + 'static) {}

    #[test]
    fn send() {
        let closure = Closure::new(null(), ());

        spawn(move || {
            closure.entry_function();
        });
    }

    #[test]
    fn drop_payload() {
        struct Foo {}

        static FLAG: AtomicBool = AtomicBool::new(false);

        impl Drop for Foo {
            fn drop(&mut self) {
                FLAG.store(true, Ordering::SeqCst);
            }
        }

        Closure::new(null(), Foo {});

        assert!(FLAG.load(Ordering::SeqCst));
    }

    #[test]
    fn drop_boxed_payload() {
        Closure::new(null(), Box::new(42.0));
    }

    mod synchronize {
        use super::*;

        static METADATA: ClosureMetadata<AtomicUsize> = ClosureMetadata {
            drop: drop_closure,
            synchronize: count_synchronization,
        };

        extern "C" fn count_synchronization(closure: &ClosureInner<AtomicUsize>) {
            closure.payload.fetch_add(1, Ordering::Relaxed);
        }

        fn create_closure() -> Closure<AtomicUsize> {
            let closure = Closure::new(null(), AtomicUsize::new(0));

            closure
                .0
                .metadata
                .store(&METADATA as *const _ as *mut _, Ordering::Relaxed);

            closure
        }

        fn synchronization_count(closure: &Closure<AtomicUsize>) -> usize {
            closure.0.payload.load(Ordering::Relaxed)
        }

        #[test]
        fn synchronize_block() {
            let closure = Closure::new(null(), 42.0);

            closure.synchronize();
            closure
                .0
                .synchronize_with(|_| panic!("block not synchronized"));
        }

        #[test]
        fn synchronize_payload() {
            let closure = create_closure();

            assert_eq!(synchronization_count(&closure), 0);

            closure.synchronize();

            assert_eq!(synchronization_count(&closure), 1);
        }

        #[test]
        fn synchronize_payload_once() {
            let closure = create_closure();

            closure.synchronize();
            closure.synchronize();

            assert_eq!(synchronization_count(&closure), 1);
        }

        #[test]
        fn synchronize_cloned_closure() {
            let closure = create_closure();
            let cloned_closure = Closure(closure.0.clone());

            closure.synchronize();
            cloned_closure.synchronize();

            assert_eq!(synchronization_count(&closure), 1);
        }

        #[test]
        fn synchronize_block_before_payload() {
            static METADATA: ClosureMetadata<AtomicUsize> = ClosureMetadata {
                drop: drop_closure,
                synchronize: synchronize_recursively,
            };

            // Closures might refer to themselves.
            extern "C" fn synchronize_recursively(closure: &ClosureInner<AtomicUsize>) {
                closure.payload.fetch_add(1, Ordering::Relaxed);

                ManuallyDrop::new(unsafe {
                    transmute::<*const ClosureInner<AtomicUsize>, Closure<AtomicUsize>>(closure)
                })
                .synchronize();
            }

            let closure = create_closure();

            closure
                .0
                .metadata
                .store(&METADATA as *const _ as *mut _, Ordering::Relaxed);
            closure.synchronize();

            assert_eq!(synchronization_count(&closure), 1);
        }

        #[test]
        fn synchronize_empty_payload() {
            Closure::new(null(), ()).synchronize();
        }

        #[test]
        fn drop_payload() {
            struct Foo {}

            static COUNT: AtomicUsize = AtomicUsize::new(0);

            impl Drop for Foo {
                fn drop(&mut self) {
                    COUNT.fetch_add(1, Ordering::Relaxed);
                }
            }

            let closure = Closure::new(null(), Foo {});

            closure.synchronize();
            drop(Closure(closure.0.clone()));

            assert_eq!(COUNT.load(Ordering::Relaxed), 0);

            drop(closure);

            assert_eq!(COUNT.load(Ordering::Relaxed), 1);
        }
    }
}
