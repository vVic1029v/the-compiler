#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    // Keywords
    Let,
    If,
    True,
    False,
    
    // Literals and Identifiers
    Identifier(String),
    Integer(i32),
    
    // Symbols
    Assign,
    Plus,
    Asterisk,
    LessThan,
    GreaterThan,

    Equal,
    NotEqual,
    LessThanEqual,
    GreaterThanEqual,

    Minus,
    Bang,
    
    LParen,
    RParen,

    LBrace,
    RBrace,
    
    EOF,
}
const SYMBOLS: &[(&str, Token)] = &[
    ("==", Token::Equal),
    ("!=", Token::NotEqual),
    ("<=", Token::LessThanEqual),
    (">=", Token::GreaterThanEqual),
    ("<", Token::LessThan),
    (">", Token::GreaterThan),
    ("=", Token::Assign),
    ("+", Token::Plus),
    ("-", Token::Minus),
    ("!", Token::Bang),
    ("*", Token::Asterisk),
    ("(", Token::LParen),
    (")", Token::RParen),
    ("{", Token::LBrace),
    ("}", Token::RBrace)
];

impl Token {
    pub fn precedence(&self) -> i32 {
        match self {
            Token::Equal | Token::NotEqual => 5,
            Token::LessThan | Token::GreaterThan => 7,
            Token::Plus | Token::Minus => 10,
            Token::Asterisk => 20,
            _ => 0,
        }
    }

    pub fn unary_precedence(&self) -> i32 {
        match self {
            Token::Minus => 30,
            Token::Bang => 30,
            _ => 0,
        }
    }

    pub fn is_unary(&self) -> bool {
        matches!(self, Token::Minus | Token::Bang)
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

    fn try_read_symbol_token(&mut self) -> Option<Token> {
        for &(symbol_str, ref token) in SYMBOLS {
            let len = symbol_str.len();
            if self.position + len <= self.chars.len() {
                let slice: String = self.chars[self.position..self.position+len].iter().collect();
                if slice == symbol_str {
                    for _ in 0..len {
                        self.increment_position(false);
                    }
                    return Some(token.clone())
                }
            }
        }
        None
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

        if let Some(token) = self.try_read_symbol_token() {
            return token
        }

        let c = self.chars[self.position];
        match c {
            '0'..='9' => {
                let val = self.read_number_token();
                Token::Integer(val)
            }
            'a'..='z' | 'A'..='Z' | '_' => {
                let val = self.read_identifier_token();
                // check if identifier is a keyword
                match val.as_str() {
                    "let" => Token::Let,
                    "true" => Token::True,
                    "false" => Token::False,
                    _ => Token::Identifier(val)
                }
            }
            _ => panic!("[Lexer] Unexpected character at <{}:{}>: {}", self.row, self. column, c)
        }
    }
}


// ---

#[derive(Debug, PartialEq, Clone)]
pub enum Expression {
    IntegerLiteral(i32),
    BooleanLiteral(bool),
    VariableReference(String),
    BinaryOp(Box<Expression>, Token, Box<Expression>),
    UnaryOp(Token, Box<Expression>)
}

#[derive(Debug, PartialEq, Clone)]
pub struct LetStatement {
    pub name: String,
    pub value: Expression,
}

#[derive(Debug, PartialEq, Clone)]
pub enum Statement {
    Let(LetStatement),
    Block(Vec<Statement>),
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
        let mut left = if self.cur_token.is_unary() {
            let op = self.cur_token.clone();
            let prec = op.unary_precedence();
            self.next_token();
            Expression::UnaryOp(op, Box::new(self.parse_expression(prec)))
        } else {
            match self.cur_token.clone() {
                Token::Integer(n) => Expression::IntegerLiteral(n),
                Token::Identifier(name) => Expression::VariableReference(name),
                Token::True => Expression::BooleanLiteral(true),
                Token::False => Expression::BooleanLiteral(false),

                Token::LParen => {
                    self.next_token();
                    let expr = self.parse_expression(0);
                    self.next_token();
                    if self.cur_token != Token::RParen {
                        panic!("[Parser] Expected ')' but got {:?} instead", self.cur_token);
                    }
                    expr
                }
                any => panic!("[Parser] Expected Expression but got {:?} instead at <{}:{}>", any, self.lexer.row, self.lexer.column),
            }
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
            panic!("[Parser] Expected Identifier but got {:?} instead at <{}:{}>", self.cur_token, self.lexer.row, self.lexer.column)
        };

        self.next_token(); // equals
        assert!(self.cur_token == Token::Assign, "[Parser] Expected assignment operator");
        self.next_token(); // expression

        // expression
        let value = self.parse_expression(0);

        self.next_token(); // token after statement

        LetStatement{name, value}
    }

    fn parse_block_statement(&mut self) -> Vec<Statement> {
        let mut statements = Vec::new();
        self.next_token(); // eat the {
        while self.cur_token != Token::RBrace && self.cur_token != Token::EOF {
            let stmt = self.next_statement();
            statements.push(stmt);
        }
        if self.cur_token != Token::RBrace {
            panic!("[Parser] Expected '}}' at <{}:{}>", self.lexer.row, self.lexer.column);
        }
        self.next_token(); // eat the }
        statements
    }

    fn next_statement(&mut self) -> Statement {
        match &self.cur_token {
            Token::LBrace => Statement::Block(self.parse_block_statement()),
            Token::Let => Statement::Let(self.parse_let_statement()),
            Token::EOF => Statement::EOF,
            any => panic!("[Parser] Expected Statement but got {:?} instead at <{}:{}>", any, self.lexer.row, self.lexer.column),
        }
    }
}



fn main() {
    let lexer = Lexer::new("{let x=1-2}");
    let mut parser = Parser::new(lexer);

    loop {
        let statement = parser.next_statement();
        println!("{:?}", statement);
        if statement == Statement::EOF { break; }
    }
}
