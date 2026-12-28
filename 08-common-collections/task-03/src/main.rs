// Using a hash map and vectors, create a text interface to allow a user to add employee names to a department in a company;
// for example, “Add Sally to Engineering” or “Add Amir to Sales.”
// Then, let the user retrieve a list of all people in a department or all people in the company by department, sorted alphabetically.

use std::{collections::HashMap, io};

fn main() {
    let mut departments: HashMap<String, Vec<String>> = HashMap::new();

    loop {
        let mut input = String::new();

        println!("Enter command or 'exit' for exit:");

        let bytes = io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");

        if bytes == 0 {
            return;
        }

        let command = input.trim();

        if command.to_lowercase() == "exit" {
            return;
        }

        let parts: Vec<&str> = input.split_whitespace().collect();

        match parts.as_slice() {
            ["Add", name, "to", department] => {
                departments
                    .entry(department.to_string())
                    .or_default()
                    .push(name.to_string());
            }
            ["List", department_name] => {
                let opt = departments.get(*department_name);
                match opt {
                    Some(department) => {
                        if department.is_empty() {
                            println!("No employees in {}", department_name);
                        } else {
                            print_department(&department_name.to_string(), department);
                        }
                    }

                    None => println!("Department {} does not exist", department_name),
                }
            }
            ["List"] => {
                for (department_name, department_employees) in &departments {
                    print_department(&department_name.to_string(), department_employees);
                }
            },
            _ => println!("Invalid command"),
        }

        println!("Received {}", command);
    }
}

fn print_department(name: &String, employees: &Vec<String>) {
    println!("Employees in {}:", name);
    for employee in employees {
        println!("- {}", employee);
    }
}
