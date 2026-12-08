use std::io;

fn main() {
    loop {
        println!("1.Add a task");
        println!("2.View All Tasks");
        println!("3.Mark Tasks as Completed");
        println!("4.Delete a task");
        println!("5.Exit");

        println!("Enter your choice : ");

        let mut a: String = String::new();
        io::stdin().read_line(&mut a).expect("Failed to read line");
        let b: i32 = a.trim().parse::<i32>().expect("failed to parse");

        match b {
            1 => {
                println!("Adding a task");
                println!("Continuing to next Process");
                println!("");
            }
            2 => {
                println!("Viewing all tasks");
                println!("Continuing to next Process");
                println!("");
            }
            3 => {
                println!("Marking as Completed");
                println!("Continuing to next Process");
                println!("");
            }
            4 => {
                println!("Deleting a task");
                println!("Continuing to next Process");
                println!("");
            }
            5 => {
                println!("Exiting");
                println!("");
                break;
            }
            _ => {
                println!("Enter a correct option");
                println!("");
            }
        }
    }
}
