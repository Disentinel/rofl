use my_lib::shelf::Jar;
fn weigh_twice(j: &Jar) -> i64 {
    j.weigh() * 2
}
fn main() {
    println!("{}", weigh_twice(&my_lib::fill()));
}
