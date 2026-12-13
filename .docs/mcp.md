# MCP do VORBE

O cliente MCP inicia o VORBE em uma sessão gráfica. Use o caminho absoluto do binário. O argumento opcional `--open` abre um GLTF/GLB, imagem ou cena serializada do Bevy (`.scn` / `.scn.ron`). Na inicialização, selecione a pasta do projeto.

```json
{
  "mcpServers": {
    "vorbe": {
      "command": "/caminho/vorbe",
      "args": ["--mcp", "--open", "/caminho/cena.glb"]
    }
  }
}
```

O transporte stdio usa JSON-RPC por linha. Stdout é reservado ao protocolo e os logs do Bevy saem em stderr. O cliente inicia o processo, conclui a inicialização e mantém a conversa. Cada processo atende a uma conexão. A aba **MCP & Agentes → Agentes**, exibe o nome e a versão declarados pelo cliente, o resultado da última chamada e um botão para copiar a configuração.

| Ferramenta | Argumentos |
| --- | --- |
| `inspect_scene` | `filter`, `offset`, `limit` e `detail` opcionais. Use `entity` para consultar uma entidade pelo ID |
| `set_transform` | `entity` e pelo menos um de `translation`, `rotation_degrees` em Euler XYZ ou `scale` uniforme ou por eixo |
| `select_entity` | `entity` para selecionar a entidade no viewport |
| `set_visibility` | `entity` e `visible`. Exibir volta à visibilidade herdada |
| `spawn_primitive` | `kind` entre `cube`, `sphere`, `plane`, `point_light` e `empty`. `translation` é opcional |
| `set_sun` | Atualize qualquer combinação de `azimuth`, `elevation`, `lux`, `color` RGB 0–1, `enabled` e `shadows` |
| `inspect_world` | `max_size` em unidades do Bevy e `fit` opcionais. Retorna os limites dos meshes e indica se a maior dimensão excede a meta |
| `gravity_preview` | `action` entre `start`, `status`, `restore` e `keep`. No início, `entity`, `gravity` e `floor` são opcionais |
| `history` | `action` entre `undo` e `redo`. Usa o mesmo histórico do `Ctrl+Z` |
| `delete_entity` | `entity`. Remove a entidade e seus filhos; `history` com `undo` a restaura |
| `scene_file` | `action` entre `new`, `open` e `save`, com `name`. Abrir e salvar usam cenas Bevy `.scn.ron` na pasta `scenes/` do projeto |

## Consultas enxutas

`inspect_scene` começa em modo compacto e retorna até 40 itens. Cada item contém somente os campos indicados em `fields`. Envie o valor de `next` como `offset` para consultar a próxima página. Use um filtro de nome quando já souber o que procura. Consulte por `entity` para obter somente a transformação e os diagnósticos relevantes. Se precisar da forma expandida de várias entidades, use `detail: "full"` com uma página pequena.

Use IDs como strings. Eles incluem a geração da entidade e valem para a cena viva. A escala é local e absoluta, como no inspetor. Um número é aplicado aos três eixos. Uma lista permite ajustar cada eixo. Os valores devem ser finitos e cada magnitude deve ser de pelo menos 0,0001. O sinal negativo espelha o eixo. Os campos omitidos preservam seus valores. A validação ocorre antes da alteração.

Exemplo do objeto `params` de `tools/call`.

```json
{
  "name": "set_transform",
  "arguments": {
    "entity": "4294967295",
    "scale": [1.5, 2, 1],
    "rotation_degrees": [0, 45, 0]
  }
}
```

Para testar uma queda, eleve uma entidade com mesh acima do plano e chame `gravity_preview` com `action: "start"`. A gravidade atua em Y e usa os limites dos meshes no primeiro contato. A ação `restore` recupera a posição original e `keep` confirma a posição atual. Confirme ou restaure antes de salvar a cena.

## Alternativa local

O Console aceita `help`, `world`, `fit`, `drop`, `status`, `restore`, `keep`, `new NOME`, `save NOME` e `open NOME`. Ele usa a mesma lógica das ferramentas do MCP. Na linha de comando do sistema, `vorbe --open CAMINHO` abre um arquivo ao iniciar.

## Controle de acesso e ferramentas de inspeção

Ative **Read-only MCP** em **MCP & Agentes → Agentes** para bloquear ferramentas que alteram a cena ou a prévia. `inspect_scene`, `inspect_animation` e `ecs_type_format_guide` continuam disponíveis. O guia de tipos consulta o registro refletido do próprio viewport.

`reparent_entity` recebe o ID de `entity` e um ID de `parent` ou `null` para a raiz. A operação preserva a pose no mundo e registra um passo de desfazer. `preview_animation` aceita `play`, `pause` e `seek`, com `seconds` para a busca. `inspect_animation` informa os clipes, a posição e se a reprodução está ativa.

## Transporte HTTP opcional

Compile com `cargo build --locked --features mcp-http`. Defina privadamente `VORBE_MCP_TOKEN` com um token exclusivo de 32 a 256 caracteres e inicie o editor com `--mcp-http --project CAMINHO_DO_PROJETO`. Configure o cliente MCP para usar `http://127.0.0.1:7707/mcp` com `Authorization: Bearer TOKEN`. O servidor aceita apenas conexões IPv4 de loopback, valida Host e rejeita pedidos de navegador com Origin. As chamadas de ferramentas ficam vinculadas ao projeto informado na inicialização e usam a mesma camada de ferramentas que o stdio na thread do Bevy. Mantenha o token fora do Git.
