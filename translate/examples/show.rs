use std::io::Read;

fn main() {
    let mut source = String::new();
    std::io::stdin()
        .read_to_string(&mut source)
        .expect("read stdin");
    match korsosql_translate::translate(&source, None) {
        Ok(steps) => {
            for step in steps {
                println!("{step:?}");
            }
        }
        Err(error) => println!("ERROR {error}"),
    }
}
