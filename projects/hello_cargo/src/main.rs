mod helloworld;

#[derive(Debug)]
struct Person<'a> {
    name: &'a str,
    age: u8
}

fn main() {
    let name = "Peter";
    let age = 27;
    let peter = Person { name, age };

    // Pretty print
    println!("{:#?}", peter);
}

impl fmt::Display for List {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let vec = &self.0; // Access the vector using tuple indexing.

        write!(f, "[")?; // Write the opening bracket "[".

        // Iterate over the vector's elements, keeping track of the index.
        for (count, v) in vec.iter().enumerate() {
            if count != 0 {
                write!(f, ", ")?; // Add a comma and space for elements after the first.
            }
            write!(f, "{}", v)?; // Write the current element.
        }

        write!(f, "]") // Write the closing bracket and return the result.
    }
}
