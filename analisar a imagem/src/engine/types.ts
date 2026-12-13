export interface Vec3 {
  x: number;
  y: number;
  z: number;
}

export interface EntityTransform {
  translation: Vec3;
  rotation: Vec3; // Euler degrees (local to parent)
  scale: Vec3;
}

export interface EntityMaterial {
  baseColor: string;
  roughness: number;
  metalness: number;
  emissiveColor: string;
  emissiveIntensity: number;
}

export type EntityKind =
  | 'WorldRoot'
  | 'Camera3d'
  | 'DirectionalLight'
  | 'Mesh3d'
  | 'Sprite2d'
  | 'AnimationPlayer';

export type MeshPrefabKind =
  | 'monolith'
  | 'drone'
  | 'rover'
  | 'pines'
  | 'crate'
  | 'crystal'
  | 'none';

export interface BevyComponent {
  id: string;
  name: string;
  modulePath: string;
  fields: Record<string, string | number | boolean>;
}

export interface SceneEntity {
  id: string;
  bevyId: string;
  name: string;
  parentId: string | null;
  kind: EntityKind;
  meshPrefab?: MeshPrefabKind;
  spriteAssetId?: string;
  visible: boolean;
  locked?: boolean;
  transform: EntityTransform;
  material?: EntityMaterial;
  components: BevyComponent[];
}

export type ToneMappingMode = 'ACESFilmic' | 'Reinhard' | 'Cineon' | 'Linear';
export type ShadingMode = 'pbr' | 'wireframe' | 'normals' | 'unlit';
export type WgpuBackend = 'Vulkan' | 'DX12' | 'Metal' | 'WebGPU';
export type PresentMode = 'AutoVsync' | 'Mailbox' | 'Fifo' | 'Immediate';

export interface RenderSettings {
  toneMapping: ToneMappingMode;
  exposure: number;
  shadingMode: ShadingMode;
  shadowsEnabled: boolean;
  shadowMapSize: 512 | 1024 | 2048;
  msaa: 1 | 2 | 4 | 8;
  bloomEnabled: boolean;
  bloomIntensity: number;
  fogEnabled: boolean;
  fogDensity: number;
  fogColor: string;
  ambientIntensity: number;
  showGrid: boolean;
  showGizmos: boolean;
  wgpuBackend: WgpuBackend;
  presentMode: PresentMode;
}

export interface AnimationKeyframe {
  time: number;
  value: number;
}

export type AnimPropertyPath =
  | 'translation.x'
  | 'translation.y'
  | 'translation.z'
  | 'rotation.y'
  | 'emissiveIntensity';

export interface AnimationTrack {
  id: string;
  entityId: string;
  entityName: string;
  property: AnimPropertyPath;
  keyframes: AnimationKeyframe[];
}

export interface AnimationClip {
  id: string;
  name: string;
  duration: number;
  loop: boolean;
  tracks: AnimationTrack[];
}

export interface AnimatedEntityOffsets {
  translationDelta: Vec3;
  rotationYDelta: number;
  emissiveIntensityOverride?: number;
}

export type McpTransport = 'stdio' | 'sse' | 'streamable-http';

export interface McpAgent {
  id: string;
  name: string;
  role: string;
  transport: McpTransport;
  endpoint: string;
  enabled: boolean;
  permissions: string[];
  lastCallAt?: string;
}

export type McpToolName =
  | 'vorbe.scene.set_transform'
  | 'vorbe.scene.spawn_entity'
  | 'vorbe.scene.reparent_entity'
  | 'vorbe.render.configure'
  | 'vorbe.animation.select';

export interface McpToolLogEntry {
  id: string;
  timestamp: string;
  agentId: string;
  agentName: string;
  tool: McpToolName;
  summary: string;
  status: 'ok' | 'error';
}

export type AssetKind =
  | 'folder'
  | 'rust_script'
  | 'sprite'
  | 'scene'
  | 'model3d'
  | 'material'
  | 'audio'
  | 'config';

export interface ProjectAsset {
  id: string;
  name: string;
  path: string;
  parentPath: string;
  kind: AssetKind;
  sizeLabel?: string;
  thumbnailUrl?: string;
  dimensions?: string;
  filterMode?: 'Nearest' | 'Linear';
  description: string;
  bevySymbols?: string[];
  meshPrefab?: MeshPrefabKind;
}

export type WorkspaceTab = '3d' | '2d' | 'render';
export type BottomDockTab = 'arquivos' | 'animacoes' | 'mcp';
export type GizmoMode = 'select' | 'translate' | 'rotate' | 'scale';
export type GizmoSpace = 'local' | 'world';
export type CameraPreset = 'perspectiva' | 'topo' | 'frente' | 'focar';

export type ExternalCodeEditor = 'VS Code' | 'Zed' | 'Neovim' | 'Helix' | 'RustRover';
export type AccentPreset = 'godot-blue' | 'rust-copper' | 'emerald';
export type UiDensity = 'compacto' | 'padrao' | 'confortavel';

export interface EditorSettings {
  accentPreset: AccentPreset;
  uiDensity: UiDensity;
  externalEditor: ExternalCodeEditor;
  translateSnap: number;
  showViewportReadout: boolean;
  autosaveLocal: boolean;
}

export type BottomDockMode = 'docked' | 'floating';

export interface FloatingRect {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface PanelLayoutSizes {
  leftWidth: number;
  rightWidth: number;
  bottomHeight: number;
  filesSplitPercent: number;
  bottomMode: BottomDockMode;
  floatingRect: FloatingRect;
}

export interface VorbeProjectState {
  projectName: string;
  bevyVersion: string;
  sceneName: string;
  activeWorkspace: WorkspaceTab;
  selectedEntityId: string | null;
  selectedAssetId: string | null;
  entities: SceneEntity[];
  renderSettings: RenderSettings;
  animations: AnimationClip[];
  activeClipId: string;
  mcpAgents: McpAgent[];
  mcpLogs: McpToolLogEntry[];
  assets: ProjectAsset[];
  editorSettings: EditorSettings;
  layout: PanelLayoutSizes;
}
