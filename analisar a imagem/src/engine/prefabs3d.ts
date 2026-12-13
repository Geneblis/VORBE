import * as THREE from 'three';
import { EntityMaterial, MeshPrefabKind, SceneEntity } from './types';

function makeContactShadowTexture(): THREE.CanvasTexture {
  const size = 128;
  const canvas = document.createElement('canvas');
  canvas.width = size;
  canvas.height = size;
  const ctx = canvas.getContext('2d')!;
  const grad = ctx.createRadialGradient(size / 2, size / 2, 4, size / 2, size / 2, size / 2);
  grad.addColorStop(0, 'rgba(8, 11, 16, 0.65)');
  grad.addColorStop(0.55, 'rgba(8, 11, 16, 0.28)');
  grad.addColorStop(1, 'rgba(8, 11, 16, 0)');
  ctx.fillStyle = grad;
  ctx.fillRect(0, 0, size, size);
  const tex = new THREE.CanvasTexture(canvas);
  tex.colorSpace = THREE.SRGBColorSpace;
  return tex;
}

export function makeBrushedBumpTexture(): THREE.CanvasTexture {
  const canvas = document.createElement('canvas');
  canvas.width = 256;
  canvas.height = 256;
  const ctx = canvas.getContext('2d')!;
  ctx.fillStyle = '#808080';
  ctx.fillRect(0, 0, 256, 256);
  for (let y = 0; y < 256; y += 2) {
    const shade = 115 + Math.floor(Math.sin(y * 0.45) * 14 + ((y * 37) % 19));
    ctx.fillStyle = `rgb(${shade},${shade},${shade})`;
    ctx.fillRect(0, y, 256, 1);
  }
  const tex = new THREE.CanvasTexture(canvas);
  tex.wrapS = THREE.RepeatWrapping;
  tex.wrapT = THREE.RepeatWrapping;
  tex.repeat.set(2, 2);
  return tex;
}

let cachedShadowTex: THREE.CanvasTexture | null = null;
let cachedBumpTex: THREE.CanvasTexture | null = null;

function getSharedTextures() {
  if (!cachedShadowTex) cachedShadowTex = makeContactShadowTexture();
  if (!cachedBumpTex) cachedBumpTex = makeBrushedBumpTexture();
  return { shadowTex: cachedShadowTex, bumpTex: cachedBumpTex };
}

function addContactShadow(group: THREE.Group, radius: number) {
  const { shadowTex } = getSharedTextures();
  const disc = new THREE.Mesh(
    new THREE.CircleGeometry(radius, 28),
    new THREE.MeshBasicMaterial({
      map: shadowTex,
      transparent: true,
      opacity: 0.55,
      depthWrite: false,
    }),
  );
  disc.rotation.x = -Math.PI / 2;
  disc.position.y = 0.016;
  disc.userData.isHelper = true;
  group.add(disc);
}

/**
 * Builds composite 3-12 part procedural 3D meshes pivoted at bottom-center
 * so every entity sits flush on Y=0 with rich silhouette hierarchy and varied PBR roughness.
 */
export function buildEntityObject3D(entity: SceneEntity): THREE.Group {
  const root = new THREE.Group();
  root.name = entity.name;
  root.userData.entityId = entity.id;

  const matCfg: EntityMaterial = entity.material ?? {
    baseColor: '#5c6b80',
    roughness: 0.45,
    metalness: 0.65,
    emissiveColor: '#478cbf',
    emissiveIntensity: 0.8,
  };

  const { bumpTex } = getSharedTextures();

  const primaryMat = new THREE.MeshStandardMaterial({
    color: new THREE.Color(matCfg.baseColor),
    roughness: matCfg.roughness,
    metalness: matCfg.metalness,
    bumpMap: bumpTex,
    bumpScale: 0.018,
  });
  primaryMat.userData.role = 'primary';

  const secondaryMat = new THREE.MeshStandardMaterial({
    color: new THREE.Color('#2a313d'),
    roughness: Math.min(0.92, matCfg.roughness + 0.32),
    metalness: Math.max(0.15, matCfg.metalness - 0.35),
  });
  secondaryMat.userData.role = 'secondary';

  const copperTrimMat = new THREE.MeshStandardMaterial({
    color: new THREE.Color('#d27643'),
    roughness: 0.24,
    metalness: 0.88,
    bumpMap: bumpTex,
    bumpScale: 0.01,
  });
  copperTrimMat.userData.role = 'trim';

  const emissiveMat = new THREE.MeshStandardMaterial({
    color: new THREE.Color(matCfg.emissiveColor),
    emissive: new THREE.Color(matCfg.emissiveColor),
    emissiveIntensity: matCfg.emissiveIntensity,
    roughness: 0.16,
    metalness: 0.2,
  });
  emissiveMat.userData.role = 'emissive';

  if (entity.kind === 'Camera3d') {
    buildCameraGizmo(root);
    return root;
  }

  if (entity.kind === 'DirectionalLight') {
    buildSunGizmo(root);
    return root;
  }

  const prefab: MeshPrefabKind = entity.meshPrefab ?? 'crate';

  switch (prefab) {
    case 'monolith':
      buildMonolithPrefab(root, primaryMat, secondaryMat, copperTrimMat, emissiveMat);
      break;
    case 'drone':
      buildScoutDronePrefab(root, primaryMat, secondaryMat, copperTrimMat, emissiveMat);
      break;
    case 'rover':
      buildRoverPrefab(root, primaryMat, secondaryMat, copperTrimMat, emissiveMat);
      break;
    case 'pines':
      buildPineClusterPrefab(root, primaryMat, secondaryMat);
      break;
    case 'crystal':
      buildCrystalPrefab(root, secondaryMat, copperTrimMat, emissiveMat);
      break;
    default:
      buildSupplyCratePrefab(root, primaryMat, secondaryMat, copperTrimMat, emissiveMat);
      break;
  }

  root.traverse((obj) => {
    if ((obj as THREE.Mesh).isMesh) {
      const m = obj as THREE.Mesh;
      m.userData.entityId = entity.id;
      if (!m.userData.isHelper) {
        m.castShadow = true;
        m.receiveShadow = true;
      }
    }
  });

  return root;
}

function buildMonolithPrefab(
  group: THREE.Group,
  primary: THREE.Material,
  secondary: THREE.Material,
  trim: THREE.Material,
  emissive: THREE.Material,
) {
  // 1. Stepped octagonal plinth
  const baseLower = new THREE.Mesh(new THREE.CylinderGeometry(1.18, 1.32, 0.24, 8), secondary);
  baseLower.position.y = 0.12;
  group.add(baseLower);

  const baseUpper = new THREE.Mesh(new THREE.CylinderGeometry(0.92, 1.05, 0.2, 8), primary);
  baseUpper.position.y = 0.34;
  group.add(baseUpper);

  // 2. Twin tapered forged-iron obelisk pylons framing the core
  const pylonGeo = new THREE.BoxGeometry(0.32, 2.35, 0.44);
  const leftPylon = new THREE.Mesh(pylonGeo, primary);
  leftPylon.position.set(-0.46, 1.58, 0);
  leftPylon.rotation.z = -0.06;
  group.add(leftPylon);

  const rightPylon = new THREE.Mesh(pylonGeo, primary);
  rightPylon.position.set(0.46, 1.58, 0);
  rightPylon.rotation.z = 0.06;
  group.add(rightPylon);

  // 3. Copper stabilizer crown & mid collar
  const crown = new THREE.Mesh(new THREE.TorusGeometry(0.54, 0.055, 10, 24), trim);
  crown.rotation.x = Math.PI / 2;
  crown.position.y = 2.62;
  group.add(crown);

  const collar = new THREE.Mesh(new THREE.TorusGeometry(0.68, 0.045, 10, 24), trim);
  collar.rotation.x = Math.PI / 2;
  collar.position.y = 1.15;
  group.add(collar);

  // 4. Levitating faceted resonance core crystal
  const core = new THREE.Mesh(new THREE.OctahedronGeometry(0.36, 0), emissive);
  core.scale.set(0.85, 1.45, 0.85);
  core.position.y = 1.75;
  group.add(core);

  // 5. Vertical emissive conduit strips on both pylons
  const stripGeo = new THREE.BoxGeometry(0.06, 1.65, 0.47);
  const stripL = new THREE.Mesh(stripGeo, emissive);
  stripL.position.set(-0.44, 1.55, 0);
  stripL.rotation.z = -0.06;
  group.add(stripL);

  const stripR = new THREE.Mesh(stripGeo, emissive);
  stripR.position.set(0.44, 1.55, 0);
  stripR.rotation.z = 0.06;
  group.add(stripR);

  // 6. Apex beacon spire
  const spire = new THREE.Mesh(new THREE.ConeGeometry(0.14, 0.55, 6), trim);
  spire.position.y = 3.05;
  group.add(spire);

  addContactShadow(group, 1.65);
}

function buildScoutDronePrefab(
  group: THREE.Group,
  primary: THREE.Material,
  secondary: THREE.Material,
  trim: THREE.Material,
  emissive: THREE.Material,
) {
  // Centered vertically at y=0.62 so bottom thrusters sit cleanly at y=0
  const bodyY = 0.62;

  // 1. Armored main fuselage
  const hull = new THREE.Mesh(new THREE.CylinderGeometry(0.46, 0.42, 0.58, 12), primary);
  hull.position.y = bodyY;
  group.add(hull);

  // 2. Domed top sensor cap
  const dome = new THREE.Mesh(
    new THREE.SphereGeometry(0.45, 16, 10, 0, Math.PI * 2, 0, Math.PI * 0.5),
    secondary,
  );
  dome.position.y = bodyY + 0.28;
  group.add(dome);

  // 3. Copper equatorial trim band
  const band = new THREE.Mesh(new THREE.TorusGeometry(0.46, 0.04, 8, 24), trim);
  band.rotation.x = Math.PI / 2;
  band.position.y = bodyY - 0.08;
  group.add(band);

  // 4. Front optical bezel + glowing amber lens
  const bezel = new THREE.Mesh(new THREE.CylinderGeometry(0.22, 0.24, 0.14, 16), trim);
  bezel.rotation.x = Math.PI / 2;
  bezel.position.set(0, bodyY + 0.04, 0.42);
  group.add(bezel);

  const lens = new THREE.Mesh(new THREE.SphereGeometry(0.17, 14, 12), emissive);
  lens.scale.set(1, 1, 0.45);
  lens.position.set(0, bodyY + 0.04, 0.47);
  group.add(lens);

  // 5. Twin side thruster nacelles / stabilizer pods
  const podGeo = new THREE.BoxGeometry(0.18, 0.34, 0.42);
  const leftPod = new THREE.Mesh(podGeo, secondary);
  leftPod.position.set(-0.56, bodyY - 0.02, -0.02);
  group.add(leftPod);

  const rightPod = new THREE.Mesh(podGeo, secondary);
  rightPod.position.set(0.56, bodyY - 0.02, -0.02);
  group.add(rightPod);

  // 6. Bottom thruster bell & glow core
  const thruster = new THREE.Mesh(new THREE.CylinderGeometry(0.24, 0.16, 0.24, 12), secondary);
  thruster.position.y = bodyY - 0.38;
  group.add(thruster);

  const flame = new THREE.Mesh(new THREE.ConeGeometry(0.12, 0.22, 10), emissive);
  flame.rotation.x = Math.PI;
  flame.position.y = bodyY - 0.54;
  group.add(flame);

  // 7. Dorsal telemetry antenna
  const mast = new THREE.Mesh(new THREE.CylinderGeometry(0.02, 0.028, 0.45, 8), trim);
  mast.position.set(-0.18, bodyY + 0.72, -0.1);
  group.add(mast);

  const tip = new THREE.Mesh(new THREE.SphereGeometry(0.045, 8, 8), emissive);
  tip.position.set(-0.18, bodyY + 0.96, -0.1);
  group.add(tip);
}

function buildRoverPrefab(
  group: THREE.Group,
  primary: THREE.Material,
  secondary: THREE.Material,
  trim: THREE.Material,
  emissive: THREE.Material,
) {
  // 1. Main armored chassis
  const chassis = new THREE.Mesh(new THREE.BoxGeometry(1.15, 0.42, 1.82), primary);
  chassis.position.y = 0.56;
  group.add(chassis);

  // 2. Sloped glass-tinted forward cabin
  const cabin = new THREE.Mesh(
    new THREE.BoxGeometry(0.92, 0.34, 0.76),
    new THREE.MeshStandardMaterial({
      color: '#1b2c3d',
      roughness: 0.14,
      metalness: 0.85,
    }),
  );
  cabin.position.set(0, 0.9, 0.22);
  group.add(cabin);

  // 3. Rear cargo / battery deck
  const cargo = new THREE.Mesh(new THREE.BoxGeometry(0.96, 0.26, 0.74), secondary);
  cargo.position.set(0, 0.88, -0.5);
  group.add(cargo);

  // 4. Copper roll-bar & front bumper
  const bumper = new THREE.Mesh(new THREE.BoxGeometry(1.22, 0.12, 0.14), trim);
  bumper.position.set(0, 0.44, 0.94);
  group.add(bumper);

  // 5. Twin headlights
  const lampGeo = new THREE.BoxGeometry(0.2, 0.1, 0.06);
  const lampL = new THREE.Mesh(lampGeo, emissive);
  lampL.position.set(-0.36, 0.6, 0.92);
  group.add(lampL);

  const lampR = new THREE.Mesh(lampGeo, emissive);
  lampR.position.set(0.36, 0.6, 0.92);
  group.add(lampR);

  // 6. Dorsal radar dish turret
  const turretStem = new THREE.Mesh(new THREE.CylinderGeometry(0.06, 0.09, 0.28, 10), trim);
  turretStem.position.set(0.18, 1.12, -0.42);
  group.add(turretStem);

  const dish = new THREE.Mesh(new THREE.CylinderGeometry(0.28, 0.08, 0.12, 14), trim);
  dish.rotation.x = Math.PI * 0.35;
  dish.position.set(0.18, 1.32, -0.34);
  group.add(dish);

  // 7. Six heavy treaded wheels flush with Y=0
  const wheelGeo = new THREE.CylinderGeometry(0.28, 0.28, 0.22, 16);
  wheelGeo.rotateZ(Math.PI / 2);
  const hubGeo = new THREE.CylinderGeometry(0.12, 0.12, 0.24, 10);
  hubGeo.rotateZ(Math.PI / 2);

  const zOffsets = [-0.62, 0, 0.62];
  for (const side of [-1, 1]) {
    for (const zOff of zOffsets) {
      const wheel = new THREE.Mesh(wheelGeo, secondary);
      wheel.position.set(side * 0.66, 0.28, zOff);
      group.add(wheel);

      const hub = new THREE.Mesh(hubGeo, trim);
      hub.position.set(side * 0.66, 0.28, zOff);
      group.add(hub);
    }
  }

  addContactShadow(group, 1.45);
}

function buildPineClusterPrefab(
  group: THREE.Group,
  foliageMat: THREE.Material,
  rockMat: THREE.Material,
) {
  const trunkMat = new THREE.MeshStandardMaterial({
    color: '#5b4030',
    roughness: 0.9,
    metalness: 0.04,
  });

  const trees = [
    { x: 0, z: 0, s: 1.08 },
    { x: -0.95, z: 0.55, s: 0.84 },
    { x: 0.85, z: 0.45, s: 0.72 },
  ];

  for (const t of trees) {
    const trunk = new THREE.Mesh(
      new THREE.CylinderGeometry(0.1 * t.s, 0.15 * t.s, 0.75 * t.s, 8),
      trunkMat,
    );
    trunk.position.set(t.x, 0.375 * t.s, t.z);
    group.add(trunk);

    const tiers = [
      { y: 1.05, r: 0.74, h: 1.05 },
      { y: 1.65, r: 0.56, h: 0.92 },
      { y: 2.15, r: 0.36, h: 0.74 },
    ];
    for (const tier of tiers) {
      const cone = new THREE.Mesh(
        new THREE.ConeGeometry(tier.r * t.s, tier.h * t.s, 7),
        foliageMat,
      );
      cone.position.set(t.x, tier.y * t.s, t.z);
      group.add(cone);
    }
  }

  // Grounded basalt rock accents
  const rockA = new THREE.Mesh(new THREE.DodecahedronGeometry(0.32, 0), rockMat);
  rockA.scale.set(1.2, 0.68, 1.0);
  rockA.position.set(-0.35, 0.18, 0.68);
  group.add(rockA);

  const rockB = new THREE.Mesh(new THREE.DodecahedronGeometry(0.24, 0), rockMat);
  rockB.scale.set(1.1, 0.6, 0.9);
  rockB.position.set(0.42, 0.14, -0.35);
  group.add(rockB);

  addContactShadow(group, 1.75);
}

function buildCrystalPrefab(
  group: THREE.Group,
  secondary: THREE.Material,
  trim: THREE.Material,
  emissive: THREE.Material,
) {
  const socket = new THREE.Mesh(new THREE.CylinderGeometry(0.42, 0.52, 0.36, 8), secondary);
  socket.position.y = 0.18;
  group.add(socket);

  const ring = new THREE.Mesh(new THREE.TorusGeometry(0.4, 0.045, 8, 16), trim);
  ring.rotation.x = Math.PI / 2;
  ring.position.y = 0.36;
  group.add(ring);

  const shardMain = new THREE.Mesh(new THREE.OctahedronGeometry(0.34, 0), emissive);
  shardMain.scale.set(0.75, 1.8, 0.75);
  shardMain.position.y = 0.92;
  group.add(shardMain);

  const shardSide = new THREE.Mesh(new THREE.OctahedronGeometry(0.2, 0), emissive);
  shardSide.scale.set(0.7, 1.4, 0.7);
  shardSide.position.set(0.26, 0.62, 0.12);
  shardSide.rotation.z = -0.35;
  group.add(shardSide);

  addContactShadow(group, 0.75);
}

function buildSupplyCratePrefab(
  group: THREE.Group,
  primary: THREE.Material,
  secondary: THREE.Material,
  trim: THREE.Material,
  emissive: THREE.Material,
) {
  const body = new THREE.Mesh(new THREE.BoxGeometry(0.95, 0.85, 0.95), primary);
  body.position.y = 0.425;
  group.add(body);

  const frame = new THREE.Mesh(new THREE.BoxGeometry(1.02, 0.14, 1.02), secondary);
  frame.position.y = 0.78;
  group.add(frame);

  const latch = new THREE.Mesh(new THREE.BoxGeometry(0.28, 0.18, 0.08), trim);
  latch.position.set(0, 0.55, 0.48);
  group.add(latch);

  const indicator = new THREE.Mesh(new THREE.BoxGeometry(0.36, 0.06, 0.04), emissive);
  indicator.position.set(0, 0.78, 0.52);
  group.add(indicator);

  addContactShadow(group, 0.85);
}

function buildCameraGizmo(group: THREE.Group) {
  const lineMat = new THREE.LineBasicMaterial({ color: 0xfc7f7f });
  const pts = [
    new THREE.Vector3(0, 0, 0),
    new THREE.Vector3(-0.42, 0.28, -0.78),
    new THREE.Vector3(0, 0, 0),
    new THREE.Vector3(0.42, 0.28, -0.78),
    new THREE.Vector3(0, 0, 0),
    new THREE.Vector3(0.42, -0.28, -0.78),
    new THREE.Vector3(0, 0, 0),
    new THREE.Vector3(-0.42, -0.28, -0.78),
    new THREE.Vector3(-0.42, 0.28, -0.78),
    new THREE.Vector3(0.42, 0.28, -0.78),
    new THREE.Vector3(0.42, 0.28, -0.78),
    new THREE.Vector3(0.42, -0.28, -0.78),
    new THREE.Vector3(0.42, -0.28, -0.78),
    new THREE.Vector3(-0.42, -0.28, -0.78),
    new THREE.Vector3(-0.42, -0.28, -0.78),
    new THREE.Vector3(-0.42, 0.28, -0.78),
  ];
  const frustum = new THREE.LineSegments(new THREE.BufferGeometry().setFromPoints(pts), lineMat);
  frustum.userData.isHelper = true;
  group.add(frustum);

  const body = new THREE.Mesh(
    new THREE.BoxGeometry(0.36, 0.26, 0.34),
    new THREE.MeshStandardMaterial({ color: '#c45e5e', roughness: 0.45, metalness: 0.4 }),
  );
  body.position.z = 0.16;
  body.userData.isHelper = true;
  group.add(body);
}

function buildSunGizmo(group: THREE.Group) {
  const core = new THREE.Mesh(
    new THREE.SphereGeometry(0.22, 12, 10),
    new THREE.MeshBasicMaterial({ color: 0xf5c26b }),
  );
  core.userData.isHelper = true;
  group.add(core);

  const rayPts: THREE.Vector3[] = [];
  for (let i = 0; i < 6; i++) {
    const a = (i / 6) * Math.PI * 2;
    const x = Math.cos(a) * 0.26;
    const z = Math.sin(a) * 0.26;
    rayPts.push(new THREE.Vector3(x, -0.1, z), new THREE.Vector3(x, -0.85, z));
  }
  const rays = new THREE.LineSegments(
    new THREE.BufferGeometry().setFromPoints(rayPts),
    new THREE.LineBasicMaterial({ color: 0xf5c26b }),
  );
  rays.userData.isHelper = true;
  group.add(rays);
}
