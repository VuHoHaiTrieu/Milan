use serde::Serialize;
use std::fmt;

const MAX_EXPRESSION: usize = 160;
const MAX_DEPTH: u8 = 12;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Number {
    numerator: i128,
    denominator: i128,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Error {
    Invalid,
    ZeroDivisor,
    Limit,
}

impl Number {
    fn integer(numerator: i128) -> Self {
        Self {
            numerator,
            denominator: 1,
        }
    }

    fn new(mut numerator: i128, mut denominator: i128) -> Result<Self, Error> {
        if denominator == 0 {
            return Err(Error::ZeroDivisor);
        }
        if denominator < 0 {
            numerator = numerator.checked_neg().ok_or(Error::Limit)?;
            denominator = denominator.checked_neg().ok_or(Error::Limit)?;
        }
        let (mut a, mut b) = (numerator.unsigned_abs(), denominator as u128);
        while b != 0 {
            (a, b) = (b, a % b);
        }
        let divisor = a as i128;
        Ok(Self {
            numerator: numerator / divisor,
            denominator: denominator / divisor,
        })
    }

    fn apply(self, operator: u8, rhs: Self) -> Result<Self, Error> {
        let multiply = |a: i128, b: i128| a.checked_mul(b).ok_or(Error::Limit);
        match operator {
            b'+' | b'-' => {
                let lhs = multiply(self.numerator, rhs.denominator)?;
                let rhs_numerator = multiply(rhs.numerator, self.denominator)?;
                let sum = if operator == b'+' {
                    lhs.checked_add(rhs_numerator)
                } else {
                    lhs.checked_sub(rhs_numerator)
                };
                Self::new(
                    sum.ok_or(Error::Limit)?,
                    multiply(self.denominator, rhs.denominator)?,
                )
            }
            b'*' => Self::new(
                multiply(self.numerator, rhs.numerator)?,
                multiply(self.denominator, rhs.denominator)?,
            ),
            b'/' => Self::new(
                multiply(self.numerator, rhs.denominator)?,
                multiply(self.denominator, rhs.numerator)?,
            ),
            _ => Err(Error::Invalid),
        }
    }
}

impl fmt::Display for Number {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.denominator == 1 {
            write!(f, "{}", self.numerator)
        } else {
            write!(f, "{}/{}", self.numerator, self.denominator)
        }
    }
}

struct Parser<'a>(&'a [u8]);

impl Parser<'_> {
    fn peek(&mut self) -> Option<u8> {
        self.0 = self.0.trim_ascii_start();
        self.0.first().copied()
    }

    fn take(&mut self, byte: u8) -> bool {
        if self.peek() == Some(byte) {
            self.0 = &self.0[1..];
            true
        } else {
            false
        }
    }

    fn digits(&mut self, maximum: usize) -> Result<(i128, u32), Error> {
        let count = self.0.iter().take_while(|b| b.is_ascii_digit()).count();
        if count == 0 {
            return Err(Error::Invalid);
        }
        if count > maximum {
            return Err(Error::Limit);
        }
        let (digits, tail) = self.0.split_at(count);
        self.0 = tail;
        let value = digits
            .iter()
            .fold(0, |sum, b| sum * 10 + i128::from(b - b'0'));
        Ok((value, count as u32))
    }

    fn literal(&mut self) -> Result<Number, Error> {
        let (whole, _) = self.digits(18)?;
        if self.0.first() != Some(&b'.') {
            return Ok(Number::integer(whole));
        }
        self.0 = &self.0[1..];
        let (fraction, count) = self.digits(6)?;
        let scale = 10i128.pow(count);
        Number::new(whole * scale + fraction, scale)
    }

    fn expression(&mut self, min_precedence: u8, depth: u8) -> Result<Number, Error> {
        if depth >= MAX_DEPTH {
            return Err(Error::Limit);
        }
        let mut result = if self.take(b'-') {
            Number::integer(0).apply(b'-', self.expression(3, depth + 1)?)?
        } else if self.take(b'+') {
            self.expression(3, depth + 1)?
        } else if self.take(b'(') {
            let inner = self.expression(0, depth + 1)?;
            if !self.take(b')') {
                return Err(Error::Invalid);
            }
            inner
        } else {
            self.literal()?
        };
        while let Some(operator) = self.peek() {
            let precedence = match operator {
                b'+' | b'-' => 1,
                b'*' | b'/' => 2,
                _ => break,
            };
            if precedence < min_precedence {
                break;
            }
            self.0 = &self.0[1..];
            result = result.apply(operator, self.expression(precedence + 1, depth + 1)?)?;
        }
        Ok(result)
    }
}

fn evaluate(expression: &str) -> Result<Number, Error> {
    if expression.len() > MAX_EXPRESSION {
        return Err(Error::Limit);
    }
    let mut parser = Parser(expression.as_bytes());
    let result = parser.expression(0, 0)?;
    if parser.peek().is_some() {
        return Err(Error::Invalid);
    }
    Ok(result)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Receipt {
    expression: String,
    value: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    unit: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    check: Option<Check>,
}

impl Receipt {
    pub(super) fn answer(&self) -> String {
        match self.unit {
            Some(unit) => format!("{} {unit}", self.value),
            None => self.value.clone(),
        }
    }
}

#[derive(Serialize)]
struct Check {
    expected: String,
    matches: bool,
}

fn calculate(expression: &str) -> Result<Receipt, Error> {
    let expression = expression
        .trim()
        .trim_end_matches('?')
        .trim_end()
        .replace('×', "*")
        .replace('÷', "/")
        .replace('−', "-");
    let (lhs, rhs) = expression
        .split_once('=')
        .map_or((expression.as_str(), None), |(l, r)| {
            (l.trim(), Some(r.trim()))
        });
    let answer = evaluate(lhs)?;
    let check = rhs
        .map(|rhs| {
            evaluate(rhs).map(|expected| Check {
                expected: expected.to_string(),
                matches: answer == expected,
            })
        })
        .transpose()?;
    Ok(Receipt {
        expression: lhs.into(),
        value: answer.to_string(),
        unit: None,
        check,
    })
}

fn unit(name: &str) -> Option<(&'static str, &'static str, i128)> {
    Some(match name {
        "mm" => ("mm", "length", 1),
        "cm" => ("cm", "length", 10),
        "m" => ("m", "length", 1_000),
        "km" => ("km", "length", 1_000_000),
        "mg" => ("mg", "mass", 1),
        "g" => ("g", "mass", 1_000),
        "kg" => ("kg", "mass", 1_000_000),
        "ms" => ("ms", "duration", 1),
        "s" => ("s", "duration", 1_000),
        "min" => ("min", "duration", 60_000),
        "h" => ("h", "duration", 3_600_000),
        _ => return None,
    })
}

fn convert(query: &str) -> Result<Receipt, Error> {
    let words: Vec<_> = query.trim_end_matches('?').split_whitespace().collect();
    let [amount, from, "sang" | "to", to] = words.as_slice() else {
        return Err(Error::Invalid);
    };
    let (from_symbol, from_kind, from_scale) = unit(from).ok_or(Error::Invalid)?;
    let (to_symbol, to_kind, to_scale) = unit(to).ok_or(Error::Invalid)?;
    if from_kind != to_kind {
        return Err(Error::Invalid);
    }
    let scale = Number::new(from_scale, to_scale)?;
    let value = evaluate(amount)?.apply(b'*', scale)?;
    Ok(Receipt {
        expression: format!("{amount} {from_symbol} → {to_symbol}"),
        value: value.to_string(),
        unit: Some(to_symbol),
        check: None,
    })
}

fn inventory_problem(query: &str) -> Option<Result<Receipt, Error>> {
    let clauses: Vec<_> = query
        .split([',', '.', '?', '!', ';', '\n'])
        .map(super::normalize)
        .filter(|clause| !clause.is_empty())
        .collect();
    let [groups, each, change, question, extra @ ..] = clauses.as_slice() else {
        return None;
    };
    let valid_suffix = match extra {
        [] => true,
        [one] => matches!(one.as_str(), "chi viet so" | "chi tra loi bang so"),
        _ => false,
    };
    if !matches!(question.as_str(), "con bao nhieu" | "con lai bao nhieu") || !valid_suffix {
        return None;
    }
    let (count, container) = groups.strip_prefix("co ")?.split_once(' ')?;
    let (kind, rest) = each.strip_prefix("moi ")?.split_once(" co ")?;
    let (per_group, item) = rest.split_once(' ')?;
    let (removed, removed_item) = ["tang di ", "lay ra ", "ban di "]
        .iter()
        .find_map(|prefix| change.strip_prefix(prefix))?
        .split_once(' ')?;
    let noun = |value: &str| {
        value.split_whitespace().count() <= 4
            && value.bytes().all(|b| b.is_ascii_lowercase() || b == b' ')
    };
    if kind != container
        || removed_item != item
        || !noun(container)
        || !noun(item)
        || ![count, per_group, removed]
            .iter()
            .all(|value| value.bytes().all(|b| b.is_ascii_digit()))
    {
        return None;
    }
    Some(
        calculate(&format!("{count} * {per_group} - {removed}")).and_then(|receipt| {
            if receipt.value.starts_with('-') {
                Err(Error::Invalid)
            } else {
                Ok(receipt)
            }
        }),
    )
}

pub(super) fn response(
    language: super::Language,
    outcome: Result<Receipt, Error>,
) -> super::AssistantResponse {
    use super::{Disposition, message};
    let title = language.text("Kết quả tính toán", "Calculation result");
    match outcome {
        Ok(receipt) => {
            let mut response = message(Disposition::Planned, title, "");
            response.calculation = Some(Box::new(receipt));
            response
        }
        Err(error) => message(Disposition::Clarification, title, match error {
            Error::ZeroDivisor => language.text("Không thể chia cho 0.", "Division by zero is undefined."),
            Error::Limit => language.text("Phép tính vượt giới hạn của máy tính. Hãy dùng số hoặc biểu thức ngắn hơn.", "This calculation exceeds the calculator's limits. Use smaller numbers or a shorter expression."),
            Error::Invalid => language.text("Hãy nhập biểu thức như 8 × 6 − 13 hoặc đổi giữa hai đơn vị cùng loại.", "Enter an expression such as 8 × 6 − 13 or convert between units of the same type."),
        }),
    }
}

pub(super) fn interpret(query: &str) -> Option<Result<Receipt, Error>> {
    let query = query.trim();
    if let Some((first, tail)) = query.split_once(char::is_whitespace) {
        let tail = tail.trim();
        match super::normalize(first).as_str() {
            "tinh" | "calculate" | "verify"
                if tail.starts_with(|c: char| c.is_ascii_digit() || "+-(−".contains(c)) =>
            {
                return Some(calculate(tail));
            }
            "doi" | "convert"
                if tail.starts_with(|c: char| c.is_ascii_digit() || "+-".contains(c)) =>
            {
                return Some(convert(tail));
            }
            _ => {}
        }
    }
    if (query.contains(['+', '*', '×', '÷', '=']) || query.contains(" - ") || query.contains(" / "))
        && query.chars().all(|ch| {
            ch.is_ascii_digit() || ch.is_ascii_whitespace() || "+-−*/×÷().=?".contains(ch)
        })
    {
        return Some(calculate(query));
    }
    inventory_problem(query)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_exact_arithmetic_and_unit_dimensions() {
        for (question, expected, unit) in [
            ("Tính (12 + 4) × 3", "48", None),
            ("8 × 6 − 13", "35", None),
            ("calculate 8 / 4 / 2", "1", None),
            ("calculate -(1.5 + 0.25) ÷ 2", "-7/8", None),
            ("0.1 + 0.2", "3/10", None),
            ("Đổi 2.5 km sang m", "2500", Some("m")),
            ("convert 90 min to h", "3/2", Some("h")),
            (
                "Có 8 hộp, mỗi hộp có 6 bút. Tặng đi 13 bút. Còn bao nhiêu? Chỉ viết số.",
                "35",
                None,
            ),
            (
                "Co 7 tui, moi tui co 4 keo. Lay ra 9 keo. Con lai bao nhieu?",
                "19",
                None,
            ),
        ] {
            let result = interpret(question).unwrap().unwrap();
            assert_eq!(result.value, expected, "{question}");
            assert_eq!(result.unit, unit);
        }
    }

    #[test]
    fn exact_verification_compares_both_sides() {
        let good = interpret("verify 1 / 2 = 0.5").unwrap().unwrap();
        assert!(good.check.unwrap().matches);
        let bad = interpret("8 × 6 − 13 = 45").unwrap().unwrap();
        assert_eq!(bad.value, "35");
        assert!(!bad.check.unwrap().matches);
    }

    #[test]
    fn rejects_invalid_or_unbounded_expressions() {
        for (query, error) in [
            ("Tính 1 / (5-5)", Error::ZeroDivisor),
            ("calculate 2 + 3 and open Notepad", Error::Invalid),
            ("calculate 1 2 + 3", Error::Invalid),
            ("calculate 1..2 + 3", Error::Invalid),
            (
                "calculate 9999999999999999999999999999999999999 * 6",
                Error::Limit,
            ),
            ("calculate (((((((((((((((1)))))))))))))))", Error::Limit),
            ("convert 2 kg to km", Error::Invalid),
        ] {
            assert_eq!(interpret(query).unwrap().err(), Some(error), "{query}");
        }
        for query in [
            "2026-12-18",
            "Open Calculator",
            "Kiểm tra RAM",
            "Có 8 hộp, mỗi hộp có 6 bút. Tặng đi 13 vở. Còn bao nhiêu?",
        ] {
            assert!(interpret(query).is_none(), "{query}");
        }
    }
}
