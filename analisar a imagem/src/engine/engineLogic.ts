import {
  AnimatedEntityOffsets,
  AnimationClip,
  BevyComponent,
  EntityMaterial,
  EntityTransform,
  McpAgent,
  McpToolName,
  MeshPrefabKind,
  RenderSettings,
  SceneEntity,
  Vec3,
  VorbeProjectState,
} from './types';

export const STORAGE_KEY = 'vorbe_engine_project_v2';

export function formatTimeShort(date: Date = new Date()): string {
  const hh = String(date.getHours()).padStart(2, '0');
  const mm = String(date.getMinutes()).padStart(2, '0');
  return `${hh}:${mm}`;
}

export function roundCoord(val: number): number {
  if (!Number.isFinite(val)) return 0;
  return Math.round(val * 100) / 100;
}

export function clampNumber(val: number, min: number, max: number): number {
  if (!Number.isFinite(val)) return min;
  return Math.min(max, Math.max(min, val));
}

/** Returns all descendant entity IDs recursively (used for cycle checks and cascading deletes). */
export function getEntityDescendants(entities: SceneEntity[], rootId: string): Set<string> {
  const result = new Set<string>();
  const queue = [rootId];
  while (queue.length > 0) {
    const current = queue.shift()!;
    for (const ent of entities) {
      if (ent.parentId === current && !result.has(ent.id)) {
        result.add(ent.id);
        queue.push(ent.id);
      }
    }
  }
  return result;
}

/** Validates that moving `entityId` under `newParentId` will not create a cycle or detach WorldRoot. */
export function canReparentEntity(
  entities: SceneEntity[],
  entityId: string,
  newParentId: string,
): boolean {
  if (entityId === 'ent-root') return false;
  if (entityId === newParentId) return false;
  const entity = entities.find((e) => e.id === entityId);
  const newParent = entities.find((e) => e.id === newParentId);
  if (!entity || !newParent) return false;
  if (entity.parentId === newParentId) return false;
  const descendants = getEntityDescendants(entities, entityId);
  return !descendants.has(newParentId);
}

/** Reparents an entity inside another entity (Bevy ChildOf / Children hierarchy). */
export function reparentEntity(
  state: VorbeProjectState,
  entityId: string,
  newParentId: string,
): VorbeProjectState {
  if (!canReparentEntity(state.entities, entityId, newParentId)) return state;
  const newParent = state.entities.find((e) => e.id === newParentId)!;

  const nextEntities = state.entities.map((ent) => {
    if (ent.id !== entityId) return ent;
    const withoutOldChildOf = ent.components.filter((c) => c.name !== 'ChildOf');
    const nextComponents =
      newParentId === 'ent-root'
        ? withoutOldChildOf
        : [
            ...withoutOldChildOf,
            {
              id: `cmp-childof-${entityId}`,
              name: 'ChildOf',
              modulePath: 'bevy::hierarchy::ChildOf',
              fields: { parent: newParent.name },
            },
          ];
    return {
      ...ent,
      parentId: newParentId,
      components: nextComponents,
    };
  });

  return {
    ...state,
    entities: nextEntities,
  };
}

export function updateEntityTransform(
  state: VorbeProjectState,
  entityId: string,
  partial: Partial<EntityTransform>,
): VorbeProjectState {
  const target = state.entities.find((e) => e.id === entityId);
  if (!target) return state;

  const sanitizeVec = (v: Vec3, minVal: number, maxVal: number): Vec3 => ({
    x: roundCoord(clampNumber(v.x, minVal, maxVal)),
    y: roundCoord(clampNumber(v.y, minVal, maxVal)),
    z: roundCoord(clampNumber(v.z, minVal, maxVal)),
  });

  const nextTransform: EntityTransform = {
    translation: partial.translation
      ? sanitizeVec(partial.translation, -500, 500)
      : target.transform.translation,
    rotation: partial.rotation
      ? sanitizeVec(partial.rotation, -360, 360)
      : target.transform.rotation,
    scale: partial.scale
      ? sanitizeVec(partial.scale, 0.05, 25)
      : target.transform.scale,
  };

  return {
    ...state,
    entities: state.entities.map((ent) =>
      ent.id === entityId ? { ...ent, transform: nextTransform } : ent,
    ),
  };
}

export function updateEntityMaterial(
  state: VorbeProjectState,
  entityId: string,
  partial: Partial<EntityMaterial>,
): VorbeProjectState {
  const target = state.entities.find((e) => e.id === entityId);
  if (!target || !target.material) return state;

  const nextMat: EntityMaterial = {
    ...target.material,
    ...partial,
    roughness: clampNumber(partial.roughness ?? target.material.roughness, 0.02, 1),
    metalness: clampNumber(partial.metalness ?? target.material.metalness, 0, 1),
    emissiveIntensity: clampNumber(
      partial.emissiveIntensity ?? target.material.emissiveIntensity,
      0,
      4,
    ),
  };

  return {
    ...state,
    entities: state.entities.map((ent) =>
      ent.id === entityId ? { ...ent, material: nextMat } : ent,
    ),
  };
}

export function addBevyComponent(
  state: VorbeProjectState,
  entityId: string,
  component: Omit<BevyComponent, 'id'>,
): VorbeProjectState {
  const target = state.entities.find((e) => e.id === entityId);
  if (!target) return state;

  const newComp: BevyComponent = {
    ...component,
    id: `cmp-${Date.now()}-${Math.floor(Math.random() * 1000)}`,
  };

  return {
    ...state,
    entities: state.entities.map((ent) =>
      ent.id === entityId ? { ...ent, components: [...ent.components, newComp] } : ent,
    ),
  };
}

export function removeBevyComponent(
  state: VorbeProjectState,
  entityId: string,
  componentId: string,
): VorbeProjectState {
  return {
    ...state,
    entities: state.entities.map((ent) =>
      ent.id === entityId
        ? { ...ent, components: ent.components.filter((c) => c.id !== componentId) }
        : ent,
    ),
  };
}

export function spawnEntity(
  state: VorbeProjectState,
  options: {
    name: string;
    kind: SceneEntity['kind'];
    parentId?: string;
    meshPrefab?: MeshPrefabKind;
    spriteAssetId?: string;
    translation?: Vec3;
    baseColor?: string;
  },
): VorbeProjectState {
  const nextNum = 50 + state.entities.length;
  const id = `ent-${Date.now()}-${nextNum}`;
  const is2d = options.kind === 'Sprite2d';
  const parentId =
    options.parentId && state.entities.some((e) => e.id === options.parentId)
      ? options.parentId
      : 'ent-root';
  const parent = state.entities.find((e) => e.id === parentId);

  const components: BevyComponent[] = is2d
    ? [
        {
          id: `cmp-${id}-spr`,
          name: 'Sprite',
          modulePath: 'bevy::sprite::Sprite',
          fields: { filter: 'Nearest', anchor: 'Center' },
        },
      ]
    : [
        {
          id: `cmp-${id}-mesh`,
          name: 'Mesh3d',
          modulePath: 'bevy::render::mesh::Mesh3d',
          fields: { prefab: options.meshPrefab ?? 'crate' },
        },
      ];

  if (parentId !== 'ent-root' && parent) {
    components.push({
      id: `cmp-childof-${id}`,
      name: 'ChildOf',
      modulePath: 'bevy::hierarchy::ChildOf',
      fields: { parent: parent.name },
    });
  }

  const defaultLocalPos =
    parentId !== 'ent-root'
      ? { x: 0.9, y: 0.25, z: 0 }
      : is2d
        ? { x: 0, y: 0, z: 2 }
        : { x: 1.6, y: 0, z: -1.8 };

  const newEntity: SceneEntity = {
    id,
    bevyId: `Entity(${nextNum}v0)`,
    name: options.name,
    parentId,
    kind: options.kind,
    meshPrefab: options.meshPrefab ?? (options.kind === 'Mesh3d' ? 'crate' : 'none'),
    spriteAssetId: options.spriteAssetId,
    visible: true,
    transform: {
      translation: options.translation ?? defaultLocalPos,
      rotation: { x: 0, y: 0, z: 0 },
      scale: parentId !== 'ent-root' ? { x: 0.65, y: 0.65, z: 0.65 } : { x: 1, y: 1, z: 1 },
    },
    material:
      options.kind === 'Mesh3d'
        ? {
            baseColor: options.baseColor ?? '#c96f40',
            roughness: 0.44,
            metalness: 0.58,
            emissiveColor: '#478cbf',
            emissiveIntensity: 0.45,
          }
        : undefined,
    components,
  };

  return {
    ...state,
    selectedEntityId: id,
    entities: [...state.entities, newEntity],
  };
}

/** Deletes an entity and all of its nested children recursively. */
export function deleteEntity(state: VorbeProjectState, entityId: string): VorbeProjectState {
  if (entityId === 'ent-root') return state;
  const target = state.entities.find((e) => e.id === entityId);
  if (!target) return state;

  const toDelete = getEntityDescendants(state.entities, entityId);
  toDelete.add(entityId);

  const remaining = state.entities.filter((e) => !toDelete.has(e.id));
  const nextSelected =
    state.selectedEntityId && toDelete.has(state.selectedEntityId)
      ? (remaining.find((e) => e.kind === 'Mesh3d')?.id ?? remaining[0]?.id ?? null)
      : state.selectedEntityId;

  return {
    ...state,
    selectedEntityId: nextSelected,
    entities: remaining,
  };
}

export function updateRenderSettings(
  state: VorbeProjectState,
  partial: Partial<RenderSettings>,
): VorbeProjectState {
  const nextRender: RenderSettings = {
    ...state.renderSettings,
    ...partial,
    exposure: clampNumber(partial.exposure ?? state.renderSettings.exposure, 0.35, 2.4),
    bloomIntensity: clampNumber(
      partial.bloomIntensity ?? state.renderSettings.bloomIntensity,
      0,
      2,
    ),
    fogDensity: clampNumber(partial.fogDensity ?? state.renderSettings.fogDensity, 0, 0.12),
    ambientIntensity: clampNumber(
      partial.ambientIntensity ?? state.renderSettings.ambientIntensity,
      0.1,
      2,
    ),
  };

  return {
    ...state,
    renderSettings: nextRender,
  };
}

export function evaluateAnimationAtTime(
  clip: AnimationClip | undefined,
  timeSec: number,
): Record<string, AnimatedEntityOffsets> {
  const result: Record<string, AnimatedEntityOffsets> = {};
  if (!clip || clip.duration <= 0) return result;

  const t = clip.loop
    ? ((timeSec % clip.duration) + clip.duration) % clip.duration
    : clampNumber(timeSec, 0, clip.duration);

  for (const track of clip.tracks) {
    if (track.keyframes.length === 0) continue;
    const sorted = [...track.keyframes].sort((a, b) => a.time - b.time);

    let interpolated = sorted[0].value;
    if (t >= sorted[sorted.length - 1].time) {
      interpolated = sorted[sorted.length - 1].value;
    } else {
      for (let i = 0; i < sorted.length - 1; i++) {
        const k0 = sorted[i];
        const k1 = sorted[i + 1];
        if (t >= k0.time && t <= k1.time) {
          const span = Math.max(0.0001, k1.time - k0.time);
          const rawAlpha = (t - k0.time) / span;
          const smooth = rawAlpha * rawAlpha * (3 - 2 * rawAlpha);
          interpolated = k0.value + (k1.value - k0.value) * smooth;
          break;
        }
      }
    }

    if (!result[track.entityId]) {
      result[track.entityId] = {
        translationDelta: { x: 0, y: 0, z: 0 },
        rotationYDelta: 0,
      };
    }

    const entry = result[track.entityId];
    switch (track.property) {
      case 'translation.x':
        entry.translationDelta.x = interpolated;
        break;
      case 'translation.y':
        entry.translationDelta.y = interpolated;
        break;
      case 'translation.z':
        entry.translationDelta.z = interpolated;
        break;
      case 'rotation.y':
        entry.rotationYDelta = interpolated;
        break;
      case 'emissiveIntensity':
        entry.emissiveIntensityOverride = interpolated;
        break;
    }
  }

  return result;
}

export function executeMcpToolCall(
  state: VorbeProjectState,
  agentId: string,
  tool: McpToolName,
  params?: {
    entityId?: string;
    newParentId?: string;
    translation?: Vec3;
    spawnName?: string;
    prefab?: MeshPrefabKind;
    renderPatch?: Partial<RenderSettings>;
    clipId?: string;
  },
): VorbeProjectState {
  const agent = state.mcpAgents.find((a) => a.id === agentId);
  if (!agent) return state;

  let nextState = state;
  let logSummary = '';

  if (tool === 'vorbe.scene.set_transform') {
    const targetId =
      params?.entityId ??
      state.selectedEntityId ??
      state.entities.find((e) => e.kind === 'Mesh3d')?.id;
    const target = state.entities.find((e) => e.id === targetId);
    if (target) {
      const nextPos = params?.translation ?? {
        x: roundCoord(target.transform.translation.x + 0.65),
        y: roundCoord(Math.max(0, target.transform.translation.y + 0.25)),
        z: roundCoord(target.transform.translation.z - 0.35),
      };
      nextState = updateEntityTransform(nextState, target.id, { translation: nextPos });
      logSummary = `${target.name} reposicionado para (${nextPos.x}, ${nextPos.y}, ${nextPos.z})`;
    }
  } else if (tool === 'vorbe.scene.spawn_entity') {
    const count = state.entities.filter((e) => e.kind === 'Mesh3d').length + 1;
    const angle = count * 1.15;
    const radius = 2.9;
    const spawnName = params?.spawnName?.trim() || `RelicCrystal_${count}`;
    nextState = spawnEntity(nextState, {
      name: spawnName,
      kind: 'Mesh3d',
      parentId: params?.newParentId,
      meshPrefab: params?.prefab ?? 'crystal',
      translation: params?.translation ?? {
        x: roundCoord(Math.cos(angle) * radius),
        y: 0,
        z: roundCoord(Math.sin(angle) * radius),
      },
      baseColor: '#478cbf',
    });
    logSummary = `Nova entidade 3D ${spawnName} instanciada via MCP`;
  } else if (tool === 'vorbe.scene.reparent_entity') {
    const targetId =
      params?.entityId ??
      state.selectedEntityId ??
      state.entities.find((e) => e.kind === 'Mesh3d' && e.id !== 'ent-monolith')?.id;
    const parentId = params?.newParentId ?? 'ent-monolith';
    const target = state.entities.find((e) => e.id === targetId);
    const parent = state.entities.find((e) => e.id === parentId);
    if (target && parent && canReparentEntity(state.entities, target.id, parent.id)) {
      nextState = reparentEntity(nextState, target.id, parent.id);
      logSummary = `${target.name} movido para dentro de ${parent.name}`;
    } else {
      logSummary = 'Nenhuma alteração de hierarquia aplicável à seleção atual';
    }
  } else if (tool === 'vorbe.render.configure') {
    const patch: Partial<RenderSettings> = params?.renderPatch ?? {
      toneMapping: state.renderSettings.toneMapping === 'ACESFilmic' ? 'Reinhard' : 'ACESFilmic',
      exposure: state.renderSettings.exposure > 1.25 ? 1.05 : 1.38,
      fogEnabled: true,
    };
    nextState = updateRenderSettings(nextState, patch);
    logSummary = `Render atualizado (${patch.toneMapping ?? nextState.renderSettings.toneMapping}, exp ${(patch.exposure ?? nextState.renderSettings.exposure).toFixed(2)})`;
  } else if (tool === 'vorbe.animation.select') {
    const nextClip =
      state.animations.find((c) => c.id === params?.clipId) ??
      state.animations[
        (state.animations.findIndex((c) => c.id === state.activeClipId) + 1) %
          state.animations.length
      ];
    if (nextClip) {
      nextState = { ...nextState, activeClipId: nextClip.id };
      logSummary = `Clipe ativo alterado para ${nextClip.name}`;
    }
  }

  const now = formatTimeShort();
  const updatedAgents: McpAgent[] = nextState.mcpAgents.map((a) =>
    a.id === agent.id ? { ...a, lastCallAt: `Hoje, ${now}` } : a,
  );

  const nextLogs = [
    {
      id: `log-${Date.now()}-${Math.floor(Math.random() * 1000)}`,
      timestamp: now,
      agentId: agent.id,
      agentName: agent.name,
      tool,
      summary: logSummary || `Ferramenta ${tool} executada`,
      status: 'ok' as const,
    },
    ...nextState.mcpLogs,
  ].slice(0, 25);

  return {
    ...nextState,
    mcpAgents: updatedAgents,
    mcpLogs: nextLogs,
  };
}

export function generateMcpConfigJson(state: VorbeProjectState): string {
  const servers: Record<string, unknown> = {};
  for (const agent of state.mcpAgents) {
    const key = agent.name
      .toLowerCase()
      .normalize('NFD')
      .replace(/[\u0300-\u036f]/g, '')
      .replace(/[^a-z0-9]+/g, '_');
    servers[key] = {
      transport: agent.transport,
      endpoint: agent.endpoint,
      enabled: agent.enabled,
      permissions: agent.permissions,
    };
  }
  return JSON.stringify(
    {
      vorbe_mcp_protocol: '2025-03-26',
      project: state.projectName,
      agents: servers,
    },
    null,
    2,
  );
}
