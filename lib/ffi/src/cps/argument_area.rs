#[cfg(target_arch = "x86_64")]
const WORD_COUNT: usize = 3;
#[cfg(not(target_arch = "x86_64"))]
const WORD_COUNT: usize = 0;

// Stack space to pass as the last argument on every call to Pen functions.
//
// On x86-64, Pen functions may overwrite the word above their return addresses
// on tail calls even with no argument on machine stacks. The C calling
// convention does not reserve the word. In its 64-bit System V variant, three
// words are always passed on machine stacks. The space is empty on the other
// platforms.
//
// Calls between Rust and Pen functions in either direction still corrupt
// machine stacks on x86-64 if their other arguments take more than one word
// there.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct ArgumentArea([usize; WORD_COUNT]);

#[cfg(all(test, target_arch = "x86_64"))]
mod tests {
    use crate::{
        Closure, call, call_function,
        cps::{AsyncStack, ContinuationFunction},
        future::{from_closure, from_function},
    };
    use core::arch::naked_asm;

    // Pen functions overwrite their argument areas on tail calls. These functions
    // return the original contents too because corruption of stack frames is not
    // always observable.
    #[unsafe(naked)]
    extern "C" fn overwrite_argument_area(
        _stack: &mut AsyncStack<usize>,
        _continue: ContinuationFunction<usize, usize>,
    ) {
        naked_asm!(
            "mov rax, rsi",
            "mov rsi, [rsp + 8]",
            "or rsi, [rsp + 16]",
            "or rsi, [rsp + 24]",
            "mov qword ptr [rsp + 8], -1",
            "jmp rax",
        )
    }

    #[unsafe(naked)]
    extern "C" fn overwrite_argument_area_in_continuation(
        _stack: &mut AsyncStack<usize>,
        _value: usize,
    ) {
        naked_asm!(
            "or rsi, [rsp + 8]",
            "or rsi, [rsp + 16]",
            "or rsi, [rsp + 24]",
            "mov qword ptr [rsp + 8], -1",
            "jmp {resolve}",
            resolve = sym resolve,
        )
    }

    #[unsafe(naked)]
    extern "C" fn overwrite_spilled_argument(
        _stack: &mut AsyncStack<usize>,
        _continue: ContinuationFunction<usize, usize>,
        _first: usize,
        _second: usize,
        _third: usize,
        _fourth: usize,
        _fifth: usize,
    ) {
        naked_asm!(
            "mov rax, rsi",
            "mov rsi, rdx",
            "shl rsi, 4",
            "add rsi, rcx",
            "shl rsi, 4",
            "add rsi, r8",
            "shl rsi, 4",
            "add rsi, r9",
            "shl rsi, 4",
            "add rsi, [rsp + 8]",
            "mov qword ptr [rsp + 8], -1",
            "jmp rax",
        )
    }

    extern "C" fn resolve(stack: &mut AsyncStack<usize>, value: usize) {
        stack.resolve(value);
    }

    extern "C" fn trampoline(
        stack: &mut AsyncStack<usize>,
        _continue: ContinuationFunction<usize, usize>,
    ) {
        stack
            .trampoline(overwrite_argument_area_in_continuation, 0)
            .unwrap();
    }

    #[tokio::test]
    async fn convert_function() {
        assert_eq!(from_function(overwrite_argument_area).await, 0);
    }

    #[tokio::test]
    async fn convert_closure() {
        assert_eq!(
            from_closure::<_, usize>(Closure::new(overwrite_argument_area as *const u8, ())).await,
            0
        );
    }

    #[tokio::test]
    async fn call_closure() {
        assert_eq!(
            call!(
                fn() -> usize,
                Closure::new(overwrite_argument_area as *const u8, ()),
            )
            .await,
            0
        );
    }

    #[tokio::test]
    async fn call_function() {
        assert_eq!(
            call_function!(fn() -> usize, overwrite_argument_area).await,
            0
        );
    }

    #[tokio::test]
    async fn call_function_with_spilled_argument() {
        assert_eq!(
            call_function!(
                fn(usize, usize, usize, usize, usize) -> usize,
                overwrite_spilled_argument,
                1,
                2,
                3,
                4,
                5,
            )
            .await,
            0x12345
        );
    }

    #[tokio::test]
    async fn trampoline_continuation() {
        assert_eq!(from_function(trampoline).await, 0);
    }
}
