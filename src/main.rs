use std::io;
use std::str::FromStr;

fn main() {
    println!("\n\n**********Student Result Processing System**********\n");
    loop {
        println!("1. Add new Student");
        println!("2. Exit");

        let mut choice = String::new();
        io::stdin()
            .read_line(&mut choice)
            .expect("Could not read input");
        let choice: u32 = match choice.trim().parse() {
            Ok(value) => value,
            Err(_) => {
                println!("Choice must be either 1 or 2\n");
                continue;
            }
        };

        match choice {
            1 => run(),
            2 => break,
            _ => println!("Choice must be either 1 or 2\n"),
        }
    }
}

fn calculate_total(total: i32, score: i32) -> i32 {
    total + score
}

fn calculate_average(total: i32, subjects: i32) -> f32 {
    total as f32 / subjects as f32
}

fn determine_grade(average: f32) -> String {
    if average >= 80.0 {
        "Excellent".to_string()
    } else if average >= 70.0 {
        "Very Good".to_string()
    } else if average >= 60.0 {
        "Good".to_string()
    } else if average >= 50.0 {
        "Pass".to_string()
    } else {
        "Fail".to_string()
    }
}

fn display_report(
    name: &str,
    age: u8,
    subjects: u8,
    total_score: i32,
    average: f32,
    grade: &str,
    passed_subjects: i32,
    highest_score: i32,
) {
    println!("\n\n----------Student Report----------\n");
    println!(
        "
        Name: {}
        Age: {}
        Subjects: {}
        Passed Subjects: {}
        Highest Score: {}
        Total Score: {}
        Average: {:.2}
        Grade: {}
    ",
        name.trim(),
        age,
        subjects,
        passed_subjects,
        highest_score,
        total_score,
        average,
        grade,
    );
    println!("\n---------------------------------------\n")
}

fn read_line(prompt: &str) -> String {
    println!("{prompt}");
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Could not read input");
    input.trim().to_string()
}

fn read_number<T: FromStr>(prompt: &str) -> T {
    loop {
        let input = read_line(prompt);
        match input.parse() {
            Ok(value) => return value,
            Err(_) => println!("Invalid number, please try again"),
        }
    }
}

fn run() {
    let student_name = read_line("Please input Student name:");

    let student_age: u8 = loop {
        let age = read_number::<u8>("Please input your age:");
        if age > 0 {
            break age;
        }
        println!("Age must be greater than 0");
    };

    let student_subject_count: u8 = loop {
        let count = read_number::<u8>("Please input your number of subjects:");
        if count > 0 {
            break count;
        }
        println!("Subject count cannot be less than 1");
    };

    let mut total_score = 0;
    let mut passed_subjects: i32 = 0;
    let mut highest_score: i32 = 0;

    for i in 1..=student_subject_count {
        let score_int: i32 = loop {
            let value = read_number::<i32>(&format!("Input score number {i}"));
            if (0..=100).contains(&value) {
                break value;
            }
            println!("Score must be between 0 and 100");
        };

        if score_int >= 50 {
            passed_subjects += 1;
        }
        if score_int > highest_score {
            highest_score = score_int;
        }
        total_score = calculate_total(total_score, score_int);
    }
    println!("Total score: {}", total_score);

    let student_avg = calculate_average(total_score, student_subject_count as i32);
    let student_grade = determine_grade(student_avg);

    display_report(
        &student_name,
        student_age,
        student_subject_count,
        total_score,
        student_avg,
        &student_grade,
        passed_subjects,
        highest_score,
    )
}
