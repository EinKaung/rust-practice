// #![allow(unused)]
fn main() {
    let optional = None;
    check_optional(optional);
    
    let optional = Some(Box::new(9000));
    check_optional(optional);

    let string_optional = Some("Hello, world!");
    check_string_optional(string_optional);
    
    fn check_optional(optional: Option<Box<i32>>) {
        match optional {
            Some(p) => println!("has value: {p}"),
            None => println!("has no value"),
        }
    }

    fn check_string_optional(str_optional: Option<&str>) {
        match str_optional {
            Some(p) => println!("has string value: \"{p}\""),
            None => println!("has no string value!!!"),
        }
    }
}
