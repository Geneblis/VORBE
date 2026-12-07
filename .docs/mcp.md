# Integração CLI e MCP

O binário aceita `--open CAMINHO` para carregar um modelo ou imagem ao iniciar. `--mcp` ativa um servidor MCP stdio na mesma sessão gráfica. Uma configuração de cliente pode usar o executável compilado e passar os dois argumentos.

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

O servidor anuncia a versão de protocolo `2024-11-05`. Implementa `initialize`, `ping`, `tools/list` e `tools/call`. Notificações são consumidas sem resposta. Mensagens desconhecidas recebem erro JSON-RPC. As operações rodam na thread principal do Bevy e usam a cena viva.

| Ferramenta | Argumentos | Resultado |
| --- | --- | --- |
| `inspect_scene` | Objeto vazio | Entidades, pais, nomes, transformações locais, visibilidade local, diagnósticos e status |
| `select_entity` | `entity` como string | Seleção sincronizada com a interface |
| `set_transform` | `entity` e `translation` com três números | Translação local |
| `set_visibility` | `entity` e `visible` booleano | Visibilidade local |
| `set_sun` | `azimuth`, `elevation`, `lux` | Sol da prévia |

Use IDs retornados pela inspeção. O ID inclui geração, portanto um ID antigo pode deixar de existir após descarregar uma cena. As operações de entidade aceitam apenas raízes editoriais e seus descendentes. Câmeras e outras entidades internas ficam fora desse escopo.

Valores de translação precisam ser finitos. O azimute aceita −180 a 180 graus, a elevação −90 a 90 graus e a iluminância 0 a 100000 lux. Os argumentos são validados antes da mutação. Ajustes são temporários e aparecem na próxima atualização do viewport.

O processo requer um display para abrir Bevy. Stdin e stdout pertencem ao transporte MCP, portanto mantenha logs e mensagens de diagnóstico em stderr. O cliente encerra o processo ao finalizar a sessão.

## Identidade e estado da conexão

A aba Agents, ao lado de Console no painel inferior, exibe o nome de `params.clientInfo.name` após a notificação `notifications/initialized`. O painel Agent connection também exibe `clientInfo.version` e a última chamada de ferramenta concluída. O nome identifica o cliente MCP que iniciou a sessão. Um cliente que opera vários agentes pode apresentar o mesmo nome em todas as sessões.

Ao abrir sem `--mcp`, a aba mostra Offline. Com `--mcp`, ela mostra Waiting, depois Connecting durante a inicialização, e por fim o nome do cliente. Quando a entrada padrão fecha, o nome e a última chamada são limpos e o estado muda para Disconnected. O menu Window reabre a aba quando o painel inferior está recolhido.

O botão Copy MCP configuration copia um exemplo JSON com o caminho do executável e, quando disponível, o asset aberto. Use a configuração no aplicativo cliente. O cliente inicia o processo e fica com a conversa e o controle da tarefa. O VORBE exibe a conexão e atende às ferramentas na sessão gráfica. O transporte stdio atende um cliente por processo. Para reconectar depois que ele fechar a entrada, inicie outra sessão pelo cliente.
