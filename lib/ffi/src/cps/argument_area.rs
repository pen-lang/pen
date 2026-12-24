#[cfg(target_arch = "x86_64")]
const WORD_COUNT: usize = 3;
#[cfg(not(target_arch = "x86_64"))]
const WORD_COUNT: usize = 0;

/// Stack space reserved for functions compiled by the compiler.
///
/// The compiler guarantees tail call elimination. On x86-64, that lets its
/// functions overwrite at least one word above their return addresses even when
/// they take no argument on machine stacks. On the other hand, the C calling
/// convention does not reserve the space. So functions in Rust need to pass this
/// as the last argument when they call those functions. Otherwise, their stack
/// frames get corrupted.
///
/// The size is larger than two words so that it is always passed on machine
/// stacks but not in registers. It is empty and ignored on the other platforms.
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

    // Functions compiled by the compiler overwrite their argument areas on tail
    // calls. These functions return the original contents too because corruption
    // of stack frames is not always observable.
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
    async fn call_foreign_function() {
        assert_eq!(
            call_function!(fn() -> usize, overwrite_argument_area).await,
            0
        );
    }

    #[tokio::test]
    async fn trampoline_continuation() {
        assert_eq!(from_function(trampoline).await, 0);
    }
}
