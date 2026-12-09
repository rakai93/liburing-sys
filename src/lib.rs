//! `rivio-liburing-sys` provides Rust FFI bindings to the `liburing` library.
//!
//! This crate is a `sys` crate and is intended to be used as a low-level interface.
//! It is designed specifically for the `rivio` runtime.
//!
//! # Examples
//!
//! ```rust
//! use rivio_liburing_sys::{
//!     io_uring, io_uring_cqe, io_uring_cqe_seen, io_uring_get_sqe, io_uring_prep_nop,
//!     io_uring_queue_exit, io_uring_queue_init, io_uring_submit, io_uring_wait_cqe,
//! };
//! use std::mem;
//!
//! fn main() {
//!     let queue_depth: u32 = 4;
//!
//!     unsafe {
//!         let mut ring = mem::zeroed::<io_uring>();
//!
//!         // Initialize the ring
//!         if io_uring_queue_init(queue_depth, &mut ring, 0) != 0 {
//!             panic!("Failed to initialize io_uring");
//!         }
//!
//!         // Get a submission queue entry
//!         let sqe = io_uring_get_sqe(&mut ring);
//!         if sqe.is_null() {
//!             panic!("Failed to get SQE");
//!         }
//!
//!         // Prepare a NOP operation
//!         io_uring_prep_nop(sqe);
//!
//!         // Submit the operation
//!         io_uring_submit(&mut ring);
//!
//!         // Wait for completion
//!         let mut cqe: *mut io_uring_cqe = std::ptr::null_mut();
//!         let res = io_uring_wait_cqe(&mut ring, &mut cqe);
//!
//!         if res == 0 && !cqe.is_null() {
//!             // Mark the completion queue entry as seen
//!             io_uring_cqe_seen(&mut ring, cqe);
//!         }
//!
//!         // Exit the ring
//!         io_uring_queue_exit(&mut ring);
//!     }
//! }
//! ```
#![allow(non_upper_case_globals, non_camel_case_types)]
#![allow(unsafe_op_in_unsafe_fn, clippy::missing_safety_doc)]

include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
