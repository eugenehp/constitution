use constitution::*;

/// Prints every line of the Constitution and its amendments.
/// Each line is followed by an empty line so that the output is easier to read.
fn main() {
    // Iterating over `ARTICLES` yields a reference to each string slice.
    for line in ARTICLES.iter() {
        println!("{}\n", line);
    }

    // Iterating over `AMENDMENTS` yields a reference to each string slice.
    for line in AMENDMENTS.iter() {
        println!("{}\n", line);
    }
}
