pub fn echo(args: &[&str]) {
    for (i, a) in args.iter().enumerate() {
        if i > 0 {
            print!(" ");
        }
        print!("{}", a)
    }
    println!();
}
