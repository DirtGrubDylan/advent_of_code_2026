use std::str::FromStr;

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
pub struct Container {
    id: usize,
}

#[derive(Debug, PartialEq)]
pub struct ContainerParseError;

impl Container {
    pub fn new(id: usize) -> Self {
        Container { id }
    }

    pub fn id(self) -> usize {
        self.id
    }
}

impl FromStr for Container {
    type Err = ContainerParseError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        input
            .parse::<usize>()
            .map(Container::new)
            .map_err(|_| ContainerParseError)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_container_from_str_err() {
        let input = "nope";

        let result = input.parse::<Container>();

        assert_eq!(result, Err(ContainerParseError));
    }

    #[test]
    fn test_container_from_str_ok() {
        let input = "666";

        let result = input.parse();

        assert_eq!(result, Ok(Container::new(666)));
    }
}
