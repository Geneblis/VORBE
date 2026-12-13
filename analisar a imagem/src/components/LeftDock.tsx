import React, { useMemo, useState } from 'react';
import { MeshPrefabKind, SceneEntity } from '../engine/types';
import { canReparentEntity } from '../engine/engineLogic';
import { EntityKindIcon } from './VorbeIcons';
import {
  ChevronDown,
  ChevronRight,
  CornerDownRight,
  Eye,
  EyeOff,
  Plus,
  Search,
} from 'lucide-react';

interface LeftDockProps {
  entities: SceneEntity[];
  selectedEntityId: string | null;
  onSelectEntity: (id: string) => void;
  onToggleEntityVisible: (id: string) => void;
  onSpawnQuickEntity: (
    kind: 'Mesh3d' | 'Sprite2d',
    prefab?: MeshPrefabKind,
    parentId?: string,
  ) => void;
  onReparentEntity: (entityId: string, newParentId: string) => void;
}

export const LeftDock: React.FC<LeftDockProps> = ({
  entities,
  selectedEntityId,
  onSelectEntity,
  onToggleEntityVisible,
  onSpawnQuickEntity,
  onReparentEntity,
}) => {
  const [sceneQuery, setSceneQuery] = useState('');
  const [collapsedIds, setCollapsedIds] = useState<Record<string, boolean>>({});
  const [spawnMenuOpen, setSpawnMenuOpen] = useState(false);
  const [spawnTargetParentId, setSpawnTargetParentId] = useState<string>('ent-root');
  const [draggedId, setDraggedId] = useState<string | null>(null);
  const [dropTargetId, setDropTargetId] = useState<string | null>(null);

  const childrenByParent = useMemo(() => {
    const map = new Map<string | null, SceneEntity[]>();
    for (const ent of entities) {
      const list = map.get(ent.parentId) ?? [];
      list.push(ent);
      map.set(ent.parentId, list);
    }
    return map;
  }, [entities]);

  const queryLower = sceneQuery.trim().toLowerCase();
  const filteredFlat = useMemo(() => {
    if (!queryLower) return [];
    return entities.filter(
      (e) =>
        e.name.toLowerCase().includes(queryLower) ||
        e.kind.toLowerCase().includes(queryLower) ||
        e.bevyId.toLowerCase().includes(queryLower),
    );
  }, [entities, queryLower]);

  const selectedEntity = entities.find((e) => e.id === selectedEntityId);

  const toggleExpand = (id: string) => {
    setCollapsedIds((prev) => ({ ...prev, [id]: !prev[id] }));
  };

  const openSpawnMenuFor = (parentId: string) => {
    setSpawnTargetParentId(parentId);
    setSpawnMenuOpen((v) => !v);
  };

  const handleDragStart = (e: React.DragEvent, id: string) => {
    if (id === 'ent-root') {
      e.preventDefault();
      return;
    }
    setDraggedId(id);
    e.dataTransfer.setData('text/plain', id);
    e.dataTransfer.effectAllowed = 'move';
  };

  const handleDragOver = (e: React.DragEvent, targetId: string) => {
    if (!draggedId || !canReparentEntity(entities, draggedId, targetId)) return;
    e.preventDefault();
    e.dataTransfer.dropEffect = 'move';
    if (dropTargetId !== targetId) setDropTargetId(targetId);
  };

  const handleDrop = (e: React.DragEvent, targetId: string) => {
    e.preventDefault();
    const sourceId = draggedId || e.dataTransfer.getData('text/plain');
    if (sourceId && canReparentEntity(entities, sourceId, targetId)) {
      onReparentEntity(sourceId, targetId);
      // Auto-expand destination parent so the newly nested child is immediately visible
      setCollapsedIds((prev) => ({ ...prev, [targetId]: false }));
    }
    setDraggedId(null);
    setDropTargetId(null);
  };

  const handleDragEnd = () => {
    setDraggedId(null);
    setDropTargetId(null);
  };

  const renderTreeNode = (ent: SceneEntity, depth: number): React.ReactNode => {
    const kids = childrenByParent.get(ent.id) ?? [];
    const hasKids = kids.length > 0;
    const isCollapsed = Boolean(collapsedIds[ent.id]);
    const isSelected = selectedEntityId === ent.id;
    const isDropValid = dropTargetId === ent.id;

    return (
      <div key={ent.id} role="treeitem" aria-expanded={hasKids ? !isCollapsed : undefined}>
        <div
          draggable={ent.id !== 'ent-root'}
          onDragStart={(e) => handleDragStart(e, ent.id)}
          onDragOver={(e) => handleDragOver(e, ent.id)}
          onDragLeave={() => {
            if (dropTargetId === ent.id) setDropTargetId(null);
          }}
          onDrop={(e) => handleDrop(e, ent.id)}
          onDragEnd={handleDragEnd}
          style={{ paddingLeft: `${depth * 14 + 4}px` }}
          className={`flex items-center rounded transition-colors group pr-1 ${
            isDropValid
              ? 'bg-[#e06c38]/25 ring-1 ring-[#e06c38]'
              : isSelected
                ? 'bg-[#478cbf]/25'
                : 'hover:bg-[#282f3c]'
          }`}
        >
          {hasKids ? (
            <button
              type="button"
              onClick={() => toggleExpand(ent.id)}
              aria-label={isCollapsed ? `Expandir ${ent.name}` : `Recolher ${ent.name}`}
              className="p-1 text-[#8895ac] hover:text-white shrink-0"
            >
              {isCollapsed ? (
                <ChevronRight className="w-3.5 h-3.5" />
              ) : (
                <ChevronDown className="w-3.5 h-3.5" />
              )}
            </button>
          ) : (
            <span className="w-5.5 shrink-0 inline-block" aria-hidden="true" />
          )}

          <button
            type="button"
            onClick={() => onSelectEntity(ent.id)}
            className={`flex-1 flex items-center gap-2 py-1 pr-1.5 text-left text-xs min-w-0 ${
              isSelected ? 'text-white font-medium' : 'text-[#cfd7e6]'
            } ${!ent.visible ? 'opacity-50' : ''}`}
          >
            <EntityKindIcon kind={ent.kind} />
            <span className="truncate">{ent.name}</span>
            {hasKids && ent.id !== 'ent-root' && (
              <span className="text-[10px] font-mono text-[#7c89a0] shrink-0">
                ({kids.length})
              </span>
            )}
          </button>

          {ent.id !== 'ent-root' && (
            <button
              type="button"
              onClick={() => onToggleEntityVisible(ent.id)}
              aria-label={ent.visible ? `Ocultar ${ent.name}` : `Mostrar ${ent.name}`}
              title={ent.visible ? 'Ocultar entidade' : 'Mostrar entidade'}
              className="p-1 text-[#7f8ba1] hover:text-white shrink-0"
            >
              {ent.visible ? (
                <Eye className="w-3.5 h-3.5" />
              ) : (
                <EyeOff className="w-3.5 h-3.5 text-[#e06c38]" />
              )}
            </button>
          )}
        </div>

        {hasKids && !isCollapsed && (
          <div role="group">{kids.map((child) => renderTreeNode(child, depth + 1))}</div>
        )}
      </div>
    );
  };

  const roots = childrenByParent.get(null) ?? [];
  const spawnTargetName =
    entities.find((e) => e.id === spawnTargetParentId)?.name ?? 'WorldRoot';

  return (
    <aside className="w-full bg-[#212630] flex flex-col h-full overflow-hidden">
      {/* Header */}
      <div className="flex items-center justify-between px-2.5 py-2 bg-[#252b36] border-b border-[#323a49] gap-1.5">
        <h2 className="text-xs font-semibold text-[#e2e7f0] truncate">Hierarquia</h2>
        <div className="relative flex items-center gap-1 shrink-0">
          {selectedEntity && (
            <button
              type="button"
              onClick={() => openSpawnMenuFor(selectedEntity.id)}
              title={`Adicionar entidade filha dentro de ${selectedEntity.name}`}
              aria-label={`Adicionar filho em ${selectedEntity.name}`}
              className="flex items-center gap-1 px-1.5 py-1 text-[11px] font-medium text-[#d5deed] bg-[#2a3240] hover:bg-[#354053] border border-[#3d485c] rounded transition-colors whitespace-nowrap"
            >
              <CornerDownRight className="w-3 h-3 text-[#69aee0]" />
              <span>Filho</span>
            </button>
          )}

          <button
            type="button"
            onClick={() => openSpawnMenuFor('ent-root')}
            aria-label="Adicionar entidade à cena"
            aria-expanded={spawnMenuOpen}
            className="flex items-center gap-1 px-1.5 py-1 text-[11px] font-medium text-[#e2e7f0] bg-[#2e3545] hover:bg-[#3a4356] border border-[#3e485c] rounded transition-colors whitespace-nowrap"
          >
            <Plus className="w-3 h-3 text-[#e06c38]" />
            <span>Nova</span>
          </button>

          {spawnMenuOpen && (
            <div className="absolute right-0 top-full mt-1 w-52 bg-[#1e232d] border border-[#3a4457] rounded shadow-xl z-30 py-1">
              <div className="px-3 py-1 text-[10px] font-mono text-[#8895ac] border-b border-[#2c3442]">
                Pai: {spawnTargetName}
              </div>
              <button
                type="button"
                onClick={() => {
                  onSpawnQuickEntity('Mesh3d', 'crystal', spawnTargetParentId);
                  setSpawnMenuOpen(false);
                }}
                className="w-full text-left px-3 py-1.5 text-xs text-[#d7dfec] hover:bg-[#2f394a] flex items-center gap-2"
              >
                <EntityKindIcon kind="Mesh3d" className="w-3.5 h-3.5" />
                <span>Cristal 3D (Mesh3d)</span>
              </button>
              <button
                type="button"
                onClick={() => {
                  onSpawnQuickEntity('Mesh3d', 'crate', spawnTargetParentId);
                  setSpawnMenuOpen(false);
                }}
                className="w-full text-left px-3 py-1.5 text-xs text-[#d7dfec] hover:bg-[#2f394a] flex items-center gap-2"
              >
                <EntityKindIcon kind="Mesh3d" className="w-3.5 h-3.5" />
                <span>Módulo Carga 3D</span>
              </button>
              <button
                type="button"
                onClick={() => {
                  onSpawnQuickEntity('Mesh3d', 'drone', spawnTargetParentId);
                  setSpawnMenuOpen(false);
                }}
                className="w-full text-left px-3 py-1.5 text-xs text-[#d7dfec] hover:bg-[#2f394a] flex items-center gap-2"
              >
                <EntityKindIcon kind="Mesh3d" className="w-3.5 h-3.5" />
                <span>Drone Batedor 3D</span>
              </button>
              <button
                type="button"
                onClick={() => {
                  onSpawnQuickEntity('Sprite2d', undefined, spawnTargetParentId);
                  setSpawnMenuOpen(false);
                }}
                className="w-full text-left px-3 py-1.5 text-xs text-[#d7dfec] hover:bg-[#2f394a] flex items-center gap-2"
              >
                <EntityKindIcon kind="Sprite2d" className="w-3.5 h-3.5" />
                <span>Sprite 2D</span>
              </button>
            </div>
          )}
        </div>
      </div>

      {/* Filter input */}
      <div className="px-2.5 py-2 border-b border-[#2c3340]">
        <div className="relative">
          <Search className="w-3.5 h-3.5 text-[#7f8ba1] absolute left-2.5 top-1/2 -translate-y-1/2 pointer-events-none" />
          <input
            type="text"
            value={sceneQuery}
            onChange={(e) => setSceneQuery(e.target.value)}
            placeholder="Filtrar entidades..."
            aria-label="Filtrar entidades da cena"
            className="w-full bg-[#1a1f28] border border-[#303847] focus:border-[#478cbf] focus:outline-none rounded pl-8 pr-2.5 py-1 text-xs text-[#e2e7f0] placeholder:text-[#6f7b91]"
          />
        </div>
      </div>

      {/* Recursive Parent-Child Tree */}
      <div
        className="flex-1 overflow-y-auto py-1.5 px-1.5 space-y-0.5"
        role="tree"
        aria-label="Árvore de Cena ECS"
      >
        {queryLower ? (
          filteredFlat.length === 0 ? (
            <p className="text-xs text-[#8895ac] text-center py-6">Nenhuma entidade encontrada.</p>
          ) : (
            filteredFlat.map((ent) => (
              <button
                key={ent.id}
                type="button"
                onClick={() => onSelectEntity(ent.id)}
                className={`w-full flex items-center gap-2 px-2 py-1 rounded text-xs text-left ${
                  selectedEntityId === ent.id
                    ? 'bg-[#478cbf]/25 text-white font-medium'
                    : 'text-[#cfd7e6] hover:bg-[#282f3c]'
                }`}
              >
                <EntityKindIcon kind={ent.kind} />
                <span className="truncate flex-1">{ent.name}</span>
                <span className="text-[10px] font-mono text-[#7c89a0]">{ent.bevyId}</span>
              </button>
            ))
          )
        ) : (
          roots.map((root) => renderTreeNode(root, 0))
        )}
      </div>
    </aside>
  );
};
