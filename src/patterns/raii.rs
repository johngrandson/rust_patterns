// Resource Acquisition Is Initialization: owning a value means holding the
// resource, and dropping the value releases it — no manual cleanup calls.

use std::sync::Mutex;

pub fn run() {
    let chest = Mutex::new(0);

    {
        // Locking returns a guard; the lock is held as long as the guard lives.
        let mut treasure = chest.lock().unwrap();
        println!("Chest opened: {}", treasure);

        *treasure += 1;
        println!("Added 1 coin. Total: {}", treasure);
    } // guard dropped here — the lock is released; there is no `unlock()` to forget

    // This re-lock only works because the guard above is gone; if it were
    // still alive, this call would deadlock or panic.
    println!("Chest closed: {}", chest.lock().unwrap());
}
