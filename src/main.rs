#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    // Keywords
    Let,
    
    // Literals and Identifiers
    Identifier(String),
    Integer(i32),
    
    // Symbols
    Assign,
    Plus,
    Asterisk,
    
    EOF,
}

impl Token {
    pub fn precedence(&self) -> i32 {
        match self {
            Token::Plus => 10,
            Token::Asterisk => 20,
            _ => 0,
        }
    }
}

struct Lexer {
    chars: Vec<char>,
    position: usize,
    column: i32,
    row: i32,
}

impl Lexer {
    fn new(input: &str) -> Self {
        Self {
            chars: input.chars().collect(),
            position: 0,
            column: 1,
            row: 1,
        }
    }

    fn increment_position(&mut self, new_line: bool) {
        self.position += 1;
        if !new_line {
            self.column += 1;
        } else {
            self.column = 1;
            self.row += 1;
        }
    }

    fn read_number_token(&mut self) -> i32 {
        let mut s = String::new();
        while let Some(&c) = self.chars.get(self.position) {
            if !c.is_ascii_digit() { break; }
            s.push(c);
            self.increment_position(false);
        }
        s.parse().unwrap()
    }

    fn read_identifier_token(&mut self) -> String {
        let mut s = String::new();
        while let Some(&c) = self.chars.get(self.position) {
            if !c.is_alphanumeric() { break; }
            s.push(c);
            self.increment_position(false);
        }
        s
    }

    pub fn next_token(&mut self) -> Token {
        while let Some(&c) = self.chars.get(self.position) {
            if !c.is_whitespace() { break; }
            if c == '\n' {
                self.increment_position(true);
            } else {
                self.increment_position(false);
            }
        }
        if self.position >= self.chars.len() {return Token::EOF}

        let c = self.chars[self.position];
        match c {
            '+' => {
                self.increment_position(false);
                Token::Plus
            }
            '*' => {
                self.increment_position(false);
                Token::Asterisk
            }
            '=' => {
                self.increment_position(false);
                Token::Assign
            }
            '0'..='9' => {
                let val = self.read_number_token();
                Token::Integer(val)
            }
            'a'..='z' | 'A'..='Z' | '_' => {
                let val = self.read_identifier_token();
                // check if identifier is a keyword
                match val.as_str() {
                    "let" => Token::Let,
                    _ => Token::Identifier(val)
                }
            }
            _ => panic!("Unexpected character at <{}:{}>: {}", self.row, self. column, c)
        }
    }
}


// ---

#[derive(Debug, PartialEq, Clone)]
pub enum Expression {
    IntegerLiteral(i32),
    VariableReference(String),
    BinaryOp(Box<Expression>, Token, Box<Expression>),
}

#[derive(Debug, PartialEq, Clone)]
pub struct LetStatement {
    pub name: String,
    pub value: Expression,
}

#[derive(Debug, PartialEq, Clone)]
pub enum Statement {
    Let(LetStatement),
    EOF,
}

struct Parser {
    lexer: Lexer,
    cur_token: Token,
    peek_token: Token,
}

impl Parser {
    fn new(mut lexer: Lexer) -> Self {
        let cur_token = lexer.next_token();
        let peek_token = lexer.next_token();
        Parser{lexer, cur_token, peek_token}
    }

    fn next_token(&mut self) {
        self.cur_token = self.peek_token.clone();
        self.peek_token = self.lexer.next_token();
    }

    fn parse_expression(&mut self, precedence: i32) -> Expression {
        // precedence is precedence of symbol behind first value
        // 1 + 2 * 3 + 4
        //     ^ 

        // right now we are on first value
        let mut left = match self.cur_token.clone() {
            Token::Integer(n) => Expression::IntegerLiteral(n),
            Token::Identifier(name) => Expression::VariableReference(name),
            any => panic!("Expected Expression but got {:?} instead at <{}:{}>", any, self.lexer.row, self.lexer.column),
        };

        // climb by recursing but return left when no more climbing
        while self.peek_token != Token::EOF && precedence < self.peek_token.precedence() {
            self.next_token(); // on first symbol
            let op = self.cur_token.clone();
            let op_precedence = op.precedence();

            self.next_token();
            let right = self.parse_expression(op_precedence); // cursor remains on the last token visited
            
            // so when we go back to a low precedence it consumes next
            left = Expression::BinaryOp(Box::new(left), op, Box::new(right));
        }

        left
    }
    
    fn parse_let_statement(&mut self) -> LetStatement {
        // let
        self.next_token(); // identifier

        let name = if let Token::Identifier(ref n) = self.cur_token {
            n.clone()
        } else {
            // panic!("Expected identifier");
            panic!("Expected Identifier but got {:?} instead at <{}:{}>", self.cur_token, self.lexer.row, self.lexer.column)
        };

        self.next_token(); // equals
        assert!(self.cur_token == Token::Assign, "Expected assignment operator");
        self.next_token(); // expression

        // expression
        let value = self.parse_expression(0);

        self.next_token(); // token after statement

        LetStatement{name, value}
    }

    fn next_statement(&mut self) -> Statement {
        match &self.cur_token {
            Token::Let => Statement::Let(self.parse_let_statement()),
            Token::EOF => Statement::EOF,
            any => panic!("Expected Statement but got {:?} instead at <{}:{}>", any, self.lexer.row, self.lexer.column),
        }
    }
}



fn main() {
    let lexer = Lexer::new("let variable=1*2*x");
    let mut parser = Parser::new(lexer);

    loop {
        let statement = parser.next_statement();
        println!("{:?}", statement);
        if statement == Statement::EOF { break; }
    }
}
