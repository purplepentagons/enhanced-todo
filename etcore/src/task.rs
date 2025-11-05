#[derive(Debug, Clone)]

pub struct Task {
	pub name: String,
	pub contents: String
}

impl Task {
	pub fn split(&self) -> Vec<&str> {
		self.contents.split("..").collect()
	}

	pub fn real_name(&self) -> &str {
		let g = self.split();
		g[g.len() - 1]
	}

	pub fn to_database_name(split: Vec<&str>) -> String {
		split.join("::")
	}

	pub fn new(name: &str, contents: &str) -> Task {
		Task {
			name: name.to_string(), 
			contents: contents.to_string()
		}
	}
}