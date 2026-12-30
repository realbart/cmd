//! Operators and groups, from loose to tight binding: `&`, `||`, `&&`, `|`.

use super::cursor::Cursor;
use super::{without_echo_suppression, words, Node, ParseError};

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
            return self.group();
        }
        match self.cursor.peek() {
            None | Some(b'\n') => Err(ParseError::MissingCommand),
            Some(b'&') => Err(ParseError::Unexpected("&")),
            Some(b'|') => Err(ParseError::Unexpected("|")),
            Some(b')') => Err(ParseError::Unexpected(")")),
            Some(b'(') => self.group(),
            Some(_) => words::command(&mut self.cursor, self.depth > 0).map(Node::Command),
        }
    }

    fn group(&mut self) -> Result<Node, ParseError> {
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
            Some(_) => return Err(ParseError::Unexpected("text")),
        }
        Ok(Node::Group { body, redirections })
    }
}

/// A single part stands for itself; more parts are joined by their operator.
fn join(mut parts: Vec<Node>, operator: fn(Vec<Node>) -> Node) -> Node {
    if parts.len() == 1 {
        parts.remove(0)
    } else {
        operator(parts)
    }
}
