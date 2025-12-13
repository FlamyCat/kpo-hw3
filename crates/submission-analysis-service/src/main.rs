use actix_web::{web, App, HttpResponse, HttpServer};
use macros::endpoint;
use model::{
    plagiarism_report::{
        messages::{AnalysisRequest, PlagiarismReportResponse},
        PlagiarismReport,
    },
    submission::Submission,
};
use surrealdb::{engine::remote::ws::Client, sql::Thing, RecordId, Surreal};
use utoipa::OpenApi;
use utoipa_swagger_ui::{Config, SwaggerUi};

#[derive(OpenApi)]
#[openapi(
    paths(analyze_submission, get_analysis_result),
    components(schemas(
        model::plagiarism_report::messages::AnalysisRequest,
        model::plagiarism_report::messages::PlagiarismReportResponse
    ))
)]
struct ApiDoc;

struct AppState {
    db: Surreal<Client>,
}

endpoint! {
    name: analyze_submission,
    description: "Analyze submission for plagiarism. Saves result as 'copies' relation.",
    method: post,
    params: (
        db: web::Data<AppState>,
        req: web::Json<AnalysisRequest>
    ),
    path: "/analysis",
    responses: (
        status: 200,
        description: "Analysis complete",
        body: PlagiarismReportResponse,
        example: json!({
            "is_plagiarism": true,
            "original_work_id": "sub_123"
        })
    ),
    handler body: {
        let submission_id_str = &req.submission_id;
        let current_id = RecordId::from(("submission", submission_id_str.as_str()));

        let current_sub_result = db.db.select(current_id.clone()).await;

        let current_sub: Submission = match current_sub_result {
            Ok(Some(s)) => s,
            Ok(None) => return HttpResponse::NotFound().body("Submission not found"),
            Err(e) => return HttpResponse::InternalServerError().body(format!("DB Error: {}", e)),
        };

        // Ищем ID работы с таким же текстом, отличным ID, отличным автором, самую старую.
        let sql = "
                SELECT id FROM submission
                WHERE content = $text
                  AND id != $current_id
                  AND author_id != $author_id
                ORDER BY submitted_at ASC
                LIMIT 1;
            ";

        let query_result = db.db.query(sql)
            .bind(("text", current_sub.content))
            .bind(("current_id", current_id.clone()))
            .bind(("author_id", current_sub.author_id))
            .await;

        let mut response = match query_result {
            Ok(res) => res,
            Err(e) => return HttpResponse::InternalServerError().body(format!("Query Error: {}", e)),
        };

        let original_opt: Option<RecordId> = match response.take(0) {
            Ok(opt) => opt,
            Err(e) => return HttpResponse::InternalServerError().body(format!("Deserialization Error: {}", e)),
        };

        if let Some(row) = original_opt {
            let original_id = row;

            let in_thing = Thing::from((
                current_id.table().to_string().as_str(),
                current_id.key().clone().to_string().as_str(),
            ));

            let out_thing = Thing::from((
                original_id.table().to_string().as_str(),
                original_id.key().clone().to_string().as_str()
            ));

            // Сохраняем ребро current -> copies -> original
            if let Err(e) = db_shared::relate_records(&db.db, in_thing, out_thing, "copies").await {
                return HttpResponse::InternalServerError().body(format!("Failed to save relation: {}", e));
            }

            let report = PlagiarismReport {
                original_work_id: Some(original_id),
            };
            HttpResponse::Ok().json(PlagiarismReportResponse::from(report))
        } else {
            // Оригинал не найден
            let report = PlagiarismReport {
                original_work_id: None,
            };
            HttpResponse::Ok().json(PlagiarismReportResponse::from(report))
        }
    }
}

endpoint! {
    name: get_analysis_result,
    description: "Get existing analysis result (checks 'copies' relation)",
    method: get,
    params: (
        db: web::Data<AppState>,
        path: web::Path<String>
    ),
    path: "/analysis/{id}",
    responses: (
        status: 200,
        description: "Analysis result",
        body: PlagiarismReportResponse,
        example: json!({
            "is_plagiarism": false
        })
    ),
    handler body: {
        let id_str = path.into_inner();
        let current_id = RecordId::from(("submission", id_str.as_str()));

        let sql = "SELECT ->copies->submission.id as original FROM $current_id";

        let query_result = db.db.query(sql).bind(("current_id", current_id)).await;

        let mut response = match query_result {
            Ok(res) => res,
            Err(e) => return HttpResponse::InternalServerError().body(format!("Query Error: {}", e)),
        };

        #[derive(serde::Deserialize)]
        struct CopiesResult {
            #[serde(default)]
            original: Box<[RecordId]>,
        }

        let result_opt: Result<Option<CopiesResult>, _> = response.take(0);

        match result_opt {
            Ok(Some(data)) => {
                // Если массив original не пуст, значит связь есть
                if let Some(first_orig) = data.original.first() {
                    let report = PlagiarismReport {
                        original_work_id: Some(first_orig.clone()),
                    };
                    HttpResponse::Ok().json(PlagiarismReportResponse::from(report))
                } else {
                    // Связи copies нет -> плагиат не зафиксирован (или еще не проверяли)
                    let report = PlagiarismReport { original_work_id: None };
                    HttpResponse::Ok().json(PlagiarismReportResponse::from(report))
                }
            },
            Ok(None) => {
                // Самой записи current_id не существует, либо вернулась пустота
                // Для идемпотентности вернем "нет плагиата", хотя можно вернуть и 404
                let report = PlagiarismReport { original_work_id: None };
                HttpResponse::Ok().json(PlagiarismReportResponse::from(report))
            },
            Err(e) => HttpResponse::InternalServerError().body(format!("Deserialization Error: {}", e)),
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
            .service(analyze_submission)
            .service(get_analysis_result)
            .service(
                SwaggerUi::new("/swagger-ui/{_:.*}")
                    .url("/api-docs/openapi.json", ApiDoc::openapi())
                    .config(Config::default().try_it_out_enabled(true)),
            )
    })
    .bind("127.0.0.1:8083")?
    .run()
    .await
}
