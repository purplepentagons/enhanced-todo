#![allow(dead_code)]

extern crate rusqlite;
extern crate directories;

use std::{error::Error, result::Result};
use rusqlite::{Connection};
use directories::ProjectDirs;

mod errors;
use crate::errors::*;
type AnyStaticError = Box<dyn Error>;

pub struct Task {
	pub name: String,
	pub contents: String
}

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

	pub fn get_task_contents(&mut self, name: String) -> Option<String> {
		if let Ok(contents) = self.tasks.query_row(
			"SELECT contents FROM tasks where name=?",
			(name, ),
			|row| row.get(1)
		) {
			Some(contents)
		} else {
			None
		}
	}

	pub fn get_task_names(&mut self) -> Result<Vec<String>, AnyStaticError> {
		let mut prepared = self.tasks.prepare("SELECT name FROM tasks")?;
		let tasks_iter = prepared.query_map(
			(),
			|name| name.get::<usize, String>(0)
		)?;
		let name_container = tasks_iter.map(|name| {
			if let Ok(string) = name {
				string
			} else {
				panic!("enhanced-todo: Task name retrieval failed.")
			}
		}).collect();
		Ok(name_container)
	}

	pub fn add_task(&mut self, task: Task) -> Result<(), AnyStaticError> {
		self.tasks.execute(
			"INSERT INTO tasks VALUES (?, ?)",
			(task.name, task.contents)
		)?;
		Ok(())
	}
}