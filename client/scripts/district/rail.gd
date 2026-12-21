extends Node3D
## Trains of cars on a closed loop that slow into each stop, wait, and go on. A loop is
## `{path, y, count, cars, speed, stops}`, the stops being distances along the path.

const Paths := preload("res://scripts/district/paths.gd")

const CAR_PITCH := 11.0
const WAIT := 15.0
const SLOW_WITHIN := 40.0
const CRAWL := 1.5

var life
var _trains: Array[Dictionary] = []

func start(data: Dictionary) -> void:
	for spec: Dictionary in data.get("loops", []):
		var path := Paths.measure(spec.path, float(spec.y))
		for i in int(spec.count):
			var cars: Array[Node3D] = []
			for k in int(spec.cars):
				cars.append(life.spawn(str(spec.get("car", "train"))))
			_trains.append({"cars": cars, "path": path, "s": path.length * i / int(spec.count), "speed": float(spec.speed),
					"stops": spec.stops, "wait": 0.0})

func _process(delta: float) -> void:
	delta = minf(delta, 0.1)
	for train: Dictionary in _trains:
		if train.wait > 0.0:
			train.wait -= delta
		else:
			var before: float = train.s
			var speed: float = train.speed
			for stop: float in train.stops:
				var to_go := fposmod(stop - before, train.path.length)
				if to_go < SLOW_WITHIN:
					speed = minf(speed, maxf(train.speed * sqrt(to_go / SLOW_WITHIN), CRAWL))
			var after := before + speed * delta
			for stop: float in train.stops:
				if fposmod(stop - before, train.path.length) <= speed * delta:
					train.wait = WAIT
					after = stop + 0.01
			train.s = fposmod(after, train.path.length)
		for k in train.cars.size():
			var spot := Paths.on(train.path, train.s - k * CAR_PITCH)
			var car: Node3D = train.cars[k]
			car.position = spot[0]
			car.rotation.y = atan2(spot[1].x, spot[1].z)
