//! bashgraph: static call graph of bash scripts -> Graphviz DOT
//! Usage: bashgraph [--no-external] script.sh [...] > graph.dot
//!        dot -Tsvg graph.dot -o graph.svg

use std::collections::{BTreeSet, HashSet};
use std::path::{Path, PathBuf};
use std::{env, fs};
use tree_sitter::{Node, Parser};

#[derive(Default)]
struct Graph {
    edges: BTreeSet<(String, String)>, // caller -> callee
    functions: BTreeSet<String>,
    files: BTreeSet<String>,
}

fn main() {
    let mut no_external = false;
    let mut scripts = Vec::new();
    for a in env::args().skip(1) {
        if a == "--no-external" { no_external = true } else { scripts.push(a) }
    }
    if scripts.is_empty() {
        eprintln!("usage: bashgraph [--no-external] <script.sh>... > graph.dot");
        std::process::exit(1);
    }

    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_bash::LANGUAGE.into())
        .expect("failed to load bash grammar");

    let mut g = Graph::default();
    let mut seen = HashSet::new();
    for s in &scripts {
        process_file(&mut parser, Path::new(s), &mut g, &mut seen);
    }
    print_dot(&g, no_external);
}

fn file_id(p: &Path) -> String {
    format!("file:{}", p.display())
}

fn process_file(parser: &mut Parser, path: &Path, g: &mut Graph, seen: &mut HashSet<PathBuf>) {
    let path = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    if !seen.insert(path.clone()) {
        return; // already parsed (also prevents source loops)
    }
    let src = match fs::read_to_string(&path) {
        Ok(s) => s,
        Err(e) => { eprintln!("skip {}: {e}", path.display()); return; }
    };
    let tree = parser.parse(&src, None).expect("parse failed");
    let me = file_id(&path);
    g.files.insert(me.clone());

    let dir = path.parent().map(Path::to_path_buf).unwrap_or_default();
    let mut follow = Vec::new();
    walk(tree.root_node(), src.as_bytes(), &me, &dir, g, &mut follow);

    for f in follow {
        process_file(parser, &f, g, seen);
    }
}

fn text(n: Node, src: &[u8]) -> String {
    n.utf8_text(src).unwrap_or("").to_string()
}

/// Resolve a script path argument; None if dynamic ($VAR) or not found.
fn resolve(arg: &str, dir: &Path) -> Option<PathBuf> {
    let a = arg.trim_matches(|c| c == '"' || c == '\'');
    if a.contains('$') || a.contains('`') { return None; }
    let p = Path::new(a);
    let p = if p.is_absolute() { p.to_path_buf() } else { dir.join(p) };
    p.is_file().then(|| p.canonicalize().unwrap_or(p))
}

fn walk(node: Node, src: &[u8], caller: &str, dir: &Path, g: &mut Graph, follow: &mut Vec<PathBuf>) {
    match node.kind() {
        "function_definition" => {
            if let (Some(name), Some(body)) =
                (node.child_by_field_name("name"), node.child_by_field_name("body"))
            {
                let f = text(name, src);
                g.functions.insert(f.clone());
                g.edges.insert((caller.to_string(), format!("def:{f}"))); // file defines fn
                walk(body, src, &f, dir, g, follow);
                return;
            }
        }
        "command" => {
            if let Some(n) = node.child_by_field_name("name") {
                let cmd = text(n, src);
                let first_arg = node.child_by_field_name("argument").map(|a| text(a, src));

                // `source x`, `. x`, `bash x`, `sh x` -> edge to that file
                let target = match cmd.as_str() {
                    "source" | "." | "bash" | "sh" => first_arg.as_deref().and_then(|a| resolve(a, dir)),
                    // ./other.sh or /path/script.sh
                    c if c.contains('/') || c.ends_with(".sh") => resolve(c, dir),
                    _ => None,
                };
                match target {
                    Some(p) => {
                        g.edges.insert((caller.to_string(), file_id(&p)));
                        follow.push(p);
                    }
                    None => { g.edges.insert((caller.to_string(), cmd)); }
                }
            }
        }
        _ => {}
    }
    // recurse (catches pipelines, if/for/while, $(...) substitutions, etc.)
    let mut cur = node.walk();
    for child in node.children(&mut cur) {
        walk(child, src, caller, dir, g, follow);
    }
}

fn label(id: &str) -> String {
    let s = id.strip_prefix("file:").map(|p| {
        Path::new(p).file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or(p.into())
    });
    s.unwrap_or_else(|| id.to_string()).replace('"', "\\\"")
}

fn print_dot(g: &Graph, no_external: bool) {
    let is_internal = |n: &str| n.starts_with("file:") || g.functions.contains(n);
    println!("digraph bash {{\n  rankdir=LR;\n  node [fontname=\"monospace\"];");

    for f in &g.files {
        println!("  \"{f}\" [shape=folder, label=\"{}\"];", label(f));
    }
    for f in &g.functions {
        println!("  \"{f}\" [shape=box, style=filled, fillcolor=lightblue];");
    }
    for (from, to) in &g.edges {
        if let Some(f) = to.strip_prefix("def:") {
            println!("  \"{from}\" -> \"{f}\" [style=dashed, color=gray, label=\"defines\"];");
        } else if is_internal(to) {
            println!("  \"{from}\" -> \"{to}\";");
        } else if !no_external {
            println!("  \"{to}\" [shape=ellipse, color=gray, fontcolor=gray, label=\"{}\"];", label(to));
            println!("  \"{from}\" -> \"{to}\" [color=gray];");
        }
    }
    println!("}}");
}
