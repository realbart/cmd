//! Operators and groups, from loose to tight binding: `&`, `||`, `&&`, `|`.

use super::cursor::Cursor;
use super::{
    without_echo_suppression, words, Comparison, ForItems, ForTokens, IfCondition, Node, ParseError,
};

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
        if is_keyword(without_prefix, b"for") {
            self.cursor
                .advance(rest.len() - without_prefix.len() + b"for".len());
            return self.for_loop();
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
        if is_keyword(self.cursor.rest(), b"/?") {
            self.cursor.advance(2);
            if self
                .cursor
                .rest()
                .iter()
                .all(|byte| byte.is_ascii_whitespace())
            {
                self.cursor.advance(self.cursor.rest().len());
                return Ok(Node::Help(b"IF"));
            }
        }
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
        let condition = if is_keyword(condition, b"defined") {
            let name = condition[b"defined".len()..].trim_ascii();
            if name.is_empty() {
                return Err(ParseError::MissingCommand);
            }
            IfCondition::Defined(name.to_vec())
        } else if is_keyword(condition, b"exist") {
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
        } else if is_keyword(condition, b"cmdextversion") {
            let number = condition[b"cmdextversion".len()..].trim_ascii();
            let number = std::str::from_utf8(number)
                .ok()
                .and_then(|number| number.parse().ok())
                .ok_or(ParseError::MissingCommand)?;
            IfCondition::CmdExtVersion(number)
        } else {
            parse_comparison(condition, ignore_case)?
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

    fn for_loop(&mut self) -> Result<Node, ParseError> {
        self.cursor.skip_delimiters();
        if is_keyword(self.cursor.rest(), b"/?") {
            self.cursor.advance(2);
            if self
                .cursor
                .rest()
                .iter()
                .all(|byte| byte.is_ascii_whitespace())
            {
                self.cursor.advance(self.cursor.rest().len());
                return Ok(Node::Help(b"FOR"));
            }
        }
        let count = if is_keyword(self.cursor.rest(), b"/l") {
            self.cursor.advance(2);
            self.cursor.skip_delimiters();
            true
        } else {
            false
        };
        let directories = if !count && is_keyword(self.cursor.rest(), b"/d") {
            self.cursor.advance(2);
            self.cursor.skip_delimiters();
            true
        } else {
            false
        };
        let recursive = if !count && !directories && is_keyword(self.cursor.rest(), b"/r") {
            self.cursor.advance(2);
            self.cursor.skip_delimiters();
            true
        } else {
            false
        };
        let mut file_options = None;
        if !count && !directories && !recursive && is_keyword(self.cursor.rest(), b"/f") {
            self.cursor.advance(2);
            self.cursor.skip_delimiters();
            file_options = Some(parse_for_file_options(&mut self.cursor)?);
        }
        let root = if recursive {
            let rest = self.cursor.rest();
            let length = rest
                .iter()
                .position(u8::is_ascii_whitespace)
                .unwrap_or(rest.len());
            if length == 0 {
                return Err(ParseError::MissingCommand);
            }
            let root = rest[..length].to_vec();
            self.cursor.advance(length);
            self.cursor.skip_delimiters();
            Some(root)
        } else {
            None
        };
        if self.cursor.next() != Some(b'%') {
            return Err(ParseError::MissingCommand);
        }
        let variable = self
            .cursor
            .next()
            .filter(u8::is_ascii_alphabetic)
            .ok_or(ParseError::MissingCommand)?;
        if let Some((ForTokens::Indices(tokens), _, _, _)) = &file_options {
            let end = if variable.is_ascii_lowercase() {
                b'z'
            } else {
                b'Z'
            };
            if variable as usize + tokens.len().saturating_sub(1) > end as usize {
                return Err(ParseError::MissingCommand);
            }
        }
        self.cursor.skip_delimiters();
        if !is_keyword(self.cursor.rest(), b"in") {
            return Err(ParseError::MissingCommand);
        }
        self.cursor.advance(2);
        self.cursor.skip_delimiters();
        if self.cursor.next() != Some(b'(') {
            return Err(ParseError::MissingCommand);
        }
        let rest = self.cursor.rest();
        let close = rest
            .iter()
            .position(|&byte| byte == b')')
            .ok_or(ParseError::Incomplete)?;
        let items = if count {
            numeric_sequence(&rest[..close])?
        } else if directories {
            let pattern = rest[..close].trim_ascii();
            if pattern.is_empty()
                || pattern
                    .split(|byte| byte.is_ascii_whitespace() || matches!(byte, b',' | b';'))
                    .filter(|part| !part.is_empty())
                    .count()
                    != 1
            {
                return Err(ParseError::MissingCommand);
            }
            ForItems::Directories(pattern.to_vec())
        } else if let Some(root) = root {
            let pattern = rest[..close].trim_ascii();
            if pattern.is_empty()
                || pattern
                    .split(|byte| byte.is_ascii_whitespace() || matches!(byte, b',' | b';'))
                    .filter(|part| !part.is_empty())
                    .count()
                    != 1
            {
                return Err(ParseError::MissingCommand);
            }
            ForItems::Recursive {
                root,
                pattern: pattern.to_vec(),
            }
        } else if let Some((tokens, delimiters, skip, eol)) = file_options {
            let path = rest[..close].trim_ascii();
            let one_quoted_path = path.first() == Some(&b'"')
                && path.last() == Some(&b'"')
                && path[1..path.len().saturating_sub(1)]
                    .iter()
                    .all(|&byte| byte != b'"');
            let one_part = path
                .split(|byte| byte.is_ascii_whitespace() || matches!(byte, b',' | b';'))
                .filter(|part| !part.is_empty())
                .count()
                == 1;
            if path.is_empty() || !one_quoted_path && !one_part {
                return Err(ParseError::MissingCommand);
            }
            ForItems::File {
                path: path.to_vec(),
                tokens,
                delimiters,
                skip,
                eol,
            }
        } else {
            ForItems::Literal(
                rest[..close]
                    .split(|byte| byte.is_ascii_whitespace() || matches!(byte, b',' | b';'))
                    .filter(|item| !item.is_empty())
                    .map(<[u8]>::to_vec)
                    .collect(),
            )
        };
        self.cursor.advance(close + 1);
        self.cursor.skip_delimiters();
        if !is_keyword(self.cursor.rest(), b"do") {
            return Err(ParseError::MissingCommand);
        }
        self.cursor.advance(2);
        self.cursor.skip_delimiters();
        let body = Box::new(self.sequence()?.ok_or(ParseError::MissingCommand)?);
        Ok(Node::For {
            variable,
            items,
            body,
        })
    }
}

fn parse_for_file_options(
    cursor: &mut Cursor,
) -> Result<(ForTokens, Vec<u8>, usize, u8), ParseError> {
    let mut tokens = ForTokens::Indices(vec![1]);
    let mut delimiters = b" \t".to_vec();
    let mut skip = 0;
    let mut eol = b';';
    if cursor.peek() == Some(b'"') {
        cursor.advance(1);
        let rest = cursor.rest();
        let end = rest
            .iter()
            .position(|&byte| byte == b'"')
            .ok_or(ParseError::Incomplete)?;
        let options = &rest[..end];
        cursor.advance(end + 1);
        for option in options.split(|&byte| byte == b' ') {
            if option.eq_ignore_ascii_case(b"usebackq") {
                continue;
            }
            let Some(equals) = option.iter().position(|&byte| byte == b'=') else {
                continue;
            };
            let (name, value) = option.split_at(equals);
            let value = &value[1..];
            if name.eq_ignore_ascii_case(b"tokens") {
                if value == b"*" {
                    tokens = ForTokens::All;
                } else {
                    let values = parse_token_indices(value)?;
                    if values.is_empty() {
                        return Err(ParseError::MissingCommand);
                    }
                    tokens = ForTokens::Indices(values);
                }
            } else if name.eq_ignore_ascii_case(b"delims") {
                if value.is_empty() {
                    return Err(ParseError::MissingCommand);
                }
                delimiters = value.to_vec();
            } else if name.eq_ignore_ascii_case(b"skip") {
                skip = std::str::from_utf8(value)
                    .ok()
                    .and_then(|value| value.parse().ok())
                    .ok_or(ParseError::MissingCommand)?;
            } else if name.eq_ignore_ascii_case(b"eol") {
                let [character] = value else {
                    return Err(ParseError::MissingCommand);
                };
                eol = *character;
            } else {
                return Err(ParseError::MissingCommand);
            }
        }
        cursor.skip_delimiters();
    }
    Ok((tokens, delimiters, skip, eol))
}

fn parse_token_indices(value: &[u8]) -> Result<Vec<usize>, ParseError> {
    let mut indices = Vec::new();
    for part in value.split(|&byte| byte == b',') {
        if part.is_empty() {
            return Err(ParseError::MissingCommand);
        }
        if let Some(dash) = part.iter().position(|&byte| byte == b'-') {
            if part[dash + 1..].contains(&b'-') {
                return Err(ParseError::MissingCommand);
            }
            let start = parse_positive_token(&part[..dash])?;
            let end = parse_positive_token(&part[dash + 1..])?;
            if start > end {
                return Err(ParseError::MissingCommand);
            }
            indices.extend(start..=end);
        } else {
            indices.push(parse_positive_token(part)?);
        }
    }
    Ok(indices)
}

fn parse_positive_token(value: &[u8]) -> Result<usize, ParseError> {
    std::str::from_utf8(value)
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .filter(|value| *value > 0)
        .ok_or(ParseError::MissingCommand)
}

fn numeric_sequence(set: &[u8]) -> Result<ForItems, ParseError> {
    let values: Vec<&[u8]> = set
        .split(|&byte| byte == b',')
        .map(|value| value.trim_ascii())
        .collect();
    let [start, step, end] = values.as_slice() else {
        return Err(ParseError::MissingCommand);
    };
    let number = |value: &[u8]| {
        std::str::from_utf8(value)
            .ok()
            .and_then(|value| value.parse::<i128>().ok())
            .ok_or(ParseError::MissingCommand)
    };
    let (start, step, end) = (number(start)?, number(step)?, number(end)?);
    if step == 0 {
        return Err(ParseError::MissingCommand);
    }
    Ok(ForItems::Range { start, step, end })
}

fn parse_comparison(condition: &[u8], ignore_case: bool) -> Result<IfCondition, ParseError> {
    for (name, operator) in [
        (b"lss".as_slice(), Comparison::Less),
        (b"equ".as_slice(), Comparison::Equal),
        (b"neq".as_slice(), Comparison::NotEqual),
        (b"leq".as_slice(), Comparison::LessOrEqual),
        (b"gtr".as_slice(), Comparison::Greater),
        (b"geq".as_slice(), Comparison::GreaterOrEqual),
    ] {
        if let Some(range) = keyword_between(condition, name) {
            return parse_operator(condition, range, operator);
        }
    }
    let operator = condition
        .windows(2)
        .position(|pair| pair == b"==")
        .ok_or(ParseError::MissingCommand)?;
    let left = condition[..operator].trim_ascii().to_vec();
    let right = condition[operator + 2..].trim_ascii().to_vec();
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

fn parse_operator(
    condition: &[u8],
    operator: std::ops::Range<usize>,
    comparison: Comparison,
) -> Result<IfCondition, ParseError> {
    let left = condition[..operator.start].trim_ascii().to_vec();
    let right = condition[operator.end..].trim_ascii().to_vec();
    if left.is_empty() || right.is_empty() {
        return Err(ParseError::MissingCommand);
    }
    Ok(IfCondition::Compare {
        left,
        right,
        operator: comparison,
    })
}

fn keyword_between(text: &[u8], keyword: &[u8]) -> Option<std::ops::Range<usize>> {
    text.windows(keyword.len())
        .enumerate()
        .find_map(|(start, word)| {
            if !word.eq_ignore_ascii_case(keyword) {
                return None;
            }
            let before = start.checked_sub(1).and_then(|index| text.get(index));
            let after = text.get(start + keyword.len());
            let boundary = |byte: Option<&u8>| byte.is_none_or(|byte| byte.is_ascii_whitespace());
            boundary(before)
                .then_some(start..start + keyword.len())
                .filter(|_| boundary(after))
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
