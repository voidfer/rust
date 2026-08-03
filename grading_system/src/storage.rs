use crate::models::Student;

pub struct Storage {
    pub students: Vec<Student>,
}

impl Storage {
    pub fn new() -> Self {
        Self { 
            students: Vec::new(),
        }
    } 

    pub fn add_student(&mut self, student: Student) {
        self.students.push(student);
    }

    pub fn students(&self) -> &Vec<Student>{
        &self.students 
    }
}
