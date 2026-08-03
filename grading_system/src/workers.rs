use crate::models::Student;

pub fn calculate_grade(marks: u32) -> char {
   match marks {
      90..=100 => 'A',
      80..=89  => 'B',
      70..=79  => 'C',
      60..=69  => 'D',
      _ => 'F',
   } 
}

pub fn create_student(name: String, marks: u32) -> Student {
   let grade = calculate_grade(marks); 

   Student { 
       name, 
       marks, 
       grade 
   }
}

pub fn average(students: &Vec<Student>) -> f32 {
   if students.is_empty() {
      return 0.0; 
   }

   let mut total = 0;

   for student in students {
      total += student.marks; 
   }

   total as f32 / students.len() as f32
}
