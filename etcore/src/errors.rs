use std::fmt;
use std::error::Error;

#[derive(Debug, Clone)]
pub struct DatabaseNotFoundError;

impl fmt::Display for DatabaseNotFoundError {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		write!(f, "Database not found. Are you sure it exists?")
	}
}

impl Error for DatabaseNotFoundError {}


#[derive(Debug, Clone)]

pub struct ConfigNotFoundError;

impl Error for ConfigNotFoundError {}

impl fmt::Display for ConfigNotFoundError {
	fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
		write!(f, "Configuration folder not found. Are you sure it exists?")
	}
}