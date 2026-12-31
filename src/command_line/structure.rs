//! Operators and groups, from loose to tight binding: `&`, `||`, `&&`, `|`.

use super::cursor::Cursor;
use super::{without_echo_suppression, words, IfCondition, Node, ParseError};

/// Our own limit, so that absurd input cannot exhaust the stack.
const MAX_GROUP_DEPTH: usize = 64;

pub struct Parser<'a> {
    cursor: Cursor<'a>,
    depth: usize,
}

impl<'a> Parser<'a> {
    pub fn new(line: &'a [u8]) -> Self {
        Self { cursor: Cursor::new(line), depth: 0 }
    }

    pub fn line(mut self) -> Result<Option<Node>, ParseError> {
        self.sequence()
    }

    /// Commands joined by `&` or newlines, up to the end of the line or of the group.
    fn sequence(&mut self) -> Result<Option<Node>, ParseError> {
        let mut parts = Vec::new();
        loop {
            self.cursor.skip_blank();
            match self.cursor.peek() {
                None => break,
                Some(b')') if self.depth > 0 => break,
                Some(_) => parts.push(self.or_chain()?),
            }
            if !self.cursor.eat(b"&") && !self.cursor.eat(b"\n") {
                break;
            }
        }
        Ok(match parts.len() {
            0 => None,
            _ => Some(join(parts, Node::Sequence)),
        })
    }

    fn or_chain(&mut self) -> Result<Node, ParseError> {
        let mut parts = vec![self.and_chain()?];
        while self.cursor.eat(b"||") {
            parts.push(self.and_chain()?);
        }
        Ok(join(parts, Node::Or))
    }

    fn and_chain(&mut self) -> Result<Node, ParseError> {
        let mut parts = vec![self.pipe()?];
        while self.cursor.eat(b"&&") {
            parts.push(self.pipe()?);
        }
        Ok(join(parts, Node::And))
    }

    fn pipe(&mut self) -> Result<Node, ParseError> {
        let mut parts = vec![self.unit()?];
        while self.cursor.peek_second() != Some(b'|') && self.cursor.eat(b"|") {
            parts.push(self.unit()?);
        }
        Ok(join(parts, Node::Pipe))
    }

    /// A single command or a group.
    fn unit(&mut self) -> Result<Node, ParseError> {
        self.cursor.skip_delimiters();
        let rest = self.cursor.rest();
        let without_prefix = without_echo_suppression(rest);
        if without_prefix.starts_with(b"(") {
            self.cursor.advance(rest.len() - without_prefix.len());
            return self.group(false);
        }
        if is_keyword(without_prefix, b"if") {
            self.cursor
                .advance(rest.len() - without_prefix.len() + b"if".len());
            return self.if_block();
        }
        match self.cursor.peek() {
            None | Some(b'\n') => Err(ParseError::MissingCommand),
            Some(b'&') => Err(ParseError::Unexpected("&")),
            Some(b'|') => Err(ParseError::Unexpected("|")),
            Some(b')') => Err(ParseError::Unexpected(")")),
            Some(b'(') => self.group(false),
            Some(_) => words::command(&mut self.cursor, self.depth > 0).map(Node::Command),
        }
    }

    fn group(&mut self, allow_else: bool) -> Result<Node, ParseError> {
        if self.depth == MAX_GROUP_DEPTH {
            return Err(ParseError::TooDeeplyNested);
        }
        self.cursor.advance(1);
        self.depth += 1;
        let body = self.sequence()?;
        if !self.cursor.eat(b")") {
            return Err(ParseError::Incomplete);
        }
        self.depth -= 1;
        let body = Box::new(body.ok_or(ParseError::Unexpected(")"))?);

        let mut redirections = Vec::new();
        loop {
            self.cursor.skip_delimiters();
            match words::redirection(&mut self.cursor, self.depth > 0)? {
                Some(redirection) => redirections.push(redirection),
                None => break,
            }
        }
        match self.cursor.peek() {
            None | Some(b'\n' | b'&' | b'|') => {}
            Some(b')') if self.depth > 0 => {}
            Some(b')') => return Err(ParseError::Unexpected(")")),
            Some(b'(') => return Err(ParseError::Unexpected("(")),
            Some(_) if allow_else && is_keyword(self.cursor.rest(), b"else") => {}
            Some(_) => return Err(ParseError::Unexpected("text")),
        }
        Ok(Node::Group { body, redirections })
    }

    fn if_block(&mut self) -> Result<Node, ParseError> {
        self.cursor.skip_delimiters();
        let ignore_case = is_keyword(self.cursor.rest(), b"/i");
        if ignore_case {
            self.cursor.advance(2);
            self.cursor.skip_delimiters();
        }
        let negate = is_keyword(self.cursor.rest(), b"not");
        if negate {
            self.cursor.advance(3);
            self.cursor.skip_delimiters();
        }
        let rest = self.cursor.rest();
        let open = rest
            .iter()
            .position(|&byte| byte == b'(')
            .ok_or(ParseError::MissingCommand)?;
        let condition = rest[..open].trim_ascii_end();
        let condition = if is_keyword(condition, b"exist") {
            let path = condition[b"exist".len()..].trim_ascii();
            if path.is_empty() {
                return Err(ParseError::MissingCommand);
            }
            IfCondition::Exists(path.to_vec())
        } else if is_keyword(condition, b"errorlevel") {
            let number = condition[b"errorlevel".len()..].trim_ascii();
            let number = std::str::from_utf8(number)
                .ok()
                .and_then(|number| number.parse().ok())
                .ok_or(ParseError::MissingCommand)?;
            IfCondition::ErrorLevel(number)
        } else {
            parse_equality(condition, ignore_case)?
        };
        self.cursor.advance(open);
        let when_true = Box::new(self.group(true)?);

        let rest = self.cursor.rest();
        let before_else = rest
            .iter()
            .take_while(|&&byte| byte.is_ascii_whitespace() || b",;=".contains(&byte))
            .count();
        let after_space = &rest[before_else..];
        let when_false = if is_keyword(after_space, b"else") {
            self.cursor.advance(before_else + b"else".len());
            self.cursor.skip_delimiters();
            if self.cursor.peek() != Some(b'(') {
                return Err(ParseError::MissingCommand);
            }
            Some(Box::new(self.group(false)?))
        } else {
            None
        };
        Ok(Node::If {
            condition,
            negate,
            when_true,
            when_false,
        })
    }
}

fn parse_equality(condition: &[u8], ignore_case: bool) -> Result<IfCondition, ParseError> {
    let equals = condition
        .windows(2)
        .position(|pair| pair == b"==")
        .ok_or(ParseError::MissingCommand)?;
    let left = condition[..equals].trim_ascii().to_vec();
    let right = condition[equals + 2..].trim_ascii().to_vec();
    if left.is_empty() {
        return Err(ParseError::Unexpected("echo"));
    }
    if right.is_empty() {
        return Err(ParseError::MissingCommand);
    }
    Ok(IfCondition::Equal {
        left,
        right,
        ignore_case,
    })
}

fn is_keyword(text: &[u8], keyword: &[u8]) -> bool {
    text.get(..keyword.len())
        .is_some_and(|word| word.eq_ignore_ascii_case(keyword))
        && text
            .get(keyword.len())
            .is_none_or(|byte| byte.is_ascii_whitespace() || b",;=(".contains(byte))
}

/// A single part stands for itself; more parts are joined by their operator.
fn join(mut parts: Vec<Node>, operator: fn(Vec<Node>) -> Node) -> Node {
    if parts.len() == 1 {
        parts.remove(0)
    } else {
        operator(parts)
    }
}
