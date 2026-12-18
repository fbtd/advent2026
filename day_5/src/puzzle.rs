use nom::branch::alt;
use nom::bytes::complete::{is_not, tag, take};
use nom::character::complete::{char, u32 as u32_nom};
use nom::multi::many1;
use nom::sequence::delimited;
use nom::{
    Err as NomErr,
    error::{Error as NomError, ErrorKind},
};
use nom::{IResult, Parser};

#[derive(Debug, Clone)]
pub enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Oct,
    Bksp,
}

fn parse_append(input: &str) -> IResult<&str, Button> {
    let (remaining, b) = u32_nom.parse(input)?;
    if remaining != "" {
        return Err(NomErr::Error(NomError::new(input, ErrorKind::Char)));
    }
    Ok(("", Button::Append(b)))
}

fn parse_multiply(input: &str) -> IResult<&str, Button> {
    let (remaining, _star) = char('*').parse(input)?;
    let (remaining, b) = u32_nom.parse(remaining)?;
    if remaining != "" {
        return Err(NomErr::Error(NomError::new(input, ErrorKind::Char)));
    }
    Ok(("", Button::Multiply(b)))
}

fn parse_divide(input: &str) -> IResult<&str, Button> {
    let (remaining, _dash) = char('/').parse(input)?;
    let (remaining, b) = u32_nom.parse(remaining)?;
    if remaining != "" {
        return Err(NomErr::Error(NomError::new(input, ErrorKind::Char)));
    }
    Ok(("", Button::Divide(b)))
}

fn parse_replace(input: &str) -> IResult<&str, Button> {
    let (remaining, from) = u32_nom.parse(input)?;
    let (remaining, _arrow) = tag("->").parse(remaining)?;
    let (remaining, to) = u32_nom.parse(remaining)?;
    if remaining != "" {
        return Err(NomErr::Error(NomError::new(input, ErrorKind::Char)));
    }
    Ok(("", Button::Replace(from, to)))
}

fn parse_oct(input: &str) -> IResult<&str, Button> {
    let (remaining, _oct) = tag("oct").parse(input)?;
    if remaining != "" {
        return Err(NomErr::Error(NomError::new(input, ErrorKind::Char)));
    }
    Ok(("", Button::Oct))
}

fn parse_bksp(input: &str) -> IResult<&str, Button> {
    let (remaining, _bksp) = tag("bksp").parse(input)?;
    if remaining != "" {
        return Err(NomErr::Error(NomError::new(input, ErrorKind::Char)));
    }
    Ok(("", Button::Bksp))
}

fn parse_button(input: &str) -> IResult<&str, Button> {
    let (remaining, raw_button) = delimited(char('['), is_not("]"), char(']')).parse(input)?;
    let (_, button) = alt([
        parse_append,
        parse_multiply,
        parse_divide,
        parse_replace,
        parse_oct,
        parse_bksp,
    ])
    .parse(raw_button)?;
    let (remaining, _) = take(1usize).parse(remaining)?;
    Ok((remaining, button))
}

pub fn buttons_from_str(input: &str) -> Vec<Button> {
    let (remaining, buttons) = many1(parse_button).parse(input).unwrap();
    assert_eq!(remaining, "");
    buttons
}
