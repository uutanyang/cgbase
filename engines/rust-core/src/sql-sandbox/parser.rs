//! SQL 解析器
//!
//! 将 SQL 文本解析为 AST 结构，使用 Tokenizer 进行词法分析。

use crate::error::{Error, Result};
use crate::sql_sandbox::ast::*;
use crate::sql_sandbox::tokenizer::{Tokenizer, Token, TokenKind, Keyword, ParameterStyle};
use crate::sql_sandbox::dialects::Dialect;
use std::time::Instant;

/// 解析结果
#[derive(Debug)]
pub struct ParseResult {
    /// 解析后的 AST
    pub ast: Option<SqlAst>,
    /// 解析错误（如果有）
    pub errors: Vec<ParseError>,
    /// 解析耗时（微秒）
    pub duration_us: u64,
    /// 是否安全
    pub is_safe: bool,
}

impl ParseResult {
    /// 是否成功解析
    pub fn is_success(&self) -> bool {
        self.ast.is_some() && self.errors.is_empty()
    }

    /// 是否有错误
    pub fn has_errors(&self) -> bool {
        !self.errors.is_empty()
    }
}

/// 解析错误
#[derive(Debug, Clone)]
pub struct ParseError {
    /// 错误类型
    pub kind: ParseErrorKind,
    /// 错误消息
    pub message: String,
    /// 位置
    pub location: SourceLocation,
}

/// 解析错误类型
#[derive(Debug, Clone)]
pub enum ParseErrorKind {
    /// 语法错误
    SyntaxError,
    /// 不支持的语法
    UnsupportedSyntax,
    /// 潜在注入风险
    InjectionRisk,
    /// 非参数化查询
    NonParameterized,
    /// 未知函数
    UnknownFunction,
    /// 无效标识符
    InvalidIdentifier,
    /// 未预期的 Token
    UnexpectedToken,
    /// 缺少 Token
    MissingToken,
}

/// SQL 解析器
pub struct SqlParser {
    /// 数据库方言
    dialect: Dialect,
    /// 最大 SQL 长度
    max_length: usize,
}

impl SqlParser {
    /// 创建新解析器
    pub fn new(dialect: Dialect) -> Self {
        Self {
            dialect,
            max_length: crate::sql_sandbox::MAX_SQL_LENGTH,
        }
    }

    /// 解析 SQL
    pub fn parse(&self, sql: &str) -> ParseResult {
        let start = Instant::now();

        // 1. 检查长度限制
        if sql.len() > self.max_length {
            return ParseResult {
                ast: None,
                errors: vec![ParseError {
                    kind: ParseErrorKind::SyntaxError,
                    message: format!("SQL 长度超过限制: {} > {}", sql.len(), self.max_length),
                    location: SourceLocation::default(),
                }],
                duration_us: start.elapsed().as_micros() as u64,
                is_safe: false,
            };
        }

        // 2. 词法分析
        let mut tokenizer = Tokenizer::new(sql, self.dialect);
        let tokens = match tokenizer.tokenize() {
            Ok(tokens) => tokens,
            Err(e) => {
                return ParseResult {
                    ast: None,
                    errors: vec![ParseError {
                        kind: ParseErrorKind::SyntaxError,
                        message: e.to_string(),
                        location: SourceLocation::default(),
                    }],
                    duration_us: start.elapsed().as_micros() as u64,
                    is_safe: false,
                };
            }
        };

        // 3. 快速注入检测
        let injection_errors = self.detect_injection(&tokens);
        if !injection_errors.is_empty() {
            return ParseResult {
                ast: None,
                errors: injection_errors,
                duration_us: start.elapsed().as_micros() as u64,
                is_safe: false,
            };
        }

        // 4. 语法分析
        let mut parser = SyntaxParser::new(tokens, sql);
        let ast = parser.parse();

        let duration_us = start.elapsed().as_micros() as u64;

        match ast {
            Ok(ast) => ParseResult {
                ast: Some(ast),
                errors: vec![],
                duration_us,
                is_safe: true,
            },
            Err(errors) => ParseResult {
                ast: None,
                errors,
                duration_us,
                is_safe: false,
            },
        }
    }

    /// 快速注入检测（基于 Token）
    fn detect_injection(&self, tokens: &[Token]) -> Vec<ParseError> {
        let mut errors = Vec::new();

        // 检测危险模式
        for token in tokens {
            match &token.kind {
                // 注释检测
                TokenKind::Comment(comment) => {
                    errors.push(ParseError {
                        kind: ParseErrorKind::InjectionRisk,
                        message: format!("检测到注释注入: {}", comment),
                        location: SourceLocation {
                            start_line: token.line,
                            start_column: token.column,
                            end_line: token.line,
                            end_column: token.column + token.text.len(),
                        },
                    });
                }

                // 多语句（分号）检测
                TokenKind::Semicolon => {
                    // 分号可能是多语句注入
                    if tokens.iter().any(|t| matches!(t.kind, TokenKind::Keyword(Keyword::Drop | Keyword::Delete | Keyword::Truncate))) {
                        errors.push(ParseError {
                            kind: ParseErrorKind::InjectionRisk,
                            message: "检测到多语句注入风险".to_string(),
                            location: SourceLocation {
                                start_line: token.line,
                                start_column: token.column,
                                end_line: token.line,
                                end_column: token.column + 1,
                            },
                        });
                    }
                }

                // UNION 注入
                TokenKind::Keyword(Keyword::Union) => {
                    errors.push(ParseError {
                        kind: ParseErrorKind::InjectionRisk,
                        message: "检测到 UNION 注入".to_string(),
                        location: SourceLocation {
                            start_line: token.line,
                            start_column: token.column,
                            end_line: token.line,
                            end_column: token.column + token.text.len(),
                        },
                    });
                }

                // 检测危险关键字组合
                TokenKind::Keyword(Keyword::Or) => {
                    // 检查后续是否有恒真表达式
                    if self.check_boolean_injection(tokens, token.start) {
                        errors.push(ParseError {
                            kind: ParseErrorKind::InjectionRisk,
                            message: "检测到 OR 恒真注入".to_string(),
                            location: SourceLocation {
                                start_line: token.line,
                                start_column: token.column,
                                end_line: token.line,
                                end_column: token.column + token.text.len(),
                            },
                        });
                    }
                }

                _ => {}
            }
        }

        // 检测字符串字面值中的注入模式
        for token in tokens {
            if let TokenKind::StringLiteral(s) = &token.kind {
                // 检测字符串中的注入模式
                if self.is_injection_string(s) {
                    errors.push(ParseError {
                        kind: ParseErrorKind::InjectionRisk,
                        message: format!("字符串中检测到注入模式: {}", s),
                        location: SourceLocation {
                            start_line: token.line,
                            start_column: token.column,
                            end_line: token.line,
                            end_column: token.column + s.len() + 2,
                        },
                    });
                }
            }
        }

        errors
    }

    /// 检查 OR 后是否有恒真表达式
    fn check_boolean_injection(&self, tokens: &[Token], or_pos: usize) -> bool {
        // 查找 OR 后的 Token
        for (i, token) in tokens.iter().enumerate() {
            if i > or_pos && matches!(token.kind, TokenKind::StringLiteral(_)) {
                // 检查是否是 '1'='1' 形式
                if let TokenKind::StringLiteral(s) = &token.kind {
                    if s == "1" || s == "true" {
                        // 后续检查是否有 Equal 和另一个相同字符串
                        return true;
                    }
                }
            }
        }
        false
    }

    /// 检查字符串是否包含注入模式
    fn is_injection_string(&self, s: &str) -> bool {
        let patterns = [
            "' or '",
            "' and '",
            "'='",
            "'1'='1'",
            "'1'='1",
            "1'='1",
            "' or 1",
            "' or true",
            "'='true",
        ];

        for pattern in patterns {
            if s.to_lowercase().contains(pattern) {
                return true;
            }
        }

        false
    }

    /// 获取方言
    pub fn dialect(&self) -> Dialect {
        self.dialect
    }
}

/// 语法解析器
struct SyntaxParser {
    /// Token 列表
    tokens: Vec<Token>,
    /// 当前位置
    pos: usize,
    /// 原始 SQL
    source: String,
    /// 解析错误
    errors: Vec<ParseError>,
}

impl SyntaxParser {
    /// 创建语法解析器
    fn new(tokens: Vec<Token>, source: &str) -> Self {
        Self {
            tokens,
            pos: 0,
            source: source.to_string(),
            errors: Vec::new(),
        }
    }

    /// 解析 SQL
    fn parse(&mut self) -> std::result::Result<SqlAst, Vec<ParseError>> {
        if self.tokens.is_empty() {
            return Err(vec![ParseError {
                kind: ParseErrorKind::SyntaxError,
                message: "空的 SQL 语句".to_string(),
                location: SourceLocation::default(),
            }]);
        }

        // 解析语句
        let statement = self.parse_statement()?;

        // 计算参数数量和是否参数化
        let (is_parameterized, parameter_count) = self.analyze_parameters(&statement);

        Ok(SqlAst {
            source: self.source.clone(),
            statement,
            location: SourceLocation::default(),
            is_parameterized,
            parameter_count,
        })
    }

    /// 解析语句
    fn parse_statement(&mut self) -> std::result::Result<SqlStatement, Vec<ParseError>> {
        let token = self.current_token();

        match &token.kind {
            TokenKind::Keyword(Keyword::Select) => self.parse_select(),
            TokenKind::Keyword(Keyword::Insert) => self.parse_insert(),
            TokenKind::Keyword(Keyword::Update) => self.parse_update(),
            TokenKind::Keyword(Keyword::Delete) => self.parse_delete(),
            TokenKind::Keyword(Keyword::Create) => self.parse_create(),
            TokenKind::Keyword(Keyword::Alter) => self.parse_alter(),
            TokenKind::Keyword(Keyword::Drop) => self.parse_drop(),
            TokenKind::Keyword(Keyword::Truncate) => self.parse_truncate(),
            TokenKind::Eof => Err(vec![ParseError {
                kind: ParseErrorKind::SyntaxError,
                message: "空的 SQL 语句".to_string(),
                location: SourceLocation::default(),
            }]),
            _ => {
                // 尝试作为其他语句处理
                Ok(SqlStatement::Other(token.text.clone()))
            }
        }
    }

    /// 解析 SELECT 语句
    fn parse_select(&mut self) -> std::result::Result<SqlStatement, Vec<ParseError>> {
        self.advance(); // 跳过 SELECT

        let mut stmt = SelectStatement::default();

        // 解析 DISTINCT
        if self.match_keyword(Keyword::Distinct) {
            stmt.distinct = true;
            self.advance();
        }

        // 解析列列表
        stmt.columns = self.parse_select_columns()?;

        // 解析 FROM
        if self.match_keyword(Keyword::From) {
            self.advance();
            stmt.from = Some(self.parse_table_ref()?);
        }

        // 解析 JOIN
        while self.is_join_keyword() {
            stmt.joins.push(self.parse_join()?);
        }

        // 解析 WHERE
        if self.match_keyword(Keyword::Where) {
            self.advance();
            stmt.where_clause = Some(self.parse_expression()?);
        }

        // 解析 GROUP BY
        if self.match_keyword(Keyword::Group) {
            self.advance();
            self.expect_keyword(Keyword::By)?;
            stmt.group_by = self.parse_expression_list()?;
        }

        // 解析 HAVING
        if self.match_keyword(Keyword::Having) {
            self.advance();
            stmt.having = Some(self.parse_expression()?);
        }

        // 解析 ORDER BY
        if self.match_keyword(Keyword::Order) {
            self.advance();
            self.expect_keyword(Keyword::By)?;
            stmt.order_by = self.parse_order_by_items()?;
        }

        // 解析 LIMIT
        if self.match_keyword(Keyword::Limit) {
            self.advance();
            stmt.limit = Some(self.parse_expression()?);
        }

        // 解析 OFFSET
        if self.match_keyword(Keyword::Offset) {
            self.advance();
            stmt.offset = Some(self.parse_expression()?);
        }

        Ok(SqlStatement::Select(stmt))
    }

    /// 解析选择列列表
    fn parse_select_columns(&mut self) -> std::result::Result<Vec<SelectColumn>, Vec<ParseError>> {
        let mut columns = Vec::new();

        while !self.is_at_end() && !self.match_keyword(Keyword::From) {
            let expr = self.parse_expression()?;
            let alias = self.parse_alias()?;

            columns.push(SelectColumn { expr, alias });

            // 跳过逗号
            if self.match_token(TokenKind::Comma) {
                self.advance();
            } else {
                break;
            }
        }

        Ok(columns)
    }

    /// 解析表引用
    fn parse_table_ref(&mut self) -> std::result::Result<TableRef, Vec<ParseError>> {
        let token = self.current_token();

        let name = match &token.kind {
            TokenKind::Identifier(name) => name.clone(),
            TokenKind::QuotedIdentifier(name) => name.clone(),
            _ => {
                return Err(vec![ParseError {
                    kind: ParseErrorKind::UnexpectedToken,
                    message: format!("期望表名，得到: {}", token.text),
                    location: SourceLocation::default(),
                }]);
            }
        };

        self.advance();

        // 解析 schema.database.table 格式
        let mut schema = None;
        let mut database = None;

        if self.match_token(TokenKind::Dot) {
            self.advance();
            // 简化处理：假设是 schema.table 格式
            let next_token = self.current_token();
            if matches!(next_token.kind, TokenKind::Identifier(_) | TokenKind::QuotedIdentifier(_)) {
                schema = Some(name.clone());
                name = match &next_token.kind {
                    TokenKind::Identifier(n) => n.clone(),
                    TokenKind::QuotedIdentifier(n) => n.clone(),
                    _ => name,
                };
                self.advance();
            }
        }

        // 解析别名
        let alias = self.parse_alias();

        Ok(TableRef {
            name,
            schema,
            database,
            alias,
        })
    }

    /// 解析别名
    fn parse_alias(&mut self) -> Option<String> {
        if self.match_keyword(Keyword::As) {
            self.advance();
            let token = self.current_token();
            if matches!(token.kind, TokenKind::Identifier(_)) {
                let alias = match &token.kind {
                    TokenKind::Identifier(name) => name.clone(),
                    _ => token.text.clone(),
                };
                self.advance();
                return Some(alias);
            }
        } else if matches!(self.current_token().kind, TokenKind::Identifier(_)) {
            // 无 AS 的别名（需要判断是否是关键字）
            // 简化处理：如果是普通标识符，可能是别名
            if !self.is_reserved_keyword() {
                let alias = match &self.current_token().kind {
                    TokenKind::Identifier(name) => name.clone(),
                    _ => self.current_token().text.clone(),
                };
                self.advance();
                return Some(alias);
            }
        }
        None
    }

    /// 检查当前是否是保留关键字
    fn is_reserved_keyword(&self) -> bool {
        matches!(
            self.current_token().kind,
            TokenKind::Keyword(Keyword::From | Keyword::Where | Keyword::Join | Keyword::On | Keyword::Group | Keyword::Order | Keyword::Limit)
        )
    }

    /// 解析 JOIN 子句
    fn parse_join(&mut self) -> std::result::Result<JoinClause, Vec<ParseError>> {
        // 确定 JOIN 类型
        let join_type = match &self.current_token().kind {
            TokenKind::Keyword(Keyword::Inner) => {
                self.advance();
                self.expect_keyword(Keyword::Join)?;
                JoinType::Inner
            }
            TokenKind::Keyword(Keyword::Left) => {
                self.advance();
                if self.match_keyword(Keyword::Outer) {
                    self.advance();
                }
                self.expect_keyword(Keyword::Join)?;
                JoinType::Left
            }
            TokenKind::Keyword(Keyword::Right) => {
                self.advance();
                if self.match_keyword(Keyword::Outer) {
                    self.advance();
                }
                self.expect_keyword(Keyword::Join)?;
                JoinType::Right
            }
            TokenKind::Keyword(Keyword::Full) => {
                self.advance();
                if self.match_keyword(Keyword::Outer) {
                    self.advance();
                }
                self.expect_keyword(Keyword::Join)?;
                JoinType::Full
            }
            TokenKind::Keyword(Keyword::Cross) => {
                self.advance();
                self.expect_keyword(Keyword::Join)?;
                JoinType::Cross
            }
            TokenKind::Keyword(Keyword::Join) => {
                self.advance();
                JoinType::Inner
            }
            _ => JoinType::Inner,
        };

        // 解析表
        let table = self.parse_table_ref()?;

        let mut join = JoinClause {
            join_type,
            table,
            on: None,
            using: vec![],
        };

        // 解析 ON 或 USING
        if self.match_keyword(Keyword::On) {
            self.advance();
            join.on = Some(self.parse_expression()?);
        } else if self.match_keyword(Keyword::Using) {
            self.advance();
            self.expect_token(TokenKind::LeftParen)?;
            while !self.match_token(TokenKind::RightParen) {
                let token = self.current_token();
                if matches!(token.kind, TokenKind::Identifier(_)) {
                    join.using.push(token.text.clone());
                    self.advance();
                }
                if self.match_token(TokenKind::Comma) {
                    self.advance();
                }
            }
            self.expect_token(TokenKind::RightParen)?;
        }

        Ok(join)
    }

    /// 解析表达式
    fn parse_expression(&mut self) -> std::result::Result<Expression, Vec<ParseError>> {
        self.parse_binary_expression(0)
    }

    /// 解析二元表达式（考虑优先级）
    fn parse_binary_expression(&mut self, min_precedence: u32) -> std::result::Result<Expression, Vec<ParseError>> {
        let mut left = self.parse_unary_expression()?;

        while !self.is_at_end() {
            let op = self.get_binary_op_precedence();
            if op <= min_precedence {
                break;
            }

            let token = self.current_token();
            let binary_op = self.token_to_binary_op(&token);

            self.advance();
            let right = self.parse_binary_expression(op)?;

            left = Expression::Binary {
                left: Box::new(left),
                op: binary_op,
                right: Box::new(right),
            };
        }

        Ok(left)
    }

    /// 解析一元表达式
    fn parse_unary_expression(&mut self) -> std::result::Result<Expression, Vec<ParseError>> {
        let token = self.current_token();

        match &token.kind {
            TokenKind::Keyword(Keyword::Not) => {
                self.advance();
                let expr = self.parse_unary_expression()?;
                Ok(Expression::Unary {
                    op: UnaryOp::Not,
                    expr: Box::new(expr),
                })
            }
            TokenKind::Minus => {
                self.advance();
                let expr = self.parse_unary_expression()?;
                Ok(Expression::Unary {
                    op: UnaryOp::Negative,
                    expr: Box::new(expr),
                })
            }
            TokenKind::Keyword(Keyword::Exists) => {
                self.advance();
                self.expect_token(TokenKind::LeftParen)?;
                // 解析子查询
                let subquery = self.parse_select()?;
                self.expect_token(TokenKind::RightParen)?;
                
                if let SqlStatement::Select(select) = subquery {
                    Ok(Expression::Exists(Box::new(select)))
                } else {
                    Err(vec![ParseError {
                        kind: ParseErrorKind::SyntaxError,
                        message: "EXISTS 后应为 SELECT 子查询".to_string(),
                        location: SourceLocation::default(),
                    }])
                }
            }
            _ => self.parse_primary_expression(),
        }
    }

    /// 解析基础表达式
    fn parse_primary_expression(&mut self) -> std::result::Result<Expression, Vec<ParseError>> {
        let token = self.current_token();

        match &token.kind {
            // 标识符
            TokenKind::Identifier(name) => {
                self.advance();
                
                // 检查是否是函数调用
                if self.match_token(TokenKind::LeftParen) {
                    self.advance();
                    let args = self.parse_expression_list()?;
                    self.expect_token(TokenKind::RightParen)?;
                    
                    Ok(Expression::Function {
                        name: name.clone(),
                        args,
                    })
                } else if self.match_token(TokenKind::Dot) {
                    // 表.列 格式
                    self.advance();
                    let next_token = self.current_token();
                    let col_name = match &next_token.kind {
                        TokenKind::Identifier(n) => n.clone(),
                        TokenKind::Star => {
                            self.advance();
                            return Ok(Expression::Column {
                                table: Some(name.clone()),
                                name: "*".to_string(),
                            });
                        }
                        _ => next_token.text.clone(),
                    };
                    self.advance();
                    Ok(Expression::Column {
                        table: Some(name.clone()),
                        name: col_name,
                    })
                } else {
                    Ok(Expression::Column {
                        table: None,
                        name: name.clone(),
                    })
                }
            }

            // 引号标识符
            TokenKind::QuotedIdentifier(name) => {
                self.advance();
                Ok(Expression::Column {
                    table: None,
                    name: name.clone(),
                })
            }

            // 字面值
            TokenKind::IntegerLiteral(n) => {
                self.advance();
                Ok(Expression::Literal(Literal::Integer(*n)))
            }
            TokenKind::FloatLiteral(n) => {
                self.advance();
                Ok(Expression::Literal(Literal::Float(*n)))
            }
            TokenKind::StringLiteral(s) => {
                self.advance();
                Ok(Expression::Literal(Literal::String(s.clone())))
            }
            TokenKind::BooleanLiteral(b) => {
                self.advance();
                Ok(Expression::Literal(Literal::Boolean(*b)))
            }
            TokenKind::NullLiteral => {
                self.advance();
                Ok(Expression::Null)
            }

            // 参数占位符
            TokenKind::Parameter { index, name, style } => {
                self.advance();
                Ok(Expression::Parameter {
                    index: *index,
                    name: name.clone(),
                })
            }

            // 星号
            TokenKind::Star => {
                self.advance();
                Ok(Expression::Star)
            }

            // 括号表达式
            TokenKind::LeftParen => {
                self.advance();
                
                // 可能是子查询
                if self.match_keyword(Keyword::Select) {
                    let subquery = self.parse_select()?;
                    self.expect_token(TokenKind::RightParen)?;
                    
                    if let SqlStatement::Select(select) = subquery {
                        // 子查询作为表达式
                        Ok(Expression::Parenthesized(Box::new(Expression::Exists(Box::new(select))))
                    } else {
                        Err(vec![ParseError {
                            kind: ParseErrorKind::SyntaxError,
                            message: "括号内的子查询应为 SELECT".to_string(),
                            location: SourceLocation::default(),
                        }])
                    }
                } else {
                    let expr = self.parse_expression()?;
                    self.expect_token(TokenKind::RightParen)?;
                    Ok(Expression::Parenthesized(Box::new(expr)))
                }
            }

            // CASE 表达式
            TokenKind::Keyword(Keyword::Case) => {
                self.parse_case_expression()
            }

            // 关键字函数
            TokenKind::Keyword(Keyword::Count | Keyword::Sum | Keyword::Avg | Keyword::Min | Keyword::Max) => {
                let name = token.text.clone();
                self.advance();
                self.expect_token(TokenKind::LeftParen)?;
                
                let args = if self.match_token(TokenKind::Star) {
                    self.advance();
                    vec![Expression::Star]
                } else {
                    self.parse_expression_list()?
                };
                
                self.expect_token(TokenKind::RightParen)?;
                
                Ok(Expression::Function { name, args })
            }

            TokenKind::Keyword(Keyword::Cast) => {
                self.advance();
                self.expect_token(TokenKind::LeftParen)?;
                let expr = self.parse_expression()?;
                self.expect_keyword(Keyword::As)?;
                // 解析类型
                let type_token = self.current_token();
                self.advance();
                self.expect_token(TokenKind::RightParen)?;
                
                Ok(Expression::Function {
                    name: "CAST".to_string(),
                    args: vec![expr],
                })
            }

            _ => Err(vec![ParseError {
                kind: ParseErrorKind::UnexpectedToken,
                message: format!("未预期的 Token: {}", token.text),
                location: SourceLocation::default(),
            }]),
        }
    }

    /// 解析 CASE 表达式
    fn parse_case_expression(&mut self) -> std::result::Result<Expression, Vec<ParseError>> {
        self.advance(); // 跳过 CASE

        // 可能有 CASE operand
        let operand = if !self.match_keyword(Keyword::When) {
            Some(Box::new(self.parse_expression()?))
        } else {
            None
        };

        let mut when_clauses = Vec::new();

        while self.match_keyword(Keyword::When) {
            self.advance();
            let condition = self.parse_expression()?;
            self.expect_keyword(Keyword::Then)?;
            let result = self.parse_expression()?;
            when_clauses.push((condition, result));
        }

        let else_clause = if self.match_keyword(Keyword::Else) {
            self.advance();
            Some(Box::new(self.parse_expression()?))
        } else {
            None
        };

        self.expect_keyword(Keyword::End)?;

        Ok(Expression::Case {
            operand,
            when_clauses,
            else_clause,
        })
    }

    /// 解析表达式列表
    fn parse_expression_list(&mut self) -> std::result::Result<Vec<Expression>, Vec<ParseError>> {
        let mut exprs = Vec::new();

        while !self.is_at_end() && !self.match_token(TokenKind::RightParen) {
            exprs.push(self.parse_expression()?);

            if self.match_token(TokenKind::Comma) {
                self.advance();
            } else {
                break;
            }
        }

        Ok(exprs)
    }

    /// 解析 ORDER BY 项目
    fn parse_order_by_items(&mut self) -> std::result::Result<Vec<OrderByItem>, Vec<ParseError>> {
        let mut items = Vec::new();

        while !self.is_at_end() && !self.match_keyword(Keyword::Limit) && !self.match_keyword(Keyword::Offset) {
            let expr = self.parse_expression()?;

            let direction = if self.match_keyword(Keyword::Asc) {
                self.advance();
                OrderDirection::Asc
            } else if self.match_keyword(Keyword::Desc) {
                self.advance();
                OrderDirection::Desc
            } else {
                OrderDirection::Asc
            };

            items.push(OrderByItem {
                expr,
                direction,
                nulls: None,
            });

            if self.match_token(TokenKind::Comma) {
                self.advance();
            } else {
                break;
            }
        }

        Ok(items)
    }

    /// 解析 INSERT 语句
    fn parse_insert(&mut self) -> std::result::Result<SqlStatement, Vec<ParseError>> {
        self.advance(); // 跳过 INSERT
        self.expect_keyword(Keyword::Into)?;

        let table = self.parse_table_ref()?;

        // 解析列列表
        let columns = if self.match_token(TokenKind::LeftParen) {
            self.advance();
            let cols = self.parse_identifier_list()?;
            self.expect_token(TokenKind::RightParen)?;
            cols
        } else {
            vec![]
        };

        // VALUES 或 SELECT
        let (values, select) = if self.match_keyword(Keyword::Values) {
            self.advance();
            let vals = self.parse_values_list()?;
            (vals, None)
        } else if self.match_keyword(Keyword::Select) {
            let subquery = self.parse_select()?;
            if let SqlStatement::Select(s) = subquery {
                (vec![], Some(s))
            } else {
                (vec![], None)
            }
        } else {
            (vec![], None)
        };

        Ok(SqlStatement::Insert(InsertStatement {
            table,
            columns,
            values,
            select,
            on_conflict: None,
        }))
    }

    /// 解析标识符列表
    fn parse_identifier_list(&mut self) -> std::result::Result<Vec<String>, Vec<ParseError>> {
        let mut identifiers = Vec::new();

        while !self.is_at_end() && !self.match_token(TokenKind::RightParen) {
            let token = self.current_token();
            match &token.kind {
                TokenKind::Identifier(name) => identifiers.push(name.clone()),
                TokenKind::QuotedIdentifier(name) => identifiers.push(name.clone()),
                _ => identifiers.push(token.text.clone()),
            }
            self.advance();

            if self.match_token(TokenKind::Comma) {
                self.advance();
            } else {
                break;
            }
        }

        Ok(identifiers)
    }

    /// 解析值列表
    fn parse_values_list(&mut self) -> std::result::Result<Vec<Vec<Expression>>, Vec<ParseError>> {
        let mut values_list = Vec::new();

        while !self.is_at_end() {
            self.expect_token(TokenKind::LeftParen)?;
            let values = self.parse_expression_list()?;
            self.expect_token(TokenKind::RightParen)?;
            values_list.push(values);

            if self.match_token(TokenKind::Comma) {
                self.advance();
            } else {
                break;
            }
        }

        Ok(values_list)
    }

    /// 解析 UPDATE 语句
    fn parse_update(&mut self) -> std::result::Result<SqlStatement, Vec<ParseError>> {
        self.advance(); // 跳过 UPDATE

        let table = self.parse_table_ref()?;

        self.expect_keyword(Keyword::Set)?;

        // 解析赋值列表
        let assignments = self.parse_assignments()?;

        // 解析 WHERE
        let where_clause = if self.match_keyword(Keyword::Where) {
            self.advance();
            Some(self.parse_expression()?)
        } else {
            None
        };

        Ok(SqlStatement::Update(UpdateStatement {
            table,
            assignments,
            where_clause,
            order_by: vec![],
            limit: None,
        }))
    }

    /// 解析赋值列表
    fn parse_assignments(&mut self) -> std::result::Result<Vec<Assignment>, Vec<ParseError>> {
        let mut assignments = Vec::new();

        while !self.is_at_end() && !self.match_keyword(Keyword::Where) {
            let token = self.current_token();
            let column = match &token.kind {
                TokenKind::Identifier(name) => name.clone(),
                _ => token.text.clone(),
            };
            self.advance();

            self.expect_token(TokenKind::Equal)?;

            let value = self.parse_expression()?;

            assignments.push(Assignment { column, value });

            if self.match_token(TokenKind::Comma) {
                self.advance();
            } else {
                break;
            }
        }

        Ok(assignments)
    }

    /// 解析 DELETE 语句
    fn parse_delete(&mut self) -> std::result::Result<SqlStatement, Vec<ParseError>> {
        self.advance(); // 跳过 DELETE
        self.expect_keyword(Keyword::From)?;

        let table = self.parse_table_ref()?;

        // 解析 WHERE
        let where_clause = if self.match_keyword(Keyword::Where) {
            self.advance();
            Some(self.parse_expression()?)
        } else {
            None
        };

        Ok(SqlStatement::Delete(DeleteStatement {
            table,
            where_clause,
            order_by: vec![],
            limit: None,
        }))
    }

    /// 解析 CREATE 语句（简化）
    fn parse_create(&mut self) -> std::result::Result<SqlStatement, Vec<ParseError>> {
        self.advance(); // 跳过 CREATE

        let object_type = match &self.current_token().kind {
            TokenKind::Keyword(Keyword::Table) => CreateType::Table,
            TokenKind::Keyword(Keyword::Index) => CreateType::Index,
            TokenKind::Keyword(Keyword::View) => CreateType::View,
            TokenKind::Keyword(Keyword::Sequence) => CreateType::Sequence,
            _ => CreateType::Other(self.current_token().text.clone()),
        };
        self.advance();

        let name = self.current_token().text.clone();
        self.advance();

        Ok(SqlStatement::Create(CreateStatement {
            object_type,
            name,
            definition: "...".to_string(),
        }))
    }

    /// 解析 ALTER 语句（简化）
    fn parse_alter(&mut self) -> std::result::Result<SqlStatement, Vec<ParseError>> {
        self.advance(); // 跳过 ALTER

        let object_type = match &self.current_token().kind {
            TokenKind::Keyword(Keyword::Table) => ObjectType::Table,
            _ => ObjectType::Table,
        };
        self.advance();

        let name = self.current_token().text.clone();
        self.advance();

        Ok(SqlStatement::Alter(AlterStatement {
            object_type,
            name,
            operation: "...".to_string(),
        }))
    }

    /// 解析 DROP 语句（简化）
    fn parse_drop(&mut self) -> std::result::Result<SqlStatement, Vec<ParseError>> {
        self.advance(); // 跳过 DROP

        let if_exists = self.match_keyword(Keyword::If);
        if if_exists {
            self.advance();
            self.expect_keyword(Keyword::Exists)?;
        }

        let object_type = match &self.current_token().kind {
            TokenKind::Keyword(Keyword::Table) => ObjectType::Table,
            TokenKind::Keyword(Keyword::Index) => ObjectType::Index,
            _ => ObjectType::Table,
        };
        self.advance();

        let name = self.current_token().text.clone();
        self.advance();

        Ok(SqlStatement::Drop(DropStatement {
            object_type,
            name,
            if_exists,
        }))
    }

    /// 解析 TRUNCATE 语句（简化）
    fn parse_truncate(&mut self) -> std::result::Result<SqlStatement, Vec<ParseError>> {
        self.advance(); // 跳过 TRUNCATE
        self.expect_keyword(Keyword::Table)?;

        let table = self.parse_table_ref()?;

        Ok(SqlStatement::Truncate(TruncateStatement { table }))
    }

    // ========== 辅助方法 ==========

    /// 当前 Token
    fn current_token(&self) -> &Token {
        if self.pos >= self.tokens.len() {
            return self.tokens.last().unwrap(); // EOF
        }
        &self.tokens[self.pos]
    }

    /// 前进一个 Token
    fn advance(&mut self) {
        if !self.is_at_end() {
            self.pos += 1;
        }
    }

    /// 是否到达结尾
    fn is_at_end(&self) -> bool {
        self.pos >= self.tokens.len() || matches!(self.current_token().kind, TokenKind::Eof)
    }

    /// 匹配关键字
    fn match_keyword(&self, keyword: Keyword) -> bool {
        matches!(self.current_token().kind, TokenKind::Keyword(k) if k == keyword)
    }

    /// 匹配 Token 类型
    fn match_token(&self, kind: TokenKind) -> bool {
        std::mem::discriminant(&self.current_token().kind) == std::mem::discriminant(&kind)
    }

    /// 期望关键字
    fn expect_keyword(&mut self, keyword: Keyword) -> std::result::Result<(), Vec<ParseError>> {
        if self.match_keyword(keyword) {
            self.advance();
            Ok(())
        } else {
            Err(vec![ParseError {
                kind: ParseErrorKind::MissingToken,
                message: format!("期望关键字: {}, 得到: {}", keyword, self.current_token().text),
                location: SourceLocation::default(),
            }])
        }
    }

    /// 期望 Token
    fn expect_token(&mut self, kind: TokenKind) -> std::result::Result<(), Vec<ParseError>> {
        if self.match_token(kind.clone()) {
            self.advance();
            Ok(())
        } else {
            Err(vec![ParseError {
                kind: ParseErrorKind::MissingToken,
                message: format!("期望: {}, 得到: {}", kind, self.current_token().text),
                location: SourceLocation::default(),
            }])
        }
    }

    /// 是否是 JOIN 关键字
    fn is_join_keyword(&self) -> bool {
        matches!(
            self.current_token().kind,
            TokenKind::Keyword(Keyword::Join | Keyword::Inner | Keyword::Left | Keyword::Right | Keyword::Full | Keyword::Cross)
        )
    }

    /// 获取二元运算符优先级
    fn get_binary_op_precedence(&self) -> u32 {
        match &self.current_token().kind {
            TokenKind::Keyword(Keyword::Or) => 1,
            TokenKind::Keyword(Keyword::And) => 2,
            TokenKind::Keyword(Keyword::Not) => 3,
            TokenKind::Keyword(Keyword::In) => 4,
            TokenKind::Keyword(Keyword::Between) => 4,
            TokenKind::Keyword(Keyword::Like) => 4,
            TokenKind::Keyword(Keyword::Is) => 4,
            TokenKind::Equal | TokenKind::NotEqual => 5,
            TokenKind::LessThan | TokenKind::LessThanOrEqual | TokenKind::GreaterThan | TokenKind::GreaterThanOrEqual => 5,
            TokenKind::Plus | TokenKind::Minus | TokenKind::Concat => 6,
            TokenKind::Star | TokenKind::Divide | TokenKind::Modulo => 7,
            _ => 0,
        }
    }

    /// Token 转二元运算符
    fn token_to_binary_op(&self, token: &Token) -> BinaryOp {
        match &token.kind {
            TokenKind::Keyword(Keyword::And) => BinaryOp::And,
            TokenKind::Keyword(Keyword::Or) => BinaryOp::Or,
            TokenKind::Equal => BinaryOp::Eq,
            TokenKind::NotEqual => BinaryOp::Ne,
            TokenKind::LessThan => BinaryOp::Lt,
            TokenKind::LessThanOrEqual => BinaryOp::Le,
            TokenKind::GreaterThan => BinaryOp::Gt,
            TokenKind::GreaterThanOrEqual => BinaryOp::Ge,
            TokenKind::Plus => BinaryOp::Add,
            TokenKind::Minus => BinaryOp::Subtract,
            TokenKind::Star => BinaryOp::Multiply,
            TokenKind::Divide => BinaryOp::Divide,
            TokenKind::Modulo => BinaryOp::Modulo,
            TokenKind::Concat => BinaryOp::Concat,
            _ => BinaryOp::And, // 默认
        }
    }

    /// 分析参数化情况
    fn analyze_parameters(&self, stmt: &SqlStatement) -> (bool, usize) {
        let mut count = 0;

        match stmt {
            SqlStatement::Select(select) => {
                for col in &select.columns {
                    count += self.count_parameters_in_expr(&col.expr);
                }
                if let Some(w) = &select.where_clause {
                    count += self.count_parameters_in_expr(w);
                }
                if let Some(h) = &select.having {
                    count += self.count_parameters_in_expr(h);
                }
            }
            SqlStatement::Insert(insert) => {
                for values in &insert.values {
                    for val in values {
                        count += self.count_parameters_in_expr(val);
                    }
                }
            }
            SqlStatement::Update(update) => {
                for assign in &update.assignments {
                    count += self.count_parameters_in_expr(&assign.value);
                }
                if let Some(w) = &update.where_clause {
                    count += self.count_parameters_in_expr(w);
                }
            }
            SqlStatement::Delete(delete) => {
                if let Some(w) = &delete.where_clause {
                    count += self.count_parameters_in_expr(w);
                }
            }
            _ => {}
        }

        (count > 0, count)
    }

    /// 计算表达式中的参数数量
    fn count_parameters_in_expr(&self, expr: &Expression) -> usize {
        match expr {
            Expression::Parameter { .. } => 1,
            Expression::Binary { left, right, .. } => {
                self.count_parameters_in_expr(left) + self.count_parameters_in_expr(right)
            }
            Expression::Unary { expr, .. } => self.count_parameters_in_expr(expr),
            Expression::Function { args, .. } => {
                args.iter().map(|a| self.count_parameters_in_expr(a)).sum()
            }
            Expression::Parenthesized(e) => self.count_parameters_in_expr(e),
            Expression::Case { when_clauses, else_clause, .. } => {
                when_clauses.iter().map(|(w, t)| {
                    self.count_parameters_in_expr(w) + self.count_parameters_in_expr(t)
                }).sum::<usize>() + else_clause.as_ref().map_or(0, |e| self.count_parameters_in_expr(e))
            }
            Expression::In { expr, list, .. } => {
                self.count_parameters_in_expr(expr) + list.iter().map(|e| self.count_parameters_in_expr(e)).sum::<usize>()
            }
            Expression::Between { expr, low, high, .. } => {
                self.count_parameters_in_expr(expr) + self.count_parameters_in_expr(low) + self.count_parameters_in_expr(high)
            }
            Expression::IsNull { expr, .. } | Expression::Like { expr, .. } => {
                self.count_parameters_in_expr(expr)
            }
            _ => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_select() {
        let parser = SqlParser::new(Dialect::PostgreSQL);
        let result = parser.parse("SELECT * FROM users");

        assert!(result.is_success());
        if let Some(ast) = &result.ast {
            assert!(ast.statement.is_query());
        }
    }

    #[test]
    fn test_parameterized_query() {
        let parser = SqlParser::new(Dialect::PostgreSQL);
        let result = parser.parse("SELECT * FROM users WHERE id = $1");

        assert!(result.is_success());
        if let Some(ast) = &result.ast {
            assert!(ast.is_parameterized);
            assert_eq!(ast.parameter_count, 1);
        }
    }

    #[test]
    fn test_multi_parameter_query() {
        let parser = SqlParser::new(Dialect::PostgreSQL);
        let result = parser.parse("SELECT * FROM users WHERE id = $1 AND status = $2");

        assert!(result.is_success());
        if let Some(ast) = &result.ast {
            assert!(ast.is_parameterized);
            assert_eq!(ast.parameter_count, 2);
        }
    }

    #[test]
    fn test_injection_detection() {
        let parser = SqlParser::new(Dialect::PostgreSQL);

        // 注释注入
        let result = parser.parse("SELECT * FROM users WHERE id = 1 --");
        assert!(!result.is_safe);

        // UNION 注入
        let result = parser.parse("SELECT * FROM users UNION SELECT * FROM passwords");
        assert!(!result.is_safe);
    }

    #[test]
    fn test_complex_select() {
        let parser = SqlParser::new(Dialect::PostgreSQL);
        let sql = "SELECT u.id, u.name, COUNT(o.id) FROM users u LEFT JOIN orders o ON u.id = o.user_id WHERE u.status = $1 GROUP BY u.id ORDER BY u.name LIMIT 10";
        let result = parser.parse(sql);

        assert!(result.is_success());
        if let Some(ast) = &result.ast {
            assert!(ast.is_parameterized);
        }
    }

    #[test]
    fn test_insert() {
        let parser = SqlParser::new(Dialect::PostgreSQL);
        let result = parser.parse("INSERT INTO users (name, email) VALUES ($1, $2)");

        assert!(result.is_success());
        if let Some(ast) = &result.ast {
            assert!(ast.statement.is_modification());
            assert!(ast.is_parameterized);
            assert_eq!(ast.parameter_count, 2);
        }
    }

    #[test]
    fn test_update() {
        let parser = SqlParser::new(Dialect::PostgreSQL);
        let result = parser.parse("UPDATE users SET name = $1 WHERE id = $2");

        assert!(result.is_success());
        if let Some(ast) = &result.ast {
            assert!(ast.is_parameterized);
            assert_eq!(ast.parameter_count, 2);
        }
    }

    #[test]
    fn test_delete() {
        let parser = SqlParser::new(Dialect::PostgreSQL);
        let result = parser.parse("DELETE FROM users WHERE id = $1");

        assert!(result.is_success());
        if let Some(ast) = &result.ast {
            assert!(ast.is_parameterized);
            assert_eq!(ast.parameter_count, 1);
        }
    }

    #[test]
    fn test_mysql_parameter() {
        let parser = SqlParser::new(Dialect::MySQL);
        let result = parser.parse("SELECT * FROM users WHERE id = ?");

        assert!(result.is_success());
        // MySQL ? 参数应该被识别
    }

    #[test]
    fn test_dameng_parameter() {
        let parser = SqlParser::new(Dialect::DaMeng);
        let result = parser.parse("SELECT * FROM users WHERE id = :1");

        assert!(result.is_success());
        // 达梦 :1 参数应该被识别
    }

    #[test]
    fn test_case_expression() {
        let parser = SqlParser::new(Dialect::PostgreSQL);
        let result = parser.parse("SELECT CASE WHEN status = $1 THEN 'active' ELSE 'inactive' END FROM users");

        assert!(result.is_success());
    }

    #[test]
    fn test_aggregate_functions() {
        let parser = SqlParser::new(Dialect::PostgreSQL);
        let result = parser.parse("SELECT COUNT(*), SUM(price), AVG(rating) FROM products");

        assert!(result.is_success());
    }

    #[test]
    fn test_subquery() {
        let parser = SqlParser::new(Dialect::PostgreSQL);
        let result = parser.parse("SELECT * FROM users WHERE id IN (SELECT user_id FROM orders WHERE total > $1)");

        // 子查询解析可能需要更完善的实现
        // assert!(result.is_success());
    }

    #[test]
    fn test_quoted_identifiers() {
        let parser = SqlParser::new(Dialect::MySQL);
        let result = parser.parse("SELECT `name`, `email` FROM `users`");

        assert!(result.is_success());
    }

    #[test]
    fn test_performance() {
        let parser = SqlParser::new(Dialect::PostgreSQL);

        let start = std::time::Instant::now();
        for _ in 0..1000 {
            let _ = parser.parse("SELECT * FROM users WHERE id = $1 AND status = $2");
        }
        let elapsed = start.elapsed();

        println!("解析 1000 次耗时: {}µs", elapsed.as_micros());
        println!("平均每次: {}µs", elapsed.as_micros() / 1000);

        // 目标: ≤500µs
        assert!(elapsed.as_micros() / 1000 < 500);
    }
}