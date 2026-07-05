



 // ** importacao dos modulos de configuracao + pastas // 


 pub mod object; 

 pub mod aws_orm;  // << Aws Mapping for Repository class >> 

 pub mod aws_connection;   // modulo de conexao + .dotenvy para seguranca do acesso á base de dados 




 use std::io; 

 use std::io::prelude::*; 




 use crate::object::obj_usuario::Usuario; 

 use crate::aws_orm::repository_usuario::{IRepositoryOperations , RepositoryUsuario}; 

 use crate::aws_connection::server_aws_connection::{IConnection , ServerAwsConnection}; 

 







type RuntimeException<T> = Result<T , Box<dyn std::error::Error + Send + Sync>>; 

// ** para importacao de funcoes 'async' , use tokio **
#[tokio::main] 

async fn main() -> RuntimeException<()>  

{


        syncronized_function_usuario().await?; 





        let _ = io::stdin().read(&mut [0u8])?;

        Ok(())

}






async fn syncronized_function_usuario()  -> RuntimeException<()>  

{

      // 1. Formalizacao da conexao 


      let client = ServerAwsConnection::socket_aws_connect().await?; 


      // 2. instancia o repositorio ORM 


      let repo_usuario = RepositoryUsuario::new(client); 




       // _ instancia da classe _ 

       let obj_joao = Usuario::new(1998 , "092.397.400-82".to_string() , "gustavo");   

       let obj_adriana = Usuario::new(333656 , "054.982.355-85".to_string() , "Adriana do nascimento"); 




       // _ invocacao do mapeamento _ 


       println!(" ....... Solicitação AWS with DynamoDB .. aguarde ........... "); 



       // invoca a validacao + processo de insercao na base de dados 


       match repo_usuario.insert_dynamo_usuario(&obj_joao).await {


               Ok(_) => {


                          println!("Registro com sucesso !"); 

               },



               Err(aws_exception_transaction) => {


                          println!("*** AwsTransaction.Exception : Falha no banco - registro :  {} " , aws_exception_transaction); 


               }, 


       };   







          match repo_usuario.insert_dynamo_usuario(&obj_adriana).await {


               Ok(_) => {


                          println!("Registro com sucesso !"); 

               },



               Err(aws_exception_transaction) => {


                          println!("*** AwsTransaction.Exception : Falha no banco - registro :  {} " , aws_exception_transaction); 


               }, 


       };   









       println!("\n"); 


       // ============== *** funcao de retorno de resultados *** ================ 


       match repo_usuario.search_all_dynamo_usuarios().await 

       {



               Ok(usuarios) => {


                          println!(" ============= RELACAO COM OS USUARIOS ======================= "); 


                                  for us in usuarios {


                                           println!(" - ID  : [  {}  ]  |    CPF  :  {}  |  NOME  :  {}  |   " , us.id()  ,  us.cpf() , us.nome().to_uppercase()); 


                                  }




               } ,       // no retorno certo e sem erros , devolve formatada a relacao 




               Err(err) => { 


                          println!("dynnamo.Transaction Aws :> falha no retorno search<all> query results. "); 

               },



       }





      


     let _ = io::stdin().read(&mut [0u8])?;

     Ok(())

} 








