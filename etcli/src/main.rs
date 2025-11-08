use etcore::*;
use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
struct Cli {
	#[command(subcommand)]
	command: Option<Commands>
}

#[derive(Subcommand)]
enum Commands {
	Add {
		name: String,
		contents: String,

		#[arg(short, long)]
		#[clap(default_value_t = false)]
		subtask_mode: bool,

		#[clap(default_value = "")]
		subtask_name: String
	},
	Complete {
		name: String
	},
	List {},
	Subtasks {
		name: String
	},
	Get {
		name: String
	}
}

fn main() -> Result<()> {
	let mut et = Instance::initialize()?;
	let cli = Cli::parse();

	match &cli.command {
		Some(Commands::Add {
			name, contents, subtask_mode, subtask_name
		}) => {
			if *subtask_mode {
				et.add_subtask(subtask_name, &Task::new(name, contents))?;
				println!("Successfully added task {name} into task {subtask_name}.");
			} else {
				et.add_task(&Task::new(name, contents))?;
				println!("Successfully added task {name}.");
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