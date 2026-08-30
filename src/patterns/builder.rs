use std::fmt;

#[derive(Debug)]
enum BurgerComponent {
    BottomBun,
    Patty,
    Tomato,
    Cheese,
    Lettuce,
    TopBun,
}

impl BurgerComponent {
    fn art(&self) -> &'static str {
        match self {
            BurgerComponent::TopBun => "  .-~~~~~~~-.\n / o   o   o \\",
            BurgerComponent::Lettuce => r"|\/\/\/\/\/\/\|",
            BurgerComponent::Cheese => "|=============|",
            BurgerComponent::Tomato => "(-------------)",
            BurgerComponent::Patty => "|#############|",
            BurgerComponent::BottomBun => r" \___________/",
        }
    }
}

// The builder accumulates parts; `build` consumes it and yields the product.
struct BurgerBuilder {
    components: Vec<BurgerComponent>,
}

struct Burger {
    components: Vec<BurgerComponent>,
}

impl BurgerBuilder {
    // Every burger starts with a bottom bun...
    fn new() -> BurgerBuilder {
        BurgerBuilder {
            components: vec![BurgerComponent::BottomBun],
        }
    }

    fn add(mut self, component: BurgerComponent) -> BurgerBuilder {
        self.components.push(component);
        self
    }

    // ...and ends with a top bun: the builder guarantees the invariant.
    fn build(mut self) -> Burger {
        self.components.push(BurgerComponent::TopBun);
        Burger {
            components: self.components,
        }
    }
}

impl fmt::Display for Burger {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Components stack bottom-up; draw them top-down.
        for component in self.components.iter().rev() {
            writeln!(f, "{}", component.art())?;
        }
        Ok(())
    }
}

// Example usage
pub fn run() {
    let burger = BurgerBuilder::new()
        .add(BurgerComponent::Patty)
        .add(BurgerComponent::Tomato)
        .add(BurgerComponent::Cheese)
        .add(BurgerComponent::Lettuce)
        .build();

    println!(
        "Burger built: {:?}",
        burger.components.iter().rev().collect::<Vec<_>>()
    );
    print!("{burger}");

    // The product is final:
    // burger.add(BurgerComponent::Cheese); // error: no method `add` on `Burger`
}
