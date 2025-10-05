mod handle;
use std:: env;
use handle::handle_start;

fn main() {
    println!("Hello, world!");
    let mut args: Vec<String> = env::args().collect();
    args.remove(0);
    handle_start(args);
}
