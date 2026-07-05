 




	

	// **** =========== OOP ====================== // 



	/*

			Classe obj : Serializada + Mapeamento para AWS DynnamoDB 
			

	*/ 



 
 


     use serde::{Serialize , Deserialize};   // json 

     use getset::{Getters , Setters}; 


    #[derive(Debug , Clone , Getters , Setters , Serialize , Deserialize)]  

 	pub struct Usuario 

 	{


 		   #[getset(get = "pub")] 

 		   id : i64 ,       // deixe como i64 , para ser enviada a base ORM 



 		   #[getset(get = "pub")] 

 		   cpf : String , 


 		   #[getset(get = "pub")] 

 		   nome : String, 




 	}



 	//....... constructor .......... 

 	impl Usuario {


 			pub fn new(id : i64 , cpf : String , nome : impl Into<String>) -> Self 

 			{


 					Self 

 					{

 						  id , 


 						  cpf , 


 						  nome : nome.into() 



 					}



 			}

 	}