extern crate etcore;
use etcore::{task::Task, *};

#[test]
fn create_database() {
	Instance::initialize_in_memory().unwrap();
}

#[test]
fn create_tasks() {
	let mut instance = Instance::initialize_in_memory().unwrap();

	instance.add_task(&Task::new("test task", "test task contents")).unwrap();

	let task = instance.get_task("test task").unwrap();

	assert_eq!(task.contents, "test task contents");
	assert_eq!(task.name, "test task");
}

#[test]
#[should_panic]
fn too_many_colons() {
	let mut instance = Instance::initialize_in_memory().unwrap();

	instance.add_task(&Task::new("test:::::::test ", "foo")).unwrap();
}

#[test]
fn task_names() {
	let mut instance = Instance::initialize_in_memory().unwrap();

	for n in 0..9 {
		let name = n.to_string() + "foo";
		instance.add_task(&Task::new(&name, "foo")).unwrap();
	}

	let task_names = instance.get_task_names().unwrap();

	assert_eq!(task_names.get(3).unwrap(), "3foo");
	assert_eq!(task_names.get(7).unwrap(), "7foo");
}

#[test]
fn subtasks() {
	let mut instance = Instance::initialize_in_memory().unwrap();

	let task1 = Task::new("test task", "foo");
	let task2 = Task::new("test task 1", "bar");
	let task3 = Task::new("test task 2", "bar");

	instance.add_task(&task1).unwrap();
	instance.add_subtask(&task1.name, &task2).unwrap();
	instance.add_subtask(&task1.name, &task3).unwrap();

	let subtask_names = instance.get_subtask_names(&task1.name).unwrap();

	assert_eq!(subtask_names.get(0).unwrap(), "test task::test task 1");
	assert_eq!(subtask_names.get(1).unwrap(), "test task::test task 2");
}

#[test]
fn remove_task() {
	let mut instance = Instance::initialize_in_memory().unwrap();

	let task1 = Task::new("test task", "foo");

	instance.add_task(&task1).unwrap();
	instance.remove_task(&task1.name).unwrap();
	
	match instance.get_task(&task1.name).ok() {
		None => (),
		Some(_) => panic!("Task not removed.")
	}
}

#[test]
fn remove_nonexistent_task() {
	let mut instance = Instance::initialize_in_memory().unwrap();

	instance.remove_task("nonexistent").unwrap();
}