# liburing system library bindings for the rivio runtime

This crate provides Rust FFI bindings to the `liburing` system library. It is designed to facilitate the use of `io_uring` within the `rivio` runtime.

## Overview

The crate generates bindings from `wrapper.h` using `bindgen` and links against `liburing-ffi.a` statically. It provides access to the core `io_uring` functions, types, and submission/completion queue entries.

## Build Instructions

Ensure the `liburing` submodule is initialized before building:

```bash
git submodule update --init --recursive
cargo build
```
