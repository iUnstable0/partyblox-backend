use juniper::{
    EmptyMutation, EmptySubscription, FieldResult, GraphQLEnum,
    GraphQLInputObject, GraphQLObject, ScalarValue,
};

#[derive(GraphQLObject)]
#[graphql(description = "A humanoid creature in the Star Wars universe")]
struct Member {
    id: i32,
    name: String,
}

pub struct QueryRoot;

#[juniper::graphql_object]
// #[graphql(context = Context)]
impl QueryRoot {
    fn members() -> Vec<Member> {
        vec![
            Member {
                id: 1,
                name: "Luke Skywalker".to_string(),
            },
            Member {
                id: 2,
                name: "Darth Vader".to_string(),
            },
        ]
    }
}

pub type Schema = juniper::RootNode<'static, QueryRoot, EmptyMutation, EmptySubscription>;

pub fn create_schema() -> Schema {
    Schema::new(QueryRoot {}, EmptyMutation::new(), EmptySubscription::new())
}