

cargo run -- --no-external test/deploy.sh > graph.dot
dot -Tsvg graph.dot -o graph.svg

n rust how to put together a program that can generate a call/excution graph from reading bash scripts

7 minutes ago
￼

￼

￼

Claude responded: Parse each script with tree-sitter-bash to get an AST, walk it to record which function or file calls which command, follow source and .sh calls into other scr…
Writing the Bash call-graph code into files
￼

Writing the Bash call-graph code into files
Parse each script with tree-sitter-bash to get an AST, walk it to record which function or file calls which command, follow source and .sh calls into other scripts, and print Graphviz DOT.

Created 2 files, shared files
￼

Created 2 files, shared files
To run it:

￼

sh
cargo run -- --no-external deploy.sh > graph.dot
dot -Tsvg graph.dot -o graph.svg
How it works

Parse. tree-sitter-bash turns each script into an AST. Using a real grammar is far more reliable than regex for quoting, heredocs and $(...).
Walk the tree. Each function_definition becomes a node. Every command inside it becomes an edge from that function to the command; top-level commands come from the file node.
Follow other scripts. source, ., bash x.sh and ./x.sh are resolved to real files and parsed too. Already-seen files are skipped, so loops are safe.
Output. The graph is printed as DOT: blue boxes for functions, folders for files, gray ellipses for external commands. --no-external hides the external commands.
Limitations (static analysis)

Dynamic calls like $cmd, eval and source "$DIR/x.sh" can’t be resolved, so they’re skipped or shown as raw text.
Function names are global, so two scripts defining the same name get merged.
Aliases and xargs/find -exec targets aren’t tracked.
Uncertainty: I couldn’t compile this here because there’s no network access for crates. The tree-sitter API changed around 0.22–0.23. If LANGUAGE.into() doesn’t compile with your versions, use parser.set_language(&tree_sitter_bash::language()) with tree-sitter = "0.22" and tree-sitter-bash = "0.21". If you’d rather avoid DOT-by-hand, the petgraph crate can build and export the graph instead.

Do you need the static graph (all possible calls), or the actual runtime path for one run? For the runtime path, tracing with bash -x and a custom PS4='+${BASH_SOURCE}:${FUNCNAME[0]}: ', then parsing
