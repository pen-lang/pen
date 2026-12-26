#[cfg(test)]
use std::sync::LazyLock;

#[cfg(test)]
pub static CONFIGURATION: LazyLock<Configuration> = LazyLock::new(|| Configuration {
    thread: true,
    yield_function_name: "mir_yield".into(),
});

#[derive(Clone, Debug)]
pub struct Configuration {
    pub thread: bool,
    pub yield_function_name: String,
}
