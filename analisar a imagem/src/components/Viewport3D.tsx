import React, { useEffect, useRef, useState } from 'react';
import * as THREE from 'three';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';
import { TransformControls } from 'three/addons/controls/TransformControls.js';
import { RoomEnvironment } from 'three/addons/environments/RoomEnvironment.js';
import {
  CameraPreset,
  EntityTransform,
  GizmoMode,
  GizmoSpace,
  RenderSettings,
  SceneEntity,
  ShadingMode,
} from '../engine/types';
import { SPRITE_IMAGES } from '../engine/defaultProject';
import { buildEntityObject3D } from '../engine/prefabs3d';
import { evaluateAnimationAtTime, roundCoord } from '../engine/engineLogic';
import {
  Box,
  Crosshair,
  Eye,
  Grid3X3,
  Move,
  RotateCw,
  Scale,
  MousePointer2,
} from 'lucide-react';
import { AnimationClip } from '../engine/types';

interface Viewport3DProps {
  entities: SceneEntity[];
  selectedEntityId: string | null;
  renderSettings: RenderSettings;
  activeClip: AnimationClip | undefined;
  isPlaying: boolean;
  animationTime: number;
  onSelectEntity: (id: string | null) => void;
  onTransformCommit: (entityId: string, transform: EntityTransform) => void;
  onChangeShading: (mode: ShadingMode) => void;
  onToggleGrid: () => void;
  onToggleGizmos: () => void;
  showViewportReadout?: boolean;
  compact?: boolean;
}

const _raycaster = new THREE.Raycaster();
const _ndc = new THREE.Vector2();
const _targetCamPos = new THREE.Vector3();
const _targetLookAt = new THREE.Vector3();
const _worldPos = new THREE.Vector3();

function detectSoftwareGl(): boolean {
  try {
    const gl = document.createElement('canvas').getContext('webgl2');
    if (!gl) return true;
    const ext = gl.getExtension('WEBGL_debug_renderer_info');
    const param = ext ? ext.UNMASKED_RENDERER_WEBGL : gl.RENDERER;
    const gpu = String(gl.getParameter(param));
    gl.getExtension('WEBGL_lose_context')?.loseContext();
    return /SwiftShader|llvmpipe|softpipe|Software|Basic Render/i.test(gpu);
  } catch {
    return true;
  }
}

export const Viewport3D: React.FC<Viewport3DProps> = ({
  entities,
  selectedEntityId,
  renderSettings,
  activeClip,
  isPlaying,
  animationTime,
  onSelectEntity,
  onTransformCommit,
  onChangeShading,
  onToggleGrid,
  onToggleGizmos,
  showViewportReadout = true,
  compact = false,
}) => {
  const mountRef = useRef<HTMLDivElement | null>(null);
  const [gizmoMode, setGizmoMode] = useState<GizmoMode>('translate');
  const [gizmoSpace, setGizmoSpace] = useState<GizmoSpace>('world');
  const [cameraPreset, setCameraPreset] = useState<CameraPreset>('perspectiva');
  const [webglError, setWebglError] = useState(false);

  // Refs so WebGL mounts once and never tears down on React updates
  const entitiesRef = useRef(entities);
  const selectedIdRef = useRef(selectedEntityId);
  const renderSettingsRef = useRef(renderSettings);
  const activeClipRef = useRef(activeClip);
  const isPlayingRef = useRef(isPlaying);
  const animationTimeRef = useRef(animationTime);
  const gizmoModeRef = useRef(gizmoMode);
  const gizmoSpaceRef = useRef(gizmoSpace);
  const onSelectRef = useRef(onSelectEntity);
  const onTransformCommitRef = useRef(onTransformCommit);

  entitiesRef.current = entities;
  selectedIdRef.current = selectedEntityId;
  renderSettingsRef.current = renderSettings;
  activeClipRef.current = activeClip;
  isPlayingRef.current = isPlaying;
  animationTimeRef.current = animationTime;
  gizmoModeRef.current = gizmoMode;
  gizmoSpaceRef.current = gizmoSpace;
  onSelectRef.current = onSelectEntity;
  onTransformCommitRef.current = onTransformCommit;

  const sceneApiRef = useRef<{
    syncAll: () => void;
    applyCameraPreset: (preset: CameraPreset) => void;
    requestRender: () => void;
    startAnimLoopIfNeeded: () => void;
  } | null>(null);

  useEffect(() => {
    const container = mountRef.current;
    if (!container) return;

    const isSoftwareGl = detectSoftwareGl();

    let renderer: THREE.WebGLRenderer;
    try {
      renderer = new THREE.WebGLRenderer({
        antialias: !isSoftwareGl,
        powerPreference: 'high-performance',
      });
    } catch {
      setWebglError(true);
      return;
    }

    renderer.outputColorSpace = THREE.SRGBColorSpace;
    renderer.toneMapping = THREE.ACESFilmicToneMapping;
    renderer.toneMappingExposure = renderSettingsRef.current.exposure;
    renderer.setPixelRatio(isSoftwareGl ? 1 : Math.min(window.devicePixelRatio, 2));
    renderer.shadowMap.enabled = !isSoftwareGl && renderSettingsRef.current.shadowsEnabled;
    renderer.shadowMap.type = THREE.PCFSoftShadowMap;
    renderer.domElement.style.display = 'block';
    renderer.domElement.style.width = '100%';
    renderer.domElement.style.height = '100%';

    container.innerHTML = '';
    container.appendChild(renderer.domElement);

    const scene = new THREE.Scene();
    scene.background = new THREE.Color('#1a202b');
    scene.fog = new THREE.FogExp2('#1d2430', renderSettingsRef.current.fogDensity);

    // Mandatory studio environment reflection on every device
    const pmrem = new THREE.PMREMGenerator(renderer);
    const envRT = pmrem.fromScene(new RoomEnvironment(), 0.04);
    scene.environment = envRT.texture;
    pmrem.dispose();

    const width = Math.max(100, container.clientWidth);
    const height = Math.max(100, container.clientHeight);
    renderer.setSize(width, height, false);

    const camera = new THREE.PerspectiveCamera(46, width / height, 0.1, 160);
    camera.position.set(6.4, 4.2, 6.8);

    const controls = new OrbitControls(camera, renderer.domElement);
    controls.target.set(0, 0.9, 0);
    controls.enableDamping = !isSoftwareGl;
    controls.dampingFactor = 0.08;
    controls.maxPolarAngle = Math.PI * 0.49;
    controls.minDistance = 2.2;
    controls.maxDistance = 28;
    controls.update();

    // Warm key light + cool HemisphereLight fill + subtle rim light
    const hemiLight = new THREE.HemisphereLight('#a8c7ea', '#272c36', 0.65);
    scene.add(hemiLight);

    const keyLight = new THREE.DirectionalLight('#fff0d9', 2.25);
    keyLight.position.set(6.5, 9.5, 5.2);
    keyLight.castShadow = !isSoftwareGl;
    keyLight.shadow.mapSize.set(1024, 1024);
    keyLight.shadow.camera.left = -9;
    keyLight.shadow.camera.right = 9;
    keyLight.shadow.camera.top = 9;
    keyLight.shadow.camera.bottom = -9;
    keyLight.shadow.bias = -0.0005;
    keyLight.shadow.normalBias = 0.02;
    scene.add(keyLight);

    const rimLight = new THREE.DirectionalLight('#6da8e6', 0.75);
    rimLight.position.set(-7, 5, -6);
    scene.add(rimLight);

    // Ground stage + basalt-copper central plinth + Godot-style studio grid
    const floorMat = new THREE.MeshStandardMaterial({
      color: '#222833',
      roughness: 0.88,
      metalness: 0.08,
    });
    const groundPlane = new THREE.Mesh(new THREE.CircleGeometry(36, 48), floorMat);
    groundPlane.rotation.x = -Math.PI / 2;
    groundPlane.position.y = -0.03;
    groundPlane.receiveShadow = true;
    scene.add(groundPlane);

    // Textured architectural outpost pad using our generated basalt-copper seamless texture
    const texLoader = new THREE.TextureLoader();
    const padTexture = texLoader.load(SPRITE_IMAGES.ruinsTileset, () => {
      requestRender();
    });
    padTexture.colorSpace = THREE.SRGBColorSpace;
    padTexture.wrapS = THREE.RepeatWrapping;
    padTexture.wrapT = THREE.RepeatWrapping;
    padTexture.repeat.set(3, 3);
    padTexture.anisotropy = renderer.capabilities.getMaxAnisotropy();

    const padRim = new THREE.Mesh(
      new THREE.CylinderGeometry(5.65, 5.95, 0.08, 36),
      new THREE.MeshStandardMaterial({
        color: '#2c3442',
        roughness: 0.65,
        metalness: 0.35,
      }),
    );
    padRim.position.y = -0.045;
    padRim.receiveShadow = true;
    scene.add(padRim);

    const padSurface = new THREE.Mesh(
      new THREE.CircleGeometry(5.52, 36),
      new THREE.MeshStandardMaterial({
        color: 0xffffff,
        map: padTexture,
        roughness: 0.68,
        metalness: 0.18,
      }),
    );
    padSurface.rotation.x = -Math.PI / 2;
    padSurface.position.y = -0.002;
    padSurface.receiveShadow = true;
    scene.add(padSurface);

    const gridHelper = new THREE.GridHelper(28, 28, 0x478cbf, 0x2d3544);
    gridHelper.position.y = 0.004;
    const gridMats = Array.isArray(gridHelper.material)
      ? gridHelper.material
      : [gridHelper.material];
    for (const gm of gridMats) {
      gm.transparent = true;
      gm.opacity = 0.45;
    }
    scene.add(gridHelper);

    const axesHelper = new THREE.AxesHelper(2.2);
    axesHelper.position.y = 0.012;
    scene.add(axesHelper);

    // Selection wireframe ring indicator
    const selectionRing = new THREE.Mesh(
      new THREE.RingGeometry(0.85, 0.96, 32),
      new THREE.MeshBasicMaterial({
        color: 0xe06c38,
        side: THREE.DoubleSide,
        transparent: true,
        opacity: 0.9,
        depthWrite: false,
      }),
    );
    selectionRing.rotation.x = -Math.PI / 2;
    selectionRing.position.y = 0.025;
    selectionRing.visible = false;
    scene.add(selectionRing);

    // TransformControls Gizmo
    const transformControls = new TransformControls(camera, renderer.domElement);
    transformControls.setSize(0.75);
    const gizmoHelper = transformControls.getHelper();
    scene.add(gizmoHelper);

    let isDraggingGizmo = false;
    transformControls.addEventListener('dragging-changed', (ev) => {
      isDraggingGizmo = Boolean(ev.value);
      controls.enabled = !isDraggingGizmo;
      if (!isDraggingGizmo) {
        const obj = transformControls.object;
        const eid = obj?.userData?.entityId as string | undefined;
        if (obj && eid) {
          onTransformCommitRef.current(eid, {
            translation: {
              x: roundCoord(obj.position.x),
              y: roundCoord(obj.position.y),
              z: roundCoord(obj.position.z),
            },
            rotation: {
              x: roundCoord(THREE.MathUtils.radToDeg(obj.rotation.x)),
              y: roundCoord(THREE.MathUtils.radToDeg(obj.rotation.y)),
              z: roundCoord(THREE.MathUtils.radToDeg(obj.rotation.z)),
            },
            scale: {
              x: roundCoord(obj.scale.x),
              y: roundCoord(obj.scale.y),
              z: roundCoord(obj.scale.z),
            },
          });
        }
      }
      requestRender();
    });
    transformControls.addEventListener('change', () => {
      const obj = transformControls.object;
      if (obj) {
        obj.updateWorldMatrix(true, false);
        obj.getWorldPosition(_worldPos);
        selectionRing.position.set(_worldPos.x, 0.025, _worldPos.z);
      }
      requestRender();
    });

    const entityObjects = new Map<string, { group: THREE.Group; prefab: string; kind: string }>();
    const interactables: THREE.Object3D[] = [];
    const normalOverrideMat = new THREE.MeshNormalMaterial();

    let camTransitionActive = false;

    // Pacing helpers for software WebGL vs GPU
    let frameId = 0;
    let renderBusy = false;
    let renderDirty = false;
    let disposed = false;
    let lastTickMs = performance.now();
    let localAnimClock = animationTimeRef.current;

    function afterDraw(cb: () => void) {
      const gl = renderer.getContext() as WebGL2RenderingContext;
      const sync = gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0);
      gl.flush();
      const poll = () => {
        if (disposed) return;
        const state = sync && gl.getSyncParameter(sync, gl.SYNC_STATUS);
        if (state === gl.UNSIGNALED) {
          frameId = window.setTimeout(poll, 5);
        } else {
          if (sync) gl.deleteSync(sync);
          frameId = window.setTimeout(cb, 80);
        }
      };
      frameId = window.setTimeout(poll, 5);
    }

    function applyAnimationOffsets(timeSec: number) {
      const offsets = evaluateAnimationAtTime(activeClipRef.current, timeSec);
      for (const ent of entitiesRef.current) {
        const rec = entityObjects.get(ent.id);
        if (!rec) continue;
        if (isDraggingGizmo && transformControls.object === rec.group) continue;

        const off = offsets[ent.id];
        rec.group.position.set(
          ent.transform.translation.x + (off?.translationDelta.x ?? 0),
          ent.transform.translation.y + (off?.translationDelta.y ?? 0),
          ent.transform.translation.z + (off?.translationDelta.z ?? 0),
        );
        rec.group.rotation.set(
          THREE.MathUtils.degToRad(ent.transform.rotation.x),
          THREE.MathUtils.degToRad(ent.transform.rotation.y + (off?.rotationYDelta ?? 0)),
          THREE.MathUtils.degToRad(ent.transform.rotation.z),
        );
        rec.group.scale.set(ent.transform.scale.x, ent.transform.scale.y, ent.transform.scale.z);

        if (off?.emissiveIntensityOverride !== undefined) {
          rec.group.traverse((child) => {
            if ((child as THREE.Mesh).isMesh) {
              const m = (child as THREE.Mesh).material as THREE.MeshStandardMaterial;
              if (m && m.userData?.role === 'emissive') {
                m.emissiveIntensity = off.emissiveIntensityOverride!;
              }
            }
          });
        }
      }
      const selId = selectedIdRef.current;
      if (selId && entityObjects.has(selId)) {
        const g = entityObjects.get(selId)!.group;
        g.updateWorldMatrix(true, false);
        g.getWorldPosition(_worldPos);
        selectionRing.position.set(_worldPos.x, 0.025, _worldPos.z);
      }
    }

    function renderFrame() {
      if (disposed) return;
      const now = performance.now();
      const dt = Math.min(0.1, (now - lastTickMs) / 1000);
      lastTickMs = now;

      if (camTransitionActive) {
        const k = 1 - Math.exp(-8 * Math.max(dt, 0.016));
        camera.position.lerp(_targetCamPos, k);
        controls.target.lerp(_targetLookAt, k);
        if (
          camera.position.distanceTo(_targetCamPos) < 0.04 &&
          controls.target.distanceTo(_targetLookAt) < 0.04
        ) {
          camera.position.copy(_targetCamPos);
          controls.target.copy(_targetLookAt);
          camTransitionActive = false;
        }
      }

      if (isPlayingRef.current) {
        const clip = activeClipRef.current;
        if (clip && clip.duration > 0) {
          localAnimClock = (localAnimClock + dt) % clip.duration;
          applyAnimationOffsets(localAnimClock);
        }
      }

      controls.update();
      renderer.render(scene, camera);
    }

    function requestRender() {
      if (disposed || isPlayingRef.current) return;
      if (renderBusy) {
        renderDirty = true;
        return;
      }
      renderBusy = true;
      frameId = requestAnimationFrame(() => {
        if (disposed) return;
        renderDirty = false;
        renderFrame();
        const done = () => {
          renderBusy = false;
          if (camTransitionActive || renderDirty) {
            requestRender();
          }
        };
        if (isSoftwareGl) afterDraw(done);
        else done();
      });
    }

    let animLoopRunning = false;
    function animTick() {
      if (disposed || !isPlayingRef.current) {
        animLoopRunning = false;
        return;
      }
      renderFrame();
      if (isSoftwareGl) afterDraw(animTick);
      else frameId = requestAnimationFrame(animTick);
    }

    function startAnimLoopIfNeeded() {
      if (isPlayingRef.current && !animLoopRunning) {
        animLoopRunning = true;
        lastTickMs = performance.now();
        localAnimClock = animationTimeRef.current;
        animTick();
      } else if (!isPlayingRef.current) {
        localAnimClock = animationTimeRef.current;
        applyAnimationOffsets(animationTimeRef.current);
        requestRender();
      }
    }

    function syncAll() {
      const currentEntities = entitiesRef.current;
      const settings = renderSettingsRef.current;

      // 1. Apply RenderSettings live
      const toneMapLookup: Record<RenderSettings['toneMapping'], THREE.ToneMapping> = {
        ACESFilmic: THREE.ACESFilmicToneMapping,
        Reinhard: THREE.ReinhardToneMapping,
        Cineon: THREE.CineonToneMapping,
        Linear: THREE.LinearToneMapping,
      };
      renderer.toneMapping = toneMapLookup[settings.toneMapping];
      renderer.toneMappingExposure = settings.exposure;
      renderer.shadowMap.enabled = !isSoftwareGl && settings.shadowsEnabled;
      keyLight.castShadow = !isSoftwareGl && settings.shadowsEnabled;
      hemiLight.intensity = settings.ambientIntensity;
      gridHelper.visible = settings.showGrid;
      axesHelper.visible = settings.showGrid;

      if (settings.fogEnabled) {
        scene.fog = new THREE.FogExp2(settings.fogColor, settings.fogDensity);
        scene.background = new THREE.Color(settings.fogColor);
      } else {
        scene.fog = null;
        scene.background = new THREE.Color('#191e28');
      }

      scene.overrideMaterial = settings.shadingMode === 'normals' ? normalOverrideMat : null;

      // 2. Sync 3D ECS entities
      const validIds = new Set<string>();
      for (const ent of currentEntities) {
        if (ent.kind === 'WorldRoot' || ent.kind === 'Sprite2d') continue;
        validIds.add(ent.id);

        const prefabKey = ent.meshPrefab ?? 'none';
        let rec = entityObjects.get(ent.id);
        if (!rec || rec.prefab !== prefabKey || rec.kind !== ent.kind) {
          if (rec) {
            scene.remove(rec.group);
          }
          const grp = buildEntityObject3D(ent);
          scene.add(grp);
          rec = { group: grp, prefab: prefabKey, kind: ent.kind };
          entityObjects.set(ent.id, rec);
        }

        const isGizmoEnt = ent.kind === 'Camera3d' || ent.kind === 'DirectionalLight';
        rec.group.visible = ent.visible && (!isGizmoEnt || settings.showGizmos);

        // Update materials & wireframe shading
        if (ent.material) {
          rec.group.traverse((child) => {
            if ((child as THREE.Mesh).isMesh) {
              const mesh = child as THREE.Mesh;
              if (mesh.userData.isHelper) return;
              const mat = mesh.material as THREE.MeshStandardMaterial;
              if (!mat) return;
              mat.wireframe = settings.shadingMode === 'wireframe';
              if (mat.userData?.role === 'primary') {
                mat.color.set(ent.material!.baseColor);
                mat.roughness = settings.shadingMode === 'unlit' ? 1 : ent.material!.roughness;
                mat.metalness = settings.shadingMode === 'unlit' ? 0 : ent.material!.metalness;
                mat.emissive.set(settings.shadingMode === 'unlit' ? ent.material!.baseColor : '#000000');
                mat.emissiveIntensity = settings.shadingMode === 'unlit' ? 0.55 : 0;
              } else if (mat.userData?.role === 'emissive') {
                mat.color.set(ent.material!.emissiveColor);
                mat.emissive.set(ent.material!.emissiveColor);
                const bloomBoost = settings.bloomEnabled ? 1 + settings.bloomIntensity * 0.65 : 0.7;
                mat.emissiveIntensity = ent.material!.emissiveIntensity * bloomBoost;
              }
            }
          });
        }
      }

      // Remove deleted entities
      for (const [id, rec] of entityObjects.entries()) {
        if (!validIds.has(id)) {
          if (transformControls.object === rec.group) {
            transformControls.detach();
          }
          rec.group.parent?.remove(rec.group);
          entityObjects.delete(id);
        }
      }

      // Mirror real Bevy ChildOf / Children hierarchy in Three.js so children inherit parent transforms!
      for (const ent of currentEntities) {
        const rec = entityObjects.get(ent.id);
        if (!rec) continue;
        const parentRec = ent.parentId ? entityObjects.get(ent.parentId) : undefined;
        const desiredParent: THREE.Object3D = parentRec ? parentRec.group : scene;
        if (rec.group.parent !== desiredParent) {
          desiredParent.add(rec.group);
        }
      }

      // Rebuild interactables list (only top-level groups under scene since raycaster recurses)
      interactables.length = 0;
      for (const rec of entityObjects.values()) {
        if (rec.group.visible && rec.group.parent === scene) {
          interactables.push(rec.group);
        }
      }

      // Apply local transforms + animation offsets
      applyAnimationOffsets(isPlayingRef.current ? localAnimClock : animationTimeRef.current);

      // Attach TransformControls gizmo to selected 3D entity
      const selId = selectedIdRef.current;
      const selRec = selId ? entityObjects.get(selId) : undefined;
      if (selRec && settings.showGizmos && gizmoModeRef.current !== 'select') {
        transformControls.setMode(gizmoModeRef.current);
        transformControls.setSpace(gizmoSpaceRef.current);
        transformControls.attach(selRec.group);
        gizmoHelper.visible = true;
      } else {
        transformControls.detach();
        gizmoHelper.visible = false;
      }

      if (selRec && selRec.group.visible) {
        selRec.group.updateWorldMatrix(true, false);
        selRec.group.getWorldPosition(_worldPos);
        selectionRing.visible = true;
        selectionRing.position.set(_worldPos.x, 0.025, _worldPos.z);
      } else {
        selectionRing.visible = false;
      }

      requestRender();
    }

    function applyCameraPreset(preset: CameraPreset) {
      const selId = selectedIdRef.current;
      const selRec = selId ? entityObjects.get(selId) : undefined;
      if (selRec) {
        selRec.group.updateWorldMatrix(true, false);
        selRec.group.getWorldPosition(_worldPos);
      } else {
        _worldPos.set(0, 0.9, 0);
      }
      const focus = _worldPos;

      if (preset === 'perspectiva') {
        _targetCamPos.set(6.4, 4.2, 6.8);
        _targetLookAt.set(0, 0.9, 0);
      } else if (preset === 'topo') {
        _targetCamPos.set(0.01, 11.5, 0.01);
        _targetLookAt.set(0, 0, 0);
      } else if (preset === 'frente') {
        _targetCamPos.set(0, 2.4, 9.2);
        _targetLookAt.set(0, 1.0, 0);
      } else {
        _targetCamPos.set(focus.x + 3.4, focus.y + 2.2, focus.z + 3.6);
        _targetLookAt.set(focus.x, focus.y + 0.5, focus.z);
      }

      if (isSoftwareGl) {
        camera.position.copy(_targetCamPos);
        controls.target.copy(_targetLookAt);
        controls.update();
        requestRender();
      } else {
        camTransitionActive = true;
        requestRender();
      }
    }

    // Cancel scripted camera transition when user interacts
    controls.addEventListener('start', () => {
      camTransitionActive = false;
    });
    controls.addEventListener('change', () => {
      requestRender();
    });

    // Click-to-select raycasting
    let pointerDownPos = { x: 0, y: 0 };
    const onPointerDown = (e: PointerEvent) => {
      pointerDownPos = { x: e.clientX, y: e.clientY };
    };
    const onPointerUp = (e: PointerEvent) => {
      if (isDraggingGizmo) return;
      const dist = Math.hypot(e.clientX - pointerDownPos.x, e.clientY - pointerDownPos.y);
      if (dist > 6) return;
      const rect = renderer.domElement.getBoundingClientRect();
      _ndc.x = ((e.clientX - rect.left) / rect.width) * 2 - 1;
      _ndc.y = -((e.clientY - rect.top) / rect.height) * 2 + 1;
      _raycaster.setFromCamera(_ndc, camera);
      const hits = _raycaster.intersectObjects(interactables, true);
      if (hits.length > 0) {
        let obj: THREE.Object3D | null = hits[0].object;
        while (obj && !obj.userData.entityId) {
          obj = obj.parent;
        }
        if (obj?.userData.entityId) {
          onSelectRef.current(obj.userData.entityId);
        }
      }
    };

    renderer.domElement.addEventListener('pointerdown', onPointerDown);
    renderer.domElement.addEventListener('pointerup', onPointerUp);

    const onContextLost = (e: Event) => {
      e.preventDefault();
      setWebglError(true);
    };
    renderer.domElement.addEventListener('webglcontextlost', onContextLost);

    // ResizeObserver for docked panel resizing
    const resizeObserver = new ResizeObserver(() => {
      if (!container || disposed) return;
      const w = Math.max(100, container.clientWidth);
      const h = Math.max(100, container.clientHeight);
      camera.aspect = w / h;
      camera.updateProjectionMatrix();
      renderer.setSize(w, h, false);
      requestRender();
    });
    resizeObserver.observe(container);

    // Keyboard shortcuts W/E/R like Godot/Blender when focus is not in an input
    const onKeyDown = (e: KeyboardEvent) => {
      const tag = (e.target as HTMLElement)?.tagName;
      if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return;
      if (e.key === 'q' || e.key === 'Q') setGizmoMode('select');
      if (e.key === 'w' || e.key === 'W') setGizmoMode('translate');
      if (e.key === 'e' || e.key === 'E') setGizmoMode('rotate');
      if (e.key === 'r' || e.key === 'R') setGizmoMode('scale');
      if (e.key === 'f' || e.key === 'F') {
        setCameraPreset('focar');
        applyCameraPreset('focar');
      }
    };
    window.addEventListener('keydown', onKeyDown);

    sceneApiRef.current = {
      syncAll,
      applyCameraPreset,
      requestRender,
      startAnimLoopIfNeeded,
    };

    syncAll();
    if (!isSoftwareGl) {
      renderer.compile(scene, camera);
    }
    requestRender();

    return () => {
      disposed = true;
      cancelAnimationFrame(frameId);
      clearTimeout(frameId);
      resizeObserver.disconnect();
      window.removeEventListener('keydown', onKeyDown);
      renderer.domElement.removeEventListener('pointerdown', onPointerDown);
      renderer.domElement.removeEventListener('pointerup', onPointerUp);
      renderer.domElement.removeEventListener('webglcontextlost', onContextLost);
      transformControls.dispose();
      controls.dispose();
      envRT.dispose();
      padTexture.dispose();
      normalOverrideMat.dispose();
      renderer.dispose();
      sceneApiRef.current = null;
    };
  }, []);

  // Re-sync Three.js scene whenever React state changes (no WebGL teardown!)
  useEffect(() => {
    sceneApiRef.current?.syncAll();
  }, [entities, selectedEntityId, renderSettings, gizmoMode, gizmoSpace, activeClip, animationTime]);

  useEffect(() => {
    sceneApiRef.current?.startAnimLoopIfNeeded();
  }, [isPlaying, activeClip, animationTime]);

  const handlePresetClick = (preset: CameraPreset) => {
    setCameraPreset(preset);
    sceneApiRef.current?.applyCameraPreset(preset);
  };

  const selectedEntity = entities.find((e) => e.id === selectedEntityId);

  return (
    <div
      className="relative w-full h-full bg-[#1a202b] overflow-hidden select-none"
      data-testid="viewport-3d"
      data-playing={isPlaying ? 'true' : 'false'}
      data-shading={renderSettings.shadingMode}
    >
      {/* Dedicated isolated WebGL canvas container */}
      <div ref={mountRef} className="w-full h-full" />

      {webglError && (
        <div className="absolute inset-0 flex flex-col items-center justify-center bg-[#1b1f27] p-6 text-center">
          <Box className="w-10 h-10 text-[#478cbf] mb-3" />
          <p className="text-sm font-semibold text-[#e2e7f0]">
            Contexto WebGL indisponível neste navegador
          </p>
          <p className="text-xs text-[#929eb3] mt-1 max-w-sm">
            Os controles de cena, inspetor ECS e modo 2D continuam totalmente operacionais.
          </p>
        </div>
      )}

      {/* Godot-style top viewport toolbar (solid dark fill, no backdrop-filter over WebGL) */}
      <div className="absolute top-2.5 left-2.5 right-2.5 flex items-center justify-between gap-2 pointer-events-none z-10">
        {/* Left: Transform tools */}
        <div className="flex items-center gap-1 bg-[#1e232d]/95 border border-[#323a49] rounded px-1.5 py-1 pointer-events-auto">
          {(
            [
              { id: 'select', label: 'Selecionar (Q)', icon: MousePointer2 },
              { id: 'translate', label: 'Mover (W)', icon: Move },
              { id: 'rotate', label: 'Rotacionar (E)', icon: RotateCw },
              { id: 'scale', label: 'Escalar (R)', icon: Scale },
            ] as const
          ).map((tool) => {
            const Icon = tool.icon;
            const active = gizmoMode === tool.id;
            return (
              <button
                key={tool.id}
                type="button"
                onClick={() => setGizmoMode(tool.id)}
                title={tool.label}
                aria-label={tool.label}
                className={`p-1.5 rounded text-xs transition-colors ${
                  active
                    ? 'bg-[#478cbf] text-white'
                    : 'text-[#b7c1d3] hover:bg-[#2c3342] hover:text-white'
                }`}
              >
                <Icon className="w-3.5 h-3.5" />
              </button>
            );
          })}

          <div className="w-px h-4 bg-[#323a49] mx-0.5" />

          <button
            type="button"
            onClick={() => setGizmoSpace((s) => (s === 'world' ? 'local' : 'world'))}
            className="px-2 py-1 text-[11px] font-medium text-[#c8d1e0] hover:bg-[#2c3342] rounded whitespace-nowrap shrink-0"
            title="Alternar espaço de coordenadas"
          >
            {gizmoSpace === 'world' ? 'Mundo' : 'Local'}
          </button>

          {!compact && (
            <>
              <div className="w-px h-4 bg-[#323a49] mx-0.5" />
              <button
                type="button"
                onClick={onToggleGrid}
                aria-label="Alternar grade 3D"
                title="Grade 3D"
                className={`p-1.5 rounded transition-colors ${
                  renderSettings.showGrid
                    ? 'bg-[#2c3547] text-[#8bc2f0]'
                    : 'text-[#8792a6] hover:bg-[#2c3342]'
                }`}
              >
                <Grid3X3 className="w-3.5 h-3.5" />
              </button>
              <button
                type="button"
                onClick={onToggleGizmos}
                aria-label="Alternar gizmos de câmera e luz"
                title="Gizmos de Câmera e Luz"
                className={`p-1.5 rounded transition-colors ${
                  renderSettings.showGizmos
                    ? 'bg-[#2c3547] text-[#8bc2f0]'
                    : 'text-[#8792a6] hover:bg-[#2c3342]'
                }`}
              >
                <Eye className="w-3.5 h-3.5" />
              </button>
            </>
          )}
        </div>

        {/* Right: Camera & Shading selectors */}
        <div className="flex items-center gap-1.5 pointer-events-auto">
          {!compact && (
            <div className="flex items-center gap-0.5 bg-[#1e232d]/95 border border-[#323a49] rounded p-0.5">
              {(
                [
                  { id: 'perspectiva', label: 'Perspectiva' },
                  { id: 'topo', label: 'Topo' },
                  { id: 'frente', label: 'Frente' },
                ] as const
              ).map((preset) => (
                <button
                  key={preset.id}
                  type="button"
                  onClick={() => handlePresetClick(preset.id)}
                  className={`px-2 py-1 text-[11px] rounded transition-colors whitespace-nowrap shrink-0 ${
                    cameraPreset === preset.id
                      ? 'bg-[#313b4d] text-white font-medium'
                      : 'text-[#9aa7bd] hover:text-white'
                  }`}
                >
                  {preset.label}
                </button>
              ))}
              <button
                type="button"
                onClick={() => handlePresetClick('focar')}
                title="Focar entidade selecionada (F)"
                aria-label="Focar entidade selecionada"
                className="p-1 text-[#9aa7bd] hover:text-white rounded"
              >
                <Crosshair className="w-3.5 h-3.5" />
              </button>
            </div>
          )}

          <div className="flex items-center gap-0.5 bg-[#1e232d]/95 border border-[#323a49] rounded p-0.5">
            {(
              [
                { id: 'pbr', label: 'PBR' },
                { id: 'wireframe', label: 'Wireframe' },
                { id: 'normals', label: 'Normais' },
              ] as const
            ).map((mode) => (
              <button
                key={mode.id}
                type="button"
                onClick={() => onChangeShading(mode.id)}
                className={`px-2 py-1 text-[11px] rounded transition-colors whitespace-nowrap shrink-0 ${
                  renderSettings.shadingMode === mode.id
                    ? 'bg-[#478cbf] text-white font-medium'
                    : 'text-[#9aa7bd] hover:text-white'
                }`}
              >
                {mode.label}
              </button>
            ))}
          </div>
        </div>
      </div>

      {/* Subtle bottom-left Godot-style viewport coordinates readout (clean unboxed text) */}
      {showViewportReadout && (
        <div className="absolute bottom-2.5 left-3 flex items-center gap-2 text-[11px] font-mono tabular-nums text-[#9aa7bd] pointer-events-none bg-[#1b1f27]/85 px-2 py-1 rounded border border-[#2d3544]">
          <span>{selectedEntity ? selectedEntity.name : 'Nenhuma seleção'}</span>
          <span aria-hidden="true">·</span>
          <span>{renderSettings.toneMapping}</span>
          <span aria-hidden="true">·</span>
          <span>Exp {renderSettings.exposure.toFixed(2)}</span>
          <span aria-hidden="true">·</span>
          <span>{renderSettings.wgpuBackend}</span>
        </div>
      )}
    </div>
  );
};
