#![allow(non_upper_case_globals, non_camel_case_types)]
#![allow(unsafe_op_in_unsafe_fn, clippy::missing_safety_doc)]

include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn submit_smoke() {
        const QUEUE_DEPTH: u32 = 4;
        unsafe {
            let mut ring = std::mem::zeroed::<io_uring>();
            assert_eq!(io_uring_queue_init(QUEUE_DEPTH, &raw mut ring, 0), 0);

            let sqe = io_uring_get_sqe(&raw mut ring);
            assert!(!sqe.is_null());
            io_uring_prep_nop(sqe);
            io_uring_submit(&raw mut ring);

            let mut cqe: *mut io_uring_cqe = std::ptr::null_mut();
            let res = io_uring_wait_cqe(&raw mut ring, &raw mut cqe);
            assert!(res == 0 || res == -1);
            if res == 0 && !cqe.is_null() {
                io_uring_cqe_seen(&raw mut ring, cqe);
            }

            io_uring_queue_exit(&raw mut ring);
        }
    }
}
