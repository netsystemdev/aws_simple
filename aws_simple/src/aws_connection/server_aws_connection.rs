



 




   // _____________ << modulo de acesso - Conexao AWS >> ________________ 




   use aws_config::meta::region::RegionProviderChain; 

   use aws_config::SdkConfig; 

   use aws_sdk_dynamodb::{config::Builder, Client}; 




   // * _ dotenvy de conexao _ * 

   use std::env; 




   // Async funcao 

   use async_trait::async_trait;       




     // cria um tipo assegurado de erro proprio 

  type AWSConnectionException<T> = Result<T , Box<dyn std::error::Error + Send + Sync>>;  // Sync + Send (sincronizacao junto a async trait 



  


 // << Async >> 

 #[async_trait] 


 pub trait IConnection 

 {


 		async fn socket_aws_connect() -> AWSConnectionException<Client>; 


 }





 // _ Classe de Conexao _ 

 #[derive(Debug , Clone)] 

 pub struct ServerAwsConnection ; 





 // ..................... << implementacao de conexao >>  .......................................... 


  #[async_trait] 

 impl IConnection for ServerAwsConnection 

 {


 			async fn socket_aws_connect() -> AWSConnectionException<Client> 

 			{


 				   //1 . Carrega a estrutura do .env (evitando colocar as string's de conexao junto ao backend) 


 				   		 if let Err(dotenvy_err) = dotenvy::dotenv() {


 				   		 		   // Encerra a aplicacao : somente com a dotenvy carregada 

 				   		 		   	

 				   		 		   		println!("Dotenvy Central Error : Falha na geração / leitura do .env de carregamento : {}  " , dotenvy_err); 


 				   		 		   		panic!("Exception for error system!"); 


 				   		 }




 				   		 // 2 . le a regiao ou verifica pelo modo americano  


 				   		 let regiao = env::var("AWS_REGION").unwrap_or_else(|_| "us-east-1".to_string()); 


 				   		 let region_provider = RegionProviderChain::default_provider().or_else(aws_config::Region::new(regiao));   



 				   		 let config = aws_config::from_env() 

 				   		 	.region(region_provider) 

 				   		 	.load()

 				   		 	.await;





 				   		 // 3. verifica se existe um endpoint local 


 				   		 if let Ok(endpoint_url) = env::var("AWS_ENDPOINT_URL") {


                  // ** forçando credenciais estáticas locais // 

                  let credenciais_locais = aws_credential_types::Credentials::new(


                          "local", 

                          "local", 

                          None, 

                          None , 

                          "static-local"


                  );




 				   		 		// se for , olha para o localhost padrao ao docker  


 				   		 			let local_config = Builder::from(&config) 

 				   		 			.endpoint_url(endpoint_url) 

                    .credentials_provider(credenciais_locais) 

 				   		 			.build(); 


 				   		 			// Retorna o cliente dentro de Ok()
            						Ok(Client::from_conf(local_config))




 				   		 } 

 				   		 else {


 				   		 			// se nao houver endpoint , conecta automaticamente na base real 


 				   		 			Ok(Client::new(&config))



 				   		 }

 			



 			}



 }



