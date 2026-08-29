mod patterns;

fn main() {
    let demos: [(&str, fn()); 5] = [
        ("Builder", patterns::builder::run),
        ("Factory", patterns::factory::run),
        ("Newtype", patterns::new_type::run),
        ("RAII", patterns::raii::run),
        ("Typestate", patterns::typestate::run),
    ];

    for (name, run) in demos {
        println!("\n--- {name} ---");
        run();
    }
}
