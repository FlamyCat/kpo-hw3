use actix_web::{web, App, HttpResponse, HttpServer};
use macros::endpoint;
use model::{
    assignment::messages::{AssignmentRequest, AssignmentResponse, AssignmentUpdate},
    plagiarism_report::messages::{AnalysisRequest, PlagiarismReportResponse},
    student::messages::{StudentCreate, StudentResponse, StudentUpdate},
    submission::messages::{
        SubmissionCreate, SubmissionCreatedResponse, SubmissionResponse,
    }
};
use reqwest::Client;
use surrealdb::{
    engine::remote::ws::Client as SurrealClient,
    RecordId,
    Surreal
};
use utoipa::OpenApi;
use utoipa_swagger_ui::{Config, SwaggerUi};

#[derive(OpenApi)]
#[openapi(
    paths(
        // Assignments
        create_assignment, list_assignments, get_assignment, update_assignment, delete_assignment,
        // Students
        create_student, list_students, get_student, update_student, delete_student,
        // Submissions & Analysis
        create_submission, get_submission, delete_submission, get_analysis
    ),
    components(
        schemas(
            AssignmentRequest, AssignmentResponse, AssignmentUpdate,
            StudentCreate, StudentResponse, StudentUpdate,
            SubmissionCreate, SubmissionResponse, SubmissionCreatedResponse,
            PlagiarismReportResponse, AnalysisRequest
        )
    )
)]
struct ApiDoc;

struct AppState {
    db: Surreal<SurrealClient>,
    http_client: Client,
    assignment_url: String,
    student_url: String,
    submission_url: String,
    analysis_url: String,
}

endpoint! {
    name: create_assignment,
    description: "Gateway: Create assignment",
    method: post,
    params: (data: web::Data<AppState>, body: web::Json<AssignmentRequest>),
    path: "/assignments",
    responses: (status: 201, description: "Created", body: AssignmentResponse, example: json!({})),
    handler body: {
        forward_request(&data.http_client, &data.assignment_url, "/assignments", "POST", Some(body.into_inner())).await
    }
}

endpoint! {
    name: list_assignments,
    description: "Gateway: List assignments",
    method: get,
    params: (data: web::Data<AppState>),
    path: "/assignments",
    responses: (status: 200, description: "List", body: Vec<AssignmentResponse>, example: json!([])),
    handler body: {
        forward_request::<()>(&data.http_client, &data.assignment_url, "/assignments", "GET", None).await
    }
}

endpoint! {
    name: get_assignment,
    description: "Gateway: Get assignment",
    method: get,
    params: (data: web::Data<AppState>, path: web::Path<String>),
    path: "/assignments/{id}",
    responses: (status: 200, description: "Details", body: AssignmentResponse, example: json!({})),
    handler body: {
        let id = path.into_inner();
        forward_request::<()>(&data.http_client, &data.assignment_url, &format!("/assignments/{}", id), "GET", None).await
    }
}

endpoint! {
    name: update_assignment,
    description: "Gateway: Update assignment",
    method: put,
    params: (data: web::Data<AppState>, body: web::Json<AssignmentUpdate>),
    path: "/assignments",
    responses: (status: 200, description: "Updated", body: AssignmentResponse, example: json!({})),
    handler body: {
        forward_request(&data.http_client, &data.assignment_url, "/assignments", "PUT", Some(body.into_inner())).await
    }
}

endpoint! {
    name: delete_assignment,
    description: "Gateway: Delete assignment",
    method: delete,
    params: (data: web::Data<AppState>, path: web::Path<String>),
    path: "/assignments/{id}",
    responses: (status: 200, description: "Deleted", body: String, example: "Deleted"),
    handler body: {
        let id = path.into_inner();
        forward_request::<()>(&data.http_client, &data.assignment_url, &format!("/assignments/{}", id), "DELETE", None).await
    }
}

endpoint! {
    name: create_student,
    description: "Gateway: Create student",
    method: post,
    params: (data: web::Data<AppState>, body: web::Json<StudentCreate>),
    path: "/students",
    responses: (status: 201, description: "Created", body: StudentResponse, example: json!({})),
    handler body: {
        forward_request(&data.http_client, &data.student_url, "/students", "POST", Some(body.into_inner())).await
    }
}

endpoint! {
    name: list_students,
    description: "Gateway: List students",
    method: get,
    params: (data: web::Data<AppState>),
    path: "/students",
    responses: (status: 200, description: "List", body: Vec<StudentResponse>, example: json!([])),
    handler body: {
        forward_request::<()>(&data.http_client, &data.student_url, "/students", "GET", None).await
    }
}

endpoint! {
    name: get_student,
    description: "Gateway: Get student",
    method: get,
    params: (data: web::Data<AppState>, path: web::Path<String>),
    path: "/students/{id}",
    responses: (status: 200, description: "Details", body: StudentResponse, example: json!({})),
    handler body: {
        let id = path.into_inner();
        forward_request::<()>(&data.http_client, &data.student_url, &format!("/students/{}", id), "GET", None).await
    }
}

endpoint! {
    name: update_student,
    description: "Gateway: Update student",
    method: put,
    params: (data: web::Data<AppState>, body: web::Json<StudentUpdate>),
    path: "/students",
    responses: (status: 200, description: "Updated", body: StudentResponse, example: json!({})),
    handler body: {
        forward_request(&data.http_client, &data.student_url, "/students", "PUT", Some(body.into_inner())).await
    }
}

endpoint! {
    name: delete_student,
    description: "Gateway: Delete student",
    method: delete,
    params: (data: web::Data<AppState>, path: web::Path<String>),
    path: "/students/{id}",
    responses: (status: 200, description: "Deleted", body: String, example: "Deleted"),
    handler body: {
        let id = path.into_inner();
        forward_request::<()>(&data.http_client, &data.student_url, &format!("/students/{}", id), "DELETE", None).await
    }
}

endpoint! {
    name: create_submission,
    description: "Gateway: Create submission, generate word cloud, trigger analysis",
    method: post,
    params: (
        data: web::Data<AppState>,
        req: web::Json<SubmissionCreate>
    ),
    path: "/submissions",
    responses: (
        status: 201,
        description: "Submission created with word cloud",
        body: SubmissionCreatedResponse,
        example: json!({
            "id": "123",
            "word_cloud_url": "https://quickchart.io/..."
        })
    ),
    handler body: {
        let dto = req.into_inner();
        let content_text = dto.content.clone();

        let service_resp = data.http_client.post(format!("{}/submissions", data.submission_url))
            .json(&dto)
            .send()
            .await;

        match service_resp {
            Ok(resp) => {
                if resp.status().is_success() {
                    let sub_id = resp.text().await.unwrap_or_default();

                    let safe_text = if content_text.len() > 1000 {
                        &content_text[..1000]
                    } else {
                        &content_text
                    };

                    let encoded_text = urlencoding::encode(safe_text);
                    let word_cloud_url = format!(
                        "https://quickchart.io/wordcloud?text={}&width=500&height=300&useWordList=true",
                        encoded_text
                    );

                    let rec_id = RecordId::from(("submission", sub_id.as_str()));

                    let update_result: Result<Option<model::submission::Submission>, _> = data.db
                        .update(rec_id)
                        .merge(serde_json::json!({
                            "word_cloud_url": word_cloud_url
                        }))
                        .await;

                    if let Err(e) = update_result {
                        eprintln!("Failed to save word cloud URL: {}", e);
                    }

                    let response_dto = SubmissionCreatedResponse {
                        id: sub_id,
                        word_cloud_url,
                    };
                    HttpResponse::Created().json(response_dto)
                } else {
                    let status_u16 = resp.status().as_u16();
                    let actix_status = actix_web::http::StatusCode::from_u16(status_u16)
                        .unwrap_or(actix_web::http::StatusCode::INTERNAL_SERVER_ERROR);

                    let err_body = resp.text().await.unwrap_or_default();
                    HttpResponse::build(actix_status).body(err_body)
                }
            },
            Err(e) => HttpResponse::InternalServerError().body(format!("Gateway error: {}", e))
        }
    }
}

endpoint! {
    name: get_submission,
    description: "Gateway: Get submission",
    method: get,
    params: (data: web::Data<AppState>, path: web::Path<String>),
    path: "/submissions/{id}",
    responses: (status: 200, description: "Details", body: SubmissionResponse, example: json!({})),
    handler body: {
        let id = path.into_inner();
        forward_request::<()>(&data.http_client, &data.submission_url, &format!("/submissions/{}", id), "GET", None).await
    }
}

endpoint! {
    name: delete_submission,
    description: "Gateway: Delete submission",
    method: delete,
    params: (data: web::Data<AppState>, path: web::Path<String>),
    path: "/submissions/{id}",
    responses: (status: 200, description: "Deleted", body: String, example: "Deleted"),
    handler body: {
        let id = path.into_inner();
        forward_request::<()>(&data.http_client, &data.submission_url, &format!("/submissions/{}", id), "DELETE", None).await
    }
}

endpoint! {
    name: get_analysis,
    description: "Gateway: Get plagiarism analysis",
    method: get,
    params: (data: web::Data<AppState>, path: web::Path<String>),
    path: "/analysis/{id}",
    responses: (status: 200, description: "Analysis", body: PlagiarismReportResponse, example: json!({})),
    handler body: {
        let id = path.into_inner();
        forward_request::<()>(&data.http_client, &data.analysis_url, &format!("/analysis/{}", id), "GET", None).await
    }
}

async fn forward_request<T: serde::Serialize>(
    client: &Client,
    base_url: &str,
    path: &str,
    method: &str,
    body: Option<T>
) -> HttpResponse {
    let url = format!("{}{}", base_url, path);
    let mut builder = match method {
        "GET" => client.get(&url),
        "POST" => client.post(&url),
        "PUT" => client.put(&url),
        "DELETE" => client.delete(&url),
        _ => return HttpResponse::InternalServerError().body("Unsupported method"),
    };

    if let Some(b) = body {
        builder = builder.json(&b);
    }

    match builder.send().await {
        Ok(resp) => {
            let status_u16 = resp.status().as_u16();
            let actix_status = actix_web::http::StatusCode::from_u16(status_u16)
                .unwrap_or(actix_web::http::StatusCode::INTERNAL_SERVER_ERROR);

            let content_type = resp.headers()
                                   .get(reqwest::header::CONTENT_TYPE)
                                   .and_then(|val| val.to_str().ok())
                                   .map(|s| s.to_string())
                                   .unwrap_or_else(|| "text/plain".to_string());

            let content = resp.bytes().await.unwrap_or_default();

            HttpResponse::build(actix_status)
                .content_type(content_type)
                .body(content)
        },
        Err(e) => HttpResponse::InternalServerError().body(format!("Gateway proxy error: {}", e))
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

    let assignment_url =
        std::env::var("ASSIGNMENT_SERVICE_URL").unwrap_or("http://0.0.0.0:8081".to_string());
    let student_url =
        std::env::var("STUDENT_SERVICE_URL").unwrap_or("http://0.0.0.0:8082".to_string());
    let analysis_url =
        std::env::var("ANALYSIS_SERVICE_URL").unwrap_or("http://0.0.0.0:8083".to_string());
    let submission_url =
        std::env::var("SUBMISSION_SERVICE_URL").unwrap_or("http://0.0.0.0:8084".to_string());

    let app_state = web::Data::new(AppState {
        db,
        http_client: Client::new(),
        assignment_url,
        student_url,
        submission_url,
        analysis_url,
    });

    println!("Starting API Gateway on http://0.0.0.0:8080");

    HttpServer::new(move || {
        App::new()
            .app_data(app_state.clone())
            // Assignments
            .service(create_assignment)
            .service(list_assignments)
            .service(get_assignment)
            .service(update_assignment)
            .service(delete_assignment)
            // Students
            .service(create_student)
            .service(list_students)
            .service(get_student)
            .service(update_student)
            .service(delete_student)
            // Submissions & Analysis
            .service(create_submission)
            .service(get_submission)
            .service(delete_submission)
            .service(get_analysis)
            // Swagger
            .service(
                SwaggerUi::new("/swagger-ui/{_:.*}")
                    .url("/api-docs/openapi.json", ApiDoc::openapi())
                    .config(Config::default().try_it_out_enabled(true)),
            )
    })
    .bind("0.0.0.0:8080")?
    .run()
    .await
}
