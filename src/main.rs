use std::io;

#[derive(Debug)]
enum TempKind {
    C(f32),
    F(f32),
}

#[derive(Debug)]
struct Temperature {
    temp: TempKind,
}

impl Temperature {
    fn new(temperature: &String) -> Self {
        let temp = temperature.trim().to_uppercase();
        let last = temp.chars().last();
        let len = temp.len();

        match last {
            Some(char) => {
                let temp: f32 = temp[..len - 1].parse().expect("Invalid float");
                if char == 'C' {
                    Self {
                        temp: TempKind::C(temp),
                    }
                } else if char == 'F' {
                    Self {
                        temp: TempKind::F(temp),
                    }
                } else {
                    panic!("Invalid temperature symbol!")
                }
            }
            None => panic!("Invalid temperature symbol!"),
        }
    }
}

fn main() {
    let mut temp = String::new();

    println!("Print your temperature using C/F. Ex. 120F");
    io::stdin()
        .read_line(&mut temp)
        .expect("Error reading line");

    let temp = temp.trim().to_uppercase();

    let tkind = Temperature::new(&temp);

    match tkind.temp {
        TempKind::C(val) => println!("Result: {:.2}F", (val * 1.8) + 32.0),
        TempKind::F(val) => println!("Result: {:.2}C", (val - 32.0) / 1.8),
    }
}
