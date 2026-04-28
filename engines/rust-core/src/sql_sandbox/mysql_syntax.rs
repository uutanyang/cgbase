//! MySQL 特殊语法支持
//!
//! 处理 MySQL 特有的语法特性：
//! - 反引号标识符
//! - LIMIT OFFSET 顺序
//! - ON DUPLICATE KEY UPDATE
//! - REPLACE INTO
//! - AUTO_INCREMENT
//! - ENGINE/CHARSET 表选项

use crate::sql_sandbox::ast::*;
use crate::sql_sandbox::tokenizer::{Token, TokenKind, Keyword};

/// MySQL 特殊语句类型
#[derive(Debug, Clone)]
pub enum MySqlSpecialStatement {
    /// REPLACE INTO (MySQL 特有)
    ReplaceInto(ReplaceIntoStatement),
    /// LOAD DATA INFILE
    LoadData(LoadDataStatement),
}

/// REPLACE INTO 语句
#[derive(Debug, Clone)]
pub struct ReplaceIntoStatement {
    /// 目标表
    pub table: TableRef,
    /// 列列表
    pub columns: Vec<String>,
    /// 值列表
    pub values: Vec<Vec<Expression>>,
}

/// LOAD DATA 语句
#[derive(Debug, Clone)]
pub struct LoadDataStatement {
    /// 文件路径
    pub file_path: String,
    /// 目标表
    pub table: TableRef,
}

/// MySQL 表选项
#[derive(Debug, Clone)]
pub struct MySqlTableOptions {
    /// 存储引擎
    pub engine: Option<String>,
    /// 字符集
    pub charset: Option<String>,
    /// 排序规则
    pub collation: Option<String>,
    /// 自增起始值
    pub auto_increment: Option<u64>,
    /// 注释
    pub comment: Option<String>,
}

/// MySQL 特殊解析处理
pub struct MySqlSyntaxHandler;

impl MySqlSyntaxHandler {
    /// 检查是否是 MySQL 特有关键字
    pub fn is_mysql_keyword(token: &Token) -> bool {
        matches!(
            token.kind,
            TokenKind::Keyword(Keyword::Replace) |
            TokenKind::Identifier(name) if matches!(name.as_str(), "REPLACE" | "ENGINE" | "CHARSET" | "AUTO_INCREMENT" | "LOAD" | "INFILE")
        )
    }

    /// 解析 ON DUPLICATE KEY UPDATE
    pub fn parse_on_duplicate_key(tokens: &[Token], pos: usize) -> (Option<Vec<Assignment>>, usize) {
        let mut current_pos = pos;

        // 检查是否有 ON DUPLICATE KEY UPDATE
        if current_pos + 4 < tokens.len() {
            let on_token = &tokens[current_pos];
            let dup_token = &tokens[current_pos + 1];
            let key_token = &tokens[current_pos + 2];
            let update_token = &tokens[current_pos + 3];

            // 简化检查
            if on_token.text.to_uppercase() == "ON"
                && dup_token.text.to_uppercase() == "DUPLICATE"
                && key_token.text.to_uppercase() == "KEY"
                && update_token.text.to_uppercase() == "UPDATE"
            {
                current_pos += 4;
                let mut assignments = Vec::new();

                // 解析赋值列表
                while current_pos < tokens.len() {
                    let col_token = &tokens[current_pos];
                    let col_name = col_token.text.clone();
                    current_pos += 1;

                    // 跳过 =
                    if current_pos < tokens.len() && tokens[current_pos].text == "=" {
                        current_pos += 1;
                    }

                    // 获取值（简化处理）
                    if current_pos < tokens.len() {
                        let value_token = &tokens[current_pos];
                        let value = match &value_token.kind {
                            TokenKind::Parameter { index, .. } => Expression::Parameter {
                                index: *index,
                                name: None,
                            },
                            TokenKind::StringLiteral(s) => Expression::Literal(Literal::String(s.clone())),
                            TokenKind::IntegerLiteral(n) => Expression::Literal(Literal::Integer(*n)),
                            TokenKind::Identifier(name) => Expression::Column {
                                table: None,
                                name: name.clone(),
                            },
                            _ => Expression::Literal(Literal::String(value_token.text.clone())),
                        };
                        current_pos += 1;

                        assignments.push(Assignment { column: col_name, value });
                    }

                    // 跳过逗号
                    if current_pos < tokens.len() && tokens[current_pos].text == "," {
                        current_pos += 1;
                    } else {
                        break;
                    }
                }

                return (Some(assignments), current_pos);
            }
        }

        (None, pos)
    }

    /// 解析表选项（CREATE TABLE）
    pub fn parse_table_options(tokens: &[Token], pos: usize) -> (MySqlTableOptions, usize) {
        let mut options = MySqlTableOptions::default();
        let mut current_pos = pos;

        while current_pos < tokens.len() {
            let token = &tokens[current_pos];
            let upper = token.text.to_uppercase();

            match upper.as_str() {
                "ENGINE" | "TYPE" => {
                    current_pos += 1;
                    // 跳过 = 或直接取值
                    if current_pos < tokens.len() && tokens[current_pos].text == "=" {
                        current_pos += 1;
                    }
                    if current_pos < tokens.len() {
                        options.engine = Some(tokens[current_pos].text.clone());
                        current_pos += 1;
                    }
                }
                "DEFAULT" => {
                    current_pos += 1;
                    // 后面可能是 CHARSET 或 COLLATE
                }
                "CHARSET" | "CHARACTER" => {
                    if upper == "CHARACTER" {
                        current_pos += 1;
                        // 期望 SET
                        if current_pos < tokens.len() {
                            current_pos += 1;
                        }
                    }
                    current_pos += 1;
                    if current_pos < tokens.len() && tokens[current_pos].text == "=" {
                        current_pos += 1;
                    }
                    if current_pos < tokens.len() {
                        options.charset = Some(tokens[current_pos].text.clone());
                        current_pos += 1;
                    }
                }
                "COLLATE" | "COLLATION" => {
                    current_pos += 1;
                    if current_pos < tokens.len() && tokens[current_pos].text == "=" {
                        current_pos += 1;
                    }
                    if current_pos < tokens.len() {
                        options.collation = Some(tokens[current_pos].text.clone());
                        current_pos += 1;
                    }
                }
                "AUTO_INCREMENT" => {
                    current_pos += 1;
                    if current_pos < tokens.len() && tokens[current_pos].text == "=" {
                        current_pos += 1;
                    }
                    if current_pos < tokens.len() {
                        if let TokenKind::IntegerLiteral(n) = tokens[current_pos].kind {
                            options.auto_increment = Some(n as u64);
                        }
                        current_pos += 1;
                    }
                }
                "COMMENT" => {
                    current_pos += 1;
                    if current_pos < tokens.len() && tokens[current_pos].text == "=" {
                        current_pos += 1;
                    }
                    if current_pos < tokens.len() {
                        if let TokenKind::StringLiteral(s) = &tokens[current_pos].kind {
                            options.comment = Some(s.clone());
                        }
                        current_pos += 1;
                    }
                }
                ";" => break,
                _ => current_pos += 1,
            }
        }

        (options, current_pos)
    }

    /// 检查 MySQL 特有的危险语句
    pub fn check_dangerous_mysql_syntax(sql: &str) -> Vec<String> {
        let mut warnings = Vec::new();
        let upper = sql.to_uppercase();

        // LOAD DATA INFILE - 文件加载
        if upper.contains("LOAD DATA") || upper.contains("LOAD XML") {
            warnings.push("检测到 LOAD DATA 语句，可能存在文件访问风险");
        }

        // INTO OUTFILE - 文件导出
        if upper.contains("INTO OUTFILE") || upper.contains("INTO DUMPFILE") {
            warnings.push("检测到文件导出语句，可能存在数据泄露风险");
        }

        // REPLACE INTO - 无条件替换
        if upper.starts_with("REPLACE INTO") {
            warnings.push("REPLACE INTO 会删除现有数据后插入，请确认操作");
        }

        // 系统变量操作
        if upper.contains("SET GLOBAL") || upper.contains("SET SESSION") {
            warnings.push("检测到系统变量修改，可能影响数据库配置");
        }

        // 存储过程/函数创建
        if upper.contains("CREATE PROCEDURE") || upper.contains("CREATE FUNCTION") {
            warnings.push("检测到存储过程/函数创建，需人工审核");
        }

        // 触发器
        if upper.contains("CREATE TRIGGER") {
            warnings.push("检测到触发器创建，需人工审核");
        }

        warnings
    }
}

impl Default for MySqlTableOptions {
    fn default() -> Self {
        Self {
            engine: None,
            charset: None,
            collation: None,
            auto_increment: None,
            comment: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mysql_keyword_detection() {
        // 测试 MySQL 特有关键字检测
    }

    #[test]
    fn test_on_duplicate_key_parse() {
        let sql = "INSERT INTO users (id, name) VALUES (1, 'test') ON DUPLICATE KEY UPDATE name = 'updated'";
        // 需要先 tokenize 才能测试
    }

    #[test]
    fn test_dangerous_syntax_detection() {
        let warnings = MySqlSyntaxHandler::check_dangerous_mysql_syntax(
            "LOAD DATA INFILE '/tmp/data.csv' INTO TABLE users"
        );
        assert!(!warnings.is_empty());
        assert!(warnings[0].contains("LOAD DATA"));

        let warnings = MySqlSyntaxHandler::check_dangerous_mysql_syntax(
            "SELECT * FROM users INTO OUTFILE '/tmp/export.csv'"
        );
        assert!(!warnings.is_empty());
        assert!(warnings[0].contains("文件导出"));

        let warnings = MySqlSyntaxHandler::check_dangerous_mysql_syntax(
            "REPLACE INTO users (id, name) VALUES (1, 'test')"
        );
        assert!(!warnings.is_empty());
        assert!(warnings[0].contains("REPLACE INTO"));
    }

    #[test]
    fn test_safe_mysql_syntax() {
        let warnings = MySqlSyntaxHandler::check_dangerous_mysql_syntax(
            "SELECT * FROM users WHERE id = ?"
        );
        assert!(warnings.is_empty());
    }
}