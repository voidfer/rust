pub struct Config {
    pub max_marks: u32,
}

impl Config {
   pub fn new() -> Self {
      Self { 
          max_marks: 100,
      } 
   } 
}
