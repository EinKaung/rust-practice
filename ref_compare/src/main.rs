// #![allow(unused)]

use std::ptr;

fn main() {
    
    let five = 5;
    let other_five = 5;

    let five_ref = &five;
    let same_five_ref = &five;
    let other_five_ref = &other_five;

    println!("Printing Values Using {{}}:");
    println!("five_ref value: {}", five_ref);
    println!("same_five_ref value: {}", same_five_ref);
    println!("other_five_ref value: {}", other_five_ref);

    println!("\nPrinting Addresses Using {{:p}}:");
    println!("five_ref address: {:p}", five_ref);
    println!("same_five_ref address: {:p}", same_five_ref);
    println!("other_five_ref address: {:p}", other_five_ref);

    println!("\nPrinting Value Comparisons:");
    println!("Does five_ref have the same value as same_five_ref: {}", five_ref == same_five_ref);
    println!("Does five_ref have the same value as other_five_ref: {}", five_ref == other_five_ref);

    println!("\nPrinting Address Comparisons:");
    println!("Does ptr::eq(five_ref, same_five_ref) have the same address: {}", ptr::eq(five_ref, same_five_ref));
    println!("Does ptr::eq(five_ref, other_five_ref) have the same address: {}", ptr::eq(five_ref, other_five_ref));
    
    assert!(five_ref == same_five_ref);
    assert!(five_ref == other_five_ref);
    
    assert!(ptr::eq(five_ref, same_five_ref));
    assert!(!ptr::eq(five_ref, other_five_ref));
}
