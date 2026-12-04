pub mod args; 

use std::{collections::HashMap, fs::read_to_string};

use regex::Regex;
use chrono::prelude::Local;
use hayagriva::{Entry, Library, io::{from_biblatex_str, from_yaml_str}, types::Person};

use crate::args::Configuration;

fn capitalise(s: &str) -> String {
	let lc = s.to_lowercase();
	let mut c = lc.chars();
    match c.next() {
        None => String::new(),
        Some(f) => f.to_uppercase().chain(c).collect(),
    }
}

fn get_id(hg: &hayagriva::Entry) -> String {
    let title = hg.title().unwrap().to_string();
    let author = hg.authors().unwrap()[0].name.clone().to_lowercase();

    let title = title.replace(" ", "_");
    let re = Regex::new(r"[^a-zA-Z0-9]").unwrap();
    let title = re.replace_all(title.as_str(), "_").to_string();
    let re = Regex::new(r"_+").unwrap();
    let title = re.replace_all(title.as_str(), "_").to_string();
    let re = Regex::new(r"[^_]*_([^_]*_){2}").unwrap();
    let title = match re.find(title.as_str()) {
        Some(t) => t.as_str().to_lowercase()[0..(t.len()-1)].to_string(),
        None    => title.to_lowercase(),
    };

    std::format!("{title}_{author}")
}

fn construct_string(citation: HashMap<String, &Entry>, config: Configuration) -> String {
	let yaml = serde_saphyr::to_string(&citation).unwrap();

	let topics = if !config.topic.is_empty() {
		format!("topic: \n  - \"{}\"", config.topic.join("\"\n  - \""))
	} else {
		String::new()
	};
	
	format!(r#"
{yaml}  added_at: {}
  relevance: {}
  read: false
  {}
"#, 
		Local::now().to_string(),
		config.relevance.unwrap_or("3".to_string()),
		topics
	)
}

fn get_entry(path: &str) -> Entry {
	let hg = from_biblatex_str(&read_to_string(path).unwrap()).unwrap();
    let mut entry = hg.nth(0).unwrap().clone();

    let mut authors = Vec::new();
    for author in entry.authors().unwrap() {
    	let person = Person {
     		name: capitalise(&author.name),
       		given_name: author.given_name.clone().and_then(|s| Some(capitalise(&s))),
         	prefix: author.prefix.clone(),
          	suffix: author.suffix.clone(),
           	comma_suffix: author.comma_suffix,
            alias: author.alias.clone(),
     	}; 
    	authors.push(person);
    }

    entry.set_authors(authors);
    entry
}

pub fn process(config: Configuration) -> String {
	let entry = get_entry(&config.bib_path);
	
	let mut citation = HashMap::new();
    let mut id = get_id(&entry);
    
    config.hg_path.as_ref().inspect(|hg_path| {
		    let existing_hg = from_yaml_str(&read_to_string(hg_path).unwrap()).unwrap();
			let test = |hg: &Library, id: &String | { hg.iter().any(|entry| { entry.key() == id }) };
	
			let mut suffix = 0;
			let original_id = id.clone();
			while test(&existing_hg, &id) { 
				eprint!("WARNING: duplicate ID found: `{}`. ", id);
				suffix += 1; 
				id = format!("{}_{}", original_id, suffix);
				eprintln!("Replacing with: `{}`", id);
			}
    });
	
    citation.insert(id, &entry);
    construct_string(citation, config)
}

#[cfg(test)]
mod tests {
	use super::*; 

	#[test]
	fn test_capitalise() {
		assert_eq!(capitalise("hello"), "Hello".to_string());
		assert_eq!(capitalise("w"), "W".to_string());
		assert_eq!(capitalise(""), "".to_string());
		assert_eq!(capitalise("HELLO"), "Hello".to_string());
		assert_eq!(capitalise("H"), "H".to_string());
	}

	#[test]
	fn old_month_format() {
		let config = Configuration { bib_path: "tests/bibtex/old-month-format.bib".to_string(), hg_path: None, topic: vec![], relevance: None };
		process(config);
	}
	
	#[test]
	fn one_word_title() {
		let config = Configuration { bib_path: "tests/bibtex/1-word-title.bib".to_string(), hg_path: None, topic: vec![], relevance: None };
		assert_eq!(process(config).split("\n").collect::<Vec<&str>>()[1], "scanning_majumdar:")
	}

	#[test]
	fn two_word_title() {
		let config = Configuration { bib_path: "tests/bibtex/2-word-title.bib".to_string(), hg_path: None, topic: vec![], relevance: None };
		assert_eq!(process(config).split("\n").collect::<Vec<&str>>()[1], "scanning_thermal_majumdar:")
	}

	#[test]
	fn short_title() {
		let config = Configuration { bib_path: "tests/bibtex/short-title.bib".to_string(), hg_path: None, topic: vec![], relevance: None };
		assert_eq!(process(config).split("\n").collect::<Vec<&str>>()[1], "scanning_thermal_microscopy_majumdar:")
	}

	#[test]
	fn all_caps_authors() {
		let config = Configuration { bib_path: "tests/bibtex/all-caps-authors.bib".to_string(), hg_path: None, topic: vec![], relevance: None };

		let entry = get_entry(&config.bib_path);

		for author in entry.authors().unwrap() {
			let forename = author.given_name.clone().unwrap();
			let surname = author.name_without_particle();

			assert_eq!(forename.chars().filter(|c| c.is_uppercase()).collect::<Vec<char>>().len(), 1);
			assert_eq!(surname.chars().filter(|c| c.is_uppercase()).collect::<Vec<char>>().len(), 1);
		}
		
	}
}