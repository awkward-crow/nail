fn main() {
    println!("=== iter() vs into_iter() vs iter_mut() ===");

    let v = vec![1, 2, 3];

    // .iter() → yields &T. The vector is NOT consumed.
    print!(".iter()      yields &T: ");
    for x in v.iter() {
        print!("{x} "); // x: &i32
    }
    println!();
    println!("v still alive: {v:?}");

    // .iter_mut() → yields &mut T. Allows in-place mutation.
    let mut v2 = vec![1, 2, 3];
    for x in v2.iter_mut() {
        *x *= 10; // x: &mut i32
    }
    println!(".iter_mut()  mutated v2: {v2:?}");

    // .into_iter() → yields T (owned). Consumes the vector.
    let v3 = vec![10, 20, 30];
    print!(".into_iter() yields T:  ");
    for x in v3.into_iter() {
        print!("{x} "); // x: i32
    }
    println!();
    // COMPILE ERROR[E0382]: borrow of moved value: `v3` (moved by .into_iter())
    // (checked by tests/compile_fail/06_use_after_into_iter.rs)
    // println!("{v3:?}");

    // `for x in collection` is sugar for `for x in collection.into_iter()`.
    // On a Vec, this CONSUMES it. On &Vec, it yields &T (same as .iter()).
    let v4 = vec![1, 2, 3];
    for x in &v4 { // equivalent to v4.iter()
        print!("{x} ");
    }
    println!("  ← `for x in &v4` yields &T");
    println!("v4 still alive: {v4:?}");

    println!("\n=== Iterators Are Lazy ===");

    // Iterator adapters (map, filter, take, ...) do NO WORK until consumed.
    // "Consumed" means calling collect(), for_each(), sum(), count(), etc.

    println!("Building chain — nothing runs yet:");
    let chain = (0..5)
        .inspect(|x| println!("  before filter: {x}"))
        .filter(|x| x % 2 == 0)
        .inspect(|x| println!("  after filter:  {x}"))
        .map(|x| x * 100);

    println!("Calling collect() now:");
    let result: Vec<i32> = chain.collect();
    println!("result = {result:?}");

    println!("\n=== Footgun: Forgetting to Consume ===");

    // If you build an iterator chain but never consume it, nothing runs.
    //
    // Iterator adapters are #[must_use], so a bare unconsumed chain warns:
    //   (0..3).inspect(|x| println!("{x}"));
    //   warning: unused `Inspect` that must be used
    //     = note: iterators are lazy and do nothing unless consumed
    //
    // But binding it to an underscore name SILENCES that warning — and the
    // compiler's own help text suggests `let _ = ...`. Now the bug is silent:
    let _forgotten = (0..3).inspect(|x| println!("  THIS WON'T PRINT: {x}"));
    println!("(nothing printed above, and no warning — _forgotten was never consumed)");

    // Always consume with collect(), for_each(), sum(), any(), find(), etc.
    println!("Consuming with for_each:");
    // clippy would fold the print into for_each; inspect is kept to show it now runs
    #[allow(clippy::inspect_for_each)]
    (0..3).inspect(|x| print!("{x} ")).for_each(|_| {});
    println!();

    println!("\n=== Common Iterator Methods ===");

    let nums = [1, 2, 3, 4, 5];

    println!("sum:    {}", nums.iter().sum::<i32>());
    println!("max:    {:?}", nums.iter().max());
    println!("any>3:  {}", nums.iter().any(|&x| x > 3));
    println!("all>0:  {}", nums.iter().all(|&x| x > 0));
    println!("count:  {}", nums.iter().filter(|&&x| x % 2 == 0).count());

    // chain two iterators
    let a = [1, 2];
    let b = [3, 4];
    let chained: Vec<_> = a.iter().chain(b.iter()).collect();
    println!("chain:  {chained:?}");

    // zip
    let names = ["alice", "bob"];
    let scores = [99, 82];
    let paired: Vec<_> = names.iter().zip(scores.iter()).collect();
    println!("zip:    {paired:?}");

    // flat_map
    let words = ["hello world", "foo bar"];
    let all_words: Vec<_> = words.iter().flat_map(|s| s.split(' ')).collect();
    println!("flat_map: {all_words:?}");
}
