use clap::Parser;

fn main() {
	let config = bibtex_to_hayagriva::args::Configuration::parse();
	bibtex_to_hayagriva::process(config);
}