trait Toy {
    fn describe(&self);
}

struct Robot;
struct Car;

impl Toy for Robot {
    fn describe(&self) {
        println!("This is a Robot");
    }
}

impl Toy for Car {
    fn describe(&self) {
        println!("This is a Car");
    }
}

enum ToyType {
    Robot,
    Car,
}

// Callers name a variant and get an abstract `dyn Toy`; only the factory
// knows the concrete types.
struct Factory;

impl Factory {
    fn build_toy(toy_type: ToyType) -> Box<dyn Toy> {
        match toy_type {
            ToyType::Robot => Box::new(Robot),
            ToyType::Car => Box::new(Car),
        }
    }
}

// Example usage
pub fn run() {
    // Boxed trait objects share one type, so different toys fit in one array.
    let toys = [ToyType::Robot, ToyType::Car].map(Factory::build_toy);

    for toy in &toys {
        toy.describe();
    }
}
