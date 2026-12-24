// The control lab: one small yard, three ways to move, look and fight. A sketch to judge feel; none of it is game code.
{
  const $ = (id) => document.getElementById(id);
  const stage = $('stage');
  const V = (x, y, z) => new THREE.Vector3(x, y, z);
  const clamp = THREE.MathUtils.clamp;

  // What sets the schemes apart. Everything else is shared.
  const MODES = {
    hybrid: { lock: false, shoulder: 0, turnKeys: false, dodge: 'KeyQ', use: 'KeyE',
      help: 'WASD moves where you look. Hold right mouse to look, both buttons to run. Q dodges, E interacts, Tab targets, 1 to 4 attack.' },
    classic: { lock: false, shoulder: 0, turnKeys: true, dodge: null, use: 'KeyF',
      help: 'W and S walk, A and D turn (strafe while right mouse is held), Q and E strafe. F interacts, Tab targets, 1 to 4 attack. No dodge.' },
    action: { lock: true, shoulder: 0.75, turnKeys: false, dodge: 'KeyQ', use: 'KeyE',
      help: 'Click the yard to take the mouse, Esc gives it back. Left mouse swings at what you face. Q dodges, E interacts, 1 to 4 attack.' },
  };
  let mode = 'hybrid';

  // ---- the yard ----
  const renderer = new THREE.WebGLRenderer({ antialias: true });
  renderer.shadowMap.enabled = true;
  stage.prepend(renderer.domElement);
  const canvas = renderer.domElement;
  canvas.tabIndex = 0;
  canvas.setAttribute('aria-label', 'Playable yard. Click it, then use the keyboard and mouse.');
  const scene = new THREE.Scene();
  scene.background = new THREE.Color('#8d9ba0');
  scene.fog = new THREE.Fog('#8d9ba0', 28, 85);
  const camera = new THREE.PerspectiveCamera(65, 1, 0.1, 200);
  scene.add(new THREE.HemisphereLight('#cfdcdf', '#59483d', 0.75));
  const sun = new THREE.DirectionalLight('#ffe2b8', 0.9);
  sun.position.set(18, 26, 10);
  sun.castShadow = true;
  sun.shadow.mapSize.set(2048, 2048);
  Object.assign(sun.shadow.camera, { left: -32, right: 32, top: 32, bottom: -32, far: 80 });
  scene.add(sun);

  const mat = (color, emissive) => new THREE.MeshLambertMaterial({ color, emissive: emissive || '#000000' });
  const mesh = (geo, material, x, y, z, parent) => {
    const m = new THREE.Mesh(geo, material);
    m.position.set(x, y, z);
    m.castShadow = m.receiveShadow = true;
    (parent || scene).add(m);
    return m;
  };
  const box = (w, h, d) => new THREE.BoxGeometry(w, h, d);
  const ground = mesh(new THREE.PlaneGeometry(200, 200), mat('#68705b'), 0, 0, 0);
  ground.rotation.x = -Math.PI / 2;
  const road = mesh(new THREE.PlaneGeometry(9, 200), mat('#3a4045'), 0, 0.02, 0);
  road.rotation.x = -Math.PI / 2;

  const solids = []; // { x0, x1, z0, z1, top }
  const solidMeshes = [];
  const block = (x, z, w, h, d, color) => {
    solidMeshes.push(mesh(box(w, h, d), mat(color), x, h / 2, z));
    solids.push({ x0: x - w / 2, x1: x + w / 2, z0: z - d / 2, z1: z + d / 2, top: h });
  };
  block(-11, -6, 8, 6, 12, '#6e7276');
  block(-11, 12, 8, 8, 14, '#59483d');
  block(12, -12, 9, 7, 10, '#394047');
  block(12, 14, 9, 5, 12, '#6e7276');
  block(0, -28, 32, 5, 2, '#59483d');
  block(0, 30, 32, 5, 2, '#59483d');
  block(5.6, 0, 1.6, 0.9, 1.6, '#a8551b');
  block(7.2, 0, 1.6, 1.8, 1.6, '#a8551b');
  block(9.0, 0.5, 2.0, 2.7, 2.6, '#8a4a1f');
  block(-5.4, 3, 1, 1.1, 5, '#6e7276');
  for (const [x, z] of [[-6, -13], [6, 7], [-6, 21], [6, -19]]) {
    block(x, z, 0.25, 5, 0.25, '#20252b');
    mesh(box(0.9, 0.18, 0.4), mat('#ffb45e', '#ffb45e'), x * 0.93, 5, z);
  }

  // ---- people and machines ----
  const person = (coat, trim) => {
    const g = new THREE.Group();
    const parts = { legs: [], arms: [] };
    for (const s of [-1, 1]) {
      const leg = new THREE.Group();
      leg.position.set(s * 0.14, 0.82, 0);
      mesh(box(0.2, 0.82, 0.24), mat('#2b3036'), 0, -0.41, 0, leg);
      g.add(leg);
      parts.legs.push(leg);
      const arm = new THREE.Group();
      arm.position.set(s * 0.36, 1.4, 0);
      mesh(box(0.16, 0.68, 0.2), mat(coat), 0, -0.32, 0, arm);
      g.add(arm);
      parts.arms.push(arm);
    }
    mesh(box(0.56, 0.68, 0.32), mat(coat), 0, 1.12, 0, g);
    mesh(box(0.42, 0.44, 0.2), mat('#59483d'), 0, 1.15, 0.24, g);
    mesh(box(0.3, 0.32, 0.3), mat('#b98a66'), 0, 1.64, 0, g);
    mesh(box(0.34, 0.12, 0.36), mat(trim, trim), 0, 1.76, 0, g);
    scene.add(g);
    g.userData = parts;
    return g;
  };
  const player = { pos: V(0, 0, 10), vy: 0, yaw: Math.PI, hp: 100, dodges: 2, refill: 0, dodge: 0, dir: V(0, 0, 0),
    swing: 0, auto: 0, attacking: false, use: null, air: false, stride: 0, vel: V(0, 0, 0), shown: 0, land: 0, off: 0, jump: 0, queued: -1, queue: 0, model: person('#a03c28', '#e8dcc4') };
  // Models look along -z at yaw 0.
  const weapon = mesh(box(0.08, 0.95, 0.1), mat('#c9d1d3'), 0, -0.75, -0.25, player.model.userData.arms[1]);
  weapon.rotation.x = -0.7;

  const things = [];
  const thing = (name, verb, x, z, secs, done, model) => things.push({ name, verb, pos: V(x, 0, z), secs, done, model });
  const heap = new THREE.Group();
  for (let i = 0; i < 9; i++) {
    const b = mesh(box(0.5, 0.35, 0.7), mat(i % 3 ? '#59483d' : '#6e7276'), Math.cos(i * 2.4) * 0.6, 0.16 + (i % 3) * 0.25, Math.sin(i * 2.4) * 0.6, heap);
    b.rotation.set(i, i * 1.7, i * 0.6);
  }
  heap.position.set(-4, 0, -9);
  scene.add(heap);
  let scrap = 0;
  thing('scrap heap', 'Salvage', -4, -9, 1.8, () => say(`Scrap steel: ${++scrap}`));
  const trader = person('#4a6670', '#ffb45e');
  trader.position.set(-5.8, 0, 7.5);
  trader.rotation.y = -Math.PI / 2;
  thing('the trader', 'Talk to', -5.8, 7.5, 0, () => say('“You walk differently today.”'));

  const ring = (r, color) => {
    const m = new THREE.Mesh(new THREE.RingGeometry(r * 0.88, r, 40), new THREE.MeshBasicMaterial({ color, transparent: true, opacity: 0.9, side: THREE.DoubleSide }));
    m.rotation.x = -Math.PI / 2;
    m.visible = false;
    scene.add(m);
    return m;
  };
  const targetRing = ring(0.95, '#e8452c');
  const foes = [[3, -4], [-1, -16], [2, 20]].map(([x, z], i) => {
    const g = new THREE.Group();
    mesh(box(0.7, 0.55, 1.3), mat('#59483d'), 0, 0.72, 0, g);
    mesh(box(0.45, 0.42, 0.5), mat('#394047'), 0, 0.95, -0.8, g);
    mesh(box(0.36, 0.09, 0.06), mat('#ff4a2e', '#ff4a2e'), 0, 1, -1.06, g);
    for (const sx of [-1, 1]) for (const sz of [-1, 1]) mesh(box(0.13, 0.5, 0.13), mat('#2b3036'), sx * 0.27, 0.25, sz * 0.48, g);
    scene.add(g);
    const mark = new THREE.Mesh(new THREE.CircleGeometry(1.5, 36), new THREE.MeshBasicMaterial({ color: '#ff3b1f', transparent: true, opacity: 0.4, depthWrite: false }));
    mark.rotation.x = -Math.PI / 2;
    mark.visible = false;
    scene.add(mark);
    return { name: 'Yard dog ' + (i + 1), home: V(x, 0, z), pos: V(x, 0, z), yaw: i, hp: 100, angry: false, wind: 0, rest: 0, stun: 0, knock: V(0, 0, 0), flash: 0, dead: 0, model: g, mark };
  });
  let target = null;

  // ---- input ----
  const keys = new Set();
  const cam = { yaw: 0, pitch: 0.28, want: 6.5, dist: 6.5, left: false, right: false, look: 0, at: V(0, 0, 10), zoom: 6.5 };
  let running = false; // autorun
  let live = false;
  const clear = () => { keys.clear(); cam.left = cam.right = false; };
  const setLive = (on) => { live = on; $('start').hidden = on; if (!on) { clear(); running = false; } };

  canvas.addEventListener('contextmenu', (e) => e.preventDefault());
  // Mouse events, not pointer events: those say nothing of a second button pressed while the first is down.
  canvas.addEventListener('mousedown', (e) => {
    e.preventDefault();
    canvas.focus({ preventScroll: true });
    setLive(true);
    if (MODES[mode].lock) {
      if (document.pointerLockElement !== canvas) Promise.resolve(canvas.requestPointerLock()).catch(() => {});
      else if (e.button === 0) swing();
    }
    if (e.button === 0) cam.left = true;
    if (e.button === 2) { cam.right = true; hold(); }
    cam.moved = 0;
  });
  addEventListener('mouseup', (e) => {
    if (e.button === 0) {
      if (!MODES[mode].lock && cam.left && cam.moved < 5) pick(e);
      cam.left = false;
    }
    if (e.button === 2) cam.right = false;
    if (!cam.left && !cam.right && !MODES[mode].lock && document.pointerLockElement === canvas) document.exitPointerLock();
  });
  // The cursor is held while it turns the camera, so the turn never ends at the edge of the screen.
  const hold = () => { if (document.pointerLockElement !== canvas) Promise.resolve(canvas.requestPointerLock()).catch(() => {}); };
  addEventListener('mousemove', (e) => {
    const locked = document.pointerLockElement === canvas;
    if (!cam.left && !cam.right && !locked) return;
    const speed = 0.0045 * Number($('sense').value);
    cam.moved = (cam.moved || 0) + Math.abs(e.movementX) + Math.abs(e.movementY);
    if (cam.left && !locked && cam.moved > 6) hold();
    cam.yaw -= e.movementX * speed;
    cam.pitch = clamp(cam.pitch + e.movementY * speed, -0.5, 1.35);
    cam.look = 1.2;
    if (mode === 'classic' && cam.right) player.yaw = cam.yaw;
  });
  canvas.addEventListener('wheel', (e) => {
    if (!live) return; // the page still scrolls until the yard is clicked
    e.preventDefault();
    cam.want = clamp(cam.want * (e.deltaY > 0 ? 1.12 : 0.89), 1.8, 14);
  }, { passive: false });
  canvas.addEventListener('keydown', (e) => {
    if (e.code === 'Escape') { setLive(false); canvas.blur(); return; }
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    e.preventDefault();
    if (!live) setLive(true);
    if (e.repeat) return;
    keys.add(e.code);
    const m = MODES[mode];
    if (e.code === 'Space') player.jump = 0.14;
    else if (e.code === 'KeyR') running = !running;
    else if (e.code === 'Tab') nextTarget();
    else if (e.code === m.dodge) dodge();
    else if (e.code === m.use) use();
    else if (/^Digit[1-4]$/.test(e.code)) { player.queued = Number(e.code[5]) - 1; player.queue = 0.4; }
    if (['KeyW', 'KeyS'].includes(e.code)) running = false;
  });
  canvas.addEventListener('keyup', (e) => keys.delete(e.code));
  canvas.addEventListener('blur', () => setLive(false));
  document.addEventListener('pointerlockchange', () => {
    if (MODES[mode].lock && document.pointerLockElement !== canvas) setLive(false);
  });

  const ray = new THREE.Raycaster();
  const pick = (e) => {
    const r = canvas.getBoundingClientRect();
    ray.setFromCamera(new THREE.Vector2(((e.clientX - r.left) / r.width) * 2 - 1, 1 - ((e.clientY - r.top) / r.height) * 2), camera);
    target = foes.find((f) => !f.dead && ray.intersectObject(f.model, true).length) || null;
    player.attacking = false;
  };

  // ---- rules ----
  const calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
  let stop = 0; // the short hold when a blow lands
  let shake = 0;
  let sayUntil = 0;
  const say = (text) => { $('note').textContent = text; sayUntil = now + 2.6; };
  let now = 0;
  const flat = (a, b) => Math.hypot(a.x - b.x, a.z - b.z);
  const facing = (yaw) => V(-Math.sin(yaw), 0, -Math.cos(yaw));
  const yawTo = (a, b) => Math.atan2(a.x - b.x, a.z - b.z);
  const turn = (from, to, share) => from + Math.atan2(Math.sin(to - from), Math.cos(to - from)) * share;
  const inFront = (f, reach) => flat(player.pos, f.pos) < reach && facing(player.yaw).dot(f.pos.clone().sub(player.pos).setY(0).normalize()) > 0.4;
  const near = (reach) => foes.filter((f) => !f.dead && flat(f.pos, player.pos) < reach).sort((a, b) => flat(a.pos, player.pos) - flat(b.pos, player.pos));

  const nextTarget = () => {
    const list = near(26);
    target = list[(list.indexOf(target) + 1) % list.length] || null;
  };
  const hurt = (f, amount) => {
    f.hp -= amount;
    const push = f.pos.clone().sub(player.pos).setY(0).normalize();
    f.knock.copy(push).multiplyScalar(2.5 + amount * 0.16);
    f.flash = 0.12;
    stop = Math.min(0.07, 0.025 + amount * 0.0016);
    if (!calm) shake = Math.min(0.12, 0.02 + amount * 0.003);
    f.angry = true;
    float(f.pos, String(amount), '#fff3d6');
    if (f.hp <= 0) {
      f.dead = 5;
      f.wind = 0;
      f.mark.visible = false;
      if (target === f) target = null;
      say(`${f.name} is scrap.`);
    }
  };
  const lunge = (f, reach) => {
    const gap = flat(f.pos, player.pos);
    if (gap > 1.7 && gap < reach + 1.5) player.vel.copy(f.pos).sub(player.pos).setY(0).normalize().multiplyScalar(9);
  };
  const swing = () => {
    if (player.swing > 0.12) return;
    player.swing = 0.45;
    player.yaw = cam.yaw;
    const first = near(4.2).find((f) => inFront(f, 4.2));
    if (first) lunge(first, 3);
    near(3).filter((f) => inFront(f, 3)).forEach((f) => hurt(f, 14));
  };
  const SKILLS = [
    { name: 'Pry', cool: 3, reach: 3, does: (f) => hurt(f, 25) },
    { name: 'Rivet', cool: 5, reach: 20, does: (f) => hurt(f, 18) },
    { name: 'Boot', cool: 8, reach: 3, does: (f) => { hurt(f, 8); f.stun = 2; f.wind = 0; float(f.pos, 'stunned', '#ffd257'); } },
    { name: 'Patch', cool: 14, reach: 0, does: () => { player.hp = Math.min(100, player.hp + 40); float(player.pos, '+40', '#9fe08a'); } },
  ].map((s) => ({ ...s, left: 0 }));
  const ability = (i) => {
    const s = SKILLS[i];
    if (s.left > 0) return false;
    player.queue = 0;
    let f = target;
    if (s.reach) {
      // Soft targeting: with nothing chosen, the nearest one in front will do.
      if (!f || f.dead) f = near(s.reach).find((n) => inFront(n, s.reach)) || null;
      if (!f) return say('Nothing in front of you.');
      if (flat(f.pos, player.pos) > s.reach) return say('Too far away.');
      if (!MODES[mode].lock) target = f;
      player.yaw = yawTo(player.pos, f.pos);
      player.attacking = true;
      player.swing = 0.45;
      if (s.reach < 5) lunge(f, s.reach);
    }
    s.left = s.cool;
    s.does(f);
  };
  const moveInput = () => {
    const m = MODES[mode];
    const held = (...codes) => codes.some((c) => keys.has(c));
    let ahead = Number(held('KeyW', 'ArrowUp') || running || (cam.left && cam.right && !m.lock)) - Number(held('KeyS', 'ArrowDown'));
    let side = 0;
    let spin = 0;
    const right = Number(held('KeyD', 'ArrowRight')) - Number(held('KeyA', 'ArrowLeft'));
    if (m.turnKeys) {
      side = Number(keys.has('KeyE')) - Number(keys.has('KeyQ'));
      if (cam.right) side += right; else spin = -right;
      side = clamp(side, -1, 1);
    } else side = right;
    return { ahead, side, spin };
  };
  const wish = (input) => {
    const base = mode === 'classic' ? player.yaw : cam.yaw;
    const f = facing(base);
    const r = V(-f.z, 0, f.x);
    const d = f.multiplyScalar(input.ahead).add(r.multiplyScalar(input.side));
    return d.lengthSq() ? d.normalize() : d;
  };
  const dodge = () => {
    if (player.dodges < 1 || player.dodge > 0) return;
    player.dodges--;
    player.dodge = 0.36;
    const d = wish(moveInput());
    player.dir = d.lengthSq() ? d : facing(player.yaw).multiplyScalar(-1);
    player.use = null;
  };
  const best = () => things.filter((t) => flat(t.pos, player.pos) < 2.8).sort((a, b) => flat(a.pos, player.pos) - flat(b.pos, player.pos))[0];
  const use = () => {
    const t = best();
    if (!t) return;
    player.yaw = yawTo(player.pos, t.pos);
    if (t.secs) player.use = { t, left: t.secs }; else t.done();
  };

  // ---- each frame ----
  const floorAt = (x, z, feet) => {
    let top = 0;
    for (const s of solids) if (x > s.x0 - 0.2 && x < s.x1 + 0.2 && z > s.z0 - 0.2 && z < s.z1 + 0.2 && s.top <= feet + 0.35) top = Math.max(top, s.top);
    return top;
  };
  const free = (x, z, feet, r) => !solids.some((s) => s.top > feet + 0.35 && x > s.x0 - r && x < s.x1 + r && z > s.z0 - r && z < s.z1 + r);
  const slide = (p, dx, dz, r) => {
    if (free(p.x + dx, p.z, p.y, r)) p.x += dx;
    if (free(p.x, p.z + dz, p.y, r)) p.z += dz;
  };
  const floats = [];
  const float = (pos, text, color) => {
    const el = document.createElement('b');
    el.textContent = text;
    el.style.color = color;
    $('floats').append(el);
    floats.push({ el, pos: pos.clone().setY(pos.y + 2), left: 0.9 });
  };

  const stepPlayer = (dt) => {
    const p = player;
    const input = moveInput();
    p.yaw += input.spin * 2.9 * dt;
    if (mode === 'classic' && input.spin && !cam.left) cam.yaw += input.spin * 2.9 * dt;
    const d = wish(input);
    const moving = d.lengthSq() > 0;
    if (p.dodge > 0) {
      // Fast at first, and out of it at a run, so it joins on to what comes next.
      p.dodge -= dt;
      p.vel.copy(p.dir).multiplyScalar(6 + 13 * Math.max(0, p.dodge / 0.36));
    } else {
      const speed = mode !== 'hybrid' && input.ahead < 0 ? 4.4 : 6.8;
      const grip = p.air ? 3.5 : moving ? 13 : 17;
      p.vel.lerp(d.clone().multiplyScalar(speed), 1 - Math.exp(-grip * dt));
    }
    const was = p.pos.clone();
    slide(p.pos, p.vel.x * dt, p.vel.z * dt, 0.35);
    const gone = flat(was, p.pos) / dt;
    if (moving && p.dodge <= 0) {
      p.use = null;
      p.stride += dt * gone * 1.75;
      if (mode === 'hybrid') p.yaw = turn(p.yaw, Math.atan2(-d.x, -d.z), 1 - Math.exp(-14 * dt));
    }
    if (mode === 'action' && live) p.yaw = turn(p.yaw, cam.yaw, 1 - Math.exp(-18 * dt));
    // Forgiving jumps: a press just before landing or just after an edge counts, and letting go early makes it short.
    p.jump -= dt;
    p.off = p.air ? p.off + dt : 0;
    if (p.jump > 0 && (!p.air || (p.off < 0.1 && p.vy <= 0))) { p.vy = 7.4; p.air = true; p.off = 1; p.jump = 0; }
    p.vy -= (p.vy < 0 ? 30 : keys.has('Space') ? 20 : 34) * dt;
    p.pos.y += p.vy * dt;
    const floor = floorAt(p.pos.x, p.pos.z, p.pos.y);
    if (p.pos.y <= floor) {
      if (p.vy < -5) p.land = Math.min(0.16, -p.vy * 0.014);
      p.pos.y = floor; p.vy = 0; p.air = false; } else if (p.pos.y > floor + 0.05) p.air = true;
    if (p.dodges < 2 && (p.refill += dt) > 4) { p.dodges++; p.refill = 0; }
    p.swing = Math.max(0, p.swing - dt);
    p.hp = Math.min(100, p.hp + 1.5 * dt);
    p.queue -= dt;
    if (p.queue > 0 && SKILLS[p.queued].left <= 0) ability(p.queued);
    if (p.use) {
      p.use.left -= dt;
      if (p.use.left <= 0) { p.use.t.done(); p.use = null; }
    }
    // Tab-target schemes keep swinging at the target once the fight has begun.
    p.auto -= dt;
    if (!MODES[mode].lock && target && p.attacking && flat(target.pos, p.pos) < 3 && p.auto <= 0) {
      p.auto = 1.2;
      p.swing = 0.45;
      if (!moving) p.yaw = yawTo(p.pos, target.pos);
      hurt(target, 9);
    }
    if (p.hp <= 0) {
      p.hp = 100;
      p.pos.set(0, 0, 10);
      foes.forEach((f) => { f.angry = false; f.wind = 0; f.mark.visible = false; });
      say('You wake up by the road.');
    }
    const pace = Math.min(1, gone / 6);
    const walk = p.air ? 0 : Math.sin(p.stride) * 0.95 * pace;
    const u = p.model.userData;
    u.legs[0].rotation.x = p.air ? 0.5 : walk;
    u.legs[1].rotation.x = p.air ? -0.3 : -walk;
    u.arms[0].rotation.x = p.use ? 1.2 + Math.sin(now * 14) * 0.3 : -walk;
    u.arms[1].rotation.x = p.swing > 0 ? 2.6 - (0.45 - p.swing) * 6 : p.use ? 1.2 : walk;
    // Steps and crates are climbed smoothly on screen, though the feet are up at once.
    p.shown = p.air || Math.abs(p.pos.y - p.shown) > 1 ? p.pos.y : p.shown + (p.pos.y - p.shown) * (1 - Math.exp(-16 * dt));
    p.land *= Math.exp(-11 * dt);
    const ahead = facing(p.yaw).dot(p.vel) / 6.8;
    const aside = (p.vel.x * Math.cos(p.yaw) - p.vel.z * Math.sin(p.yaw)) / 6.8;
    p.model.position.copy(p.pos).setY(p.shown - p.land + (p.air ? 0 : Math.abs(Math.cos(p.stride)) * 0.055 * pace));
    p.model.rotation.set(p.dodge > 0 ? -0.55 * ahead : -0.1 * ahead, p.yaw, -0.09 * aside, 'YXZ');
    p.model.visible = cam.dist > 1;
  };

  const stepFoe = (f, dt) => {
    if (f.dead > 0) {
      f.dead -= dt;
      f.model.rotation.z = Math.min(Math.PI / 2, f.model.rotation.z + dt * 6);
      if (f.dead <= 0) { f.dead = 0; f.hp = 100; f.angry = false; f.pos.copy(f.home); f.model.rotation.z = 0; }
      return;
    }
    slide(f.pos, f.knock.x * dt, f.knock.z * dt, 0.5);
    f.knock.multiplyScalar(Math.exp(-9 * dt));
    f.flash -= dt;
    f.model.children.forEach((c, i) => c.material.emissive.set(f.flash > 0 ? '#c8b090' : i === 2 ? '#ff4a2e' : '#000000'));
    const gap = flat(f.pos, player.pos);
    if (f.stun > 0) { f.stun -= dt; f.mark.visible = false; }
    else if (f.wind > 0) {
      f.wind -= dt;
      f.mark.material.opacity = 0.25 + (1 - f.wind) * 0.4;
      if (f.wind <= 0) {
        f.mark.visible = false;
        f.rest = 1.4;
        if (flat(f.mark.position, player.pos) < 1.5 && player.dodge <= 0) { player.hp -= 24; float(player.pos, '-24', '#ff6a4d'); }
        else float(player.pos, 'missed', '#d8e6e8');
      }
    } else if (f.angry && live) {
      f.yaw = turn(f.yaw, yawTo(f.pos, player.pos), 1 - Math.exp(-8 * dt));
      f.rest -= dt;
      if (gap > 2.2) slide(f.pos, -Math.sin(f.yaw) * 4.6 * dt, -Math.cos(f.yaw) * 4.6 * dt, 0.5);
      else if (f.rest <= 0) {
        f.wind = 0.95;
        f.mark.position.set(player.pos.x, player.pos.y + 0.05, player.pos.z);
        f.mark.visible = true;
      }
      if (gap > 24) f.angry = false;
    } else {
      f.yaw += Math.sin(now * 0.7 + f.home.x) * 0.8 * dt;
      const to = f.home.clone().addScaledVector(facing(f.yaw), 1.5);
      f.pos.lerp(to, 0.4 * dt);
      if (gap < 4.5 && live) f.angry = true;
    }
    f.model.position.copy(f.pos);
    f.model.rotation.y = f.yaw;
  };

  const stepCamera = (dt) => {
    const m = MODES[mode];
    // After a while without a touch of the mouse, the camera comes round behind you. Never while you hold it.
    cam.look -= dt;
    const input = moveInput();
    if (mode === 'hybrid' && $('follow').checked && cam.look <= 0 && !cam.left && !cam.right && input.ahead > 0 && !target)
      cam.yaw = turn(cam.yaw, player.yaw, 1 - Math.exp(-0.9 * dt));
    if (mode === 'classic' && !cam.left && !cam.right && input.ahead) cam.yaw = turn(cam.yaw, player.yaw, 1 - Math.exp(-5 * dt));
    // It trails a little along the ground and more up and down; turning it is never delayed.
    const to = player.pos.clone().setY(player.shown);
    if (cam.at.distanceTo(to) > 6) cam.at.copy(to);
    const near1 = 1 - Math.exp(-22 * dt);
    cam.at.x += (to.x - cam.at.x) * near1;
    cam.at.z += (to.z - cam.at.z) * near1;
    cam.at.y += (to.y - cam.at.y) * (1 - Math.exp(-9 * dt));
    const pivot = cam.at.clone().setY(cam.at.y + 1.55);
    const back = V(Math.sin(cam.yaw) * Math.cos(cam.pitch), Math.sin(cam.pitch), Math.cos(cam.yaw) * Math.cos(cam.pitch));
    const side = V(Math.cos(cam.yaw), 0, -Math.sin(cam.yaw)).multiplyScalar(m.shoulder);
    if (m.shoulder) {
      ray.set(pivot, side.clone().normalize());
      ray.far = m.shoulder + 0.3;
      const hit = ray.intersectObjects(solidMeshes)[0];
      if (hit) side.setLength(Math.max(0, hit.distance - 0.3));
      pivot.add(side);
    }
    ray.set(pivot, back);
    cam.zoom += (cam.want - cam.zoom) * (1 - Math.exp(-12 * dt));
    ray.far = cam.zoom + 0.3;
    const wall = ray.intersectObjects([...solidMeshes, ground])[0];
    ray.far = Infinity;
    const room = wall ? Math.max(0.4, wall.distance - 0.3) : cam.zoom;
    // In at once, so a wall never shows its inside; out slowly, so a passing post does not pump.
    cam.dist = room < cam.dist ? room : cam.dist + (room - cam.dist) * (1 - Math.exp(-(wall ? 5 : 14) * dt));
    camera.position.copy(pivot).addScaledVector(back, cam.dist);
    camera.lookAt(pivot);
    shake *= Math.exp(-16 * dt);
    camera.position.x += Math.sin(now * 90) * shake;
    camera.position.y += Math.cos(now * 77) * shake;
    const fov = Number($('fov').value);
    if (camera.fov !== fov) { camera.fov = fov; camera.updateProjectionMatrix(); }
  };

  const place = (el, pos) => {
    const v = pos.clone().project(camera);
    el.style.display = v.z < 1 ? '' : 'none';
    el.style.transform = `translate(${((v.x + 1) / 2) * canvas.clientWidth}px, ${((1 - v.y) / 2) * canvas.clientHeight}px) translate(-50%, -50%)`;
  };
  const hud = (dt) => {
    $('hp').style.width = player.hp + '%';
    $('pips').textContent = MODES[mode].dodge ? '●'.repeat(player.dodges) + '○'.repeat(2 - player.dodges) : '';
    $('pips').setAttribute('aria-label', `${player.dodges} dodges ready`);
    SKILLS.forEach((s, i) => {
      s.left = Math.max(0, s.left - dt);
      $('skill' + i).style.setProperty('--left', (s.left / s.cool) * 100 + '%');
    });
    const t = best();
    const prompt = $('prompt');
    prompt.hidden = !t || !live;
    if (t) {
      prompt.textContent = player.use ? `${t.verb}… ${player.use.left.toFixed(1)}` : `${MODES[mode].use.slice(3)}  ${t.verb} ${t.name}`;
      if (live) place(prompt, t.pos.clone().setY(1.9));
    }
    $('foe').hidden = !target;
    targetRing.visible = !!target;
    if (target) {
      $('foename').textContent = target.name;
      $('foehp').style.width = Math.max(0, target.hp) + '%';
      targetRing.position.set(target.pos.x, 0.05, target.pos.z);
    }
    $('cross').hidden = !MODES[mode].lock;
    if (now > sayUntil) $('note').textContent = '';
    for (let i = floats.length - 1; i >= 0; i--) {
      const f = floats[i];
      f.left -= dt;
      f.pos.y += dt * 1.1;
      place(f.el, f.pos);
      if (f.left <= 0) { f.el.remove(); floats.splice(i, 1); }
    }
  };

  const setMode = (next) => {
    mode = next;
    if (document.pointerLockElement === canvas) document.exitPointerLock();
    clear();
    running = player.attacking = false;
    target = null;
    cam.want = mode === 'action' ? 4 : 6.5;
    document.querySelectorAll('[data-mode]').forEach((b) => b.setAttribute('aria-pressed', String(b.dataset.mode === mode)));
    $('help').textContent = MODES[mode].help;
  };
  document.querySelectorAll('[data-mode]').forEach((b) => b.addEventListener('click', () => setMode(b.dataset.mode)));
  $('skills').innerHTML = SKILLS.map((s, i) => `<span id="skill${i}"><i>${i + 1}</i>${s.name}</span>`).join('');

  const size = () => {
    const w = stage.clientWidth;
    const h = stage.clientHeight;
    renderer.setPixelRatio(Math.min(devicePixelRatio, 2));
    renderer.setSize(w, h);
    camera.aspect = w / h;
    camera.updateProjectionMatrix();
  };
  const sizer = new ResizeObserver(size);
  sizer.observe(stage);
  size();
  setMode('hybrid');

  const step = (dt) => {
    now += dt;
    stop -= dt;
    const slow = stop > 0 ? dt * 0.12 : dt;
    stepPlayer(slow);
    foes.forEach((f) => stepFoe(f, slow));
    stepCamera(dt);
    hud(dt);
  };
  let last = performance.now();
  const frame = (t) => {
    step(Math.min(0.05, Math.max(0, (t - last) / 1000)));
    last = t;
    renderer.render(scene, camera);
    requestAnimationFrame(frame);
  };
  requestAnimationFrame(frame);
  // For checking the lab by script.
  window.lab = { player, cam, foes, keys, setMode, step, ability, get target() { return target; }, get mode() { return mode; } };
}
