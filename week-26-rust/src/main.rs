use borsh::{BorshDeserialize , BorshSerialize};

#[derive(BorshSerialize , BorshDeserialize , Debug)]

struct User{
    username : String, 
    password : String
}


fn main(){
    let u = User{
        username : String::from("hellow"),
        password : String::from("world")
    };

    let mut v : Vec<u8> = Vec::new();
    let res = u.serialize(&mut v);
    let res2 = User::try_from_slice(&v);
    match res {
        Ok(_) => println!("{:?}",v),
        Err(_) => println!("Failure")
    }
    match res2{ 
        Ok(_) => println!("{:?}",res2.unwrap().username),
        Err(_) => println!("Failure")
    }
}

    // let str = r#"{"username" : "hellow" , "password":"world2"}"#;
    // let deserialized_json:Result<User , serde_json::Error> = serde_json::from_str(str);
    // match deserialized_json {
    //     Ok(user) =>println!("{:?}" , user),
    //     Err(_)=>println!("Errror")
    // }
 // let serialized_string = serde_json::to_string(&u);
    // match serialized_string {
    //     Ok(str) => println!("{}" , str),
    //     Err(_) => print!("Error")
    // }

