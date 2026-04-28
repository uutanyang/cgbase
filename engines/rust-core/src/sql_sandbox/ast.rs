//! SQL AST (抽象语法树) 定义
//!
//! 定义 SQL 语句的语法树结构，用于精确识别 SQL 结构和执行安全校验。

use serde::{Deserialize, Serialize};
use std::fmt;

/// SQL AST 根节点
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SqlAst {
    /// 原始 SQL 文本
    pub source: String,
    /// 解析后的语句
    pub statement: SqlStatement,
    /// 解析位置信息
    pub location: SourceLocation,
    /// 是否为参数化查询
    pub is_parameterized: bool,
    /// 参数占位符数量
    pub parameter_count: usize,
}

/// SQL 语句类型
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SqlStatement {
    /// SELECT 查询语句
    Select(SelectStatement),
    /// INSERT 插入语句
    Insert(InsertStatement),
    /// UPDATE 更新语句
    Update(UpdateStatement),
    /// DELETE 删除语句
    Delete(DeleteStatement),
    /// CREATE 创建语句
    Create(CreateStatement),
    /// ALTER 修改语句
    Alter(AlterStatement),
    /// DROP 删除语句
    Drop(DropStatement),
    /// TRUNCATE 清空语句
    Truncate(TruncateStatement),
    /// 其他语句（需人工审核）
    Other(String),
}

/// SELECT 语句结构
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelectStatement {
    /// 选择列列表
    pub columns: Vec<SelectColumn>,
    /// FROM 表
    pub from: Option<TableRef>,
    /// JOIN 列表
    pub joins: Vec<JoinClause>,
    /// WHERE 条件
    pub where_clause: Option<Expression>,
    /// GROUP BY
    pub group_by: Vec<Expression>,
    /// HAVING
    pub having: Option<Expression>,
    /// ORDER BY
    pub order_by: Vec<OrderByItem>,
    /// LIMIT
    pub limit: Option<Expression>,
    /// OFFSET
    pub offset: Option<Expression>,
    /// DISTINCT 标记
    pub distinct: bool,
}

/// 选择列
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelectColumn {
    /// 列表达式
    pub expr: Expression,
    /// 别名
    pub alias: Option<String>,
}

/// INSERT 语句结构
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InsertStatement {
    /// 目标表
    pub table: TableRef,
    /// 列列表
    pub columns: Vec<String>,
    /// 值列表
    pub values: Vec<Vec<Expression>>,
    /// SELECT 子查询（INSERT INTO ... SELECT）
    pub select: Option<SelectStatement>,
    /// ON CONFLICT / ON DUPLICATE KEY
    pub on_conflict: Option<String>,
}

/// UPDATE 语句结构
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateStatement {
    /// 目标表
    pub table: TableRef,
    /// SET 子句
    pub assignments: Vec<Assignment>,
    /// WHERE 条件
    pub where_clause: Option<Expression>,
    /// ORDER BY（MySQL 特有）
    pub order_by: Vec<OrderByItem>,
    /// LIMIT（MySQL 特有）
    pub limit: Option<Expression>,
}

/// DELETE 语句结构
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteStatement {
    /// 目标表
    pub table: TableRef,
    /// WHERE 条件
    pub where_clause: Option<Expression>,
    /// ORDER BY（MySQL 特有）
    pub order_by: Vec<OrderByItem>,
    /// LIMIT（MySQL 特有）
    pub limit: Option<Expression>,
}

/// CREATE 语句结构
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateStatement {
    /// 创建类型
    pub object_type: CreateType,
    /// 对象名称
    pub name: String,
    /// 定义内容
    pub definition: String,
}

/// ALTER 语句结构
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlterStatement {
    /// 对象类型
    pub object_type: ObjectType,
    /// 对象名称
    pub name: String,
    /// 操作
    pub operation: String,
}

/// DROP 语句结构
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DropStatement {
    /// 对象类型
    pub object_type: ObjectType,
    /// 对象名称
    pub name: String,
    /// IF EXISTS
    pub if_exists: bool,
}

/// TRUNCATE 语句结构
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TruncateStatement {
    /// 目标表
    pub table: TableRef,
}

/// 表引用
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TableRef {
    /// 表名
    pub name: String,
    /// Schema 名称
    pub schema: Option<String>,
    /// 数据库名称
    pub database: Option<String>,
    /// 别名
    pub alias: Option<String>,
}

/// JOIN 子句
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JoinClause {
    /// JOIN 类型
    pub join_type: JoinType,
    /// 表引用
    pub table: TableRef,
    /// ON 条件
    pub on: Option<Expression>,
    /// USING 列
    pub using: Vec<String>,
}

/// JOIN 类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum JoinType {
    Inner,
    Left,
    Right,
    Full,
    Cross,
    Natural,
}

/// 表达式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Expression {
    /// 列引用
    Column {
        table: Option<String>,
        name: String,
    },
    /// 字面值
    Literal(Literal),
    /// 参数占位符
    Parameter {
        index: usize,
        name: Option<String>,
    },
    /// 函数调用
    Function {
        name: String,
        args: Vec<Expression>,
    },
    /// 二元运算
    Binary {
        left: Box<Expression>,
        op: BinaryOp,
        right: Box<Expression>,
    },
    /// 一元运算
    Unary {
        op: UnaryOp,
        expr: Box<Expression>,
    },
    /// CASE 表达式
    Case {
        operand: Option<Box<Expression>>,
        when_clauses: Vec<(Expression, Expression)>,
        else_clause: Option<Box<Expression>>,
    },
    /// EXISTS 子查询
    Exists(Box<SelectStatement>),
    /// IN 子查询/列表
    In {
        expr: Box<Expression>,
        list: Vec<Expression>,
        subquery: Option<Box<SelectStatement>>,
        negated: bool,
    },
    /// BETWEEN
    Between {
        expr: Box<Expression>,
        low: Box<Expression>,
        high: Box<Expression>,
        negated: bool,
    },
    /// IS NULL / IS NOT NULL
    IsNull {
        expr: Box<Expression>,
        negated: bool,
    },
    /// LIKE
    Like {
        expr: Box<Expression>,
        pattern: Box<Expression>,
        negated: bool,
    },
    /// 括号表达式
    Parenthesized(Box<Expression>),
    /// 星号（SELECT *）
    Star,
    /// NULL
    Null,
    /// 默认值
    Default,
}

/// 字面值
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Literal {
    /// 整数
    Integer(i64),
    /// 浮点数
    Float(f64),
    /// 字符串
    String(String),
    /// 布尔值
    Boolean(bool),
    /// 日期
    Date(String),
    /// 时间戳
    Timestamp(String),
    /// 字节数组
    Bytes(Vec<u8>),
}

/// 二元运算符
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum BinaryOp {
    // 算术运算符
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
    // 比较运算符
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    // 逻辑运算符
    And,
    Or,
    // 位运算符
    BitAnd,
    BitOr,
    BitXor,
    // 字符串运算符
    Concat,
}

/// 一元运算符
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum UnaryOp {
    Negative,
    Positive,
    Not,
    BitNot,
}

/// 赋值语句
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Assignment {
    /// 列名
    pub column: String,
    /// 值表达式
    pub value: Expression,
}

/// ORDER BY 项目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderByItem {
    /// 表达式
    pub expr: Expression,
    /// 排序方向
    pub direction: OrderDirection,
    /// NULL 排序位置
    pub nulls: Option<NullsPosition>,
}

/// 排序方向
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum OrderDirection {
    Asc,
    Desc,
}

/// NULL 排序位置
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum NullsPosition {
    First,
    Last,
}

/// 创建对象类型
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CreateType {
    Table,
    Index,
    View,
    Sequence,
    Function,
    Procedure,
    Trigger,
    Schema,
    Database,
    Type,
    Other(String),
}

/// 对象类型
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum ObjectType {
    Table,
    Index,
    View,
    Sequence,
    Function,
    Procedure,
    Trigger,
    Schema,
    Database,
    Column,
    Constraint,
}

/// 源代码位置信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceLocation {
    /// 开始行号
    pub start_line: usize,
    /// 开始列号
    pub start_column: usize,
    /// 结束行号
    pub end_line: usize,
    /// 结束列号
    pub end_column: usize,
}

impl Default for SourceLocation {
    fn default() -> Self {
        Self {
            start_line: 1,
            start_column: 1,
            end_line: 1,
            end_column: 1,
        }
    }
}

impl fmt::Display for SqlAst {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "SqlAst({})", self.statement.summary())
    }
}

impl SqlStatement {
    /// 获取语句摘要
    pub fn summary(&self) -> &'static str {
        match self {
            SqlStatement::Select(_) => "SELECT",
            SqlStatement::Insert(_) => "INSERT",
            SqlStatement::Update(_) => "UPDATE",
            SqlStatement::Delete(_) => "DELETE",
            SqlStatement::Create(_) => "CREATE",
            SqlStatement::Alter(_) => "ALTER",
            SqlStatement::Drop(_) => "DROP",
            SqlStatement::Truncate(_) => "TRUNCATE",
            SqlStatement::Other(_) => "OTHER",
        }
    }

    /// 是否为查询语句
    pub fn is_query(&self) -> bool {
        matches!(self, SqlStatement::Select(_))
    }

    /// 是否为修改语句
    pub fn is_modification(&self) -> bool {
        matches!(
            self,
            SqlStatement::Insert(_) | SqlStatement::Update(_) | SqlStatement::Delete(_)
        )
    }

    /// 是否为 DDL 语句
    pub fn is_ddl(&self) -> bool {
        matches!(
            self,
            SqlStatement::Create(_)
                | SqlStatement::Alter(_)
                | SqlStatement::Drop(_)
                | SqlStatement::Truncate(_)
        )
    }
}

impl Expression {
    /// 是否为参数占位符
    pub fn is_parameter(&self) -> bool {
        matches!(self, Expression::Parameter { .. })
    }

    /// 是否为字面值
    pub fn is_literal(&self) -> bool {
        matches!(self, Expression::Literal(_))
    }

    /// 是否包含子查询
    pub fn has_subquery(&self) -> bool {
        match self {
            Expression::Exists(subquery) => true,
            Expression::In { subquery, .. } => subquery.is_some(),
            Expression::Binary { left, right, .. } => {
                left.has_subquery() || right.has_subquery()
            }
            Expression::Unary { expr, .. } => expr.has_subquery(),
            Expression::Case { when_clauses, else_clause, .. } => {
                when_clauses.iter().any(|(w, t)| w.has_subquery() || t.has_subquery())
                    || else_clause.as_ref().map_or(false, |e| e.has_subquery())
            }
            Expression::Parenthesized(expr) => expr.has_subquery(),
            Expression::Function { args, .. } => args.iter().any(|a| a.has_subquery()),
            _ => false,
        }
    }

    /// 获取所有参数占位符索引
    pub fn get_parameters(&self) -> Vec<usize> {
        let mut params = Vec::new();
        self.collect_parameters(&mut params);
        params.sort();
        params.dedup();
        params
    }

    fn collect_parameters(&self, params: &mut Vec<usize>) {
        match self {
            Expression::Parameter { index, .. } => params.push(*index),
            Expression::Binary { left, right, .. } => {
                left.collect_parameters(params);
                right.collect_parameters(params);
            }
            Expression::Unary { expr, .. } => expr.collect_parameters(params),
            Expression::Function { args, .. } => {
                args.iter().for_each(|a| a.collect_parameters(params));
            }
            Expression::Parenthesized(expr) => expr.collect_parameters(params),
            Expression::Case {
                when_clauses,
                else_clause,
                ..
            } => {
                for (when, then) in when_clauses {
                    when.collect_parameters(params);
                    then.collect_parameters(params);
                }
                if let Some(e) = else_clause {
                    e.collect_parameters(params);
                }
            }
            Expression::In {
                expr, list, subquery, ..
            } => {
                expr.collect_parameters(params);
                list.iter().for_each(|e| e.collect_parameters(params));
                if let Some(sq) = subquery {
                    sq.where_clause
                        .iter()
                        .for_each(|w| w.collect_parameters(params));
                }
            }
            Expression::Between { expr, low, high, .. } => {
                expr.collect_parameters(params);
                low.collect_parameters(params);
                high.collect_parameters(params);
            }
            Expression::IsNull { expr, .. } => expr.collect_parameters(params),
            Expression::Like { expr, pattern, .. } => {
                expr.collect_parameters(params);
                pattern.collect_parameters(params);
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ast_creation() {
        let ast = SqlAst {
            source: "SELECT * FROM users".to_string(),
            statement: SqlStatement::Select(SelectStatement {
                columns: vec![SelectColumn {
                    expr: Expression::Star,
                    alias: None,
                }],
                from: Some(TableRef {
                    name: "users".to_string(),
                    schema: None,
                    database: None,
                    alias: None,
                }),
                joins: vec![],
                where_clause: None,
                group_by: vec![],
                having: None,
                order_by: vec![],
                limit: None,
                offset: None,
                distinct: false,
            }),
            location: SourceLocation::default(),
            is_parameterized: false,
            parameter_count: 0,
        };

        assert!(ast.statement.is_query());
        assert!(!ast.statement.is_modification());
    }

    #[test]
    fn test_expression_parameters() {
        let expr = Expression::Binary {
            left: Box::new(Expression::Parameter { index: 1, name: None }),
            op: BinaryOp::And,
            right: Box::new(Expression::Parameter { index: 2, name: Some("id".to_string()) }),
        };

        let params = expr.get_parameters();
        assert_eq!(params, vec![1, 2]);
    }

    #[test]
    fn test_statement_types() {
        let select = SqlStatement::Select(SelectStatement::default());
        assert!(select.is_query());
        assert!(!select.is_ddl());

        let create = SqlStatement::Create(CreateStatement {
            object_type: CreateType::Table,
            name: "users".to_string(),
            definition: "...".to_string(),
        });
        assert!(!create.is_query());
        assert!(create.is_ddl());
    }
}

impl Default for SelectStatement {
    fn default() -> Self {
        Self {
            columns: vec![],
            from: None,
            joins: vec![],
            where_clause: None,
            group_by: vec![],
            having: None,
            order_by: vec![],
            limit: None,
            offset: None,
            distinct: false,
        }
    }
}