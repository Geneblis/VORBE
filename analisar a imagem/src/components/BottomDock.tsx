import React, { useMemo, useRef, useState } from 'react';
import {
  AnimationClip,
  AssetKind,
  BottomDockMode,
  BottomDockTab,
  FloatingRect,
  McpAgent,
  McpToolLogEntry,
  McpToolName,
  McpTransport,
  ProjectAsset,
  VorbeProjectState,
} from '../engine/types';
import { clampNumber, generateMcpConfigJson } from '../engine/engineLogic';
import { AssetKindIcon } from './VorbeIcons';
import {
  Check,
  ChevronDown,
  ChevronUp,
  Copy,
  ExternalLink,
  Film,
  FolderOpen,
  GripHorizontal,
  LayoutGrid,
  List,
  Move,
  PanelBottom,
  Pause,
  Play,
  Plug,
  Plus,
  Square,
  Zap,
} from 'lucide-react';

interface BottomDockProps {
  state: VorbeProjectState;
  activeTab: BottomDockTab;
  collapsed: boolean;
  mode: BottomDockMode;
  height: number;
  floatingRect: FloatingRect;
  filesSplitPercent: number;
  isPlaying: boolean;
  animationTime: number;
  playbackSpeed: number;
  selectedAsset: ProjectAsset | null;
  onChangeTab: (tab: BottomDockTab) => void;
  onToggleCollapsed: () => void;
  onToggleMode: () => void;
  onStartHeaderDrag: (e: React.PointerEvent<HTMLDivElement>) => void;
  onStartFloatingResize: (
    edge: 'right' | 'bottom' | 'left' | 'corner',
    e: React.PointerEvent<HTMLDivElement>,
  ) => void;
  onChangeFilesSplit: (percent: number) => void;
  onSelectAsset: (asset: ProjectAsset) => void;
  onSelectClip: (clipId: string) => void;
  onTogglePlay: () => void;
  onStopAnimation: () => void;
  onScrubAnimation: (timeSec: number) => void;
  onChangeSpeed: (speed: number) => void;
  onToggleAgentEnabled: (agentId: string) => void;
  onAddMcpAgent: (agent: Omit<McpAgent, 'id'>) => void;
  onRunMcpTool: (agentId: string, tool: McpToolName) => void;
  onInstantiateAsset: (asset: ProjectAsset) => void;
  onToggleAssetFilterMode: (assetId: string) => void;
}

const MCP_TOOL_CATALOG: Array<{ name: McpToolName; label: string }> = [
  { name: 'vorbe.scene.set_transform', label: 'Reposicionar Entidade' },
  { name: 'vorbe.scene.spawn_entity', label: 'Instanciar Cristal 3D' },
  { name: 'vorbe.scene.reparent_entity', label: 'Aninhar no BevyMonolith' },
  { name: 'vorbe.render.configure', label: 'Otimizar Render PBR' },
  { name: 'vorbe.animation.select', label: 'Trocar Clipe de Animação' },
];

export const BottomDock: React.FC<BottomDockProps> = ({
  state,
  activeTab,
  collapsed,
  mode,
  height,
  floatingRect,
  filesSplitPercent,
  isPlaying,
  animationTime,
  playbackSpeed,
  selectedAsset,
  onChangeTab,
  onToggleCollapsed,
  onToggleMode,
  onStartHeaderDrag,
  onStartFloatingResize,
  onChangeFilesSplit,
  onSelectAsset,
  onSelectClip,
  onTogglePlay,
  onStopAnimation,
  onScrubAnimation,
  onChangeSpeed,
  onToggleAgentEnabled,
  onAddMcpAgent,
  onRunMcpTool,
  onInstantiateAsset,
  onToggleAssetFilterMode,
}) => {
  // FileSystem filter state
  const [assetFilter, setAssetFilter] = useState<'all' | AssetKind>('all');
  const [assetViewMode, setAssetViewMode] = useState<'grid' | 'list'>('grid');
  const [activeFolder, setActiveFolder] = useState<string>('all');
  const [externalNotice, setExternalNotice] = useState<string | null>(null);

  // Inner FileSystem <-> Asset Viewer splitter ref
  const splitContainerRef = useRef<HTMLDivElement | null>(null);

  // MCP Add Agent form state
  const [showNewAgentForm, setShowNewAgentForm] = useState(false);
  const [newAgentName, setNewAgentName] = useState('');
  const [newAgentRole, setNewAgentRole] = useState('');
  const [newAgentTransport, setNewAgentTransport] = useState<McpTransport>('sse');
  const [newAgentEndpoint, setNewAgentEndpoint] = useState('http://127.0.0.1:15712/mcp');
  const [selectedAgentId, setSelectedAgentId] = useState(state.mcpAgents[0]?.id ?? '');
  const [selectedTool, setSelectedTool] = useState<McpToolName>('vorbe.scene.set_transform');
  const [copiedMcp, setCopiedMcp] = useState(false);

  const activeClip: AnimationClip | undefined =
    state.animations.find((c) => c.id === state.activeClipId) ?? state.animations[0];

  const folderOptions = useMemo(() => {
    const folders = state.assets.filter((a) => a.kind === 'folder');
    return [
      { path: 'all', label: 'Projeto (res://)' },
      ...folders.map((f) => ({ path: f.path, label: f.path })),
    ];
  }, [state.assets]);

  const visibleFiles = useMemo(() => {
    return state.assets.filter((a) => {
      if (a.kind === 'folder') return false;
      if (
        activeFolder !== 'all' &&
        a.parentPath !== activeFolder &&
        !a.path.startsWith(`${activeFolder}/`)
      ) {
        return false;
      }
      if (assetFilter !== 'all' && a.kind !== assetFilter) return false;
      return true;
    });
  }, [state.assets, activeFolder, assetFilter]);

  const handleInnerSplitDrag = (e: React.PointerEvent<HTMLDivElement>) => {
    e.preventDefault();
    const container = splitContainerRef.current;
    if (!container) return;
    const rect = container.getBoundingClientRect();

    const onMove = (ev: PointerEvent) => {
      const pct = ((ev.clientX - rect.left) / Math.max(1, rect.width)) * 100;
      onChangeFilesSplit(Math.round(clampNumber(pct, 34, 72)));
    };
    const onUp = () => {
      window.removeEventListener('pointermove', onMove);
      window.removeEventListener('pointerup', onUp);
    };
    window.addEventListener('pointermove', onMove);
    window.addEventListener('pointerup', onUp);
  };

  const handleCreateAgent = (e: React.FormEvent) => {
    e.preventDefault();
    if (!newAgentName.trim()) return;
    onAddMcpAgent({
      name: newAgentName.trim(),
      role: newAgentRole.trim() || 'Automação contextual de cena Bevy',
      transport: newAgentTransport,
      endpoint: newAgentEndpoint.trim() || 'http://127.0.0.1:15712/mcp',
      enabled: true,
      permissions: ['vorbe.scene.set_transform', 'vorbe.render.configure'],
      lastCallAt: 'Recém conectado',
    });
    setNewAgentName('');
    setNewAgentRole('');
    setShowNewAgentForm(false);
  };

  const handleCopyMcpConfig = () => {
    const json = generateMcpConfigJson(state);
    navigator.clipboard?.writeText(json).catch(() => {});
    setCopiedMcp(true);
    window.setTimeout(() => setCopiedMcp(false), 1800);
  };

  const effectiveAgentId =
    state.mcpAgents.find((a) => a.id === selectedAgentId)?.id ?? state.mcpAgents[0]?.id ?? '';

  const isFloating = mode === 'floating';

  return (
    <section
      style={
        isFloating
          ? {
              left: floatingRect.x,
              top: floatingRect.y,
              width: floatingRect.width,
              height: collapsed ? 38 : floatingRect.height,
            }
          : { height: collapsed ? 36 : height }
      }
      className={
        isFloating
          ? 'fixed z-40 bg-[#212630] border border-[#4a5870] rounded-lg shadow-[0_18px_48px_rgba(0,0,0,0.68)] flex flex-col overflow-hidden select-none'
          : 'w-full relative z-30 bg-[#212630] border-t border-[#3c475c] shadow-[0_-10px_28px_rgba(0,0,0,0.48)] flex flex-col shrink-0'
      }
      aria-label="Painel Inferior do Editor"
    >
      {/* Bottom Tab Bar (Draggable to detach/move freely + Dock/Float + Collapse) */}
      <div
        onPointerDown={onStartHeaderDrag}
        title="Arraste esta barra para mover ou destacar o painel livremente"
        className="h-9 px-2 bg-[#252b36] border-b border-[#323a49] flex items-center justify-between gap-2 shrink-0 cursor-grab active:cursor-grabbing select-none"
      >
        <div className="flex items-center gap-1 min-w-0 overflow-x-auto">
          <div
            aria-label="Arrastar painel inferior"
            className="px-1 py-1 text-[#7b89a3] hover:text-white shrink-0 flex items-center"
          >
            <GripHorizontal className="w-4 h-4" />
          </div>

          <div
            className="flex items-center gap-1"
            role="tablist"
            onPointerDown={(e) => e.stopPropagation()}
          >
            {(
              [
                { id: 'arquivos', label: 'Sistema de Arquivos', icon: FolderOpen },
                { id: 'animacoes', label: 'Animações', icon: Film },
                {
                  id: 'mcp',
                  label: `MCP & Agentes (${state.mcpAgents.filter((a) => a.enabled).length})`,
                  icon: Plug,
                },
              ] as const
            ).map((tab) => {
              const Icon = tab.icon;
              const active = activeTab === tab.id && !collapsed;
              return (
                <button
                  key={tab.id}
                  type="button"
                  role="tab"
                  aria-selected={active}
                  onClick={() => {
                    onChangeTab(tab.id);
                    if (collapsed) onToggleCollapsed();
                  }}
                  className={`flex items-center gap-1.5 px-2.5 py-1 text-xs rounded transition-colors whitespace-nowrap shrink-0 cursor-pointer ${
                    active
                      ? 'bg-[#212630] text-white font-medium border border-[#3a4457]'
                      : 'text-[#9aa7bd] hover:text-white hover:bg-[#2c3342]'
                  }`}
                >
                  <Icon className="w-3.5 h-3.5 text-[#69aee0]" />
                  <span>{tab.label}</span>
                </button>
              );
            })}
          </div>
        </div>

        {/* Interactive drag hint + Free-float / Dock / Collapse controls */}
        <div
          className="flex items-center gap-1 shrink-0"
          onPointerDown={(e) => e.stopPropagation()}
        >
          <button
            type="button"
            onClick={onToggleMode}
            aria-label={
              isFloating ? 'Acoplar painel na parte inferior' : 'Destacar painel para modo livre'
            }
            title={
              isFloating
                ? 'Acoplar novamente na base em largura total'
                : 'Soltar painel como janela livre arrastável'
            }
            className={`flex items-center gap-1 px-2 py-1 text-[11px] rounded transition-colors whitespace-nowrap shrink-0 cursor-pointer ${
              isFloating
                ? 'bg-[#478cbf]/25 border border-[#478cbf]/60 text-[#a5d2f7] hover:bg-[#478cbf]/35'
                : 'text-[#9aa7bd] hover:text-white hover:bg-[#2f3747]'
            }`}
          >
            {isFloating ? (
              <>
                <PanelBottom className="w-3.5 h-3.5" />
                <span>Acoplar</span>
              </>
            ) : (
              <>
                <Move className="w-3.5 h-3.5" />
                <span>Livre</span>
              </>
            )}
          </button>

          <button
            type="button"
            onClick={onToggleCollapsed}
            aria-label={collapsed ? 'Expandir painel inferior' : 'Recolher painel inferior'}
            className="flex items-center gap-1 px-2 py-1 text-[11px] text-[#9aa7bd] hover:text-white rounded hover:bg-[#2f3747] whitespace-nowrap shrink-0 cursor-pointer"
          >
            {collapsed ? <ChevronUp className="w-3.5 h-3.5" /> : <ChevronDown className="w-3.5 h-3.5" />}
            <span>{collapsed ? 'Expandir' : 'Recolher'}</span>
          </button>
        </div>
      </div>

      {/* Tab Content */}
      {!collapsed && (
        <div className="flex-1 min-h-0 overflow-hidden select-text">
          {/* 1. SISTEMA DE ARQUIVOS + VISUALIZADOR DE ASSET LADO A LADO */}
          {activeTab === 'arquivos' && (
            <div ref={splitContainerRef} className="h-full flex min-h-0 overflow-hidden">
              {/* Left side: Sistema de Arquivos */}
              <div
                style={{ width: `${filesSplitPercent}%` }}
                className="h-full flex flex-col min-w-0 overflow-hidden"
              >
                <div className="px-2.5 py-1.5 bg-[#1d222b] border-b border-[#2c3442] flex items-center justify-between gap-2 overflow-x-auto">
                  <div className="flex items-center gap-1.5 min-w-0 shrink-0">
                    <select
                      value={activeFolder}
                      onChange={(e) => setActiveFolder(e.target.value)}
                      aria-label="Selecionar pasta do projeto Bevy"
                      className="bg-[#252b36] border border-[#354052] rounded px-2 py-1 text-[11px] font-mono text-[#dce3ef] focus:border-[#478cbf] focus:outline-none max-w-[165px]"
                    >
                      {folderOptions.map((opt) => (
                        <option key={opt.path} value={opt.path}>
                          {opt.label}
                        </option>
                      ))}
                    </select>

                    <div className="flex items-center gap-0.5">
                      {(
                        [
                          { id: 'all', label: 'Todos' },
                          { id: 'sprite', label: 'Sprites' },
                          { id: 'rust_script', label: 'Scripts' },
                          { id: 'model3d', label: 'Modelos' },
                          { id: 'scene', label: 'Cenas' },
                        ] as const
                      ).map((f) => (
                        <button
                          key={f.id}
                          type="button"
                          onClick={() => setAssetFilter(f.id)}
                          className={`px-2 py-0.5 text-[11px] rounded transition-colors whitespace-nowrap shrink-0 ${
                            assetFilter === f.id
                              ? 'bg-[#478cbf] text-white font-medium'
                              : 'text-[#95a2b8] hover:text-white hover:bg-[#2a3240]'
                          }`}
                        >
                          {f.label}
                        </button>
                      ))}
                    </div>
                  </div>

                  <div className="flex items-center gap-0.5 shrink-0">
                    <button
                      type="button"
                      onClick={() => setAssetViewMode('grid')}
                      aria-label="Visualizar arquivos em grade com miniaturas"
                      className={`p-1 rounded ${
                        assetViewMode === 'grid'
                          ? 'bg-[#353f52] text-white'
                          : 'text-[#8793a8] hover:text-white'
                      }`}
                    >
                      <LayoutGrid className="w-3.5 h-3.5" />
                    </button>
                    <button
                      type="button"
                      onClick={() => setAssetViewMode('list')}
                      aria-label="Visualizar arquivos em lista"
                      className={`p-1 rounded ${
                        assetViewMode === 'list'
                          ? 'bg-[#353f52] text-white'
                          : 'text-[#8793a8] hover:text-white'
                      }`}
                    >
                      <List className="w-3.5 h-3.5" />
                    </button>
                  </div>
                </div>

                <div className="flex-1 overflow-y-auto p-2">
                  {visibleFiles.length === 0 ? (
                    <div className="h-full flex flex-col items-center justify-center text-center p-4">
                      <p className="text-xs text-[#8e9bb2]">Nenhum arquivo neste filtro.</p>
                      <button
                        type="button"
                        onClick={() => {
                          setActiveFolder('all');
                          setAssetFilter('all');
                        }}
                        className="mt-1.5 text-xs text-[#69aee0] hover:underline"
                      >
                        Mostrar todos
                      </button>
                    </div>
                  ) : assetViewMode === 'grid' ? (
                    <div className="grid grid-cols-[repeat(auto-fill,minmax(98px,1fr))] gap-1.5">
                      {visibleFiles.map((asset) => {
                        const selected = selectedAsset?.id === asset.id;
                        return (
                          <button
                            key={asset.id}
                            type="button"
                            onClick={() => {
                              onSelectAsset(asset);
                              setExternalNotice(null);
                            }}
                            className={`flex flex-col items-center p-1.5 rounded border text-center transition-colors ${
                              selected
                                ? 'bg-[#478cbf]/20 border-[#478cbf]'
                                : 'bg-[#1c212a] border-[#2c3442] hover:border-[#424e63]'
                            }`}
                          >
                            {asset.thumbnailUrl ? (
                              <div className="relative w-full aspect-square rounded overflow-hidden border border-[#2c3442] vorbe-checkerboard mb-1">
                                <img
                                  src={asset.thumbnailUrl}
                                  alt={`Miniatura de ${asset.name}`}
                                  referrerPolicy="no-referrer"
                                  className="w-full h-full object-cover"
                                />
                                <span className="absolute bottom-1 right-1 bg-[#1b1f27]/90 p-0.5 rounded">
                                  <AssetKindIcon kind={asset.kind} className="w-3 h-3" />
                                </span>
                              </div>
                            ) : (
                              <div className="w-full aspect-square rounded bg-[#232934] border border-[#2d3544] flex flex-col items-center justify-center mb-1 gap-0.5">
                                <AssetKindIcon kind={asset.kind} className="w-6 h-6" />
                                <span className="text-[9px] font-mono text-[#7c89a0]">
                                  {asset.name.split('.').slice(1).join('.')}
                                </span>
                              </div>
                            )}
                            <span className="w-full truncate text-[11px] text-[#dce3ef] font-medium">
                              {asset.name}
                            </span>
                          </button>
                        );
                      })}
                    </div>
                  ) : (
                    <div className="space-y-0.5">
                      {visibleFiles.map((asset) => {
                        const selected = selectedAsset?.id === asset.id;
                        return (
                          <button
                            key={asset.id}
                            type="button"
                            onClick={() => {
                              onSelectAsset(asset);
                              setExternalNotice(null);
                            }}
                            className={`w-full flex items-center gap-2 px-2 py-1 rounded text-left text-xs transition-colors ${
                              selected
                                ? 'bg-[#478cbf]/25 text-white'
                                : 'text-[#cfd7e6] hover:bg-[#282f3c]'
                            }`}
                          >
                            {asset.thumbnailUrl ? (
                              <img
                                src={asset.thumbnailUrl}
                                alt={asset.name}
                                referrerPolicy="no-referrer"
                                className="w-5 h-5 rounded object-cover border border-[#374154] shrink-0"
                              />
                            ) : (
                              <AssetKindIcon kind={asset.kind} className="w-4 h-4 shrink-0" />
                            )}
                            <span className="truncate flex-1">{asset.name}</span>
                            <span className="text-[10px] font-mono text-[#7d8aa1] shrink-0">
                              {asset.sizeLabel}
                            </span>
                          </button>
                        );
                      })}
                    </div>
                  )}
                </div>
              </div>

              {/* Draggable inner vertical divider between FileSystem & Asset Viewer */}
              <div
                role="separator"
                aria-orientation="vertical"
                aria-label="Redimensionar Sistema de Arquivos e Visualizador de Assets"
                onPointerDown={handleInnerSplitDrag}
                className="w-1.5 bg-[#2a313e] hover:bg-[#478cbf] cursor-col-resize shrink-0 transition-colors"
              />

              {/* Right side: Real Visualizador de Assets right beside Sistema de Arquivos */}
              <div className="flex-1 min-w-0 h-full flex flex-col bg-[#1b2029] overflow-hidden">
                <div className="px-3 py-1.5 bg-[#1d222b] border-b border-[#2c3442] flex items-center justify-between gap-2">
                  <span className="text-xs font-semibold text-[#e2e7f0] truncate">
                    Visualizador de Asset
                  </span>
                  {selectedAsset && (
                    <span className="text-[10px] font-mono text-[#8895ac] truncate">
                      {selectedAsset.path}
                    </span>
                  )}
                </div>

                {!selectedAsset ? (
                  <div className="flex-1 flex items-center justify-center p-4 text-xs text-[#8895ac]">
                    Clique em um sprite, script ou modelo ao lado para visualizar.
                  </div>
                ) : (
                  <div className="flex-1 overflow-y-auto p-3 flex items-start gap-3">
                    <div className="w-28 h-28 shrink-0 rounded border border-[#343e50] vorbe-checkerboard overflow-hidden flex items-center justify-center">
                      {selectedAsset.thumbnailUrl ? (
                        <img
                          src={selectedAsset.thumbnailUrl}
                          alt={`Visualização real de ${selectedAsset.name}`}
                          referrerPolicy="no-referrer"
                          className="w-full h-full object-contain"
                          style={{
                            imageRendering:
                              selectedAsset.filterMode === 'Nearest' ? 'pixelated' : 'auto',
                          }}
                        />
                      ) : (
                        <div className="flex flex-col items-center gap-1.5 p-2">
                          <AssetKindIcon kind={selectedAsset.kind} className="w-10 h-10" />
                          <span className="text-[10px] font-mono text-[#8d9ab0]">
                            {selectedAsset.kind}
                          </span>
                        </div>
                      )}
                    </div>

                    <div className="flex-1 min-w-0 space-y-2">
                      <div>
                        <h3 className="text-xs font-semibold text-white flex items-center gap-1.5 truncate">
                          <AssetKindIcon kind={selectedAsset.kind} className="w-3.5 h-3.5" />
                          <span className="truncate">{selectedAsset.name}</span>
                        </h3>
                        <p className="text-[11px] font-mono text-[#8895ac] mt-0.5">
                          {selectedAsset.sizeLabel ?? 'Asset'}
                          {selectedAsset.dimensions ? ` · ${selectedAsset.dimensions}` : ''}
                        </p>
                      </div>

                      <p className="text-[11px] text-[#c7d1e0] leading-relaxed">
                        {selectedAsset.description}
                      </p>

                      {selectedAsset.bevySymbols && selectedAsset.bevySymbols.length > 0 && (
                        <div className="text-[10px] font-mono text-[#9ec7ec] leading-relaxed">
                          {selectedAsset.bevySymbols.join(' · ')}
                        </div>
                      )}

                      <div className="flex items-center gap-1.5 flex-wrap pt-0.5">
                        {selectedAsset.kind === 'sprite' && (
                          <button
                            type="button"
                            onClick={() => onToggleAssetFilterMode(selectedAsset.id)}
                            className="px-2 py-1 text-[11px] bg-[#272f3d] hover:bg-[#323c4e] border border-[#3b475c] text-[#dce3ef] rounded whitespace-nowrap"
                          >
                            Filtro: {selectedAsset.filterMode ?? 'Nearest'}
                          </button>
                        )}

                        {(selectedAsset.kind === 'sprite' || selectedAsset.kind === 'model3d') && (
                          <button
                            type="button"
                            onClick={() => onInstantiateAsset(selectedAsset)}
                            className="flex items-center gap-1 px-2.5 py-1 text-[11px] font-medium bg-[#478cbf] hover:bg-[#559bd0] text-white rounded whitespace-nowrap"
                          >
                            <Plus className="w-3 h-3" />
                            <span>Instanciar na Cena</span>
                          </button>
                        )}

                        {selectedAsset.kind === 'rust_script' && (
                          <button
                            type="button"
                            onClick={() =>
                              setExternalNotice(
                                `Abrindo ${selectedAsset.path} em ${state.editorSettings.externalEditor}.`,
                              )
                            }
                            className="flex items-center gap-1 px-2.5 py-1 text-[11px] font-medium bg-[#e06c38] hover:bg-[#ec7a46] text-white rounded whitespace-nowrap"
                          >
                            <ExternalLink className="w-3 h-3" />
                            <span>Abrir no {state.editorSettings.externalEditor}</span>
                          </button>
                        )}
                      </div>

                      {externalNotice && selectedAsset.kind === 'rust_script' && (
                        <p className="text-[11px] text-[#f0a57c]">{externalNotice}</p>
                      )}
                    </div>
                  </div>
                )}
              </div>
            </div>
          )}

          {/* 2. ANIMAÇÕES */}
          {activeTab === 'animacoes' && activeClip && (
            <div className="h-full flex flex-col">
              <div className="px-3 py-1.5 bg-[#1d222b] border-b border-[#2e3645] flex items-center justify-between gap-3 flex-wrap">
                <div className="flex items-center gap-1.5">
                  <select
                    value={activeClip.id}
                    onChange={(e) => onSelectClip(e.target.value)}
                    aria-label="Selecionar clipe de animação"
                    className="bg-[#252b36] border border-[#364052] rounded px-2 py-1 text-xs font-mono text-white"
                  >
                    {state.animations.map((c) => (
                      <option key={c.id} value={c.id}>
                        {c.name} ({c.duration.toFixed(1)}s)
                      </option>
                    ))}
                  </select>

                  <button
                    type="button"
                    onClick={onTogglePlay}
                    aria-label={isPlaying ? 'Pausar animação' : 'Reproduzir animação'}
                    className={`flex items-center gap-1 px-2.5 py-1 rounded text-xs font-medium transition-colors whitespace-nowrap ${
                      isPlaying
                        ? 'bg-[#e06c38] text-white'
                        : 'bg-[#478cbf] hover:bg-[#539bd0] text-white'
                    }`}
                  >
                    {isPlaying ? <Pause className="w-3.5 h-3.5" /> : <Play className="w-3.5 h-3.5" />}
                    <span>{isPlaying ? 'Pausar' : 'Reproduzir'}</span>
                  </button>

                  <button
                    type="button"
                    onClick={onStopAnimation}
                    aria-label="Parar animação"
                    className="p-1.5 text-[#9aa7bd] hover:text-white bg-[#252b36] border border-[#364052] rounded"
                  >
                    <Square className="w-3 h-3" />
                  </button>
                </div>

                <div className="flex items-center gap-3 text-xs">
                  <div className="flex items-center gap-1.5">
                    <span className="text-[11px] text-[#929eb3]">Tempo</span>
                    <span className="font-mono tabular-nums text-white w-14">
                      {animationTime.toFixed(2)}s
                    </span>
                  </div>

                  <div className="flex items-center gap-1">
                    {[0.5, 1, 1.5].map((spd) => (
                      <button
                        key={spd}
                        type="button"
                        onClick={() => onChangeSpeed(spd)}
                        className={`px-1.5 py-0.5 text-[11px] font-mono rounded ${
                          playbackSpeed === spd
                            ? 'bg-[#344054] text-white'
                            : 'text-[#8e9bb2] hover:text-white'
                        }`}
                      >
                        {spd}x
                      </button>
                    ))}
                  </div>
                </div>
              </div>

              <div className="flex-1 overflow-y-auto px-3 py-2 space-y-2">
                <div className="flex items-center gap-3">
                  <span className="w-44 text-[11px] text-[#8e9bb2] shrink-0">
                    Linha do tempo · Loop ativo
                  </span>
                  <input
                    type="range"
                    min={0}
                    max={activeClip.duration}
                    step={0.05}
                    value={animationTime}
                    onChange={(e) => onScrubAnimation(parseFloat(e.target.value))}
                    aria-label="Navegar na linha do tempo da animação"
                    className="flex-1 accent-[#e06c38]"
                  />
                </div>

                <div className="divide-y divide-[#2b3342] border border-[#2f3746] rounded bg-[#1a1f28]">
                  {activeClip.tracks.map((track) => (
                    <div key={track.id} className="flex items-center gap-3 px-2.5 py-2">
                      <div className="w-44 shrink-0 truncate">
                        <span className="text-xs font-medium text-[#e2e7f0]">
                          {track.entityName}
                        </span>
                        <span className="text-[11px] font-mono text-[#7f8ba1] ml-1.5">
                          .{track.property}
                        </span>
                      </div>

                      <div className="flex-1 h-5 bg-[#222834] rounded px-2">
                        <div className="relative w-full h-full">
                          <div
                            className="absolute top-0 bottom-0 w-0.5 bg-[#e06c38] z-10 pointer-events-none"
                            style={{ left: `${(animationTime / activeClip.duration) * 100}%` }}
                          />
                          {track.keyframes.map((kf, idx) => (
                            <button
                              key={`${track.id}-${idx}`}
                              type="button"
                              onClick={() => onScrubAnimation(kf.time)}
                              title={`${track.property} = ${kf.value} em ${kf.time}s`}
                              aria-label={`Ir para keyframe ${kf.time}s de ${track.entityName}`}
                              style={{ left: `${(kf.time / activeClip.duration) * 100}%` }}
                              className="absolute top-1/2 -translate-x-1/2 -translate-y-1/2 w-2.5 h-2.5 rotate-45 bg-[#478cbf] hover:bg-[#7cc2f5] border border-[#1a1f28]"
                            />
                          ))}
                        </div>
                      </div>
                    </div>
                  ))}
                </div>
              </div>
            </div>
          )}

          {/* 3. MCP & AGENTES */}
          {activeTab === 'mcp' && (
            <div className="h-full grid grid-cols-12 divide-x divide-[#2f3746]">
              <div className="col-span-5 flex flex-col min-h-0 p-2.5">
                <div className="flex items-center justify-between gap-2 mb-2">
                  <span className="text-xs font-semibold text-[#e2e7f0] whitespace-nowrap truncate">
                    Agentes MCP ({state.mcpAgents.length})
                  </span>
                  <div className="flex items-center gap-1.5">
                    <button
                      type="button"
                      onClick={handleCopyMcpConfig}
                      className="flex items-center gap-1 px-2 py-1 text-[11px] text-[#c8d2e2] bg-[#262d3a] hover:bg-[#313a4b] rounded border border-[#384357] whitespace-nowrap"
                    >
                      {copiedMcp ? (
                        <Check className="w-3 h-3 text-[#73c979]" />
                      ) : (
                        <Copy className="w-3 h-3" />
                      )}
                      <span>{copiedMcp ? 'Copiado' : 'mcp.json'}</span>
                    </button>
                    <button
                      type="button"
                      onClick={() => setShowNewAgentForm((v) => !v)}
                      className="flex items-center gap-1 px-2 py-1 text-[11px] font-medium text-white bg-[#478cbf] hover:bg-[#539bd0] rounded whitespace-nowrap"
                    >
                      <Plus className="w-3 h-3" />
                      <span>Novo Agente</span>
                    </button>
                  </div>
                </div>

                {showNewAgentForm ? (
                  <form
                    onSubmit={handleCreateAgent}
                    className="space-y-1.5 bg-[#1a1f28] p-2 rounded border border-[#343f52] overflow-y-auto"
                  >
                    <div className="grid grid-cols-2 gap-1.5">
                      <input
                        type="text"
                        required
                        value={newAgentName}
                        onChange={(e) => setNewAgentName(e.target.value)}
                        placeholder="Nome do agente"
                        aria-label="Nome do novo agente MCP"
                        className="bg-[#232934] border border-[#354052] rounded px-2 py-1 text-xs text-white focus:border-[#478cbf] focus:outline-none"
                      />
                      <select
                        value={newAgentTransport}
                        onChange={(e) => setNewAgentTransport(e.target.value as McpTransport)}
                        aria-label="Transporte MCP"
                        className="bg-[#232934] border border-[#354052] rounded px-2 py-1 text-xs text-white"
                      >
                        <option value="stdio">stdio</option>
                        <option value="sse">SSE</option>
                        <option value="streamable-http">Streamable HTTP</option>
                      </select>
                    </div>
                    <input
                      type="text"
                      value={newAgentRole}
                      onChange={(e) => setNewAgentRole(e.target.value)}
                      placeholder="Especialidade do agente"
                      aria-label="Especialidade do agente"
                      className="w-full bg-[#232934] border border-[#354052] rounded px-2 py-1 text-xs text-white"
                    />
                    <input
                      type="text"
                      value={newAgentEndpoint}
                      onChange={(e) => setNewAgentEndpoint(e.target.value)}
                      placeholder="Endpoint ou comando MCP"
                      aria-label="Endpoint MCP"
                      className="w-full bg-[#232934] border border-[#354052] rounded px-2 py-1 text-xs font-mono text-[#c8d2e2]"
                    />
                    <div className="flex justify-end gap-1.5 pt-1">
                      <button
                        type="button"
                        onClick={() => setShowNewAgentForm(false)}
                        className="px-2.5 py-1 text-[11px] text-[#9aa7bd] hover:text-white"
                      >
                        Cancelar
                      </button>
                      <button
                        type="submit"
                        className="px-2.5 py-1 text-[11px] font-medium bg-[#e06c38] hover:bg-[#ec7b48] text-white rounded"
                      >
                        Conectar Agente
                      </button>
                    </div>
                  </form>
                ) : (
                  <div className="flex-1 overflow-y-auto space-y-1.5 pr-1">
                    {state.mcpAgents.map((agent) => (
                      <div
                        key={agent.id}
                        className="flex items-center justify-between gap-2 p-2 rounded bg-[#1a1f28] border border-[#2e3645]"
                      >
                        <div className="min-w-0">
                          <div className="flex items-center gap-2 text-xs">
                            <span className="font-semibold text-[#e2e7f0] truncate">
                              {agent.name}
                            </span>
                            <span className="text-[10px] font-mono text-[#7c8aa1]">
                              {agent.transport}
                            </span>
                          </div>
                          <p className="text-[11px] text-[#8d9ab0] truncate">{agent.role}</p>
                        </div>

                        <label className="flex items-center gap-1.5 text-[11px] text-[#b8c3d6] shrink-0 cursor-pointer">
                          <input
                            type="checkbox"
                            checked={agent.enabled}
                            onChange={() => onToggleAgentEnabled(agent.id)}
                            aria-label={`Ativar agente ${agent.name}`}
                            className="accent-[#478cbf]"
                          />
                          <span>{agent.enabled ? 'Ativo' : 'Pausado'}</span>
                        </label>
                      </div>
                    ))}
                  </div>
                )}
              </div>

              <div className="col-span-7 flex flex-col min-h-0 p-2.5">
                <div className="flex items-center gap-2 mb-2 flex-wrap">
                  <select
                    value={effectiveAgentId}
                    onChange={(e) => setSelectedAgentId(e.target.value)}
                    aria-label="Escolher agente executor MCP"
                    className="bg-[#1a1f28] border border-[#343f52] rounded px-2 py-1 text-xs text-white"
                  >
                    {state.mcpAgents.map((a) => (
                      <option key={a.id} value={a.id}>
                        {a.name}
                      </option>
                    ))}
                  </select>

                  <select
                    value={selectedTool}
                    onChange={(e) => setSelectedTool(e.target.value as McpToolName)}
                    aria-label="Escolher ferramenta MCP"
                    className="flex-1 bg-[#1a1f28] border border-[#343f52] rounded px-2 py-1 text-xs font-mono text-[#d8e1ef] min-w-[180px]"
                  >
                    {MCP_TOOL_CATALOG.map((t) => (
                      <option key={t.name} value={t.name}>
                        {t.name} — {t.label}
                      </option>
                    ))}
                  </select>

                  <button
                    type="button"
                    onClick={() => effectiveAgentId && onRunMcpTool(effectiveAgentId, selectedTool)}
                    className="flex items-center gap-1 px-3 py-1 text-xs font-medium bg-[#e06c38] hover:bg-[#ec7a46] text-white rounded whitespace-nowrap shrink-0"
                  >
                    <Zap className="w-3.5 h-3.5" />
                    <span>Executar MCP</span>
                  </button>
                </div>

                <div className="flex-1 overflow-y-auto bg-[#1a1f28] border border-[#2e3645] rounded divide-y divide-[#262e3c]">
                  {state.mcpLogs.map((log: McpToolLogEntry) => (
                    <div
                      key={log.id}
                      className="px-2.5 py-1.5 flex items-center justify-between gap-2 text-[11px]"
                    >
                      <div className="min-w-0 flex items-center gap-2">
                        <span className="font-mono text-[#7c89a0] tabular-nums shrink-0">
                          {log.timestamp}
                        </span>
                        <span className="font-medium text-[#8bc2f0] shrink-0">
                          {log.agentName}
                        </span>
                        <span className="font-mono text-[#d8a178] shrink-0">{log.tool}</span>
                        <span className="text-[#c8d2e2] truncate">{log.summary}</span>
                      </div>
                      <span className="text-[10px] font-mono text-[#73c979] shrink-0">OK</span>
                    </div>
                  ))}
                </div>
              </div>
            </div>
          )}
        </div>
      )}

      {/* Free-Floating Resize Handles (Right, Left, Bottom, Bottom-Right Corner) */}
      {isFloating && !collapsed && (
        <>
          <div
            role="separator"
            aria-orientation="vertical"
            aria-label="Redimensionar largura direita da janela flutuante"
            onPointerDown={(e) => onStartFloatingResize('right', e)}
            className="absolute top-9 right-0 bottom-3 w-1.5 cursor-ew-resize hover:bg-[#478cbf]/60 transition-colors"
          />
          <div
            role="separator"
            aria-orientation="vertical"
            aria-label="Redimensionar largura esquerda da janela flutuante"
            onPointerDown={(e) => onStartFloatingResize('left', e)}
            className="absolute top-9 left-0 bottom-3 w-1.5 cursor-ew-resize hover:bg-[#478cbf]/60 transition-colors"
          />
          <div
            role="separator"
            aria-orientation="horizontal"
            aria-label="Redimensionar altura da janela flutuante"
            onPointerDown={(e) => onStartFloatingResize('bottom', e)}
            className="absolute left-3 right-3 bottom-0 h-1.5 cursor-ns-resize hover:bg-[#478cbf]/60 transition-colors"
          />
          <div
            role="separator"
            aria-label="Redimensionar canto da janela flutuante"
            onPointerDown={(e) => onStartFloatingResize('corner', e)}
            className="absolute right-0 bottom-0 w-3.5 h-3.5 cursor-nwse-resize flex items-end justify-end p-0.5 text-[#7c8aa1] hover:text-white"
          >
            <svg viewBox="0 0 10 10" className="w-2.5 h-2.5" aria-hidden="true">
              <path d="M9 1L1 9M9 5L5 9" stroke="currentColor" strokeWidth="1.4" />
            </svg>
          </div>
        </>
      )}
    </section>
  );
};
