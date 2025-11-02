#![allow(dead_code)]

extern crate rusqlite;
extern crate directories;

use std::{error::Error, result::Result};
use rusqlite::{Connection};
use directories::ProjectDirs;

pub mod errors;
pub mod task;

use crate::errors::*;
use crate::task::*;

type AnyStaticError = Box<dyn Error>;

pub struct EnhancedTodo {
	tasks: Connection
}

impl EnhancedTodo {

	fn get_database_file() -> Result<std::path::PathBuf, AnyStaticError> {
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

	/* currently useless, will be used when I implement configuration */
	pub fn get_config_folder() -> Result<std::path::PathBuf, AnyStaticError> {
		if let Some(dirs) = ProjectDirs::from("com", "purplepentagons", "enhanced-todo") {
			Ok(dirs
				.config_dir()
				.to_path_buf()
			)
		} else {
			Err(ConfigNotFoundError)?
		}
	}

		
	pub fn initialize(&mut self) -> Result<(), AnyStaticError> {
		let database_location = EnhancedTodo::get_database_file();
		self.tasks = Connection::open(database_location?)?;

		self.tasks.execute(
			"CREATE TABLE IF NOT EXISTS tasks (
				name 	 TEXT
				contents TEXT
			)", 
			(),
		)?;
		Ok(())
	}

	fn get_task_contents(&mut self, name: &str) -> Option<String> {
		self.tasks.query_row(
			"SELECT contents FROM tasks where name=?",
			(name, ),
			|row| row.get(1)
		).ok()
	}

	pub fn get_task(&mut self, name: String) -> Option<Task> {
		if let Some(contents) = self.get_task_contents(&name) {
			Some(Task {name, contents})
		} else {
			None
		}
	}

	pub fn get_task_names(&mut self) -> Result<Vec<String>, rusqlite::Error> {
		let mut prepared = self.tasks.prepare("SELECT name FROM tasks")?;
		let task_names = prepared.query_map(
			(),
			|name| name.get::<usize, String>(0)
		)?.map(|name| {
			name.expect("enhanced-todo: Task name retrieval failed.")
		}).collect();
		Ok(task_names)
	}

	pub fn get_subtask_names(&mut self, name: &str) -> Result<Vec<String>, rusqlite::Error> {
		let mut prepared = self.tasks.prepare("SELECT name FROM tasks where name like \"?%\"")?;
		let task_names = prepared.query_map(
			(name,),
			|name| name.get::<usize, String>(0)
		)?.map(|name| {
			name
		}).collect();
		task_names
	}

	pub fn add_task(&mut self, task: Task) -> Result<(), rusqlite::Error> {
		self.tasks.execute(
			"INSERT INTO tasks VALUES (?, ?)",
			(task.name, task.contents)
		)?;
		Ok(())
	}
}