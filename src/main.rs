mod models;

use recall_factory::{Config, find_and_pay, load_farmers};

use recall_factory::models::{AccountStatus,Farmer, Container, announce_item, notify, compare_brands, Best, Summary};


use std::{env, collections::HashMap, process};


fn main(){
    let mut factory_register = recall_factory::load_farmers("farmers.csv").unwrap_or_else(|e|{
                eprintln!("Problem opening the file, {}", e);
                process::exit(1);
    });


    
// * LETS BUILD A COMMAND LINE.
let args : Vec<String> = env::args().collect();

let config = Config::build(&args).unwrap_or_else(|err|{
    println!("Problem parsing aguments : {}", err);
    process::exit(1)
});

println!("Searching for {}", config.search_name);


if let Err(e) = find_and_pay(&config.search_name, & mut factory_register){
    println!("Search Error: {}", e);
    process::exit(1)
}

let government_subsidy = 50.0;

let calculate_bonus = |amount : f64|{
    government_subsidy + amount * 2.0
};

let bonus = calculate_bonus(100.00);
println!("Bonus {}", bonus);


println!("The factory has {} farmers", factory_register.len());

println!("Factory Audit Complete!")


}