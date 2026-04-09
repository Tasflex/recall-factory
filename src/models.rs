use serde::Deserialize;

#[derive(Debug)]
pub enum AccountStatus{
    Active,
    Frozen(String),
    Closed(),
}
#[derive(Debug, Deserialize)]
pub struct Farmer{
  #[serde(rename ="farmer_id")]
  pub id : u32,
   pub name : String,
   pub  balance : f64,
   pub tea_weight : f64,
   pub  loan_debt : f64,
   pub  fertilizer_debt : f64,
   pub account_status : String,
   pub tea_grade : String,
   pub harvest_date : String,
   pub payment_status : String,
   pub region : String,
   pub containers_count : u32,
   pub membership_years : u32,

}

pub struct Container<T>{
   pub label : String,
   pub content : T,
}

pub trait Summary{
    fn summarize(&self) -> String{
        String::from("General Factory Asset")
    }
}

pub struct Best<'a>{
    pub name : String,
    pub brand : & 'a str,
}


impl Farmer{
pub fn new(name: String) -> Self {
    Self {
        id: 0, // Default ID
        name,
        balance: 0.0,
        tea_weight: 0.0,
        loan_debt: 0.0,
        fertilizer_debt: 0.0,
        account_status: String::from("Active"),
        tea_grade: String::from("Grade A"),
        harvest_date: String::from("N/A"),
        payment_status: String::from("Pending"),
        region: String::from("Unknown"),
        containers_count: 0,
        membership_years: 0,
    }
}


    pub fn monthly_payment_processing(&mut self){
        if  self.account_status == "Active"{
            let gross_payment = self.tea_weight * 25.00;
            let total_deductions = self.fertilizer_debt + self.loan_debt;
            let net_pay = gross_payment - total_deductions;

            self.balance += net_pay;

            // * Process Payments.
            println!("--Processing payments : {}--", self.name);
            println!("Total Deductions : {:.2} , (Loan debt : {:.2}, Fertilizer debt : {:.2})", total_deductions, self.loan_debt, self.fertilizer_debt);
            println!("Net pay : {:.2}", net_pay);

            // * Reset Monthly Stats.
            self.tea_weight = 0.0;
            self.loan_debt = 0.0;
            self.fertilizer_debt = 0.0;
              
        }else{
            println!("{}, account is missing", self.name)
        }
    }
}

impl<T> Container<T>{
    pub fn read_label(& self){
        println!("The Container has : {}", self.label)
    }
}

impl Container<f64>{
pub fn double_content(& mut self){
    self.content *= 2.0;
    println!("The content in the container was doubled to : {}", self.content);
}
}

pub fn announce_item<T : std::fmt::Display>(item : T){
    println!("We have announcement {}", item)
}


impl Summary for Farmer{
     fn summarize(&self) -> String{
        format!("Farmers name: {}, balance {}", self.name, self.balance)
    }
}

impl<T> Summary for Container<T>{
    fn summarize(&self) -> String{
        format!("The container has {} ", self.label )
    }
}

pub fn notify<T : Summary>(item : &T){
    println!("General log, {}", item.summarize());
}

impl<'a> Best<'a>{
    pub fn bag_name(& self){
        println!("The bag name is {}", self.name)
    }
}

pub fn compare_brands<'a>(brand1 : & 'a str, brand2: & 'a str) -> & 'a str{
    if brand1 > brand2 {brand1} else {brand2}
}