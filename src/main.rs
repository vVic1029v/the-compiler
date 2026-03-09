// --- Lexer ---

#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    // Keywords
    Loop,
    Break,
    Match,
    Let,
    If,
    True,
    False,
    
    // Literals and Identifiers
    Identifier(String),
    Integer(i32),
    
    // Symbols
    Then,
    Assign,
    Plus,
    Asterisk,
    Slash,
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
const KEYWORDS: &[(&str, Token)] = &[
    ("loop", Token::Loop),
    ("break", Token::Break),
    ("match", Token::Match),
    ("let", Token::Let),
    ("true", Token::True),
    ("false", Token::False),
];

const LINE_COMMENT_SYMBOL: &str = "//";

const SYMBOLS: &[(&str, Token)] = &[
    ("=>", Token::Then),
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
    ("/", Token::Slash),
    ("(", Token::LParen),
    (")", Token::RParen),
    ("{", Token::LBrace),
    ("}", Token::RBrace)
];

impl Token {
    pub fn precedence(&self) -> i32 {
        match self {
            Token::Equal | Token::NotEqual => 5,
            Token::LessThan | Token::GreaterThan | Token::LessThanEqual | Token::GreaterThanEqual => 7,
            Token::Plus | Token::Minus => 10,
            Token::Asterisk | Token::Slash => 20,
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

// wizard shit 
fn is_emojic(c: char) -> bool {
    match c {
        // Combined range for most pictographs/emoticons (Fixes warning)
        '\u{1F300}'..='\u{1F9FF}' => true,
        // Dingbats & Miscellaneous Symbols
        '\u{2600}'..='\u{27BF}' => true,
        // General Punctuation (Where ‼ lives)
        '\u{2000}'..='\u{2BFF}' => true,
        // Variation Selectors (The invisible \u{FE0F} fixing your panic)
        '\u{FE00}'..='\u{FE0F}' => true,
        _ => false,
    }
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
            if !c.is_alphanumeric() && c != '_' && !is_emojic(c) { break; }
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

    fn match_keyword_or_identifier(&self, ident: &str) -> Token {
        for &(kw_str, ref token) in KEYWORDS {
            if ident == kw_str {
                return token.clone();
            }
        }
        // If we didn't find it in the KEYWORDS list, it's just a user-defined name
        Token::Identifier(ident.to_string())
    }

    pub fn next_token(&mut self) -> Token {
        loop {
            while let Some(&c) = self.chars.get(self.position) {
                if !c.is_whitespace() { break; }
                self.increment_position(c == '\n');
            }

            // comment
            if self.position+2<=self.chars.len() {
                let slice: String = self.chars[self.position..self.position + 2].iter().collect();
                if slice == LINE_COMMENT_SYMBOL {
                    while let Some(&c) = self.chars.get(self.position) {
                        if c == '\n' {break;}
                        self.increment_position(false);
                    }
                    continue;
                }
            }
            break;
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
            c if c.is_alphabetic() || c == '_' || is_emojic(c) => {
                let val = self.read_identifier_token();
                self.match_keyword_or_identifier(&val)
            }
            _ => panic!("[Lexer] Unexpected character at <{}:{}>: {}", self.row, self. column, c)
        }
    }
}


// --- Parser ---

#[derive(Debug, PartialEq, Clone)]
pub enum Expression {
    IntegerLiteral(i32),
    BooleanLiteral(bool),
    VariableReference(String),
    BinaryOp(Box<Expression>, Token, Box<Expression>),
    UnaryOp(Token, Box<Expression>)
}

// assignment
#[derive(Debug, PartialEq, Clone)]
pub struct LetStatement {
    pub name: String,
    pub value: Expression,
}

#[derive(Debug, PartialEq, Clone)]
pub struct ReassignStatement {
    pub name: String,
    pub value: Expression,
}

// branch
#[derive(Debug, PartialEq, Clone)]
pub struct MatchArm {
    pub pattern: Expression,
    pub consequence: Statement,
}

#[derive(Debug, PartialEq, Clone)]
pub struct MatchStatement {
    pub condition: Expression,
    pub arms: Vec<MatchArm>,
}

#[derive(Debug, PartialEq, Clone)]
pub struct LoopStatement {
    pub loop_statement: Box<Statement>,
}

// statement
#[derive(Debug, PartialEq, Clone)]
pub enum Statement {
    Loop(LoopStatement),
    Match(MatchStatement),
    Let(LetStatement),
    Reassign(ReassignStatement),
    Block(Vec<Statement>),
    Break,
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

    fn _inner_parse_expression(&mut self, precedence: i32) -> Expression {
        // precedence is precedence of symbol behind first value
        // 1 + 2 * 3 + 4
        //     ^ 

        // right now we are on first value
        let mut left = if self.cur_token.is_unary() {
            let op = self.cur_token.clone();
            let prec = op.unary_precedence();
            self.next_token();
            Expression::UnaryOp(op, Box::new(self._inner_parse_expression(prec)))
        } else {
            match self.cur_token.clone() {
                Token::Integer(n) => Expression::IntegerLiteral(n),
                Token::Identifier(name) => Expression::VariableReference(name),
                Token::True => Expression::BooleanLiteral(true),
                Token::False => Expression::BooleanLiteral(false),
                Token::LParen => {
                    self.next_token();
                    let expr = self._inner_parse_expression(0);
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
            let right = self._inner_parse_expression(op_precedence); // cursor remains on the last token visited
            
            // so when we go back to a low precedence it consumes next
            left = Expression::BinaryOp(Box::new(left), op, Box::new(right));
        }

        left
    }

    fn parse_expression(&mut self) -> Expression {
        let expr = self._inner_parse_expression(0);
        self.next_token();
        expr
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
        assert!(self.cur_token == Token::Assign, "[Parser] Expected assignment operator but got {:?} instead at <{}:{}>", self.cur_token, self.lexer.row, self.lexer.column);
        self.next_token(); // expression

        let value = self.parse_expression();

        LetStatement { name, value }
    }

    fn parse_reassign_statement(&mut self) -> ReassignStatement {
        // identifier
        let name = if let Token::Identifier(ref n) = self.cur_token {
            n.clone()
        } else {
            panic!("[Parser] I don't even know if it's possible to reach this state but you did congrats. {:?} instead of Identifier at <{}:{}>", self.cur_token, self.lexer.row, self.lexer.column)
        };
        self.next_token(); // equals
        assert!(self.cur_token == Token::Assign, "[Parser] Expected assignment operator but got {:?} instead at <{}:{}>", self.cur_token, self.lexer.row, self.lexer.column);
        self.next_token(); // expression
        
        let value = self.parse_expression();

        ReassignStatement { name, value }
    }

    fn parse_match_statement(&mut self) -> MatchStatement {
        self.next_token(); // eat the "match"
        let condition = self.parse_expression();
        assert!(self.cur_token == Token::LBrace, "[Parser] Expected '{{' after match condition but got {:?} instead at <{}:{}>", self.cur_token, self.lexer.row, self.lexer.column);
        self.next_token(); // eat {

        let mut arms = Vec::new();
        while self.cur_token != Token::RBrace && self.cur_token != Token::EOF {
            let pattern = self.parse_expression();
            assert!(self.cur_token == Token::Then, "[Parser] Expected '=>' after pattern but got {:?} instead at <{}:{}>", self.cur_token, self.lexer.row, self.lexer.column);
            self.next_token(); // eat =>
            let consequence = self.next_statement();
            arms.push(MatchArm{pattern, consequence});
        }

        assert!(self.cur_token == Token::RBrace, "[Parser] Expected '}}' after match condition but got {:?} instead at <{}:{}>", self.cur_token, self.lexer.row, self.lexer.column);
        self.next_token(); // eat }
        MatchStatement { condition, arms }
    }

    fn parse_block_statement(&mut self) -> Vec<Statement> {
        let mut statements = Vec::new();
        self.next_token(); // eat the {
        while self.cur_token != Token::RBrace && self.cur_token != Token::EOF {
            let stmt = self.next_statement();
            statements.push(stmt);
        }
        assert!(self.cur_token == Token::RBrace, "[Parser] Expected '}}' at <{}:{}>", self.lexer.row, self.lexer.column);
        self.next_token(); // eat the }
        statements
    }

    fn parse_loop_statement(&mut self) -> LoopStatement {
        self.next_token(); // eat loop
        let stmt = self.next_statement();
        LoopStatement {loop_statement: Box::new(stmt)}
    }

    fn next_statement(&mut self) -> Statement {
        match &self.cur_token {
            Token::Break => {self.next_token(); Statement::Break},
            Token::Loop => Statement::Loop(self.parse_loop_statement()),
            Token::LBrace => Statement::Block(self.parse_block_statement()),
            Token::Match => Statement::Match(self.parse_match_statement()),
            Token::Let => Statement::Let(self.parse_let_statement()),
            Token::Identifier(_) => Statement::Reassign(self.parse_reassign_statement()),
            Token::EOF => Statement::EOF,
            any => panic!("[Parser] Expected Statement but got {:?} instead at <{}:{}>", any, self.lexer.row, self.lexer.column),
        }
    }
}

// --- Compiler ---

use std::{collections::HashMap};
use cranelift::prelude::*;
use cranelift::codegen::Context;
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{Module, Linkage};

// --- Worker ---

struct FunctionCompiler<'a> {
    builder: FunctionBuilder<'a>,
    variables: &'a mut Vec<HashMap<String, Variable>>,
    variable_types: &'a mut Vec<HashMap<String, Type>>,
    variable_index: &'a mut usize,
    loop_stack: &'a mut Vec<(Block, Block)>,
}

impl<'a> FunctionCompiler<'a> {
    // scope
    fn push_scope(&mut self) {
        self.variables.push(HashMap::new());
        self.variable_types.push(HashMap::new());
    }

    fn pop_scope(&mut self) {
        self.variables.pop();
        self.variable_types.pop();
    }

    // Searches from the current scope up to the global scope
    fn find_variable(&self, name: &str) -> Option<&Variable> {
        for scope in self.variables.iter().rev() {
            if let Some(var) = scope.get(name) {
                return Some(var);
            }
        }
        None
    }

    fn find_type(&self, name: &str) -> Option<&Type> {
        for scope in self.variable_types.iter().rev() {
            if let Some(t) = scope.get(name) {
                return Some(t);
            }
        }
        None
    }

    // type
    fn get_type(&self, expr: &Expression) -> Type {
        match expr {
            Expression::IntegerLiteral(_) => types::I32,
            Expression::BooleanLiteral(_) => types::I8,
            Expression::BinaryOp(_, op, _) => match op {
                Token::Equal | Token::NotEqual | Token::LessThan | 
                Token::GreaterThan | Token::LessThanEqual | Token::GreaterThanEqual => types::I8,
                _ => types::I32,
            },
            Expression::UnaryOp(Token::Bang, _) => types::I8,
            Expression::VariableReference(name) => {
                *self.find_type(name).expect("[Compiler] Undefined variable type lookup")
            }
            _ => types::I32,
        }
    }

    // compilation
    fn compile_expression(&mut self, expr: Expression) -> Value {
        let typ = self.get_type(&expr);
        match expr {
            Expression::IntegerLiteral(num) => {
                self.builder.ins().iconst(typ, i64::from(num))
            }
            Expression::BooleanLiteral(b) => {
                self.builder.ins().iconst(typ, if b { 1 } else { 0 })
            }
            Expression::VariableReference(name) => {
                let var = self.find_variable(&name).expect("[Compiler] Undefined variable");
                self.builder.use_var(*var)
            }
            Expression::BinaryOp(left, op, right) => {
                let lhs = self.compile_expression(*left);
                let rhs = self.compile_expression(*right);
                match op {
                    Token::Plus => self.builder.ins().iadd(lhs, rhs),
                    Token::Minus => self.builder.ins().isub(lhs, rhs),
                    Token::Asterisk => self.builder.ins().imul(lhs, rhs),
                    Token::Slash => self.builder.ins().sdiv(lhs, rhs),
                    Token::Equal => self.builder.ins().icmp(IntCC::Equal, lhs, rhs),
                    Token::NotEqual => self.builder.ins().icmp(IntCC::NotEqual, lhs, rhs),
                    Token::LessThan => self.builder.ins().icmp(IntCC::SignedLessThan, lhs, rhs),
                    Token::GreaterThan => self.builder.ins().icmp(IntCC::SignedGreaterThan, lhs, rhs),
                    Token::LessThanEqual => self.builder.ins().icmp(IntCC::SignedLessThanOrEqual, lhs, rhs),
                    Token::GreaterThanEqual => self.builder.ins().icmp(IntCC::SignedGreaterThanOrEqual, lhs, rhs),
                    _ => unimplemented!("[Compiler] Binary operator {:?} not supported", op),
                }
            }
            Expression::UnaryOp(op, expr) => {
                let fin_expr = self.compile_expression(*expr);
                match op {
                    Token::Minus => self.builder.ins().ineg(fin_expr),
                    Token::Bang => {
                        let one = self.builder.ins().iconst(types::I8, 1);
                        self.builder.ins().bxor(fin_expr, one)
                    }
                    _ => unimplemented!("[Compiler] Unary operator {:?} not supported", op)
                }
            }
        }
    }

    fn compile_match_statement(&mut self, m: MatchStatement) {
        let condition_val = self.compile_expression(m.condition);
        let exit_block = self.builder.create_block();

        for arm in m.arms {
            let arm_body_block = self.builder.create_block();
            let next_arm_block = self.builder.create_block();

            let pattern_val = self.compile_expression(arm.pattern);
            let is_match = self.builder.ins().icmp(IntCC::Equal, condition_val, pattern_val);

            self.builder.ins().brif(is_match, arm_body_block, &[], next_arm_block, &[]);

            self.builder.switch_to_block(arm_body_block);
            self.builder.seal_block(arm_body_block);

            // the consequence
            self.push_scope();
            self.compile_statement(arm.consequence);
            self.pop_scope();

            if !self.builder.is_unreachable() {
                self.builder.ins().jump(exit_block, &[]);
            }

            self.builder.switch_to_block(next_arm_block);
            self.builder.seal_block(next_arm_block);
        }

        if !self.builder.is_unreachable() {
            self.builder.ins().jump(exit_block, &[]);
        }

        self.builder.switch_to_block(exit_block);
        self.builder.seal_block(exit_block);
    }

    fn compile_let_statement(&mut self, l: LetStatement) {
        if self.find_variable(&l.name).is_some() {
            panic!("[Compiler] Variable '{}' is already defined", l.name);
        }

        let val_typ = self.get_type(&l.value);
        let val = self.compile_expression(l.value);
        let var = Variable::from_u32(*self.variable_index as u32);

        self.builder.declare_var(var, val_typ);
        self.builder.def_var(var, val);

        self.variables.last_mut().unwrap().insert(l.name.clone(), var);
        self.variable_types.last_mut().unwrap().insert(l.name, val_typ);

        *self.variable_index += 1;
    }

    fn compile_reassign_statement(&mut self, r: ReassignStatement) {
        let var = *self.find_variable(&r.name).expect("[Compiler] Undefined variable");

        let new_val = self.compile_expression(r.value);
        self.builder.def_var(var, new_val);
    }

    fn compile_loop_statement(&mut self, l: LoopStatement) {
        let loop_top = self.builder.create_block();
        let loop_exit = self.builder.create_block();

        self.loop_stack.push((loop_top, loop_exit));

        self.builder.ins().jump(loop_top, &[]);
        self.builder.switch_to_block(loop_top);

        self.compile_statement(*l.loop_statement);

        if !self.builder.is_unreachable() {
            self.builder.ins().jump(loop_top, &[]);
        }

        self.builder.seal_block(loop_top);

        self.builder.switch_to_block(loop_exit);
        self.builder.seal_block(loop_exit);

        self.loop_stack.pop();
    }

    fn compile_statement(&mut self, stmt: Statement) {
        match stmt {
            Statement::Break => {
                let (_, loop_exit) = self.loop_stack.last()
                    .expect("[Compiler] 'break' used outside of a loop")
                    .clone();

                self.builder.ins().jump(loop_exit, &[]);

                // move insertion point to a new dead block
                let dead_block = self.builder.create_block();
                self.builder.switch_to_block(dead_block);
                self.builder.seal_block(dead_block);
            },
            Statement::Loop(l) => self.compile_loop_statement(l),
            Statement::Let(l) => self.compile_let_statement(l),
            Statement::Match(m) => self.compile_match_statement(m),
            Statement::Reassign(r) => self.compile_reassign_statement(r),
            Statement::Block(stmts) => {
                self.push_scope();
                for s in stmts {
                    if self.builder.is_unreachable() {
                        break;
                    }
                    self.compile_statement(s);
                }
                self.pop_scope();
            }
            Statement::EOF => {}
        }
    }
}

// --- Host ---
struct Compiler {
    builder_context: FunctionBuilderContext,
    ctx: Context,
    module: JITModule,
    variables: Vec<HashMap<String, Variable>>,
    variable_types: Vec<HashMap<String, Type>>,
    variable_index: usize,
    loop_stack: Vec<(Block, Block)>
}

impl Compiler {
    fn new() -> Self {
        let mut flag_builder = settings::builder();
        flag_builder.set("use_colocated_libcalls", "false").unwrap();
        flag_builder.set("is_pic", "false").unwrap();
        
        let isa_builder = cranelift_native::builder().unwrap_or_else(|msg| {
            panic!("host machine is not supported: {}", msg);
        });
        
        let isa = isa_builder.finish(settings::Flags::new(flag_builder)).unwrap();
        let builder = JITBuilder::with_isa(isa, cranelift_module::default_libcall_names());
        let module = JITModule::new(builder);

        Self {
            builder_context: FunctionBuilderContext::new(),
            ctx: module.make_context(),
            module,
            variables: vec![HashMap::new()],
            variable_types: vec![HashMap::new()],
            variable_index: 0,
            loop_stack: vec![]
        }
    }

    pub fn compile_main(&mut self, mut parser: Parser) -> *const u8 {
        self.ctx.func.signature.returns.push(AbiParam::new(types::I32));

        let mut fn_compiler = FunctionCompiler {
            builder: FunctionBuilder::new(&mut self.ctx.func, &mut self.builder_context),
            variables: &mut self.variables,
            variable_types: &mut self.variable_types,
            variable_index: &mut self.variable_index,
            loop_stack: &mut self.loop_stack,
        };

        let entry_block = fn_compiler.builder.create_block();
        fn_compiler.builder.append_block_params_for_function_params(entry_block);
        fn_compiler.builder.switch_to_block(entry_block);
        fn_compiler.builder.seal_block(entry_block);

        loop {
            let stmt = parser.next_statement();
            if stmt == Statement::EOF { break; }
            fn_compiler.compile_statement(stmt);
        }

        if !fn_compiler.builder.is_unreachable() {
            // let zero = fn_compiler.builder.ins().iconst(types::I32, 0);
            // fn_compiler.builder.ins().return_(&[zero]);
            let var = fn_compiler.find_variable("🚩").expect("[Compiler] Variable '🚩' not found");
            let val = fn_compiler.builder.use_var(*var);
            fn_compiler.builder.ins().return_(&[val]);
        }

        fn_compiler.builder.finalize();

        let id = self.module.declare_function("main", Linkage::Export, &self.ctx.func.signature).unwrap();
        self.module.define_function(id, &mut self.ctx).unwrap();
        self.module.clear_context(&mut self.ctx);
        self.module.finalize_definitions().unwrap();

        self.module.get_finalized_function(id)
    }
}

// --- Debug ---

use std::{env, fs};

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = if args.len() <= 1 {
        "./main.crn"
    } else {
        &args[1]
    };

    println!("--- Crane(lift) Compiler ---");
    println!("Reading: {}", file_path);

    // read file
    let code = fs::read_to_string(file_path).unwrap_or_else(|_| {
        eprintln!("[Error] Could not find or read file: {}", file_path);
        std::process::exit(1);
    });

    // compile
    let lexer = Lexer::new(&code);
    let parser = Parser::new(lexer);
    let mut compiler = Compiler::new();

    let code_ptr = compiler.compile_main(parser);

    // run program
    let jitted_func: fn() -> i32 = unsafe { std::mem::transmute(code_ptr) };

    let result = jitted_func();
    println!("---------- Result ----------");
    println!("Return Value: {}", result);
}
