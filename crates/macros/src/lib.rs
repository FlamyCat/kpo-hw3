#[macro_export]
macro_rules! endpoint {
    (
        name: $name:ident,
        description: $description:literal,
        method: $method:ident,
        $(
            params: ( $( $param_name:ident : $param_type:ty ),* $(,)? ),
        )?
        path: $path:literal,
        responses: (
            $(
                status: $status:expr,
                description: $response_description:literal,
                body: $response_body:ty,
                example: $response_example:expr
            $(,)?)+
        ),
        handler body: $body:block
    ) => {
        #[utoipa::path(
            $method,
            path = $path,
            description = $description,
            responses(
                $((
                    status = $status,
                    description = $response_description,
                    body = $response_body,
                    example = $response_example
                ),)*
            )
        )]
        #[actix_web::$method($path)]
        async fn $name( $( $( $param_name : $param_type ),* )? ) -> impl actix_web::Responder {
            $body
        }
    };
}
