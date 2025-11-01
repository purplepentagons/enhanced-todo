#![allow(dead_code)]

extern crate rusqlite;
extern crate directories;

use std::{error::Error, result::Result};
use rusqlite::{Connection};
use directories::ProjectDirs;

mod errors;
use crate::errors::*;
type AnyError = Box<dyn Error>;

pub struct Task {
	name: String,
	contents: String
}

pub struct EnhancedTodo {
	tasks: Connection
}

impl EnhancedTodo {

	fn get_database_file() -> Result<std::path::PathBuf, AnyError> {
		if let Some(dirs) = ProjectDirs::from("com", "purplepentagons", "enhanced-todo") {
			Ok(dirs
				.data_dir()
				.to_path_buf()
				.join("tasks.db")
			)
		} else {
			Err(DatabaseNotFoundError)?
		}
	}

	fn get_config_folder() -> Result<std::path::PathBuf, AnyError> {
		if let Some(dirs) = ProjectDirs::from("com", "purplepentagons", "enhanced-todo") {
			Ok(dirs
				.config_dir()
				.to_path_buf()
			)
		} else {
			Err(ConfigNotFoundError)?
		}
	}

		
	pub fn initialize_table(&mut self) -> Result<(), AnyError> {

		let database_location = EnhancedTodo::get_database_file();
		self.tasks = Connection::open(database_location?)?;

		self.tasks.execute(
			"CREATE TABLE IF NOT EXISTS tasks (
				name 	 TEXTw
				contents TEXT
			)", 
			(),
		)?;
		Ok(())
	}

	pub fn add_task(&mut self, task: Task) -> Result<(), AnyError> {
		self.tasks.execute(
			"INSERT INTO tasks VALUES (?, ?)",
			(task.name, task.contents)
		)?;
		Ok(())
	}

	pub fn get_task_contents(&mut self, name: String) -> String {
		String::from("placeholder")
	}

	pub fn get_task_names(&mut self) -> Vec<String> {
		vec![String::from("placeholder")]
	}
}