use std::sync::LazyLock;
use tokio::runtime::{Builder, Runtime};

// Synchronization and drops of data structures, such as long lists, are
// recursive.
pub const THREAD_STACK_SIZE: usize = if cfg!(target_pointer_width = "32") {
    // Stacks of many threads need to fit in the address space.
    8 << 20
} else {
    64 << 20
};

static RUNTIME: LazyLock<Runtime> = LazyLock::new(|| {
    Builder::new_multi_thread()
        .enable_all()
        .thread_stack_size(THREAD_STACK_SIZE)
        .build()
        .unwrap()
});

pub fn runtime() -> &'static Runtime {
    &RUNTIME
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures::executor::block_on;

    #[test]
    fn spawn_task_outside_runtime_context() {
        assert_eq!(block_on(runtime().spawn(async { 42 })).unwrap(), 42);
    }
}
