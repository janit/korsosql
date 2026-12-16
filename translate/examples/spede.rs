use std::io::Read;

fn main() {
    let mut source = String::new();
    std::io::stdin()
        .read_to_string(&mut source)
        .expect("read stdin");
    match korsosql_translate::run_spedescript(&source) {
        Ok(run) => {
            print!("{}", run.output);
            std::process::exit(run.exit_code);
        }
        Err(error) => {
            eprintln!("rivi {}: {}", error.line, error.message);
            std::process::exit(2);
        }
    }
}
