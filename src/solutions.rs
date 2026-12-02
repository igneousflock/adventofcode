use std::{collections::HashMap, fs::File, path::PathBuf};

use color_eyre::{Result, eyre::Context};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Solutions(PathBuf, HashMap<String, Solution>);

impl Solutions {
    pub fn load(path: PathBuf) -> Result<Self> {
        let file = File::open(&path)
            .wrap_err_with(|| format!("could not open solutions file at `{}`", path.display()))?;

        let map = serde_json::from_reader(file).wrap_err("could not parse solutions file")?;
        Ok(Self(path, map))
    }

    pub fn get(&self, key: &str, example: bool) -> Option<SolutionParts> {
        let s = self.1.get(key)?;

        if example {
            s.example.clone()
        } else {
            s.solution.clone()
        }
    }

    pub fn overwrite(
        &mut self,
        key: &str,
        example: bool,
        new_solution: SolutionParts,
    ) -> Result<()> {
        self.1
            .entry(key.to_string())
            .and_modify(|s| {
                let parts = if example {
                    &mut s.example
                } else {
                    &mut s.solution
                };

                *parts = Some(new_solution.clone());
            })
            .or_insert_with(|| {
                if example {
                    Solution {
                        solution: None,
                        example: Some(new_solution),
                    }
                } else {
                    Solution {
                        solution: Some(new_solution),
                        example: None,
                    }
                }
            });

        let file = File::options()
            .write(true)
            .truncate(true)
            .open(&self.0)
            .wrap_err_with(|| format!("could not open solutions file at `{}`", self.0.display()))?;

        serde_json::to_writer_pretty(file, &self.1).wrap_err_with(|| {
            format!(
                "could not write to solutions file at `{}`",
                self.0.display()
            )
        })?;

        Ok(())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Solution {
    pub solution: Option<SolutionParts>,
    pub example: Option<SolutionParts>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SolutionParts {
    pub part1: Option<String>,
    pub part2: Option<String>,
}

impl SolutionParts {
    pub fn check(&self, given_solution: &SolutionParts) -> (CheckResult, CheckResult) {
        fn check_part(accepted: Option<&String>, given: Option<&String>) -> CheckResult {
            match (accepted, given) {
                (Some(a), Some(g)) => {
                    if a == g {
                        CheckResult::Same
                    } else {
                        CheckResult::Different
                    }
                }
                (Some(_), None) => CheckResult::Different,
                (None, Some(_)) => CheckResult::NewSolution,
                (None, None) => CheckResult::NoSolution,
            }
        }

        let part1 = check_part(self.part1.as_ref(), given_solution.part1.as_ref());
        let part2 = check_part(self.part2.as_ref(), given_solution.part2.as_ref());

        (part1, part2)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckResult {
    NoSolution,
    NewSolution,
    Same,
    Different,
}
