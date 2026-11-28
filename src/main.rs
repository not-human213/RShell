use std::io;
use std::env;
mod tokenizer;


fn main() {
    
    
    loop
    {
        let mut inputstr = String::new();
        io::stdin().read_line(&mut inputstr).expect("Failed to read line");
        if inputstr.trim() == "exit" {
            break;
        }
        
        tokenizer::tokenize(&inputstr);


        
    }


}
