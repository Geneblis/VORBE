import React from 'react';
import {
  AnimationClip,
  EntityTransform,
  PresentMode,
  RenderSettings,
  SceneEntity,
  ShadingMode,
  ToneMappingMode,
  WgpuBackend,
} from '../engine/types';
import { Viewport3D } from './Viewport3D';
import { RotateCcw } from 'lucide-react';

interface RenderWorkspaceProps {
  entities: SceneEntity[];
  selectedEntityId: string | null;
  renderSettings: RenderSettings;
  activeClip: AnimationClip | undefined;
  isPlaying: boolean;
  animationTime: number;
  onSelectEntity: (id: string | null) => void;
  onTransformCommit: (entityId: string, transform: EntityTransform) => void;
  onUpdateRender: (partial: Partial<RenderSettings>) => void;
  onResetRender: () => void;
}

export const RenderWorkspace: React.FC<RenderWorkspaceProps> = ({
  entities,
  selectedEntityId,
  renderSettings,
  activeClip,
  isPlaying,
  animationTime,
  onSelectEntity,
  onTransformCommit,
  onUpdateRender,
  onResetRender,
}) => {
  return (
    <div className="w-full h-full grid grid-cols-12 overflow-hidden bg-[#1b1f27]">
      {/* Left: Comprehensive Bevy Render & WGPU Settings */}
      <div className="col-span-12 lg:col-span-5 bg-[#212630] border-r border-[#323a49] flex flex-col min-h-0 overflow-hidden">
        <div className="px-4 py-2.5 bg-[#252b36] border-b border-[#323a49] flex items-center justify-between">
          <div>
            <h2 className="text-xs font-semibold text-white">
              Configurações de Renderização · Bevy WGPU
            </h2>
            <p className="text-[11px] text-[#8d9ab0]">
              Alterações refletem ao vivo no viewport e em vorbe.toml
            </p>
          </div>
          <button
            type="button"
            onClick={onResetRender}
            className="flex items-center gap-1 px-2 py-1 text-[11px] text-[#c8d2e2] hover:text-white bg-[#2c3442] rounded border border-[#3a4558] whitespace-nowrap"
          >
            <RotateCcw className="w-3 h-3" />
            <span>Padrão</span>
          </button>
        </div>

        <div className="flex-1 overflow-y-auto p-4 space-y-5 text-xs">
          {/* Pipeline WGPU */}
          <section className="space-y-2.5">
            <h3 className="text-xs font-semibold text-[#dce3ef] border-b border-[#2e3645] pb-1">
              Backend Gráfico (WgpuSettings)
            </h3>
            <div className="grid grid-cols-2 gap-3">
              <label className="space-y-1">
                <span className="text-[11px] text-[#9aa7bd] block">API Gráfica</span>
                <select
                  value={renderSettings.wgpuBackend}
                  onChange={(e) =>
                    onUpdateRender({ wgpuBackend: e.target.value as WgpuBackend })
                  }
                  className="w-full bg-[#1a1f28] border border-[#323a49] rounded px-2.5 py-1.5 text-xs text-white"
                >
                  <option value="Vulkan">Vulkan</option>
                  <option value="DX12">DirectX 12</option>
                  <option value="Metal">Metal</option>
                  <option value="WebGPU">WebGPU</option>
                </select>
              </label>

              <label className="space-y-1">
                <span className="text-[11px] text-[#9aa7bd] block">PresentMode</span>
                <select
                  value={renderSettings.presentMode}
                  onChange={(e) =>
                    onUpdateRender({ presentMode: e.target.value as PresentMode })
                  }
                  className="w-full bg-[#1a1f28] border border-[#323a49] rounded px-2.5 py-1.5 text-xs text-white"
                >
                  <option value="AutoVsync">AutoVsync</option>
                  <option value="Mailbox">Mailbox</option>
                  <option value="Fifo">Fifo</option>
                  <option value="Immediate">Immediate</option>
                </select>
              </label>
            </div>

            <div className="grid grid-cols-2 gap-3">
              <label className="space-y-1">
                <span className="text-[11px] text-[#9aa7bd] block">Amostragem MSAA</span>
                <select
                  value={renderSettings.msaa}
                  onChange={(e) =>
                    onUpdateRender({ msaa: Number(e.target.value) as 1 | 2 | 4 | 8 })
                  }
                  className="w-full bg-[#1a1f28] border border-[#323a49] rounded px-2.5 py-1.5 text-xs font-mono text-white"
                >
                  <option value={1}>Desligado (1x)</option>
                  <option value={2}>MSAA 2x</option>
                  <option value={4}>MSAA 4x</option>
                  <option value={8}>MSAA 8x</option>
                </select>
              </label>

              <label className="space-y-1">
                <span className="text-[11px] text-[#9aa7bd] block">Mapa de Sombras</span>
                <select
                  value={renderSettings.shadowMapSize}
                  onChange={(e) =>
                    onUpdateRender({
                      shadowMapSize: Number(e.target.value) as 512 | 1024 | 2048,
                    })
                  }
                  className="w-full bg-[#1a1f28] border border-[#323a49] rounded px-2.5 py-1.5 text-xs font-mono text-white"
                >
                  <option value={512}>512 × 512</option>
                  <option value={1024}>1024 × 1024</option>
                  <option value={2048}>2048 × 2048</option>
                </select>
              </label>
            </div>
          </section>

          {/* Pós-processamento e Cor */}
          <section className="space-y-3">
            <h3 className="text-xs font-semibold text-[#dce3ef] border-b border-[#2e3645] pb-1">
              Cor, Câmera HDR e Pós-Processamento
            </h3>

            <div className="grid grid-cols-2 gap-3">
              <label className="space-y-1">
                <span className="text-[11px] text-[#9aa7bd] block">Tone Mapping</span>
                <select
                  value={renderSettings.toneMapping}
                  onChange={(e) =>
                    onUpdateRender({ toneMapping: e.target.value as ToneMappingMode })
                  }
                  className="w-full bg-[#1a1f28] border border-[#323a49] rounded px-2.5 py-1.5 text-xs text-white"
                >
                  <option value="ACESFilmic">ACESFilmic</option>
                  <option value="Reinhard">Reinhard</option>
                  <option value="Cineon">Cineon</option>
                  <option value="Linear">Linear</option>
                </select>
              </label>

              <label className="space-y-1">
                <span className="text-[11px] text-[#9aa7bd] block">Visualização</span>
                <select
                  value={renderSettings.shadingMode}
                  onChange={(e) =>
                    onUpdateRender({ shadingMode: e.target.value as ShadingMode })
                  }
                  className="w-full bg-[#1a1f28] border border-[#323a49] rounded px-2.5 py-1.5 text-xs text-white"
                >
                  <option value="pbr">PBR Completo</option>
                  <option value="wireframe">Wireframe</option>
                  <option value="normals">Normais de Superfície</option>
                  <option value="unlit">Sem Iluminação</option>
                </select>
              </label>
            </div>

            <div className="space-y-1">
              <div className="flex justify-between text-[11px]">
                <label htmlFor="render-exposure" className="text-[#9aa7bd]">
                  Exposição (EV)
                </label>
                <span className="font-mono tabular-nums text-white">
                  {renderSettings.exposure.toFixed(2)}
                </span>
              </div>
              <input
                id="render-exposure"
                type="range"
                min={0.4}
                max={2.2}
                step={0.04}
                value={renderSettings.exposure}
                onChange={(e) => onUpdateRender({ exposure: parseFloat(e.target.value) })}
                className="w-full accent-[#478cbf]"
              />
            </div>

            <div className="space-y-1">
              <div className="flex justify-between text-[11px]">
                <label htmlFor="render-ambient" className="text-[#9aa7bd]">
                  Iluminação Ambiente (Hemisphere)
                </label>
                <span className="font-mono tabular-nums text-white">
                  {renderSettings.ambientIntensity.toFixed(2)}
                </span>
              </div>
              <input
                id="render-ambient"
                type="range"
                min={0.15}
                max={1.6}
                step={0.05}
                value={renderSettings.ambientIntensity}
                onChange={(e) =>
                  onUpdateRender({ ambientIntensity: parseFloat(e.target.value) })
                }
                className="w-full accent-[#478cbf]"
              />
            </div>

            <div className="space-y-1">
              <div className="flex justify-between text-[11px]">
                <label htmlFor="render-bloom" className="text-[#9aa7bd]">
                  Intensidade de Bloom HDR
                </label>
                <span className="font-mono tabular-nums text-white">
                  {renderSettings.bloomIntensity.toFixed(2)}
                </span>
              </div>
              <input
                id="render-bloom"
                type="range"
                min={0}
                max={1.8}
                step={0.05}
                value={renderSettings.bloomIntensity}
                onChange={(e) =>
                  onUpdateRender({ bloomIntensity: parseFloat(e.target.value) })
                }
                className="w-full accent-[#e06c38]"
              />
            </div>
          </section>

          {/* Atmosfera & Neblina */}
          <section className="space-y-2.5">
            <h3 className="text-xs font-semibold text-[#dce3ef] border-b border-[#2e3645] pb-1">
              Atmosfera e Neblina (DistanceFog)
            </h3>

            <div className="flex items-center justify-between">
              <label className="flex items-center gap-2 text-xs text-[#d5dceb] cursor-pointer">
                <input
                  type="checkbox"
                  checked={renderSettings.fogEnabled}
                  onChange={(e) => onUpdateRender({ fogEnabled: e.target.checked })}
                  className="accent-[#478cbf]"
                />
                <span>Habilitar Neblina Exponencial</span>
              </label>

              <div className="flex items-center gap-2">
                <span className="text-[11px] font-mono text-[#9aa7bd]">
                  {renderSettings.fogColor}
                </span>
                <input
                  type="color"
                  aria-label="Cor da neblina atmosférica"
                  value={renderSettings.fogColor}
                  onChange={(e) => onUpdateRender({ fogColor: e.target.value })}
                  className="w-6 h-5 rounded border border-[#3a4558] bg-transparent cursor-pointer"
                />
              </div>
            </div>

            <div className="space-y-1">
              <div className="flex justify-between text-[11px]">
                <label htmlFor="render-fog-density" className="text-[#9aa7bd]">
                  Densidade da Neblina
                </label>
                <span className="font-mono tabular-nums text-white">
                  {renderSettings.fogDensity.toFixed(3)}
                </span>
              </div>
              <input
                id="render-fog-density"
                type="range"
                min={0.005}
                max={0.09}
                step={0.003}
                value={renderSettings.fogDensity}
                onChange={(e) => onUpdateRender({ fogDensity: parseFloat(e.target.value) })}
                className="w-full accent-[#478cbf]"
              />
            </div>
          </section>
        </div>
      </div>

      {/* Right: Live 3D Preview reflecting every render setting */}
      <div className="hidden lg:block lg:col-span-7 h-full min-h-0">
        <Viewport3D
          entities={entities}
          selectedEntityId={selectedEntityId}
          renderSettings={renderSettings}
          activeClip={activeClip}
          isPlaying={isPlaying}
          animationTime={animationTime}
          onSelectEntity={onSelectEntity}
          onTransformCommit={onTransformCommit}
          onChangeShading={(mode) => onUpdateRender({ shadingMode: mode })}
          onToggleGrid={() => onUpdateRender({ showGrid: !renderSettings.showGrid })}
          onToggleGizmos={() => onUpdateRender({ showGizmos: !renderSettings.showGizmos })}
          compact
        />
      </div>
    </div>
  );
};
