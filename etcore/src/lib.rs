#![allow(dead_code)]

static DATABASE_FILENAME: &str = "tasksv1.db";

use rusqlite::{Connection};
use directories::ProjectDirs;
use anyhow::anyhow;

pub mod errors;
pub mod task;

pub use crate::errors::Error;
pub use crate::task::Task;

type AnyStaticError = Box<dyn std::error::Error>;

pub struct Instance {
	tasks: Connection
}

impl Instance {
	fn get_database_file() -> anyhow::Result<std::path::PathBuf> {
		if let Some(dirs) = ProjectDirs::from("com", "purplepentagons", "enhanced-todo") {
			Ok(dirs
				.data_dir()
				.to_path_buf()
			)
		} else {
			Err(Error::DatabaseNotFoundError)?
		}
	}

	fn create_database_file(path: &std::path::PathBuf) -> anyhow::Result<()> {
		std::fs::create_dir_all(path)?;
		let file_path = path.join(DATABASE_FILENAME);
		if !std::path::Path::exists(&file_path) {
			std::fs::File::create(file_path)?;
		}
		Ok(())
	}

	fn create_database(&mut self) -> Result<(), anyhow::Error> {
		self.tasks.execute(
			"CREATE TABLE IF NOT EXISTS tasks (
				name 	 TEXT,
				contents TEXT
			)", 
			(),
		)?;
		Ok(())
	}

	pub fn initialize() -> anyhow::Result<Self> {
		let database_location = Instance::get_database_file()?;
		Self::create_database_file(&database_location)?;
		let connection = Connection::open(
			&database_location
			.join(DATABASE_FILENAME)
		)?;

		let mut instance = Instance { tasks: connection };
		instance.create_database()?;

		Ok(instance)
	}

	/* for tests */
	pub fn initialize_in_memory() -> anyhow::Result<Self> {
		let connection = Connection::open_in_memory()?;

		let mut instance = Instance { tasks: connection };
		instance.create_database()?;

		Ok(instance)
	}

	/* this could either fail or return nothing, so it returns a result */
	fn get_task_contents(&mut self, name: &str) -> Result<String, rusqlite::Error> {
		self.tasks.query_row(
			"SELECT contents FROM tasks where name=?",
			(name, ),
			|row| row.get::<usize, String>(0)
		).into()
	}

	pub fn get_task(&mut self, name: &str) -> anyhow::Result<Task> {
		match self.get_task_contents(&name) {
			Ok(contents) => Ok(Task::new(name, &contents)),
			Err(_) => Err(anyhow!("Unable to retrieve task."))
		}
	}

	pub fn get_task_names(&mut self) -> anyhow::Result<Vec<String>> {
		let mut prepared = self.tasks.prepare("SELECT name FROM tasks ORDER BY name ASC")?;
		let rows = prepared.query_map(
			(),
			|name| name.get::<usize, String>(0)
		)?;
		let mut task_names = Vec::new();
		for name in rows {
			task_names.push(name?);
		}
		Ok(task_names)
	}

	pub fn get_subtask_names(&mut self, name: &str) -> anyhow::Result<Vec<String>> {
		let mut prepared = self.tasks.prepare("SELECT name FROM tasks WHERE name LIKE format(\"%s::%%\", ?) ORDER BY name ASC")?;
		let rows = prepared.query_map(
			(name, ),
			|name| name.get::<usize, String>(0)
		)?;
		let mut task_names = Vec::new();
		for name in rows {
			task_names.push(name?);
		}
		Ok(task_names)
	}

	pub fn add_task(&mut self, task: &Task) -> anyhow::Result<()> {
		if let Some(_) = task.name.find(":::") {
			/* rust truly is beautiful */
			return Err(Error::BadColonsError.into())
		}
		self.tasks.execute(
			"INSERT INTO tasks VALUES (?, ?)",
			(&task.name, &task.contents)
		)?;
		Ok(())
	}

	pub fn remove_task(&mut self, name: &str) -> anyhow::Result<()> {
		self.tasks.execute(
			"DELETE FROM tasks WHERE name=?",
			(name,)
		)?;
		Ok(())
	}

	/* for convenience */
	pub fn add_subtask(&mut self, name: &str, task: &Task) -> anyhow::Result<()> {
		let cloned_name = name.to_string();
		let subtask_name = cloned_name + "::" + &task.name;
		self.add_task(
			&Task::new(&subtask_name, &task.contents)
		)
	}
}