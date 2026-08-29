// --- States ---

trait FileState {
    const NAME: &'static str;
}

struct Closed;

impl FileState for Closed {
    const NAME: &'static str = "Closed";
}

struct Open {
    file_descriptor: i32,
}

impl FileState for Open {
    const NAME: &'static str = "Open";
}

// --- File ---

// States are real fields so they can carry per-state data (`Open` owns the
// file_descriptor); use `PhantomData<State>` instead when states are pure markers.
struct File<State: FileState = Closed> {
    path: String,
    state: State,
}

// Available in every state.
impl<S: FileState> File<S> {
    fn describe(&self) {
        println!("{} is {}.", self.path, S::NAME);
    }
}

// Only while closed.
impl File {
    fn new(path: &str) -> File {
        File {
            path: path.to_string(),
            state: Closed,
        }
    }

    fn open(self) -> File<Open> {
        println!("Opening {}.", self.path);
        File {
            path: self.path,
            state: Open { file_descriptor: 3 },
        }
    }
}

// Only while open.
impl File<Open> {
    fn read(&self) {
        println!(
            "Reading from file_descriptor {}.",
            self.state.file_descriptor
        );
    }

    fn write(&self, content: &str) {
        println!(
            "Writing to file_descriptor {}: {}",
            self.state.file_descriptor, content
        );
    }

    fn close(self) -> File {
        println!("Closing file_descriptor {}.", self.state.file_descriptor);
        File {
            path: self.path,
            state: Closed,
        }
    }
}

// --- Example usage ---

pub fn run() {
    let closed_file = File::new("demo.txt");
    closed_file.describe();

    let open_file = closed_file.open();
    open_file.describe();
    open_file.read();
    open_file.write("Hello, world");

    let closed_again = open_file.close();
    closed_again.describe();

    // Invalid states don't compile:
    // open_file.read();    // error: use of moved value `open_file`
    // closed_again.read(); // error: no method `read` on `File<Closed>`
}
