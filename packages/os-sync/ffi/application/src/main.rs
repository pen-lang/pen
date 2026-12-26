mod debug;
mod heap;
mod unreachable;
mod utilities;

use std::{panic::resume_unwind, thread};

const INITIAL_STACK_CAPACITY: usize = 256;
// Synchronization and drops of data structures, such as long lists, are
// recursive.
const THREAD_STACK_SIZE: usize = 64 << 20;

#[cfg(not(test))]
#[link(name = "main")]
unsafe extern "C" {
    fn _pen_main(
        stack: *mut ffi::cps::Stack,
        continuation: extern "C" fn(*mut ffi::cps::Stack, ffi::None),
        argument_area: ffi::cps::ArgumentArea,
    );
}

#[cfg(test)]
unsafe extern "C" fn _pen_main(
    _: *mut ffi::cps::Stack,
    _: extern "C" fn(*mut ffi::cps::Stack, ffi::None),
    _: ffi::cps::ArgumentArea,
) {
}

fn main() {
    if cfg!(target_family = "wasm") {
        run();
    } else {
        // The operating system decides a stack size of the initial thread.
        thread::Builder::new()
            .name("main".into())
            .stack_size(THREAD_STACK_SIZE)
            .spawn(run)
            .unwrap()
            .join()
            .unwrap_or_else(|error| resume_unwind(error));
    }
}

fn run() {
    let mut stack = ffi::cps::Stack::new(INITIAL_STACK_CAPACITY);

    unsafe { _pen_main(&mut stack, do_nothing, Default::default()) };
}

extern "C" fn do_nothing(_: *mut ffi::cps::Stack, _: ffi::None) {}
