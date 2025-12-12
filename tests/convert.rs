use convert::Converter;
use proc_macro2::TokenStream;
#[macro_use]
extern crate quote;

#[derive(Converter, Debug)]
#[converter(name = "TestStruct1")]
struct TestStruct {
    field1: String,
    field2: i32,
}

#[derive(Debug)]
struct TestStruct1 {
    field1: String,
    field2: i32,
}

struct TestStruct1Builder {
    field1: String,
    field2: i32,
}

impl TestStruct1Builder {
    fn create_empty() -> Self {
        TestStruct1Builder {
            field1: String::new(),
            field2: 0,
        }
    }

    fn field1(&mut self, value: String) -> &mut Self {
        self.field1 = value;
        self
    }

    fn field2(&mut self, value: i32) -> &mut Self {
        self.field2 = value;
        self
    }

    fn build(&self) -> TestStruct1 {
        TestStruct1 {
            field1: self.field1.clone(),
            field2: self.field2.clone(),
        }
    }
}

#[test]
fn it_works() {
    let strcuct1 = TestStruct1 {
        field1: "Hello".to_string(),
        field2: 42,
    };
    let test_struct = TestStruct::from(strcuct1);
    println!("{:?}", test_struct);
}

#[test]
fn test_qoute() {
    let tokens: Vec<TokenStream> = vec![quote!(1,), quote!(2)];
    println!("{}", quote! {#(#tokens)*});
}
