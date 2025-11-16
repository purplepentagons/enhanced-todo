use std::fmt;
use std::fmt::Display;

#[derive(Debug, Clone)]
pub enum Error {
	ConfigNotFoundError,
	DatabaseNotFoundError,
	TooDeeplyLayeredError,
	BadColonsError
}


impl std::error::Error for Error {}

impl Display for Error {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		match self {
			Self::TooDeeplyLayeredError => write!(f, "Task too deeply layered. The maximum amount of layers is 256."),
			Self::DatabaseNotFoundError => write!(f, "Database file not found."),
			Self::ConfigNotFoundError => write!(f, "Configuration file not found."),
			Self::BadColonsError => write!(f, "Invalid task name. (Three or more colons in a row)")
		}
	}
}
