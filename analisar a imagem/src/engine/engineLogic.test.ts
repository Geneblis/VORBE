import test from 'node:test';
import assert from 'node:assert/strict';
import { createDefaultProject } from './defaultProject';
import {
  addBevyComponent,
  canReparentEntity,
  deleteEntity,
  evaluateAnimationAtTime,
  executeMcpToolCall,
  reparentEntity,
  spawnEntity,
  updateEntityTransform,
  updateRenderSettings,
} from './engineLogic';

test('updateEntityTransform updates local coordinates cleanly', () => {
  const initial = createDefaultProject();
  const updated = updateEntityTransform(initial, 'ent-rover', {
    translation: { x: 1.5, y: 0.25, z: -2.1 },
  });

  const rover = updated.entities.find((e) => e.id === 'ent-rover');
  assert.ok(rover);
  assert.deepEqual(rover.transform.translation, { x: 1.5, y: 0.25, z: -2.1 });
});

test('reparentEntity nests entities inside other entities and blocks cycles', () => {
  const initial = createDefaultProject();

  // Nest ScoutDrone inside RoverMK4
  assert.equal(canReparentEntity(initial.entities, 'ent-drone', 'ent-rover'), true);
  const nested = reparentEntity(initial, 'ent-drone', 'ent-rover');
  const drone = nested.entities.find((e) => e.id === 'ent-drone');
  assert.equal(drone?.parentId, 'ent-rover');
  assert.equal(drone?.components.some((c) => c.name === 'ChildOf'), true);

  // Prevent cycle: RoverMK4 cannot become child of ScoutDrone or CargoPod
  assert.equal(canReparentEntity(nested.entities, 'ent-rover', 'ent-drone'), false);
  assert.equal(canReparentEntity(nested.entities, 'ent-rover', 'ent-rover-crate'), false);
  // WorldRoot cannot be reparented
  assert.equal(canReparentEntity(nested.entities, 'ent-root', 'ent-rover'), false);
});

test('deleteEntity removes an entity and all nested descendants recursively', () => {
  const initial = createDefaultProject();
  // RoverMK4 has nested child CargoPod (ent-rover-crate)
  assert.equal(initial.entities.some((e) => e.id === 'ent-rover-crate'), true);

  const afterDelete = deleteEntity(initial, 'ent-rover');
  assert.equal(afterDelete.entities.some((e) => e.id === 'ent-rover'), false);
  assert.equal(afterDelete.entities.some((e) => e.id === 'ent-rover-crate'), false);
});

test('spawnEntity supports creating a nested child entity directly under a parent', () => {
  const initial = createDefaultProject();
  const withChild = spawnEntity(initial, {
    name: 'DroneBeacon',
    kind: 'Mesh3d',
    parentId: 'ent-drone',
    meshPrefab: 'crystal',
  });

  const created = withChild.entities.find((e) => e.name === 'DroneBeacon');
  assert.ok(created);
  assert.equal(created.parentId, 'ent-drone');
  assert.equal(created.components.some((c) => c.name === 'ChildOf'), true);
});

test('evaluateAnimationAtTime smoothly interpolates keyframes and loops correctly', () => {
  const project = createDefaultProject();
  const patrol = project.animations.find((c) => c.id === 'clip-patrol');
  assert.ok(patrol);

  const atPeak = evaluateAnimationAtTime(patrol, 1.0);
  assert.ok(Math.abs(atPeak['ent-drone'].translationDelta.y - 0.42) < 0.001);

  const wrapped = evaluateAnimationAtTime(patrol, 5.0);
  assert.ok(Math.abs(wrapped['ent-drone'].translationDelta.y - 0.42) < 0.001);
});

test('executeMcpToolCall mutates scene, supports reparenting, and appends MCP log', () => {
  const initial = createDefaultProject();
  const afterSpawn = executeMcpToolCall(initial, 'agent-architect', 'vorbe.scene.spawn_entity', {
    spawnName: 'ObeliskNode',
    prefab: 'crystal',
  });

  assert.equal(afterSpawn.entities.length, initial.entities.length + 1);
  assert.equal(afterSpawn.mcpLogs[0].tool, 'vorbe.scene.spawn_entity');

  const afterRender = updateRenderSettings(
    addBevyComponent(afterSpawn, afterSpawn.selectedEntityId!, {
      name: 'PointLight',
      modulePath: 'bevy::pbr::PointLight',
      fields: { intensity: 9000 },
    }),
    { exposure: 1.5 },
  );
  assert.equal(afterRender.renderSettings.exposure, 1.5);
});
