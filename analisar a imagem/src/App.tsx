import React, { useCallback, useEffect, useMemo, useState } from 'react';
import {
  BottomDockTab,
  EditorSettings,
  EntityMaterial,
  EntityTransform,
  McpAgent,
  McpToolName,
  MeshPrefabKind,
  PanelLayoutSizes,
  ProjectAsset,
  RenderSettings,
  VorbeProjectState,
  WorkspaceTab,
} from './engine/types';
import {
  DEFAULT_EDITOR_SETTINGS,
  DEFAULT_LAYOUT,
  createDefaultProject,
} from './engine/defaultProject';
import {
  STORAGE_KEY,
  addBevyComponent,
  clampNumber,
  deleteEntity,
  executeMcpToolCall,
  removeBevyComponent,
  reparentEntity,
  spawnEntity,
  updateEntityMaterial,
  updateEntityTransform,
  updateRenderSettings,
} from './engine/engineLogic';
import { VorbeLogoMark } from './components/VorbeIcons';
import { LeftDock } from './components/LeftDock';
import { InspectorDock } from './components/InspectorDock';
import { BottomDock } from './components/BottomDock';
import { Viewport3D } from './components/Viewport3D';
import { Viewport2D } from './components/Viewport2D';
import { RenderWorkspace } from './components/RenderWorkspace';
import { EditorSettingsModal } from './components/EditorSettingsModal';
import { Box, Layers, Pause, Play, Settings, Sliders, Square } from 'lucide-react';

function loadInitialProject(): VorbeProjectState {
  try {
    const raw = window.localStorage.getItem(STORAGE_KEY);
    if (raw) {
      const parsed = JSON.parse(raw) as VorbeProjectState;
      if (parsed && Array.isArray(parsed.entities) && parsed.renderSettings) {
        return {
          ...createDefaultProject(),
          ...parsed,
          editorSettings: { ...DEFAULT_EDITOR_SETTINGS, ...parsed.editorSettings },
          layout: {
            ...DEFAULT_LAYOUT,
            ...parsed.layout,
            floatingRect: {
              ...DEFAULT_LAYOUT.floatingRect,
              ...(parsed.layout?.floatingRect ?? {}),
            },
          },
        };
      }
    }
  } catch {
    // Fallback cleanly to default project
  }
  return createDefaultProject();
}

const ACCENT_HEX: Record<EditorSettings['accentPreset'], string> = {
  'godot-blue': '#478cbf',
  'rust-copper': '#e06c38',
  emerald: '#3ba578',
};

export default function App() {
  const [project, setProject] = useState<VorbeProjectState>(loadInitialProject);
  const [bottomTab, setBottomTab] = useState<BottomDockTab>('arquivos');
  const [bottomCollapsed, setBottomCollapsed] = useState(false);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [redockHint, setRedockHint] = useState(false);

  // Playback state for AnimationPlayer + Viewport simulation
  const [isPlaying, setIsPlaying] = useState(false);
  const [animationTime, setAnimationTime] = useState(0);
  const [playbackSpeed, setPlaybackSpeed] = useState(1);

  // Mobile drawer switcher for < 1024px responsiveness
  const [mobilePanel, setMobilePanel] = useState<'viewport' | 'cena' | 'inspetor'>('viewport');

  // Persist project & panel sizes in localStorage when autosave is enabled
  useEffect(() => {
    if (!project.editorSettings.autosaveLocal) return;
    try {
      window.localStorage.setItem(STORAGE_KEY, JSON.stringify(project));
    } catch {
      // Ignore storage quota errors
    }
  }, [project]);

  const activeClip = useMemo(
    () => project.animations.find((c) => c.id === project.activeClipId) ?? project.animations[0],
    [project.animations, project.activeClipId],
  );

  useEffect(() => {
    if (!isPlaying || !activeClip) return;
    const interval = window.setInterval(() => {
      setAnimationTime((prev) => {
        const next = prev + 0.08 * playbackSpeed;
        return activeClip.loop ? next % activeClip.duration : Math.min(next, activeClip.duration);
      });
    }, 80);
    return () => window.clearInterval(interval);
  }, [isPlaying, activeClip, playbackSpeed]);

  const selectedEntity = useMemo(
    () => project.entities.find((e) => e.id === project.selectedEntityId) ?? null,
    [project.entities, project.selectedEntityId],
  );

  const selectedAsset = useMemo(
    () => project.assets.find((a) => a.id === project.selectedAssetId) ?? null,
    [project.assets, project.selectedAssetId],
  );

  const updateLayout = useCallback((partial: Partial<PanelLayoutSizes>) => {
    setProject((prev) => ({
      ...prev,
      layout: { ...prev.layout, ...partial },
    }));
  }, []);

  // Dynamic pointer drag resizers for Left Dock, Right Dock, and Bottom Dock
  const startResizeLeft = (e: React.PointerEvent<HTMLDivElement>) => {
    e.preventDefault();
    const startX = e.clientX;
    const startWidth = project.layout.leftWidth;

    const onMove = (ev: PointerEvent) => {
      const next = clampNumber(startWidth + (ev.clientX - startX), 196, 440);
      updateLayout({ leftWidth: Math.round(next) });
    };
    const onUp = () => {
      window.removeEventListener('pointermove', onMove);
      window.removeEventListener('pointerup', onUp);
    };
    window.addEventListener('pointermove', onMove);
    window.addEventListener('pointerup', onUp);
  };

  const startResizeRight = (e: React.PointerEvent<HTMLDivElement>) => {
    e.preventDefault();
    const startX = e.clientX;
    const startWidth = project.layout.rightWidth;

    const onMove = (ev: PointerEvent) => {
      const next = clampNumber(startWidth - (ev.clientX - startX), 240, 480);
      updateLayout({ rightWidth: Math.round(next) });
    };
    const onUp = () => {
      window.removeEventListener('pointermove', onMove);
      window.removeEventListener('pointerup', onUp);
    };
    window.addEventListener('pointermove', onMove);
    window.addEventListener('pointerup', onUp);
  };

  const startResizeBottom = (e: React.PointerEvent<HTMLDivElement>) => {
    e.preventDefault();
    if (bottomCollapsed) setBottomCollapsed(false);
    const startY = e.clientY;
    const startHeight = project.layout.bottomHeight;

    const onMove = (ev: PointerEvent) => {
      const next = clampNumber(startHeight - (ev.clientY - startY), 150, 480);
      updateLayout({ bottomHeight: Math.round(next) });
    };
    const onUp = () => {
      window.removeEventListener('pointermove', onMove);
      window.removeEventListener('pointerup', onUp);
    };
    window.addEventListener('pointermove', onMove);
    window.addEventListener('pointerup', onUp);
  };

  const handleToggleBottomMode = useCallback(() => {
    setProject((prev) => {
      const nextMode = prev.layout.bottomMode === 'docked' ? 'floating' : 'docked';
      if (nextMode === 'floating') {
        const vw = window.innerWidth;
        const vh = window.innerHeight;
        const width = Math.min(Math.max(prev.layout.floatingRect.width, 620), vw - 48);
        const height = Math.min(Math.max(prev.layout.floatingRect.height, 260), vh - 120);
        const x = clampNumber(Math.round((vw - width) / 2), 16, Math.max(16, vw - width - 16));
        const y = clampNumber(
          Math.round(vh - height - 56),
          56,
          Math.max(56, vh - height - 16),
        );
        return {
          ...prev,
          layout: {
            ...prev.layout,
            bottomMode: 'floating',
            floatingRect: { x, y, width, height },
          },
        };
      }
      return {
        ...prev,
        layout: {
          ...prev.layout,
          bottomMode: 'docked',
        },
      };
    });
  }, []);

  // Drag header bar to detach from bottom OR freely move floating window anywhere (drag to bottom edge to re-dock)
  const handleStartBottomHeaderDrag = (e: React.PointerEvent<HTMLDivElement>) => {
    if (e.button !== 0) return;
    e.preventDefault();
    const startX = e.clientX;
    const startY = e.clientY;
    const wasDocked = project.layout.bottomMode === 'docked';
    const vw = window.innerWidth;
    const vh = window.innerHeight;
    let isFloatingNow = !wasDocked;
    let activeWidth = Math.min(
      Math.max(project.layout.floatingRect.width, 620),
      Math.max(480, vw - 40),
    );
    let activeHeight = Math.min(
      Math.max(project.layout.floatingRect.height, 260),
      Math.max(200, vh - 100),
    );
    let offsetX = startX - project.layout.floatingRect.x;
    let offsetY = startY - project.layout.floatingRect.y;
    let shouldRedockOnUp = false;

    const onMove = (ev: PointerEvent) => {
      const dx = ev.clientX - startX;
      const dy = ev.clientY - startY;

      if (!isFloatingNow) {
        if (Math.hypot(dx, dy) < 14) return;
        isFloatingNow = true;
        offsetX = Math.round(activeWidth / 2);
        offsetY = 18;
      }

      const nextX = clampNumber(
        Math.round(ev.clientX - offsetX),
        8,
        Math.max(8, window.innerWidth - Math.min(activeWidth, 240)),
      );
      const nextY = clampNumber(
        Math.round(ev.clientY - offsetY),
        48,
        Math.max(48, window.innerHeight - 44),
      );

      // Show bottom dock snap zone when dragging a floating panel near the bottom edge
      shouldRedockOnUp = !wasDocked && ev.clientY >= window.innerHeight - 58;
      setRedockHint(shouldRedockOnUp);

      updateLayout({
        bottomMode: 'floating',
        floatingRect: {
          x: nextX,
          y: nextY,
          width: activeWidth,
          height: activeHeight,
        },
      });
    };

    const onUp = () => {
      window.removeEventListener('pointermove', onMove);
      window.removeEventListener('pointerup', onUp);
      setRedockHint(false);
      if (shouldRedockOnUp) {
        updateLayout({ bottomMode: 'docked' });
      }
    };

    window.addEventListener('pointermove', onMove);
    window.addEventListener('pointerup', onUp);
  };

  // Free resize for floating BottomDock window (right, left, bottom, bottom-right corner)
  const handleStartFloatingResize = (
    edge: 'right' | 'bottom' | 'left' | 'corner',
    e: React.PointerEvent<HTMLDivElement>,
  ) => {
    e.preventDefault();
    e.stopPropagation();
    const startX = e.clientX;
    const startY = e.clientY;
    const startRect = { ...project.layout.floatingRect };

    const onMove = (ev: PointerEvent) => {
      const dx = ev.clientX - startX;
      const dy = ev.clientY - startY;
      const maxW = Math.max(480, window.innerWidth - 24);
      const maxH = Math.max(200, window.innerHeight - 72);
      const nextRect = { ...startRect };

      if (edge === 'right' || edge === 'corner') {
        nextRect.width = Math.round(clampNumber(startRect.width + dx, 460, maxW - startRect.x));
      }
      if (edge === 'bottom' || edge === 'corner') {
        nextRect.height = Math.round(clampNumber(startRect.height + dy, 180, maxH));
      }
      if (edge === 'left') {
        const rightEdge = startRect.x + startRect.width;
        const clampedX = Math.round(clampNumber(startRect.x + dx, 8, rightEdge - 460));
        nextRect.x = clampedX;
        nextRect.width = rightEdge - clampedX;
      }

      updateLayout({ floatingRect: nextRect });
    };

    const onUp = () => {
      window.removeEventListener('pointermove', onMove);
      window.removeEventListener('pointerup', onUp);
    };

    window.addEventListener('pointermove', onMove);
    window.addEventListener('pointerup', onUp);
  };

  const handleSelectWorkspace = useCallback((ws: WorkspaceTab) => {
    setProject((prev) => ({ ...prev, activeWorkspace: ws }));
  }, []);

  const handleSelectEntity = useCallback((id: string | null) => {
    setProject((prev) => ({ ...prev, selectedEntityId: id }));
  }, []);

  const handleUpdateTransform = useCallback(
    (entityId: string, partial: Partial<EntityTransform>) => {
      setProject((prev) => updateEntityTransform(prev, entityId, partial));
    },
    [],
  );

  const handleTransformCommit = useCallback((entityId: string, transform: EntityTransform) => {
    setProject((prev) => updateEntityTransform(prev, entityId, transform));
  }, []);

  const handleUpdateMaterial = useCallback(
    (entityId: string, partial: Partial<EntityMaterial>) => {
      setProject((prev) => updateEntityMaterial(prev, entityId, partial));
    },
    [],
  );

  const handleRenameEntity = useCallback((entityId: string, name: string) => {
    setProject((prev) => ({
      ...prev,
      entities: prev.entities.map((e) => (e.id === entityId ? { ...e, name } : e)),
    }));
  }, []);

  const handleReparentEntity = useCallback((entityId: string, newParentId: string) => {
    setProject((prev) => reparentEntity(prev, entityId, newParentId));
  }, []);

  const handleToggleEntityVisible = useCallback((entityId: string) => {
    setProject((prev) => ({
      ...prev,
      entities: prev.entities.map((e) =>
        e.id === entityId ? { ...e, visible: !e.visible } : e,
      ),
    }));
  }, []);

  const handleDeleteEntity = useCallback((entityId: string) => {
    setProject((prev) => deleteEntity(prev, entityId));
  }, []);

  const handleSpawnQuickEntity = useCallback(
    (kind: 'Mesh3d' | 'Sprite2d', prefab?: MeshPrefabKind, parentId?: string) => {
      setProject((prev) => {
        const idx = prev.entities.length + 1;
        const isNested = Boolean(parentId && parentId !== 'ent-root');
        const angle = idx * 0.95;
        return spawnEntity(prev, {
          name:
            kind === 'Sprite2d'
              ? `Sprite2D_${idx}`
              : prefab === 'drone'
                ? `ScoutDrone_${idx}`
                : prefab === 'crystal'
                  ? `CrystalNode_${idx}`
                  : `CargoModule_${idx}`,
          kind,
          parentId: parentId ?? 'ent-root',
          meshPrefab: prefab ?? 'crate',
          spriteAssetId: kind === 'Sprite2d' ? 'asset-sprite-hero' : undefined,
          translation: isNested
            ? { x: 0.95, y: 0.4, z: 0 }
            : kind === 'Sprite2d'
              ? { x: ((idx * 45) % 180) - 90, y: ((idx * 35) % 120) - 60, z: 2 }
              : {
                  x: Math.round(Math.cos(angle) * 2.8 * 100) / 100,
                  y: prefab === 'drone' ? 1.4 : 0,
                  z: Math.round(Math.sin(angle) * 2.8 * 100) / 100,
                },
        });
      });
    },
    [],
  );

  const handleSelectAsset = useCallback((asset: ProjectAsset) => {
    setProject((prev) => ({ ...prev, selectedAssetId: asset.id }));
  }, []);

  const handleInstantiateAsset = useCallback((asset: ProjectAsset) => {
    if (asset.kind === 'sprite') {
      setProject((prev) => {
        const next = spawnEntity(prev, {
          name: `${asset.name.replace(/\.[^.]+$/, '')}_Inst`,
          kind: 'Sprite2d',
          spriteAssetId: asset.id,
          translation: { x: 40, y: -25, z: 4 },
        });
        return { ...next, activeWorkspace: '2d' };
      });
    } else if (asset.kind === 'model3d') {
      setProject((prev) => {
        const next = spawnEntity(prev, {
          name: `${asset.name.replace(/\.[^.]+$/, '')}_Inst`,
          kind: 'Mesh3d',
          meshPrefab: asset.meshPrefab ?? 'drone',
          translation: { x: 2.1, y: asset.meshPrefab === 'drone' ? 1.4 : 0, z: -2.0 },
        });
        return { ...next, activeWorkspace: '3d' };
      });
    }
  }, []);

  const handleToggleAssetFilterMode = useCallback((assetId: string) => {
    setProject((prev) => ({
      ...prev,
      assets: prev.assets.map((a) =>
        a.id === assetId
          ? { ...a, filterMode: a.filterMode === 'Nearest' ? 'Linear' : 'Nearest' }
          : a,
      ),
    }));
  }, []);

  const handleUpdateRender = useCallback((partial: Partial<RenderSettings>) => {
    setProject((prev) => updateRenderSettings(prev, partial));
  }, []);

  const handleResetRender = useCallback(() => {
    const def = createDefaultProject().renderSettings;
    setProject((prev) => updateRenderSettings(prev, def));
  }, []);

  const handleAddComponent = useCallback(
    (
      entityId: string,
      comp: { name: string; modulePath: string; fields: Record<string, string | number | boolean> },
    ) => {
      setProject((prev) => addBevyComponent(prev, entityId, comp));
    },
    [],
  );

  const handleRemoveComponent = useCallback((entityId: string, componentId: string) => {
    setProject((prev) => removeBevyComponent(prev, entityId, componentId));
  }, []);

  const handleToggleAgentEnabled = useCallback((agentId: string) => {
    setProject((prev) => ({
      ...prev,
      mcpAgents: prev.mcpAgents.map((a) =>
        a.id === agentId ? { ...a, enabled: !a.enabled } : a,
      ),
    }));
  }, []);

  const handleAddMcpAgent = useCallback((agent: Omit<McpAgent, 'id'>) => {
    setProject((prev) => ({
      ...prev,
      mcpAgents: [...prev.mcpAgents, { ...agent, id: `agent-${Date.now()}` }],
    }));
  }, []);

  const handleRunMcpTool = useCallback((agentId: string, tool: McpToolName) => {
    setProject((prev) => executeMcpToolCall(prev, agentId, tool));
  }, []);

  const handleUpdateEditorSettings = useCallback((partial: Partial<EditorSettings>) => {
    setProject((prev) => ({
      ...prev,
      editorSettings: { ...prev.editorSettings, ...partial },
    }));
  }, []);

  const accentColor = ACCENT_HEX[project.editorSettings.accentPreset];

  return (
    <div
      className="h-screen w-screen flex flex-col bg-[#1b1f27] text-[#e2e7f0] overflow-hidden"
      style={{ ['--vorbe-accent' as string]: accentColor }}
    >
      {/* TOP BAR (Balanced 3-column grid: Brand + Settings Left | Centered 3D · 2D · Render | Playback Right) */}
      <header className="h-11 px-3.5 bg-[#1e232d] border-b border-[#323a49] grid grid-cols-[1fr_auto_1fr] items-center gap-3 shrink-0">
        {/* Zone 1 (Left): Brand wordmark + Editor Settings button */}
        <div className="flex items-center gap-2.5 shrink-0 justify-self-start min-w-0">
          <div className="flex items-center gap-2 shrink-0">
            <VorbeLogoMark className="w-5 h-5 shrink-0" />
            <span className="text-sm font-bold tracking-normal text-white whitespace-nowrap">
              VORBE Engine
            </span>
          </div>

          <span className="h-4 w-px bg-[#343d4f] hidden sm:inline-block shrink-0" aria-hidden="true" />

          <button
            type="button"
            onClick={() => setSettingsOpen(true)}
            aria-label="Abrir configurações do editor"
            className="flex items-center gap-1.5 px-2.5 py-1.5 text-xs font-medium bg-[#293140] hover:bg-[#343f52] border border-[#3c485e] text-white rounded transition-colors whitespace-nowrap shrink-0"
          >
            <Settings className="w-3.5 h-3.5 text-[#9ab4d6]" />
            <span className="hidden md:inline">Configurações</span>
          </button>
        </div>

        {/* Zone 2 (Dead Center): Focused Workspace Switcher (3D · 2D · Render) */}
        <nav
          className="flex items-center justify-center gap-1 justify-self-center overflow-x-auto"
          aria-label="Áreas de trabalho do editor"
        >
          {(
            [
              { id: '3d', label: '3D', icon: Box },
              { id: '2d', label: '2D', icon: Layers },
              { id: 'render', label: 'Render', icon: Sliders },
            ] as const
          ).map((ws) => {
            const Icon = ws.icon;
            const active = project.activeWorkspace === ws.id;
            return (
              <button
                key={ws.id}
                type="button"
                onClick={() => handleSelectWorkspace(ws.id)}
                style={active ? { borderColor: accentColor } : undefined}
                className={`flex items-center gap-1.5 px-3.5 py-1.5 text-xs font-medium rounded transition-colors whitespace-nowrap shrink-0 ${
                  active
                    ? 'bg-[#2c3648] text-white border'
                    : 'text-[#9aa7bd] hover:text-white hover:bg-[#262d3a]'
                }`}
              >
                <Icon
                  className="w-3.5 h-3.5"
                  style={{ color: active ? accentColor : '#8391a8' }}
                />
                <span>{ws.label}</span>
              </button>
            );
          })}
        </nav>

        {/* Zone 3 (Right): Scene Playback controls */}
        <div className="flex items-center gap-2 shrink-0 justify-self-end">
          <div className="hidden sm:flex items-center bg-[#181c24] border border-[#303847] rounded p-0.5">
            <button
              type="button"
              onClick={() => setIsPlaying((p) => !p)}
              aria-label={isPlaying ? 'Pausar cena' : 'Reproduzir cena'}
              title={isPlaying ? 'Pausar simulação' : 'Reproduzir cena'}
              className={`p-1.5 rounded transition-colors ${
                isPlaying ? 'bg-[#e06c38] text-white' : 'text-[#c8d2e2] hover:text-white'
              }`}
            >
              {isPlaying ? <Pause className="w-3.5 h-3.5" /> : <Play className="w-3.5 h-3.5" />}
            </button>
            <button
              type="button"
              onClick={() => {
                setIsPlaying(false);
                setAnimationTime(0);
              }}
              aria-label="Parar cena"
              title="Parar e reiniciar tempo"
              className="p-1.5 text-[#9aa7bd] hover:text-white rounded"
            >
              <Square className="w-3.5 h-3.5" />
            </button>
          </div>
        </div>
      </header>

      {/* Mobile Panel Switcher (< 1024px) */}
      <div className="flex lg:hidden items-center justify-around bg-[#252b36] border-b border-[#323a49] px-2 py-1 shrink-0">
        {(
          [
            { id: 'viewport', label: 'Viewport' },
            { id: 'cena', label: 'Cena' },
            { id: 'inspetor', label: 'Inspetor' },
          ] as const
        ).map((tab) => (
          <button
            key={tab.id}
            type="button"
            onClick={() => setMobilePanel(tab.id)}
            className={`px-3 py-1 text-xs rounded whitespace-nowrap ${
              mobilePanel === tab.id ? 'bg-[#478cbf] text-white font-medium' : 'text-[#9aa7bd]'
            }`}
          >
            {tab.label}
          </button>
        ))}
      </div>

      {/* MAIN WORKBENCH: 3-Column Upper Area + Full-Width Elevated / Free-Floating Bottom Dock */}
      <div className="flex-1 flex flex-col min-h-0 overflow-hidden relative">
        <div className="flex-1 flex min-h-0 overflow-hidden">
          {/* Left Dock (Resizable Width): ECS Hierarchy Tree */}
          <div
            style={{ width: project.layout.leftWidth }}
            className={`${
              mobilePanel === 'cena' ? 'flex !w-full' : 'hidden'
            } lg:flex shrink-0 h-full min-h-0`}
          >
            <LeftDock
              entities={project.entities}
              selectedEntityId={project.selectedEntityId}
              onSelectEntity={handleSelectEntity}
              onToggleEntityVisible={handleToggleEntityVisible}
              onSpawnQuickEntity={handleSpawnQuickEntity}
              onReparentEntity={handleReparentEntity}
            />
          </div>

          {/* Draggable Vertical Splitter: Left Dock <-> Center */}
          <div
            role="separator"
            aria-orientation="vertical"
            aria-label="Redimensionar painel da Árvore de Cena"
            tabIndex={0}
            onPointerDown={startResizeLeft}
            onKeyDown={(e) => {
              if (e.key === 'ArrowRight')
                updateLayout({ leftWidth: clampNumber(project.layout.leftWidth + 16, 196, 440) });
              if (e.key === 'ArrowLeft')
                updateLayout({ leftWidth: clampNumber(project.layout.leftWidth - 16, 196, 440) });
            }}
            className="hidden lg:block w-1.5 bg-[#2a313e] hover:bg-[#478cbf] focus:bg-[#478cbf] cursor-col-resize shrink-0 transition-colors"
          />

          {/* Center Column: Primary Viewport */}
          <main
            className={`${
              mobilePanel === 'viewport' ? 'flex' : 'hidden'
            } lg:flex flex-1 flex-col min-w-0 min-h-0 overflow-hidden`}
          >
            <div className="flex-1 min-h-0 relative overflow-hidden">
              {project.activeWorkspace === '3d' && (
                <Viewport3D
                  entities={project.entities}
                  selectedEntityId={project.selectedEntityId}
                  renderSettings={project.renderSettings}
                  activeClip={activeClip}
                  isPlaying={isPlaying}
                  animationTime={animationTime}
                  showViewportReadout={project.editorSettings.showViewportReadout}
                  onSelectEntity={handleSelectEntity}
                  onTransformCommit={handleTransformCommit}
                  onChangeShading={(mode) => handleUpdateRender({ shadingMode: mode })}
                  onToggleGrid={() =>
                    handleUpdateRender({ showGrid: !project.renderSettings.showGrid })
                  }
                  onToggleGizmos={() =>
                    handleUpdateRender({ showGizmos: !project.renderSettings.showGizmos })
                  }
                />
              )}

              {project.activeWorkspace === '2d' && (
                <Viewport2D
                  entities={project.entities}
                  assets={project.assets}
                  selectedEntityId={project.selectedEntityId}
                  isPlaying={isPlaying}
                  onSelectEntity={handleSelectEntity}
                  onTransformCommit={handleTransformCommit}
                />
              )}

              {project.activeWorkspace === 'render' && (
                <RenderWorkspace
                  entities={project.entities}
                  selectedEntityId={project.selectedEntityId}
                  renderSettings={project.renderSettings}
                  activeClip={activeClip}
                  isPlaying={isPlaying}
                  animationTime={animationTime}
                  onSelectEntity={handleSelectEntity}
                  onTransformCommit={handleTransformCommit}
                  onUpdateRender={handleUpdateRender}
                  onResetRender={handleResetRender}
                />
              )}
            </div>
          </main>

          {/* Draggable Vertical Splitter: Center <-> Right Inspector */}
          <div
            role="separator"
            aria-orientation="vertical"
            aria-label="Redimensionar painel do Inspetor"
            tabIndex={0}
            onPointerDown={startResizeRight}
            onKeyDown={(e) => {
              if (e.key === 'ArrowLeft')
                updateLayout({
                  rightWidth: clampNumber(project.layout.rightWidth + 16, 240, 480),
                });
              if (e.key === 'ArrowRight')
                updateLayout({
                  rightWidth: clampNumber(project.layout.rightWidth - 16, 240, 480),
                });
            }}
            className="hidden lg:block w-1.5 bg-[#2a313e] hover:bg-[#478cbf] focus:bg-[#478cbf] cursor-col-resize shrink-0 transition-colors"
          />

          {/* Right Dock (Resizable Width): ECS Inspector */}
          <div
            style={{ width: project.layout.rightWidth }}
            className={`${
              mobilePanel === 'inspetor' ? 'flex !w-full' : 'hidden'
            } lg:flex shrink-0 h-full min-h-0`}
          >
            <InspectorDock
              entity={selectedEntity}
              allEntities={project.entities}
              renderSettings={project.renderSettings}
              translateSnap={project.editorSettings.translateSnap}
              onUpdateTransform={handleUpdateTransform}
              onUpdateMaterial={handleUpdateMaterial}
              onRenameEntity={handleRenameEntity}
              onReparentEntity={handleReparentEntity}
              onToggleVisible={handleToggleEntityVisible}
              onDeleteEntity={handleDeleteEntity}
              onAddComponent={handleAddComponent}
              onRemoveComponent={handleRemoveComponent}
              onUpdateRender={handleUpdateRender}
            />
          </div>
        </div>

        {/* Full-Width Horizontal Splitter (spans above Left Hierarchy, Viewport, and Right Inspector) */}
        {project.layout.bottomMode === 'docked' && (
          <div
            role="separator"
            aria-orientation="horizontal"
            aria-label="Redimensionar altura do painel inferior"
            tabIndex={0}
            onPointerDown={startResizeBottom}
            onKeyDown={(e) => {
              if (e.key === 'ArrowUp')
                updateLayout({
                  bottomHeight: clampNumber(project.layout.bottomHeight + 16, 150, 480),
                });
              if (e.key === 'ArrowDown')
                updateLayout({
                  bottomHeight: clampNumber(project.layout.bottomHeight - 16, 150, 480),
                });
            }}
            className="w-full h-1.5 relative z-30 bg-[#2f3848] hover:bg-[#478cbf] focus:bg-[#478cbf] cursor-row-resize shrink-0 transition-colors"
          />
        )}

        {/* Full-Width Elevated Bottom Dock OR Free-Floating Draggable Window */}
        <BottomDock
          state={project}
          activeTab={bottomTab}
          collapsed={bottomCollapsed}
          mode={project.layout.bottomMode}
          height={project.layout.bottomHeight}
          floatingRect={project.layout.floatingRect}
          filesSplitPercent={project.layout.filesSplitPercent}
          isPlaying={isPlaying}
          animationTime={animationTime}
          playbackSpeed={playbackSpeed}
          selectedAsset={selectedAsset}
          onChangeTab={setBottomTab}
          onToggleCollapsed={() => setBottomCollapsed((c) => !c)}
          onToggleMode={handleToggleBottomMode}
          onStartHeaderDrag={handleStartBottomHeaderDrag}
          onStartFloatingResize={handleStartFloatingResize}
          onChangeFilesSplit={(pct) => updateLayout({ filesSplitPercent: pct })}
          onSelectAsset={handleSelectAsset}
          onSelectClip={(clipId) => {
            setProject((prev) => ({ ...prev, activeClipId: clipId }));
            setAnimationTime(0);
          }}
          onTogglePlay={() => setIsPlaying((p) => !p)}
          onStopAnimation={() => {
            setIsPlaying(false);
            setAnimationTime(0);
          }}
          onScrubAnimation={(t) => {
            setIsPlaying(false);
            setAnimationTime(t);
          }}
          onChangeSpeed={setPlaybackSpeed}
          onToggleAgentEnabled={handleToggleAgentEnabled}
          onAddMcpAgent={handleAddMcpAgent}
          onRunMcpTool={handleRunMcpTool}
          onInstantiateAsset={handleInstantiateAsset}
          onToggleAssetFilterMode={handleToggleAssetFilterMode}
        />

        {/* Bottom Dock Snap Drop Zone when dragging floating window near bottom edge */}
        {redockHint && (
          <div
            aria-live="polite"
            className="fixed left-3 right-3 bottom-3 h-12 z-30 rounded-lg border-2 border-dashed border-[#478cbf] bg-[#478cbf]/20 flex items-center justify-center text-xs font-medium text-white pointer-events-none"
          >
            Solte aqui para acoplar o painel na parte inferior
          </div>
        )}
      </div>

      {/* Editor Settings Modal */}
      <EditorSettingsModal
        open={settingsOpen}
        settings={project.editorSettings}
        onClose={() => setSettingsOpen(false)}
        onUpdateSettings={handleUpdateEditorSettings}
        onResetLayout={() => updateLayout({ ...DEFAULT_LAYOUT })}
        onResetProject={() => {
          setProject(createDefaultProject());
          setSettingsOpen(false);
        }}
      />
    </div>
  );
}
