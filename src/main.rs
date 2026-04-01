use std::collections::HashMap;

// Definição do Produto
#[derive(Debug, Clone)]
struct Produto {
    id: u32,
    nome: String,
    categoria: String,
    preco: f64,
}

// O sistema de Busca e Recomendação
struct MegaStore{
    // Tabela Hash para busca instantânea por ID
    catalogo: HashMap<u32, Produto>,
    // Grafo para recomendações Categoria -> Lista de IDs de produtos recomendados
    recomendacoes: HashMap<String,Vec<u32>>,
}

impl MegaStore {
    fn new() -> Self{
        MegaStore{
            catalogo: HashMap::new(), 
            recomendacoes: HashMap::new(),
        }
    }


    fn adicionar_produto(&mut self, p: Produto){
         let id = p.id;
         let cat = p.categoria.clone();

          // Indexação na Tabela Hash (0(1) - Busca ultra rápida)
        self.catalogo.insert(id, p);

         // Alimentando o Grafo de Segmmentos
         self.recomendacoes.entry(cat).or_insert(Vec::new()).push(id);
        } 

    fn buscar_por_id(&self, id:u32) -> Option<&Produto> {
         self.catalogo.get(&id)
        }

    fn recomendar_por_categoria(&self,categoria:&str) -> Vec<&Produto>{
         if let Some(ids) = self.recomendacoes.get(categoria){
        ids.iter().filter_map(|id|self.catalogo.get(id)).collect()
        }else{
              vec![]
        }
   
    }

}

fn main() {
    let mut loja = MegaStore::new();

    // Adicionando Produtos(Segmentos)
    loja.adicionar_produto(Produto{
        id:1,
        nome: String::from("SmartPhone"),
        categoria: String::from("Eletrônicos"),
        preco: 2500.0});

    loja.adicionar_produto(Produto{
        id: 2,
        nome: String::from("Notebook"),
        categoria: String::from("Eletrônicos"),
        preco: 5000.0});

    loja.adicionar_produto(Produto{
        id: 3,
        nome: String::from("Café Arábica"),
        categoria: String::from("Alimentos"),
        preco: 30.0});

    loja.adicionar_produto(Produto{
        id: 4,
        nome: String::from("Vaso Decorativo"),
        categoria: String::from( "Decoração"),
        preco: 80.0});

        // Exemplo de Busca
        println!("---Busca por ID 2 ---");
        if let Some(p) = loja.buscar_por_id(2){
            println!("Encontrado: {} - R${}",p.nome,p.preco);
        }

        // Exemplo de Recomendação
        println!("\n--- Recomendações em Eletrônicos---");
        let recs = loja.recomendar_por_categoria("Eletrônicos");
        for r in recs{
            println!("Sugestâo: {}", r.nome);
        }
}
