use rand::RngExt;
use rand::distr::Alphanumeric;
use std::io;
fn main() {
    let default = User {
        cash: 12,
        age: 12,
        name: "bit".to_string(),
        depressionphase: 0,
    };
    println!("Program begin");
    println!("give me a quantity of people please for generation ");
    let mut finput = String::new();
    io::stdin()
        .read_line(&mut finput)
        .expect("something failed while input");
    let kinput: usize = finput
        .trim()
        .parse()
        .expect("something failed while trimming/parsing input");

    //default size : let mut personas: [User; 100] =std::array::from_fn(|_| default.clone());
    let mut personas = vec![default.clone(); kinput];
    for User in &mut personas {
        User.randgen();
        println!("{} User created, stats:", User.name);
        println!("User age: {}", User.age);
        println!("User cash: {}", User.cash);
    }

    while !personas.is_empty() {
        let mut r: usize = 0;
        while r < personas.len() {
            personas[r].randact();
            if personas[r].cash < 0 || personas[r].age > 101 || personas[r].depressionphase >= 101 {
                if personas[r].cash < 0 {
                    println!("User {} has died due poverty!", personas[r].name);
                }
                if personas[r].age > 101 {
                    println!("User {} was too old", personas[r].name);
                }
                if personas[r].depressionphase >= 101 {
                    println!("User {} has commited suicide", personas[r].name);
                }
                personas.swap_remove(r);
            } else {
                r += 1;
            }
        }
    }

    println!("end");
}

#[derive(Clone)]
struct User {
    cash: i32,
    age: i32,
    depressionphase: i32,
    name: String,
}
impl User {
    fn randgen(&mut self) {
        let mut seed = rand::rng();
        let mut usrname: [char; 12] = ['a'; 12];
        let mut names = String::new();

        for mut user in usrname {
            user = seed.sample(Alphanumeric) as char;
            names.push(user);
        }
        self.name = names;
        self.cash = rand::rng().random_range(37473..=1355252);
        self.age = rand::rng().random_range(14..=55);
    }

    fn randact(&mut self) {
        let lifeluck: i32 = rand::rng().random_range(1..=4);
        match lifeluck {
            1 => self.gainance(),
            2 => self.loss(),
            3 => self.depression(),
            4 => self.moreyears(),
            _ => println!("this shouldn't be here"),
        }
    }
    fn gainance(&mut self) {
        let gain: i32 = rand::rng().random_range(150..=12334);
        self.cash += gain;

        println!("User {} has gained {} cash!", self.name, gain);
    }
    fn loss(&mut self) {
        let losspercentage: i32 = rand::rng().random_range(1..=150);
        let loss: i32 = (self.cash * losspercentage) / 100;
        self.cash -= loss;
        println!("User{} has lost {} cash!", self.name, loss);
    }
    fn depression(&mut self) {
        let depressivestates: i32 = rand::rng().random_range(1..=4);
        self.depressionphase += match depressivestates {
            1 => {
                println!("someone has died in the family of {}", self.name);
                55
            }
            2 => {
                println!("{} Has entered in prison!", self.name);
                30
            }
            3 => {
                println!("{} mother hates him!", self.name);
                20
            }
            4 => {
                println!("{} discovered that has children!", self.name);
                45
            }
            _ => {
                println!("this shouldn't be here");
                0
            }
        }
    }
    fn moreyears(&mut self) {
        self.age += 20;
        println!("It's {} birthday number {} !", self.name, self.age);
    }
}
