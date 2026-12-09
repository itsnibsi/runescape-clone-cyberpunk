@tool
extends Node3D
## Everything under this node is on level `plane` (0 the ground, upper floors 1 and up, below ground negative). Use it
## for an upper floor inside an area; raise the node by `plane` storeys (3 m each) so it sits where it will be drawn. A
## whole area below ground sets `plane` on its root instead.

@export var plane := 1
