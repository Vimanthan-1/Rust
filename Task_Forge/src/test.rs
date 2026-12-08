fn test_ownership(var1: String,var2 :String){
    println!("{} is first",var1);
    println!("{} is second",var2);
}

fn main(){
    println!("Hello, world!");
    let va: String  =String::from("Hello");
    //let ba=va.clone();
    let va2:String = String::from("Test");
    //let ca=va2.clone();
    test_ownership( va,va2);  
    
    println!("{} is one and {}",va,va2);
}