pub mod models;

use serde::Deserialize;

use models::{Farmer};

use std::{fs, env, error::Error, collections::HashMap, fs::File};

pub struct Config{
    pub search_name : String,
}

impl Config{
    pub fn build(args : &[String]) ->Result<Config, & 'static str>{
      if args.len() < 2 {
        return Err("Not enough Arguments")
      }else{
        let search_name = args[1].clone();

        Ok(Config{search_name})
      }
    }
}

pub fn find_and_pay(target : & str, registry : & mut HashMap<u32, Farmer>) -> Result<(), String>{
  let mut found = false;

  // for farmer in registry.values_mut(){
  //   if farmer.name.to_lowercase() == target.to_lowercase(){
  //     farmer.monthly_payment_processing();
  //     found = true;
  //   }
  // }

  // * Do The Above With the Iterators.
   registry.values_mut()
  .filter(|f|f.name.to_lowercase()==target.to_lowercase())
   .for_each(|f|{
     f.monthly_payment_processing();
     found = true;
   });
    


  if found {
    Ok(())
  }else{
    Err(format!("Farmer not found {}", target ))
  }
}


pub fn load_farmers(file_path : & str) -> Result<HashMap<u32, Farmer>, Box<dyn Error>>{
  let mut registry  = HashMap::new();

  // * Open the file
  let file = File::open(file_path)?;
// * Create the CSV reader.
let mut rdr =csv::Reader::from_reader(file);

// * Use an Iterator to loop through Rows.
// * Deserialize turns  each CSV row into a farmer struct automatically.

for result in rdr.deserialize(){
  let farmer : Farmer = result?;
  registry.insert(farmer.id, farmer);
}
Ok(registry)
}