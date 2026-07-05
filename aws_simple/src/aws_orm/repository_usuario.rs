





 
 // ** << Mapping ORM Class >> ** 


 // _________ .. DynnamoDB ORM Mapping class  .. ________________ 





 // =============== DTO Object ======================== // 




 use aws_sdk_dynamodb::{types::AttributeValue , Client};   //  > _ Biblioteca das tabelas + Client connection 

 use crate::object::obj_usuario::Usuario;     // -> importacao da base usuario 

 use std::collections::HashMap; 



 // > _ usando async-trait


 use async_trait::async_trait ; 




  // cria um tipo assegurado de erro proprio 

  type DynamoDBAsyncException<T> = Result<T , Box<dyn std::error::Error + Send + Sync>>;  // Sync + Send (sincronizacao junto a async trait 


 
 // << Async >> 

 #[async_trait] 

 pub trait IRepositoryOperations {



 		   async fn insert_dynamo_usuario(&self , usuario : &Usuario) -> DynamoDBAsyncException<()>;  




           // *** Retorna todos os usuarios -> relatorio central *** / / 


           async fn search_all_dynamo_usuarios(&self) -> DynamoDBAsyncException<Vec<Usuario>>; 




 }






 // _ ORM Mapping _ 


 pub struct RepositoryUsuario 

 {


 		client : Client , 

 		table_name : String , 



 }



 impl RepositoryUsuario {


 		pub fn new(client : Client) -> Self 

 		{

 				Self {


 					    client , 

 					    table_name : "usuarios".to_string(), 

 				}


 		}

 }




 // =========== Aws operation's ================== 


 // << interface async & assinatura com a interface >> 


 #[async_trait] 

 impl IRepositoryOperations for RepositoryUsuario 

 {


 		 async fn insert_dynamo_usuario(&self , usuario : &Usuario) -> DynamoDBAsyncException<()> 

 		 {


 		 			// cria um novo hashmap 

 		 			let mut item_sql = HashMap::new();
 


 		 			// << extração dos dados da classe -> formato .aws no-sql parameters >> 


 		 			item_sql.insert("id".to_string() , AttributeValue::N(usuario.id().to_string()));  // ___ id -> i64 , sendo enviado como :N (number) __ 

 		 			item_sql.insert("cpf".to_string() , AttributeValue::S(usuario.cpf().to_string())); 

 		 			item_sql.insert("nome".to_string() , AttributeValue::S(usuario.nome().to_string())); 



 		 			// ____ .. < envia para o DynnamoDB via docker >  .. 


 		 			self.client 

 		 				.put_item() 

 		 				.table_name(&self.table_name) 

 		 				.set_item(Some(item_sql)) 

 		 				.send() 

 		 				.await?; 



 		 		 Ok(()) 



 		 }	






         // *** Retorna todos os usuarios -> relatorio central *** / / 


           async fn search_all_dynamo_usuarios(&self) -> DynamoDBAsyncException<Vec<Usuario>> 

           {


                    // 1. cria-se uma lista de usuarios 

                    let mut list_view = Vec::new(); 




                    // ** Scan -> operacao ** // 

                    let resultado = self.client 


                        .scan()     // funcao aws -> disparo de leitura de registros [ ] 

                        .table_name(&self.table_name) 

                        .send() 

                        .await?; 



                        // ================= ** se houver resultados dentro do banco , fazemos o mapeamento reverso ORM ** ================= // 


                        if let Some(itens_sql) = resultado.items     // items -> 

                        {

                                // * Devolução de registros *  // 


                                     for it in itens_sql 

                                     {


                                            // __ id __ 

                                            let id = it.get("id") 

                                                .and_then(|v| v.as_n().ok()) 

                                                .and_then(|s| s.parse::<i64>().ok()) 

                                                .unwrap_or(0); 




                                            // _ cpf _ 

                                            let cpf = it.get("cpf") 

                                                .and_then(|v| v.as_s().ok())

                                                .cloned() 

                                                .unwrap_or_else(|| "".to_string()) ;     // converte para a base 'to_string' sem o clourure ||




                                            // _ nome _ 


                                            let nome = it.get("nome") 

                                                .and_then(|v| v.as_s().ok()) 

                                                .cloned()       // clonado 

                                                .unwrap_or_else(|| "".to_string()); 




                                       // remonta o objeto com OOP + ORM 

                                       let user_rec = Usuario::new(id , cpf , nome); 

                                       list_view.push(user_rec); 




                                     }








                        }




                              Ok(list_view) 


           }



 }



