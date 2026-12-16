use std::io::Read;

use korsosql_translate::{translate, Step};

fn main() {
    let mut source = String::new();
    std::io::stdin()
        .read_to_string(&mut source)
        .expect("read stdin");
    let steps = translate(&source, None).expect("translate");
    let mut out = Vec::new();
    collect(&steps, &mut out);
    println!("{}", serde_json::to_string(&out).expect("json"));
}

fn collect(steps: &[Step], out: &mut Vec<String>) {
    for step in steps {
        match step {
            Step::Sql { statements, .. } => out.extend(statements.iter().cloned()),
            Step::Try { body, handler } => {
                collect(body, out);
                collect(handler, out);
            }
            Step::If {
                then, otherwise, ..
            } => {
                collect(then, out);
                collect(otherwise, out);
            }
            _ => {}
        }
    }
}
