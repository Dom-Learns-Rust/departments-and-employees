use std::io;
use std::collections::HashMap;

fn add_department(departments: &mut HashMap<String, Vec<String>>) {
    println!(">>> Enter the name of the department:");
    let mut department_name = String::new();
    io::stdin()
        .read_line(&mut department_name)
        .expect(">>> Failed to read line");
    let department_name = department_name.trim();
    if departments.contains_key(department_name) {
        println!(">>> Department already exists");
        println!("--------------------------------\n");
        return;
    } else {
        departments.insert(department_name.to_string(), Vec::new());
        println!(">>> Department added successfully");
    }
    println!("--------------------------------\n");
}

fn add_employee_to_department(departments: &mut HashMap<String, Vec<String>>) {
    // get employee name 
    println!(">>> Enter the name of the employee:");
    let mut employee_name = String::new();
    io::stdin()
        .read_line(&mut employee_name)
        .expect(">>> Failed to read line");
    let employee_name = employee_name.trim();

    // get department name
    println!(">>> Enter the name of the department you want to add {} to:", employee_name);
    let mut department_name = String::new();
    io::stdin()
        .read_line(&mut department_name)
        .expect(">>> Failed to read line");
    let department_name = department_name.trim();

    // check if department exists
    if !departments.contains_key(department_name) {
        println!(">>> Department does not exist");
        println!("--------------------------------\n");
        return;
    }

    // check if employee already exists in department
    if departments.get(department_name).unwrap().contains(&employee_name.to_string()) {
        println!(">>> Employee already exists in department");
        println!("--------------------------------\n");
        return;
    }

    // add employee to department
    departments.get_mut(department_name).unwrap().push(employee_name.to_string());
    println!(">>> Employee added to department successfully");
    println!("--------------------------------\n");
}

fn view_all_employees_in_department(departments: &mut HashMap<String, Vec<String>>) {
    // get department name
    println!(">>> Enter the name of the department you want to view the employees of:");
    let mut department_name = String::new();
    io::stdin()
        .read_line(&mut department_name)
        .expect(">>> Failed to read line");
    let department_name = department_name.trim();

    // check if department exists
    if !departments.contains_key(department_name) {
        println!(">>> Department does not exist");
        return;
    }

    // view all employees in department
    println!(">>> Employees in department {}:", department_name);
    let employees = departments.get(department_name).unwrap();
    let mut employees_sorted = employees.clone();
    employees_sorted.sort();
    for employee in employees_sorted.iter() {
        println!(">>>>>> {}", employee);
    }
    println!("--------------------------------\n");
}

fn view_all(departments: &mut HashMap<String, Vec<String>>) {
    println!(">>> All departments and employees:");
    for (department, employees) in departments.iter() {
        println!(">>> Department: {}", department);
        let mut employees_sorted = employees.clone();
        employees_sorted.sort();
        for employee in employees_sorted.iter() {
            println!(">>>>>> {}", employee);
        }
    }
    println!("--------------------------------\n");
}

fn main() {

    let mut departments: HashMap<String, Vec<String>> = HashMap::new();
    // give user a prompt to see if they want to add a department, 
    // add a employee to a department, 
    // view all employees in a department, view all departments and employees in alphabetical order 
    let mut loop_condition: bool = true;
    while loop_condition {
        println!(">>> What would you like to do?");
        println!(">>> 1. Add a department");
        println!(">>> 2. Add a employee to a department");
        println!(">>> 3. View all employees in a department");
        println!(">>> 4. View all departments and employees in alphabetical order");
        println!(">>> 5. Exit");
        let mut user_input = String::new();
        io::stdin()
            .read_line(&mut user_input)
            .expect(">>> Failed to read line");
        let user_input = user_input.trim();
        if user_input == "1" {
            println!(">>> You chose to add a department");
            add_department(&mut departments);
        }
        if user_input == "2" {
            println!(">>> You chose to add a employee to a department");
            add_employee_to_department(&mut departments);
        }
        if user_input == "3" {
            println!(">>> You chose to view all employees in a department");
            view_all_employees_in_department(&mut departments);
        }
        if user_input == "4" {
            println!(">>> You chose to view all departments and employees in alphabetical order");
            view_all(&mut departments);
        }
        if user_input == "5" {
            println!(">>> You chose to exit");
            loop_condition = false;
            println!("--------------------------------\n");
        }
    }

}