use actix_web::{web, App, HttpResponse, HttpServer};
use macros::endpoint;
use model::{
    student::{
        messages::{StudentCreate, StudentResponse, StudentUpdate},
        Student
    }
};
use serde::Deserialize;
use surrealdb::{
    engine::remote::ws::Client,
    RecordId,
    Surreal
};
use utoipa::OpenApi;
use utoipa_swagger_ui::{Config, SwaggerUi};

#[derive(OpenApi)]
#[openapi(
    paths(
        create_student,
        get_student,
        list_students,
        update_student,
        delete_student
    ),
    components(schemas(
        model::student::messages::StudentCreate,
        model::student::messages::StudentUpdate,
        model::student::messages::StudentResponse
    ))
)]
struct ApiDoc;

struct AppState {
    db: Surreal<Client>,
}

/// Вспомогательная структура для чтения из БД.
#[derive(Deserialize)]
struct StudentDbRow {
    // Поля из Student.
    // Перечислены явно, поскольку возникает ошибка при использовании #[serde(flatten)].
    pub id: Option<RecordId>,
    pub first_name: String,
    pub middle_name: Option<String>,
    pub last_name: String,

    // Вычисляемое поле
    #[serde(default)]
    pub submissions: Vec<RecordId>,
}

// Преобразование "сырого" ответа БД в красивый DTO для клиента
impl From<StudentDbRow> for StudentResponse {
    fn from(row: StudentDbRow) -> Self {
        Self {
            id: row.id.map(|r| r.key().to_string()).unwrap_or_default(),
            first_name: row.first_name,
            middle_name: row.middle_name,
            last_name: row.last_name,
            submissions: row
                .submissions
                .into_iter()
                .map(|r| r.key().to_string())
                .collect::<Vec<String>>()
                .into_boxed_slice(),
        }
    }
}

endpoint! {
    name: create_student,
    description: "Create a new student",
    method: post,
    params: (
        db: web::Data<AppState>,
        req: web::Json<StudentCreate>
    ),
    path: "/students",
    responses: (
        status: 201,
        description: "Student created",
        body: StudentResponse,
        example: json!({
            "id": "zi1yqmaesl1qdlhbmwjr",
            "first_name": "Ivan",
            "middle_name": "Ivanovich",
            "last_name": "Ivanov",
            "submissions": []
        })
    ),
    handler body: {
        let new_student: Student = req.into_inner().into();

        let created: Result<Option<Student>, _> = db.db
            .create("student")
            .content(new_student)
            .await;

        match created {
            Ok(Some(student)) => {
                let response = StudentResponse {
                    id: student.id.map(|r| r.key().to_string()).unwrap_or_default(),
                    first_name: student.first_name,
                    middle_name: student.middle_name,
                    last_name: student.last_name,
                    submissions: Box::new([]),
                };
                HttpResponse::Created().json(response)
            },
            Ok(None) => HttpResponse::InternalServerError().body("Failed to create student"),
            Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
        }
    }
}

endpoint! {
    name: get_student,
    description: "Get student by ID including their submissions IDs",
    method: get,
    params: (
        db: web::Data<AppState>,
        path: web::Path<String>
    ),
    path: "/students/{id}",
    responses: (
        status: 200,
        description: "Student details",
        body: StudentResponse,
        example: json!({
            "id": "zi1yqmaesl1qdlhbmwjr",
            "first_name": "Ivan",
            "middle_name": "Ivanovich",
            "last_name": "Ivanov",
            "submissions": ["m3xwqp7b2r9vevcr2c17", "q5guzuj6wua9b1qdqspj"]
        })

        status: 404,
        description: "Requested student was not found",
        body: String,
        example: "Student not found"
    ),
    handler body: {
        let id_str = path.into_inner();
        let rec_id = RecordId::from(("student", id_str.as_str()));

        // Запрос выбирает все поля студента (*) и переходит по ребру authored,
        // чтобы собрать ID связанных submission.
        let sql = "SELECT *, ->authored->submission.id as submissions FROM $rec_id";

        let mut response = match db.db.query(sql).bind(("rec_id", rec_id)).await {
            Ok(resp) => resp,
            Err(e) => return HttpResponse::InternalServerError().body(e.to_string()),
        };

        // Десериализуем во вспомогательную структуру
        let result: Option<StudentDbRow> = match response.take(0) {
            Ok(opt) => opt,
            Err(e) => return HttpResponse::InternalServerError().body(e.to_string()),
        };

        match result {
            Some(row) => HttpResponse::Ok().json(StudentResponse::from(row)),
            None => HttpResponse::NotFound().body("Student not found"),
        }
    }
}

endpoint! {
    name: list_students,
    description: "List all students",
    method: get,
    params: (
        db: web::Data<AppState>
    ),
    path: "/students",
    responses: (
        status: 200,
        description: "List of students",
        body: Vec<StudentResponse>,
        example: json!([
            {
                "id": "q5guzuj6wua9b1qdqspj",
                "first_name": "Ivan",
                "last_name": "Ivanov",
                "submissions": []
            }
        ])
    ),
    handler body: {
        let sql = "SELECT *, ->authored->submission.id as submissions FROM student";

        let mut response = match db.db.query(sql).await {
            Ok(resp) => resp,
            Err(e) => return HttpResponse::InternalServerError().body(e.to_string()),
        };

        let rows: Vec<StudentDbRow> = match response.take(0) {
            Ok(list) => list,
            Err(e) => return HttpResponse::InternalServerError().body(e.to_string()),
        };

        let responses: Vec<StudentResponse> = rows.into_iter().map(StudentResponse::from).collect();

        HttpResponse::Ok().json(responses)
    }
}

endpoint! {
    name: update_student,
    description: "Update student data",
    method: put,
    params: (
        db: web::Data<AppState>,
        req: web::Json<StudentUpdate>
    ),
    path: "/students",
    responses: (
        status: 200,
        description: "Student updated",
        body: StudentResponse,
        example: json!({
            "id": "zi1yqmaesl1qdlhbmwjr",
            "first_name": "Petr",
            "middle_name": "Petrovich",
            "last_name": "Petrov",
            "submissions": []
        })

        status: 404,
        description: "Requested student was not found",
        body: String,
        example: "Student not found"
    ),
    handler body: {
        let update_dto = req.into_inner();
        let rec_id = RecordId::from(("student", update_dto.id.as_str()));

        let update_data: Student = update_dto.into();

        // Обновляем данные (merge позволяет обновить только переданные поля,
        // но так как Student содержит все поля, по сути это замена контента)
        let updated: Result<Option<Student>, _> = db.db
            .update(rec_id.clone())
            .merge(update_data)
            .await;

        match updated {
            Ok(Some(_)) => {
                let sql = "SELECT *, ->authored->submission.id as submissions FROM $rec_id";

                if let Ok(mut resp) = db.db.query(sql).bind(("rec_id", rec_id)).await
                    && let Ok(Some(row)) = resp.take::<Option<StudentDbRow>>(0) {
                        return HttpResponse::Ok().json(StudentResponse::from(row));
                    }
                HttpResponse::InternalServerError().body("Failed to retrieve updated student")
            },
            Ok(None) => HttpResponse::NotFound().body("Student not found"),
            Err(e) => HttpResponse::InternalServerError().body(e.to_string()),
        }
    }
}

endpoint! {
    name: delete_student,
    description: "Delete a student and their submissions",
    method: delete,
    params: (
        db: web::Data<AppState>,
        path: web::Path<String>
    ),
    path: "/students/{id}",
    responses: (
        status: 200,
        description: "Student and submissions deleted",
        body: String,
        example: "Deleted"

        status: 404,
        description: "Requested student was not found",
        body: String,
        example: "Student not found"
    ),
    handler body: {
        let id_str = path.into_inner();
        let rec_id = RecordId::from(("student", id_str.as_str()));

        // Индексы ответов:
        // 0: DELETE submission
        // 1: DELETE student (с его помощью будем смотреть наличие)
        let sql = r#"
            BEGIN TRANSACTION;
            DELETE submission WHERE <-authored<-(student WHERE id = $rec_id);
            DELETE $rec_id RETURN BEFORE;
            COMMIT TRANSACTION;
        "#;

        let res = db.db.query(sql)
            .bind(("rec_id", rec_id))
            .await;

        match res {
            Ok(mut response) => {
                let deleted_record: Result<Option<Student>, _> = response.take(1);

                match deleted_record {
                    Ok(Some(_)) => HttpResponse::Ok().body("Deleted"),
                    Ok(None) => HttpResponse::NotFound().body("Student not found"),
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
            .service(create_student)
            .service(get_student)
            .service(list_students)
            .service(update_student)
            .service(delete_student)
            .service(
                SwaggerUi::new("/swagger-ui/{_:.*}")
                    .url("/api-docs/openapi.json", ApiDoc::openapi())
                    .config(Config::default().try_it_out_enabled(true)),
            )
    })
    .bind("127.0.0.1:8082")?
    .run()
    .await
}
