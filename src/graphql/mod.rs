// NOTE:
// Mutation = Change operations (Create, Update, Delete, etc.)
// Query = Read operations

// Guard for custom logic before the resolver.
pub mod guard;

// Resolver functions (also contains schema definitions categorized by the resolver)
pub mod handler;

// Schemas that are too broad to be categorized
pub mod shared_schema;

// Ignore this
pub mod mutation;
pub mod query;
