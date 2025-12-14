use actix_web::{App, HttpResponse, HttpServer, web};
use macros::endpoint;
use model::assignment::Assignment;
use model::submission::{
    Submission,
    messages::{SubmissionCreate, SubmissionResponse},
};
use surrealdb::{
    RecordId, Surreal,
    engine::remote::ws::Client,
    sql::{Datetime, Thing},
};
use utoipa::OpenApi;
use utoipa_swagger_ui::{Config, SwaggerUi};

#[derive(OpenApi)]
#[openapi(
    paths(create_submission, get_submission, delete_submission),
    components(schemas(
        model::submission::messages::SubmissionCreate,
        model::submission::messages::SubmissionResponse
    ))
)]
struct ApiDoc;

struct AppState {
    db: Surreal<Client>,
    analysis_service_url: String,
}

endpoint! {
    name: create_submission,
    description: "Create a submission, link it to student/assignment, and trigger analysis",
    method: post,
    params: (
        db: web::Data<AppState>,
        req: web::Json<SubmissionCreate>
    ),
    path: "/submissions",
    responses: (
        status: 201,
        description: "Submission created",
        body: String,
        example: "submission_id_string"
    ),
    handler body: {
        let dto = req.into_inner();

        let author_rec_id = RecordId::from(("student", dto.author_id.as_str()));
        let assignment_rec_id = RecordId::from(("assignment", dto.assignment_id.as_str()));

        let student_exists: Option<model::student::Student> = match db.db.select(author_rec_id.clone()).await {
            Ok(res) => res,
            Err(e) => return HttpResponse::InternalServerError().body(e.to_string()),
        };
        if student_exists.is_none() {
            return HttpResponse::NotFound().body(format!("Student not found: {}", dto.author_id));
        }

        let assignment_exists: Option<Assignment> = match db.db.select(assignment_rec_id.clone()).await {
            Ok(res) => res,
            Err(e) => return HttpResponse::InternalServerError().body(e.to_string()),
        };
        if assignment_exists.is_none() {
            return HttpResponse::NotFound().body(format!("Assignment not found: {}", dto.assignment_id));
        }

        let new_submission = Submission {
            id: None,
            author_id: author_rec_id.clone(),
            submitted_at: Datetime::from(chrono::Utc::now()),
            content: dto.content,
            word_cloud_url: None,
        };

        let created: Result<Option<Submission>, _> = db.db
            .create("submission")
            .content(new_submission)
            .await;

        let created_sub = match created {
            Ok(Some(s)) => s,
            Ok(None) => return HttpResponse::InternalServerError().body("Failed to create submission"),
            Err(e) => return HttpResponse::InternalServerError().body(e.to_string()),
        };

        let sub_id = created_sub.id.unwrap();

        let author_key_str = author_rec_id.key().to_string();
        let sub_key_str = sub_id.key().to_string();
        let assign_key_str = assignment_rec_id.key().to_string();

        let student_thing = Thing::from((author_rec_id.table(), author_key_str.as_str()));
        let sub_thing = Thing::from((sub_id.table(), sub_key_str.as_str()));

        if let Err(e) = db_shared::relate_records(&db.db, student_thing, sub_thing.clone(), "authored").await {
             return HttpResponse::InternalServerError().body(format!("Failed to link student: {}", e));
        }

        let sub_thing_2 = Thing::from((sub_id.table(), sub_key_str.as_str()));
        let assignment_thing = Thing::from((assignment_rec_id.table(), assign_key_str.as_str()));

        if let Err(e) = db_shared::relate_records(&db.db, sub_thing_2, assignment_thing, "submitted_to").await {
             return HttpResponse::InternalServerError().body(format!("Failed to link assignment: {}", e));
        }

        let analysis_url = db.analysis_service_url.clone();
        let id_to_send = sub_key_str.clone();

        tokio::spawn(async move {
            let client = reqwest::Client::new();
            let body = serde_json::json!({
                "submission_id": id_to_send
            });

            let resp = client.post(format!("{}/analysis", analysis_url))
                .json(&body)
                .send()
                .await;

            if let Err(e) = resp {
                eprintln!("Failed to call analysis service: {}", e);
            }
        });

        HttpResponse::Created().body(sub_key_str)
    }
}

endpoint! {
    name: get_submission,
    description: "Get submission details",
    method: get,
    params: (
        db: web::Data<AppState>,
        path: web::Path<String>
    ),
    path: "/submissions/{id}",
    responses: (
        status: 200,
        description: "Submission details",
        body: SubmissionResponse,
        example: json!({
            "id": "123",
            "author_id": "2m5rimrzyhw8wedfzhqj",
            "submitted_at": "2023-10-15T12:00:00Z",
            "content": "..."
        })
    ),
    handler body: {
        let id_str = path.into_inner();
        let rec_id = RecordId::from(("submission", id_str.as_str()));
        let result: Result<Option<Submission>, _> = db.db.select(rec_id).await;
        match result {
            Ok(Some(sub)) => HttpResponse::Ok().json(SubmissionResponse::from(sub)),
            Ok(None) => HttpResponse::NotFound().body("Submission not found"),
            Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
        }
    }
}

endpoint! {
    name: delete_submission,
    description: "Delete a submission",
    method: delete,
    params: (
        db: web::Data<AppState>,
        path: web::Path<String>
    ),
    path: "/submissions/{id}",
    responses: (
        status: 200,
        description: "Deleted",
        body: String,
        example: "Deleted"
    ),
    handler body: {
        let id_str = path.into_inner();
        let rec_id = RecordId::from(("submission", id_str.as_str()));
        let deleted: Result<Option<Submission>, _> = db.db.delete(rec_id).await;
        match deleted {
            Ok(Some(_)) => HttpResponse::Ok().body("Deleted"),
            Ok(None) => HttpResponse::NotFound().body("Submission not found"),
            Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
        }
    }
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let analysis_url =
        std::env::var("ANALYSIS_SERVICE_URL").unwrap_or_else(|_| "http://0.0.0.0:8083".to_string());

    let db = Surreal::init();

    db_shared::connect(&db)
        .await
        .map_err(|e| std::io::Error::other(e.to_string()))?;

    db.use_ns("kpo")
        .use_db("kpo")
        .await
        .map_err(|e| std::io::Error::other(e.to_string()))?;

    let app_state = web::Data::new(AppState {
        db,
        analysis_service_url: analysis_url,
    });

    HttpServer::new(move || {
        App::new()
            .app_data(app_state.clone())
            .service(create_submission)
            .service(get_submission)
            .service(delete_submission)
            .service(
                SwaggerUi::new("/swagger-ui/{_:.*}")
                    .url("/api-docs/openapi.json", ApiDoc::openapi())
                    .config(Config::default().try_it_out_enabled(true)),
            )
    })
    .bind("0.0.0.0:8084")?
    .run()
    .await
}
