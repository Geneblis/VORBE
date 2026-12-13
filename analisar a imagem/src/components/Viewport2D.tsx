import React, { useMemo, useRef, useState } from 'react';
import { EntityTransform, ProjectAsset, SceneEntity } from '../engine/types';
import { roundCoord } from '../engine/engineLogic';
import { Crosshair, Grid3X3, ZoomIn, ZoomOut } from 'lucide-react';

interface Viewport2DProps {
  entities: SceneEntity[];
  assets: ProjectAsset[];
  selectedEntityId: string | null;
  isPlaying: boolean;
  onSelectEntity: (id: string) => void;
  onTransformCommit: (entityId: string, transform: EntityTransform) => void;
}

export const Viewport2D: React.FC<Viewport2DProps> = ({
  entities,
  assets,
  selectedEntityId,
  isPlaying,
  onSelectEntity,
  onTransformCommit,
}) => {
  const [zoom, setZoom] = useState(1);
  const [showGrid, setShowGrid] = useState(true);
  const [showPivot, setShowPivot] = useState(true);
  const [dragState, setDragState] = useState<{
    entityId: string;
    startClientX: number;
    startClientY: number;
    origX: number;
    origY: number;
    currentX: number;
    currentY: number;
  } | null>(null);

  const stageRef = useRef<HTMLDivElement | null>(null);

  const sprites = useMemo(
    () => entities.filter((e) => e.kind === 'Sprite2d' && e.visible),
    [entities],
  );

  const assetMap = useMemo(() => {
    const map = new Map<string, ProjectAsset>();
    for (const a of assets) map.set(a.id, a);
    return map;
  }, [assets]);

  const handlePointerDown = (e: React.PointerEvent, ent: SceneEntity) => {
    e.stopPropagation();
    onSelectEntity(ent.id);
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    setDragState({
      entityId: ent.id,
      startClientX: e.clientX,
      startClientY: e.clientY,
      origX: ent.transform.translation.x,
      origY: ent.transform.translation.y,
      currentX: ent.transform.translation.x,
      currentY: ent.transform.translation.y,
    });
  };

  const handlePointerMove = (e: React.PointerEvent) => {
    if (!dragState) return;
    const dx = (e.clientX - dragState.startClientX) / zoom;
    const dy = (e.clientY - dragState.startClientY) / zoom;
    setDragState({
      ...dragState,
      currentX: roundCoord(dragState.origX + dx),
      currentY: roundCoord(dragState.origY - dy), // Bevy 2D +Y points up
    });
  };

  const handlePointerUp = () => {
    if (!dragState) return;
    const target = entities.find((e) => e.id === dragState.entityId);
    if (target && (dragState.currentX !== dragState.origX || dragState.currentY !== dragState.origY)) {
      onTransformCommit(target.id, {
        ...target.transform,
        translation: {
          ...target.transform.translation,
          x: dragState.currentX,
          y: dragState.currentY,
        },
      });
    }
    setDragState(null);
  };

  const selectedSprite = sprites.find((s) => s.id === selectedEntityId);

  return (
    <div
      ref={stageRef}
      className="relative w-full h-full bg-[#191e27] overflow-hidden select-none"
      data-testid="viewport-2d"
      onPointerMove={handlePointerMove}
      onPointerUp={handlePointerUp}
    >
      {/* Godot-style 2D canvas grid */}
      {showGrid && (
        <div
          className="absolute inset-0 pointer-events-none opacity-40"
          style={{
            backgroundImage:
              'linear-gradient(to right, #2e3748 1px, transparent 1px), linear-gradient(to bottom, #2e3748 1px, transparent 1px)',
            backgroundSize: `${32 * zoom}px ${32 * zoom}px`,
            backgroundPosition: 'center center',
          }}
        />
      )}

      {/* Origin Axes (X = Red, Y = Green matching Bevy/Godot) */}
      <div className="absolute inset-x-0 top-1/2 h-px bg-[#e05252]/45 pointer-events-none" />
      <div className="absolute inset-y-0 left-1/2 w-px bg-[#63b868]/45 pointer-events-none" />

      {/* 2D Camera Frame (1280x720 virtual bounds scaled) */}
      <div
        className="absolute left-1/2 top-1/2 border border-[#478cbf]/65 pointer-events-none"
        style={{
          width: 560 * zoom,
          height: 315 * zoom,
          transform: 'translate(-50%, -50%)',
        }}
      >
        <span className="absolute -top-5 left-0 text-[10px] font-mono text-[#7db4de]">
          Camera2d · 1280 × 720
        </span>
      </div>

      {/* Rendered 2D Sprite Entities */}
      <div className="absolute inset-0 flex items-center justify-center pointer-events-none">
        {sprites.map((ent) => {
          const asset = ent.spriteAssetId ? assetMap.get(ent.spriteAssetId) : undefined;
          const isSelected = ent.id === selectedEntityId;
          const isDragging = dragState?.entityId === ent.id;
          const posX = isDragging ? dragState.currentX : ent.transform.translation.x;
          const posY = isDragging ? dragState.currentY : ent.transform.translation.y;

          return (
            <button
              key={ent.id}
              type="button"
              onPointerDown={(e) => handlePointerDown(e, ent)}
              aria-label={`Selecionar sprite ${ent.name}`}
              style={{
                transform: `translate(${posX * zoom}px, ${-posY * zoom}px) rotate(${-ent.transform.rotation.z}deg) scale(${ent.transform.scale.x * zoom}, ${ent.transform.scale.y * zoom})`,
              }}
              className={`absolute pointer-events-auto cursor-grab active:cursor-grabbing group p-1 rounded transition-shadow ${
                isSelected
                  ? 'ring-2 ring-[#e06c38] bg-[#e06c38]/10'
                  : 'hover:ring-1 hover:ring-[#478cbf]/80'
              }`}
            >
              <div
                className={`relative w-28 h-28 rounded overflow-hidden border border-[#323a49] bg-[#212630] ${
                  isPlaying ? 'transition-transform duration-500 -translate-y-1.5' : ''
                }`}
              >
                {asset?.thumbnailUrl ? (
                  <img
                    src={asset.thumbnailUrl}
                    alt={ent.name}
                    referrerPolicy="no-referrer"
                    draggable={false}
                    className="w-full h-full object-cover"
                    style={{
                      imageRendering: asset.filterMode === 'Nearest' ? 'pixelated' : 'auto',
                    }}
                  />
                ) : (
                  <div className="w-full h-full flex items-center justify-center text-xs text-[#929eb3]">
                    {ent.name}
                  </div>
                )}

                {showPivot && (
                  <div
                    className="absolute left-1/2 top-1/2 w-3 h-3 -translate-x-1/2 -translate-y-1/2 pointer-events-none"
                    aria-hidden="true"
                  >
                    <div className="absolute inset-x-0 top-1/2 h-px bg-[#e06c38]" />
                    <div className="absolute inset-y-0 left-1/2 w-px bg-[#e06c38]" />
                  </div>
                )}
              </div>

              <span className="mt-1 block text-[10px] font-mono text-[#d0d8e6] bg-[#1b1f27]/90 px-1.5 py-0.5 rounded whitespace-nowrap">
                {ent.name}
              </span>
            </button>
          );
        })}
      </div>

      {/* Top 2D Viewport Toolbar */}
      <div className="absolute top-2.5 left-2.5 right-2.5 flex items-center justify-between gap-2 z-10 pointer-events-none">
        <div className="flex items-center gap-1 bg-[#1e232d]/95 border border-[#323a49] rounded px-1.5 py-1 pointer-events-auto">
          <button
            type="button"
            onClick={() => setZoom((z) => Math.max(0.5, roundCoord(z - 0.15)))}
            aria-label="Reduzir zoom 2D"
            className="p-1.5 text-[#b7c1d3] hover:bg-[#2c3342] rounded"
          >
            <ZoomOut className="w-3.5 h-3.5" />
          </button>
          <span className="px-1.5 text-[11px] font-mono tabular-nums text-[#e2e7f0]">
            {Math.round(zoom * 100)}%
          </span>
          <button
            type="button"
            onClick={() => setZoom((z) => Math.min(2, roundCoord(z + 0.15)))}
            aria-label="Aumentar zoom 2D"
            className="p-1.5 text-[#b7c1d3] hover:bg-[#2c3342] rounded"
          >
            <ZoomIn className="w-3.5 h-3.5" />
          </button>
          <div className="w-px h-4 bg-[#323a49] mx-0.5" />
          <button
            type="button"
            onClick={() => setShowGrid((v) => !v)}
            aria-label="Alternar grade 2D"
            className={`p-1.5 rounded ${
              showGrid ? 'bg-[#2c3547] text-[#8bc2f0]' : 'text-[#8792a6] hover:bg-[#2c3342]'
            }`}
          >
            <Grid3X3 className="w-3.5 h-3.5" />
          </button>
          <button
            type="button"
            onClick={() => setShowPivot((v) => !v)}
            aria-label="Alternar pivô do sprite"
            className={`p-1.5 rounded ${
              showPivot ? 'bg-[#2c3547] text-[#8bc2f0]' : 'text-[#8792a6] hover:bg-[#2c3342]'
            }`}
          >
            <Crosshair className="w-3.5 h-3.5" />
          </button>
        </div>

        <div className="bg-[#1e232d]/95 border border-[#323a49] rounded px-2.5 py-1 text-[11px] text-[#9aa7bd] pointer-events-auto">
          Arraste qualquer sprite para atualizar <span className="font-mono text-[#e2e7f0]">Transform</span> em tempo real
        </div>
      </div>

      {/* Bottom coordinate summary */}
      <div className="absolute bottom-2.5 left-3 flex items-center gap-2 text-[11px] font-mono tabular-nums text-[#9aa7bd] bg-[#1b1f27]/90 px-2 py-1 rounded border border-[#2d3544]">
        <span>{selectedSprite ? selectedSprite.name : 'Modo Bevy 2D'}</span>
        {selectedSprite && (
          <>
            <span aria-hidden="true">·</span>
            <span>
              X {selectedSprite.transform.translation.x.toFixed(1)} / Y{' '}
              {selectedSprite.transform.translation.y.toFixed(1)}
            </span>
          </>
        )}
        <span aria-hidden="true">·</span>
        <span>{sprites.length} sprites ativos</span>
      </div>
    </div>
  );
};
