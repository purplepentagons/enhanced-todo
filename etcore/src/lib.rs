#![allow(dead_code)]

extern crate rusqlite;
use rusqlite::{Connection, Result};

pub struct Task {
	name: String,
	contents: String
}

pub struct EnhancedTodo {
	tasks: Connection
}

impl EnhancedTodo {

	fn get_database_file() -> Result<String> {
		Ok(String::from("placeholder"))
	}

	pub fn initialize_table(&mut self) -> Result<()> {

		let database_location = EnhancedTodo::get_database_file()?;
		self.tasks = Connection::open(database_location)?;

		self.tasks.execute(
			"CREATE TABLE IF NOT EXISTS tasks (
				name 	 TEXT
				contents TEXT
			)", 
			(),
		)?;
		Ok(())
	}

	pub fn add_task(&mut self, task: Task) -> Result<()> {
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