use std::io;
fn main() {
    println!("Find n-th fibonacci number");

    println!("N: ");

    let mut n = String::new();
    io::stdin().read_line(&mut n).expect("Failed to read line");

    let n: i32 = n.trim().parse().expect("Need to input an integer for N");

    // Generating fibonacci numbers
    // Fib(n) = Fib(n-1) + Fib(n-2)
    let mut res: Vec<i32> = vec![0, 1];
    for i in 2..=n {
        let left = res[(i - 1) as usize];
        let right = res[(i - 2) as usize];
        res.push(left + right);
    }

    match res.get(n as usize) {
        Some(num) => println!("The {n}-th Fibonacci number is {num}"),
        None => panic!("Invalid index"),
    }
}
