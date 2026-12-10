use std::env;

mod day1_input;
mod day2_input;
mod day3_input;

macro_rules! modules {
    ($($name:ident),* $(,)?) => {
        $(mod $name;)*

        fn dispatch(name: &str) -> Option<fn()> {
            match name {
                $(stringify!($name) => Some($name::run),)*
                _ => None,
            }
        }
    };
}

modules!(day1, day2, day3);

fn main() {
    let mut files: Vec<_> = env::args().collect();
    files.remove(0);

    for file in files {
        match dispatch(&file) {
            Some(run) => run(),
            None => eprintln!("unknown module: {file}"),
        }
    }
}
