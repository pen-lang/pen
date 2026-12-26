mod concurrency;
mod debug;
mod heap;
mod runtime;
mod unreachable;
mod utilities;

use runtime::{THREAD_STACK_SIZE, runtime};
use std::{panic::resume_unwind, thread, time::Duration};
use tokio::time::sleep;

ffi::import!(_pen_main, async fn() -> ffi::None);

fn main() {
    // The operating system decides a stack size of the initial thread.
    thread::Builder::new()
        .name("main".into())
        .stack_size(THREAD_STACK_SIZE)
        .spawn(run)
        .unwrap()
        .join()
        .unwrap_or_else(|error| resume_unwind(error));
}

fn run() {
    runtime().block_on(async {
        _pen_main().await;

        // HACK Wait for all I/O buffers to be flushed (hopefully.)
        sleep(Duration::from_millis(50)).await;
    });
}
