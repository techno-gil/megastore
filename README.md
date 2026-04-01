#Projeto MegaStore - Estrutura de Dados

Este projeto foi desenvolvido para a disciplina de Data Structures da Unifecaf

## O que o código faz?
O sistema simula o gerenciamento de produtos de uma loja usando RUst. Ele foca em performance de busca e organização por categorias.

## Estruturas Utilizadas
* **HashMap(Tabela Hash):** Usada para cadastrar os produtos. Permite encontrar qualquer item pelo 
ID de forma instantânea (Complexidade $(1)$).
* **Vec (Vetores):** Usados para agrupar os IDs dos produtos por categoria, facilitando a recomendação.

## Como rodar o projeto
1. Abra o terminal na pasta do projeto
2. Digite o comando:
   ```bash
   cargo run