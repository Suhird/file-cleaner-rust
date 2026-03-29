# rclean

A small CLI tool to recursively remove macOS-generated `._` files from directories.

## What are `._` files?

When transferring files from macOS to other systems (like Linux), macOS creates hidden "dot underscore" files (e.g., `._filename`) to store metadata such as resource forks, extended attributes, and file icons. These files are often unnecessary on non-macOS systems and can clutter your directories.

## Installation

This is a Rust project. Make sure you have Rust and Cargo installed, then build:

```bash
cargo build --release
```

## Usage

```bash
rclean <path>
```

Or with the built binary:

```bash
./target/release/rclean <path>
```

### Arguments

- `path` - The directory path to start cleaning from (recursively searches subdirectories)

### Example

```bash
# Clean a specific directory
rclean ~/Documents

# Clean the current directory
rclean .
```

## How it works

1. The tool recursively traverses all subdirectories starting from the provided path
2. For each file found, it checks if the filename starts with `._`
3. If a match is found, the file is deleted
4. Progress is logged to stdout showing which directories are visited and which files are deleted

## Why I made this

I created this tool after moving many files from my Mac to Arch Linux, which introduced a lot of `._` files. I needed a simple way to clean these up across many folders without manually searching through each directory.