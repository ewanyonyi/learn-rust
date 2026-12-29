use std::mem::size_of_val;

fn main() {
    let s = String::from("hello");

    println!("Metadata size on stack: {} bytes", size_of_val(&s)); // 24
    println!("Stack address of metadata (&s): {:p}", &s);
    println!("Heap address of data (as_ptr):  {:p}", s.as_ptr());

    // 1. Inspect the 3 `usize` words stored in `s` on the stack (ptr, len, cap in unspecified order)
    let stack_ptr: *const usize = (&s as *const String).cast::<usize>();
    unsafe {
        let words: [usize; 3] = [*stack_ptr.add(0), *stack_ptr.add(1), *stack_ptr.add(2)];
        println!("\nRaw stack metadata words (hex): {words:#x?}");
    }

    // 2. Read the actual heap bytes using the raw pointer from `s.as_ptr()`
    let ptr: *const u8 = s.as_ptr();
    let len: usize = s.len();

    unsafe {
        println!("\nReading heap data byte-by-byte:");
        for i in 0..len {
            let byte = *ptr.add(i);
            println!(
                "  byte[{i}] at {:p} = {:3} ('{}')",
                ptr.add(i),
                byte,
                byte as char
            );
        }

        // Reconstruct a &[u8] slice and &str from the raw pointer + length
        let bytes = std::slice::from_raw_parts(ptr, len);
        let text = std::str::from_utf8(bytes).expect("valid UTF-8");
        println!("\nReconstructed &str from raw pointer: {text}");
    }
}