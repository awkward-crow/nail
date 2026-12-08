use std::num::ParseIntError;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== ok() — Result → Option (drops the error) ===");

    let good: Result<i32, &str> = Ok(42);
    let bad: Result<i32, &str> = Err("something went wrong");

    println!("Ok(42).ok()          = {:?}", good.ok()); // Some(42)
    println!("Err(...).ok()        = {:?}", bad.ok());  // None — error silently discarded

    // Use .ok() when you genuinely don't care about the error value.
    // Use .map_err() or ? when you want to propagate it.

    println!("\n=== ok_or() / ok_or_else() — Option → Result ===");

    let some: Option<i32> = Some(10);
    let none: Option<i32> = None;

    println!("Some(10).ok_or(\"missing\") = {:?}", some.ok_or("missing")); // Ok(10)
    println!("None.ok_or(\"missing\")    = {:?}", none.ok_or("missing")); // Err("missing")

    // ok_or_else is lazy — use it when constructing the error is expensive
    let none2: Option<i32> = None;
    let result = none2.ok_or_else(|| format!("no value at {}", std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH).unwrap().as_secs()));
    println!("ok_or_else:             = Err(...) is_err={}", result.is_err());

    println!("\n=== transpose() — Option<Result> ↔ Result<Option> ===");

    // A common situation: you have an Option<&str> and want to parse it.
    // map(|s| s.parse()) gives Option<Result<i32, E>>.
    // transpose() flips it to Result<Option<i32>, E> — easier to use with ?.

    let inputs: Vec<Option<&str>> = vec![Some("42"), None, Some("bad"), Some("7")];
    for input in &inputs {
        let parsed: Option<Result<i32, ParseIntError>> = input.map(|s| s.parse());
        let flipped: Result<Option<i32>, ParseIntError> = parsed.transpose();
        println!("  {:?} → transpose → {:?}", input, flipped);
    }

    println!("\n=== ? Operator ===");

    // ? on a Result: if Ok, unwraps the value; if Err, returns early with the error.
    // ? on an Option: if Some, unwraps; if None, returns early with None.
    // The enclosing function's return type must be compatible.

    println!("parse_and_double(\"21\")  = {:?}", parse_and_double("21"));
    println!("parse_and_double(\"abc\") = {:?}", parse_and_double("abc"));
    println!("parse_and_double(\"-5\")  = {:?}", parse_and_double("-5"));

    println!("first_char(\"\")          = {:?}", first_char(""));
    println!("first_char(\"hello\")     = {:?}", first_char("hello"));

    println!("\n=== Common Combinators ===");

    let maybe: Option<i32> = Some(5);
    println!("map:       {:?}", maybe.map(|x| x * 2));
    // and_then: the closure itself returns an Option (checked_div is None for x == 0)
    println!("and_then:  {:?}", maybe.and_then(|x| 10i32.checked_div(x)));

    // clippy flags unwrapping values it can see are None/Err; here that is the point
    #[allow(clippy::unnecessary_literal_unwrap, clippy::unnecessary_lazy_evaluations)]
    {
        println!("unwrap_or: {}", none.unwrap_or(99));
        println!("unwrap_or_else: {}", none.unwrap_or_else(|| 42));

        let res: Result<i32, &str> = Err("oops");
        println!("map_err:   {:?}", res.map_err(|e| format!("wrapped: {e}")));
        println!("unwrap_or: {}", res.unwrap_or(0));
    }

    Ok(())
}

fn parse_and_double(s: &str) -> Result<i32, ParseIntError> {
    let n: i32 = s.parse()?; // ? returns Err early if parse fails
    Ok(n * 2)
}

fn first_char(s: &str) -> Option<char> {
    let c = s.chars().next()?; // ? returns None early if iterator is empty
    Some(c)
}
