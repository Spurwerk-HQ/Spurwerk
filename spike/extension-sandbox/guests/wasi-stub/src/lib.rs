// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Answers the six preview1 calls that Monty's component makes, without a `wasi:` import: no
//! environment, a clock that stands still, fixed random bytes, and no output.

#![no_std]
#![expect(unsafe_code, reason = "the preview1 interface passes raw addresses of the guest's memory")]

const SUCCESS: i32 = 0;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    core::arch::wasm32::unreachable()
}

#[unsafe(no_mangle)]
extern "C" fn random_get(buffer: *mut u8, length: usize) -> i32 {
    for index in 0..length {
        // SAFETY: the caller passes a buffer of `length` bytes.
        unsafe { buffer.add(index).write_volatile((index as u8).wrapping_mul(167).wrapping_add(13)) };
    }
    SUCCESS
}

#[unsafe(no_mangle)]
extern "C" fn environ_sizes_get(count: *mut u32, size: *mut u32) -> i32 {
    // SAFETY: the caller passes two valid addresses.
    unsafe {
        count.write(0);
        size.write(0);
    }
    SUCCESS
}

#[unsafe(no_mangle)]
extern "C" fn environ_get(_: *mut u32, _: *mut u8) -> i32 {
    SUCCESS
}

#[unsafe(no_mangle)]
extern "C" fn clock_time_get(_: i32, _: i64, time: *mut u64) -> i32 {
    // SAFETY: the caller passes a valid address.
    unsafe { time.write(0) };
    SUCCESS
}

#[unsafe(no_mangle)]
extern "C" fn fd_write(_: i32, vectors: *const [usize; 2], count: usize, written: *mut usize) -> i32 {
    let mut total = 0;
    for index in 0..count {
        // SAFETY: the caller passes `count` pairs of address and length.
        total += unsafe { vectors.add(index).read()[1] };
    }
    // SAFETY: the caller passes a valid address.
    unsafe { written.write(total) };
    SUCCESS
}

#[unsafe(no_mangle)]
extern "C" fn proc_exit(_: i32) -> ! {
    core::arch::wasm32::unreachable()
}
