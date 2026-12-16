## A solid wireframe, for the workbench and the developer rendering modes. The lines need
## `RenderingServer.set_debug_generate_wireframes` on before a mesh is made, outside the editor's own runs.

## Edges, coloured by the way their face points (east-west red, up-down green, north-south blue), over a dark fill
## that hides the far side.
const WIRE_FILL := """shader_type spatial;
render_mode unshaded;
void fragment() {
	ALBEDO = vec3(0.035);
}
"""
const WIRE_LINES := """shader_type spatial;
render_mode unshaded, wireframe, cull_back;
varying vec3 facing;
void vertex() {
	facing = abs(normalize((MODEL_MATRIX * vec4(NORMAL, 0.0)).xyz));
	POSITION = PROJECTION_MATRIX * MODELVIEW_MATRIX * vec4(VERTEX, 1.0);
	POSITION.z += 0.00002 * POSITION.w;
}
void fragment() {
	vec3 colour = facing.x * vec3(1.0, 0.36, 0.30) + facing.y * vec3(0.45, 0.90, 0.35) + facing.z * vec3(0.32, 0.62, 1.0);
	ALBEDO = colour / max(facing.x + facing.y + facing.z, 0.001);
}
"""
static func make() -> ShaderMaterial:
	var fill := _shader(WIRE_FILL)
	fill.next_pass = _shader(WIRE_LINES)
	return fill

static func _shader(code: String) -> ShaderMaterial:
	var material := ShaderMaterial.new()
	material.shader = Shader.new()
	material.shader.code = code
	return material
