use etcore::*;
use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(arg_required_else_help = true)]
struct Cli {
	#[command(subcommand)]
	command: Option<Commands>
}

#[derive(Subcommand)]
#[command(arg_required_else_help = true)]
enum Commands {
	/// Adds a task to the task list.
	Add {
		#[arg(short, long)]
		parent_name: Option<String>,

		name: String,
		contents: String,
	},

	/// Completes a task, removing it from the task list.
	#[clap(visible_alias("remove"))]
	Complete {
		name: String
	},

	/// Lists all loaded tasks.
	#[clap(visible_alias("ls"))]
	List {},

	/// Lists the subtasks of a parent task.
	Subtasks {
		name: String
	},

	/// Retrieves the text contents of a task.
	Get {
		name: String
	}
}

fn main() -> Result<()> {
	let mut et = Instance::initialize()?;
	let cli = Cli::parse();

	match &cli.command {
		Some(Commands::Add {
			name, contents, parent_name
		}) => {
			match parent_name {
				Some(pname) => {
					et.add_subtask(pname, &Task::new(name, contents))?;
					println!("Successfully added task {name} into task {pname}.");
				},
				None => {
					et.add_task(&Task::new(name, contents))?;
					println!("Successfully added task {name}.");
				}
			}
		},
		Some(Commands::Complete { name }) => {
			et.remove_task(name)?;
			println!("Successfully completed task {name}.");
		},
		Some(Commands::List {}) => {
			println!("{}",et.get_task_names()?.join("\n"));
		},
		Some(Commands::Subtasks { name }) => {
			println!("{}", et.get_subtask_names(name)?.join("\n"));
		},
		Some(Commands::Get { name }) => {
			let message = match et.get_task(name) {
				Ok(task) => task.name,
				Err(e) => e.to_string()
			};
			println!("{message}");
		},
		_ => ()
	}
	Ok(())
}