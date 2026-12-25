mod debug;
mod heap;
mod unreachable;
mod utilities;

const INITIAL_STACK_CAPACITY: usize = 256;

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
    let mut stack = ffi::cps::Stack::new(INITIAL_STACK_CAPACITY);

    unsafe { _pen_main(&mut stack, do_nothing, Default::default()) };
}

extern "C" fn do_nothing(_: *mut ffi::cps::Stack, _: ffi::None) {}
