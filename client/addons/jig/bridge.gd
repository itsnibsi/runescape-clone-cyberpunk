@tool
extends Node
## Runs `studio` as a child process without blocking the editor. Each job is named; starting a job that is already
## running does nothing. Output is read on two threads and delivered on the main thread through `finished`.
##
## `studio` is started through `cargo run`, so the binary is always the one that matches the source.

signal finished(id: String, result: Dictionary)

## {id: {pid, out, err, threads, left, started}}
var _jobs := {}

func repo_root() -> String:
	return ProjectSettings.globalize_path("res://").path_join("..").simplify_path()

func is_running(id: String) -> bool:
	return _jobs.has(id)

## Seconds a job has been running, or -1.
func elapsed(id: String) -> float:
	if not _jobs.has(id):
		return -1.0
	return (Time.get_ticks_msec() - _jobs[id].started) / 1000.0

## The program and arguments that run `studio <args>`.
func command(args: PackedStringArray) -> Array:
	var root := repo_root()
	var all := PackedStringArray([
		"run", "--manifest-path", root.path_join("Cargo.toml"), "-q", "-p", "studio", "--", "--root", root,
	])
	all.append_array(args)
	return ["cargo", all]

## Starts a job. False when it is already running or the process could not start (`finished` then fires at once).
func run(id: String, args: PackedStringArray) -> bool:
	if _jobs.has(id):
		return false
	var spec := command(args)
	var started := OS.execute_with_pipe(spec[0], spec[1])
	if started.is_empty():
		finished.emit.call_deferred(id, {"stdout": "", "stderr": "cannot start `%s`; is it on the PATH?" % spec[0]})
		return false
	var job := {"pid": started.pid, "out": [], "err": [], "threads": [], "left": 2, "started": Time.get_ticks_msec()}
	_jobs[id] = job
	for pair in [[started.stdio, job.out], [started.stderr, job.err]]:
		var thread := Thread.new()
		thread.start(_drain.bind(id, pair[0], pair[1]))
		job.threads.append(thread)
	return true

func _drain(id: String, pipe: FileAccess, sink: Array) -> void:
	while true:
		var line := pipe.get_line()
		if line != "":
			sink.append(line)
		if pipe.get_error() != OK:
			break
	pipe.close()
	_drained.call_deferred(id)

func _drained(id: String) -> void:
	var job: Dictionary = _jobs[id]
	job.left -= 1
	if job.left > 0:
		return
	for thread: Thread in job.threads:
		thread.wait_to_finish()
	_jobs.erase(id)
	finished.emit(id, {"stdout": "\n".join(job.out), "stderr": "\n".join(job.err)})

func _exit_tree() -> void:
	for id in _jobs:
		OS.kill(_jobs[id].pid)
		for thread: Thread in _jobs[id].threads:
			thread.wait_to_finish()
	_jobs.clear()
