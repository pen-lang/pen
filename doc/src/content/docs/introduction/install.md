---
title: Install
---

## Building from source

On Linux, macOS and [WSL](https://docs.microsoft.com/en-us/windows/wsl/about), you can build Pen from source.

1. Install the following software using a package manager of your choice (e.g. `apt` for Ubuntu and [Homebrew](https://brew.sh/) for macOS.)

   - [Rust](https://www.rust-lang.org/)
   - [LLVM 23](https://llvm.org/). Make sure that its commands, such as `llc`, are in your `PATH`. On Debian and Ubuntu, add [the LLVM repository](https://apt.llvm.org/) and install `g++`, `libpolly-23-dev`, `libzstd-dev`, `llvm-23-dev`, and `zlib1g-dev`.
   - [Git](https://git-scm.com/)

1. Clone the Git repository.

   ```sh
   git clone https://github.com/pen-lang/pen
   ```

1. Run a `cargo` command in the repository's directory.

   ```sh
   cargo install --path cmd/pen
   ```

1. Set a `PEN_ROOT` environment variable to the directory.

   ```sh
   export PEN_ROOT=<directory>
   ```

Now, you should be able to run a `pen` command in your shell.

```sh
pen --version
```
