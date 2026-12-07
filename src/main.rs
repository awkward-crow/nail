fn main() {
    println!("Run examples with: cargo run --example <name>");
    println!();
    println!("  01_ownership      — move semantics, partial moves");
    println!("  02_borrowing      — &mut exclusivity, drop order");
    println!("  03_lifetimes      — 'static as bound vs duration");
    println!("  04_closures       — capture mode, Fn/FnMut/FnOnce");
    println!("  05_integers       — overflow, as truncation, usize");
    println!("  06_iterators      — iter variants, lazy evaluation");
    println!("  07_option_result  — ok(), ok_or(), transpose(), ?");
    println!("  08_traits         — dyn Trait sizing, dyn compatibility");
    println!("  09_strings        — &str vs String, UTF-8 indexing");
    println!("  10_async          — lazy futures, Send bounds");
    println!("  11_misc           — shadowing, derive, impl vs dyn");
}
