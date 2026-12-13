import React from 'react';
import {
  AccentPreset,
  EditorSettings,
  ExternalCodeEditor,
  UiDensity,
} from '../engine/types';
import { RotateCcw, Settings, X } from 'lucide-react';

interface EditorSettingsModalProps {
  open: boolean;
  settings: EditorSettings;
  onClose: () => void;
  onUpdateSettings: (partial: Partial<EditorSettings>) => void;
  onResetLayout: () => void;
  onResetProject: () => void;
}

export const EditorSettingsModal: React.FC<EditorSettingsModalProps> = ({
  open,
  settings,
  onClose,
  onUpdateSettings,
  onResetLayout,
  onResetProject,
}) => {
  if (!open) return null;

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/65 p-4"
      role="dialog"
      aria-modal="true"
      aria-labelledby="editor-settings-title"
      onClick={onClose}
    >
      <div
        className="w-full max-w-lg bg-[#212630] border border-[#3a4457] rounded-lg shadow-2xl overflow-hidden text-xs"
        onClick={(e) => e.stopPropagation()}
      >
        {/* Header */}
        <div className="px-4 py-3 bg-[#252b36] border-b border-[#323a49] flex items-center justify-between">
          <div className="flex items-center gap-2">
            <Settings className="w-4 h-4 text-[#e06c38]" />
            <h2 id="editor-settings-title" className="text-sm font-semibold text-white">
              Configurações do Editor VORBE
            </h2>
          </div>
          <button
            type="button"
            onClick={onClose}
            aria-label="Fechar configurações do editor"
            className="p-1 text-[#9aa7bd] hover:text-white rounded hover:bg-[#313a4a]"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        {/* Body */}
        <div className="p-4 space-y-5 max-h-[75vh] overflow-y-auto">
          {/* Aparência e Layout */}
          <section className="space-y-3">
            <h3 className="text-xs font-semibold text-[#dce3ef] border-b border-[#2e3645] pb-1">
              Aparência e Layout
            </h3>

            <div className="grid grid-cols-2 gap-3">
              <label className="space-y-1">
                <span className="text-[11px] text-[#9aa7bd] block">Cor de Destaque</span>
                <select
                  value={settings.accentPreset}
                  onChange={(e) =>
                    onUpdateSettings({ accentPreset: e.target.value as AccentPreset })
                  }
                  className="w-full bg-[#1a1f28] border border-[#323a49] rounded px-2.5 py-1.5 text-xs text-white"
                >
                  <option value="godot-blue">Azul Godot (#478cbf)</option>
                  <option value="rust-copper">Cobre Rust (#e06c38)</option>
                  <option value="emerald">Esmeralda (#3ba578)</option>
                </select>
              </label>

              <label className="space-y-1">
                <span className="text-[11px] text-[#9aa7bd] block">Densidade dos Painéis</span>
                <select
                  value={settings.uiDensity}
                  onChange={(e) =>
                    onUpdateSettings({ uiDensity: e.target.value as UiDensity })
                  }
                  className="w-full bg-[#1a1f28] border border-[#323a49] rounded px-2.5 py-1.5 text-xs text-white"
                >
                  <option value="compacto">Compacto</option>
                  <option value="padrao">Padrão</option>
                  <option value="confortavel">Confortável</option>
                </select>
              </label>
            </div>

            <div className="flex items-center justify-between pt-1">
              <span className="text-[11px] text-[#b8c3d6]">
                Restaurar largura e altura padrão das janelas
              </span>
              <button
                type="button"
                onClick={onResetLayout}
                className="flex items-center gap-1 px-2.5 py-1 text-[11px] bg-[#2a3240] hover:bg-[#354053] border border-[#3e4a60] text-white rounded whitespace-nowrap"
              >
                <RotateCcw className="w-3 h-3" />
                <span>Restaurar Painéis</span>
              </button>
            </div>
          </section>

          {/* Viewport e Scripts Externos */}
          <section className="space-y-3">
            <h3 className="text-xs font-semibold text-[#dce3ef] border-b border-[#2e3645] pb-1">
              Viewport e Editor Externo de Rust
            </h3>

            <div className="grid grid-cols-2 gap-3">
              <label className="space-y-1">
                <span className="text-[11px] text-[#9aa7bd] block">Editor Externo (.rs)</span>
                <select
                  value={settings.externalEditor}
                  onChange={(e) =>
                    onUpdateSettings({ externalEditor: e.target.value as ExternalCodeEditor })
                  }
                  className="w-full bg-[#1a1f28] border border-[#323a49] rounded px-2.5 py-1.5 text-xs text-white"
                >
                  <option value="VS Code">VS Code</option>
                  <option value="Zed">Zed</option>
                  <option value="Neovim">Neovim</option>
                  <option value="Helix">Helix</option>
                  <option value="RustRover">RustRover</option>
                </select>
              </label>

              <label className="space-y-1">
                <span className="text-[11px] text-[#9aa7bd] block">Passo de Translação (m)</span>
                <select
                  value={settings.translateSnap}
                  onChange={(e) =>
                    onUpdateSettings({ translateSnap: parseFloat(e.target.value) })
                  }
                  className="w-full bg-[#1a1f28] border border-[#323a49] rounded px-2.5 py-1.5 text-xs font-mono text-white"
                >
                  <option value={0.05}>0.05 m</option>
                  <option value={0.1}>0.10 m</option>
                  <option value={0.25}>0.25 m</option>
                  <option value={0.5}>0.50 m</option>
                  <option value={1.0}>1.00 m</option>
                </select>
              </label>
            </div>

            <div className="space-y-2 pt-1">
              <label className="flex items-center justify-between text-xs text-[#d5dceb] cursor-pointer">
                <span>Mostrar barra de leitura no rodapé do Viewport 3D</span>
                <input
                  type="checkbox"
                  checked={settings.showViewportReadout}
                  onChange={(e) =>
                    onUpdateSettings({ showViewportReadout: e.target.checked })
                  }
                  className="accent-[#478cbf]"
                />
              </label>

              <label className="flex items-center justify-between text-xs text-[#d5dceb] cursor-pointer">
                <span>Salvar alterações automaticamente no navegador</span>
                <input
                  type="checkbox"
                  checked={settings.autosaveLocal}
                  onChange={(e) => onUpdateSettings({ autosaveLocal: e.target.checked })}
                  className="accent-[#478cbf]"
                />
              </label>
            </div>
          </section>

          {/* Atalhos */}
          <section className="space-y-2">
            <h3 className="text-xs font-semibold text-[#dce3ef] border-b border-[#2e3645] pb-1">
              Atalhos do Viewport 3D
            </h3>
            <div className="grid grid-cols-2 gap-x-4 gap-y-1 text-[11px] text-[#9aa7bd]">
              <div className="flex justify-between">
                <span>Selecionar</span>
                <span className="font-mono text-[#e2e7f0]">Q</span>
              </div>
              <div className="flex justify-between">
                <span>Mover (Gizmo)</span>
                <span className="font-mono text-[#e2e7f0]">W</span>
              </div>
              <div className="flex justify-between">
                <span>Rotacionar</span>
                <span className="font-mono text-[#e2e7f0]">E</span>
              </div>
              <div className="flex justify-between">
                <span>Escalar</span>
                <span className="font-mono text-[#e2e7f0]">R</span>
              </div>
              <div className="flex justify-between">
                <span>Focar Seleção</span>
                <span className="font-mono text-[#e2e7f0]">F</span>
              </div>
            </div>
          </section>
        </div>

        {/* Footer */}
        <div className="px-4 py-3 bg-[#1d222b] border-t border-[#323a49] flex items-center justify-between gap-2">
          <button
            type="button"
            onClick={onResetProject}
            className="px-2.5 py-1.5 text-[11px] text-[#eb8787] hover:text-white hover:bg-[#3a262c] rounded transition-colors"
          >
            Resetar Cena Padrão
          </button>
          <button
            type="button"
            onClick={onClose}
            className="px-4 py-1.5 text-xs font-medium bg-[#478cbf] hover:bg-[#559bd0] text-white rounded transition-colors"
          >
            Concluir
          </button>
        </div>
      </div>
    </div>
  );
};
