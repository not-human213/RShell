enum Token {
    Word(String),
    Pipe,
}

pub fn tokenize(string: &str) 
{
    let mut tokens: Vec<Token> = Vec::new();
    for s in string.split_whitespace() {
        if s == "|"{
            tokens.push(Token::Pipe);
        }
        else{
            tokens.push(Token::Word(s.to_string()));
        }
    };

    for token in tokens {
        match token {
            Token::Word(s) => println!("Word: {}", s),
            Token::Pipe => println!("Pipe"),
        }
    }

}