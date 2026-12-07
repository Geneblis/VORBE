# Cenas e assets

GLTF e GLB abrem como cenas 3D. PNG, JPG e JPEG abrem como sprites 2D. A abertura de um modelo ou imagem substitui a cena atual. O editor valida formato e existência do arquivo antes de limpar a cena anterior.

O navegador Project lista a pasta selecionada e permite navegar para subpastas ou para a pasta pai. Duplo clique abre modelos e imagens no viewport, e outros arquivos no editor externo. Folder permite escolher uma pasta. Refresh atualiza a lista.

As primitivas Cube, Sphere, Plane, Point Light e Empty são criadas no alvo da câmera e identificadas com EditorEntity. A árvore também percorre os nós internos das cenas carregadas.

O sol próprio do editor é um override de prévia. Luzes importadas continuam contribuindo para a cena. Materiais GLTF que compartilham o mesmo asset também compartilham alterações feitas no inspector.

As cenas editadas ainda precisam de persistência. Alterações de transformação, visibilidade, materiais e sol são temporárias. Arquivos de texto são editados e salvos no aplicativo externo.
