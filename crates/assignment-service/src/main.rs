use actix_web::{web, App, HttpResponse, HttpServer};
use macros::endpoint;
use model::assignment::{
    messages::{AssignmentRequest, AssignmentResponse, AssignmentUpdate},
    Assignment,
};
use surrealdb::{engine::remote::ws::Client, RecordId, Surreal};
use utoipa::OpenApi;
use utoipa_swagger_ui::{Config, SwaggerUi};

#[derive(OpenApi)]
#[openapi(
    paths(
        create_assignment,
        get_assignment,
        list_assignments,
        update_assignment,
        delete_assignment
    ),
    components(schemas(
        model::assignment::messages::AssignmentRequest,
        model::assignment::messages::AssignmentUpdate,
        model::assignment::messages::AssignmentResponse,
        model::submission::Submission
    ))
)]
struct ApiDoc;

struct AppState {
    db: Surreal<Client>,
}

endpoint! {
    name: create_assignment,
    description: "Create a new assignment",
    method: post,
    params: (
        db: web::Data<AppState>,
        req: web::Json<AssignmentRequest>
    ),
    path: "/assignments",
    responses: (
        status: 201,
        description: "Created",
        body: AssignmentResponse,
        example: json!({
            "id": "kc8392",
            "statement": "Solve P vs NP",
            "submissions": []
        })
    ),
    handler body: {
        let new_assignment: Assignment = req.into_inner().into();

        let created: Result<Option<Assignment>, _> = db.db
            .create("assignment")
            .content(new_assignment)
            .await;

        match created {
            Ok(Some(entity)) => HttpResponse::Created().json(AssignmentResponse::from(entity)),
            Ok(None) => HttpResponse::InternalServerError().body("Failed to create assignment"),
            Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
        }
    }
}

endpoint! {
    name: get_assignment,
    description: "Get assignment by ID",
    method: get,
    params: (
        db: web::Data<AppState>,
        path: web::Path<String>
    ),
    path: "/assignments/{id}",
    responses: (
        status: 200,
        description: "Details",
        body: AssignmentResponse,
        example: json!({
            "id": "kc8392",
            "statement": "Solve P vs NP",
            "submissions": ["abc", "xyz"]
        })
    ),
    handler body: {
        let id_str = path.into_inner();
        let rec_id = RecordId::from(("assignment", id_str.as_str()));

        let sql = "SELECT *, <-submitted_to<-submission.id as submissions FROM type::thing($rec_id)";

        let mut response = match db.db.query(sql).bind(("rec_id", rec_id)).await {
            Ok(resp) => resp,
            Err(e) => return HttpResponse::InternalServerError().body(e.to_string()),
        };

        let result: Option<Assignment> = match response.take(0) {
            Ok(opt) => opt,
            Err(e) => return HttpResponse::InternalServerError().body(e.to_string()),
        };

        match result {
            Some(entity) => HttpResponse::Ok().json(AssignmentResponse::from(entity)),
            None => HttpResponse::NotFound().body("Assignment not found"),
        }
    }
}

endpoint! {
    name: list_assignments,
    description: "List all assignments",
    method: get,
    params: (
        db: web::Data<AppState>
    ),
    path: "/assignments",
    responses: (
        status: 200,
        description: "List",
        body: Vec<AssignmentResponse>,
        example: json!([
            { "id": "1", "statement": "A", "submissions": [] }
        ])
    ),
    handler body: {
        let sql = "SELECT *, <-submitted_to<-submission.id as submissions FROM assignment";

        let mut response = match db.db.query(sql).await {
            Ok(resp) => resp,
            Err(e) => return HttpResponse::InternalServerError().body(e.to_string()),
        };

        let entities: Vec<Assignment> = match response.take(0) {
            Ok(list) => list,
            Err(e) => return HttpResponse::InternalServerError().body(e.to_string()),
        };

        let responses: Vec<AssignmentResponse> = entities.into_iter().map(AssignmentResponse::from).collect();

        HttpResponse::Ok().json(responses)
    }
}

endpoint! {
    name: update_assignment,
    description: "Update an existing assignment",
    method: put,
    params: (
        db: web::Data<AppState>,
        req: web::Json<AssignmentUpdate>
    ),
    path: "/assignments",
    responses: (
        status: 200,
        description: "Updated",
        body: AssignmentResponse,
        example: json!({
            "id": "66s0...",
            "statement": "Updated",
            "submissions": []
        })
    ),
    handler body: {
        let update_dto = req.into_inner();
        let rec_id = RecordId::from(("assignment", update_dto.id.as_str()));

        let update_data: Assignment = update_dto.into();

        let updated: Result<Option<Assignment>, _> = db.db
            .update(rec_id.clone())
            .merge(update_data)
            .await;

        match updated {
            Ok(Some(_)) => {
                let sql = "SELECT *, <-submitted_to<-submission.id as submissions FROM type::thing($rec_id)";

                if let Ok(mut resp) = db.db.query(sql).bind(("rec_id", rec_id)).await
                    && let Ok(Some(full_entity)) = resp.take::<Option<Assignment>>(0) {
                        return HttpResponse::Ok().json(AssignmentResponse::from(full_entity));
                    }
                HttpResponse::InternalServerError().body("Failed to retrieve updated assignment")
            },
            Ok(None) => HttpResponse::NotFound().body("Assignment not found"),
            Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
        }
    }
}

endpoint! {
    name: delete_assignment,
    description: "Delete an assignment and all related submissions",
    method: delete,
    params: (
        db: web::Data<AppState>,
        path: web::Path<String>
    ),
    path: "/assignments/{id}",
    responses: (
        status: 200,
        description: "Assignment and related submissions deleted",
        body: String,
        example: "Deleted"

        status: 404,
        description: "Requested assignment does not exist",
        body: String,
        example: "Assignment not found"
    ),
    handler body: {
        let id_str = path.into_inner();
        let rec_id = RecordId::from(("assignment", id_str.as_str()));

        let sql = r#"
            BEGIN TRANSACTION;
            DELETE submission WHERE ->submitted_to->(assignment WHERE id = $rec_id);
            DELETE $rec_id RETURN BEFORE;
            COMMIT TRANSACTION;
        "#;

        let res = db.db.query(sql)
            .bind(("rec_id", rec_id))
            .await;

        match res {
            Ok(mut response) => {
                let deleted_record: Result<Option<Assignment>, _> = response.take(1);

                match deleted_record {
                    Ok(Some(_)) => HttpResponse::Ok().body("Deleted"),
                    Ok(None) => HttpResponse::NotFound().body("Assignment not found"),
                    Err(e) => HttpResponse::InternalServerError().body(format!("Deserialization error: {}", e)),
                }
            },
            Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
        }
    }
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let db = Surreal::init();

    db_shared::connect(&db)
        .await
        .map_err(|e| std::io::Error::other(e.to_string()))?;

    db.use_ns("kpo")
        .use_db("kpo")
        .await
        .map_err(|e| std::io::Error::other(e.to_string()))?;
    let app_state = web::Data::new(AppState { db });

    HttpServer::new(move || {
        App::new()
            .app_data(app_state.clone())
            .service(create_assignment)
            .service(get_assignment)
            .service(list_assignments)
            .service(update_assignment)
            .service(delete_assignment)
            .service(
                SwaggerUi::new("/swagger-ui/{_:.*}")
                    .url("/api-docs/openapi.json", ApiDoc::openapi())
                    .config(Config::default().try_it_out_enabled(true)),
            )
    })
    .bind("127.0.0.1:8081")?
    .run()
    .await
}
