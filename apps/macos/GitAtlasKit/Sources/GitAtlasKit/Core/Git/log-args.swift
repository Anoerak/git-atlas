func revisionArgs(_ filter: GraphFilter) -> [String] {
  if case .only(let names) = filter.branches { return names.isEmpty ? ["HEAD"] : names }
  // Not --all: it would add notes, bisect and pull-request refs to the graph.
  return ["--branches"] + (filter.remotes ? ["--remotes"] : []) + (filter.tags ? ["--tags"] : []) + ["HEAD"]
}

// Asks for one commit more than `limit` so the caller can tell whether more history exists.
func buildLogArgs(_ filter: GraphFilter, limit: Int) -> [String] {
  ["log", "-z", "--no-color", "--date-order", "--max-count=\(limit + 1)", "--format=\(logFormat)"]
    + (filter.firstParent ? ["--first-parent"] : []) + revisionArgs(filter) + ["--"]
}
