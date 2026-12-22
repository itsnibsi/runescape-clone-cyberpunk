@tool
extends EditorScenePostImport
## Runs on every imported model (project.godot > [importer_defaults]): gives a neon kit model the shared materials, and
## leaves any other as it is.

const NeonMaterials := preload("res://scripts/neon_materials.gd")

func _post_import(scene: Node) -> Object:
	NeonMaterials.apply(scene)
	return scene
