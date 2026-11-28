// Input for Charon/Aeneas: the shared implementations without Axum/Tokio.
include!("../search.rs");

fn main() {
    let arr = [1, 3, 5, 7, 9];
    for needle in [5, 10, 4, 0] {
        println!("needle {needle:>2}: correct = {:?}", binary_search(&arr, needle));
        // Run the buggy version on a thread so a hang can be detected.
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || tx.send(binary_search_buggy(&arr, needle)));
        match rx.recv_timeout(std::time::Duration::from_millis(500)) {
            Ok(r) => println!("           buggy   = {r:?}"),
            Err(_) => println!("           buggy   = HANGS (no answer after 500ms)"),
        }
    }
    std::process::exit(0); // kill any spinning buggy threads
}
