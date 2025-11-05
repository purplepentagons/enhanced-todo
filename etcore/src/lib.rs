#![allow(dead_code)]

extern crate rusqlite;
extern crate directories;

use std::result::Result;
use rusqlite::{Connection};
use directories::ProjectDirs;

pub mod errors;
pub mod task;

use crate::errors::Error;
use crate::task::*;

type AnyStaticError = Box<dyn std::error::Error>;

pub struct Instance {
	tasks: Connection
}

impl Instance {
	fn get_database_file() -> Result<std::path::PathBuf, AnyStaticError> {
		if let Some(dirs) = ProjectDirs::from("com", "purplepentagons", "enhanced-todo") {
			Ok(dirs
				.data_dir()
				.to_path_buf()
				.join("tasksv1.db")
			)
		} else {
			Err(Error::DatabaseNotFoundError)?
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
			Err(Error::ConfigNotFoundError)?
		}
	}

	fn create_database(&mut self) -> Result<(), rusqlite::Error> {
		self.tasks.execute(
			"CREATE TABLE IF NOT EXISTS tasks (
				name 	 TEXT,
				contents TEXT
			)", 
			(),
		)?;
		Ok(())
	}

	pub fn initialize() -> Result<Self, AnyStaticError> {
		let database_location = Instance::get_database_file();
		let connection = Connection::open(database_location?)?;

		let mut instance = Instance { tasks: connection };
		instance.create_database()?;

		Ok(instance)
	}

	/* for tests */
	pub fn initialize_in_memory() -> Result<Self, rusqlite::Error> {
		let connection = Connection::open_in_memory()?;

		let mut instance = Instance { tasks: connection };
		instance.create_database()?;

		Ok(instance)
	}

	fn get_task_contents(&mut self, name: &str) -> Result<String, rusqlite::Error> {
		self.tasks.query_row(
			"SELECT contents FROM tasks where name=?",
			(name, ),
			|row| row.get::<usize, String>(0)
		)
	}

	pub fn get_task(&mut self, name: &str) -> Result<Task, rusqlite::Error> {
		match self.get_task_contents(&name) {
			Ok(contents) => Ok(Task::new(name, &contents)),
			Err(error) => Err(error)
		}
	}

	pub fn get_task_names(&mut self) -> Result<Vec<String>, rusqlite::Error> {
		let mut prepared = self.tasks.prepare("SELECT name FROM tasks ORDER BY name ASC")?;
		let task_names = prepared.query_map(
			(),
			|name| name.get::<usize, String>(0)
		)?.map(|name| {
			name.expect("enhanced-todo: Task name retrieval failed.")
		}).collect();
		Ok(task_names)
	}

	pub fn get_subtask_names(&mut self, name: &str) -> Result<Vec<String>, rusqlite::Error> {
		let mut prepared = self.tasks.prepare("SELECT name FROM tasks WHERE name LIKE format(\"%s::%%\", ?) ORDER BY name ASC")?;
		let task_names = prepared.query_map(
			(name, ),
			|name| name.get::<usize, String>(0)
		)?.map(|name| {
			name
		}).collect();
		task_names
	}

	pub fn add_task(&mut self, task: &Task) -> Result<(), AnyStaticError> {
		if let Some(_) = task.name.find(":::") {
			/* rust truly is beautiful */
			return Err(Box::new(Error::BadColonsError))
		}
		self.tasks.execute(
			"INSERT INTO tasks VALUES (?, ?)",
			(&task.name, &task.contents)
		)?;
		Ok(())
	}

	/* for convenience */
	pub fn add_subtask(&mut self, name: &str, task: &Task) -> Result<(), AnyStaticError> {
		let cloned_name = name.to_string();
		let subtask_name = cloned_name + "::" + &task.name;
		self.add_task(
			&Task::new(&subtask_name, &task.contents)
		)
	}
}