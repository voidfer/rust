use std::io;

use crate::{
    config::Config,
    formatter,
    storage::Storage,
    workers,
};

pub fn run(_config: Config) {
    let mut storage = Storage::new();

    loop {
        println!();
        println!("===== SCHOOL SYSTEM =====");
        println!("1. Add Student");
        println!("2. View Students");
        println!("3. Average Marks");
        println!("4. Exit");

        let mut choice = String::new();

        io::stdin().read_line(&mut choice).expect("Failed to read input");

        match choice.trim() {
            "1" => {
                let mut name = String::new();
                let mut marks = String::new();

                println!("Student Name:");
                io::stdin().read_line(&mut name).unwrap();

                println!("Marks:");
                io::stdin().read_line(&mut marks).unwrap();

                let marks: u32 = marks.trim().parse().unwrap_or(0);

                let student = workers::create_student(name.trim().to_string(), marks);

                storage.add_student(student);
            }

            "2" => {
                formatter::print_students(storage.students());
            }

            "3" => {
                let avg = workers::average(storage.students());

                formatter::print_average(avg);
            }

            "4" => break,

            _ => println!("Invalid choice"),
        }
    }
}
