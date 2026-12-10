use advent::arithmetic::IntegerDigits;
use advent::graph::GraphTraversal;
use elfcode::prelude::*;
use std::num::ParseIntError;

pub struct Day05;


#[derive(Debug, Clone)]
pub struct Graph(Vec<Token>);
impl From<Vec<Token>> for Graph {
    fn from(value: Vec<Token>) -> Self {
        Self(value)
    }
}


impl GraphTraversal for Graph {
    type Node = u32;

    fn get_neighbors(&self, node: Self::Node) -> impl Iterator<Item = Self::Node> {
        self.0.iter().map(move |t| t.apply_to(node))
    }
}

impl Solution for Day05 {
    type Input<'a> = Graph;

    fn parse(raw: &str) -> Result<Self::Input<'_>> {
        Ok(raw
            .trim()
            .split_ascii_whitespace()
            .map(TryInto::try_into)
            .collect::<std::result::Result<Vec<Token>, _>>()?
            .into())
    }

    fn part1(graph: &Self::Input<'_>) -> Result<impl Answer> {
        let sum: u32 = graph
            .bft_iter(0)
            .take_while(|(_, d)| *d <= 3)
            .map(|(n, _)| n)
            .sum();

        Ok(sum)
    }

    fn part2(graph: &Self::Input<'_>) -> Result<impl Answer> {
        let sum: u32 = graph
            .bft_iter(0)
            .map(|(n, _)| n)
            .sum();

        Ok(sum)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Token {
    Back,
    Oct,
    Num(u32),
    Mul(u32),
    Div(u32),
    Replace(u32, u32),
}

impl Token {
    pub fn apply_to(&self, target: u32) -> u32 {
        let new = match self {
            Token::Back => Token::Div(10).apply_to(target),
            Token::Oct => format!("{:o}", target).parse().ok().expect("Failed to parse octal"),
            &Token::Num(i) => target.append_digit(i).expect("Integer overflow"),
            &Token::Mul(m) => target.checked_mul(m).expect("Integer overflow"),
            &Token::Div(d) => target.checked_div(d).unwrap_or(0),
            &Token::Replace(from, to) => target.replace_digit(from, to),
        };

        (new.get_order() > 4).then_some(target).unwrap_or(new)
    }
}

impl TryFrom<&str> for Token {
    type Error = ParseIntError;

    fn try_from(value: &str) -> std::prelude::v1::Result<Self, Self::Error> {
        let inner = value.trim_matches(&['[', ']']);

        Ok(match inner.len() {
            1 => Token::Num(inner.parse()?),
            2 if let Some(i) = inner.strip_prefix('*') => Token::Mul(i.parse()?),
            2 if let Some(i) = inner.strip_prefix('/') => Token::Div(i.parse()?),
            3 if inner == "oct" => Token::Oct,
            4 if inner == "bksp" => Token::Back,
            4 if let Some((l, r)) = inner.split_once("->") => {
                Token::Replace(l.parse()?, r.parse()?)
            }
            _ => panic!("Invalid input token: {value}"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CASES: [&'static str; 5] = [
        "[9] [oct] [bksp]",
        "[9] [/2] [/2]",
        "[9] [/2]",
        "[9] [oct] [/2]",
        "[9] [*9] [bksp]",
    ];

    fn to_tokens(input: &str) -> Vec<Token> {
        input
            .trim()
            .split_ascii_whitespace()
            .map(TryInto::try_into)
            .collect::<std::result::Result<Vec<_>, _>>()
            .expect("Should parse succesfully")
    }

    fn calculate_sum(tok_str: &str) -> u32 {
        to_tokens(tok_str)
            .iter()
            .fold(0, |acc, t| t.apply_to(acc))
    }

    #[test]
    fn token_application() {
        assert_eq!(calculate_sum(CASES[0]), 1);
        assert_eq!(calculate_sum(CASES[1]), 2);
        assert_eq!(calculate_sum(CASES[2]), 4);
        assert_eq!(calculate_sum(CASES[3]), 5);
        assert_eq!(calculate_sum(CASES[4]), 8);
    }
}
