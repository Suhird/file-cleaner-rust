use anyhow::{Context, Result};
use clap::Parser;
use std::path::{PathBuf};
use std::fs;

#[derive(Parser, Debug)]
#[command(version, about, long_about=None)]
struct Args{
    /// The input path of folder to start cleaning
    input_path: PathBuf,

}

fn visit_dirs(dir: &PathBuf) -> Result<()>{
    if dir.is_dir(){
        for entry in fs::read_dir(dir).context("Failed to read directory")?{
            let entry = entry.context("Failed to read entry")?;
            let path = entry.path();
            if path.is_dir(){
                // Recursively call function for subdirectories
                println!("Visiting directory: {}", path.display());
                visit_dirs(&path)?;
            } else if let Some(name) = path.file_name().and_then(|n| n.to_str()){
                if name.starts_with("._"){
                    println!("Deleting file: {}", path.display());
                    fs::remove_file(&path).context("Failed to delete file")?;
                }
            }
        }
    }
    Ok(())
}


fn main() -> Result<()>{
    let args = Args::parse();
    println!("Input Path is {}", args.input_path.display());
    visit_dirs(&args.input_path)?;
    Ok(())
}
