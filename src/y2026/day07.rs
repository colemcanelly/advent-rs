use elfcode::prelude::*;

use advent::geometry::Point;
use advent::graph::{AdjacencyList, GraphTraversal};

use itertools::Itertools;
use nalgebra::{DMatrix, DVector};
use num_complex::Complex;
use std::collections::HashMap;

pub struct Day07;

pub struct State<'a> {
    graph: AdjacencyList<&'a str>,
    equations: Vec<(&'a str, Instruction<'a>)>,
}

impl Solution for Day07 {
    type Input<'a> = State<'a>;

    fn parse(raw: &str) -> Result<Self::Input<'_>> {
        let eqs: Vec<(&str, Instruction<'_>)> = raw
            .lines()
            .map(|l| l.split_once(' ').expect("Input line is not malformed"))
            .map(|(n, e)| (n, e.try_into().expect("Instruction is not malformed")))
            .collect_vec();

        let graph = eqs.iter().fold(AdjacencyList::new(), |mut acc, (n, i)| {
            acc.add_undirected_edges(*n, i.variables(n).skip(1));
            acc
        });

        let state = State {
            graph,
            equations: eqs,
        };

        Ok(state)
    }

    fn part1(state: &Self::Input<'_>) -> Result<impl Answer> {
        get_position_of_target(state, "SHOVEL")
    }

    fn part2(state: &Self::Input<'_>) -> Result<impl Answer> {
        get_position_of_target(state, "X")

    }
}


fn get_position_of_target(State { graph, equations }: &State<'_>, target: &str) -> Result<impl Answer> {
        let variables = graph
            .dft_iter(target)
            .sorted()
            .collect_vec();
        let n_eqs = variables.len();

        let mut b_matrix = DVector::zeros(n_eqs);
        let matrix_cols = equations
            .iter()
            .filter(|(n, _)| variables.binary_search(n).is_ok())
            .map(|(n, i)| i.equation(n))
            .enumerate()
            .inspect(|(i, (_, b_i))| b_matrix[*i] = *b_i)
            .map(|(i, (a_i, _))| (i, a_i))
            .fold(HashMap::with_capacity(n_eqs), |mut acc, (i, a_i)| {
                variables.iter().for_each(|&k| {
                    let v = acc.entry(k).or_insert(DVector::zeros(n_eqs));
                    v[i] = *a_i.get(k).unwrap_or(&0);
                });

                acc
            });

        let matrix_a = DMatrix::from_fn(n_eqs, n_eqs, |row, col| {
            matrix_cols
                .get(&variables[col])
                .expect("Every variable has a column")[row]
        })
        .map(|v| Complex::new(f64::from(v), 0.0));
        let b_matrix = b_matrix.map(|v| Complex::new(f64::from(v.re), f64::from(v.im)));

        let target_index = variables.iter().position(|&var| var == target).unwrap();

        match matrix_a.lu().solve(&b_matrix) {
            Some(x) => Ok(format!("{}", Point::from(x[target_index]))),
            None => Err(anyhow!("Matrix is singular (no unique solution)")),
        }
    }

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub enum Instruction<'s> {
    At(i32, i32),
    Offest(i32, i32, &'s str),
    Between(&'s str, &'s str),
}

impl<'s> Instruction<'s> {
    fn variables(&self, name: &'s str) -> impl Iterator<Item = &'s str> + use<'s> {
        let vars = match self {
            Instruction::At(_, _) => [None, None],
            &Instruction::Offest(_, _, dep) => [Some(dep), None],
            &Instruction::Between(dep1, dep2) => [Some(dep1), Some(dep2)],
        };

        std::iter::once(name).chain(vars.into_iter().flatten())
    }

    fn equation(&'s self, name: &'s str) -> (HashMap<&'s str, i32>, Complex<i32>) {
        let mut a_ij = HashMap::new();
        let mut b_i = Complex::new(0, 0);
        match self {
            &Instruction::At(x, y) => {
                a_ij.insert(name, 1);
                b_i = Complex::new(x, y);
            }
            &Instruction::Offest(x, y, from) => {
                a_ij.insert(name, 1);
                a_ij.insert(from, -1);
                b_i = Complex::new(x, y);
            }
            &Instruction::Between(first, other) => {
                a_ij.insert(name, -2);
                a_ij.insert(first, 1);
                a_ij.insert(other, 1);
            }
        };

        (a_ij, b_i)
    }
}

impl<'s> TryFrom<&'s str> for Instruction<'s> {
    type Error = Box<dyn std::error::Error>;

    fn try_from(raw: &'s str) -> Result<Self, Self::Error> {
        let (kind, raw) = raw
            .trim_prefix("is ")
            .split_once(' ')
            .ok_or("Instruction input is not malformed")?;

        let res = match kind {
            "at" => {
                let (x, y) = raw.split_once(",").ok_or("At input is not malformed")?;
                Instruction::At(x.parse()?, y.parse()?)
            }
            "between" => {
                let (first, other) = raw
                    .split_once(" and ")
                    .ok_or("Between input is not malformed")?;
                Instruction::Between(first, other)
            }
            offset => {
                let (x, y) = offset.split_once(",").ok_or("At input is not malformed")?;
                let from = raw.trim_prefix("from ");
                Instruction::Offest(x.parse()?, y.parse()?, from)
            }
        };
        Ok(res)
    }
}
