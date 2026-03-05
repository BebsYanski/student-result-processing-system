use std::io;

fn main() {
    // Welcoming Salutation
    println!("\n\n**********Student Result Processing System**********\n");

    // Inputs
    let mut student_name: String = String::new();
    let mut student_age: String = String::new();
    let mut student_subject_count: String = String::new();

    // Receive inputs from user
    println!("Please input your name:");
    io::stdin()
        .read_line(&mut student_name)
        .expect("Could not read input");

    println!("Please input your age:");
    io::stdin()
        .read_line(&mut student_age)
        .expect("Could not read input");

    println!("Please input your number of subjects:");
    io::stdin()
        .read_line(&mut student_subject_count)
        .expect("Could not read input");

    // Parse and convert inputs
    let student_age: u32 = student_age.trim().parse().unwrap();
    let student_subject_count: u32 = student_subject_count.trim().parse().unwrap();

    // Validate inputs
}
