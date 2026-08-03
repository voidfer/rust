use crate::models::Student;

pub fn print_students(students: &Vec<Student>)  {
   println!();
   println!("===============================");

   for student in students {
      println!(
          "{} | {} | {}",
          student.name,
          student.marks,
          student.grade
      );
   }

   println!("===============================");
}

pub fn print_average(avg: f32) {
   println!("Average Marks: {:.2}", avg); 
}
