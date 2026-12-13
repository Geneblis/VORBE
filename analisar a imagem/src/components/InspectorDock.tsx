import React, { useMemo, useState } from 'react';
import {
  EntityMaterial,
  EntityTransform,
  RenderSettings,
  SceneEntity,
  ShadingMode,
  ToneMappingMode,
} from '../engine/types';
import { AVAILABLE_BEVY_COMPONENTS } from '../engine/defaultProject';
import { canReparentEntity } from '../engine/engineLogic';
import { EntityKindIcon } from './VorbeIcons';
import {
  ChevronDown,
  ChevronRight,
  GitBranch,
  Plus,
  RotateCcw,
  Trash2,
} from 'lucide-react';

interface InspectorDockProps {
  entity: SceneEntity | null;
  allEntities: SceneEntity[];
  renderSettings: RenderSettings;
  translateSnap: number;
  onUpdateTransform: (entityId: string, partial: Partial<EntityTransform>) => void;
  onUpdateMaterial: (entityId: string, partial: Partial<EntityMaterial>) => void;
  onRenameEntity: (entityId: string, name: string) => void;
  onReparentEntity: (entityId: string, newParentId: string) => void;
  onToggleVisible: (entityId: string) => void;
  onDeleteEntity: (entityId: string) => void;
  onAddComponent: (
    entityId: string,
    comp: { name: string; modulePath: string; fields: Record<string, string | number | boolean> },
  ) => void;
  onRemoveComponent: (entityId: string, componentId: string) => void;
  onUpdateRender: (partial: Partial<RenderSettings>) => void;
}

const AXIS_STYLES = {
  x: { label: 'X', color: 'text-[#eb6b6b]' },
  y: { label: 'Y', color: 'text-[#73c979]' },
  z: { label: 'Z', color: 'text-[#67a7f2]' },
} as const;

export const InspectorDock: React.FC<InspectorDockProps> = ({
  entity,
  allEntities,
  renderSettings,
  translateSnap,
  onUpdateTransform,
  onUpdateMaterial,
  onRenameEntity,
  onReparentEntity,
  onToggleVisible,
  onDeleteEntity,
  onAddComponent,
  onRemoveComponent,
  onUpdateRender,
}) => {
  const [rightTab, setRightTab] = useState<'inspetor' | 'render'>('inspetor');
  const [transformOpen, setTransformOpen] = useState(true);
  const [materialOpen, setMaterialOpen] = useState(true);
  const [componentsOpen, setComponentsOpen] = useState(true);
  const [selectedCompTemplate, setSelectedCompTemplate] = useState(
    AVAILABLE_BEVY_COMPONENTS[0].name,
  );

  const validParents = useMemo(() => {
    if (!entity || entity.id === 'ent-root') return [];
    return allEntities.filter(
      (candidate) =>
        candidate.id === entity.parentId ||
        canReparentEntity(allEntities, entity.id, candidate.id),
    );
  }, [allEntities, entity]);

  const childCount = useMemo(() => {
    if (!entity) return 0;
    return allEntities.filter((e) => e.parentId === entity.id).length;
  }, [allEntities, entity]);

  const handleVecChange = (
    field: keyof EntityTransform,
    axis: 'x' | 'y' | 'z',
    rawValue: string,
  ) => {
    if (!entity) return;
    const parsed = parseFloat(rawValue);
    if (Number.isNaN(parsed)) return;
    onUpdateTransform(entity.id, {
      [field]: {
        ...entity.transform[field],
        [axis]: parsed,
      },
    });
  };

  const handleResetTransform = () => {
    if (!entity) return;
    onUpdateTransform(entity.id, {
      translation: { x: 0, y: 0, z: 0 },
      rotation: { x: 0, y: 0, z: 0 },
      scale: { x: 1, y: 1, z: 1 },
    });
  };

  const handleAddComponentSubmit = () => {
    if (!entity) return;
    const tpl = AVAILABLE_BEVY_COMPONENTS.find((c) => c.name === selectedCompTemplate);
    if (!tpl) return;
    onAddComponent(entity.id, {
      name: tpl.name,
      modulePath: tpl.modulePath,
      fields: { ...tpl.defaultFields },
    });
  };

  return (
    <aside className="w-full bg-[#212630] flex flex-col h-full overflow-hidden">
      {/* Top tab switch: Inspetor | Render Rápido */}
      <div className="flex items-center bg-[#252b36] border-b border-[#323a49] px-2 pt-1.5 gap-1">
        <button
          type="button"
          onClick={() => setRightTab('inspetor')}
          className={`px-3 py-1.5 text-xs font-medium rounded-t transition-colors whitespace-nowrap ${
            rightTab === 'inspetor'
              ? 'bg-[#212630] text-white border-t border-x border-[#323a49]'
              : 'text-[#8e9bb2] hover:text-white'
          }`}
        >
          Inspetor
        </button>
        <button
          type="button"
          onClick={() => setRightTab('render')}
          className={`px-3 py-1.5 text-xs font-medium rounded-t transition-colors whitespace-nowrap ${
            rightTab === 'render'
              ? 'bg-[#212630] text-white border-t border-x border-[#323a49]'
              : 'text-[#8e9bb2] hover:text-white'
          }`}
        >
          Render Rápido
        </button>
      </div>

      {rightTab === 'inspetor' ? (
        !entity ? (
          <div className="flex-1 flex flex-col items-center justify-center p-6 text-center">
            <p className="text-xs font-medium text-[#c8d2e2]">Nenhuma entidade selecionada</p>
            <p className="text-[11px] text-[#8592a8] mt-1">
              Selecione um nó na Árvore de Cena ou clique em um objeto no Viewport.
            </p>
          </div>
        ) : (
          <div className="flex-1 overflow-y-auto divide-y divide-[#2d3544]">
            {/* Entity Header + Parent Hierarchy Selector */}
            <div className="p-3 space-y-2.5">
              <div className="flex items-center gap-2">
                <EntityKindIcon kind={entity.kind} className="w-5 h-5" />
                <input
                  type="text"
                  value={entity.name}
                  onChange={(e) => onRenameEntity(entity.id, e.target.value)}
                  aria-label="Nome da entidade selecionada"
                  className="flex-1 bg-[#1a1f28] border border-[#303847] focus:border-[#478cbf] focus:outline-none rounded px-2 py-1 text-xs font-semibold text-white min-w-0"
                />
                {entity.id !== 'ent-root' && (
                  <button
                    type="button"
                    onClick={() => onDeleteEntity(entity.id)}
                    aria-label={`Remover entidade ${entity.name}`}
                    title="Remover entidade e filhos"
                    className="p-1.5 text-[#909cb2] hover:text-[#eb6b6b] hover:bg-[#2b232a] rounded transition-colors"
                  >
                    <Trash2 className="w-3.5 h-3.5" />
                  </button>
                )}
              </div>

              <div className="flex items-center justify-between text-[11px] text-[#929eb3]">
                <span className="font-mono">
                  {entity.bevyId} · {entity.kind}
                  {childCount > 0 ? ` · ${childCount} ${childCount === 1 ? 'filho' : 'filhos'}` : ''}
                </span>
                <label className="flex items-center gap-1.5 cursor-pointer text-[#d0d8e6]">
                  <input
                    type="checkbox"
                    checked={entity.visible}
                    onChange={() => onToggleVisible(entity.id)}
                    className="accent-[#478cbf] rounded"
                  />
                  <span>Visível</span>
                </label>
              </div>

              {/* Hierarchy Reparent Control */}
              {entity.id !== 'ent-root' && (
                <div className="flex items-center gap-2 pt-0.5">
                  <label
                    htmlFor="inspector-parent-select"
                    className="flex items-center gap-1 text-[11px] text-[#9aa7bd] whitespace-nowrap shrink-0"
                  >
                    <GitBranch className="w-3 h-3 text-[#69aee0]" />
                    <span>Pai</span>
                  </label>
                  <select
                    id="inspector-parent-select"
                    value={entity.parentId ?? 'ent-root'}
                    onChange={(e) => onReparentEntity(entity.id, e.target.value)}
                    aria-label="Entidade pai na hierarquia"
                    className="flex-1 bg-[#191e27] border border-[#303847] focus:border-[#478cbf] focus:outline-none rounded px-2 py-1 text-[11px] font-mono text-[#dce3ef] min-w-0"
                  >
                    {validParents.map((p) => (
                      <option key={p.id} value={p.id}>
                        {p.name} ({p.bevyId})
                      </option>
                    ))}
                  </select>
                </div>
              )}
            </div>

            {/* Transform Section */}
            <div className="p-3">
              <div className="flex items-center justify-between mb-2">
                <button
                  type="button"
                  onClick={() => setTransformOpen((v) => !v)}
                  className="flex items-center gap-1 text-xs font-semibold text-[#dce3ef] hover:text-white"
                >
                  {transformOpen ? (
                    <ChevronDown className="w-3.5 h-3.5 text-[#8a97ae]" />
                  ) : (
                    <ChevronRight className="w-3.5 h-3.5 text-[#8a97ae]" />
                  )}
                  <span>
                    Transform{entity.parentId && entity.parentId !== 'ent-root' ? ' (Local)' : ''}
                  </span>
                </button>
                <button
                  type="button"
                  onClick={handleResetTransform}
                  aria-label="Resetar Transform da entidade"
                  title="Resetar Transform"
                  className="p-1 text-[#8a97ae] hover:text-white rounded"
                >
                  <RotateCcw className="w-3 h-3" />
                </button>
              </div>

              {transformOpen && (
                <div className="space-y-2.5">
                  {(
                    [
                      { key: 'translation', label: 'Translação', step: translateSnap },
                      { key: 'rotation', label: 'Rotação (°)', step: 5 },
                      { key: 'scale', label: 'Escala', step: 0.1 },
                    ] as const
                  ).map((row) => (
                    <div key={row.key} className="space-y-1">
                      <span className="text-[11px] text-[#9aa7bd]">{row.label}</span>
                      <div className="grid grid-cols-3 gap-1.5">
                        {(['x', 'y', 'z'] as const).map((axis) => (
                          <label
                            key={axis}
                            className="flex items-center bg-[#191e27] border border-[#303847] focus-within:border-[#478cbf] rounded px-1.5 py-1 gap-1"
                          >
                            <span
                              className={`text-[10px] font-mono font-semibold ${AXIS_STYLES[axis].color}`}
                            >
                              {AXIS_STYLES[axis].label}
                            </span>
                            <input
                              type="number"
                              step={row.step}
                              aria-label={`${row.label} ${AXIS_STYLES[axis].label}`}
                              value={entity.transform[row.key][axis]}
                              onChange={(e) => handleVecChange(row.key, axis, e.target.value)}
                              className="w-full bg-transparent text-[11px] font-mono tabular-nums text-[#e6ebf4] focus:outline-none text-right"
                            />
                          </label>
                        ))}
                      </div>
                    </div>
                  ))}
                </div>
              )}
            </div>

            {/* PBR Material Section */}
            {entity.material && (
              <div className="p-3">
                <button
                  type="button"
                  onClick={() => setMaterialOpen((v) => !v)}
                  className="flex items-center gap-1 text-xs font-semibold text-[#dce3ef] hover:text-white mb-2"
                >
                  {materialOpen ? (
                    <ChevronDown className="w-3.5 h-3.5 text-[#8a97ae]" />
                  ) : (
                    <ChevronRight className="w-3.5 h-3.5 text-[#8a97ae]" />
                  )}
                  <span>StandardMaterial (PBR)</span>
                </button>

                {materialOpen && (
                  <div className="space-y-2.5 text-xs">
                    <div className="flex items-center justify-between gap-2">
                      <label htmlFor="mat-base-color" className="text-[11px] text-[#9aa7bd]">
                        Cor Albedo
                      </label>
                      <div className="flex items-center gap-2">
                        <span className="text-[11px] font-mono text-[#c8d2e2]">
                          {entity.material.baseColor}
                        </span>
                        <input
                          id="mat-base-color"
                          type="color"
                          value={entity.material.baseColor}
                          onChange={(e) =>
                            onUpdateMaterial(entity.id, { baseColor: e.target.value })
                          }
                          className="w-6 h-5 rounded border border-[#3a4457] bg-transparent cursor-pointer"
                        />
                      </div>
                    </div>

                    <div className="space-y-1">
                      <div className="flex justify-between text-[11px]">
                        <label htmlFor="mat-roughness" className="text-[#9aa7bd]">
                          Rugosidade
                        </label>
                        <span className="font-mono tabular-nums text-[#dce3ef]">
                          {entity.material.roughness.toFixed(2)}
                        </span>
                      </div>
                      <input
                        id="mat-roughness"
                        type="range"
                        min={0.05}
                        max={1}
                        step={0.02}
                        value={entity.material.roughness}
                        onChange={(e) =>
                          onUpdateMaterial(entity.id, { roughness: parseFloat(e.target.value) })
                        }
                        className="w-full accent-[#478cbf]"
                      />
                    </div>

                    <div className="space-y-1">
                      <div className="flex justify-between text-[11px]">
                        <label htmlFor="mat-metalness" className="text-[#9aa7bd]">
                          Metalicidade
                        </label>
                        <span className="font-mono tabular-nums text-[#dce3ef]">
                          {entity.material.metalness.toFixed(2)}
                        </span>
                      </div>
                      <input
                        id="mat-metalness"
                        type="range"
                        min={0}
                        max={1}
                        step={0.02}
                        value={entity.material.metalness}
                        onChange={(e) =>
                          onUpdateMaterial(entity.id, { metalness: parseFloat(e.target.value) })
                        }
                        className="w-full accent-[#478cbf]"
                      />
                    </div>

                    <div className="flex items-center justify-between gap-2">
                      <label htmlFor="mat-emissive-color" className="text-[11px] text-[#9aa7bd]">
                        Cor Emissiva
                      </label>
                      <div className="flex items-center gap-2">
                        <span className="text-[11px] font-mono text-[#c8d2e2]">
                          {entity.material.emissiveIntensity.toFixed(1)}x
                        </span>
                        <input
                          id="mat-emissive-color"
                          type="color"
                          value={entity.material.emissiveColor}
                          onChange={(e) =>
                            onUpdateMaterial(entity.id, { emissiveColor: e.target.value })
                          }
                          className="w-6 h-5 rounded border border-[#3a4457] bg-transparent cursor-pointer"
                        />
                      </div>
                    </div>

                    <input
                      aria-label="Intensidade emissiva"
                      type="range"
                      min={0}
                      max={3}
                      step={0.1}
                      value={entity.material.emissiveIntensity}
                      onChange={(e) =>
                        onUpdateMaterial(entity.id, {
                          emissiveIntensity: parseFloat(e.target.value),
                        })
                      }
                      className="w-full accent-[#e06c38]"
                    />
                  </div>
                )}
              </div>
            )}

            {/* Bevy ECS Components */}
            <div className="p-3">
              <button
                type="button"
                onClick={() => setComponentsOpen((v) => !v)}
                className="flex items-center gap-1 text-xs font-semibold text-[#dce3ef] hover:text-white mb-2"
              >
                {componentsOpen ? (
                  <ChevronDown className="w-3.5 h-3.5 text-[#8a97ae]" />
                ) : (
                  <ChevronRight className="w-3.5 h-3.5 text-[#8a97ae]" />
                )}
                <span>Componentes Bevy ({entity.components.length})</span>
              </button>

              {componentsOpen && (
                <div className="space-y-2">
                  {entity.components.map((comp) => (
                    <div
                      key={comp.id}
                      className="bg-[#1b2029] border border-[#2f3746] rounded p-2 space-y-1"
                    >
                      <div className="flex items-center justify-between gap-2">
                        <span className="text-xs font-medium text-[#e2e7f0] truncate">
                          {comp.name}
                        </span>
                        <button
                          type="button"
                          onClick={() => onRemoveComponent(entity.id, comp.id)}
                          aria-label={`Remover componente ${comp.name}`}
                          className="text-[#7c889e] hover:text-[#eb6b6b] p-0.5"
                        >
                          <Trash2 className="w-3 h-3" />
                        </button>
                      </div>
                      <p className="text-[10px] font-mono text-[#7c89a0] truncate">
                        {comp.modulePath}
                      </p>
                      <div className="pt-1 space-y-0.5">
                        {Object.entries(comp.fields).map(([k, v]) => (
                          <div
                            key={k}
                            className="flex items-center justify-between text-[11px] font-mono"
                          >
                            <span className="text-[#919eb5]">{k}</span>
                            <span className="text-[#dce3ef] tabular-nums">{String(v)}</span>
                          </div>
                        ))}
                      </div>
                    </div>
                  ))}

                  {/* Attach new Bevy Component */}
                  <div className="flex items-center gap-1.5 pt-1">
                    <select
                      value={selectedCompTemplate}
                      onChange={(e) => setSelectedCompTemplate(e.target.value)}
                      aria-label="Escolher componente Bevy para anexar"
                      className="flex-1 bg-[#191e27] border border-[#303847] rounded px-2 py-1.5 text-[11px] text-[#dce3ef] focus:border-[#478cbf] focus:outline-none min-w-0"
                    >
                      {AVAILABLE_BEVY_COMPONENTS.map((c) => (
                        <option key={c.name} value={c.name}>
                          {c.name}
                        </option>
                      ))}
                    </select>
                    <button
                      type="button"
                      onClick={handleAddComponentSubmit}
                      className="flex items-center gap-1 px-2.5 py-1.5 text-[11px] font-medium bg-[#2e3545] hover:bg-[#3a4356] border border-[#3e485c] text-white rounded whitespace-nowrap shrink-0"
                    >
                      <Plus className="w-3 h-3 text-[#478cbf]" />
                      <span>Anexar</span>
                    </button>
                  </div>
                </div>
              )}
            </div>
          </div>
        )
      ) : (
        /* Quick Render Controls Tab */
        <div className="flex-1 overflow-y-auto p-3 space-y-4 text-xs">
          <div className="space-y-1.5">
            <label htmlFor="quick-tonemap" className="text-[11px] text-[#9aa7bd]">
              Tone Mapping
            </label>
            <select
              id="quick-tonemap"
              value={renderSettings.toneMapping}
              onChange={(e) =>
                onUpdateRender({ toneMapping: e.target.value as ToneMappingMode })
              }
              className="w-full bg-[#191e27] border border-[#303847] rounded px-2.5 py-1.5 text-xs text-[#e2e7f0]"
            >
              <option value="ACESFilmic">ACESFilmic (Cinematográfico)</option>
              <option value="Reinhard">Reinhard</option>
              <option value="Cineon">Cineon</option>
              <option value="Linear">Linear (Cru)</option>
            </select>
          </div>

          <div className="space-y-1">
            <div className="flex justify-between text-[11px]">
              <label htmlFor="quick-exposure" className="text-[#9aa7bd]">
                Exposição
              </label>
              <span className="font-mono tabular-nums text-[#e2e7f0]">
                {renderSettings.exposure.toFixed(2)}
              </span>
            </div>
            <input
              id="quick-exposure"
              type="range"
              min={0.4}
              max={2.2}
              step={0.04}
              value={renderSettings.exposure}
              onChange={(e) => onUpdateRender({ exposure: parseFloat(e.target.value) })}
              className="w-full accent-[#478cbf]"
            />
          </div>

          <div className="space-y-1.5">
            <span className="text-[11px] text-[#9aa7bd]">Modo de Sombreamento</span>
            <div className="grid grid-cols-2 gap-1.5">
              {(
                [
                  { id: 'pbr', label: 'PBR Completo' },
                  { id: 'wireframe', label: 'Wireframe' },
                  { id: 'normals', label: 'Normais' },
                  { id: 'unlit', label: 'Sem Luz' },
                ] as Array<{ id: ShadingMode; label: string }>
              ).map((m) => (
                <button
                  key={m.id}
                  type="button"
                  onClick={() => onUpdateRender({ shadingMode: m.id })}
                  className={`px-2 py-1.5 rounded text-[11px] border transition-colors ${
                    renderSettings.shadingMode === m.id
                      ? 'bg-[#478cbf]/25 border-[#478cbf] text-white font-medium'
                      : 'bg-[#1a1f28] border-[#303847] text-[#9aa7bd] hover:text-white'
                  }`}
                >
                  {m.label}
                </button>
              ))}
            </div>
          </div>

          <div className="space-y-2 pt-2 border-t border-[#2d3544]">
            <label className="flex items-center justify-between text-[11px] text-[#d5dceb] cursor-pointer">
              <span>Sombras Direcionais</span>
              <input
                type="checkbox"
                checked={renderSettings.shadowsEnabled}
                onChange={(e) => onUpdateRender({ shadowsEnabled: e.target.checked })}
                className="accent-[#478cbf]"
              />
            </label>
            <label className="flex items-center justify-between text-[11px] text-[#d5dceb] cursor-pointer">
              <span>Bloom / Emissão HDR</span>
              <input
                type="checkbox"
                checked={renderSettings.bloomEnabled}
                onChange={(e) => onUpdateRender({ bloomEnabled: e.target.checked })}
                className="accent-[#478cbf]"
              />
            </label>
            <label className="flex items-center justify-between text-[11px] text-[#d5dceb] cursor-pointer">
              <span>Neblina Atmosférica</span>
              <input
                type="checkbox"
                checked={renderSettings.fogEnabled}
                onChange={(e) => onUpdateRender({ fogEnabled: e.target.checked })}
                className="accent-[#478cbf]"
              />
            </label>
          </div>
        </div>
      )}
    </aside>
  );
};
