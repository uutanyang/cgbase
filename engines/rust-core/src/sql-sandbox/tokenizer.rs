//! SQL 词法分析器 (Tokenizer)
//!
//! 实现完整的 SQL 词法分析，支持：
//! - 关键字识别
//! - 标识符解析
//! - 字符串和数字字面值
//! - 参数占位符
//! - 运算符和分隔符
//! - 注释处理

use crate::error::{Error, Result};
use crate::sql_sandbox::dialects::Dialect;
use std::collections::HashMap;

/// Token 类型
#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    // 关键字
    Keyword(Keyword),
    
    // 标识符
    Identifier(String),
    QuotedIdentifier(String),
    
    // 字面值
    IntegerLiteral(i64),
    FloatLiteral(f64),
    StringLiteral(String),
    BooleanLiteral(bool),
    NullLiteral,
    
    // 参数占位符
    Parameter {
        index: usize,
        name: Option<String>,
        style: ParameterStyle,
    },
    
    // 运算符
    /// =
    Equal,
    /// != 或 <>
    NotEqual,
    /// <
    LessThan,
    /// <=
    LessThanOrEqual,
    /// >
    GreaterThan,
    /// >=
    GreaterThanOrEqual,
    /// +
    Plus,
    /// -
    Minus,
    /// *
    Star,
    /// /
    Divide,
    /// %
    Modulo,
    /// ||
    Concat,
    /// AND
    And,
    /// OR
    Or,
    /// NOT
    Not,
    /// IS
    Is,
    /// IN
    In,
    /// LIKE
    Like,
    /// BETWEEN
    Between,
    /// EXISTS
    Exists,
    
    // 分隔符
    Comma,
    Dot,
    LeftParen,
    RightParen,
    LeftBracket,
    RightBracket,
    Semicolon,
    Colon,
    
    // 注释
    Comment(String),
    
    // 特殊
    /// SELECT *
    StarAll,
    /// EOF
    Eof,
    /// 未知/错误
    Unknown(String),
}

/// 参数占位符风格
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ParameterStyle {
    /// PostgreSQL: $1, $2
    Postgres,
    /// MySQL/通用: ?
    QuestionMark,
    /// Oracle/达梦: :1, :name
    ColonNumber,
    /// 命名参数: :param_name
    Named,
}

/// SQL 关键字
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Keyword {
    // DML
    Select, Insert, Update, Delete,
    From, Into, Set, Values,
    Where, Group, By, Having,
    Order, Asc, Desc,
    Limit, Offset, Top,
    Distinct, All,
    
    // JOIN
    Join, Inner, Left, Right, Full, Cross, Outer, Natural,
    On, Using,
    
    // 聚合函数
    Count, Sum, Avg, Min, Max,
    
    // 条件
    And, Or, Not, In, Between, Like, Is, Exists,
    Case, When, Then, Else, End, If,
    Null, True, False,
    
    // DDL
    Create, Alter, Drop, Truncate,
    Table, Index, View, Sequence, Schema, Database,
    Primary, Key, Foreign, References, Unique, Constraint,
    Column, Add, Modify, Rename,
    
    // 类型
    Integer, Int, BigInt, SmallInt, TinyInt,
    Varchar, Char, Text, LongText,
    Decimal, Numeric, Float, Double, Real,
    Date, DateTime, TimeStamp, Time,
    Boolean, Bool,
    Blob, Binary,
    
    // 其他
    As, With, Union, Intersect, Except,
    Recursive,
    Default, Current,
    Nulls, First, Last,
    Over, Partition,
    Returning,
    Cast, Convert,
    
    // 信创数据库特有
    Rownum, Rowid, Sysdate,
}

/// Token 结构
#[derive(Debug, Clone)]
pub struct Token {
    /// Token 类型
    pub kind: TokenKind,
    /// Token 原始文本
    pub text: String,
    /// 起始位置（字节偏移）
    pub start: usize,
    /// 结束位置
    pub end: usize,
    /// 行号
    pub line: usize,
    /// 列号
    pub column: usize,
}

/// 词法分析器
pub struct Tokenizer {
    /// 输入文本
    input: String,
    /// 当前位置
    pos: usize,
    /// 当前行号
    line: usize,
    /// 当前列号
    column: usize,
    /// 数据库方言
    dialect: Dialect,
    /// 关键字映射
    keywords: HashMap<String, Keyword>,
    /// 已生成的 Token
    tokens: Vec<Token>,
}

impl Tokenizer {
    /// 创建词法分析器
    pub fn new(input: &str, dialect: Dialect) -> Self {
        Self {
            input: input.to_string(),
            pos: 0,
            line: 1,
            column: 1,
            dialect,
            keywords: Self::build_keywords(),
            tokens: Vec::new(),
        }
    }

    /// 执行词法分析
    pub fn tokenize(&mut self) -> Result<Vec<Token>> {
        while !self.is_eof() {
            self.scan_token()?;
        }

        // 添加 EOF
        self.tokens.push(Token {
            kind: TokenKind::Eof,
            text: String::new(),
            start: self.pos,
            end: self.pos,
            line: self.line,
            column: self.column,
        });

        Ok(self.tokens.clone())
    }

    /// 扫描单个 Token
    fn scan_token(&mut self) -> Result<()> {
        self.skip_whitespace();

        if self.is_eof() {
            return Ok(());
        }

        let ch = self.current_char();
        let start_pos = self.pos;
        let start_line = self.line;
        let start_column = self.column;

        // 注释
        if ch == '-' && self.peek_char() == '-' {
            self.scan_line_comment()?;
            return Ok(());
        }
        if ch == '/' && self.peek_char() == '*' {
            self.scan_block_comment()?;
            return Ok(());
        }

        // 字符串字面值
        if ch == '\'' || ch == '"' {
            let (text, kind) = self.scan_string_literal()?;
            self.tokens.push(Token {
                kind,
                text,
                start: start_pos,
                end: self.pos,
                line: start_line,
                column: start_column,
            });
            return Ok(());
        }

        // 引号标识符
        if ch == '`' {
            let text = self.scan_quoted_identifier('`')?;
            self.tokens.push(Token {
                kind: TokenKind::QuotedIdentifier(text),
                text: format!("`{}`", text),
                start: start_pos,
                end: self.pos,
                line: start_line,
                column: start_column,
            });
            return Ok(());
        }
        if ch == '[' {
            let text = self.scan_bracketed_identifier()?;
            self.tokens.push(Token {
                kind: TokenKind::QuotedIdentifier(text),
                text: format!("[{}]", text),
                start: start_pos,
                end: self.pos,
                line: start_line,
                column: start_column,
            });
            return Ok(());
        }

        // 参数占位符
        if ch == '$' || ch == '?' || ch == ':' {
            if let Some(token) = self.scan_parameter()? {
                self.tokens.push(token);
                return Ok(());
            }
            // 如果不是参数，继续处理
        }

        // 数字
        if ch.is_ascii_digit() {
            let (text, kind) = self.scan_number()?;
            self.tokens.push(Token {
                kind,
                text,
                start: start_pos,
                end: self.pos,
                line: start_line,
                column: start_column,
            });
            return Ok(());
        }

        // 标识符或关键字
        if ch.is_alphabetic() || ch == '_' {
            let text = self.scan_identifier();
            let kind = self.classify_identifier(&text);
            self.tokens.push(Token {
                kind,
                text,
                start: start_pos,
                end: self.pos,
                line: start_line,
                column: start_column,
            });
            return Ok(());
        }

        // 运算符和分隔符
        if let Some(token) = self.scan_operator_or_delimiter()? {
            self.tokens.push(token);
            return Ok(());
        }

        // 未知字符
        let unknown = ch.to_string();
        self.advance();
        self.tokens.push(Token {
            kind: TokenKind::Unknown(unknown.clone()),
            text: unknown,
            start: start_pos,
            end: self.pos,
            line: start_line,
            column: start_column,
        });

        Ok(())
    }

    /// 跳过空白字符
    fn skip_whitespace(&mut self) {
        while !self.is_eof() {
            let ch = self.current_char();
            if ch == ' ' || ch == '\t' || ch == '\r' {
                self.advance();
            } else if ch == '\n' {
                self.line += 1;
                self.column = 1;
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    /// 扫描行注释
    fn scan_line_comment(&mut self) -> Result<()> {
        let start_pos = self.pos;
        let start_line = self.line;
        let start_column = self.column;

        // 跳过 --
        self.advance();
        self.advance();

        // 读取注释内容直到行尾
        let mut text = String::new();
        while !self.is_eof() && self.current_char() != '\n' {
            text.push(self.current_char());
            self.advance();
        }

        self.tokens.push(Token {
            kind: TokenKind::Comment(format!("--{}", text)),
            text: format!("--{}", text),
            start: start_pos,
            end: self.pos,
            line: start_line,
            column: start_column,
        });

        Ok(())
    }

    /// 扫描块注释
    fn scan_block_comment(&mut self) -> Result<()> {
        let start_pos = self.pos;
        let start_line = self.line;
        let start_column = self.column;

        // 跳过 /*
        self.advance();
        self.advance();

        // 读取注释内容直到 */
        let mut text = String::new();
        let mut depth = 1;

        while !self.is_eof() && depth > 0 {
            if self.current_char() == '/' && self.peek_char() == '*' {
                depth += 1;
                text.push_str("/*");
                self.advance();
                self.advance();
            } else if self.current_char() == '*' && self.peek_char() == '/' {
                depth -= 1;
                if depth > 0 {
                    text.push_str("*/");
                }
                self.advance();
                self.advance();
            } else {
                text.push(self.current_char());
                self.advance();
            }
        }

        self.tokens.push(Token {
            kind: TokenKind::Comment(format!("/*{}*/", text)),
            text: format!("/*{}*/", text),
            start: start_pos,
            end: self.pos,
            line: start_line,
            column: start_column,
        });

        Ok(())
    }

    /// 扫描字符串字面值
    fn scan_string_literal(&mut self) -> Result<(String, TokenKind)> {
        let quote = self.current_char();
        self.advance();

        let mut text = String::new();
        let mut escaped = false;

        while !self.is_eof() {
            let ch = self.current_char();

            if escaped {
                text.push(ch);
                escaped = false;
                self.advance();
            } else if ch == '\\' {
                escaped = true;
                self.advance();
            } else if ch == quote {
                // 检查是否是转义的引号（两个引号）
                if self.peek_char() == quote {
                    text.push(quote);
                    self.advance();
                    self.advance();
                } else {
                    self.advance();
                    break;
                }
            } else {
                text.push(ch);
                self.advance();
            }
        }

        Ok((format!("{}{}{}", quote, text, quote), TokenKind::StringLiteral(text)))
    }

    /// 扫描引号标识符
    fn scan_quoted_identifier(&mut self, quote: char) -> Result<String> {
        self.advance(); // 跳过开始引号

        let mut text = String::new();
        while !self.is_eof() && self.current_char() != quote {
            text.push(self.current_char());
            self.advance();
        }

        if !self.is_eof() {
            self.advance(); // 跳过结束引号
        }

        Ok(text)
    }

    /// 扫描方括号标识符（SQL Server 风格）
    fn scan_bracketed_identifier(&mut self) -> Result<String> {
        self.advance(); // 跳过 [

        let mut text = String::new();
        while !self.is_eof() && self.current_char() != ']' {
            text.push(self.current_char());
            self.advance();
        }

        if !self.is_eof() {
            self.advance(); // 跳过 ]
        }

        Ok(text)
    }

    /// 扫描参数占位符
    fn scan_parameter(&mut self) -> Result<Option<Token>> {
        let start_pos = self.pos;
        let start_line = self.line;
        let start_column = self.column;
        let ch = self.current_char();

        match ch {
            // PostgreSQL 风格: $1, $2
            '$' => {
                self.advance();
                if !self.is_eof() && self.current_char().is_ascii_digit() {
                    let mut num_str = String::new();
                    while !self.is_eof() && self.current_char().is_ascii_digit() {
                        num_str.push(self.current_char());
                        self.advance();
                    }
                    let index = num_str.parse::<usize>().unwrap_or(0);
                    return Ok(Some(Token {
                        kind: TokenKind::Parameter {
                            index,
                            name: None,
                            style: ParameterStyle::Postgres,
                        },
                        text: format!("${}", num_str),
                        start: start_pos,
                        end: self.pos,
                        line: start_line,
                        column: start_column,
                    }));
                }
            }
            // MySQL 风格: ?
            '?' => {
                self.advance();
                // ? 后可能跟着数字或名称（某些方言）
                let mut name_or_index = String::new();
                while !self.is_eof() && (self.current_char().is_ascii_digit() || self.current_char().is_alphabetic()) {
                    name_or_index.push(self.current_char());
                    self.advance();
                }

                if name_or_index.is_empty() {
                    return Ok(Some(Token {
                        kind: TokenKind::Parameter {
                            index: 0,
                            name: None,
                            style: ParameterStyle::QuestionMark,
                        },
                        text: "?".to_string(),
                        start: start_pos,
                        end: self.pos,
                        line: start_line,
                        column: start_column,
                    }));
                }
            }
            // Oracle/达梦 风格: :1, :name
            ':' => {
                self.advance();
                if !self.is_eof() {
                    // 数字参数
                    if self.current_char().is_ascii_digit() {
                        let mut num_str = String::new();
                        while !self.is_eof() && self.current_char().is_ascii_digit() {
                            num_str.push(self.current_char());
                            self.advance();
                        }
                        let index = num_str.parse::<usize>().unwrap_or(0);
                        return Ok(Some(Token {
                            kind: TokenKind::Parameter {
                                index,
                                name: None,
                                style: ParameterStyle::ColonNumber,
                            },
                            text: format!(":{}", num_str),
                            start: start_pos,
                            end: self.pos,
                            line: start_line,
                            column: start_column,
                        }));
                    }
                    // 命名参数
                    if self.current_char().is_alphabetic() || self.current_char() == '_' {
                        let mut name = String::new();
                        while !self.is_eof() && (self.current_char().is_alphanumeric() || self.current_char() == '_') {
                            name.push(self.current_char());
                            self.advance();
                        }
                        return Ok(Some(Token {
                            kind: TokenKind::Parameter {
                                index: 0,
                                name: Some(name.clone()),
                                style: ParameterStyle::Named,
                            },
                            text: format!(":{}", name),
                            start: start_pos,
                            end: self.pos,
                            line: start_line,
                            column: start_column,
                        }));
                    }
                }
            }
            _ => {}
        }

        Ok(None)
    }

    /// 扫描数字
    fn scan_number(&mut self) -> Result<(String, TokenKind)> {
        let mut text = String::new();
        let mut is_float = false;

        // 整数部分
        while !self.is_eof() && self.current_char().is_ascii_digit() {
            text.push(self.current_char());
            self.advance();
        }

        // 小数部分
        if !self.is_eof() && self.current_char() == '.' {
            is_float = true;
            text.push('.');
            self.advance();

            while !self.is_eof() && self.current_char().is_ascii_digit() {
                text.push(self.current_char());
                self.advance();
            }
        }

        // 科学计数法
        if !self.is_eof() && (self.current_char() == 'e' || self.current_char() == 'E') {
            is_float = true;
            text.push(self.current_char());
            self.advance();

            if !self.is_eof() && (self.current_char() == '+' || self.current_char() == '-') {
                text.push(self.current_char());
                self.advance();
            }

            while !self.is_eof() && self.current_char().is_ascii_digit() {
                text.push(self.current_char());
                self.advance();
            }
        }

        let kind = if is_float {
            TokenKind::FloatLiteral(text.parse::<f64>().unwrap_or(0.0))
        } else {
            TokenKind::IntegerLiteral(text.parse::<i64>().unwrap_or(0))
        };

        Ok((text, kind))
    }

    /// 扫描标识符
    fn scan_identifier(&mut self) -> String {
        let mut text = String::new();

        while !self.is_eof() {
            let ch = self.current_char();
            if ch.is_alphanumeric() || ch == '_' {
                text.push(ch);
                self.advance();
            } else {
                break;
            }
        }

        text
    }

    /// 分类标识符（关键字或普通标识符）
    fn classify_identifier(&self, text: &str) -> TokenKind {
        let upper = text.to_uppercase();

        // 检查关键字
        if let Some(keyword) = self.keywords.get(&upper) {
            return TokenKind::Keyword(*keyword);
        }

        // 检查布尔值
        match upper.as_str() {
            "TRUE" => return TokenKind::BooleanLiteral(true),
            "FALSE" => return TokenKind::BooleanLiteral(false),
            "NULL" => return TokenKind::NullLiteral,
            _ => {}
        }

        // 检查聚合函数（作为关键字）
        match upper.as_str() {
            "COUNT" | "SUM" | "AVG" | "MIN" | "MAX" => {
                return TokenKind::Keyword(self.keywords[&upper]);
            }
            _ => {}
        }

        TokenKind::Identifier(text.to_string())
    }

    /// 扫描运算符或分隔符
    fn scan_operator_or_delimiter(&mut self) -> Result<Option<Token>> {
        let start_pos = self.pos;
        let start_line = self.line;
        let start_column = self.column;
        let ch = self.current_char();

        let (kind, text) = match ch {
            // 单字符运算符/分隔符
            ',' => (TokenKind::Comma, ",".to_string()),
            '.' => (TokenKind::Dot, ".".to_string()),
            '(' => (TokenKind::LeftParen, "(" .to_string()),
            ')' => (TokenKind::RightParen, ")".to_string()),
            '[' => (TokenKind::LeftBracket, "[".to_string()),
            ']' => (TokenKind::RightBracket, "]".to_string()),
            ';' => (TokenKind::Semicolon, ";".to_string()),
            ':' => (TokenKind::Colon, ":".to_string()),
            '+' => (TokenKind::Plus, "+".to_string()),
            '-' => (TokenKind::Minus, "-".to_string()),
            '*' => (TokenKind::Star, "*".to_string()),
            '/' => (TokenKind::Divide, "/".to_string()),
            '%' => (TokenKind::Modulo, "%".to_string()),
            
            // 双字符运算符
            '=' => {
                self.advance();
                (TokenKind::Equal, "=".to_string())
            }
            '<' => {
                self.advance();
                if self.current_char() == '=' {
                    self.advance();
                    (TokenKind::LessThanOrEqual, "<=".to_string())
                } else if self.current_char() == '>' {
                    self.advance();
                    (TokenKind::NotEqual, "<>".to_string())
                } else {
                    (TokenKind::LessThan, "<".to_string())
                }
            }
            '>' => {
                self.advance();
                if self.current_char() == '=' {
                    self.advance();
                    (TokenKind::GreaterThanOrEqual, ">=".to_string())
                } else {
                    (TokenKind::GreaterThan, ">".to_string())
                }
            }
            '!' => {
                self.advance();
                if self.current_char() == '=' {
                    self.advance();
                    (TokenKind::NotEqual, "!=".to_string())
                } else {
                    (TokenKind::Unknown("!".to_string()), "!".to_string())
                }
            }
            '|' => {
                self.advance();
                if self.current_char() == '|' {
                    self.advance();
                    (TokenKind::Concat, "||".to_string())
                } else {
                    (TokenKind::Unknown("|".to_string()), "|".to_string())
                }
            }
            _ => return Ok(None),
        };

        self.tokens.push(Token {
            kind,
            text,
            start: start_pos,
            end: self.pos,
            line: start_line,
            column: start_column,
        });

        Ok(Some(self.tokens.pop().unwrap()))
    }

    /// 当前字符
    fn current_char(&self) -> char {
        if self.pos >= self.input.len() {
            return '\0';
        }
        self.input[self.pos..].chars().next().unwrap_or('\0')
    }

    /// 下一个字符（不移动）
    fn peek_char(&self) -> char {
        if self.pos + 1 >= self.input.len() {
            return '\0';
        }
        self.input[self.pos + 1..].chars().next().unwrap_or('\0')
    }

    /// 向前移动一个字符
    fn advance(&mut self) {
        if !self.is_eof() {
            let ch = self.current_char();
            self.pos += ch.len_utf8();
            self.column += 1;
        }
    }

    /// 是否到达结尾
    fn is_eof(&self) -> bool {
        self.pos >= self.input.len()
    }

    /// 构建关键字映射
    fn build_keywords() -> HashMap<String, Keyword> {
        use Keyword::*;
        
        [
            ("SELECT", Select), ("INSERT", Insert), ("UPDATE", Update), ("DELETE", Delete),
            ("FROM", From), ("INTO", Into), ("SET", Set), ("VALUES", Values),
            ("WHERE", Where), ("GROUP", Group), ("BY", By), ("HAVING", Having),
            ("ORDER", Order), ("ASC", Asc), ("DESC", Desc),
            ("LIMIT", Limit), ("OFFSET", Offset), ("TOP", Top),
            ("DISTINCT", Distinct), ("ALL", All),
            ("JOIN", Join), ("INNER", Inner), ("LEFT", Left), ("RIGHT", Right),
            ("FULL", Full), ("CROSS", Cross), ("OUTER", Outer), ("NATURAL", Natural),
            ("ON", On), ("USING", Using),
            ("COUNT", Count), ("SUM", Sum), ("AVG", Avg), ("MIN", Min), ("MAX", Max),
            ("AND", And), ("OR", Or), ("NOT", Not),
            ("IN", In), ("BETWEEN", Between), ("LIKE", Like), ("IS", Is), ("EXISTS", Exists),
            ("CASE", Case), ("WHEN", When), ("THEN", Then), ("ELSE", Else), ("END", End), ("IF", If),
            ("NULL", Null), ("TRUE", True), ("FALSE", False),
            ("CREATE", Create), ("ALTER", Alter), ("DROP", Drop), ("TRUNCATE", Truncate),
            ("TABLE", Table), ("INDEX", Index), ("VIEW", View), ("SEQUENCE", Sequence),
            ("SCHEMA", Schema), ("DATABASE", Database),
            ("PRIMARY", Primary), ("KEY", Key), ("FOREIGN", Foreign),
            ("REFERENCES", References), ("UNIQUE", Unique), ("CONSTRAINT", Constraint),
            ("COLUMN", Column), ("ADD", Add), ("MODIFY", Modify), ("RENAME", Rename),
            ("INT", Int), ("INTEGER", Integer), ("BIGINT", BigInt), ("SMALLINT", SmallInt), ("TINYINT", TinyInt),
            ("VARCHAR", Varchar), ("CHAR", Char), ("TEXT", Text), ("LONGTEXT", LongText),
            ("DECIMAL", Decimal), ("NUMERIC", Numeric), ("FLOAT", Float), ("DOUBLE", Double), ("REAL", Real),
            ("DATE", Date), ("DATETIME", DateTime), ("TIMESTAMP", TimeStamp), ("TIME", Time),
            ("BOOLEAN", Boolean), ("BOOL", Bool),
            ("BLOB", Blob), ("BINARY", Binary),
            ("AS", As), ("WITH", With), ("UNION", Union), ("INTERSECT", Intersect), ("EXCEPT", Except),
            ("RECURSIVE", Recursive),
            ("DEFAULT", Default), ("CURRENT", Current),
            ("NULLS", Nulls), ("FIRST", First), ("LAST", Last),
            ("OVER", Over), ("PARTITION", Partition),
            ("RETURNING", Returning),
            ("CAST", Cast), ("CONVERT", Convert),
            // 信创数据库特有
            ("ROWNUM", Rownum), ("ROWID", Rowid), ("SYSDATE", Sysdate),
        ]
        .iter()
        .map(|(k, v)| (k.to_string(), *v))
        .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_select() {
        let mut tokenizer = Tokenizer::new("SELECT * FROM users", Dialect::PostgreSQL);
        let tokens = tokenizer.tokenize().unwrap();

        assert_eq!(tokens.len(), 5); // SELECT, *, FROM, users, EOF
        assert_eq!(tokens[0].kind, TokenKind::Keyword(Keyword::Select));
        assert_eq!(tokens[1].kind, TokenKind::Star);
        assert_eq!(tokens[2].kind, TokenKind::Keyword(Keyword::From));
        assert_eq!(tokens[3].kind, TokenKind::Identifier("users".to_string()));
    }

    #[test]
    fn test_parameterized_query() {
        let mut tokenizer = Tokenizer::new("SELECT * FROM users WHERE id = $1", Dialect::PostgreSQL);
        let tokens = tokenizer.tokenize().unwrap();

        assert!(tokens.iter().any(|t| matches!(t.kind, TokenKind::Parameter { index: 1, .. })));
    }

    #[test]
    fn test_string_literal() {
        let mut tokenizer = Tokenizer::new("SELECT * FROM users WHERE name = 'John'", Dialect::PostgreSQL);
        let tokens = tokenizer.tokenize().unwrap();

        assert!(tokens.iter().any(|t| matches!(t.kind, TokenKind::StringLiteral(_))));
    }

    #[test]
    fn test_integer_literal() {
        let mut tokenizer = Tokenizer::new("SELECT * FROM users WHERE id = 123", Dialect::PostgreSQL);
        let tokens = tokenizer.tokenize().unwrap();

        assert!(tokens.iter().any(|t| matches!(t.kind, TokenKind::IntegerLiteral(123))));
    }

    #[test]
    fn test_float_literal() {
        let mut tokenizer = Tokenizer::new("SELECT * FROM products WHERE price = 99.99", Dialect::PostgreSQL);
        let tokens = tokenizer.tokenize().unwrap();

        assert!(tokens.iter().any(|t| matches!(t.kind, TokenKind::FloatLiteral(_))));
    }

    #[test]
    fn test_operators() {
        let mut tokenizer = Tokenizer::new("SELECT * FROM users WHERE age >= 18 AND age <= 65", Dialect::PostgreSQL);
        let tokens = tokenizer.tokenize().unwrap();

        assert!(tokens.iter().any(|t| t.kind == TokenKind::GreaterThanOrEqual));
        assert!(tokens.iter().any(|t| t.kind == TokenKind::LessThanOrEqual));
        assert!(tokens.iter().any(|t| t.kind == TokenKind::Keyword(Keyword::And)));
    }

    #[test]
    fn test_comments() {
        let mut tokenizer = Tokenizer::new("SELECT * FROM users -- this is a comment", Dialect::PostgreSQL);
        let tokens = tokenizer.tokenize().unwrap();

        assert!(tokens.iter().any(|t| matches!(t.kind, TokenKind::Comment(_))));
    }

    #[test]
    fn test_block_comments() {
        let mut tokenizer = Tokenizer::new("SELECT /* comment */ * FROM users", Dialect::PostgreSQL);
        let tokens = tokenizer.tokenize().unwrap();

        assert!(tokens.iter().any(|t| matches!(t.kind, TokenKind::Comment(_))));
    }

    #[test]
    fn test_quoted_identifiers() {
        let mut tokenizer = Tokenizer::new("SELECT `name` FROM `users`", Dialect::MySQL);
        let tokens = tokenizer.tokenize().unwrap();

        assert!(tokens.iter().any(|t| matches!(t.kind, TokenKind::QuotedIdentifier(_))));
    }

    #[test]
    fn test_mysql_parameters() {
        let mut tokenizer = Tokenizer::new("SELECT * FROM users WHERE id = ?", Dialect::MySQL);
        let tokens = tokenizer.tokenize().unwrap();

        assert!(tokens.iter().any(|t| matches!(t.kind, TokenKind::Parameter { style: ParameterStyle::QuestionMark, .. })));
    }

    #[test]
    fn test_dameng_parameters() {
        let mut tokenizer = Tokenizer::new("SELECT * FROM users WHERE id = :1", Dialect::DaMeng);
        let tokens = tokenizer.tokenize().unwrap();

        assert!(tokens.iter().any(|t| matches!(t.kind, TokenKind::Parameter { style: ParameterStyle::ColonNumber, .. })));
    }

    #[test]
    fn test_named_parameters() {
        let mut tokenizer = Tokenizer::new("SELECT * FROM users WHERE id = :user_id", Dialect::PostgreSQL);
        let tokens = tokenizer.tokenize().unwrap();

        assert!(tokens.iter().any(|t| matches!(t.kind, TokenKind::Parameter { name: Some(_), .. })));
    }

    #[test]
    fn test_complex_sql() {
        let sql = "SELECT u.name, COUNT(o.id) FROM users u JOIN orders o ON u.id = o.user_id WHERE u.status = $1 GROUP BY u.id HAVING COUNT(o.id) > $2 ORDER BY u.created_at DESC LIMIT 10";
        let mut tokenizer = Tokenizer::new(sql, Dialect::PostgreSQL);
        let tokens = tokenizer.tokenize().unwrap();

        // 验证关键字
        assert!(tokens.iter().any(|t| t.kind == TokenKind::Keyword(Keyword::Select)));
        assert!(tokens.iter().any(|t| t.kind == TokenKind::Keyword(Keyword::Join)));
        assert!(tokens.iter().any(|t| t.kind == TokenKind::Keyword(Keyword::Count)));
        assert!(tokens.iter().any(|t| t.kind == TokenKind::Keyword(Keyword::Group)));
        assert!(tokens.iter().any(|t| t.kind == TokenKind::Keyword(Keyword::Having)));
        assert!(tokens.iter().any(|t| t.kind == TokenKind::Keyword(Keyword::Order)));
        assert!(tokens.iter().any(|t| t.kind == TokenKind::Keyword(Keyword::Limit)));

        // 验证参数
        let params = tokens.iter()
            .filter(|t| matches!(t.kind, TokenKind::Parameter { .. }))
            .count();
        assert_eq!(params, 2);
    }

    #[test]
    fn test_escape_strings() {
        let mut tokenizer = Tokenizer::new("SELECT * FROM users WHERE name = 'O''Connor'", Dialect::PostgreSQL);
        let tokens = tokenizer.tokenize().unwrap();

        for t in &tokens {
            if let TokenKind::StringLiteral(s) = &t.kind {
                assert_eq!(s, "O'Connor");
            }
        }
    }

    #[test]
    fn test_position_tracking() {
        let mut tokenizer = Tokenizer::new("SELECT\n  *\nFROM users", Dialect::PostgreSQL);
        let tokens = tokenizer.tokenize().unwrap();

        // SELECT 在第1行
        assert_eq!(tokens[0].line, 1);

        // * 在第2行
        let star_token = tokens.iter().find(|t| t.kind == TokenKind::Star).unwrap();
        assert_eq!(star_token.line, 2);

        // FROM 在第3行
        let from_token = tokens.iter().find(|t| t.kind == TokenKind::Keyword(Keyword::From)).unwrap();
        assert_eq!(from_token.line, 3);
    }

    #[test]
    fn test_concat_operator() {
        let mut tokenizer = Tokenizer::new("SELECT 'Hello' || 'World'", Dialect::PostgreSQL);
        let tokens = tokenizer.tokenize().unwrap();

        assert!(tokens.iter().any(|t| t.kind == TokenKind::Concat));
    }

    #[test]
    fn test_not_equal_operators() {
        let mut tokenizer = Tokenizer::new("SELECT * FROM users WHERE status != 'deleted' AND id <> 0", Dialect::PostgreSQL);
        let tokens = tokenizer.tokenize().unwrap();

        assert!(tokens.iter().any(|t| t.kind == TokenKind::NotEqual));
    }
}